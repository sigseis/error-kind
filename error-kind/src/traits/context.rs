// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use core::any::Any;
use core::fmt::{Debug, Display};

// =============================================================================
// TRAITS
// =============================================================================

/// A marker trait denoting a piece of context information.
///
/// These types are supposed to be passed into the [`WithContext`] functions.
///
/// [`WithContext`]: crate::WithContext
pub trait Context: Any + Debug + Display + Send + Sync + 'static {}

// =============================================================================
// IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl dyn Context {
    /// Attempts to cast the context to type `T`, returning `None` on failure.
    #[inline]
    pub fn downcast_ref<T: Any + 'static>(&self) -> Option<&T> {
        <dyn Any>::downcast_ref::<T>(self)
    }

    /// Attempts to mutably cast the context to type `T`, returning `None` on
    /// failure.
    #[inline]
    pub fn downcast_mut<T: Any + 'static>(&mut self) -> Option<&mut T> {
        <dyn Any>::downcast_mut::<T>(self)
    }
}

// =============================================================================
// TRAIT IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<T: Any + Debug + Display + Send + Sync + 'static> Context for T {}
