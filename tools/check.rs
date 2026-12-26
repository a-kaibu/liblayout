//! Developer checks. Fuzzing and benchmarks are independent Cargo commands.
use anyhow::{Context, Result, ensure};
use clap::Parser;
use std::{env, path::PathBuf, process::Command};

#[derive(Parser)]
struct Checks {
    /// Also run the Rust test suite under AddressSanitizer (nightly).
    #[arg(long)]
    sanitize: bool,
    /// Check the Rust FFI implementation with Miri (nightly + miri + rust-src).
    #[arg(long)]
    miri: bool,
    /// Check concurrent clients under ThreadSanitizer (Linux nightly + rust-src).
    #[arg(long)]
    tsan: bool,
    /// Also run the FFmpeg and historical reference tests, requiring Vulkan.
    #[arg(long)]
    gpu: bool,
    /// Refresh RustSec data and reject warnings.
    #[arg(long)]
    audit: bool,
}

fn check(args: &[&str]) -> Result<()> {
    eprintln!("cargo {}", args.join(" "));
    let mut cmd = Command::new("cargo");
    // Support the project's local Rust installation without changing the user's PATH.
    if let Some(root) = env::var_os("LOCALAPPDATA").map(|v| PathBuf::from(v).join("liblayout")) {
        let bin = root.join("cargo/bin");
        if env::var_os("CARGO_HOME").is_none() && bin.join("cargo.exe").is_file() {
            let path = env::var_os("PATH").unwrap_or_default();
            cmd.env("CARGO_HOME", root.join("cargo"))
                .env("RUSTUP_HOME", root.join("rustup"))
                .env(
                    "PATH",
                    env::join_paths(std::iter::once(bin).chain(env::split_paths(&path)))?,
                );
        }
    }
    let status = cmd.args(args).status().context("starting cargo")?;
    ensure!(
        status.success(),
        "cargo {} failed ({status})",
        args.join(" ")
    );
    Ok(())
}

fn main() -> Result<()> {
    let options = Checks::parse();
    env::set_current_dir(env!("CARGO_MANIFEST_DIR"))?;
    check(&["fmt", "--check"])?;
    check(&[
        "clippy",
        "--locked",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ])?;
    check(&["test", "--locked"])?;
    check(&["test", "--locked", "--release"])?;
    if options.sanitize {
        check(&["layout-sanitize"])?;
    }
    if options.miri {
        check(&["layout-miri"])?;
    }
    if options.tsan {
        check(&["layout-tsan"])?;
    }
    if options.audit {
        check(&["audit", "--deny", "warnings"])?;
    }
    if options.gpu {
        check(&["gpu-test"])?;
        check(&["reference-test"])?;
    }
    Ok(())
}
