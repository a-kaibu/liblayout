# liblayout

**Automatic layout for FFmpeg.** Write one HTML/CSS template for a video wall. When the footage changes, liblayout recalculates the size and position of each clip.

## Same CSS, different footage

| Start with four clips | Add a fifth clip | Replace 02 with a portrait shot |
| :---: | :---: | :---: |
| ![Two clips per row](docs/media/orbit/wall-0.webp) | ![Clip 05 joins the bottom row](docs/media/orbit/wall-1.webp) | ![Clip 03 moves up next to 02](docs/media/orbit/wall-2.webp) |
| 01 02<br>03 04 | 01 02<br>03 04 05 | 01 02 03<br>04 05 |

**Only clip 02 changes shape in the last example.** Its narrower frame leaves room for 03 on the first row. Clips 04 and 05 expand to fill the second row.

With FFmpeg's `xstack`, you specify which clips go where. With liblayout, you set the row height and gap, then let Flexbox decide where to wrap.

```css
main { display: flex; flex-wrap: wrap; gap: 10px; padding: 10px; }
video { height: 248px; aspect-ratio: auto; flex-grow: 1; object-fit: cover; }
```

The [demo script](docs/media/orbit/reflow.py) adds one `<video>` per input. The [native FFmpeg filter](#native-ffmpeg-filter-experimental) reads the dimensions from each stream. Swapping a file requires no HTML or CSS changes.

[Watch the demo](docs/media/orbit/reflow.mp4) · [Quick start](#quick-start) · [Supported syntax](#supported-syntax) · [Installation](#installation)

<details>
<summary>Change the output shape instead</summary>

![The same three clips expand in sync across landscape and portrait exports](docs/media/formats.webp)

[Landscape MP4](docs/media/triptych.mp4) · [Portrait MP4](docs/media/portrait.mp4) · [One HTML file](docs/media/triptych.html)

The same HTML lays out three clips in columns for landscape and rows for portrait. Each clip and its title share a grid cell.

</details>

## Examples

<details>
<summary>Compare three edits with and without liblayout</summary>

<table>
<tr>
<th width="33%">Night Shift</th>
<th width="33%">Light Atlas</th>
<th width="33%">Split Screen</th>
</tr>
<tr>
<td><a href="docs/media/ffmpeg/night-shift.mp4"><img src="docs/media/ffmpeg/night-shift.webp" alt="Night Shift with FFmpeg only"><br>FFmpeg only · MP4</a></td>
<td><a href="docs/media/ffmpeg/atlas.mp4"><img src="docs/media/ffmpeg/atlas.webp" alt="Light Atlas with FFmpeg only"><br>FFmpeg only · MP4</a></td>
<td><a href="docs/media/ffmpeg/lesson.mp4"><img src="docs/media/ffmpeg/lesson.webp" alt="Split Screen with FFmpeg only"><br>FFmpeg only · MP4</a></td>
</tr>
<tr>
<td valign="top">First shot’s right edge (x1)<pre>{
  "pts":"525/1000",
  "value":"106/1280",
  "easing":"ease-out"
}</pre><a href="docs/media/ffmpeg/pulse.ffgraph">Filter graph</a> · <a href="docs/media/ffmpeg/pulse.json">Keyframes</a></td>
<td valign="top">Inset’s left edge (x0)<pre>{
  "pts":"2040/1000",
  "value":"596/960",
  "easing":"ease-in-out"
}</pre><a href="docs/media/ffmpeg/atlas.ffgraph">Filter graph</a> · <a href="docs/media/ffmpeg/atlas.json">Keyframes</a></td>
<td valign="top">Moving divider (x1)<pre>{
  "pts":"2700/1000",
  "value":"675/960",
  "easing":"ease-in-out"
}</pre><a href="docs/media/ffmpeg/lesson.ffgraph">Filter graph</a> · <a href="docs/media/ffmpeg/lesson.json">Keyframes</a></td>
</tr>
<tr>
<td><a href="docs/media/orbit/night-shift.mp4"><img src="docs/media/orbit/night-shift.webp" alt="Night Shift with FFmpeg + liblayout"><br>FFmpeg + liblayout · MP4</a></td>
<td><a href="docs/media/atlas.mp4"><img src="docs/media/atlas.webp" alt="Light Atlas with FFmpeg + liblayout"><br>FFmpeg + liblayout · MP4</a></td>
<td><a href="docs/media/lesson.mp4"><img src="docs/media/lesson.webp" alt="Split Screen with FFmpeg + liblayout"><br>FFmpeg + liblayout · MP4</a></td>
</tr>
<tr>
<td valign="top">Move focus to shot two<pre>35% {
  grid-template-columns:
    1fr 10fr 1fr;
}</pre><a href="docs/media/orbit/pulse.html">HTML + CSS</a></td>
<td valign="top">Shrink to a 300px square<pre>17% {
  left: 596px;
  top: 54px;
  width: 300px;
  height: 300px;
  opacity: 1;
}</pre><a href="docs/media/atlas.html">HTML + CSS</a></td>
<td valign="top">Split the preview equally<pre>45% {
  grid-template-columns:
    1fr 1fr;
}</pre><a href="docs/media/lesson.html">HTML + CSS</a></td>
</tr>
</table>

</details>

<details>
<summary>FFmpeg commands</summary>

Use FFmpeg with `libplacebo_scene`, Vulkan and `drawtext`. Adjust the Windows font paths in the [filter graphs](docs/media/ffmpeg) if needed.

```sh
# Night Shift requires the NASA clips listed below.
python3 docs/media/orbit/render.py --ffmpeg-only footage night-shift-ffmpeg.mp4

cd docs/media/ffmpeg
ffmpeg -stream_loop 3 -i ../day.mp4 -stream_loop 3 -i ../tide.mp4 \
  -stream_loop 3 -i ../peaks.mp4 -stream_loop 3 -i ../night.mp4 \
  -stream_loop 3 -i ../eclipse.mp4 -/filter_complex atlas.ffgraph \
  -map "[out]" -c:v libx264 -crf 16 -pix_fmt yuv420p -movflags +faststart atlas-rebuilt.mp4

ffmpeg -stream_loop 1 -i ../day.mp4 -stream_loop 1 -i ../night.mp4 \
  -/filter_complex lesson.ffgraph -map "[out]" \
  -c:v libx264 -pix_fmt yuv420p -movflags +faststart lesson-rebuilt.mp4
```

</details>

<details>
<summary>01 · Rebuild Night Shift with NASA footage and original sound effects</summary>

Download the 720p H.264 versions of NASA's [Aurora Australis](https://science.nasa.gov/svs/iss-timelapse-aurora-australis/) and [West Coast of the Americas](https://science.nasa.gov/svs/iss-timelapse-west-coast-of-the-americas/) time lapses. The [render script](docs/media/orbit/render.py) checks both files, compiles five HTML scenes, cuts them into six shots and synthesizes the sound effects. It uses Python 3.10+, `layout` and FFmpeg on `PATH`. The original render used Impact and Consolas.

```sh
mkdir -p footage
curl -fL https://assets.science.nasa.gov/content/dam/science/cds/svs/a030000/a030100/a030179/iss029_aurora_20110917_720p.mp4 -o footage/iss029_aurora_20110917_720p.mp4
curl -fL https://assets.science.nasa.gov/content/dam/science/cds/svs/a030000/a030100/a030180/iss028_nighttime_20110819_720p.mp4 -o footage/iss028_nighttime_20110819_720p.mp4
python3 docs/media/orbit/render.py footage night-shift.mp4
```

[Opening titles](docs/media/orbit/titles.html) · [City layout](docs/media/orbit/cities.html) · [Rapid cuts](docs/media/orbit/pulse.html) · [Aurora reveal](docs/media/orbit/aurora.html) · [End card](docs/media/orbit/dawn.html)

</details>

<details>
<summary>02 · Recreate Light Atlas with the CLI and FFmpeg</summary>

From the repository root, [install the tools](#installation) and compile the scene. The compiler writes one PNG for each title or caption. Pass them to FFmpeg after the five video inputs. The three-second clips play four times each.

```sh
layout compile docs/media/atlas.html --size 960x540 --fps 25 -o atlas.json
ffmpeg -stream_loop 3 -i docs/media/day.mp4 \
  -stream_loop 3 -i docs/media/tide.mp4 \
  -stream_loop 3 -i docs/media/peaks.mp4 \
  -stream_loop 3 -i docs/media/night.mp4 \
  -stream_loop 3 -i docs/media/eclipse.mp4 \
  -loop 1 -framerate 25 -t 12 -i atlas.text0.png \
  -loop 1 -framerate 25 -t 12 -i atlas.text1.png \
  -loop 1 -framerate 25 -t 12 -i atlas.text2.png \
  -loop 1 -framerate 25 -t 12 -i atlas.text3.png \
  -loop 1 -framerate 25 -t 12 -i atlas.text4.png \
  -loop 1 -framerate 25 -t 12 -i atlas.text5.png \
  -filter_complex "[0:v][1:v][2:v][3:v][4:v][5:v][6:v][7:v][8:v][9:v][10:v]libplacebo_scene=w=960:h=540:fps=25:/scene=atlas.json[v]" \
  -map "[v]" -c:v libx264 -crf 16 -pix_fmt yuv420p -movflags +faststart atlas.mp4
```

Fonts can vary by system. Use a fresh output name when recompiling because the compiler preserves existing PNGs. The [native filter](#native-ffmpeg-filter-experimental) handles all six text layers internally.

</details>

<details>
<summary>03 · Rebuild Split Screen with the native filter</summary>

The [lesson](docs/media/lesson.html) uses Flexbox for the code column and Grid for the two videos. All three animations share the same five stops. The active code line brightens and slides right as the divider moves.

```sh
ffmpeg -stream_loop 1 -i docs/media/day.mp4 -stream_loop 1 -i docs/media/night.mp4 \
  -filter_complex "[0:v][1:v]layout=w=960:h=540:fps=25:/scene=docs/media/lesson.html[v]" \
  -map "[v]" -c:v libx264 -pix_fmt yuv420p -movflags +faststart lesson.mp4
```

</details>

## Quick start

Start with [two clips](docs/media/resize.mp4) and a single animation. The divider moves from a 2:1 split to equal widths in 400 ms.

[![A sunset and a moonlit landscape resize to equal widths.](docs/media/resize.webp)](docs/media/resize.mp4)

[examples/resize.html](examples/resize.html)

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

Run these commands from the repository root. You can replace the two MP4s with your own clips.

```sh
layout compile examples/resize.html --size 960x540 --fps 25 -o resize.json
ffmpeg -i docs/media/day.mp4 -i docs/media/night.mp4 \
  -filter_complex "[0:v][1:v]libplacebo_scene=w=960:h=540:fps=25:/scene=resize.json[v]" \
  -map "[v]" -c:v libx264 -pix_fmt yuv420p -movflags +faststart resize.mp4
```

FFmpeg connects videos in document order. Here `left` gets `[0:v]` and `right` gets `[1:v]`. Keep the canvas size and frame rate identical in both commands. The slash in `/scene=` tells FFmpeg to read the file.

## Supported syntax

Scenes use a subset of HTML and CSS. Write a well-formed UTF-8 fragment with one root element, quoted attributes and closed tags. Put CSS in a top-level `<style>` block or an inline `style` attribute.

| Feature | Supported syntax |
| --- | --- |
| Containers | `<main>`, `<section>`, `<div>` with `display: grid`, `flex` or `block` |
| Video | `<video input="camera" />`. Use a unique name for each input. Set `object-fit` to `contain` (default), `cover`, `fill`, `none` or `scale-down`. |
| Text | `<h1>`, `<h2>`, `<p>`, `<span>`, `<text>` with plain text. Set `font-family`, `font-size` in pixels and `color` (`#rrggbb`, `white` or `black`) directly on the layer. |
| Selectors | Element name, `.class`, `#id`, `*` and comma-separated lists. No descendant selectors or pseudo-classes. |
| Responsive layouts | `@media (orientation: portrait)` and `@media (orientation: landscape)`. Square canvases count as portrait. |
| Timeline | `start` and `stop` set output times on video or text. `seek` sets source time on video. Examples include `1.5s`, `400ms`, `12f` and `1/3`. |

<details>
<summary>Grid, Flexbox, sizing and positioning properties</summary>

| Group | Properties and examples |
| --- | --- |
| Grid | `grid-template-columns`, `grid-template-rows`, `grid-auto-flow`, `grid-column`, `grid-row`. Use tracks such as `2fr 1fr` or `repeat(3, 1fr)` and placements such as `1 / span 2`. Named lines and automatic repetition are unsupported. |
| Flexbox | `flex-direction`, `flex-wrap`, `flex-basis`, `flex-grow`, `flex-shrink`. The `flex` shorthand accepts one number. |
| Alignment | `align-items`, `align-self`, `align-content`, `justify-items`, `justify-self`, `justify-content` |
| Spacing | `gap`, `row-gap`, `column-gap`, `margin` and container `padding` |
| Dimensions | `width`, `height`, `min-width`, `min-height`, `max-width`, `max-height`, `aspect-ratio`. For `aspect-ratio: auto`, pass dimensions and sample aspect ratio with `--input camera=720x576@16/15`. |
| Position | `position`, `top`, `right`, `bottom`, `left` |
| Video and text layers | `z-index`, `opacity` (0–1) and `transform` with a single `translateX`, `translateY` or `translate` in pixels |

See [Grid](examples/grid.html), [Flexbox](examples/flex.html) and [text](examples/title.html) for complete scenes.

</details>

### Animation

Use `animation: name duration easing` and `@keyframes` with 2–64 distinct integer percentages. Include both endpoints, written as `from` and `to` or `0%` and `100%`.

- **Animatable properties** include `grid-template-columns`, `grid-template-rows`, `gap`, `padding`, `width`, `height`, `flex-grow`, `top`, `left`, `opacity` and `transform`. Text boxes must keep a fixed size.
- **Easing** supports `linear`, `ease`, `ease-in`, `ease-out`, `ease-in-out` and `cubic-bezier(...)` with all four values between 0 and 1.
- **Timing** is shared across animated elements. Use the same duration, easing and keyframe percentages. Repeat a value at consecutive keyframes to hold it, as in the [three-panel scene](docs/media/triptych.html).

For static layouts you can also write a [JSON node tree](examples/grid.json) with `style`, `children`, `input`, `text`, `start`, `stop` and `seek`. Style values are strings. JSON input has no `@keyframes` block. The compiler emits a separate libplacebo scene format.

## Installation

Download a matching archive from [Releases](https://github.com/yashikota/liblayout/releases) for Linux, macOS or Windows on x86_64 or ARM64. Verify it against `SHA256SUMS` and add its `bin` directory to `PATH`. Linux requires glibc and Fontconfig.

To build from source, install Rust and run the following from the repository root. On Linux, install `pkg-config` and Fontconfig development headers first.

```sh
cargo install --locked --path . --bin layout
```

Compiling scenes requires no GPU. Rendering the examples requires a Vulkan device and an FFmpeg build with `libplacebo_scene` and `libx264`. Check `ffmpeg -hide_banner -filters` and `ffmpeg -hide_banner -encoders` for those names.

## Native FFmpeg filter (experimental)

A [custom FFmpeg build](native/build.sh) can read the HTML directly, get dimensions from upstream filters and render titles inside the graph. With that build, render Light Atlas in one command.

```sh
ffmpeg -stream_loop 3 -i docs/media/day.mp4 \
  -stream_loop 3 -i docs/media/tide.mp4 \
  -stream_loop 3 -i docs/media/peaks.mp4 \
  -stream_loop 3 -i docs/media/night.mp4 \
  -stream_loop 3 -i docs/media/eclipse.mp4 \
  -filter_complex "[0:v][1:v][2:v][3:v][4:v]layout=w=960:h=540:fps=25:/scene=docs/media/atlas.html[v]" \
  -map "[v]" -c:v libx264 -crf 16 -pix_fmt yuv420p -movflags +faststart atlas-native.mp4
```

The `layout` filter must be enabled when building FFmpeg. Installing the CLI alone leaves your existing FFmpeg unchanged.

---

ISS photography courtesy of NASA.
