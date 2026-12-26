//! Ownership and publication of one C document's compiled output.
//! Only the compiler and its payload are abstracted in the Kani harness.
pub struct Document<C, V> {
    compiler: C,
    published: Option<V>,
}

impl<C, V> Document<C, V> {
    pub fn open(compiler: C) -> *mut Self {
        Box::into_raw(Box::new(Self {
            compiler,
            published: None,
        }))
    }

    pub fn compiler(&self) -> &C {
        &self.compiler
    }

    pub fn output(&self) -> Option<&V> {
        self.published.as_ref()
    }

    pub fn compile<E>(&mut self, build: impl FnOnce(&C) -> Result<V, E>) -> Result<(), E> {
        // Invalidate even if validation fails or build unwinds. Scene and
        // text assets are published together only after serialization succeeds.
        self.published = None;
        self.published = Some(build(&self.compiler)?);
        Ok(())
    }

    /// # Safety
    /// Pass null or an exclusive, live pointer from open exactly once.
    pub unsafe fn destroy(doc: *mut Self) {
        if !doc.is_null() {
            // SAFETY: the caller gives back ownership of this allocation.
            drop(unsafe { Box::from_raw(doc) });
        }
    }
}
