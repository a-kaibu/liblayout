//! cargo gpu-test. These tests need a Vulkan device and FFmpeg executables.
mod common;
use serde_json::Value;
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};
use tempfile::TempDir;
#[path = "common/process.rs"]
mod process;
#[path = "../tools/vulkan.rs"]
mod vulkan;

const GRID: &str = include_str!("../examples/grid.html");
const RESIZE: &str = include_str!("../examples/resize.html");
const FRAME: usize = 960 * 540 * 3;
const CLI: &str = env!("CARGO_BIN_EXE_layout");

fn path(var: &str, default: PathBuf) -> PathBuf {
    let p = env::var_os(var).map(PathBuf::from).unwrap_or(default);
    p.canonicalize()
        .unwrap_or_else(|e| panic!("Set {var}; {}: {e}", p.display()))
}

struct Rig {
    dir: TempDir,
    native: PathBuf,
    scene: PathBuf,
    local: PathBuf,
}

#[derive(Clone, Copy)]
enum Mode {
    Native,
    Json,
    Reference,
    Png,
}
use Mode::*;

struct Render<'a> {
    count: usize,
    fps: &'a str,
    second: &'a str,
    before: &'a str,
    after: &'a str,
    audio: bool,
    raw: bool,
    fail: bool,
}
impl Default for Render<'_> {
    fn default() -> Self {
        Self {
            count: 2,
            fps: "25",
            second: "1",
            before: "",
            after: "",
            audio: false,
            raw: false,
            fail: false,
        }
    }
}

impl Rig {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let local = env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_default()
            .join("liblayout");
        let scene = path(
            "LAYOUT_FFMPEG",
            if cfg!(windows) {
                local.join("tools/ffmpeg-2026-12-24-git-2e805fa820-full_build/bin/ffmpeg.exe")
            } else {
                "/usr/bin/ffmpeg".into()
            },
        );
        let source = path(
            "LAYOUT_NATIVE",
            if cfg!(windows) {
                "dist/bin/ffmpeg.exe".into()
            } else {
                "build/native/ffmpeg".into()
            },
        );
        // Test the current Cargo build even if a packaged library exists.
        let native = if cfg!(windows) {
            let native = dir.path().join("ffmpeg.exe");
            fs::copy(&source, &native).unwrap();
            for entry in fs::read_dir(source.parent().unwrap()).unwrap() {
                let file = entry.unwrap().path();
                if file
                    .extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("dll"))
                    && !file
                        .file_name()
                        .unwrap()
                        .eq_ignore_ascii_case("liblayout.dll")
                {
                    fs::copy(&file, dir.path().join(file.file_name().unwrap())).unwrap();
                }
            }
            fs::copy(common::library(), dir.path().join("liblayout.dll")).unwrap();
            native
        } else {
            // Support both -llayout and Cargo's default -lliblayout.
            let so = dir.path().join("liblayout.so");
            fs::copy(common::library(), &so).unwrap();
            fs::hard_link(so, dir.path().join("libliblayout.so")).unwrap();
            source
        };
        Self {
            dir,
            native,
            scene,
            local,
        }
    }

    fn run(&self, cmd: &mut Command, fail: bool) -> Vec<u8> {
        process::run(self.dir.path(), cmd, fail)
    }

    fn compile(&self, doc: &str, fps: &str, extra: &[&str]) -> Value {
        fs::write(self.dir.path().join("in.html"), doc).unwrap();
        self.run(
            Command::new(CLI)
                .args([
                    "compile", "in.html", "--size", "960x540", "--fps", fps, "-o", "out.json",
                ])
                .args(extra),
            false,
        );
        serde_json::from_slice(&fs::read(self.dir.path().join("out.json")).unwrap()).unwrap()
    }

    fn ffmpeg(&self, exe: &Path) -> Command {
        let mut cmd = Command::new(exe);
        if cfg!(target_os = "linux") && exe == self.native {
            let mut paths = vec![self.dir.path().to_owned()];
            if let Some(old) = env::var_os("LD_LIBRARY_PATH") {
                paths.extend(env::split_paths(&old));
            }
            cmd.env("LD_LIBRARY_PATH", env::join_paths(paths).unwrap());
        } else if cfg!(windows) && exe != self.native && exe != self.scene {
            let bin = env::var_os("LAYOUT_UCRT_BIN")
                .map(PathBuf::from)
                .unwrap_or_else(|| self.local.join("tools/msys64/ucrt64/bin"));
            let paths = env::var_os("PATH").unwrap_or_default();
            cmd.env(
                "PATH",
                env::join_paths(std::iter::once(bin).chain(env::split_paths(&paths))).unwrap(),
            );
        }
        cmd
    }

    fn render(&self, exe: &Path, mode: Mode, opt: &Render<'_>) -> Vec<u8> {
        let mut cmd = self.ffmpeg(exe);
        vulkan::configure(&mut cmd);
        cmd.args(["-nostdin", "-hide_banner", "-v", "error"]);
        for (i, color) in ["red", "blue", "green", "yellow"]
            .iter()
            .take(opt.count)
            .enumerate()
        {
            let size = if i == 0 { "640x360" } else { "360x640" };
            let duration = if i == 1 { opt.second } else { "1" };
            cmd.args([
                "-f",
                "lavfi",
                "-i",
                &format!("color={color}:s={size}:r={}:d={duration}", opt.fps),
            ]);
        }
        let mut count = opt.count;
        if matches!(mode, Png) {
            cmd.args([
                "-loop",
                "1",
                "-framerate",
                opt.fps,
                "-t",
                "1",
                "-i",
                "out.text0.png",
            ]);
            count += 1;
        }
        if opt.audio {
            cmd.args(["-f", "lavfi", "-i", "sine=frequency=440:duration=1"]);
        }
        let pads = if opt.before.is_empty() {
            (0..count).map(|i| format!("[{i}:v]")).collect::<String>()
        } else {
            opt.before.to_owned()
        };
        let (name, scene) = match mode {
            Native => ("layout@stage", "in.html"),
            Reference => ("libplacebo_scene", "ref.json"),
            _ => ("libplacebo_scene", "out.json"),
        };
        let graph = format!(
            "{pads}{name}=w=960:h=540:fps={}:/scene={scene}{}[v]",
            opt.fps, opt.after
        );
        cmd.args([
            "-filter_complex",
            &graph,
            "-map",
            "[v]",
            "-fps_mode",
            "passthrough",
            "-enc_time_base:v",
            "filter",
            "-frames:v",
            "40",
        ]);
        if opt.audio {
            cmd.args(["-map", &format!("{count}:a"), "-c:a", "pcm_s16le"]);
        }
        if opt.raw {
            cmd.args(["-pix_fmt", "rgb24", "-f", "rawvideo", "-"]);
        } else {
            cmd.args(["-f", "framecrc", "-"]);
        }
        self.run(&mut cmd, opt.fail)
    }
}

