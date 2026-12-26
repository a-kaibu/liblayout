//! cargo layout-fuzz [document|order|both] [--asan] [--runs N] [--seed N] [--replay FILE]
#[path = "../tools/asan.rs"]
mod asan;
use anyhow::{Context, Result, ensure};
use clap::{Parser, ValueEnum};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Clone, Copy, ValueEnum, PartialEq)]
enum Target {
    Document,
    Order,
    Both,
}

#[derive(Parser)]
struct Options {
    #[arg(value_enum, default_value = "both")]
    target: Target,
    #[arg(long,default_value_t=10000,value_parser=clap::value_parser!(u32).range(1..=100000000))]
    runs: u32,
    #[arg(long,default_value_t=42,value_parser=clap::value_parser!(u32).range(1..=2147483647))]
    seed: u32,
    #[arg(long)]
    replay: Option<PathBuf>,
    /// Instrument the target with AddressSanitizer using Rust nightly.
    #[arg(long)]
    asan: bool,
}

fn build(sanitize: bool) -> Result<PathBuf> {
    asan::supported()?;
    let (mut cmd, dir) = if sanitize {
        (asan::cargo()?, asan::DIR)
    } else {
        (Command::new(env!("CARGO")), "target")
    };
    cmd.args([
        "rustc",
        "--locked",
        "--target-dir",
        dir,
        "--target",
        asan::TARGET,
        "--lib",
        "--crate-type",
        "bin",
        "--",
        "--cfg",
        "layout_fuzz",
        "-Cpanic=abort",
        "-Cpasses=sancov-module",
        "-Cllvm-args=-sanitizer-coverage-level=3",
        "-Cllvm-args=-sanitizer-coverage-inline-8bit-counters",
        "-Cllvm-args=-sanitizer-coverage-trace-compares",
    ]);
    if cfg!(windows) {
        cmd.args([
            "-Clink-arg=/INCLUDE:main",
            "-Clink-arg=/STACK:16777216",
            "-lstatic=clang_rt.fuzzer_MD-x86_64",
            "-Clink-arg=/alternatename:__start___sancov_cntrs=layout_cov_start",
            "-Clink-arg=/alternatename:__stop___sancov_cntrs=layout_cov_end",
        ]);
    } else {
        // Link only the driver. clang -fsanitize=fuzzer can add a second
        // sanitizer runtime, conflicting with the one supplied by rustc.
        let output = Command::new("clang")
            .arg("--print-file-name=libclang_rt.fuzzer-x86_64.a")
            .output()
            .context("install clang and libclang-rt-dev")?;
        let archive = std::str::from_utf8(&output.stdout)?.trim();
        ensure!(
            output.status.success()
                && Path::new(archive).is_absolute()
                && Path::new(archive).is_file(),
            "clang could not locate libFuzzer, install matching libclang-rt-dev"
        );
        cmd.arg(format!("-Clink-arg={archive}"))
            .arg("-Clink-arg=-lstdc++");
    }
    let status = cmd.status()?;
    ensure!(status.success(), "failed to build fuzz target");
    Ok(Path::new(dir)
        .join(asan::TARGET)
        .join("debug")
        .join(format!("liblayout{}", env::consts::EXE_SUFFIX)))
}

fn run(exe: &Path, opts: &Options, name: &str) -> Result<()> {
    let corpus = Path::new("target/fuzz/corpus").join(name);
    let artifacts = Path::new("target/fuzz/artifacts").join(name);
    fs::create_dir_all(&corpus)?;
    fs::create_dir_all(&artifacts)?;
    let mut command = Command::new(exe);
    if opts.asan {
        asan::runtime(&mut command)?;
    }
    command
        .env("LAYOUT_FUZZ_TARGET", name)
        .arg(format!("-seed={}", opts.seed))
        .args([
            "-timeout=15",
            "-rss_limit_mb=2048",
            "-print_final_stats=1",
            "-verbosity=0",
        ])
        .arg(format!("-artifact_prefix={}/", artifacts.display()));
    if name == "document" {
        command.args(["-max_len=8192", "-dict=fuzz/layout.dict"]);
    } else {
        command.arg("-max_len=194");
    }
    if let Some(path) = &opts.replay {
        command.arg("-runs=1").arg(path.canonicalize()?);
    } else {
        if name == "document" {
            for sample in ["grid.html", "grid.json", "flex.html", "resize.html"] {
                fs::copy(Path::new("examples").join(sample), corpus.join(sample))?;
            }
        }
        command
            .arg(format!("-runs={}", opts.runs))
            .arg(&corpus)
            .arg(format!("fuzz/seeds/{name}"));
    }
    eprintln!("libFuzzer {name} seed={}", opts.seed);
    let status = command.status().context("running libFuzzer")?;
    ensure!(
        status.success(),
        "{name} failed ({status}), check {}",
        artifacts.display()
    );
    eprintln!("{name} PASS");
    Ok(())
}

fn main() -> Result<()> {
    let mut opts = Options::parse();
    if let Some(path) = &mut opts.replay {
        ensure!(
            opts.target != Target::Both && path.is_file(),
            "replay needs one target and one file"
        );
        *path = path.canonicalize()?;
    }
    env::set_current_dir(env!("CARGO_MANIFEST_DIR"))?;
    let exe = build(opts.asan)?;
    if opts.target != Target::Order {
        run(&exe, &opts, "document")?;
    }
    if opts.target != Target::Document {
        run(&exe, &opts, "order")?;
    }
    Ok(())
}
