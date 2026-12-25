#![doc = include_str!("README.md")]

// =============================================================================
// MODULES
// =============================================================================

// -----------------------------------------------------------------------------
mod configurable_envelope;
#[cfg(feature = "alloc")]
mod context_entry;
mod data;
mod envelope;
mod maybe;
mod options;
mod presets;
mod setting;
mod storage;

// =============================================================================
// RE-EXPORTS
// =============================================================================

// -----------------------------------------------------------------------------
pub(crate) use configurable_envelope::*;
#[cfg(feature = "alloc")]
pub(crate) use context_entry::*;
pub use envelope::*;
pub(crate) use maybe::*;
pub(crate) use options::*;
pub use presets::*;
pub use setting::{Disabled, Enabled};
pub(crate) use storage::*;
