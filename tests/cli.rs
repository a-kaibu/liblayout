use serde_json::Value;
use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Output, Stdio},
};

fn compile(dir: &Path, doc: &str, extra: &[&str]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_layout"))
        .current_dir(dir)
        .args(["compile", "-", "--size", "960x540", "--fps", "30000/1001"])
        .args(extra)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(doc.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn stdin_to_stdout_keeps_diagnostics_separate() {
    let dir = tempfile::tempdir().unwrap();
    let result = compile(dir.path(), include_str!("../examples/grid.html"), &[]);
    assert!(result.status.success(), "{:?}", result.stderr);
    let expected: Value = serde_json::from_str(include_str!("../research/scene.json")).unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&result.stdout).unwrap(),
        expected
    );
    let log = String::from_utf8(result.stderr).unwrap();
    assert!(log.contains("fps=30000/1001 layout_passes=1"));
    assert!(log.contains("input[0] slide\ninput[1] cam"));
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn source_metadata_is_validated_and_used() {
    let dir = tempfile::tempdir().unwrap();
    let doc = "<main style='display:flex;align-items:start'><video input='a' style='height:180px;aspect-ratio:auto'/><video input='b' style='height:180px;flex:1'/></main>";
    let ok = compile(dir.path(), doc, &["--input", "a=480x360@4/3"]);
    assert!(ok.status.success());
    let scene: Value = serde_json::from_slice(&ok.stdout).unwrap();
    assert_eq!(scene["inputs"][0]["dst_rect"]["x1"], "320/960");
    for (args, message) in [
        (vec![], "supply upstream dimensions"),
        (vec!["--input", "c=480x360"], "unknown video input c"),
        (
            vec!["--input", "a=1x1", "--input", "a=2x2"],
            "duplicate metadata for a",
        ),
        (vec!["--input", "a=480x360@4/0"], "positive ratio"),
    ] {
        let err = compile(dir.path(), doc, &args);
        assert!(!err.status.success() && err.stdout.is_empty());
        assert!(String::from_utf8_lossy(&err.stderr).contains(message));
    }
}

#[test]
fn text_export_matches_input_order_and_png_dimensions() {
    let dir = tempfile::tempdir().unwrap();
    let doc = include_str!("../examples/title.html");
    let result = compile(dir.path(), doc, &["-o", "見出し 1.json"]);
    assert!(result.status.success() && result.stdout.is_empty());
    let scene: Value =
        serde_json::from_slice(&fs::read(dir.path().join("見出し 1.json")).unwrap()).unwrap();
    assert_eq!(scene["inputs"].as_array().unwrap().len(), 3);
    let input = fs::File::open(dir.path().join("見出し 1.text0.png")).unwrap();
    let mut decoder = png::Decoder::new(input).read_info().unwrap();
    let mut pixels = vec![0; decoder.output_buffer_size()];
    let frame = decoder.next_frame(&mut pixels).unwrap();
    assert_eq!(frame.color_type, png::ColorType::Rgba);
    assert_eq!(frame.width, 296);
    let log = String::from_utf8(result.stderr).unwrap();
    assert!(
        log.contains(&format!(
            "input[2] title 296x{} 見出し 1.text0.png",
            frame.height
        )),
        "{log}"
    );
    let (rgba, _) = pixels.as_chunks::<4>();
    assert!(rgba.iter().any(|p| p[3] != 0));
    assert!(rgba.iter().any(|p| p[3] == 0));
}
