//! Historical reference graphs. No liblayout build or input videos required.
#[path = "common/process.rs"]
mod process;
#[path = "../tools/vulkan.rs"]
mod vulkan;
use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
};

const GRID: &str = include_str!("fixtures/grid.ffgraph");
const RESIZE: &str = include_str!("fixtures/resize.ffgraph");
const PRE: &str = "[0:v]crop=480:360[slide];[1:v]hflip[cam]";
const SCENE: &str = "[slide][cam]libplacebo_scene=w=960:h=540:fps=25:/scene=scene.json[composed]";

fn render(
    graph: &str,
    rate: u32,
    duration: &str,
    split: bool,
    raw: bool,
    anamorphic: bool,
) -> Vec<u8> {
    let scene = graph == SCENE;
    let default = if scene && cfg!(windows) {
        PathBuf::from(env::var_os("LOCALAPPDATA").unwrap_or_default())
            .join("liblayout/tools/ffmpeg-2026-12-24-git-2e805fa820-full_build/bin/ffmpeg.exe")
    } else {
        "ffmpeg".into()
    };
    let exe = env::var_os(if scene {
        "LAYOUT_FFMPEG"
    } else {
        "LAYOUT_REFERENCE"
    })
    .map(PathBuf::from)
    .unwrap_or(default);
    let mut cmd = Command::new(exe.canonicalize().unwrap_or(exe));
    if scene || graph.contains("libplacebo=") {
        vulkan::configure(&mut cmd);
    }
    cmd.args(["-nostdin", "-v", "error"]);
    let width = if scene { 480 } else { 640 };
    let marks = if raw && scene {
        ",drawbox=x=86:y=0:w=8:h=ih:c=white:t=fill,drawbox=x=0:y=76:w=iw:h=8:c=white:t=fill"
    } else {
        ""
    };
    for source in [
        format!("red:s={width}x360:r=25:d=1"),
        format!("blue:s=360x640:r={rate}:d={duration}"),
    ] {
        cmd.args(["-f", "lavfi", "-i", &format!("color={source}{marks}")]);
    }
    let pre = if anamorphic {
        PRE.replace("[slide]", ",setsar=4/3[slide]")
    } else {
        PRE.into()
    };
    let post = if scene {
        "[composed]null[out]"
    } else {
        "[composed]scale=480:270[out]"
    };
    if split {
        cmd.args(["-filter_complex", &pre]);
        match graph {
            GRID => cmd.args(["-/filter_complex", "grid.ffgraph"]),
            RESIZE => cmd.args(["-/filter_complex", "resize.ffgraph"]),
            _ => cmd.args(["-filter_complex", graph]),
        };
        cmd.args(["-filter_complex", post]);
    } else {
        cmd.args(["-filter_complex", &format!("{pre};{};{post}", graph.trim())]);
    }
    cmd.args([
        "-map",
        "[out]",
        "-fps_mode",
        "passthrough",
        "-enc_time_base",
        "filter",
    ]);
    if !scene {
        cmd.args(["-pix_fmt", "yuv420p"]);
    }
    if scene && raw {
        cmd.args(["-frames:v", "1", "-pix_fmt", "rgb24"]);
    }
    cmd.args(["-f", if raw { "rawvideo" } else { "framecrc" }, "-"]);
    process::run(Path::new("tests/fixtures"), &mut cmd, false)
}

fn timeline(data: &[u8], size: &str) -> Vec<(i64, i64)> {
    let text = std::str::from_utf8(data).unwrap();
    assert!(text.contains(size) && text.contains("#sar 0: 1/1"));
    let (a, b) = text
        .lines()
        .find_map(|s| s.strip_prefix("#tb 0: "))
        .unwrap()
        .trim()
        .split_once('/')
        .unwrap();
    let (a, b) = (a.parse::<i64>().unwrap(), b.parse::<i64>().unwrap());
    text.lines()
        .filter(|s| s.starts_with("0,"))
        .map(|s| {
            (
                a * s.split(',').nth(2).unwrap().trim().parse::<i64>().unwrap(),
                b,
            )
        })
        .collect()
}

fn compare(graph: &str, rate: u32, duration: &str, name: &str) {
    let size = if graph == SCENE { "960x540" } else { "480x270" };
    let [a, b] = [false, true]
        .map(|split| timeline(&render(graph, rate, duration, split, false, false), size));
    assert!(!a.is_empty() && !b.is_empty());
    if graph == SCENE && duration == "1" {
        assert!(a.iter().copied().eq((0..25).map(|i| (i, 25))));
    }
    let equal = a.len() == b.len() && a.iter().zip(&b).all(|(&(p, q), &(r, s))| p * s == r * q);
    println!(
        "{name} {duration}s: single={} {:?} split={} {:?} equal={equal}",
        a.len(),
        a.last(),
        b.len(),
        b.last()
    );
}

