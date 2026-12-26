mod abi;
#[path = "../src/bounds.rs"]
mod bounds;

#[kani::proof]
fn canvas_size_and_area() {
    let w: u32 = kani::any();
    let h: u32 = kani::any();
    let area = u64::from(w) * u64::from(h);
    assert_eq!(
        bounds::valid_canvas(w, h),
        w > 0 && h > 0 && w <= 16_384 && h <= 16_384 && area <= 67_108_864
    );
}

#[kani::proof]
fn output_rectangles_are_nonempty_and_contained() {
    let w: u32 = kani::any();
    let h: u32 = kani::any();
    // Arbitrary rounded edges, including every NaN, infinity and subnormal.
    let edges = [
        f32::from_bits(kani::any()),
        f32::from_bits(kani::any()),
        f32::from_bits(kani::any()),
        f32::from_bits(kani::any()),
    ];
    if let Some([l, t, r, b]) = bounds::rectangle(edges, w, h) {
        assert!(edges[0].is_finite() && edges[1].is_finite());
        assert!(edges[2].is_finite() && edges[3].is_finite());
        assert!(l < r && r <= w && t < b && b <= h);
        assert!(r - l <= 16_384 && b - t <= 16_384);
    }
}

#[kani::proof]
fn valid_pixel_edges_survive_rounding() {
    let axis: u32 = kani::any();
    let x: u32 = kani::any();
    kani::assume(axis > 0 && axis <= 16_384 && x <= axis);
    assert_eq!(bounds::round_edge(x as f32, axis), x as f32);
}

#[kani::proof]
fn valid_integer_rectangle_is_preserved() {
    let [l, t, r, b]: [u32; 4] = kani::any();
    let w: u32 = kani::any();
    let h: u32 = kani::any();
    kani::assume(l < r && r <= w && w <= 16_384 && t < b && b <= h && h <= 16_384);
    let edges = [l as f32, t as f32, r as f32, b as f32];
    assert_eq!(bounds::rectangle(edges, w, h), Some([l, t, r, b]));
}

#[kani::proof]
fn text_budget_never_wraps() {
    let used: u64 = kani::any();
    let w: u32 = kani::any();
    let h: u32 = kani::any();
    let total = u128::from(used) + u128::from(w) * u128::from(h);
    let result = bounds::add_text_pixels(used, w, h);
    assert_eq!(result.is_some(), total <= 8_388_608);
    if let Some(allowed) = result {
        assert_eq!(u128::from(allowed), total);
        assert!(allowed * 4 <= 33_554_432);
    }
}
