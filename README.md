# liblayout

[![Linux CI](https://github.com/yashikota/liblayout/actions/workflows/tests.yml/badge.svg?branch=main)](https://github.com/yashikota/liblayout/actions/workflows/tests.yml)

Arrange FFmpeg video streams with CSS Grid or Flexbox and animate them on the output timeline. Write a small HTML/CSS document or structured JSON. The same Rust compiler powers two workflows.

| Workflow | Requirements | When to use it |
| --- | --- | --- |
| `layout compile` → `libplacebo_scene` | CLI and an FFmpeg build with `libplacebo_scene` | Inspect, share, or reuse a compiled scene. |
| Native `layout` filter | Patched FFmpeg and the liblayout shared library | Read dimensions and sample aspect ratios from upstream filters and render text in the same graph. |

Compilation runs on the CPU. Compositing requires Vulkan, either on a GPU or through a software implementation such as Mesa Lavapipe. The native filter is experimental and requires a custom FFmpeg build.

## Quick start

From the repository root, build the CLI with stable Rust. You can compile a scene without installing FFmpeg.

```sh
cargo build --locked --release
./target/release/layout compile examples/resize.html --size 960x540 --fps 25 -o resize.json
```

[This example](examples/resize.html) starts with a 2:1 split and moves the boundary from x = 640 to x = 480 over 400 ms.

```html
<style>
  main { display: grid; grid-template-rows: 1fr; animation: resize 400ms linear; }
  @keyframes resize {
    from { grid-template-columns: 2fr 1fr; }
    to { grid-template-columns: 1fr 1fr; }
  }
  video { object-fit: cover; }
</style>
<main>
  <video input="left" />
  <video input="right" />
</main>
```

Check for `libplacebo_scene` in `ffmpeg -hide_banner -filters`. If available, render the scene with two generated inputs.

```sh
ffmpeg -f lavfi -i color=red:s=480x360:r=25:d=1 \
  -f lavfi -i color=blue:s=360x640:r=25:d=1 \
  -filter_complex "[0:v][1:v]libplacebo_scene=w=960:h=540:fps=25:/scene=resize.json[v]" \
  -map "[v]" -c:v libx264 -pix_fmt yuv420p resize.mp4
```

The slash in `/scene=` tells FFmpeg to read the file contents. Match the canvas size, frame rate, and input order used by the compiler. Fractional rates such as `30000/1001` work too. For scenes without text, omit `-o` to write JSON to stdout. Diagnostics go to stderr.

### Use the native filter

[Build the patched FFmpeg](#build-the-native-filter) and run the following commands with that binary. This example crops the slides, flips the camera, lays out both streams, scales the result, and keeps optional audio from the first input.

```sh
ffmpeg -i slides.mp4 -i camera.mp4 \
  -filter_complex "[0:v]crop=480:360[a];[1:v]hflip[b];[a][b]layout=w=960:h=540:fps=25:/scene=examples/grid.html[c];[c]scale=480:270[out]" \
  -map "[out]" -map "0:a?" -c:v libx264 -c:a aac output.mp4
```

Each `video` element consumes one input pad in document order. Its `input` attribute names the stream inside the document. For `aspect-ratio: auto` the filter reads the upstream dimensions and sample aspect ratio (SAR). With the CLI, supply the equivalent post-filter values using `--input slide=480x360@4/3`.

### Add a title

The [title example](examples/title.html) slides Japanese text into place over 400 ms. Install a font that covers the characters, such as Noto Sans CJK. Font selection affects glyphs and line breaks.

```sh
ffmpeg -f lavfi -i testsrc2=s=480x360:r=25:d=3 \
  -f lavfi -i testsrc2=s=360x640:r=25:d=3 \
  -filter_complex "[0:v][1:v]layout=w=960:h=540:fps=25:/scene=examples/title.html[v]" \
  -map "[v]" -c:v libx264 -pix_fmt yuv420p title.mp4
```

The native filter uploads text once and stops with the video streams. The CLI writes one transparent PNG per text layer alongside the JSON. Append these images after the video inputs in document order and bound each loop with `-t`. Choose a fresh output name when recompiling because the CLI refuses to overwrite PNGs.

```sh
./target/release/layout compile examples/title.html --size 960x540 --fps 25 -o title.json
ffmpeg -f lavfi -i color=red:s=480x360:r=25:d=1 \
  -f lavfi -i color=blue:s=360x640:r=25:d=1 \
  -loop 1 -framerate 25 -t 1 -i title.text0.png \
  -filter_complex "[0:v][1:v][2:v]libplacebo_scene=w=960:h=540:fps=25:/scene=title.json[v]" \
  -map "[v]" -c:v libx264 -pix_fmt yuv420p labels.mp4
```

### Swap inputs during playback

```sh
printf '%s\n' '0.4 layout@stage order 1|0;' '0.8 layout@stage order 0|1;' > order.txt
ffmpeg -f lavfi -i color=red:s=480x360:r=25:d=2 \
  -f lavfi -i color=blue:s=360x640:r=25:d=2 \
  -filter_complex "[0:v][1:v]layout@stage=w=960:h=540:fps=25:/scene=examples/resize.html,sendcmd=f=order.txt[v]" \
  -map "[v]" -c:v libx264 order.mp4
```

`order` maps each video input to a zero-based slot. Include every slot exactly once. The downstream `sendcmd` takes effect on the next composition, preserving timing, fit, stacking order, and text. The filter cannot add pads or reload documents at runtime.

## Scene format

See the [Grid](examples/grid.html), [structured JSON](examples/grid.json), [Flexbox](examples/flex.html), [animation](examples/resize.html), and [text](examples/title.html) examples. Input JSON and compiled libplacebo scene JSON have different schemas.

- **Markup** — Use UTF-8, a `style` block, and one root element. Close every tag. Containers are `main`, `section`, and `div`. Children can include `video`, `h1`, `h2`, `p`, `span`, and `text`. Give each video a unique `input` name. The parser expects well-formed XML fragments and does not run scripts or fetch external media.
- **Selectors** — Use a tag, `.class`, `#id`, `*`, comma-separated lists, or inline styles. Orientation queries support `portrait` and `landscape`. Square canvases count as portrait. Text styles do not inherit.
- **Layout** — Grid, flex, block, integer `repeat`, gaps, spacing, alignment, sizing, `aspect-ratio`, `object-fit`, `z-index`, opacity, and translation are supported. The `flex` shorthand accepts one number. Text accepts `font-family`, `font-size`, and `color`. See the [property parser](src/style.rs) for details. Rectangles must have positive area and stay inside the canvas. Text boxes cannot resize during animation.
- **Animation** — Use `animation: arrive 400ms ease-out` with integer percentage keyframes including both endpoints. Animated elements share duration, easing, and key positions. Taffy resolves each keyframe and the compositor interpolates rectangle edges. Parley lays out text and Swash rasterizes each layer once.
- **Timing** — `start` and `stop` use output presentation timestamps. Video `seek` uses source time. Times support seconds, milliseconds, frame numbers such as `12f`, and fractions. Use one filter graph with each input starting at PTS zero.

## Build the native filter

[The build script](native/build.sh) checks the SHA-256 of FFmpeg revision `2e805fa820`, applies the [patch](native/ffmpeg.patch), and installs the [filter implementation](native/layout.inc) in the build tree. Registration requires `--enable-liblayout` and `libplacebo_scene` at build time. Copying a shared library into an existing FFmpeg installation cannot register the filter.

These local builds disable networking and include a limited set of codecs and filters. They leave the system FFmpeg installation untouched.

### Linux x86-64

Install a C toolchain, make, patch, curl, tar, pkg-config, NASM, zlib, x264, Vulkan headers and loader, and libplacebo with the compositor API (7.386.0 or later). Check the installed version first.

```sh
pkg-config --atleast-version=7.386.0 libplacebo
cargo build --release --locked
bash native/build.sh
bash native/build.sh disabled
export LD_LIBRARY_PATH="$PWD/build/sdk/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export PATH="$PWD/build/native:$PATH"
ffmpeg -hide_banner -filters | grep -E ' layout |libplacebo_scene'
```

### Windows x64

Use Visual Studio C++ Build Tools and Rust MSVC. Run `cargo build --release --locked` in PowerShell. Then run the following from the repository root in MSYS2 UCRT64.

```sh
pacman -S --needed make patch diffutils nasm curl tar mingw-w64-ucrt-x86_64-{gcc,pkgconf,libplacebo,vulkan-headers,vulkan-loader,libx264,zlib}
bash native/build.sh
bash native/build.sh disabled
bash native/package.sh
```

Use `.\dist\bin\ffmpeg.exe` and `.\dist\bin\layout.exe` from PowerShell. The examples above use Bash line continuations. In PowerShell, put each command on a single line and remove the trailing backslashes.

## Testing

Run `cargo test --locked` from the repository root. The regular tests cover the compiler, CLI, shared-library C ABI, and state transitions. They need a Japanese font. Seven FFmpeg tests run separately.

[GitHub Actions](.github/workflows/tests.yml) runs on Linux for pull requests, pushes to `main` that change files other than Markdown, and manual dispatches. Four jobs can run in parallel.

| Job | Checks |
| --- | --- |
| Rust checks | Formatting, Clippy, debug and release tests, stable libFuzzer smoke tests |
| Rust sanitizers | ASan tests, both fuzz targets under ASan, TSan tests |
| Rust Miri | Strict provenance and concurrency checks |
| FFmpeg | Native ASan and control builds, integration and reference tests with software Vulkan |

CI restores Rust dependencies per job and uses ccache for Clang. Only successful pushes to `main` save caches. The native build verifies the FFmpeg source archive on every run, including cache hits.

After changing a workflow's `uses` entries, run [`gh actions-lock`](https://github.com/github/gh-actions-lock) and commit [the generated lockfile](.github/workflows/actions.lock) with the workflow. CI runs `gh actions-lock --verify` to check the pinned commits.

### Taffy dependency

[Cargo.toml](Cargo.toml) temporarily pins [Taffy `370b0c9`](https://github.com/yashikota/taffy/commit/370b0c9d5ae62f074364fcb2b237c3a39f44f65c) from `yashikota/taffy` for strict pointer provenance in 64-bit `CompactLength`. Cargo fetches this Git dependency on the first build. Run `cargo tree --locked -i taffy` to check the selected revision. Keep the [regression test](src/style.rs) and run `cargo layout-miri` when switching back to an upstream release.

### Rust checks

On x86-64 Linux with glibc and rustup, use the following commands. For regular tests alone, skip Clang, compiler-rt, and nightly.

```sh
sudo apt-get update
sudo apt-get install -y build-essential pkg-config libfontconfig-dev fontconfig fonts-dejavu-core fonts-noto-cjk clang libclang-rt-dev
rustup toolchain install stable --profile minimal --component clippy,rustfmt
rustup default stable
export LAYOUT_NIGHTLY=nightly-2026-12-26
rustup toolchain install "$LAYOUT_NIGHTLY" --profile minimal --component miri,rust-src
cargo layout-check --sanitize --miri --tsan
cargo layout-fuzz --runs 1000
cargo layout-fuzz --asan --runs 10000 --seed 42
```

Unset `LAYOUT_NIGHTLY` to use the default `nightly` channel. On Windows, install C++ AddressSanitizer and libFuzzer through Visual Studio Installer and use `cargo layout-check --sanitize --miri`. TSan runs on Linux only.

| Command | Coverage |
| --- | --- |
| `cargo layout-check` | Formatting, Clippy with warnings denied, debug and release tests |
| `cargo layout-sanitize` | Rust tests under ASan, including leak detection on Linux |
| `cargo layout-miri` | Strict provenance checks for FFI, concurrency, and [Taffy dimensions](src/style.rs) |
| `cargo layout-tsan` | Threaded tests with the standard library rebuilt under TSan |
| `cargo layout-fuzz --runs 25000` | Document parsing and input reordering |
| `cargo layout-native` | Build instrumented and control FFmpeg binaries and run all seven video tests |
| `cargo gpu-test` | Four native integration tests using existing builds |
| `cargo reference-test` | Three reference graph and pixel comparisons |
| `cargo layout-check --gpu --audit` | Regular checks, video tests, and RustSec audit with `cargo-audit` installed |
| `cargo layout-bench` | Compare two, four, and nine inputs and sample peak memory |

[Property tests](tests/properties.rs) cover grid bounds, HTML/JSON equivalence, rational time, and equivalent SARs. Set `PROPTEST_CASES` and `PROPTEST_RNG_SEED` to control the run. Keep minimized failures in the [regression file](tests/properties.regressions).

[Deterministic simulation tests](src/ffi/simulation.rs) interleave three documents on a virtual clock and check all handles after each event. Set `LAYOUT_DST_SEED` to the reported integer and rerun `cargo test --locked --lib ffi::simulation` to reproduce a failure. The `concurrent_clients` test also exercises independent handles on four real threads. GPU synchronization is outside its scope.

### Native integration tests

The [native runner](tools/native.rs) builds an instrumented filter in `build/asan` and a control binary in `build/control`. It requires Clang, compiler-rt, Vulkan, libplacebo, zlib, make, patch, pkg-config, curl, tar, and a Japanese font. On Linux with Lavapipe, run the following.

```sh
export LAYOUT_VULKAN_DEVICE=0
export VK_DRIVER_FILES="$(find /usr/share/vulkan/icd.d -name 'lvp_icd*.json' -print -quit)"
cargo layout-native
```

For a physical GPU, omit both environment variables. Set `JOBS` to limit build parallelism. For local Windows testing, use MSYS2 CLANG64 with Rust MSVC Cargo on `PATH`.

```sh
export LAYOUT_BASH="$(cygpath -am /usr/bin/bash.exe)"
export VK_DRIVER_FILES="$(cygpath -am /clang64/share/vulkan/icd.d/lvp_icd.x86_64.json)"
export LAYOUT_VULKAN_DEVICE=0
cargo layout-native
```

To test existing builds separately, set `LAYOUT_NATIVE` to the patched executable, `LAYOUT_DISABLED` to the build without the filter, `LAYOUT_FFMPEG` to a build with `libplacebo_scene`, and `LAYOUT_REFERENCE` to a build with `scale=...:reset_sar=1`, `xstack`, and `libplacebo`. On Windows, `LAYOUT_UCRT_BIN` locates the control build's DLLs. Rebuild FFmpeg after editing native code.

## License and distribution

liblayout is [MIT licensed](LICENSE). The native build enables GPL components and libx264. The local Windows package collects dependency information in `dist/licenses` with [licenses.py](native/licenses.py) and [package.sh](native/package.sh). Check each dependency's license, notices, and corresponding source requirements before redistribution.
