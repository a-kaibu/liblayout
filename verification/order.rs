//! Use the same generated constants as Cargo. See verification/README.md.
mod abi {
    include!(concat!(env!("OUT_DIR"), "/abi.rs"));
}
#[path = "../src/order.rs"]
mod order;

// Full machine-word domain. Widen the specification so that even extreme
// lengths can be compared without wrapping count * 3 or len + 1.
#[kani::proof]
fn size_guard_matches_protocol() {
    let count: usize = kani::any();
    let len: usize = kani::any();
    let n = count as u128;
    let bytes = len as u128 + 1;
    let expected = n > 0 && n <= 64 && bytes >= 2 * n && bytes <= 3 * n;
    assert_eq!(order::valid_size(len, count), expected);
}

// All two-slot commands, including non-UTF-8 bytes and optional leading zeros.
// Longer commands are excluded by the independently verified size guard.
#[kani::proof]
#[kani::unwind(12)]
fn two_slots_commit_exactly_once_or_leave_output_unchanged() {
    let bytes: [u8; 5] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= bytes.len());
    let before: [u8; 4] = kani::any();
    let mut after = before;
    // SAFETY: the arrays are disjoint, with a readable prefix of len bytes
    // and exactly two writable slots between the guard bytes.
    let rc =
        unsafe { order::ll_parse_order(bytes.as_ptr().cast(), len, 2, after.as_mut_ptr().add(1)) };
    let expected = match &bytes[..len] {
        b"0|1" | b"00|1" | b"0|01" | b"00|01" => Some([0, 1]),
        b"1|0" | b"01|0" | b"1|00" | b"01|00" => Some([1, 0]),
        _ => None,
    };
    match expected {
        Some([a, b]) => {
            assert_eq!(rc, 0);
            assert_eq!(after, [before[0], a, b, before[3]]);
        }
        None => {
            assert_eq!(rc, -1);
            assert_eq!(after, before);
        }
    }
}
