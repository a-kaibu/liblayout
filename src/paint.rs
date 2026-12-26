use crate::style::Label;
use anyhow::{Context, Result, ensure};
use parley::{
    FontContext, FontFamily, Layout, LayoutContext, LineHeight, PositionedLayoutItem, StyleProperty,
};
use swash::{
    FontRef,
    scale::{Render, ScaleContext, Source},
};
use taffy::prelude::{AvailableSpace, Size};

pub struct Painter {
    fonts: FontContext,
    layout: LayoutContext<()>,
    scale: ScaleContext,
}

impl Painter {
    pub fn new() -> Self {
        Self {
            fonts: FontContext::new(),
            layout: LayoutContext::new(),
            scale: ScaleContext::new(),
        }
    }
    fn shape(&mut self, label: &Label, width: Option<f32>) -> Layout<()> {
        let mut builder = self
            .layout
            .ranged_builder(&mut self.fonts, &label.content, 1., true);
        builder.push_default(StyleProperty::FontSize(label.size));
        builder.push_default(LineHeight::Absolute((label.size * 1.3).ceil()));
        if !label.family.is_empty() {
            builder.push_default(StyleProperty::FontFamily(FontFamily::Source(
                label.family.as_str().into(),
            )));
        }
        let mut layout = builder.build(&label.content);
        layout.break_all_lines(width.map(|n| n.max(1.)));
        layout
    }

    pub fn measure(
        &mut self,
        label: &Label,
        known: Size<Option<f32>>,
        available: Size<AvailableSpace>,
    ) -> Size<f32> {
        let max_width = known.width.or(match available.width {
            AvailableSpace::MaxContent => None,
            AvailableSpace::MinContent => Some(1.),
            AvailableSpace::Definite(n) => Some(n),
        });
        let buffer = self.shape(label, max_width);
        let (w, h) = (buffer.width(), buffer.height());
        Size {
            width: known.width.unwrap_or(w.ceil()),
            height: known.height.unwrap_or(h.ceil()),
        }
    }

    pub fn draw(&mut self, label: &Label, width: u32, height: u32) -> Result<Vec<u8>> {
        let mut pixels = vec![0; width as usize * height as usize * 4];
        let buffer = self.shape(label, Some(width as f32));
        ensure!(
            buffer.height() <= height as f32 + 1.,
            "text overflows its height"
        );
        let [r, g, b] = label.color;
        let render = Render::new(&[Source::Outline]);
        for line in buffer.lines() {
            for item in line.items() {
                let PositionedLayoutItem::GlyphRun(glyphs) = item else {
                    continue;
                };
                let run = glyphs.run();
                let data = run.font();
                let font = FontRef::from_index(data.data.as_ref(), data.index as usize)
                    .context("invalid system font")?;
                let mut scaler = self
                    .scale
                    .builder(font)
                    .size(run.font_size())
                    .normalized_coords(run.normalized_coords().iter().map(|v| v.to_bits()))
                    .build();
                for glyph in glyphs.positioned_glyphs() {
                    ensure!(
                        glyph.id != 0,
                        "missing glyph; install a suitable system font"
                    );
                    let Some(image) = render.render(&mut scaler, u16::try_from(glyph.id)?) else {
                        continue;
                    };
                    let pos = image.placement;
                    let x = glyph.x.round() as i64 + pos.left as i64;
                    let y = glyph.y.round() as i64 - pos.top as i64;
                    ensure!(
                        image.data.len() == pos.width as usize * pos.height as usize,
                        "invalid glyph mask"
                    );
                    for row in 0..pos.height {
                        let dy = y + i64::from(row);
                        if !(0..i64::from(height)).contains(&dy) {
                            continue;
                        }
                        for col in 0..pos.width {
                            let dx = x + i64::from(col);
                            if !(0..i64::from(width)).contains(&dx) {
                                continue;
                            }
                            let a = u16::from(image.data[(row * pos.width + col) as usize]);
                            let i = (dy as usize * width as usize + dx as usize) * 4;
                            let alpha = a + u16::from(pixels[i + 3]) * (255 - a) / 255;
                            pixels[i..i + 4].copy_from_slice(&[r, g, b, alpha as u8]);
                        }
                    }
                }
            }
        }
        ensure!(
            pixels.as_chunks::<4>().0.iter().any(|p| p[3] > 0),
            "text rendered no visible glyphs"
        );
        Ok(pixels)
    }
}

pub struct Asset {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Asset {
    pub fn png(&self) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        let mut enc = png::Encoder::new(&mut bytes, self.width, self.height);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header()?.write_image_data(&self.rgba)?;
        Ok(bytes)
    }
}
