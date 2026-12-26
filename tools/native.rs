//! Build both FFmpeg variants and exercise the instrumented C filter.
use anyhow::{Context, Result, ensure};
use std::{env, path::Path, process::Command};

fn run(cmd: &mut Command) -> Result<()> {
    eprintln!("Running {:?} {:?}", cmd.get_program(), cmd.get_args());
    let status = cmd
        .status()
        .with_context(|| format!("starting {:?}", cmd.get_program()))?;
    ensure!(
        status.success(),
        "{:?} failed ({status})",
        cmd.get_program()
    );
    Ok(())
}

fn main() -> Result<()> {
    ensure!(env::args_os().len() == 1, "usage: cargo layout-native");
    env::set_current_dir(env!("CARGO_MANIFEST_DIR"))?;
    let cargo = env!("CARGO");
    // The normal release cdylib is loaded by the instrumented FFmpeg process.
    // Rust ASan is a separate test, with its own runtime.
    run(Command::new(cargo).args([
        "build",
        "--locked",
        "--release",
        "--lib",
        "--target-dir",
        "target",
    ]))?;
    let bash = env::var_os("LAYOUT_BASH").unwrap_or_else(|| "bash".into());
    let options = if cfg!(target_os = "linux") {
        "halt_on_error=1:exitcode=86:detect_leaks=1"
    } else {
        "halt_on_error=1:exitcode=86"
    };
    for mode in ["asan", "control"] {
        run(Command::new(&bash)
            .env("ASAN_OPTIONS", options)
            .args(["native/build.sh", mode]))?;
    }
    let ffmpeg = |mode: &str| {
        Path::new("build")
            .join(mode)
            .join(format!("ffmpeg{}", env::consts::EXE_SUFFIX))
            .canonicalize()
    };
    let native = ffmpeg("asan")?;
    let control = ffmpeg("control")?;
    for suite in ["gpu-test", "reference-test"] {
        run(Command::new(cargo)
            .env("ASAN_OPTIONS", options)
            .env("LAYOUT_NATIVE", &native)
            .env("LAYOUT_DISABLED", &control)
            .env("LAYOUT_FFMPEG", &control)
            .env("LAYOUT_REFERENCE", &control)
            .arg(suite))?;
    }
    Ok(())
}
