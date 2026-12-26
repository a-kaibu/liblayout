//! Run by native/release.py on the unpacked SDK for each release target.
use std::{env, fs, path::PathBuf, process::Command};

#[test]
#[ignore = "requires a packaged SDK"]
fn link_and_run_c_client() {
    let root = PathBuf::from(env::var_os("LAYOUT_SDK").expect("set LAYOUT_SDK"));
    let work = tempfile::tempdir().unwrap();
    let flags = fs::read_to_string(root.join("lib/native-static-libs.txt")).unwrap();
    for shared in [false, true] {
        #[cfg(windows)]
        let mut cc = find_msvc_tools::find(env::consts::ARCH, "cl.exe").expect("install MSVC");
        #[cfg(not(windows))]
        let mut cc = Command::new("cc");

        cc.current_dir(work.path());
        let exe = if cfg!(windows) {
            let lib = if shared {
                "liblayout.lib"
            } else {
                "liblayout_static.lib"
            };
            cc.args(["/nologo", "/MD", "/I"])
                .arg(root.join("include"))
                .arg(root.join("examples/sdk.c"))
                .arg("/Fe:client.exe")
                .arg("/link")
                .arg(root.join("lib").join(lib));
            "client.exe"
        } else {
            cc.arg("-I")
                .arg(root.join("include"))
                .arg(root.join("examples/sdk.c"))
                .args(["-o", "client"]);
            if shared {
                cc.arg("-L")
                    .arg(root.join("lib"))
                    .arg("-llayout")
                    .arg(format!("-Wl,-rpath,{}", root.join("lib").display()));
            } else {
                cc.arg(root.join("lib/liblayout.a"));
            }
            "client"
        };
        if !shared {
            cc.args(flags.split_whitespace());
        }
        assert!(cc.status().unwrap().success(), "link failed: {cc:?}");
        if cfg!(windows) && shared {
            fs::copy(
                root.join("bin/liblayout.dll"),
                work.path().join("liblayout.dll"),
            )
            .unwrap();
        }
        let output = Command::new(work.path().join(exe))
            .current_dir(work.path())
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        let scene: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(scene["inputs"][0]["dst_rect"]["x1"], "640/640");
        println!("C SDK link and execution passed (shared={shared})");
    }
}
