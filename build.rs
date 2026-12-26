//! Import the public ABI constants without a C compiler or generated source in Git.
use std::{env, fs, path::PathBuf};

fn define(name: &str) -> u32 {
    let mut values = include_str!("include/liblayout.h")
        .lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            if words.next() != Some("#define") || words.next() != Some(name) {
                return None;
            }
            let raw = words.next().expect("missing macro value");
            let digits = raw.strip_suffix('u').unwrap_or(raw);
            let value: u32 = digits
                .parse()
                .expect("expected an unsigned decimal literal");
            // Reject C octal literals, expressions and unrecognized suffixes.
            assert!(
                digits == value.to_string() && words.next().is_none(),
                "invalid {name}"
            );
            Some(value)
        });
    let value = values.next().unwrap_or_else(|| panic!("missing {name}"));
    assert!(values.next().is_none(), "duplicate {name}");
    value
}

fn main() {
    println!("cargo:rerun-if-changed=include/liblayout.h");
    let version = define("LL_ABI");
    let layers = define("LL_MAX_LAYERS");
    let side = define("LL_MAX_SIDE");
    let bytes = define("LL_MAX_DOC");
    // Order fields have at most two decimal digits. FFmpeg uses signed lengths.
    assert!((1..=100).contains(&layers));
    // The native RGBA upload uses unsigned 32-bit offsets.
    assert!(side > 0 && u64::from(side).pow(2) <= u64::from(u32::MAX) / 4);
    assert!((1..=i32::MAX as u32).contains(&bytes));
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(
        out.join("abi.rs"),
        format!(
            "pub const VERSION: u32 = {version};\n\
         pub const MAX_LAYERS: usize = {layers};\n\
         pub const MAX_SIDE: u32 = {side};\n\
         pub const MAX_DOC_BYTES: usize = {bytes};\n"
        ),
    )
    .unwrap();
}
