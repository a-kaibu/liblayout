//! Resource limits applied before expanding rules, parsing tracks or shaping text.
use crate::document::{Node, Props};
use anyhow::{Result, ensure};

pub use crate::abi::{MAX_DOC_BYTES as DOC_BYTES, MAX_LAYERS as LAYERS};
const DEPTH: usize = 12;
const NODES: usize = 256;
pub const DECLARATIONS: usize = 48;
pub const KEY_BYTES: usize = 64;
pub const VALUE_BYTES: usize = 2048;
pub const TIME_BYTES: usize = 32;
pub const MAX_DISTANCE: f32 = 65536.;

pub fn check_tree(depth: usize, nodes: usize) -> Result<()> {
    ensure!(
        depth < DEPTH && nodes <= NODES,
        "scene exceeds {DEPTH} levels or {NODES} nodes"
    );
    Ok(())
}

pub fn check_source(source: &str) -> Result<&str> {
    // Count bytes before stripping the BOM or whitespace.
    ensure!(source.len() <= DOC_BYTES, "scene exceeds {DOC_BYTES} bytes");
    let s = source.trim_start_matches('\u{feff}').trim();
    ensure!(!s.contains('\0'), "embedded NUL");
    // Bound recursive serde calls even before the typed tree is validated.
    if s.starts_with('{') {
        let (mut depth, mut quoted, mut escape) = (0u32, false, false);
        for b in s.bytes() {
            match b {
                _ if escape => escape = false,
                b'\\' if quoted => escape = true,
                b'"' => quoted = !quoted,
                b'{' | b'[' if !quoted => {
                    depth += 1;
                    ensure!(depth <= 2 * DEPTH as u32 + 1, "JSON too deeply nested");
                }
                b'}' | b']' if !quoted => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
    }
    Ok(s)
}

pub fn props(p: &Props) -> Result<usize> {
    ensure!(p.len() <= DECLARATIONS, "too many declarations");
    let mut size = 0;
    for (k, v) in p {
        ensure!(
            !k.is_empty()
                && k.len() <= KEY_BYTES
                && k.bytes().all(|b| b.is_ascii_lowercase() || b == b'-'),
            "invalid property name"
        );
        ensure!(
            v.len() <= VALUE_BYTES
                && !v
                    .chars()
                    .any(|c| c.is_control() && !c.is_ascii_whitespace()),
            "invalid property value"
        );
        size += k.len() + v.len() + 64;
    }
    ensure!(size <= 8192, "declaration block too large");
    Ok(size)
}

#[derive(Default)]
pub struct Work {
    nodes: usize,
    text: usize,
    bytes: usize,
}

impl Work {
    pub fn record(&mut self, node: &Node, depth: usize) -> Result<()> {
        self.nodes += 1;
        check_tree(depth, self.nodes)?;
        self.bytes += props(&node.style)?;
        self.text += node.text.as_ref().map_or(0, String::len);
        Ok(())
    }

    pub fn check(&self, steps: usize) -> Result<()> {
        ensure!(
            self.nodes * steps <= 2048 && self.bytes * steps <= 4 * DOC_BYTES,
            "layout work limit exceeded"
        );
        ensure!(
            self.text <= 8192 && self.text * steps <= 32768,
            "text work limit exceeded"
        );
        Ok(())
    }
}

// Only plain decimal values and a small set of CSS functions reach Taffy.
// In particular, reject exponent notation before conversion to f32.
pub fn css(v: &str) -> Result<()> {
    let mut depth = 0_u8;
    for token in v
        .split(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | ',' | '/'))
        .filter(|t| !t.is_empty())
    {
        let n = token
            .strip_suffix("px")
            .or_else(|| token.strip_suffix("fr"))
            .or_else(|| token.strip_suffix('%'))
            .unwrap_or(token);
        if n.starts_with(|c: char| c.is_ascii_digit() || "+-.".contains(c)) {
            ensure!(
                n.len() <= 16
                    && n.bytes().all(|b| b.is_ascii_digit() || b"+-.".contains(&b))
                    && n.parse::<f32>()?.abs() <= MAX_DISTANCE,
                "invalid CSS number"
            );
        } else {
            ensure!(
                n.bytes().all(|b| b.is_ascii_lowercase() || b == b'-') && n != "inf",
                "invalid CSS keyword"
            );
        }
    }
    for c in v.chars() {
        match c {
            '(' => {
                depth += 1;
                ensure!(depth <= 3, "CSS nesting limit");
            }
            ')' => {
                ensure!(depth > 0, "unbalanced CSS");
                depth -= 1;
            }
            _ => {}
        }
    }
    ensure!(depth == 0, "unbalanced CSS");
    Ok(())
}
