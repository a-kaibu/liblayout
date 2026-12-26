//! FFmpeg benchmark, deliberately separate from cargo test.
mod vulkan;
use anyhow::{Context, Result, ensure};
use liblayout::{Canvas, Compiler};
use std::{
    env, fs,
    io::{BufRead, BufReader, Read, Seek},
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    thread,
    time::{Duration, Instant},
};
use wait_timeout::ChildExt;

#[cfg(windows)]
fn peak_mib(child: &Child) -> Result<f64> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::ProcessStatus::{
        GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
    };
    let mut info = PROCESS_MEMORY_COUNTERS::default();
    let len = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    // SAFETY: the process handle is held by child, and info is fully writable.
    if unsafe { GetProcessMemoryInfo(child.as_raw_handle(), &mut info, len) } == 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    Ok(info.PeakWorkingSetSize as f64 / 1048576.)
}
fn wait_with_peak(child: &mut Child) -> Result<(ExitStatus, f64)> {
    let deadline = Instant::now() + Duration::from_secs(90);
    #[cfg(target_os = "linux")]
    let mut peak = 0_u64;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            let _ = child.kill();
            let _ = child.wait();
            anyhow::bail!("FFmpeg timeout");
        }
        #[cfg(target_os = "linux")]
        let interval = {
            // /proc disappears when wait reaps the process. Sample its
            // resident high-water mark until the last live observation.
            if let Ok(status) = fs::read_to_string(format!("/proc/{}/status", child.id()))
                && let Some(value) = status.lines().find_map(|s| s.strip_prefix("VmHWM:"))
            {
                let kib = value
                    .split_whitespace()
                    .next()
                    .context("empty VmHWM")?
                    .parse::<u64>()?;
                peak = peak.max(kib);
            }
            remaining.min(Duration::from_millis(10))
        };
        #[cfg(not(target_os = "linux"))]
        let interval = remaining;
        if let Some(status) = child.wait_timeout(interval)? {
            #[cfg(windows)]
            return Ok((status, peak_mib(child)?));
            #[cfg(target_os = "linux")]
            {
                ensure!(peak > 0, "missing /proc peak RSS");
                return Ok((status, peak as f64 / 1024.0));
            }
            #[cfg(not(any(windows, target_os = "linux")))]
            anyhow::bail!("requires Windows or Linux process counters");
        }
    }
}

fn bench(exe: &Path, count: usize, native: bool) -> Result<()> {
    let temp = tempfile::tempdir()?;
    let cols = if count <= 4 { 2 } else { 3 };
    let rows = count / cols;
    let inputs = (0..count)
        .map(|i| format!("<video input='v{i}'/>"))
        .collect::<String>();
    let doc = format!(
        "<main style='display:grid;grid-template-columns:repeat({cols},1fr);grid-template-rows:repeat({rows},1fr)'>{inputs}</main>"
    );
    let compiler = Compiler::parse(
        &doc,
        Canvas {
            width: 960,
            height: 540,
            fps: (30, 1),
        },
    )?;
    let output = compiler.compile(&Default::default())?;
    fs::write(temp.path().join("grid.html"), doc)?;
    fs::write(
        temp.path().join("grid.json"),
        serde_json::to_vec(&output.scene)?,
    )?;
    let mut cmd = Command::new(exe);
    vulkan::configure(&mut cmd);
    cmd.args(["-v", "verbose", "-nostats", "-nostdin"]);
    for _ in 0..count {
        cmd.args(["-f", "lavfi", "-i", "color=red:s=320x180:r=30:d=6"]);
    }
    let pads = (0..count).map(|i| format!("[{i}:v]")).collect::<String>();
    let (mode, path) = if native {
        ("layout", "grid.html")
    } else {
        ("libplacebo_scene", "grid.json")
    };
    let graph = format!("{pads}{mode}=w=960:h=540:fps=30:/scene={path}[v]");
    let mut log = tempfile::tempfile()?;
    cmd.args([
        "-filter_complex",
        &graph,
        "-map",
        "[v]",
        "-fps_mode",
        "passthrough",
        "-enc_time_base",
        "filter",
        "-flush_packets",
        "1",
        "-f",
        "framecrc",
        "pipe:1",
    ])
    .current_dir(temp.path())
    .stdout(Stdio::piped())
    .stderr(log.try_clone()?);
    let start = Instant::now();
    let mut child = cmd.spawn()?;
    let stdout = child.stdout.take().context("missing stdout")?;
    let reader = thread::spawn(move || -> std::io::Result<Vec<Duration>> {
        let mut times = Vec::new();
        for line in BufReader::new(stdout).lines() {
            if line?.starts_with("0,") {
                times.push(start.elapsed());
            }
        }
        Ok(times)
    });
    let (status, peak) = wait_with_peak(&mut child)?;
    let times = reader.join().expect("frame reader")?;
    let mut text = String::new();
    log.rewind()?;
    log.read_to_string(&mut text)?;
    ensure!(
        status.success() && times.len() == 180,
        "FFmpeg failed: {text}"
    );
    let payload = text
        .split_once("layout payload upload=")
        .context("missing payload counters")?
        .1;
    let (up, down) = payload
        .split_once(" download=")
        .context("missing download counter")?;
    let up: usize = up.parse()?;
    let down: usize = down
        .split_whitespace()
        .next()
        .context("empty counter")?
        .parse()?;
    ensure!(
        up == count * 180 * 320 * 180 * 3 / 2 && down == 180 * 960 * 540 * 3 / 2,
        "unexpected frame sizes"
    );
    println!(
        "{count},{mode},{},{:.1},{:.1},{peak:.1},{up},{down}",
        output.layout_passes,
        times[0].as_secs_f64() * 1000.,
        179. / (times[179] - times[0]).as_secs_f64()
    );
    Ok(())
}

fn main() -> Result<()> {
    let exe = env::var_os("LAYOUT_NATIVE")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            if cfg!(windows) {
                "dist/bin/ffmpeg.exe".into()
            } else {
                "build/native/ffmpeg".into()
            }
        })
        .canonicalize()?;
    println!("inputs,filter,passes,first_ms,steady_fps,peak_MiB,upload_bytes,download_bytes");
    for count in [2, 4, 9] {
        for native in [false, true] {
            bench(&exe, count, native)?;
        }
    }
    Ok(())
}
