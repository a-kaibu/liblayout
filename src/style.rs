use crate::{
    Source,
    document::{Node, Props},
};
use anyhow::{Context, Result, bail, ensure};
use std::str::FromStr;
use taffy::{prelude::*, style::GridTemplateTracks};

#[derive(Clone, Debug)]
pub struct Label {
    pub content: String,
    pub size: f32,
    pub color: [u8; 3],
    pub family: String,
}
pub struct Resolved {
    pub style: Style,
    pub fit: String,
    pub z: i32,
    pub opacity: f32,
    pub offset: [f32; 2],
    pub label: Option<Label>,
}

fn px(v: &str) -> Result<f32> {
    let n = if v == "0" {
        0.
    } else {
        v.strip_suffix("px")
            .context("expected px")?
            .parse::<f32>()?
    };
    ensure!(n.is_finite() && n.abs() <= 65536., "invalid distance");
    Ok(n)
}

fn tracks(v: &str) -> Result<Vec<GridTemplateComponent<String>>> {
    let parsed: GridTemplateTracks<_, GridTemplateComponent<_>> =
        v.parse::<GridTemplateTracks<String, GridTemplateComponent<String>>>()?;
    ensure!(
        parsed.line_names.iter().all(Vec::is_empty),
        "named lines unsupported"
    );
    let mut total = 0usize;
    for t in &parsed.tracks {
        total += match t {
            GridTemplateComponent::Single(_) => 1,
            GridTemplateComponent::Repeat(r) => match r.count {
                RepetitionCount::Count(n) if n > 0 => n as usize * r.tracks.len(),
                _ => bail!("repeat requires a positive integer"),
            },
        }
    }
    ensure!((1..=128).contains(&total), "expected 1..128 tracks");
    Ok(parsed.tracks)
}

fn placement(v: &str) -> Result<Line<GridPlacement<String>>> {
    fn part(v: &str) -> Result<GridPlacement<String>> {
        let v = v.trim();
        if v != "auto" {
            let n: i32 = v.strip_prefix("span ").unwrap_or(v).parse()?;
            ensure!(
                n != 0 && (-128..=128).contains(&n) && (!v.starts_with("span ") || n > 0),
                "grid line out of range"
            );
        }
        Ok(v.parse()?)
    }
    let (a, b) = v.split_once('/').unwrap_or((v, "auto"));
    Ok(Line {
        start: part(a)?,
        end: part(b)?,
    })
}

fn spacing<T: FromStr + Copy>(v: &str) -> Result<Rect<T>>
where
    T::Err: std::error::Error + Send + Sync + 'static,
{
    let a = v
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<Vec<T>, _>>()?;
    let [top, right, bottom, left] = match a.as_slice() {
        [a] => [*a; 4],
        [a, b] => [*a, *b, *a, *b],
        [a, b, c] => [*a, *b, *c, *b],
        [a, b, c, d] => [*a, *b, *c, *d],
        _ => bail!("expected 1..4 lengths"),
    };
    Ok(Rect {
        top,
        right,
        bottom,
        left,
    })
}

fn color(v: &str) -> Result<[u8; 3]> {
    match v {
        "white" => Ok([255; 3]),
        "black" => Ok([0; 3]),
        _ => {
            let rgb = v.strip_prefix('#').context("expected #rrggbb")?;
            ensure!(rgb.is_ascii() && rgb.len() == 6, "expected #rrggbb");
            Ok([
                u8::from_str_radix(&rgb[..2], 16)?,
                u8::from_str_radix(&rgb[2..4], 16)?,
                u8::from_str_radix(&rgb[4..], 16)?,
            ])
        }
    }
}

