# Kani verification

These harnesses import the implementation from `src/`. Run from the repository root with the Kani version pinned in [Linux CI](../.github/workflows/tests.yml).

```sh
export OUT_DIR="$(mktemp -d)"
rustc --edition 2024 build.rs -o "$OUT_DIR/generate-abi"
"$OUT_DIR/generate-abi"
for suite in order timing layout ffi; do
    kani "verification/$suite.rs" --jobs 4 --output-format terse || exit 1
done
```

| Harness | Verified contract |
| --- | --- |
| [Timing](timing.rs) | Frame rates, the one-day limit, decimal scales and exact second, millisecond and frame conversions. Percentage scaling either fits or fails without wrapping. All valid constructor results fit at every percentage from 0 to 100. Comparison uses exact cross products for nonnegative timestamps with positive denominators. |
| [Layout](layout.rs) | Canvas dimensions and area, preservation of integer pixel boundaries, nonempty output rectangles inside the canvas, and the cumulative text pixel budget. Rectangle validation receives arbitrary floating-point bit patterns, including infinities and NaNs. |
| [FFI](ffi.rs) | A new handle starts empty. For either previous publication state and any subsequent build result, the old result is dropped before building and only success publishes data. A second harness checks two failures, recovery, isolation and destruction with two live handles. |
| [Order](order.rs) | The length guard over the full machine-word domain and all two-slot commands, including the unchanged output on rejection. |

The timing harness starts after numeric parsing. The layout proofs cover the checks around Taffy and do not establish CSS layout correctness or rasterization behavior. The FFI proofs use the actual document ownership code with symbolic compiler results and tracked payloads. They assume exclusive access to live handles and valid caller buffers as specified in the [C header](../include/liblayout.h). They do not model unwinding, concurrent use of one handle, or arbitrary C callers. The [simulation tests](../src/ffi/simulation.rs) and [ABI tests](../tests/abi.rs) exercise the full compiler.
