// =============================================================================
// MODULES
// =============================================================================

// -----------------------------------------------------------------------------
#[cfg(test)]
#[path = "context_binding.tests.rs"]
mod tests;

// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::Context;

// =============================================================================
// TRAITS
// =============================================================================

// -----------------------------------------------------------------------------
mod sealed {
    use super::*;
    pub trait Sealed {}
    impl<C: Context> Sealed for C {}
    impl<C: core::error::Error + Context> Sealed for SourceError<C> {}
}

/// A marker trait denoting a piece of context information.
///
/// These types are supposed to be passed into the [`WithContext`] functions.
///
/// [`WithContext`]: crate::WithContext
pub trait ContextBinding: sealed::Sealed + Send + Sync + 'static {
    /// Casts the context binding to the context value.
    fn as_context(&self) -> &dyn Context;

    /// Fallibly casts the context binding to an error value.
    fn as_error(&self) -> Option<&(dyn core::error::Error + 'static)>;
}

// =============================================================================
// TYPES
// =============================================================================

/// Wraps an error context to register it as a source error.
///
/// Adding errors as context information plainly will not register them as
/// source errors. So in order for the value to be considered a source error
/// you must wrap it in this structure.
pub struct SourceError<E: core::error::Error + Context>(
    /// The error value.
    pub E,
);

// =============================================================================
// TRAIT IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<C: Context> ContextBinding for C {
    #[inline(always)]
    fn as_context(&self) -> &dyn Context {
        self
    }
    #[inline(always)]
    fn as_error(&self) -> Option<&(dyn core::error::Error + 'static)> {
        None
    }
}

// -----------------------------------------------------------------------------
impl<C: core::error::Error + Context> ContextBinding for SourceError<C> {
    #[inline(always)]
    fn as_context(&self) -> &dyn Context {
        &self.0
    }
    #[inline(always)]
    fn as_error(&self) -> Option<&(dyn core::error::Error + 'static)> {
        Some(&self.0)
    }
}
