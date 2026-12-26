//! Shared by the C ABI and the standalone Kani harness.
use std::{ffi::c_char, ptr, slice};

pub const MAX_LAYERS: usize = 64;

pub(crate) fn valid_size(len: usize, count: usize) -> bool {
    (1..=MAX_LAYERS).contains(&count) && (2 * count - 1..=3 * count - 1).contains(&len)
}

// Commit only complete permutations. Never expose a partially parsed command.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_parse_order(
    arg: *const c_char,
    len: usize,
    count: u32,
    out: *mut u8,
) -> i32 {
    let count = count as usize;
    if arg.is_null() || out.is_null() || !valid_size(len, count) {
        return -1;
    }
    // SAFETY: the C caller supplies len readable bytes and count writable bytes.
    let input = unsafe { slice::from_raw_parts(arg.cast::<u8>(), len) };
    let mut slots = [0u8; MAX_LAYERS];
    let mut seen = [false; MAX_LAYERS];
    let mut fields = input.split(|&b| b == b'|');
    for slot in &mut slots[..count] {
        let index = match fields.next() {
            Some([a]) if a.is_ascii_digit() => a - b'0',
            Some([a, b]) if a.is_ascii_digit() && b.is_ascii_digit() => {
                (a - b'0') * 10 + (b - b'0')
            }
            _ => return -1,
        };
        let i = index as usize;
        if i >= count || seen[i] {
            return -1;
        }
        seen[i] = true;
        *slot = index;
    }
    if fields.next().is_some() {
        return -1;
    }
    unsafe { ptr::copy_nonoverlapping(slots.as_ptr(), out, count) };
    0
}
