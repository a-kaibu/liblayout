//! Regression tests for this project's document limits, CLI and error handling.
use liblayout::{
    Canvas, Compiler,
    abi::{MAX_DOC_BYTES, MAX_LAYERS},
};
use std::{collections::BTreeMap, fs, process::Command};

fn canvas() -> Canvas {
    Canvas {
        width: 960,
        height: 540,
        fps: (25, 1),
    }
}

fn reject(doc: &str) {
    assert!(
        Compiler::parse(doc, canvas())
            .and_then(|c| c.compile(&BTreeMap::new()))
            .is_err(),
        "accepted {:?}",
        doc.chars().take(100).collect::<String>()
    );
}

#[test]
fn bounds_before_layout() {
    // Leading BOM and trailing whitespace count towards the raw byte limit.
    let mut source = String::from("\u{feff}<video input='v'/>");
    source.push_str(&" ".repeat(MAX_DOC_BYTES - source.len()));
    assert!(Compiler::parse(&source, canvas()).is_ok());
    source.push(' ');
    assert!(Compiler::parse(&source, canvas()).is_err());
    reject(&format!(
        "{}<video input='x'/>{}",
        "<div>".repeat(12),
        "</div>".repeat(12)
    ));
    reject(&format!(
        "{}{}{}",
        r#"{"children":["#.repeat(12),
        r#"{"input":"x"}"#,
        "]}".repeat(12)
    ));
    let layers = |n| {
        format!(
            "<div>{}</div>",
            (0..n)
                .map(|i| format!("<video input='v{i}'/>"))
                .collect::<String>()
        )
    };
    assert!(Compiler::parse(&layers(MAX_LAYERS), canvas()).is_ok());
    assert!(Compiler::parse(&layers(MAX_LAYERS + 1), canvas()).is_err());
    reject(&format!(
        "<main><video input='v'/><p>{}</p></main>",
        "a".repeat(4097)
    ));
    for (w, h, fps) in [
        (u32::MAX, 1, (25, 1)),
        (16384, 16384, (25, 1)),
        (1, 1, (1, 0)),
        (1, 1, (241, 1)),
        (1, 1, (0, 0)),
    ] {
        assert!(
            Compiler::parse(
                "<video input='v'/>",
                Canvas {
                    width: w,
                    height: h,
                    fps
                }
            )
            .is_err()
        );
    }
}

#[test]
fn expansion_limits() {
    let many = (0..512).map(|_| "video").collect::<Vec<_>>().join(",");
    reject(&format!(
        "<style>{many}{{color:{};width:{};}}</style><video input='v'/>",
        "a".repeat(1500),
        "1".repeat(1500)
    ));
    let keys = (0..=62)
        .chain([100])
        .map(|i| format!("{i}%{{gap:1px}}"))
        .collect::<String>();
    let nodes = (0..40)
        .map(|i| format!("<video input='v{i}'/>"))
        .collect::<String>();
    let doc = format!(
        "<style>@keyframes k{{{keys}}}</style><main style='animation:k 1s linear'>{nodes}</main>"
    );
    let compiler = Compiler::parse(&doc, canvas()).unwrap();
    assert!(
        compiler
            .compile(&BTreeMap::new())
            .err()
            .unwrap()
            .to_string()
            .contains("work limit")
    );
}

