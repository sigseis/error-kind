// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::details::ContextBinding;
use crate::envelope::setting::Setting;
use crate::envelope::{Enabled, Maybe};
use core::fmt::{Debug, Display, Formatter};
use core::panic::Location;
use std_alloc::sync::Arc;

// =============================================================================
// TYPES
// =============================================================================

/// An entry providing context information and an optional location.
pub(crate) struct ContextEntry<L: Setting> {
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

    pub fn as_error(&self) -> Option<&(dyn core::error::Error + 'static)> {
        self.data.as_error()
    }

    #[cfg(all(feature = "macros", test))]
    pub fn downcast<T: core::any::Any + 'static>(&self) -> Option<&T> {
        let any: &dyn core::any::Any = self.data.as_context();
        any.downcast_ref()
    }

    #[inline]
    pub(crate) fn location_opt(&self) -> Option<&'static Location<'static>> {
        self.location.as_ref_opt().copied()
    }
}

// -----------------------------------------------------------------------------
impl ContextEntry<Enabled> {
    #[cfg(test)]
    #[inline]
    pub fn location(&self) -> &'static Location<'static> {
        self.location.as_ref()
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
        let mut debug = f.debug_struct("ContextEntry");
        debug.field("data", self.data.as_context());
        if L::ENABLED {
            debug.field("location", &self.location);
        }
        debug.finish()
    }
}

// -----------------------------------------------------------------------------
impl<L: Setting> Display for ContextEntry<L> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        Display::fmt(self.data.as_context(), f)
    }
}
