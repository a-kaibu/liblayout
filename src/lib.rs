//! Compile declarative video layouts into libplacebo Scene JSON.
#![cfg_attr(layout_fuzz, no_main)]
/// ABI version and input limits from include/liblayout.h.
pub mod abi {
    include!(concat!(env!("OUT_DIR"), "/abi.rs"));
}
mod bounds;
mod document;
mod ffi;
#[cfg(layout_fuzz)]
#[path = "../fuzz/target.rs"]
mod fuzz_target;
mod limits;
mod order;
mod paint;
mod style;
mod time_math;
mod timing;

use anyhow::{Context, Result, ensure};
use document::{Document, Node};
pub use paint::Asset;
use paint::Painter;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use style::{Label, Resolved};
use taffy::prelude::*;
use timing::{Step, track};

#[derive(Clone, Copy, Debug)]
pub struct Canvas {
    pub width: u32,
    pub height: u32,
    pub fps: (u32, u32),
}
impl Canvas {
    pub fn validate(self) -> Result<Self> {
        ensure!(
            bounds::valid_canvas(self.width, self.height),
            "invalid canvas dimensions"
        );
        ensure!(time_math::valid_rate(self.fps), "invalid frame rate");
        Ok(self)
    }
}

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Source {
    pub width: u32,
    pub height: u32,
    pub sar_num: u32,
    pub sar_den: u32,
}
impl Source {
    fn ratio(self) -> Result<f32> {
        ensure!(
            self.width > 0 && self.height > 0 && self.sar_den > 0 && self.sar_num > 0,
            "invalid input metadata"
        );
        Ok(self.width as f32 * self.sar_num as f32 / (self.height as f32 * self.sar_den as f32))
    }
}

pub struct Compiler {
    doc: Document,
    canvas: Canvas,
}
pub struct Output {
    pub scene: Value,
    pub assets: Vec<Asset>,
    pub layout_passes: usize,
}
// Only geometry and opacity vary between layout passes.
struct Sample {
    rect: [u32; 4],
    opacity: f32,
}

impl Sample {
    fn size(&self) -> (u32, u32) {
        let [l, t, r, b] = self.rect;
        (r - l, b - t)
    }
}

struct Layer<'a> {
    node: &'a Node,
    fit: &'static str,
    z: i32,
    label: Option<Label>,
    samples: Vec<Sample>,
}

impl Layer<'_> {
    fn scene_input(&self, canvas: Canvas, steps: &[Step]) -> Value {
        let mut rect = json!({});
        let axes = [
            ("x0", canvas.width),
            ("y0", canvas.height),
            ("x1", canvas.width),
            ("y1", canvas.height),
        ];
        for (i, (key, side)) in axes.into_iter().enumerate() {
            let edges = self
                .samples
                .iter()
                .map(|sample| Value::String(format!("{}/{side}", sample.rect[i])));
            rect[key] = track(steps, edges);
        }
        let mut input = json!({"fit":self.fit,"dst_rect":rect});
        if self.z != 0 {
            input["z_index"] = json!(self.z);
        }
        if self.samples.iter().any(|s| s.opacity != 1.) {
            let transparency = self.samples.iter().map(|s| json!(1. - s.opacity));
            input["params"] = json!({"transparency": track(steps, transparency)});
        }
        input
    }
}

impl Compiler {
    pub fn parse(source: &str, canvas: Canvas) -> Result<Self> {
        Ok(Self {
            doc: Document::parse(source, canvas.validate()?)?,
            canvas,
        })
    }
    /// Video pads in declaration order, then generated text inputs.
    pub fn inputs(&self) -> &[String] {
        &self.doc.inputs
    }
    pub fn video_count(&self) -> usize {
        self.doc.videos
    }

