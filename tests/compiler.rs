use liblayout::{Canvas, Compiler, Output, Source};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn canvas(w: u32, h: u32) -> Canvas {
    Canvas {
        width: w,
        height: h,
        fps: (30000, 1001),
    }
}
fn compile(doc: &str, w: u32, h: u32) -> Output {
    Compiler::parse(doc, canvas(w, h))
        .unwrap()
        .compile(&BTreeMap::new())
        .unwrap()
}
fn assert_fails(doc: &str) {
    assert!(
        Compiler::parse(doc, canvas(960, 540))
            .and_then(|d| d.compile(&BTreeMap::new()))
            .is_err(),
        "accepted {doc}"
    );
}
#[test]
fn reference_grid() {
    let expected: Value = serde_json::from_str(include_str!("fixtures/scene.json")).unwrap();
    for doc in [
        include_str!("../examples/grid.json"),
        include_str!("../examples/grid.html"),
    ] {
        let out = compile(doc, 960, 540);
        assert_eq!(out.scene, expected);
        assert_eq!(out.layout_passes, 1);
        assert!(out.assets.is_empty());
    }
}

#[test]
fn responsive() {
    for (w, h) in [(1920, 1080), (1080, 1920), (1080, 1080)] {
        let s = compile(include_str!("../examples/grid.html"), w, h).scene;
        let a = &s["inputs"][0]["dst_rect"];
        let b = &s["inputs"][1]["dst_rect"];
        if w > h {
            assert_eq!(a["y0"], b["y0"]);
            assert_ne!(a["x0"], b["x0"]);
        } else {
            assert_eq!(a["x0"], b["x0"]);
            assert_ne!(a["y0"], b["y0"]);
        }
    }
}

