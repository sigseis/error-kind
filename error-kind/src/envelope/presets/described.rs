// =============================================================================
// MODULES
// =============================================================================

// -----------------------------------------------------------------------------
#[cfg(test)]
#[path = "described.tests.rs"]
mod tests;

// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::ErrorKind;
use crate::envelope::setting::Setting;
use crate::envelope::{ConfigurableEnvelope, Disabled, Enabled};
use core::marker::PhantomData;

// =============================================================================
// TYPES
// =============================================================================

// -----------------------------------------------------------------------------
pub struct Options<L>(PhantomData<L>);
impl<L: Setting> crate::envelope::Options for Options<L> {
    type Backtrace = Disabled;
    type Context = Disabled;
    type Description = Enabled;
    type Location = L;
}

/// An envelope that collects error descriptions.
///
/// # Collects
///
/// - description
/// - error kind
/// - source location (if L = Enabled)
///
/// # When To Use
///
/// When you primarily want to return error codes, but you also think some
/// detailed error string is okay to pass back to the client.
///
/// # Example Display
///
/// When printed normally (`"{error}"`):
///
/// ```text
/// error: static error code
///
/// description:
///   Detailed error message describing what has gone wrong to the user.
/// ```
///
/// When printed in alternate form (`"{error:#}"`) (if `L = Enabled`):
///
/// ```text
/// error: static error code
///   at my-crate/src/main.rs:25:16
///
/// description:
///   Detailed error message describing what has gone wrong to the user.
/// ```
pub type Described<K, L = Disabled> = ConfigurableEnvelope<K, Options<L>>;

// =============================================================================
// IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<K: ErrorKind, L: Setting> Described<K, L> {
    /// Returns the error kind from the envelope.
    pub fn error_kind(&self) -> K {
        self.kind
    }
}
