// =============================================================================
// MODULES
// =============================================================================

// -----------------------------------------------------------------------------
#[cfg(all(feature = "backtrace", feature = "macros"))]
#[cfg(test)]
#[path = "option_ext.tests.rs"]
mod tests;

// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::{Context, Error, TrivialError};

// =============================================================================
// SEALED
// =============================================================================

// -----------------------------------------------------------------------------
mod sealed {
    pub trait Sealed {}
    impl<T> Sealed for Option<T> {}
}

// =============================================================================
// TRAITS
// =============================================================================

/// Extension functions for `Option<T>` relating to the error-kind crate.
pub trait OptionExt: sealed::Sealed {
    /// The error type associated with this option (`Some(_)`).
    type Value: Sized;

    /// Convert `Some` to `Ok(value)`, or constructs an `Err` containing an
    /// error with the provided error kind.
    ///
    /// This is equivalent to the following code:
    ///
    /// ```
    /// # use error_kind::{Error, ErrorContext, ErrorKind, ResultExt, TrivialError};
    /// # #[derive(Clone, Copy, Debug, ErrorKind)]
    /// # enum MyErrorKind { Variant }
    /// # #[derive(Clone, Copy, Debug, Error)]
    /// # struct TargetError(MyErrorKind);
    /// # let option = Option::<String>::None;
    /// # let error_kind = MyErrorKind::Variant;
    /// # let end_result: Result<String, TargetError> =
    /// match option {
    ///     Some(value) => Ok(value),
    ///     None => Err(TargetError::new(error_kind.into())),
    /// }
    /// # ;
    /// ```
    fn ok_or_err_kind<EK>(self, error_kind: impl Into<EK::Kind>) -> Result<Self::Value, EK>
    where
        EK: Error + TrivialError;

    /// Maps any `Some` value to an error with the provided error kind.
    ///
    /// This is equivalent to the following code:
    ///
    /// ```
    /// # use error_kind::{Error, ErrorContext, ErrorKind, ResultExt, TrivialError};
    /// # #[derive(Clone, Copy, Debug, ErrorKind)]
    /// # enum MyErrorKind { Variant }
    /// # #[derive(Clone, Copy, Debug, Error)]
    /// # struct TargetError(MyErrorKind);
    /// # let option = Option::<std::io::Error>::None;
    /// # let error_kind = MyErrorKind::Variant;
    /// # let end_option: Option<TargetError> =
    /// match option {
    ///     Some(_value) => Some(TargetError::new(error_kind.into())),
    ///     None => None,
    /// }
    /// # ;
    /// ```
    fn map_to_err_kind<EK>(self, error_kind: impl Into<EK::Kind>) -> Option<EK>
    where
        EK: Error + TrivialError;

    /// Maps any `Some` value to an error with the provided error kind,
    /// capturing whatever was originally in `Some` as context information.
    ///
    /// This is equivalent to the following code:
    ///
    /// ```
    /// # use error_kind::{Error, ErrorContext, ErrorKind, ResultExt, TrivialError};
    /// # #[derive(Clone, Copy, Debug, ErrorKind)]
    /// # enum MyErrorKind { Variant }
    /// # #[derive(Clone, Copy, Debug, Error)]
    /// # struct TargetError(MyErrorKind);
    /// # let option = Option::<std::io::Error>::None;
    /// # let error_kind = MyErrorKind::Variant;
    /// # let end_option: Option<TargetError> =
    /// match option {
    ///     Some(error) => Some(
    ///         TargetError::new(error_kind.into()).with_context(|| error)
    ///     ),
    ///     None => None,
    /// }
    /// # ;
    /// ```
    fn map_to_err_kind_with_context<EK>(self, error_kind: impl Into<EK::Kind>) -> Option<EK>
    where
        Self::Value: Context,
        EK: Error + TrivialError;
}

// =============================================================================
// TRAIT IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<T> OptionExt for Option<T> {
    type Value = T;

    #[allow(clippy::manual_map)] // Messes with #[track_caller]
    #[track_caller]
    #[inline]
    fn ok_or_err_kind<EK>(self, error_kind: impl Into<EK::Kind>) -> Result<Self::Value, EK>
    where
        EK: Error + TrivialError,
    {
        match self {
            Some(value) => Ok(value),
            None => Err(EK::new(error_kind.into())),
        }
    }

    #[allow(clippy::manual_map)] // Messes with #[track_caller]
    #[track_caller]
    #[inline]
    fn map_to_err_kind<EK>(self, error_kind: impl Into<EK::Kind>) -> Option<EK>
    where
        EK: Error + TrivialError,
    {
        match self {
            Some(_err) => Some(EK::new(error_kind.into())),
            None => None,
        }
    }

    #[allow(clippy::manual_map)] // Messes with #[track_caller]
    #[track_caller]
    #[inline]
    fn map_to_err_kind_with_context<EK>(self, error_kind: impl Into<EK::Kind>) -> Option<EK>
    where
        Self::Value: Context,
        EK: Error + TrivialError,
    {
        match self {
            Some(err) => Some(EK::new(error_kind.into()).with_context(|| err)),
            None => None,
        }
    }
}
