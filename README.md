# liblayout

One CSS layout adapts to different clip counts and aspect ratios in FFmpeg.

| 4 clips | 5 clips | Clip 02 in portrait |
| :---: | :---: | :---: |
| ![Two clips per row](docs/media/orbit/wall-0.webp) | ![Clip 05 joins the bottom row](docs/media/orbit/wall-1.webp) | ![Clip 03 moves up next to 02](docs/media/orbit/wall-2.webp) |

```css
main { display: flex; flex-wrap: wrap; gap: 10px; padding: 10px; }
video { height: 248px; aspect-ratio: auto; flex-grow: 1; object-fit: cover; }
```

## Landscape and portrait

![The same three clips expand in sync across landscape and portrait exports](docs/media/formats.webp)

[Landscape MP4](docs/media/triptych.mp4) · [Portrait MP4](docs/media/portrait.mp4) · [One HTML file](docs/media/triptych.html)

## FFmpeg vs. FFmpeg + liblayout

| Night Shift | Light Atlas | Split Screen |
| :---: | :---: | :---: |
| <a href="docs/media/ffmpeg/night-shift.mp4"><img src="docs/media/ffmpeg/night-shift.webp" alt="Night Shift with FFmpeg only"><br>FFmpeg only</a> | <a href="docs/media/ffmpeg/atlas.mp4"><img src="docs/media/ffmpeg/atlas.webp" alt="Light Atlas with FFmpeg only"><br>FFmpeg only</a> | <a href="docs/media/ffmpeg/lesson.mp4"><img src="docs/media/ffmpeg/lesson.webp" alt="Split Screen with FFmpeg only"><br>FFmpeg only</a> |
| <a href="docs/media/ffmpeg/pulse.ffgraph">Graph</a> · <a href="docs/media/ffmpeg/pulse.json">Keyframes</a> | <a href="docs/media/ffmpeg/atlas.ffgraph">Graph</a> · <a href="docs/media/ffmpeg/atlas.json">Keyframes</a> | <a href="docs/media/ffmpeg/lesson.ffgraph">Graph</a> · <a href="docs/media/ffmpeg/lesson.json">Keyframes</a> |
| <a href="docs/media/orbit/night-shift.mp4"><img src="docs/media/orbit/night-shift.webp" alt="Night Shift with FFmpeg + liblayout"><br>FFmpeg + liblayout</a> | <a href="docs/media/atlas.mp4"><img src="docs/media/atlas.webp" alt="Light Atlas with FFmpeg + liblayout"><br>FFmpeg + liblayout</a> | <a href="docs/media/lesson.mp4"><img src="docs/media/lesson.webp" alt="Split Screen with FFmpeg + liblayout"><br>FFmpeg + liblayout</a> |
| <a href="docs/media/orbit/pulse.html">HTML + CSS</a> | <a href="docs/media/atlas.html">HTML + CSS</a> | <a href="docs/media/lesson.html">HTML + CSS</a> |

## Quick start

[Install liblayout](docs/guide.md#installation) and run the [two-clip example](examples/resize.html).

```sh
layout compile examples/resize.html --size 960x540 --fps 25 -o resize.json
ffmpeg -i docs/media/day.mp4 -i docs/media/night.mp4 \
  -filter_complex "[0:v][1:v]libplacebo_scene=w=960:h=540:fps=25:/scene=resize.json[v]" \
  -map "[v]" -c:v libx264 -pix_fmt yuv420p -movflags +faststart resize.mp4
```

## Supported syntax

| Feature | Syntax |
| --- | --- |
| Containers | `main`, `section`, `div` |
| Video | `<video input="camera" />`, `object-fit`, `aspect-ratio` |
| Text | `h1`, `h2`, `p`, `span`, `text`, `font-family`, `font-size`, `color` |
| Selectors | Element, `.class`, `#id`, `*`, comma-separated lists |
| Display | `grid`, `flex`, `block` |
| Grid | `grid-template-columns`, `grid-template-rows`, `grid-auto-flow`, `grid-column`, `grid-row` |
| Flexbox | `flex-direction`, `flex-wrap`, `flex-basis`, `flex-grow`, `flex-shrink` |
| Alignment | `align-items`, `align-self`, `align-content`, `justify-items`, `justify-self`, `justify-content` |
| Spacing | `gap`, `row-gap`, `column-gap`, `margin` and container `padding` |
| Dimensions | `width`, `height`, `min-width`, `min-height`, `max-width`, `max-height`, `aspect-ratio` |
| Position | `position`, `top`, `right`, `bottom`, `left` |
| Orientation | `@media (orientation: portrait)`, `@media (orientation: landscape)` |
| Layers | `z-index`, `opacity`, `translate`, `translateX`, `translateY` |
| Animation | `animation`, `@keyframes`, easing |
| Timeline | `start`, `stop`, `seek` |
| Static scenes | [JSON](examples/grid.json) |

[Full syntax reference](docs/guide.md#supported-syntax)

---

ISS photography courtesy of NASA.
