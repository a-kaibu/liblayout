//! Compile declarative video layouts into libplacebo Scene JSON.
#![cfg_attr(layout_fuzz, no_main)]
mod document;
mod ffi;
#[cfg(layout_fuzz)]
#[path = "../fuzz/target.rs"]
mod fuzz_target;
mod limits;
mod order;
mod paint;
mod style;
mod timing;

use anyhow::{Context, Result, ensure};
use document::{Document, Node};
pub use paint::Asset;
use paint::Painter;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use style::{Label, Resolved};
use taffy::prelude::*;
use timing::{Time, track};

#[derive(Clone, Copy, Debug)]
pub struct Canvas {
    pub width: u32,
    pub height: u32,
    pub fps: (u32, u32),
}
impl Canvas {
    pub fn validate(self) -> Result<Self> {
        let (n, d) = self.fps;
        ensure!(
            (1..=16384).contains(&self.width)
                && (1..=16384).contains(&self.height)
                && self.width * self.height <= 67_108_864,
            "invalid canvas dimensions"
        );
        ensure!(
            (1..=1_000_000).contains(&n) && (1..=1_000_000).contains(&d) && n >= d && n <= 240 * d,
            "invalid frame rate"
        );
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
struct Layer<'a> {
    node: &'a Node,
    rect: [u32; 4],
    properties: Resolved,
}

// Taffy stores positions and sizes as f32. The two ways to reach a grid
// boundary (x + width, next_x - gap) can land on opposite sides of 0.5.
// Use one tolerance per axis so integer gaps preserve the same tie decision.
fn round_edge(value: f32, axis: u32) -> f32 {
    let half = value.trunc() + 0.5;
    let tolerance = 4.0 * f32::EPSILON * axis as f32;
    if (value - half).abs() <= tolerance {
        half.round()
    } else {
        value.round()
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
        limits::work(&self.doc.root, steps.len())?;
        let mut painter = (self.inputs().len() > self.video_count()).then(Painter::new);
        let mut frames = Vec::new();
        for step in &steps {
            frames.push(self.layout(step.progress, metadata, &mut painter)?);
        }
        let mut layers = Vec::new();
        let mut assets = Vec::new();
        let mut total_pixels = 0;
        let mut starts_now = false;
        for name in self.inputs() {
            let layer = &frames[0][name];
            let props = &layer.properties;
            let mut rect = json!({});
            for (index, k) in ["x0", "y0", "x1", "y1"].iter().enumerate() {
                let side = if index % 2 == 0 {
                    self.canvas.width
                } else {
                    self.canvas.height
                };
                rect[k] = track(
                    &steps,
                    frames
                        .iter()
                        .map(|f| json!(format!("{}/{side}", f[name].rect[index])))
                        .collect(),
                );
            }
            let mut input = json!({"fit":props.fit,"dst_rect":rect});
            if props.z != 0 {
                input["z_index"] = json!(props.z);
            }
            if frames.iter().any(|f| f[name].properties.opacity != 1.) {
                input["params"] = json!({"transparency":track(&steps,frames.iter().map(|f|json!(1.-f[name].properties.opacity)).collect())});
            }
            let n = layer.node;
            let parse = |v: &str| {
                Time::parse(v, self.canvas.fps).with_context(|| format!("{name}: invalid time {v}"))
            };
            let start = n
                .start
                .as_deref()
                .map(parse)
                .transpose()?
                .unwrap_or(Time(0, 1));
            starts_now |= n.text.is_none() && start.0 == 0;
            if n.start.is_some() {
                input["start_pts"] = start.as_json();
            }
            if let Some(stop) = &n.stop {
                let end = parse(stop)?;
                ensure!(start.before(end), "{name}: stop must be later than start");
                input["stop_pts"] = end.as_json();
            }
            if let Some(seek) = &n.seek {
                input["seek_pts"] = parse(seek)?.as_json();
            }
            if let Some(label) = &props.label {
                let [x, y, r, b] = layer.rect;
                let (width, height) = (r - x, b - y);
                for f in &frames {
                    let [l, t, r, b] = f[name].rect;
                    ensure!(
                        width == r - l && height == b - t,
                        "{name}: resizing text during animation requires reflow"
                    );
                }
                total_pixels += width as u64 * height as u64;
                ensure!(total_pixels <= 8_388_608, "text assets exceed 8 megapixels");
                let rgba = painter
                    .as_mut()
                    .unwrap()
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

    fn layout(
        &self,
        k: u32,
        meta: &BTreeMap<String, Source>,
        painter: &mut Option<Painter>,
    ) -> Result<BTreeMap<String, Layer<'_>>> {
        struct Tree<'a> {
            t: TaffyTree<Label>,
            nodes: Vec<(NodeId, (&'a Node, Resolved))>,
        }
        impl<'a> Tree<'a> {
            fn add(
                &mut self,
                c: &'a Compiler,
                node: &'a Node,
                k: u32,
                meta: &BTreeMap<String, Source>,
                root: bool,
            ) -> Result<NodeId> {
                let props = c.doc.properties(node, k)?;
                let source = node.input.as_ref().and_then(|name| meta.get(name));
                let mut r = Resolved::parse(node, &props, source)?;
                if root {
                    r.style.size = Size {
                        width: length(c.canvas.width as f32),
                        height: length(c.canvas.height as f32),
                    };
                }
                let id = if let Some(label) = &r.label {
                    self.t
                        .new_leaf_with_context(r.style.clone(), label.clone())?
                } else {
                    let children = node
                        .children
                        .iter()
                        .map(|n| self.add(c, n, k, meta, false))
                        .collect::<Result<Vec<_>>>()?;
                    self.t.new_with_children(r.style.clone(), &children)?
                };
                if node.input.is_some() {
                    self.nodes.push((id, (node, r)));
                }
                Ok(id)
            }
        }
        let mut tree = Tree {
            t: TaffyTree::new(),
            nodes: Vec::new(),
        };
        tree.t.disable_rounding();
        let root = tree.add(self, &self.doc.root, k, meta, true)?;
        tree.t.compute_layout_with_measure(
            root,
            Size::MAX_CONTENT,
            |input, _, context, style| {
                taffy::compute_leaf_layout(
                    input,
                    style,
                    |_, _| 0.,
                    |known, space| match (context.as_deref(), painter.as_mut()) {
                        (Some(label), Some(p)) => p.measure(label, known, space),
                        _ => Size::ZERO,
                    },
                )
            },
        )?;
        let mut result = BTreeMap::new();
        for (id, (node, props)) in tree.nodes {
            let name = node.input.as_ref().unwrap();
            let size = tree.t.layout(id)?.size;
            let [mut x, mut y] = props.offset;
            let mut ancestor = Some(id);
            while let Some(a) = ancestor {
                let loc = tree.t.layout(a)?.location;
                x += loc.x;
                y += loc.y;
                ancestor = tree.t.parent(a);
            }
            let [l, r] = [x, x + size.width].map(|v| round_edge(v, self.canvas.width));
            let [t, b] = [y, y + size.height].map(|v| round_edge(v, self.canvas.height));
            ensure!(
                l >= 0.
                    && t >= 0.
                    && r <= self.canvas.width as f32
                    && b <= self.canvas.height as f32
                    && l < r
                    && t < b,
                "{} input {name} at {k}%: empty or out-of-canvas rectangle ({l},{t})..({r},{b})",
                node.location
            );
            result.insert(
                name.clone(),
                Layer {
                    node,
                    rect: [l as u32, t as u32, r as u32, b as u32],
                    properties: props,
                },
            );
        }
        Ok(result)
    }
}
