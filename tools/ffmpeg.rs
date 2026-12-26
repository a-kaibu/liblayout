//! Locate the native FFmpeg build for integration tests and benchmarks.
use std::{env, path::PathBuf};

pub fn native() -> PathBuf {
    let default = if cfg!(windows) {
        "dist/bin/ffmpeg.exe"
    } else {
        "build/native/ffmpeg"
    };
    env::var_os("LAYOUT_NATIVE")
        .map(PathBuf::from)
        .unwrap_or_else(|| default.into())
}