#[test]
fn nested_flex_and_fractional_edges() {
    let doc = r#"<main style="display:grid;grid-template-columns:repeat(3,1fr);padding:1px">
      <video input="a"/><video input="b"/>
      <div style="display:flex;flex-direction:column;padding:3px">
      <video input="c" style="flex:1"/><video input="d" style="flex:1"/>
      </div></main>"#;
    let s = compile(doc, 1002, 502).scene;
    let inputs = s["inputs"].as_array().unwrap();
    let rect = |i: usize| &inputs[i]["dst_rect"];
    assert_eq!(rect(0)["x1"], rect(1)["x0"]);
    assert_eq!(rect(1)["x1"], "668/1002");
    assert_eq!(rect(2)["x0"], "671/1002");
    assert_eq!(rect(3)["y1"], "498/502");
    assert_eq!(rect(2)["y1"], rect(3)["y0"]);
    assert_eq!(
        compile(include_str!("../examples/flex.html"), 960, 540).scene["inputs"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
}

#[test]
fn timing_and_shared_column() {
    let out = compile(include_str!("../examples/resize.html"), 960, 540);
    let inputs = &out.scene["inputs"];
    let edge = &inputs[0]["dst_rect"]["x1"];
    assert_eq!(*edge, inputs[1]["dst_rect"]["x0"]);
    assert_eq!(edge[0]["easing"], "linear");
    assert_eq!(edge[1]["value"], "480/960");
    assert!(edge[1].get("easing").is_none());
    let doc = r#"<main style="display:grid;grid-template-columns:1fr 1fr"><video input="cam" start="1f" stop="2.5s" seek="1/2"/><video input="other"/></main>"#;
    let s = compile(doc, 640, 360).scene;
    assert_eq!(s["inputs"][0]["start_pts"], "1001/30000");
    assert_eq!(s["inputs"][0]["stop_pts"], "25/10");
}

#[test]
fn exact_timestamp_limits_reach_scene_json() {
    let doc = "<video input='a' stop='86400.000000s' seek='86400000ms'/>";
    let out = compile(doc, 16_384, 4_096);
    let video = &out.scene["inputs"][0];
    assert_eq!(video["stop_pts"], "86400000000/1000000");
    assert_eq!(video["seek_pts"], "86400000/1000");
    assert_eq!(video["dst_rect"]["x1"], "16384/16384");
    assert_eq!(video["dst_rect"]["y1"], "4096/4096");
    for stop in [
        "86400.000001s",
        "86400001ms",
        "4294967295f",
        "9223372036854775807/1",
    ] {
        assert_fails(&format!("<video input='a' stop='{stop}'/>"));
    }
    let animation =
        include_str!("../examples/resize.html").replace("400ms", "1000000000000/1000000ms");
    let out = compile(&animation, 960, 540);
    assert_eq!(
        out.scene["inputs"][0]["dst_rect"]["x1"][1]["pts"],
        "100000000000000/100000000000"
    );
}

#[test]
fn upstream_sar() {
    let doc = r#"<main style="display:flex;align-items:start">
        <video input="a" style="aspect-ratio:auto;height:180px"/>
        <video input="b" style="flex:1;height:180px"/></main>"#;
    assert_fails(doc);
    let s = Compiler::parse(doc, canvas(960, 540))
        .unwrap()
        .compile(&BTreeMap::from([(
            "a".into(),
            Source {
                width: 480,
                height: 360,
                sar_num: 4,
                sar_den: 3,
            },
        )]))
        .unwrap()
        .scene;
    assert_eq!(s["inputs"][0]["dst_rect"]["x1"], "320/960");
}

#[test]
fn validation() {
    for doc in [
        r#"<div><video input="a"/><video input="a"/></div>"#,
        r#"<video input="v" style="animation: missing 2s"/>"#,
        r#"<main style="display:grid;grid-template-columns:repeat(999,1fr)"><video input="v"/></main>"#,
        r#"<video input="v" style="filter:blur(2px)"/>"#,
        r#"<video input="v" style="opacity:1.2"/>"#,
        r#"<video input="v" style="transform:translateY(1px)"/>"#,
        r#"<video input="v" stop="1" start="2"/>"#,
        r#"<video input="v" src="file.mp4"/>"#,
        r#"<script>alert()</script>"#,
        r#"{"input":"x","unknown":1}"#,
        r#"<main><video input="a"/></main>"#,
    ] {
        assert_fails(doc)
    }
    assert!(Compiler::parse("<video input='x'/>", canvas(0, 720)).is_err());
}

#[test]
fn css_and_inline_priority() {
    let doc = r#"<style>#cam{object-fit:cover}.c{object-fit:contain} video{opacity:0.25}</style>
      <video input="cam" class="c" id="cam" style="opacity:0.5"/>"#;
    let s = compile(doc, 960, 540).scene;
    assert_eq!(s["inputs"][0]["fit"], "cover");
    assert_eq!(s["inputs"][0]["params"], json!({"transparency":0.5}));
}

#[test]
fn japanese_reflow() {
    let doc = include_str!("../examples/title.html");
    let wide = compile(doc, 1440, 720);
    let small = compile(doc, 960, 540);
    assert_eq!(small.assets.len(), 1);
    assert!(small.assets[0].height > wide.assets[0].height);
    assert_ne!(
        wide.scene["inputs"][1]["dst_rect"]["y0"],
        small.scene["inputs"][1]["dst_rect"]["y0"]
    );
    assert_eq!(small.assets[0].width, 296);
    assert_eq!(small.layout_passes, 2);
    assert!(small.assets[0].png().unwrap().starts_with(b"\x89PNG"));
}

#[test]
fn half_pixel_boundaries_keep_the_exact_gap_on_both_axes() {
    let children = (0..12)
        .map(|i| format!("<video input='v{i}'/>"))
        .collect::<String>();
    for (axis, before, after) in [("columns", "x1", "x0"), ("rows", "y1", "y0")] {
        let doc = format!(
            "<main style='display:grid;grid-template-{axis}:repeat(12,1fr);gap:22px;padding:31px'>{children}</main>"
        );
        let s = compile(&doc, 491, 491).scene;
        assert_eq!(s["inputs"][5]["dst_rect"][before], "235/491");
        assert_eq!(s["inputs"][6]["dst_rect"][after], "257/491");
    }
}

#[test]
fn cascade_keeps_source_order_within_specificity() {
    let doc = r#"<style>
        #cam {object-fit:cover}
        .z, .a {object-fit:fill; opacity:0.25}
        video {opacity:0.75; z-index:2}
        * {z-index:1}
        @media (orientation:landscape) { .a {opacity:0.5} }
        .z {opacity:0.125}
    </style><video input="a" id="cam" class="z a"/>"#;
    let scene = compile(doc, 960, 540).scene;
    let input = &scene["inputs"][0];
    assert_eq!(input["fit"], "cover");
    assert_eq!(input["z_index"], 2);
    assert_eq!(input["params"]["transparency"], 0.875);
}

#[test]
fn shared_clock_sorts_offsets_and_compares_exact_durations() {
    let doc = r#"<style>
        @keyframes fade {to {opacity:1} 50% {opacity:0.25} from {opacity:0}}
        @keyframes grow {0% {width:20px} 100% {width:60px} 50% {width:40px}}
    </style>
    <main style="display:flex">
      <video input="z" style="animation:grow 1s linear"/>
      <video input="a" style="flex:1;animation:fade 1000ms linear"/>
    </main>"#;
    let out = compile(doc, 100, 100);
    let inputs = &out.scene["inputs"];
    assert_eq!(out.layout_passes, 3);
    assert_eq!(inputs[0]["dst_rect"]["x1"], inputs[1]["dst_rect"]["x0"]);
    assert_eq!(inputs[0]["dst_rect"]["x1"][1]["value"], "40/100");
    assert_eq!(inputs[1]["dst_rect"]["y1"], "100/100");
    assert_eq!(
        inputs[1]["params"]["transparency"],
        json!([
            {"pts":"0/100","value":1.0,"easing":"linear"},
            {"pts":"50/100","value":0.75,"easing":"linear"},
            {"pts":"100/100","value":0.0}
        ])
    );
    for invalid in [
        doc.replace("1000ms", "1001ms"),
        doc.replace("1000ms linear", "1s ease"),
        doc.replacen("50%", "51%", 1),
        doc.replace("from", "100%"),
        doc.replace("from", "10%"),
        doc.replace("opacity:0.25", "z-index:2"),
    ] {
        assert_fails(&invalid);
    }
}
