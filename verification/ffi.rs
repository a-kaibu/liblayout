//! Use the actual LLDocument with tracked compiler and output stand-ins.
#[path = "../src/ffi/state.rs"]
mod state;
use state::LLDocument;
use std::{cell::Cell, rc::Rc};

type Compiler = Tracked;
type Compiled = Tracked;
type Result<T> = std::result::Result<T, u8>;

struct Tracked {
    value: u32,
    drops: Rc<Cell<u8>>,
}

impl Tracked {
    fn new(value: u32, drops: &Rc<Cell<u8>>) -> Self {
        Self {
            value,
            drops: Rc::clone(drops),
        }
    }
}

impl Drop for Tracked {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

#[kani::proof]
fn open_recompile_read_and_destroy() {
    let compiler_drops = Rc::new(Cell::new(0));
    let output_drops = Rc::new(Cell::new(0));
    let identity: u32 = kani::any();
    let handle = LLDocument::open(Tracked::new(identity, &compiler_drops));
    // SAFETY: this harness is the exclusive owner until destroy.
    let doc = unsafe { &mut *handle };
    assert!(doc.output().is_none());
    let previous: Option<u32> = kani::any();
    if let Some(value) = previous {
        doc.compile(|_| Ok(Tracked::new(value, &output_drops)))
            .unwrap();
    }
    assert_eq!(doc.output().map(|v| v.value), previous);
    let next: Result<u32> = kani::any();
    let rc = doc.compile(|compiler| {
        assert_eq!(compiler.value, identity);
        assert_eq!(output_drops.get(), u8::from(previous.is_some()));
        next.map(|value| Tracked::new(value, &output_drops))
    });
    assert_eq!(rc, next.map(|_| ()));
    assert_eq!(doc.output().map(|v| v.value), next.ok());
    assert_eq!(doc.compiler.value, identity);
    assert_eq!(compiler_drops.get(), 0);
    // SAFETY: no reference or borrowed view is used after this point.
    unsafe { LLDocument::destroy(handle) };
    assert_eq!(compiler_drops.get(), 1);
    assert_eq!(
        output_drops.get(),
        u8::from(previous.is_some()) + u8::from(next.is_ok())
    );
}

#[kani::proof]
fn failed_recompile_recovers_without_affecting_another_handle() {
    let drops = Rc::new(Cell::new(0));
    let tracked = |value| Tracked::new(value, &drops);
    let a = LLDocument::open(tracked(0));
    let b = LLDocument::open(tracked(1));
    // SAFETY: the two allocations are live, disjoint and owned by this harness.
    let (active, other) = unsafe { (&mut *a, &mut *b) };
    let unaffected = kani::any();
    active.compile(|_| Ok(tracked(kani::any()))).unwrap();
    other.compile(|_| Ok(tracked(unaffected))).unwrap();
    for _ in 0..2 {
        assert!(active.compile(|_| Err(1)).is_err());
        assert!(active.output().is_none());
        assert_eq!(other.output().unwrap().value, unaffected);
    }
    let recovered = kani::any();
    active.compile(|_| Ok(tracked(recovered))).unwrap();
    assert_eq!(active.output().unwrap().value, recovered);
    assert_eq!(other.output().unwrap().value, unaffected);
    // SAFETY: neither handle is used after it is destroyed.
    unsafe {
        LLDocument::destroy(a);
        LLDocument::destroy(std::ptr::null_mut());
        assert_eq!(other.output().unwrap().value, unaffected);
        LLDocument::destroy(b);
    }
    assert_eq!(drops.get(), 5);
}
