//! Properties of the public compiler API. Keep minimal failing inputs under version control.
use liblayout::{Canvas, Compiler, Source};
use proptest::{prelude::*, test_runner::FileFailurePersistence};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn canvas(width: u32, height: u32) -> Canvas {
    Canvas {
        width,
        height,
        fps: (30000, 1001),
    }
}

fn fraction(value: &Value) -> (u64, u64) {
    let (a, b) = value.as_str().unwrap().split_once('/').unwrap();
    let denominator = b.parse().unwrap();
    assert_ne!(denominator, 0);
    (a.parse().unwrap(), denominator)
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct("tests/properties.regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn animated_grid_shares_edges_and_exact_keyframe_times(
        unit in 24u32..=512, pct in 1u32..100, duration in 1u32..=60_000,
    ) {
        let html = format!("<style>
            main {{ display:grid; animation:shift {duration}ms linear }}
            @keyframes shift {{
                from {{ grid-template-columns:1fr 2fr }}
                {pct}% {{ grid-template-columns:1fr 1fr }}
                to {{ grid-template-columns:2fr 1fr }}
            }}
            </style><main><video input='a'/><video input='b'/></main>");
        let w = 6 * unit;
        let out = Compiler::parse(&html, canvas(w, 360)).unwrap().compile(&BTreeMap::new()).unwrap();
        let layers = &out.scene["inputs"];
        let edge = &layers[0]["dst_rect"]["x1"];
        prop_assert_eq!(edge, &layers[1]["dst_rect"]["x0"]);
        prop_assert_eq!(edge.as_array().unwrap().len(), 3);
        for (i, progress) in [0, pct, 100].into_iter().enumerate() {
            let (n, d) = fraction(&edge[i]["pts"]);
            prop_assert_eq!(n * 100_000, d * u64::from(duration) * u64::from(progress));
            let expected = u64::from(unit) * (2 + i as u64);
            prop_assert_eq!(fraction(&edge[i]["value"]), (expected, u64::from(w)));
        }
    }

    #[test]
    fn grid_tiles_content_without_crossing_gaps(
        cols in 1u32..=12, content in 144u32..=4096, gap in 0u32..=32, padding in 0u32..=32,
    ) {
        let width = 2 * padding + (cols - 1) * gap + content;
        let videos = (0..cols).map(|i|format!("<video input='v{i}'/>")).collect::<String>();
        let doc = format!("<main style='display:grid;grid-template-columns:repeat({cols},1fr);gap:{gap}px;padding:{padding}px'>{videos}</main>");
        let model = Compiler::parse(&doc, canvas(width, 360)).unwrap();
        let out = model.compile(&BTreeMap::new()).unwrap();
        let layers = out.scene["inputs"].as_array().unwrap();
        prop_assert_eq!(layers.len(), cols as usize);
        let mut next = u64::from(padding);
        for (i, layer) in layers.iter().enumerate() {
            let rect = &layer["dst_rect"];
            let (left, d) = fraction(&rect["x0"]);
            let (right, e) = fraction(&rect["x1"]);
            prop_assert_eq!((d,e), (width.into(),width.into()));
            prop_assert_eq!(left, next);
            // Exact reference: half-pixel ties round up, using integer arithmetic.
            let i = i as u32;
            let right_edge = padding + i * gap + (2 * (i + 1) * content + cols) / (2 * cols);
            prop_assert_eq!(right, u64::from(right_edge));
            prop_assert!(right > left);
            prop_assert!(((right-left)*u64::from(cols)).abs_diff(content.into()) < cols.into());
            next = right + u64::from(gap);
        }
        prop_assert_eq!(next, u64::from(width - padding + gap));
    }

    #[test]
    fn flex_json_and_html_agree_even_when_names_sort_differently(
        first in 1u32..=8, second in 1u32..=8, width in 128u32..=1920, height in 120u32..=1080,
    ) {
        let html = format!("<main style='display:flex'><video input='z' style='flex:{first};object-fit:cover'/><video input='a' style='flex:{second}'/></main>");
        let spec = json!({"style":{"display":"flex"},"children":[
            {"input":"z","style":{"flex":first.to_string(),"object-fit":"cover"}},
            {"input":"a","style":{"flex":second.to_string()}}
        ]});
        let size = canvas(width, height);
        let a = Compiler::parse(&html, size).unwrap();
        let b = Compiler::parse(&spec.to_string(), size).unwrap();
        prop_assert_eq!(a.inputs(), ["z","a"]);
        prop_assert_eq!(a.inputs(), b.inputs());
        let out = a.compile(&BTreeMap::new()).unwrap().scene;
        prop_assert_eq!(&out["inputs"][0]["fit"], "cover");
        prop_assert_eq!(&out["inputs"][1]["fit"], "contain");
        prop_assert_eq!(out, b.compile(&BTreeMap::new()).unwrap().scene);
    }

    #[test]
    fn frame_times_keep_the_exact_rate(frame in 1u64..=100_000, fps in 1u32..=120, den in 1u32..=1001) {
        let num = fps * den + 1;
        let size = Canvas {fps:(num,den), ..canvas(960,540)};
        let doc = format!("<video input='a' stop='{frame}f'/>");
        let result = Compiler::parse(&doc, size).unwrap().compile(&BTreeMap::new());
        if frame * u64::from(den) > 86400 * u64::from(num) {
            prop_assert!(result.is_err());
        } else {
            let (p,q) = fraction(&result.unwrap().scene["inputs"][0]["stop_pts"]);
            prop_assert_eq!(p * u64::from(num), frame * u64::from(den) * q);
        }
    }

    #[test]
    fn equivalent_sample_aspect_ratios_produce_identical_layouts(
        w in 80u32..=480, scale in 1u32..=32, sar in 1u32..=4
    ) {
        let doc = "<main style='display:flex;align-items:start'><video input='a' style='height:100px;aspect-ratio:auto'/><video input='b' style='flex:1;height:100px'/></main>";
        let c = Compiler::parse(doc, canvas(2048, 256)).unwrap();
        let render = |k| c.compile(&BTreeMap::from([("a".into(), Source {
            width:w, height:100, sar_num:sar*k, sar_den:k,
        })])).unwrap().scene;
        let original = render(1);
        prop_assert_eq!(fraction(&original["inputs"][0]["dst_rect"]["x1"]), (u64::from(w*sar), 2048));
        prop_assert_eq!(original, render(scale));
    }
}
