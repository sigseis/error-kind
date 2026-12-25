// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::details::Description;
use crate::{ErrorKind, WithContext};
use core::fmt::{Debug, Display};
#[cfg(feature = "alloc")]
use std_alloc::rc::Rc;
#[cfg(feature = "alloc")]
use std_alloc::sync::Arc;

// =============================================================================
// TRAITS
// =============================================================================

/// Wraps an [`ErrorKind`] collecting optional debugging information.
///
/// For more information about this trait, see the [`envelope`] module.
///
/// [`envelope`]: crate::envelope
pub trait Envelope: Clone + Debug + Display + WithContext {
    /// The `ErrorKind` contained within this envelope.
    type Kind: ErrorKind;

    /// How to map one `ErrorKind` to another within this envelope.
    type Envelope<K: ErrorKind>: Envelope<Kind = K>;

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

// =============================================================================
// TRAIT IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
impl<E: Envelope> Envelope for Arc<E> {
    type Kind = E::Kind;
    type Envelope<T: ErrorKind> = Arc<E::Envelope<T>>;

    #[track_caller]
    #[inline]
    fn convert<T>(self) -> Self::Envelope<T>
    where
        T: ErrorKind + From<Self::Kind>,
    {
        Arc::new(Arc::unwrap_or_clone(self).convert())
    }

    #[track_caller]
    #[inline]
    fn error_kind(&self) -> Self::Kind {
        (**self).error_kind()
    }

    #[track_caller]
    #[inline]
    fn new(kind: Self::Kind) -> Self {
        Arc::new(Envelope::new(kind))
    }

    #[inline]
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        (**self).source()
    }

    #[track_caller]
    #[inline]
    fn with_description<D>(kind: Self::Kind, description: D) -> Self
    where
        D: Description,
    {
        Arc::new(Envelope::with_description(kind, description))
    }
}

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
impl<E: Envelope> Envelope for Rc<E> {
    type Kind = E::Kind;
    type Envelope<T: ErrorKind> = Rc<E::Envelope<T>>;

    #[track_caller]
    #[inline]
    fn convert<T>(self) -> Self::Envelope<T>
    where
        T: ErrorKind + From<Self::Kind>,
    {
        Rc::new(Rc::unwrap_or_clone(self).convert())
    }

    #[track_caller]
    #[inline]
    fn error_kind(&self) -> Self::Kind {
        (**self).error_kind()
    }

    #[track_caller]
    #[inline]
    fn new(kind: Self::Kind) -> Self {
        Rc::new(Envelope::new(kind))
    }

    #[inline]
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        (**self).source()
    }

    #[track_caller]
    #[inline]
    fn with_description<D>(kind: Self::Kind, description: D) -> Self
    where
        D: Description,
    {
        Rc::new(Envelope::with_description(kind, description))
    }
}
