# liblayout

[![Linux CI](https://github.com/yashikota/liblayout/actions/workflows/tests.yml/badge.svg?branch=main)](https://github.com/yashikota/liblayout/actions/workflows/tests.yml)

Arrange and animate FFmpeg video streams with CSS Grid or Flexbox. Write scenes in HTML/CSS or [JSON](examples/grid.json).

## Binaries

[Releases](https://github.com/yashikota/liblayout/releases) target Linux (glibc), macOS and Windows (MSVC), each on x86_64 and ARM64. Verify the archive against `SHA256SUMS` and run `bin/layout` (`bin/layout.exe` on Windows). Each archive includes the shared library, C header, examples and licenses. Install FFmpeg separately. Linux also needs Fontconfig.

The [release workflow](.github/workflows/release.yml) builds downloadable artifacts on manual runs. Pushing a tag matching the Cargo version, such as `v0.1.0`, publishes the assets after the Linux tests and all six builds pass. Prerelease versions must match the manifest too.

## Quick start

Compile [resize.html](examples/resize.html) with Rust. It animates two videos from a 2:1 split to equal widths in 400 ms.

```sh
cargo build --locked --release
./target/release/layout compile examples/resize.html --size 960x540 --fps 25 -o resize.json
```

Render with Vulkan and an FFmpeg build that includes `libplacebo_scene` and `libx264`.

```sh
ffmpeg -f lavfi -i color=red:s=480x360:r=25:d=1 \
  -f lavfi -i color=blue:s=360x640:r=25:d=1 \
  -filter_complex "[0:v][1:v]libplacebo_scene=w=960:h=540:fps=25:/scene=resize.json[v]" \
  -map "[v]" -c:v libx264 -pix_fmt yuv420p resize.mp4
```

Keep inputs in document order and match the compiled size and frame rate. Use a single filter graph to avoid losing trailing frames.

## Native filter (experimental)

With a [custom FFmpeg build](native/build.sh), use the HTML file directly in `-filter_complex`.

```text
[0:v][1:v]layout=w=960:h=540:fps=25:/scene=examples/resize.html[v]
```

[Grid](examples/grid.html) | [Flexbox](examples/flex.html) | [Text](examples/title.html) | [Tests](.github/workflows/tests.yml)

liblayout is [MIT licensed](LICENSE). The custom FFmpeg build includes GPL components.