    pub fn compile(&self, metadata: &BTreeMap<String, Source>) -> Result<Output> {
        for (key, source) in metadata {
            source
                .ratio()
                .with_context(|| format!("invalid metadata for {key}"))?;
            ensure!(
                self.inputs()[..self.video_count()].contains(key),
                "unknown video input {key}"
            );
        }
        let steps = self.doc.steps(self.canvas.fps)?;
        self.doc.work.check(steps.len())?;
        let mut painter = None;
        let mut tracks = BTreeMap::new();
        for step in &steps {
            self.layout(step.progress, metadata, &mut painter, &mut tracks)?;
        }
        let mut layers = Vec::new();
        let mut assets = Vec::new();
        let mut total_pixels = 0;
        let mut starts_now = false;
        for name in self.inputs() {
            let layer = &tracks[name.as_str()];
            let mut input = layer.scene_input(self.canvas, &steps);
            starts_now |= layer.node.write_times(name, self.canvas.fps, &mut input)?;
            if let Some(label) = &layer.label {
                let (width, height) = layer.samples[0].size();
                ensure!(
                    layer.samples.iter().all(|s| s.size() == (width, height)),
                    "{name}: resizing text during animation requires reflow"
                );
                total_pixels = bounds::add_text_pixels(total_pixels, width, height)
                    .context("text assets exceed 8 megapixels")?;
                let rgba = painter
                    .get_or_insert_with(Painter::new)
                    .draw(label, width, height)
                    .with_context(|| format!("text {name}"))?;
                assets.push(Asset {
                    width,
                    height,
                    rgba,
                });
            }
            layers.push(input);
        }
        ensure!(starts_now, "at least one video must start at zero");
        Ok(Output {
            scene: json!({"inputs":layers}),
            assets,
            layout_passes: steps.len(),
        })
    }

    fn layout<'a>(
        &'a self,
        k: u32,
        meta: &BTreeMap<String, Source>,
        painter: &mut Option<Painter>,
        tracks: &mut BTreeMap<&'a str, Layer<'a>>,
    ) -> Result<()> {
        let mut tree = Tree {
            doc: &self.doc,
            meta,
            progress: k,
            taffy: TaffyTree::new(),
            nodes: Vec::new(),
        };
        tree.taffy.disable_rounding();
        let root = tree.add(&self.doc.root, Some(self.canvas))?;
        tree.taffy.compute_layout_with_measure(
            root,
            Size::MAX_CONTENT,
            |input, _, context, style| {
                taffy::compute_leaf_layout(
                    input,
                    style,
                    |_, _| 0.,
                    |known, space| match context.as_deref() {
                        Some(label) => painter
                            .get_or_insert_with(Painter::new)
                            .measure(label, known, space),
                        None => Size::ZERO,
                    },
                )
            },
        )?;
        for (id, name, node, props) in tree.nodes {
            let size = tree.taffy.layout(id)?.size;
            let [mut x, mut y] = props.offset;
            let mut ancestor = Some(id);
            while let Some(a) = ancestor {
                let loc = tree.taffy.layout(a)?.location;
                x += loc.x;
                y += loc.y;
                ancestor = tree.taffy.parent(a);
            }
            let [l, r] = [x, x + size.width].map(|v| bounds::round_edge(v, self.canvas.width));
            let [t, b] = [y, y + size.height].map(|v| bounds::round_edge(v, self.canvas.height));
            let rect = bounds::rectangle([l, t, r, b], self.canvas.width, self.canvas.height)
                .with_context(|| format!(
                    "{} input {name} at {k}%: empty or out-of-canvas rectangle ({l},{t})..({r},{b})",
                    node.location
                ))?;
            let layer = tracks.entry(name).or_insert_with(|| Layer {
                node,
                fit: props.fit,
                z: props.z,
                label: props.label,
                samples: Vec::new(),
            });
            layer.samples.push(Sample {
                rect,
                opacity: props.opacity,
            });
        }
        Ok(())
    }
}

struct Tree<'a, 'm> {
    doc: &'a Document,
    meta: &'m BTreeMap<String, Source>,
    progress: u32,
    taffy: TaffyTree<Label>,
    nodes: Vec<(NodeId, &'a str, &'a Node, Resolved)>,
}
impl<'a> Tree<'a, '_> {
    fn add(&mut self, node: &'a Node, canvas: Option<Canvas>) -> Result<NodeId> {
        let props = self.doc.properties(node, self.progress)?;
        let source = node.input.as_ref().and_then(|name| self.meta.get(name));
        let mut r = Resolved::parse(node, &props, source)?;
        if let Some(canvas) = canvas {
            r.style.size = Size {
                width: length(canvas.width as f32),
                height: length(canvas.height as f32),
            };
        }
        let style = std::mem::take(&mut r.style);
        let id = if let Some(label) = &r.label {
            self.taffy.new_leaf_with_context(style, label.clone())?
        } else {
            let children = node
                .children
                .iter()
                .map(|n| self.add(n, None))
                .collect::<Result<Vec<_>>>()?;
            self.taffy.new_with_children(style, &children)?
        };
        if let Some(name) = &node.input {
            self.nodes.push((id, name, node, r));
        }
        Ok(id)
    }
}
