// =============================================================================
// MODULES
// =============================================================================

// -----------------------------------------------------------------------------
#[cfg(all(feature = "backtrace", feature = "macros"))]
#[cfg(test)]
#[path = "result_ext.tests.rs"]
mod tests;

// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::details::SourceError;
use crate::{Context, Error, TrivialError};

// =============================================================================
// SEALED
// =============================================================================

// -----------------------------------------------------------------------------
mod sealed {
    pub trait Sealed {}
    impl<T, E> Sealed for Result<T, E> {}
}

// =============================================================================
// TRAITS
// =============================================================================

/// Extension functions for `Result<T, E>` relating to the error-kind crate.
pub trait ResultExt: sealed::Sealed {
    /// The error type associated with this result (`Err(_)`).
    type Error: Sized;

    /// The result type associated with this result (`Ok(_)`).
    type Result: Sized;

    /// Convert a result from some foreign error.
    ///
    /// This is equivalent to the following code:
    ///
    /// ```
    /// # use error_kind::{Error, WithContext, ErrorKind, ResultExt, TrivialError};
    /// # #[derive(Clone, Copy, Debug, ErrorKind)]
    /// # enum MyErrorKind { Variant }
    /// # #[derive(Clone, Copy, Debug, Error)]
    /// # struct TargetError(MyErrorKind);
    /// # let result = Result::<(), std::io::Error>::Ok(());
    /// # let error_kind = MyErrorKind::Variant;
    /// # let end_result: Result<(), TargetError> =
    /// match result {
    ///     Ok(value) => Ok(value),
    ///     Err(error) => Err(TargetError::new(error_kind.into())),
    /// }
    /// # ;
    /// ```
    fn map_err_kind<EK>(self, error_kind: impl Into<EK::Kind>) -> Result<Self::Result, EK>
    where
        EK: Error + TrivialError;

    /// Convert a result from some foreign error, capturing the error context.
    ///
    /// This is equivalent to the following code:
    ///
    /// ```
    /// # use error_kind::{Error, WithContext, ErrorKind, ResultExt, TrivialError};
    /// # #[derive(Clone, Copy, Debug, ErrorKind)]
    /// # enum MyErrorKind { Variant }
    /// # #[derive(Clone, Copy, Debug, Error)]
    /// # struct TargetError(MyErrorKind);
    /// # let result = Result::<(), std::io::Error>::Ok(());
    /// # let error_kind = MyErrorKind::Variant;
    /// # let end_result: Result<(), TargetError> =
    /// match result {
    ///     Ok(value) => Ok(value),
    ///     Err(error) => Err(
    ///         TargetError::new(error_kind.into()).with_context(|| error)
    ///     ),
    /// }
    /// # ;
    /// ```
    fn map_err_kind_with_context<EK>(
        self,
        error_kind: impl Into<EK::Kind>,
    ) -> Result<Self::Result, EK>
    where
        Self::Error: core::error::Error + Context,
        EK: Error + TrivialError;
}

// =============================================================================
// TRAIT IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<T, E> ResultExt for Result<T, E> {
    type Error = E;
    type Result = T;

    #[track_caller]
    #[inline]
    fn map_err_kind<EK>(self, error_kind: impl Into<EK::Kind>) -> Result<Self::Result, EK>
    where
        EK: Error + TrivialError,
    {
        match self {
            Ok(value) => Ok(value),
            Err(_err) => Err(EK::new(error_kind.into())),
        }
    }

    #[track_caller]
    #[inline]
    fn map_err_kind_with_context<EK>(
        self,
        error_kind: impl Into<EK::Kind>,
    ) -> Result<Self::Result, EK>
    where
        Self::Error: core::error::Error + Context,
        EK: Error + TrivialError,
    {
        match self {
            Ok(value) => Ok(value),
            Err(err) => Err(EK::new(error_kind.into()).with_context(|| SourceError(err))),
        }
    }
}
