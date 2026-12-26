//! Linked into the instrumented executable only. LLVM provides main.
use crate::{Source, ffi::*, limits, order::ll_parse_order};
use std::{ffi::CStr, ptr, slice, sync::OnceLock};

fn order(data: &[u8]) {
    let Some((&first, arg)) = data.split_first() else {
        return;
    };
    let n = first.wrapping_sub(b'0') as usize;
    let mut out = [0xff; limits::LAYERS + 2];
    let result = unsafe {
        ll_parse_order(
            arg.as_ptr().cast(),
            arg.len(),
            n as u32,
            out[1..].as_mut_ptr(),
        )
    };
    // Independent reference parser. Compare order as well as success/failure.
    let expected = arg
        .split(|&b| b == b'|')
        .map(|field| {
            if !(1..=2).contains(&field.len()) || !field.iter().all(u8::is_ascii_digit) {
                return None;
            }
            std::str::from_utf8(field).ok()?.parse::<u8>().ok()
        })
        .collect::<Option<Vec<_>>>()
        .filter(|v| {
            if v.len() != n || n > limits::LAYERS {
                return false;
            }
            let mut sorted = v.clone();
            sorted.sort_unstable();
            sorted.into_iter().eq(0..n as u8)
        });
    let mut reference = [0xff; limits::LAYERS + 2];
    if let Some(v) = expected {
        assert_eq!(result, 0);
        reference[1..1 + n].copy_from_slice(&v);
    } else {
        assert_eq!(result, -1);
    }
    assert_eq!(out, reference);
}

fn document(data: &[u8]) {
    let cap = data.len() % 129;
    let mut diagnostic = [0x5au8; 130];
    let check = |buf: &[u8; 130], success: bool| {
        assert_eq!(buf[0], 0x5a);
        assert!(buf[1 + cap..].iter().all(|&b| b == 0x5a));
        if cap != 0 {
            let msg = CStr::from_bytes_until_nul(&buf[1..=cap])
                .unwrap()
                .to_str()
                .unwrap();
            if success {
                assert!(msg.is_empty());
            }
        }
    };
    // All buffers are live and non-overlapping. Borrowed views are checked
    // before attempting the next compile, which invalidates those views.
    unsafe {
        let doc = ll_parse(
            crate::abi::VERSION,
            data.as_ptr().cast(),
            data.len(),
            960,
            540,
            30000,
            1001,
            diagnostic[1..].as_mut_ptr().cast(),
            cap,
        );
        check(&diagnostic, !doc.is_null());
        if doc.is_null() {
            return;
        }
        let count = ll_video_count(doc);
        assert!((1..=limits::LAYERS as u32).contains(&count));
        assert!(ll_scene(doc).is_null() && ll_text_count(doc) == 0);
        let sources: Vec<_> = (0..count)
            .map(|i| Source {
                width: if i % 2 == 0 { 480 } else { 360 },
                height: if i % 2 == 0 { 360 } else { 640 },
                sar_num: 1,
                sar_den: 1,
            })
            .collect();
        diagnostic.fill(0x5a);
        let rc = ll_compile(
            doc,
            sources.as_ptr(),
            count,
            diagnostic[1..].as_mut_ptr().cast(),
            cap,
        );
        check(&diagnostic, rc == 0);
        let labels = ll_text_count(doc);
        assert!(labels <= limits::LAYERS as u32 - count);
        let (mut w, mut h) = (0, 0);
        assert!(ll_text(doc, labels, &mut w, &mut h).is_null());
        if rc == 0 {
            let json = ll_scene(doc);
            assert!(!json.is_null());
            let scene: serde_json::Value =
                serde_json::from_slice(CStr::from_ptr(json).to_bytes()).unwrap();
            assert_eq!(
                scene["inputs"].as_array().unwrap().len(),
                (count + labels) as usize
            );
            for i in 0..labels {
                let pixels = ll_text(doc, i, &mut w, &mut h);
                assert!(!pixels.is_null() && (1..=960).contains(&w) && (1..=540).contains(&h));
                std::hint::black_box((*pixels, *pixels.add((w * h * 4 - 1) as usize)));
            }
        } else {
            assert!(rc == -1 && ll_scene(doc).is_null() && labels == 0);
        }
        assert_eq!(
            ll_compile(doc, sources.as_ptr(), count - 1, ptr::null_mut(), 0),
            -1
        );
        assert!(ll_scene(doc).is_null() && ll_text_count(doc) == 0);
        ll_destroy(doc);
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn LLVMFuzzerTestOneInput(data: *const u8, size: usize) -> i32 {
    static TARGET: OnceLock<fn(&[u8])> = OnceLock::new();
    let test = TARGET.get_or_init(|| match std::env::var("LAYOUT_FUZZ_TARGET").as_deref() {
        Ok("order") => order,
        Ok("document") => document,
        _ => panic!("use cargo layout-fuzz"),
    });
    let bytes = if size == 0 {
        &[]
    } else {
        unsafe { slice::from_raw_parts(data, size) }
    };
    test(bytes);
    0
}

// LLVM places Windows inline counters between these COFF section markers.
// MSVC's fuzzer library provides the driver, but not LLVM's section bounds.
#[cfg(target_env = "msvc")]
#[unsafe(no_mangle)]
#[unsafe(link_section = ".SCOV$CA")]
static mut layout_cov_start: usize = 0;
#[cfg(target_env = "msvc")]
#[unsafe(no_mangle)]
#[unsafe(link_section = ".SCOV$CZ")]
static mut layout_cov_end: u8 = 0;