fn packets(data: &[u8], stream: char) -> Vec<&str> {
    std::str::from_utf8(data)
        .unwrap()
        .lines()
        .filter(|s| s.starts_with(stream))
        .collect()
}
fn check(data: &[u8], frames: usize) {
    let pts = packets(data, '0')
        .iter()
        .map(|s| {
            s.split(',')
                .nth(2)
                .unwrap()
                .trim()
                .parse::<usize>()
                .unwrap()
        })
        .collect::<Vec<_>>();
    assert_eq!(pts, (0..frames).collect::<Vec<_>>());
    let text = std::str::from_utf8(data).unwrap();
    assert!(text.contains("#sar 0: 1/1") && text.contains("#tb 0: 1/25"));
}
fn pixel(raw: &[u8], frame: usize, x: usize, y: usize) -> &[u8] {
    let offset = frame * FRAME + (y * 960 + x) * 3;
    &raw[offset..offset + 3]
}
fn edge(raw: &[u8], frame: usize) -> usize {
    (0..960)
        .find(|&x| pixel(raw, frame, x, 270)[2] > 128)
        .unwrap()
}

#[test]
#[ignore = "requires three FFmpeg builds and Vulkan"]
fn reference_pts_sar_and_audio() {
    let r = Rig::new();
    let reference = include_bytes!("fixtures/scene.json");
    fs::write(r.dir.path().join("ref.json"), reference).unwrap();
    assert_eq!(
        r.compile(GRID, "25", &[]),
        serde_json::from_slice::<Value>(reference).unwrap()
    );
    let disabled = path(
        "LAYOUT_DISABLED",
        if cfg!(windows) {
            r.local.join("disabled/ffmpeg.exe")
        } else {
            "build/disabled/ffmpeg".into()
        },
    );
    for exe in [&r.scene, &r.native, &disabled] {
        let filters =
            String::from_utf8(r.run(r.ffmpeg(exe).args(["-hide_banner", "-filters"]), false))
                .unwrap();
        assert!(filters.contains(" libplacebo_scene "));
        assert_eq!(filters.contains(" layout "), exe == &r.native);
        let opts = Render::default();
        let data = r.render(exe, Json, &opts);
        check(&data, 25);
        assert_eq!(data, r.render(exe, Reference, &opts));
        if exe == &r.native {
            assert_eq!(data, r.render(exe, Native, &opts));
        }
    }
    let opts = Render {
        before: "[0:v]crop=480:360[a];[1:v]hflip[b];[a][b]",
        after: ",scale=480:270",
        audio: true,
        ..Default::default()
    };
    for exe in [&r.scene, &r.native] {
        let data = r.render(exe, Json, &opts);
        check(&data, 25);
        assert!(
            !packets(&data, '1').is_empty() && String::from_utf8_lossy(&data).contains("480x270")
        );
        if exe == &r.native {
            let alt = r.render(exe, Native, &opts);
            for stream in ['0', '1'] {
                assert_eq!(packets(&alt, stream), packets(&data, stream));
            }
        }
    }
}

