// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use core::fmt::{Debug, Display, Formatter};
use std::backtrace::{Backtrace, BacktraceStatus};
use std_alloc::sync::Arc;

// =============================================================================
// TYPES
// =============================================================================

// -----------------------------------------------------------------------------
#[derive(Clone, Default)]
pub(crate) struct BacktraceData {
    inner: Option<Arc<Backtrace>>,
}

// =============================================================================
// IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl BacktraceData {
    #[track_caller]
    #[inline]
    pub fn capture() -> Self {
        let backtrace = Backtrace::capture();
        Self {
            inner: match backtrace.status() {
                BacktraceStatus::Captured => Some(Arc::new(backtrace)),
                _ => None,
            },
        }
    }

    #[inline]
    pub fn has_backtrace(&self) -> bool {
        self.inner.is_some()
    }
}

// =============================================================================
// TRAIT IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl Debug for BacktraceData {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        Debug::fmt(&self.inner, f)
    }
}

// -----------------------------------------------------------------------------
impl Display for BacktraceData {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        if let Some(backtrace) = self.inner.as_ref() {
            write!(f, "\n\nbacktrace:")?;
            write!(f, "\n{backtrace:#}")?;
        }
        Ok(())
    }
}
