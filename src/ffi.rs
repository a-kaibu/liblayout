//! The C API is documented in include/liblayout.h.
use crate::{Asset, Canvas, Compiler, Source};
use anyhow::{Result, ensure};
use std::{
    ffi::{CString, c_char},
    panic::{AssertUnwindSafe, catch_unwind},
    ptr, slice,
};

pub struct LLDocument {
    compiler: Compiler,
    data: Option<(CString, Vec<Asset>)>,
}

fn guard<T>(err: *mut c_char, capacity: usize, default: T, f: impl FnOnce() -> Result<T>) -> T {
    if capacity > 0 && !err.is_null() {
        unsafe { *err = 0 };
    }
    let message = match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(v)) => return v,
        Ok(Err(e)) => format!("{e:#}"),
        Err(_) => String::from("internal liblayout panic"),
    };
    if capacity > 0 && !err.is_null() {
        let message = message.replace(char::is_control, " ");
        let mut n = message.len().min(capacity - 1);
        while !message.is_char_boundary(n) {
            n -= 1;
        }
        unsafe {
            ptr::copy_nonoverlapping(message.as_ptr(), err.cast(), n);
            *err.add(n) = 0;
        }
    }
    default
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_parse(
    abi: u32,
    doc: *const c_char,
    len: usize,
    width: u32,
    height: u32,
    fps_num: u32,
    fps_den: u32,
    err: *mut c_char,
    capacity: usize,
) -> *mut LLDocument {
    guard(err, capacity, ptr::null_mut(), || {
        ensure!(
            abi == 1 && !doc.is_null() && len <= crate::limits::DOC_BYTES,
            "invalid ABI, null or oversized scene"
        );
        let source = std::str::from_utf8(unsafe { slice::from_raw_parts(doc.cast(), len) })?;
        let compiler = Compiler::parse(
            source,
            Canvas {
                width,
                height,
                fps: (fps_num, fps_den),
            },
        )?;
        Ok(Box::into_raw(Box::new(LLDocument {
            compiler,
            data: None,
        })))
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_video_count(doc: *const LLDocument) -> u32 {
    unsafe { doc.as_ref() }.map_or(0, |d| d.compiler.video_count() as u32)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_compile(
    doc: *mut LLDocument,
    sources: *const Source,
    count: u32,
    err: *mut c_char,
    capacity: usize,
) -> i32 {
    guard(err, capacity, -1, || {
        let d = unsafe { doc.as_mut() }.ok_or_else(|| anyhow::anyhow!("null scene"))?;
        d.data = None;
        ensure!(
            !sources.is_null() && count as usize == d.compiler.video_count(),
            "input count mismatch"
        );
        let src = unsafe { slice::from_raw_parts(sources, count as usize) };
        let m = d
            .compiler
            .inputs()
            .iter()
            .cloned()
            .zip(src.iter().copied())
            .collect();
        let output = d.compiler.compile(&m)?;
        d.data = Some((
            CString::new(serde_json::to_vec(&output.scene)?)?,
            output.assets,
        ));
        Ok(0)
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_scene(doc: *const LLDocument) -> *const c_char {
    unsafe { doc.as_ref() }
        .and_then(|d| d.data.as_ref())
        .map_or(ptr::null(), |v| v.0.as_ptr())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_text_count(doc: *const LLDocument) -> u32 {
    unsafe { doc.as_ref() }
        .and_then(|d| d.data.as_ref())
        .map_or(0, |v| v.1.len() as u32)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_text(
    doc: *const LLDocument,
    index: u32,
    w: *mut u32,
    h: *mut u32,
) -> *const u8 {
    let asset = unsafe { doc.as_ref() }
        .and_then(|d| d.data.as_ref())
        .and_then(|v| v.1.get(index as usize));
    if let Some(a) = asset
        && !w.is_null()
        && !h.is_null()
        && w != h
    {
        unsafe {
            *w = a.width;
            *h = a.height;
        }
        return a.rgba.as_ptr();
    }
    ptr::null()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_destroy(doc: *mut LLDocument) {
    if !doc.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| drop(unsafe { Box::from_raw(doc) })));
    }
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
    if arg.is_null()
        || out.is_null()
        || !(1..=crate::limits::LAYERS).contains(&count)
        || len < 2 * count - 1
        || len > 3 * count - 1
    {
        return -1;
    }
    // SAFETY: the C caller supplies len readable bytes and count writable bytes.
    let input = unsafe { slice::from_raw_parts(arg.cast::<u8>(), len) };
    let mut slots = [0u8; crate::limits::LAYERS];
    let mut seen = [false; crate::limits::LAYERS];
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

#[cfg(test)]
mod simulation;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_writes_only_complete_permutations() {
        let mut bytes = [0xa5u8; 5];
        // SAFETY: the interior slice holds exactly three output bytes. Each
        // input stays live for the call, and the surrounding bytes are guards.
        let mut parse = |input: &[u8]| unsafe {
            let out = bytes[1..4].as_mut_ptr();
            let rc = ll_parse_order(input.as_ptr().cast(), input.len(), 3, out);
            (rc, bytes)
        };
        assert_eq!(parse(b"2|0|0"), (-1, [0xa5; 5]));
        let expected = [0xa5, 2, 0, 1, 0xa5];
        assert_eq!(parse(b"02|0|1"), (0, expected));
        assert_eq!(parse(b"1|2|3"), (-1, expected));
    }

    #[test]
    fn panic_returns_failure_without_unwinding_into_c() {
        let mut error = [0u8; 64];
        let ret = guard(
            error.as_mut_ptr().cast(),
            error.len(),
            -1,
            || -> Result<i32> {
                panic!("test panic");
            },
        );
        assert_eq!(ret, -1);
        assert!(error.starts_with(b"internal liblayout panic\0"));
    }

    #[test]
    fn diagnostics_are_single_line_and_never_split_utf8() {
        for capacity in 0..=16 {
            let mut error = [0xffu8; 17];
            let ret = guard(
                error.as_mut_ptr().cast(),
                capacity,
                -1,
                || -> Result<i32> {
                    anyhow::bail!("文字\n列\0");
                },
            );
            assert_eq!(ret, -1);
            assert_eq!(error[capacity], 0xff);
            if capacity > 0 {
                let len = error[..capacity].iter().position(|x| *x == 0).unwrap();
                let msg = std::str::from_utf8(&error[..len]).unwrap();
                assert!("文字 列 ".starts_with(msg));
            }
        }
    }
}
