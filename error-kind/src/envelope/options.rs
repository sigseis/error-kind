// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::envelope::setting::Setting;

// =============================================================================
// TRAITS
// =============================================================================

/// A trait for configuring the default envelope at compile-time.
///
/// See the documentation for [`ConfigurableEnvelope`] to understand how to use
/// this trait.
///
/// [`ConfigurableEnvelope`]: crate::envelope::ConfigurableEnvelope
pub trait Options {
    /// Whether to collect a backtrace on error or not.
    type Backtrace: Setting;

    /// Whether to collect context information while bubbling up an error or not.
    type Context: Setting;

    /// Whether to collect an error description on error or not.
    type Description: Setting;

    /// Whether to collect the location of an error or not.
    type Location: Setting;
}
