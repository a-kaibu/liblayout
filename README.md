# liblayout

[![Linux CI](https://github.com/yashikota/liblayout/actions/workflows/tests.yml/badge.svg?branch=main)](https://github.com/yashikota/liblayout/actions/workflows/tests.yml)

**Write the layout once. Let FFmpeg render it at different sizes.** liblayout turns HTML/CSS or [JSON](examples/grid.json) into a `libplacebo_scene` graph. Describe how clips share space and where captions belong. The compiler calculates the rectangles at each keyframe.

[Quick start](#quick-start) · [Supported syntax](#supported-syntax) · [Installation](#installation) · [Native filter](#native-ffmpeg-filter-experimental)

## Examples

Night Shift features ISS photography courtesy of NASA.

Each column shows the same edit rendered twice. Open a preview for the full MP4. The code under each video shows the same keyframe in both versions.

<table>
<tr>
<th width="33%">01 · Night Shift<br>15s · Trailer</th>
<th width="33%">02 · Light Atlas<br>12s · Picture in picture</th>
<th width="33%">03 · Split Screen<br>6s · Code tutorial</th>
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

**Read the first column.** At 35% of a 1.5-second cut, the first shot ends at pixel 106. The FFmpeg scene sets that edge at 525 ms and starts the next shot at pixel 112. In CSS, `gap: 6px` and the three column weights determine both edges. Change the gap once and the compiler updates every shot.

<details>
<summary>How we matched the renders and how to run the FFmpeg-only versions</summary>

Both versions use the same footage, cuts, easing, resolution, frame rate and duration. The [shared Python script](docs/media/orbit/render.py) for Night Shift assembles the shots and synthesizes the same sound effects for both versions.

The FFmpeg-only renders use an unmodified FFmpeg build with `libplacebo_scene`, Vulkan and `drawtext`. The [graphs and scene files](docs/media/ffmpeg) specify the rectangles and text layers directly. The liblayout renders use the CLI for Night Shift and the native filter for the other two. Text rasterization and pixel rounding can differ. We compared all 900 frame pairs and verified that the decoded trailer audio matches.

Run these commands from the repository root. The graphs use Windows font paths. Adjust `fontfile` in the `.ffgraph` files on other systems. For Night Shift, download the two clips listed in the rebuild instructions below first.

```sh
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

## What does liblayout add to FFmpeg?

FFmpeg can render all three edits. For a fixed split with two equal-height videos, `hstack` is enough. The extra work starts when the split moves, captions have to follow the clips, and you need both landscape and portrait exports.

**Try one change.** In [this three-panel scene](docs/media/triptych.html), each clip expands in turn. Change `gap: 12px` to `gap: 24px`. At 960×540 the middle clip moves **left** at the start and **right** when it expands. Its title stays 22 pixels inside the clip at every keyframe.

| Horizontal position | 12px gap | 24px gap |
| --- | ---: | ---: |
| Middle clip at the start | 571px | 569px |
| Its title | 593px | 591px |
| Middle clip at 33% | 206px | 214px |
| Its title | 228px | 236px |

The title and video share a grid cell. Their relationship is defined once.

```css
section { display: grid; grid-template-columns: 1fr; grid-template-rows: 1fr; }
video, h1 { grid-column: 1; grid-row: 1; }
h1 { align-self: end; margin: 0px 0px 16px 22px; z-index: 1; }
```

**Now export a vertical version.** The same file uses an orientation query to switch from animated columns to animated rows. The clips, captions and timing are shared. Change only the output dimensions when rendering.

![The same three clips expand in sync across landscape and portrait exports](docs/media/formats.webp)

[Landscape MP4](docs/media/triptych.mp4) · [Portrait MP4](docs/media/portrait.mp4) · [One HTML file](docs/media/triptych.html)

<details>
<summary>Compare the same 400 ms resize in FFmpeg and CSS</summary>

For the [quick start](#quick-start) below, a 960px canvas starts with a 640px left panel and ends with a 480px one. This [handwritten FFmpeg graph](tests/fixtures/resize.ffgraph) uses the `libplacebo` filter to calculate each input's position and width from the output time.

```text
[slide][cam]libplacebo=inputs=2:w=960:h=540:fps=25:
    pos_x='idx*(640-160*min(ot/0.4,1))':pos_y=0:
    pos_w='if(idx,320+160*min(ot/0.4,1),640-160*min(ot/0.4,1))':
    pos_h=540:fit_mode=cover:format=yuv420p[composed]
```

With liblayout, specify the ratios and duration. Doubling the canvas width changes the divider's path from 640 → 480 to 1280 → 960. The CSS stays the same.

```css
main { display: grid; animation: resize 400ms linear; }
@keyframes resize {
  from { grid-template-columns: 2fr 1fr; }
  to   { grid-template-columns: 1fr 1fr; }
}
```

You can also write FFmpeg expressions that depend on the canvas size, or write the scene JSON directly. liblayout handles Grid and Flexbox layout, text shaping and keyframe generation. FFmpeg handles trimming, compositing, audio and encoding.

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
