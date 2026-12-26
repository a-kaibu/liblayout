//! The same state implementation as ll_parse/compile/scene/text/destroy.
//! Model compilation as either an arbitrary complete result or an error.
#[path = "../src/ffi/state.rs"]
mod state;
use state::Document;
use std::cell::Cell;

#[derive(Debug)]
struct Tracked<'a> {
    value: u32,
    drops: &'a Cell<u8>,
}

impl Drop for Tracked<'_> {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

#[kani::proof]
fn open_recompile_read_and_destroy() {
    let compiler_drops = Cell::new(0);
    let output_drops = Cell::new(0);
    let identity: u32 = kani::any();
    let handle = Document::open(Tracked {
        value: identity,
        drops: &compiler_drops,
    });
    // SAFETY: this harness is the exclusive owner until destroy.
    let doc = unsafe { &mut *handle };
    assert!(doc.output().is_none());
    // Any visible state is either empty or a single previously published value.
    let previous: Option<u32> = kani::any();
    if let Some(value) = previous {
        doc.compile(|_| {
            Ok::<_, ()>(Tracked {
                value,
                drops: &output_drops,
            })
        })
        .unwrap();
    }
    assert_eq!(doc.output().map(|v| v.value), previous);
    let next: Result<u32, u8> = kani::any();
    let rc = doc.compile(|compiler| {
        assert_eq!(compiler.value, identity);
        assert_eq!(output_drops.get(), u8::from(previous.is_some()));
        next.map(|value| Tracked {
            value,
            drops: &output_drops,
        })
    });
    assert_eq!(rc, next.map(|_| ()));
    assert_eq!(doc.output().map(|v| v.value), next.ok());
    assert_eq!(doc.compiler().value, identity);
    assert_eq!(compiler_drops.get(), 0);
    // SAFETY: no reference or borrowed view is used after this point.
    unsafe { Document::destroy(handle) };
    assert_eq!(compiler_drops.get(), 1);
    assert_eq!(
        output_drops.get(),
        u8::from(previous.is_some()) + u8::from(next.is_ok())
    );
}

#[kani::proof]
fn failed_recompile_recovers_without_affecting_another_handle() {
    type Handle = Document<u8, (u32, u32)>;
    let a = Handle::open(0);
    let b = Handle::open(1);
    // SAFETY: the two allocations are live, disjoint and owned by this harness.
    let (active, other) = unsafe { (&mut *a, &mut *b) };
    let initial = kani::any();
    let unaffected = kani::any();
    active.compile(|_| Ok::<_, ()>(initial)).unwrap();
    other.compile(|_| Ok::<_, ()>(unaffected)).unwrap();
    for _ in 0..2 {
        assert!(active.compile(|_| Err(())).is_err());
        assert!(active.output().is_none());
        assert_eq!(other.output(), Some(&unaffected));
    }
    let recovered = kani::any();
    active.compile(|_| Ok::<_, ()>(recovered)).unwrap();
    assert_eq!(active.output(), Some(&recovered));
    assert_eq!(other.output(), Some(&unaffected));
    // SAFETY: neither handle is used after it is destroyed.
    unsafe {
        Handle::destroy(a);
        Handle::destroy(std::ptr::null_mut());
        assert_eq!(other.output(), Some(&unaffected));
        Handle::destroy(b);
    }
}