impl Resolved {
    pub fn parse(node: &Node, props: &Props, meta: Option<&Source>) -> Result<Self> {
        let mut r = Self {
            style: Style {
                min_size: Size {
                    width: length(0.),
                    height: length(0.),
                },
                ..Default::default()
            },
            fit: if node.text.is_some() {
                "fill"
            } else {
                "contain"
            }
            .into(),
            z: 0,
            opacity: 1.,
            offset: [0.; 2],
            label: node.text.as_ref().map(|s| Label {
                content: s.clone(),
                size: 32.,
                color: [255; 3],
                family: String::new(),
            }),
        };
        for (name, v) in props {
            ensure!(
                v.len() <= 2048 && v.matches('(').count() <= 32,
                "property too complex"
            );
            r.apply(name, v, meta, node.input.is_some())
                .with_context(|| {
                    format!(
                        "{} {}: {name}: {v}",
                        node.location,
                        node.input.as_deref().unwrap_or("")
                    )
                })?;
        }
        Ok(r)
    }
    fn apply(&mut self, name: &str, v: &str, meta: Option<&Source>, leaf: bool) -> Result<()> {
        if !matches!(name, "transform" | "font-family" | "color") {
            crate::limits::css(v)?;
        }
        let s = &mut self.style;
        match name {
            "display" => {
                ensure!(
                    matches!(v, "grid" | "flex" | "block"),
                    "expected grid, flex or block"
                );
                s.display = v.parse()?;
            }
            "grid-template-columns" => s.grid_template_columns = tracks(v)?,
            "grid-template-rows" => s.grid_template_rows = tracks(v)?,
            "grid-auto-flow" => s.grid_auto_flow = v.parse()?,
            "grid-column" => s.grid_column = placement(v)?,
            "grid-row" => s.grid_row = placement(v)?,
            "flex-direction" => s.flex_direction = v.parse()?,
            "flex-wrap" => s.flex_wrap = v.parse()?,
            "flex-basis" => s.flex_basis = v.parse()?,
            "flex" | "flex-grow" | "flex-shrink" => {
                let n: f32 = v.parse()?;
                ensure!((0.0..=10000.).contains(&n), "invalid flex factor");
                if name == "flex-shrink" {
                    s.flex_shrink = n
                } else {
                    s.flex_grow = n
                }
                if name == "flex" {
                    s.flex_basis = length(0.);
                    s.flex_shrink = 1.;
                }
            }
            "align-items" => s.align_items = v.parse()?,
            "align-self" => s.align_self = Some(v.parse()?),
            "justify-items" => s.justify_items = v.parse()?,
            "justify-self" => s.justify_self = Some(v.parse()?),
            "justify-content" => s.justify_content = v.parse()?,
            "align-content" => s.align_content = v.parse()?,
            "gap" => {
                let parts = v.split_whitespace().collect::<Vec<_>>();
                ensure!((1..=2).contains(&parts.len()), "expected 1..2 gap values");
                s.gap = Size {
                    height: parts[0].parse()?,
                    width: parts.last().unwrap().parse()?,
                };
            }
            "row-gap" => s.gap.height = v.parse()?,
            "column-gap" => s.gap.width = v.parse()?,
            "padding" if !leaf => s.padding = spacing(v)?,
            "margin" => s.margin = spacing(v)?,
            "width" => s.size.width = v.parse()?,
            "height" => s.size.height = v.parse()?,
            "min-width" => s.min_size.width = v.parse()?,
            "min-height" => s.min_size.height = v.parse()?,
            "max-width" => s.max_size.width = v.parse()?,
            "max-height" => s.max_size.height = v.parse()?,
            "position" => s.position = v.parse()?,
            "top" => s.inset.top = v.parse()?,
            "bottom" => s.inset.bottom = v.parse()?,
            "left" => s.inset.left = v.parse()?,
            "right" => s.inset.right = v.parse()?,
            "aspect-ratio" => {
                let ratio = if v == "auto" {
                    meta.context("supply upstream dimensions and SAR for intrinsic ratio")?
                        .ratio()?
                } else {
                    let (x, y) = v.split_once('/').unwrap_or((v, "1"));
                    x.trim().parse::<f32>()? / y.trim().parse::<f32>()?
                };
                ensure!(
                    (1. / 4096.0..=4096.0).contains(&ratio),
                    "invalid aspect ratio"
                );
                s.aspect_ratio = Some(ratio);
            }
            "object-fit" if leaf => {
                self.fit = match v {
                    "contain" | "cover" | "fill" => v,
                    "none" => "place",
                    "scale-down" => "scale_down",
                    _ => bail!("invalid object-fit"),
                }
                .into();
            }
            "z-index" if leaf => {
                self.z = v.parse()?;
                ensure!((-32768..=32767).contains(&self.z), "invalid z-index");
            }
            "opacity" if leaf => {
                self.opacity = v.parse()?;
                ensure!((0.0..=1.0).contains(&self.opacity), "expected 0..1");
            }
            "transform" if leaf => {
                self.offset = if v == "none" {
                    [0.; 2]
                } else {
                    let (op, arg) = v
                        .strip_suffix(')')
                        .and_then(|s| s.split_once('('))
                        .context("expected translate")?;
                    match op {
                        "translateX" => [px(arg.trim())?, 0.],
                        "translateY" => [0., px(arg.trim())?],
                        "translate" => {
                            let (x, y) = arg.split_once(',').unwrap_or((arg, "0"));
                            [px(x.trim())?, px(y.trim())?]
                        }
                        _ => bail!("only translate, translateX and translateY are supported"),
                    }
                }
            }
            "font-size" | "font-family" | "color" => {
                let t = self
                    .label
                    .as_mut()
                    .context("text properties require a text element")?;
                match name {
                    "font-size" => {
                        t.size = px(v)?;
                        ensure!((1.0..=192.).contains(&t.size), "font size outside 1..192px");
                    }
                    "font-family" => t.family = v.trim_matches(['\'', '"']).into(),
                    _ => t.color = color(v)?,
                }
            }
            "animation" => {}
            _ => bail!("unsupported property on this element"),
        }
        Ok(())
    }
}

#[test]
fn compact_lengths_preserve_values_and_calc_pointers() {
    use taffy::style::{CalcHandle, CompactLength};

    // Exercise the runtime constructors, including the tag-only path.
    let value = std::hint::black_box(0.375_f32);
    let px = CompactLength::length(value);
    let percent = CompactLength::percent(value);
    assert_eq!(px.value().to_bits(), value.to_bits());
    assert_eq!(percent.value().to_bits(), value.to_bits());
    assert_ne!(px.tag(), percent.tag());
    assert!(CompactLength::auto().is_auto());

    // Taffy reserves the low three bits of real handles for its calc tags.
    #[repr(align(8))]
    struct Aligned(u32);
    let data = Aligned(42);
    let handle = CalcHandle::from_ptr(std::ptr::from_ref(&data).cast());
    for length in [
        CompactLength::calc(handle),
        CompactLength::fit_content_calc(handle),
    ] {
        let ptr = length.calc_value().ptr().cast::<Aligned>();
        assert_eq!(ptr, std::ptr::from_ref(&data));
        // SAFETY: the original, aligned allocation is live and only read here.
        // Reading through the recovered pointer lets Miri verify its provenance.
        assert_eq!(unsafe { (*ptr).0 }, data.0);
    }
}
