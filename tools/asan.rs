//! Shared by the test and libFuzzer drivers. Only child processes are configured.
use anyhow::{Result, ensure};
use std::process::Command;

pub const TARGET: &str = if cfg!(windows) {
    "x86_64-pc-windows-msvc"
} else {
    "x86_64-unknown-linux-gnu"
};
pub const DIR: &str = "target/sanitize";

pub fn supported() -> Result<()> {
    ensure!(
        cfg!(all(
            target_arch = "x86_64",
            any(
                all(windows, target_env = "msvc"),
                all(target_os = "linux", target_env = "gnu")
            )
        )),
        "requires x86_64 Windows MSVC or x86_64 Linux glibc"
    );
    Ok(())
}

pub fn runtime(cmd: &mut Command) -> Result<()> {
    #[cfg(windows)]
    {
        use anyhow::Context;
        use std::env;
        let compiler = find_msvc_tools::find_tool(TARGET, "cl.exe")
            .context("install Visual Studio C++ x64 tools")?;
        let bin = compiler
            .path()
            .parent()
            .context("missing MSVC bin directory")?;
        ensure!(
            bin.join("clang_rt.asan_dynamic-x86_64.dll").is_file(),
            "install C++ AddressSanitizer in Visual Studio Installer"
        );
        let path = env::var_os("PATH").unwrap_or_default();
        cmd.env(
            "PATH",
            env::join_paths(std::iter::once(bin.to_owned()).chain(env::split_paths(&path)))?,
        );
    }
    let options = if cfg!(target_os = "linux") {
        "halt_on_error=1:abort_on_error=1:detect_leaks=1"
    } else {
        "halt_on_error=1:abort_on_error=1"
    };
    cmd.env("ASAN_OPTIONS", options);
    Ok(())
}

pub fn nightly() -> Command {
    let mut cmd = Command::new("rustup");
    let toolchain = std::env::var("LAYOUT_NIGHTLY").unwrap_or_else(|_| "nightly".into());
    cmd.args(["run", &toolchain, "cargo"])
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .env_remove("RUSTFLAGS");
    cmd
}

pub fn cargo() -> Result<Command> {
    supported()?;
    let mut flags = String::from("-Zsanitizer=address -Cforce-frame-pointers=yes -Cdebuginfo=1");
    if cfg!(target_os = "linux") {
        // dlopen'd cdylibs use the ASan runtime linked into the test executable.
        flags.push_str(" -Clink-arg=-Wl,--export-dynamic-symbol=__asan_*");
    }
    let mut cmd = nightly();
    // The ABI tests invoke Cargo again to locate the exact cdylib.
    // Keep the target explicit there too, so host build scripts stay uninstrumented.
    cmd.env("CARGO_BUILD_TARGET", TARGET)
        .env("CARGO_TARGET_DIR", std::env::current_dir()?.join(DIR))
        .env("RUSTFLAGS", flags);
    runtime(&mut cmd)?;
    Ok(cmd)
}