#[test]
#[ignore = "requires Vulkan"]
fn interpolation_and_eof() {
    let r = Rig::new();
    for (fps, mid, end) in [("25", 5, 10), ("30000/1001", 6, 12)] {
        r.compile(RESIZE, fps, &[]);
        let opts = Render {
            fps,
            raw: true,
            ..Default::default()
        };
        for (exe, mode) in [(&r.scene, Json), (&r.native, Native)] {
            let data = r.render(exe, mode, &opts);
            for (i, x) in [(0, 640), (mid, 560), (end, 480)] {
                assert!(edge(&data, i).abs_diff(x) <= 2);
            }
        }
    }
    r.compile(&RESIZE.replace("linear", "ease-out"), "25", &[]);
    let raw = Render {
        raw: true,
        ..Default::default()
    };
    assert!((481..558).contains(&edge(&r.render(&r.scene, Json, &raw), 5)));
    r.compile(
        &GRID.replace("input=\"cam\"", "input=\"cam\" start=\"200ms\""),
        "25",
        &[],
    );
    let data = r.render(
        &r.scene,
        Json,
        &Render {
            second: "0.6",
            ..raw
        },
    );
    assert_eq!(data.len(), 25 * FRAME);
    assert!(
        pixel(&data, 2, 760, 270)[2] < 10
            && pixel(&data, 7, 760, 270)[2] > 200
            && pixel(&data, 23, 760, 270)[2] < 10
    );
    for (opts, frames) in [
        (
            Render {
                second: "0.6",
                ..Default::default()
            },
            25,
        ),
        (
            Render {
                before: "[0:v]setpts=PTS+floor(N/5)[a];[a][1:v]",
                ..Default::default()
            },
            30,
        ),
    ] {
        let crc = r.render(&r.native, Json, &opts);
        check(&crc, frames);
        assert_eq!(crc, r.render(&r.native, Native, &opts));
    }
}

#[test]
#[ignore = "requires Vulkan"]
fn video_pads_crop_and_text() {
    let r = Rig::new();
    let flex = include_str!("../examples/flex.html");
    for (count, doc) in [
        (3, flex.to_string()),
        (4, flex.replace("</main>", "<video input='d'/></main>")),
    ] {
        r.compile(&doc, "25", &[]);
        let opts = Render {
            count,
            ..Default::default()
        };
        let data = r.render(&r.native, Json, &opts);
        check(&data, 25);
        assert_eq!(data, r.render(&r.native, Native, &opts));
    }
    let doc = "<main style='display:flex;align-items:start'><video input='a' style='aspect-ratio:auto;height:180px'/><video input='b' style='flex:1;height:180px'/></main>";
    assert_eq!(
        r.compile(doc, "25", &["--input", "a=480x360@4/3"])["inputs"][0]["dst_rect"]["x1"],
        "320/960"
    );
    let opts = Render {
        before: "[0:v]crop=480:360,setsar=4/3[a];[a][1:v]",
        ..Default::default()
    };
    assert_eq!(
        r.render(&r.native, Json, &opts),
        r.render(&r.native, Native, &opts)
    );
    r.compile(include_str!("../examples/title.html"), "25", &[]);
    for mode in [Native, Png] {
        let data = r.render(
            &r.native,
            mode,
            &Render {
                raw: true,
                ..Default::default()
            },
        );
        assert_eq!(data.len(), FRAME * 25);
        let bright = |frame| {
            (640..936)
                .flat_map(|x| (24..90).map(move |y| (x, y)))
                .filter(|&(x, y)| pixel(&data, frame, x, y).iter().all(|&v| v > 120))
                .count()
        };
        assert!(bright(0) < 10 && bright(12) > 100);
    }
}

#[test]
#[ignore = "requires Vulkan"]
fn updates_and_errors() {
    let r = Rig::new();
    r.compile(RESIZE, "25", &[]);
    fs::write(
        r.dir.path().join("cmd.txt"),
        "0.2 layout@stage order 1|0;\n0.4 layout@stage order 0|0;\n0.6 layout@stage order 0|1;\n",
    )
    .unwrap();
    let data = r.render(
        &r.native,
        Native,
        &Render {
            after: ",sendcmd=f=cmd.txt",
            raw: true,
            ..Default::default()
        },
    );
    assert_eq!(
        [1, 8, 13, 20].map(|i| pixel(&data, i, 120, 270)[2] > 200),
        [false, true, true, false]
    );
    let opts = Render {
        count: 1,
        fail: true,
        ..Default::default()
    };
    for (invalid, message) in [
        (b"<video input='x'/>\0hidden".as_slice(), "layout parse"),
        (b"\xff", "layout parse"),
        (
            &vec![b' '; liblayout::abi::MAX_DOC_BYTES + 1],
            "Invalid scene size",
        ),
        (b"<script/>", "layout parse"),
        (b"<video input='a' style='bad:1'/>", "layout resolve"),
    ] {
        fs::write(r.dir.path().join("in.html"), invalid).unwrap();
        let err = r.render(&r.native, Native, &opts);
        assert!(
            String::from_utf8_lossy(&err).contains(message),
            "{}",
            String::from_utf8_lossy(&err)
        );
    }
}
