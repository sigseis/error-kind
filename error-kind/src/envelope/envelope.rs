// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::details::Description;
use crate::{ErrorContext, ErrorKind};
use core::fmt::{Debug, Display};

// =============================================================================
// TRAITS
// =============================================================================

/// Wraps an [`ErrorKind`] collecting optional debugging information.
///
/// For more information about this trait, see the [`envelope`] module.
///
/// [`envelope`]: crate::envelope
pub trait Envelope: ErrorContext + Debug + Display {
    /// The `ErrorKind` contained within this envelope.
    type Kind: ErrorKind;

    /// How to map one `ErrorKind` to another within this envelope.
    type Envelope<K: ErrorKind>: Envelope;

    /// Converts the underlying error kind into a compatible error kind.
    fn convert<K>(self) -> Self::Envelope<K>
    where
        K: ErrorKind + From<Self::Kind>;

    /// The error kind held within this envelope.
    fn error_kind(&self) -> Self::Kind;

    /// Constructs a new envelope with the provided `error_kind`.
    fn new(error_kind: Self::Kind) -> Self;

    /// Returns the source of this error (if one is known).
    ///
    /// This is the first entry within context to be able to downcast to `Error`
    /// (semantically this is the error lowest in the stack, nearest to where
    /// the error was actually emitted).
    ///
    /// If your envelope doesn't collect context information, *or* if none of
    /// the context information is able to be casted as an `Error`, this will
    /// return `None`.
    #[inline]
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        None
    }

    /// Constructs a new envelope with the provided `error_kind` and
    /// `description`.
    fn with_description<D>(error_kind: Self::Kind, description: D) -> Self
    where
        D: Description;
}
