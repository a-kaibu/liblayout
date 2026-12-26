//! cargo layout-sanitize [address|thread|miri]
mod asan;
use anyhow::{Context, Result, ensure};
use clap::{Parser, ValueEnum};
use std::{
    io::{self, Write},
    process::Command,
};

/// Run one nightly memory or concurrency check.
#[derive(Parser)]
struct Options {
    #[arg(value_enum, default_value = "address")]
    mode: Mode,
}

#[derive(Clone, Copy, ValueEnum)]
enum Mode {
    /// Library, CLI and dynamically loaded C ABI.
    Address,
    /// Library including concurrent C ABI clients (Linux x86_64).
    Thread,
    /// Interpret Rust library tests, with strict provenance, including Taffy.
    Miri,
}

fn main() -> Result<()> {
    let opts = Options::parse();
    std::env::set_current_dir(env!("CARGO_MANIFEST_DIR"))?;
    asan::supported()?;
    match opts.mode {
        Mode::Address => {
            eprintln!("AddressSanitizer on {}", asan::TARGET);
            let mut cmd = asan::cargo()?;
            cmd.args(["test", "--locked", "--target", asan::TARGET, "--tests"]);
            run(cmd)
        }
        Mode::Thread => {
            ensure!(
                cfg!(target_os = "linux"),
                "ThreadSanitizer requires Linux x86_64 GNU. Run cargo layout-tsan in Linux or WSL2."
            );
            eprintln!("ThreadSanitizer on {}", asan::TARGET);
            let mut cmd = asan::nightly();
            // Instrument std as well, including the synchronization primitives.
            cmd.env("CARGO_TARGET_DIR", "target/tsan")
                .env(
                    "RUSTFLAGS",
                    "-Zsanitizer=thread -Cforce-frame-pointers=yes -Cdebuginfo=1",
                )
                .env("TSAN_OPTIONS", "halt_on_error=1")
                .args([
                    "test",
                    "--locked",
                    "-Zbuild-std",
                    "--target",
                    asan::TARGET,
                    "--lib",
                ]);
            run_tsan(cmd)
        }
        Mode::Miri => {
            eprintln!("Miri on {}", asan::TARGET);
            let mut cmd = asan::nightly();
            cmd.env("MIRIFLAGS", "-Zmiri-strict-provenance")
                .args(["miri", "test", "--locked", "--lib"]);
            run(cmd)
        }
    }
}

fn run(mut cmd: Command) -> Result<()> {
    let status = cmd.status().context("starting rustup run nightly cargo")?;
    ensure!(status.success(), "check failed ({status})");
    Ok(())
}

fn run_tsan(mut cmd: Command) -> Result<()> {
    // On some container hosts the random address layout collides with TSan
    // shadow memory. Retry only this pre-main failure, without changing ASLR.
    let mut retries = 0;
    loop {
        let output = cmd.output().context("starting rustup run nightly cargo")?;
        let log = String::from_utf8_lossy(&output.stderr);
        if retries < 32
            && output.status.code() == Some(66)
            && output.stdout.is_empty()
            && log.lines().any(|s| {
                s.starts_with("FATAL: ThreadSanitizer: encountered an incompatible memory layout")
            })
            && !log.contains("WARNING: ThreadSanitizer")
        {
            retries += 1;
            eprintln!("TSan failed before test startup (address layout), retry {retries}/32");
            continue;
        }
        io::stderr().write_all(&output.stderr)?;
        io::stdout().write_all(&output.stdout)?;
        ensure!(
            output.status.success(),
            "ThreadSanitizer failed ({})",
            output.status
        );
        return Ok(());
    }
}
