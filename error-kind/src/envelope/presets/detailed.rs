// =============================================================================
// MODULES
// =============================================================================

// -----------------------------------------------------------------------------
#[cfg(test)]
#[path = "detailed.tests.rs"]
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
    type Context = Enabled;
    type Description = Enabled;
    type Location = L;
}

/// An envelope that collects detailed information.
///
/// This is similar to [`Diagnostic`], except that it *doesn't* capture a
/// backtrace.
///
/// [`Diagnostic`]: crate::envelope::Diagnostic
///
/// # Collects
///
/// - context
/// - description
/// - error kind
/// - source location (if L = Enabled)
///
/// # When To Use
///
/// When you want to provide the most information to your end-users about a
/// failure without printing (or event collecting) any backtrace information.
///
/// # Example Display
///
/// When printed normally (`"{error}"`):
///
/// ```text
/// error: static error code
///
/// description:
///   Detailed dynamic error message.
///
/// context:
/// ├─ we found that a (12) is not b (34)
/// ╰─ while working in my_procedure (a: 12, b: 34)
/// ```
///
/// When printed in alternate form (`"{error:#}"`) (if `L = Enabled`):
///
/// ```text
/// error: static error code
///   at my-crate/src/main.rs:25:16
///
/// description:
///   Detailed dynamic error message.
///
/// context:
/// ├─ we found that a (12) is not b (34)
/// │  at my-crate/src/main.rs:25:16
/// ╰─ while working in my_procedure (a: 12, b: 34)
///    at my-crate/src/main.rs:22:1
/// ```
pub type Detailed<K, L = Disabled> = ConfigurableEnvelope<K, Options<L>>;

// =============================================================================
// IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<K: ErrorKind, L: Setting> Detailed<K, L> {
    /// Returns the error kind from the envelope.
    pub fn error_kind(&self) -> K {
        self.kind
    }
}
