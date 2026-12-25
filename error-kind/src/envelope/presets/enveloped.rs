// =============================================================================
// MODULES
// =============================================================================

// -----------------------------------------------------------------------------
#[cfg(test)]
#[path = "enveloped.tests.rs"]
mod tests;

// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::ErrorKind;
use crate::envelope::setting::Setting;
use crate::envelope::{ConfigurableEnvelope, Disabled};
use core::marker::PhantomData;

// =============================================================================
// TYPES
// =============================================================================

// -----------------------------------------------------------------------------
pub struct Options<L>(PhantomData<L>);
impl<L: Setting> crate::envelope::Options for Options<L> {
    type Backtrace = Disabled;
    type Context = Disabled;
    type Description = Disabled;
    type Location = L;
}

/// An envelope that collects only the error kind.
///
/// # Collects
///
/// - error kind
/// - source location (if L = Enabled)
///
/// # When To Use
///
/// When you don't want any other information, but you do want to format it and
/// treat it very similarly to any other enveloped error.
///
/// # Example Display
///
/// When printed normally (`"{error}"`):
///
/// ```text
/// error: static error code
/// ```
///
/// When printed in alternate form (`"{error:#}"`) (if `L = Enabled`):
///
/// ```text
/// error: static error code
///   at my-crate/src/main.rs:25:16
/// ```
pub type Enveloped<K, L = Disabled> = ConfigurableEnvelope<K, Options<L>>;

// =============================================================================
// IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<K: ErrorKind, L: Setting> Enveloped<K, L> {
    /// Returns the error kind from the envelope.
    pub fn error_kind(&self) -> K {
        self.kind
    }
}
