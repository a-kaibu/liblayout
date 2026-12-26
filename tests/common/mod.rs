use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
    sync::OnceLock,
};

// Cargo test may only place the fresh CDylib in its private artifact directory.
// Ask Cargo for the exact build output rather than loading a packaged copy.
pub fn library() -> &'static Path {
    static LIB: OnceLock<PathBuf> = OnceLock::new();
    LIB.get_or_init(|| {
        let mut cmd = Command::new(env!("CARGO"));
        cmd.args(["build", "--lib", "--locked", "--message-format=json"]);
        if !cfg!(debug_assertions) {
            cmd.arg("--release");
        }
        let output = cmd.output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        for line in output.stdout.split(|&b| b == b'\n') {
            let Ok(item) = serde_json::from_slice::<serde_json::Value>(line) else {
                continue;
            };
            if item["target"]["name"] != "liblayout" {
                continue;
            }
            if let Some(files) = item["filenames"].as_array() {
                for file in files.iter().filter_map(|v| v.as_str()) {
                    if file.ends_with(env::consts::DLL_SUFFIX) {
                        return PathBuf::from(file);
                    }
                }
            }
        }
        panic!("Cargo did not produce liblayout CDylib")
    })
}
