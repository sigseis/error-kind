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

    /// Convert a result from some foreign error by mapping it to an error kind.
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
    /// # fn mapper(_: &std::io::Error) -> MyErrorKind { MyErrorKind::Variant };
    /// # let end_result: Result<(), TargetError> =
    /// match result {
    ///     Ok(value) => Ok(value),
    ///     Err(error) => Err(TargetError::new(mapper(&error))),
    /// }
    /// # ;
    /// ```
    fn map_err_kind<EK>(self, f: impl FnOnce(&Self::Error) -> EK::Kind) -> Result<Self::Result, EK>
    where
        EK: Error + TrivialError;

    /// Convert a result from some foreign error by mapping it to an error kind,
    /// capturing the error of the original result as plain context.
    ///
    /// You usually want to capture the error as a [`SourceError`]. If that's
    /// the case, use [`map_err_kind_source`] instead.
    ///
    /// [`map_err_kind_source`]: Self::map_err_kind_source
    ///
    /// This is equivalent to the following code:
    ///
    /// ```
    /// # use error_kind::details::SourceError;
    /// # use error_kind::{Error, WithContext, ErrorKind, ResultExt, TrivialError};
    /// # #[derive(Clone, Copy, Debug, ErrorKind)]
    /// # enum MyErrorKind { Variant }
    /// # #[derive(Clone, Copy, Debug, Error)]
    /// # struct TargetError(MyErrorKind);
    /// # let result = Result::<(), std::io::Error>::Ok(());
    /// # fn mapper(_: &std::io::Error) -> MyErrorKind { MyErrorKind::Variant };
    /// # let end_result: Result<(), TargetError> =
    /// match result {
    ///     Ok(value) => Ok(value),
    ///     Err(error) => Err(
    ///         TargetError::new(mapper(&error)).with_context(|| SourceError(error))
    ///     ),
    /// }
    /// # ;
    /// ```
    fn map_err_kind_context<EK>(
        self,
        f: impl FnOnce(&Self::Error) -> EK::Kind,
    ) -> Result<Self::Result, EK>
    where
        Self::Error: Context,
        EK: Error + TrivialError;

    /// Convert a result from some foreign error by mapping it to an error kind,
    /// capturing the error of the original result as a source error.
    ///
    /// This is equivalent to the following code:
    ///
    /// ```
    /// # use error_kind::details::SourceError;
    /// # use error_kind::{Error, WithContext, ErrorKind, ResultExt, TrivialError};
    /// # #[derive(Clone, Copy, Debug, ErrorKind)]
    /// # enum MyErrorKind { Variant }
    /// # #[derive(Clone, Copy, Debug, Error)]
    /// # struct TargetError(MyErrorKind);
    /// # let result = Result::<(), std::io::Error>::Ok(());
    /// # fn mapper(_: &std::io::Error) -> MyErrorKind { MyErrorKind::Variant };
    /// # let end_result: Result<(), TargetError> =
    /// match result {
    ///     Ok(value) => Ok(value),
    ///     Err(error) => Err(
    ///         TargetError::new(mapper(&error)).with_context(|| SourceError(error))
    ///     ),
    /// }
    /// # ;
    /// ```
    fn map_err_kind_source<EK>(
        self,
        f: impl FnOnce(&Self::Error) -> EK::Kind,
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
    fn map_err_kind<EK>(self, f: impl FnOnce(&Self::Error) -> EK::Kind) -> Result<Self::Result, EK>
    where
        EK: Error + TrivialError,
    {
        match self {
            Ok(value) => Ok(value),
            Err(err) => Err(EK::new(f(&err))),
        }
    }

    #[track_caller]
    #[inline]
    fn map_err_kind_context<EK>(
        self,
        f: impl FnOnce(&Self::Error) -> EK::Kind,
    ) -> Result<Self::Result, EK>
    where
        Self::Error: Context,
        EK: Error + TrivialError,
    {
        match self {
            Ok(value) => Ok(value),
            Err(err) => Err(EK::new(f(&err)).with_context(|| err)),
        }
    }

    #[track_caller]
    #[inline]
    fn map_err_kind_source<EK>(
        self,
        f: impl FnOnce(&Self::Error) -> EK::Kind,
    ) -> Result<Self::Result, EK>
    where
        Self::Error: core::error::Error + Context,
        EK: Error + TrivialError,
    {
        match self {
            Ok(value) => Ok(value),
            Err(err) => Err(EK::new(f(&err)).with_context(|| SourceError(err))),
        }
    }
}
