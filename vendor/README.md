# Local patch for Taffy 0.17.0

This directory contains the [crates.io release](https://crates.io/crates/taffy/0.17.0) and its [MIT license](taffy-0.17.0/LICENSE). The [upstream commit](https://github.com/DioxusLabs/taffy/tree/c74da34971bf2dceb597dedb937e7dbbf83a96dc) corresponds to the original crate archive with SHA-256 `53d148f24fdaab91dc43a46c92c0f7e5723ed36d5a6b1f3c7bda93203420a574`.

Only the 64-bit implementation in [compact_length.rs](taffy-0.17.0/src/style/compact_length.rs) has changed. Production builds, tests, and Miri use the same code.

- Numbers and tags, standalone tags, and serde reconstruction use `core::ptr::without_provenance` and read the bits with `addr()`. These values never access memory.
- The `calc()` and `fit-content(calc())` paths can hold real pointers. They retain `map_addr` to preserve the original allocation's provenance.
- The [regression test](../src/style.rs) checks the numeric and tag bits and reads through a restored pointer. Run it with `cargo layout-miri`.

Once an upstream release includes the fix, switch the root `Cargo.toml` back to the registry and update `Cargo.lock`. Verify the selection with `cargo tree -i taffy`, run `cargo layout-miri` and `cargo layout-check --sanitize` on Windows and Linux, and check the new license notices before removing the local copy.
