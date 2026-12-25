// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use super::*;
use crate::envelope::Envelope;
use crate::test::ExternalError;
#[cfg(feature = "alloc")]
use core::num::ParseIntError;

// =============================================================================
// HELPER TYPES
// =============================================================================

// -----------------------------------------------------------------------------
#[derive(Copy, Clone, Debug, crate::ErrorKind, PartialEq)]
enum ErrorKind {
    FailedToConvert,
    FileNotFound,
}

// -----------------------------------------------------------------------------
fn read_file(file: &str) -> Result<&'static str, ExternalError> {
    match file {
        "missing-file.txt" => Err(ExternalError("file not found")),
        "invalid-file.txt" => Ok("invalid-file"),
        _ => Ok("0"),
    }
}

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
macro_rules! test_extension_captured {
    (
        module=$module:ident,
        envelope=$envelope:ty,
    ) => {
        mod $module {
            use super::*;

            // -----------------------------------------------------------------
            #[derive(Clone, Debug, crate::Error)]
            struct Error($envelope);

            // -----------------------------------------------------------------
            #[test]
            fn map_err_kind() {
                fn some_function(file: &str) -> Result<u64, Error> {
                    read_file(file)
                        .map_err_kind(|_| ErrorKind::FileNotFound)?
                        .parse()
                        .map_err_kind(|_| ErrorKind::FailedToConvert)
                }
                let error = some_function("missing-file.txt").unwrap_err();
                assert_eq!(error.0.error_kind(), ErrorKind::FileNotFound);
                assert!(error.0.context().is_empty());
                assert!(error.0.source().is_none()); // Not captured.
                let error = some_function("invalid-file.txt").unwrap_err();
                assert_eq!(error.0.error_kind(), ErrorKind::FailedToConvert);
                assert!(error.0.context().is_empty());
                assert!(error.0.source().is_none()); // Not captured.
            }

            // -----------------------------------------------------------------
            #[test]
            fn map_err_kind_context() {
                fn some_function(file: &str) -> Result<u64, Error> {
                    read_file(file)
                        .map_err_kind_context(|_| ErrorKind::FileNotFound)?
                        .parse()
                        .map_err_kind_context(|_| ErrorKind::FailedToConvert)
                }
                let error = some_function("missing-file.txt").unwrap_err();
                assert_eq!(error.0.error_kind(), ErrorKind::FileNotFound);
                assert!(error.0.context()[0].downcast::<ExternalError>().is_some());
                assert!(error.0.context()[0].downcast::<ParseIntError>().is_none());
                assert!(error.0.source().is_none()); // Not captured as source error.
                let error = some_function("invalid-file.txt").unwrap_err();
                assert_eq!(error.0.error_kind(), ErrorKind::FailedToConvert);
                assert!(error.0.context()[0].downcast::<ExternalError>().is_none());
                assert!(error.0.context()[0].downcast::<ParseIntError>().is_some());
                assert!(error.0.source().is_none()); // Not captured as source error.
            }

            // -----------------------------------------------------------------
            #[test]
            fn map_err_kind_source() {
                fn some_function(file: &str) -> Result<u64, Error> {
                    read_file(file)
                        .map_err_kind_source(|_| ErrorKind::FileNotFound)?
                        .parse()
                        .map_err_kind_source(|_| ErrorKind::FailedToConvert)
                }
                let error = some_function("missing-file.txt").unwrap_err();
                assert_eq!(error.0.error_kind(), ErrorKind::FileNotFound);
                assert!(error.0.context()[0].downcast::<ExternalError>().is_some());
                assert!(error.0.context()[0].downcast::<ParseIntError>().is_none());
                assert!(
                    error
                        .0
                        .source()
                        .and_then(|s| s.downcast_ref::<ExternalError>())
                        .is_some()
                );
                let error = some_function("invalid-file.txt").unwrap_err();
                assert_eq!(error.0.error_kind(), ErrorKind::FailedToConvert);
                assert!(error.0.context()[0].downcast::<ExternalError>().is_none());
                assert!(error.0.context()[0].downcast::<ParseIntError>().is_some());
                assert!(
                    error
                        .0
                        .source()
                        .and_then(|s| s.downcast_ref::<ParseIntError>())
                        .is_some()
                );
            }
        }
    };
}

// -----------------------------------------------------------------------------
macro_rules! test_extension_non_captured {
    (
        module=$module:ident,
        envelope=$envelope:ty,
    ) => {
        mod $module {
            use super::*;

            // -----------------------------------------------------------------
            #[derive(Clone, Debug, crate::Error)]
            struct Error($envelope);

            // -----------------------------------------------------------------
            #[test]
            fn map_err_kind() {
                fn some_function(file: &str) -> Result<u64, Error> {
                    read_file(file)
                        .map_err_kind(|_| ErrorKind::FileNotFound)?
                        .parse()
                        .map_err_kind(|_| ErrorKind::FailedToConvert)
                }
                let error = some_function("missing-file.txt").unwrap_err();
                assert_eq!(error.0.error_kind(), ErrorKind::FileNotFound);
                assert!(error.0.source().is_none());
                let error = some_function("invalid-file.txt").unwrap_err();
                assert_eq!(error.0.error_kind(), ErrorKind::FailedToConvert);
                assert!(error.0.source().is_none());
            }

            // -----------------------------------------------------------------
            #[test]
            fn map_err_kind_context() {
                fn some_function(file: &str) -> Result<u64, Error> {
                    read_file(file)
                        .map_err_kind_context(|_| ErrorKind::FileNotFound)?
                        .parse()
                        .map_err_kind_context(|_| ErrorKind::FailedToConvert)
                }
                let error = some_function("missing-file.txt").unwrap_err();
                assert_eq!(error.0.error_kind(), ErrorKind::FileNotFound);
                assert!(error.0.source().is_none());
                let error = some_function("invalid-file.txt").unwrap_err();
                assert_eq!(error.0.error_kind(), ErrorKind::FailedToConvert);
                assert!(error.0.source().is_none());
            }

            // -----------------------------------------------------------------
            #[test]
            fn map_err_kind_source() {
                fn some_function(file: &str) -> Result<u64, Error> {
                    read_file(file)
                        .map_err_kind_source(|_| ErrorKind::FileNotFound)?
                        .parse()
                        .map_err_kind_source(|_| ErrorKind::FailedToConvert)
                }
                let error = some_function("missing-file.txt").unwrap_err();
                assert_eq!(error.0.error_kind(), ErrorKind::FileNotFound);
                assert!(error.0.source().is_none());
                let error = some_function("invalid-file.txt").unwrap_err();
                assert_eq!(error.0.error_kind(), ErrorKind::FailedToConvert);
                assert!(error.0.source().is_none());
            }
        }
    };
}

// =============================================================================
// TESTS
// =============================================================================

// -----------------------------------------------------------------------------
test_extension_non_captured! {
    module = no_envelope,
    envelope = ErrorKind,
}

// -----------------------------------------------------------------------------
test_extension_non_captured! {
    module = described,
    envelope = crate::envelope::Described<ErrorKind>,
}

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
test_extension_captured! {
    module = detailed,
    envelope = crate::envelope::Detailed<ErrorKind>,
}

// -----------------------------------------------------------------------------
#[cfg(feature = "backtrace")]
test_extension_captured! {
    module = diagnostic,
    envelope = crate::envelope::Diagnostic<ErrorKind>,
}

// -----------------------------------------------------------------------------
test_extension_non_captured! {
    module = enveloped,
    envelope = crate::envelope::Enveloped<ErrorKind>,
}
