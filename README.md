# liblayout

liblayout lets you use HTML and CSS to arrange and animate video clips and text in FFmpeg.

| | Night Shift | Light Atlas | Split Screen |
| --- | :---: | :---: | :---: |
| FFmpeg only | ![Night Shift](docs/media/ffmpeg/night-shift.webp) | ![Light Atlas](docs/media/ffmpeg/atlas.webp) | ![Split Screen](docs/media/ffmpeg/lesson.webp) |
| Filters + JSON | [**641 lines**](docs/night-shift-ffmpeg.md) | [**631 lines**](docs/atlas-ffmpeg.md) | [**133 lines**](docs/lesson-ffmpeg.md) |
| FFmpeg + liblayout | ![Night Shift](docs/media/orbit/night-shift.webp) | ![Light Atlas](docs/media/atlas.webp) | ![Split Screen](docs/media/lesson.webp) |
| HTML + CSS | [**160 lines**](docs/night-shift-liblayout.md) | [**295 lines**](docs/media/atlas.html) | [**43 lines**](docs/media/lesson.html) |

## Automatic layout

The same CSS automatically rearranges clips when you add a video or switch one to portrait.

| 4 clips | 5 clips | 5 clips, one in portrait |
| :---: | :---: | :---: |
| ![Two clips per row](docs/media/orbit/wall-0.webp) | ![Clip 05 joins the bottom row](docs/media/orbit/wall-1.webp) | ![Clip 03 moves up next to 02](docs/media/orbit/wall-2.webp) |

```css
main { display: flex; flex-wrap: wrap; gap: 10px; padding: 10px; }
video { height: 248px; aspect-ratio: auto; flex-grow: 1; object-fit: cover; }
```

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
