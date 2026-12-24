// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::details::ContextBinding;
use crate::envelope::Maybe;
use crate::envelope::setting::Setting;
use core::any::Any;
use core::fmt::{Debug, Display, Formatter};
use core::panic::Location;
use std_alloc::sync::Arc;

// =============================================================================
// TYPES
// =============================================================================

/// An entry providing context information and an optional location.
pub struct ContextEntry<L: Setting> {
    data: Arc<dyn ContextBinding>,
    location: Maybe<&'static Location<'static>, L>,
}

// =============================================================================
// IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<L: Setting> ContextEntry<L> {
    #[track_caller]
    #[inline]
    pub(crate) fn new<T: ContextBinding>(value: T) -> Self {
        Self {
            data: Arc::new(value),
            location: Maybe::new(Location::caller()),
        }
    }

    /// Attempts to cast the context to a dynamic error.
    pub fn as_error(&self) -> Option<&(dyn core::error::Error + 'static)> {
        self.data.as_error()
    }

    /// Attempts to cast the context to type `T`, returning `None` on failure.
    #[inline]
    pub fn downcast<T: Any + 'static>(&self) -> Option<&T> {
        let any: &dyn Any = self.data.as_context();
        any.downcast_ref()
    }

    /// Whether the type contained by this context matches `T`.
    #[inline]
    #[must_use]
    pub fn is<T: Any + 'static>(&self) -> bool {
        let any: &dyn Any = self.data.as_context();
        any.is::<T>()
    }

    /// Returns the location in code that provided the context.
    ///
    /// A location will be known if the context entry is `L = Enabled`.
    /// Otherwise, the location will not be known.
    #[inline]
    pub fn location(&self) -> Option<&'static Location<'static>> {
        self.location.as_ref_opt().copied()
    }
}

// =============================================================================
// TRAIT IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<L: Setting> Clone for ContextEntry<L> {
    #[inline]
    fn clone(&self) -> Self {
        Self {
            data: self.data.clone(),
            location: self.location.clone(),
        }
    }
}

// -----------------------------------------------------------------------------
impl<L: Setting> Debug for ContextEntry<L> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("ContextEntry")
            .field("data", self.data.as_context())
            .field("location", &self.location)
            .finish()
    }
}

// -----------------------------------------------------------------------------
impl<L: Setting> Display for ContextEntry<L> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        Display::fmt(self.data.as_context(), f)
    }
}