fn yuv(data: &[u8], frame: usize, x: usize, y: usize) -> char {
    let offset = frame * 480 * 270 * 3 / 2;
    let uv = offset + y / 2 * 240 + x / 2;
    match (
        data[offset + y * 480 + x],
        data[uv + 129600],
        data[uv + 162000],
    ) {
        (_, 0..=134, 181..) => 'r',
        (_, 181.., 0..=149) => 'b',
        (0..=24, 124..=132, 124..=132) => 'k',
        _ => '?',
    }
}

#[test]
#[ignore = "requires a full reference FFmpeg build"]
fn legacy_grid() {
    let data = render(GRID, 25, "0.6", false, false, false);
    let pts = timeline(&data, "480x270");
    assert_eq!(pts.len(), 15);
    for (i, (p, q)) in pts.into_iter().enumerate() {
        assert_eq!(p * 25, i as i64 * q);
    }
    let reference = GRID.replace(
        "[ll_left][ll_right]xstack=inputs=2:layout=0_0|616_0:fill=black",
        "[ll_left]pad=616:492:0:0:color=black[ref];[ref][ll_right]hstack=inputs=2",
    );
    assert_ne!(reference, GRID);
    assert_eq!(data, render(&reference, 25, "0.6", false, false, false));
    let raw = render(GRID, 25, "0.6", false, true, false);
    for (t, x, y, color) in [
        (0, 4, 120, 'k'),
        (0, 100, 16, 'k'),
        (0, 100, 34, 'r'),
        (0, 100, 120, 'r'),
        (0, 314, 120, 'k'),
        (14, 400, 120, 'b'),
        (14, 476, 120, 'k'),
    ] {
        assert_eq!(yuv(&raw, t, x, y), color);
    }
    let raw = render(GRID, 25, "0.6", false, true, true);
    assert_eq!((yuv(&raw, 0, 100, 34), yuv(&raw, 0, 100, 120)), ('k', 'r'));
    compare(GRID, 25, "0.6", "shortest");
    compare(&GRID.replace("shortest=1", "shortest=0"), 25, "0.6", "hold");
    compare(GRID, 30, "1", "mixed");
}

#[test]
#[ignore = "requires libplacebo and Vulkan"]
fn legacy_resize() {
    let raw = render(RESIZE, 25, "1", false, true, false);
    for (t, x, c) in [
        (0, 280, 'r'),
        (10, 280, 'b'),
        (10, 100, 'r'),
        (10, 400, 'b'),
    ] {
        assert_eq!(yuv(&raw, t, x, 120), c);
    }
    for duration in ["1", "0.6"] {
        compare(RESIZE, 25, duration, "resize");
    }
}

#[test]
#[ignore = "requires libplacebo_scene and Vulkan"]
fn scene_crosshairs() {
    let data = render(SCENE, 25, "1", false, true, false);
    assert_eq!(data.len(), 960 * 540 * 3);
    let pixel = |x: usize, y: usize| {
        let i = (y * 960 + x) * 3;
        match data[i..i + 3] {
            [156..=255, 156..=255, 156..=255] => 'w',
            [151..=255, _, 0..=99] => 'r',
            [0..=99, _, 151..=255] => 'b',
            _ => '?',
        }
    };
    let row: Vec<_> = (0..960).map(|x| pixel(x, 320)).collect();
    let [left, right] = [230, 710].map(|x| (0..540).map(|y| pixel(x, y)).collect::<Vec<_>>());
    let span = |line: &[char], color: char, begin: usize, end: usize| {
        let a = line.iter().position(|&v| v == color).unwrap();
        let b = line.iter().rposition(|&v| v == color).unwrap() + 1;
        assert!(
            a.abs_diff(begin) <= 1 && b.abs_diff(end) <= 1,
            "{color}: {a}..{b}"
        );
    };
    span(&row, 'r', 24, 616);
    span(&row, 'b', 640, 936);
    span(&left, 'r', 48, 492);
    span(&right, 'b', 24, 516);
    span(&row[..616], 'w', 130, 140);
    span(&row[640..], 'w', 219, 225);
    span(&left, 'w', 142, 152);
    span(&right, 'w', 69, 76);
    for duration in ["1", "0.6"] {
        compare(SCENE, 25, duration, "scene");
    }
}
