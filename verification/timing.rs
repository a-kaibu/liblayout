//! Numeric inputs are symbolic. String parsing is outside this proof.
#[path = "../src/time_math.rs"]
mod time_math;
use time_math::Time;

#[kani::proof]
fn frame_rate_and_day_bound() {
    let frame: u32 = kani::any();
    let n: u32 = kani::any();
    let d: u32 = kani::any();
    let rate_ok = d != 0 && d <= n && n <= 1_000_000 && u64::from(n) <= 240 * u64::from(d);
    let ticks = u64::from(frame) * u64::from(d);
    let accepted = rate_ok && ticks <= 86_400 * u64::from(n);
    let time = Time::from_frame(frame, (n, d));
    assert_eq!(time.is_some(), accepted);
    if let Some(Time(num, den)) = time {
        assert_eq!(num as u64, ticks);
        assert_eq!(den, i64::from(n));
        assert!(num >= 0 && num <= 1_000_000_000_000);
        assert!(den > 0 && den <= 1_000_000_000);
    }
}

#[kani::proof]
fn decimal_places_are_bounded() {
    let digits: usize = kani::any();
    let scale = time_math::decimal_scale(digits);
    assert_eq!(scale.is_some(), (1..=6).contains(&digits));
    if let Some(scale) = scale {
        assert_eq!(scale, 10_i64.pow(digits as u32));
        assert!((1..=1_000_000).contains(&scale));
    }
}

#[kani::proof]
fn seconds_and_milliseconds_preserve_exact_fractions() {
    let num: i64 = kani::any();
    let den: i64 = kani::any();
    let millis: bool = kani::any();
    let scaled = i128::from(den) * if millis { 1_000 } else { 1 };
    let valid = (0..=1_000_000_000_000).contains(&num)
        && (1..=1_000_000).contains(&den)
        && i128::from(num) <= 86_400 * scaled;
    let time = Time::from_units(num, den, millis);
    assert_eq!(time.is_ok(), valid);
    if let Ok(Time(p, q)) = time {
        assert_eq!(p, num);
        assert_eq!(i128::from(q), scaled);
        assert!(q > 0 && q <= 1_000_000_000);
    }
}

#[kani::proof]
fn keyframe_scaling_is_exact_or_rejected() {
    let t = Time(kani::any(), kani::any());
    let pct: u32 = kani::any();
    let n = i128::from(t.0) * i128::from(pct);
    let d = i128::from(t.1) * 100;
    let result = t.at_percent(pct);
    let fits =
        pct <= 100 && t.0 >= 0 && t.1 > 0 && n <= i128::from(i64::MAX) && d <= i128::from(i64::MAX);
    assert_eq!(result.is_some(), fits);
    if let Some(Time(a, b)) = result {
        assert_eq!(i128::from(a), n);
        assert_eq!(i128::from(b), d);
    }
    // Both constructors above establish these bounds.
    if (0..=1_000_000_000_000).contains(&t.0) && (1..=1_000_000_000).contains(&t.1) && pct <= 100 {
        assert!(result.is_some());
    }
}

#[kani::proof]
fn comparison_does_not_overflow() {
    let a = Time(kani::any(), kani::any());
    let b = Time(kani::any(), kani::any());
    kani::assume(a.0 >= 0 && b.0 >= 0 && a.1 > 0 && b.1 > 0);
    let left = (a.0 as u128) * (b.1 as u128);
    let right = (b.0 as u128) * (a.1 as u128);
    assert_eq!(a.before(b), left < right);
}