#[test]
fn declarative_only() {
    for doc in [
        "<!DOCTYPE main><video input='v'/>",
        "<video xmlns='urn:test' input='v'/>",
        "<video input='v' onclick='run()'/>",
        "<video input='v' src='https://example.invalid'/>",
        "<style>@import 'remote.css';</style><video input='v'/>",
        "<video input='v' style='background:url(local)'/>",
        "<main><p seek='1'>abc</p><video input='v'/></main>",
        "<video input='v'/>\0",
        "<video input='v' stop='5ss'/>",
        "<video input='v' seek='86401s'/>",
        "<video input='v' stop='1/0'/>",
        "<video input='v' start='1s'/>",
        "<video input='v' style='opacity:NaN'/>",
        "<video input='v' style='width:1e40px'/>",
        "<video input='v' style='grid-row:span -12'/>",
        "<video input='v' style='grid-column:129'/>",
        "<video input='v' style='grid-template-columns:repeat(128,1fr 1fr)'/>",
        "<video input='v' style='aspect-ratio:1/0'/>",
        "<video input='v' style='z-index:2147483647'/>",
        "<video input='v' style='transform:translateY(infpx)'/>",
    ] {
        reject(doc);
    }
}

#[test]
fn invalid_outputs_do_not_replace_files() {
    let dir = tempfile::tempdir().unwrap();
    let run = |name: &str| {
        Command::new(env!("CARGO_BIN_EXE_layout"))
            .current_dir(dir.path())
            .args([
                "compile", "in.html", "--size", "960x540", "--fps", "25", "-o", name,
            ])
            .output()
            .unwrap()
    };
    let path = |name: &str| dir.path().join(name);
    fs::write(path("a.json"), b"original").unwrap();
    for bytes in [
        b"<script/>".as_slice(),
        &[0xff],
        b"{",
        &vec![b' '; MAX_DOC_BYTES + 1],
    ] {
        fs::write(path("in.html"), bytes).unwrap();
        let result = run("a.json");
        assert_eq!(result.status.code(), Some(1));
        assert!(result.stdout.is_empty());
        assert_eq!(fs::read(path("a.json")).unwrap(), b"original");
    }
    fs::write(path("in.html"), "<video input='v'/>").unwrap();
    assert!(!run("in.html").status.success());
    assert_eq!(
        fs::read_to_string(path("in.html")).unwrap(),
        "<video input='v'/>"
    );
    fs::write(path("in.html"), "<main style='display:grid;grid-template-rows:auto 1fr'><p>Title</p><video input='v'/></main>").unwrap();
    fs::write(path("a.text0.png"), b"keep").unwrap();
    assert!(!run("a.json").status.success());
    assert_eq!(fs::read(path("a.text0.png")).unwrap(), b"keep");
    assert_eq!(fs::read(path("a.json")).unwrap(), b"original");
}

#[test]
fn valid_grid_invariants_across_sizes() {
    for cols in 2..=8 {
        let nodes = (0..cols)
            .map(|i| format!("<video input='v{i}'/>"))
            .collect::<String>();
        let doc = format!(
            "<main style='display:grid;grid-template-columns:repeat({cols},1fr)'>{nodes}</main>"
        );
        for width in 127..=163 {
            let c = Compiler::parse(&doc, Canvas { width, ..canvas() }).unwrap();
            let output = c.compile(&BTreeMap::new()).unwrap();
            let mut left = format!("0/{width}");
            for input in output.scene["inputs"].as_array().unwrap() {
                let rect = &input["dst_rect"];
                assert_eq!(rect["x0"], left);
                left = rect["x1"].as_str().unwrap().to_string();
            }
            assert_eq!(left, format!("{width}/{width}"));
        }
    }
}

#[test]
fn matching_rules_and_text_are_charged_before_layout() {
    // Repeated selectors still consume the expansion budget when they share declarations.
    let selectors = vec!["*"; 256].join(",");
    let doc = format!("<style>{selectors}{{width:1px}}</style><video input='v'/>");
    let error = Compiler::parse(&doc, canvas()).err().unwrap();
    assert!(error.to_string().contains("too many matching rules"));
    let text = "x".repeat(4096);
    let doc = format!("<main><video input='v'/><p>{text}</p><p>{text}</p><p>x</p></main>");
    let compiler = Compiler::parse(&doc, canvas()).unwrap();
    let error = compiler.compile(&BTreeMap::new()).err().unwrap();
    assert!(error.to_string().contains("text work limit"));
}
