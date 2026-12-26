use std::{
    env,
    io::{Read, Seek},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};
use wait_timeout::ChildExt;

pub fn scene_ffmpeg(default: &str) -> PathBuf {
    if let Some(path) = env::var_os("LAYOUT_FFMPEG") {
        return path.into();
    }
    if cfg!(windows) {
        PathBuf::from(env::var_os("LOCALAPPDATA").unwrap_or_default())
            .join("liblayout/tools/ffmpeg-2026-12-24-git-2e805fa820-full_build/bin/ffmpeg.exe")
    } else {
        default.into()
    }
}

pub fn run(dir: &Path, cmd: &mut Command, fail: bool) -> Vec<u8> {
    // Redirect both streams to files so a full pipe cannot stall the timeout.
    let mut out = tempfile::tempfile().unwrap();
    let mut err = tempfile::tempfile().unwrap();
    let mut child = cmd
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(out.try_clone().unwrap())
        .stderr(err.try_clone().unwrap())
        .spawn()
        .unwrap();
    // A software Vulkan device on a small CI runner can take longer to start.
    let seconds = if std::env::var_os("LAYOUT_VULKAN_DEVICE").is_some() {
        120
    } else {
        30
    };
    let Some(status) = child.wait_timeout(Duration::from_secs(seconds)).unwrap() else {
        let _ = child.kill();
        let _ = child.wait();
        panic!("timeout: {cmd:?}")
    };
    err.rewind().unwrap();
    let mut log = Vec::new();
    err.read_to_end(&mut log).unwrap();
    let diagnostics = String::from_utf8_lossy(&log);
    // Negative tests accept certain FFmpeg errors. Never accept an ASan
    // failure as an expected rejection, even if both use the same exit code.
    assert!(
        !diagnostics.contains("AddressSanitizer:") && !diagnostics.contains("LeakSanitizer:"),
        "{cmd:?}: {status}\n{diagnostics}"
    );
    let expected = if fail {
        matches!(status.code(), Some(1 | 234 | -22))
    } else {
        status.success()
    };
    assert!(expected, "{cmd:?}: {status}\n{}", diagnostics);
    if fail {
        return log;
    }
    out.rewind().unwrap();
    let mut data = Vec::new();
    out.read_to_end(&mut data).unwrap();
    data
}
