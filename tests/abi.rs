//! Test the C calling convention and exported symbols of the shared library from Rust.
mod common;
use liblayout::abi::{MAX_DOC_BYTES, MAX_LAYERS, VERSION};
use libloading::Library;
use proptest::{prelude::*, test_runner::FileFailurePersistence};
use std::{
    ffi::{CStr, c_char, c_void},
    ptr::{null, null_mut},
    sync::OnceLock,
};

// Match FFmpeg's process-lifetime dependency. Unloading the library between
// tests also unloads Fontconfig and loses its process-global cache roots.
fn library() -> &'static Library {
    static LIB: OnceLock<Library> = OnceLock::new();
    // SAFETY: load only the cdylib built from this crate by Cargo.
    LIB.get_or_init(|| unsafe { Library::new(common::library()).unwrap() })
}

type Doc = *mut c_void;
#[repr(C)]
#[derive(Clone, Copy)]
struct Source {
    width: u32,
    height: u32,
    sar_num: u32,
    sar_den: u32,
}

macro_rules! symbol {
    ($lib:expr, $name:ident, ($($arg:ty),*) -> $ret:ty) => {
        $lib.get::<unsafe extern "C" fn($($arg),*) -> $ret>(stringify!($name).as_bytes()).unwrap()
    };
}
const VIDEO: &[u8] = b"<video input='a'/>";
const INPUT: Source = Source {
    width: 480,
    height: 360,
    sar_num: 1,
    sar_den: 1,
};

#[test]
fn abi_arguments_and_diagnostic_capacity() {
    // SAFETY: symbols match include/liblayout.h. All supplied non-null buffers
    // are live, aligned and sufficient even when a length is rejected.
    unsafe {
        let lib = library();
        let parse = symbol!(lib,ll_parse,(u32,*const u8,usize,u32,u32,u32,u32,*mut u8,usize)->Doc);
        let destroy = symbol!(lib,ll_destroy,(Doc)->());
        let scene = symbol!(lib,ll_scene,(Doc)->*const c_char);
        let count = symbol!(lib,ll_video_count,(Doc)->u32);
        let labels = symbol!(lib,ll_text_count,(Doc)->u32);
        let compile = symbol!(lib,ll_compile,(Doc,*const Source,u32,*mut u8,usize)->i32);
        let text = symbol!(lib,ll_text,(Doc,u32,*mut u32,*mut u32)->*const u8);
        assert_eq!(size_of::<Source>(), 16);
        assert_eq!(std::mem::offset_of!(Source, sar_den), 12);
        assert!(
            parse(
                VERSION ^ 1,
                VIDEO.as_ptr(),
                VIDEO.len(),
                960,
                540,
                25,
                1,
                null_mut(),
                0
            )
            .is_null()
        );
        assert!(parse(VERSION, null(), 0, 960, 540, 25, 1, null_mut(), 0).is_null());
        assert!(scene(null_mut()).is_null());
        assert_eq!((count(null_mut()), labels(null_mut())), (0, 0));
        assert!(text(null_mut(), 0, null_mut(), null_mut()).is_null());
        assert_eq!(compile(null_mut(), null(), 0, null_mut(), 0), -1);
        destroy(null_mut());
        for invalid in [
            b"<".as_slice(),
            b"\xff",
            b"<video input='a'/>\0",
            &vec![0; MAX_DOC_BYTES + 1],
        ] {
            for cap in 0..=128 {
                let mut err = [0xffu8; 130];
                assert!(
                    parse(
                        VERSION,
                        invalid.as_ptr(),
                        invalid.len(),
                        960,
                        540,
                        25,
                        1,
                        err[1..].as_mut_ptr(),
                        cap
                    )
                    .is_null()
                );
                assert_eq!(err[0], 0xff);
                assert!(err[cap + 1..].iter().all(|&x| x == 0xff));
                if cap > 0 {
                    CStr::from_bytes_until_nul(&err[1..=cap])
                        .unwrap()
                        .to_str()
                        .unwrap();
                }
            }
        }
    }
}

