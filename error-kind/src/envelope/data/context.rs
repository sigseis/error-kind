// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::Context;
use crate::envelope::ContextEntry;
use crate::envelope::setting::Setting;
use core::error::Error;
use core::fmt::{Debug, Display, Formatter};
use std_alloc::vec::Vec;

// =============================================================================
// TYPES
// =============================================================================

// -----------------------------------------------------------------------------
pub(crate) struct ContextData<L: Setting> {
    inner: Vec<ContextEntry<L>>,
}

// =============================================================================
// IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<L: Setting> ContextData<L> {
    #[inline]
    pub fn as_slice(&self) -> &[ContextEntry<L>] {
        self.inner.as_slice()
    }
    #[track_caller]
    #[inline]
    pub fn push<C, F>(&mut self, context: F)
    where
        C: Context,
        F: FnOnce() -> C,
    {
        self.inner.push(ContextEntry::new(context()));
    }
    #[inline]
    pub fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.inner
            .iter()
            .filter_map(|c| c.downcast::<&(dyn Error + 'static)>())
            .next()
            .copied()
    }
}

// =============================================================================
// TRAIT IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<L: Setting> Clone for ContextData<L> {
    #[inline]
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }
}

// -----------------------------------------------------------------------------
impl<L: Setting> Debug for ContextData<L> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        Debug::fmt(&self.inner, f)
    }
}

// -----------------------------------------------------------------------------
impl<L: Setting> Default for ContextData<L> {
    #[inline]
    fn default() -> Self {
        Self {
            inner: Default::default(),
        }
    }
}

// -----------------------------------------------------------------------------
impl<L: Setting> Display for ContextData<L> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        if !self.inner.is_empty() {
            let mut contexts = self.inner.iter().peekable();
            write!(f, "\n\ncontext:")?;
            while let Some(context) = contexts.next() {
                let (start, next) = match contexts.peek() {
                    Some(_) => ("├─", "│"),
                    None => ("╰─", " "),
                };
                write!(f, "\n{start} {context}")?;
                if L::ENABLED
                    && f.alternate()
                    && let Some(location) = context.location()
                {
                    write!(f, "\n{next}  at {location}")?;
                }
            }
        }
        Ok(())
    }
}
