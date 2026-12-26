use super::{Compiled, Compiler, Result};

pub struct LLDocument {
    pub(super) compiler: Compiler,
    output: Option<Compiled>,
}

impl LLDocument {
    pub(super) fn open(compiler: Compiler) -> *mut Self {
        Box::into_raw(Box::new(Self {
            compiler,
            output: None,
        }))
    }

    pub(super) fn output(&self) -> Option<&Compiled> {
        self.output.as_ref()
    }

    pub(super) fn compile(
        &mut self,
        build: impl FnOnce(&Compiler) -> Result<Compiled>,
    ) -> Result<()> {
        // Invalidate borrowed views before validation, even if the build fails or unwinds.
        self.output = None;
        self.output = Some(build(&self.compiler)?);
        Ok(())
    }

    /// # Safety
    /// Pass null or an exclusive, live pointer from open exactly once.
    pub(super) unsafe fn destroy(doc: *mut Self) {
        if !doc.is_null() {
            // SAFETY: the caller gives back ownership of this allocation.
            drop(unsafe { Box::from_raw(doc) });
        }
    }
}
