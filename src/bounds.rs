//! Validation at the boundary between floating-point layout and pixel coordinates.
const MAX_SIDE: u32 = 16_384;

pub fn valid_canvas(width: u32, height: u32) -> bool {
    (1..=MAX_SIDE).contains(&width)
        && (1..=MAX_SIDE).contains(&height)
        && u64::from(width) * u64::from(height) <= 67_108_864
}

// Taffy stores positions and sizes as f32. The two ways to reach a grid
// boundary (x + width, next_x - gap) can land on opposite sides of 0.5.
// Use one tolerance per axis so integer gaps preserve the same tie decision.
pub fn round_edge(value: f32, axis: u32) -> f32 {
    let half = value.trunc() + 0.5;
    let tolerance = 4.0 * f32::EPSILON * axis as f32;
    if (value - half).abs() <= tolerance {
        half.round()
    } else {
        value.round()
    }
}

// Check before casting so NaN, infinities and negative edges cannot saturate
// into apparently valid pixel coordinates. Check area in the integer domain.
pub fn rectangle([l, t, r, b]: [f32; 4], width: u32, height: u32) -> Option<[u32; 4]> {
    let [l, r] = span(l, r, width)?;
    let [t, b] = span(t, b, height)?;
    Some([l, t, r, b])
}

fn span(start: f32, end: f32, axis: u32) -> Option<[u32; 2]> {
    if !(axis <= MAX_SIDE && start >= 0.0 && start < end && end <= axis as f32) {
        return None;
    }
    let pixels = [start as u32, end as u32];
    (pixels[0] < pixels[1]).then_some(pixels)
}

pub fn add_text_pixels(used: u64, width: u32, height: u32) -> Option<u64> {
    let pixels = u64::from(width) * u64::from(height);
    let total = used.checked_add(pixels)?;
    (total <= 8_388_608).then_some(total)
}
