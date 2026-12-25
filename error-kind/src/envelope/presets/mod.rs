// =============================================================================
// MODULES
// =============================================================================

// -----------------------------------------------------------------------------
mod described;
#[cfg(feature = "alloc")]
mod detailed;
#[cfg(feature = "backtrace")]
mod diagnostic;
mod enveloped;

// =============================================================================
// RE-EXPORTS
// =============================================================================

// -----------------------------------------------------------------------------
pub use described::Described;
#[cfg(feature = "alloc")]
pub use detailed::Detailed;
#[cfg(feature = "backtrace")]
pub use diagnostic::Diagnostic;
pub use enveloped::Enveloped;
