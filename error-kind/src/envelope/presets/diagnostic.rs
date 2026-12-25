// =============================================================================
// MODULES
// =============================================================================

// -----------------------------------------------------------------------------
#[cfg(test)]
#[path = "diagnostic.tests.rs"]
mod tests;

// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::ErrorKind;
use crate::envelope::setting::Setting;
use crate::envelope::{ConfigurableEnvelope, Enabled};
use core::marker::PhantomData;

// =============================================================================
// TYPES
// =============================================================================

// -----------------------------------------------------------------------------
pub struct Options<L>(PhantomData<L>);
impl<L: Setting> crate::envelope::Options for Options<L> {
    type Backtrace = Enabled;
    type Context = Enabled;
    type Description = Enabled;
    type Location = L;
}

/// An envelope that collects detailed diagnostic information.
///
/// This is similar to [`Detailed`], except that it captures a backtrace and
/// source code locations.
///
/// [`Detailed`]: crate::envelope::Detailed
///
/// The backtrace will only be collected if the `backtrace` feature is enabled,
/// *and* either `RUST_BACKTRACE` or `RUST_LIB_BACKTRACE` are set.
///
/// # Collects
///
/// - backtrace *(if enabled)*
/// - context
/// - description
/// - error kind
/// - source location (if L = Enabled)
///
/// # When To Use
///
/// When you are debugging an issue with your crate, or you want to allow a
/// dependant to debug an issue with your crate.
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
///
/// backtrace:
///    {Backtrace printed here!}
/// ```
pub type Diagnostic<K, L = Enabled> = ConfigurableEnvelope<K, Options<L>>;

// =============================================================================
// IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<K: ErrorKind, L: Setting> Diagnostic<K, L> {
    /// Returns the error kind from the envelope.
    pub fn error_kind(&self) -> K {
        self.kind
    }
}