#[test]
fn recompilation_and_borrowed_views() {
    // SAFETY: one client per handle. Views are read only until recompile/destroy.
    unsafe {
        let lib = library();
        let parse = symbol!(lib,ll_parse,(u32,*const u8,usize,u32,u32,u32,u32,*mut u8,usize)->Doc);
        let destroy = symbol!(lib,ll_destroy,(Doc)->());
        let scene = symbol!(lib,ll_scene,(Doc)->*const c_char);
        let count = symbol!(lib,ll_video_count,(Doc)->u32);
        let labels = symbol!(lib,ll_text_count,(Doc)->u32);
        let compile = symbol!(lib,ll_compile,(Doc,*const Source,u32,*mut u8,usize)->i32);
        let text = symbol!(lib,ll_text,(Doc,u32,*mut u32,*mut u32)->*const u8);
        let open = |data: &[u8]| {
            parse(
                VERSION,
                data.as_ptr(),
                data.len(),
                960,
                540,
                25,
                1,
                null_mut(),
                0,
            )
        };
        for _ in 0..500 {
            let doc = open(VIDEO);
            assert!(!doc.is_null() && count(doc) == 1 && scene(doc).is_null());
            let mut err = [0u8; 128];
            assert_eq!(compile(doc, null(), 1, err.as_mut_ptr(), err.len()), -1);
            assert_ne!(err[0], 0);
            assert_eq!(compile(doc, null(), u32::MAX, null_mut(), 0), -1);
            assert_eq!(compile(doc, &INPUT, 1, err.as_mut_ptr(), err.len()), 0);
            assert_eq!(err[0], 0);
            let json = scene(doc);
            assert!(!json.is_null());
            assert!(CStr::from_ptr(json).to_str().unwrap().contains("960/960"));
            assert_eq!(labels(doc), 0);
            assert_eq!(compile(doc, &INPUT, 0, null_mut(), 0), -1);
            assert!(scene(doc).is_null());
            assert_eq!(compile(doc, &INPUT, 1, null_mut(), 0), 0);
            destroy(doc);
        }
        let doc=open(b"<main style='display:grid;grid-template-rows:auto 1fr'><p>Test</p><video input='a'/></main>");
        assert!(!doc.is_null());
        for bad in [
            Source { width: 0, ..INPUT },
            Source {
                sar_den: 0,
                ..INPUT
            },
        ] {
            assert_eq!(compile(doc, &bad, 1, null_mut(), 0), -1);
            assert!(scene(doc).is_null());
        }
        assert_eq!(compile(doc, &INPUT, 1, null_mut(), 0), 0);
        assert_eq!(labels(doc), 1);
        let (mut w, mut h) = (0, 0);
        assert!(text(doc, u32::MAX, &mut w, &mut h).is_null());
        assert!(text(doc, 0, null_mut(), &mut h).is_null());
        let alias = &raw mut h;
        assert!(text(doc, 0, alias, alias).is_null());
        assert!(!text(doc, 0, &mut w, &mut h).is_null());
        assert_eq!(w, 960);
        assert!((1..540).contains(&h));
        assert_eq!(compile(doc, null(), 0, null_mut(), 0), -1);
        assert_eq!(labels(doc), 0);
        assert!(text(doc, 0, &mut w, &mut h).is_null());
        destroy(doc);
    }
}

#[test]
fn order_is_all_or_nothing() {
    // SAFETY: each valid count fits the writable array. Oversized counts are rejected.
    unsafe {
        let lib = library();
        let order = symbol!(lib,ll_parse_order,(*const u8,usize,u32,*mut u8)->i32);
        let mut slots = [0xff; MAX_LAYERS + 1];
        assert_eq!(order(null(), 0, 1, slots.as_mut_ptr()), -1);
        assert_eq!(order(b"0".as_ptr(), 1, 1, null_mut()), -1);
        for count in 1..=MAX_LAYERS as u32 {
            let cmd = (0..count)
                .rev()
                .map(|i| i.to_string())
                .collect::<Vec<_>>()
                .join("|");
            assert_eq!(order(cmd.as_ptr(), cmd.len(), count, slots.as_mut_ptr()), 0);
            assert!(
                slots[..count as usize]
                    .iter()
                    .copied()
                    .eq((0..count as u8).rev())
            );
            assert_eq!(slots[count as usize], 0xff);
        }
        let original = slots;
        for (cmd, n) in [
            ("0|0", 2),
            ("1|", 2),
            ("0|2", 2),
            ("0|1|2", 2),
            ("0\0", 1),
            ("0", 0),
            ("0", MAX_LAYERS as u32 + 1),
            ("999", 1),
        ] {
            assert_eq!(order(cmd.as_ptr(), cmd.len(), n, slots.as_mut_ptr()), -1);
            assert_eq!(slots, original);
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct("tests/abi.regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn permutations_commit_atomically(keys in prop::collection::vec(any::<u16>(), 2..=MAX_LAYERS)) {
        let mut indices: Vec<u8> = (0..keys.len() as u8).collect();
        indices.sort_by_key(|&i| keys[usize::from(i)]);
        let mut fields: Vec<_> = indices.iter().map(|&i| {
            if keys[usize::from(i)] % 2 == 0 { format!("{i:02}") } else { i.to_string() }
        }).collect();
        let valid = fields.join("|");
        // Fail at the very last slot after a long valid prefix.
        *fields.last_mut().unwrap() = fields[0].clone();
        let duplicate = fields.join("|");
        let mut out = vec![0xff; keys.len() + 2];
        // SAFETY: each buffer is live, disjoint and large enough for this call.
        let parse = |input: &str, out: &mut [u8]| unsafe {
            let order = symbol!(library(),ll_parse_order,(*const u8,usize,u32,*mut u8)->i32);
            order(input.as_ptr(), input.len(), keys.len() as u32, out[1..].as_mut_ptr())
        };
        prop_assert_eq!(parse(&valid, &mut out), 0);
        prop_assert_eq!(&out[1..=keys.len()], indices.as_slice());
        prop_assert_eq!((out[0], out[keys.len()+1]), (0xff,0xff));
        let previous = out.clone();
        prop_assert_eq!(parse(&duplicate, &mut out), -1);
        prop_assert_eq!(&out, &previous);
        prop_assert_eq!(parse(&valid, &mut out), 0);
        prop_assert_eq!(out, previous);
    }
}
