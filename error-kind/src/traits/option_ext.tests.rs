// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use super::*;
use crate::ResultExt;
use crate::envelope::Envelope;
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
fn check_file(file: &str) -> Option<std::io::Error> {
    match file {
        "missing-file.txt" => Some(std::io::Error::other("file not found")),
        _ => None,
    }
}

// -----------------------------------------------------------------------------
fn read_file(file: &str) -> Option<&'static str> {
    match file {
        "missing-file.txt" => None,
        "invalid-file.txt" => Some("invalid-file"),
        _ => Some("0"),
    }
}

// -----------------------------------------------------------------------------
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
            fn ok_or_err_kind() {
                fn some_function(file: &str) -> Result<u64, Error> {
                    read_file(file)
                        .ok_or_err_kind(ErrorKind::FileNotFound)?
                        .parse()
                        .map_err_kind_with_context(ErrorKind::FailedToConvert)
                }
                let error = some_function("missing-file.txt").unwrap_err();
                assert_eq!(error.0.error_kind(), ErrorKind::FileNotFound);
                assert!(error.0.context().is_empty());
                let error = some_function("invalid-file.txt").unwrap_err();
                assert_eq!(error.0.error_kind(), ErrorKind::FailedToConvert);
                assert!(error.0.context()[0].downcast::<std::io::Error>().is_none());
                assert!(error.0.context()[0].downcast::<ParseIntError>().is_some());
            }

            // -----------------------------------------------------------------
            #[test]
            fn map_to_err_kind() {
                fn some_function(file: &str) -> Option<Error> {
                    check_file(file).map_to_err_kind(ErrorKind::FileNotFound)
                }
                let error = some_function("missing-file.txt").unwrap();
                assert_eq!(error.0.error_kind(), ErrorKind::FileNotFound);
                assert!(error.0.context().is_empty());
            }

            // -----------------------------------------------------------------
            #[test]
            fn map_to_err_kind_with_context() {
                fn some_function(file: &str) -> Option<Error> {
                    check_file(file).map_to_err_kind_with_context(ErrorKind::FileNotFound)
                }
                let error = some_function("missing-file.txt").unwrap();
                assert_eq!(error.0.error_kind(), ErrorKind::FileNotFound);
                assert!(error.0.context()[0].downcast::<std::io::Error>().is_some());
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
            fn ok_or_err_kind() {
                fn some_function(file: &str) -> Result<u64, Error> {
                    read_file(file)
                        .ok_or_err_kind(ErrorKind::FileNotFound)?
                        .parse()
                        .map_err_kind_with_context(ErrorKind::FailedToConvert)
                }
                let error = some_function("missing-file.txt").unwrap_err();
                assert_eq!(error.0.error_kind(), ErrorKind::FileNotFound);
                let error = some_function("invalid-file.txt").unwrap_err();
                assert_eq!(error.0.error_kind(), ErrorKind::FailedToConvert);
            }

            // -----------------------------------------------------------------
            #[test]
            fn map_to_err_kind() {
                fn some_function(file: &str) -> Option<Error> {
                    check_file(file).map_to_err_kind(ErrorKind::FileNotFound)
                }
                let error = some_function("missing-file.txt").unwrap();
                assert_eq!(error.0.error_kind(), ErrorKind::FileNotFound);
            }

            // -----------------------------------------------------------------
            #[test]
            fn map_to_err_kind_with_context() {
                fn some_function(file: &str) -> Option<Error> {
                    check_file(file).map_to_err_kind_with_context(ErrorKind::FileNotFound)
                }
                let error = some_function("missing-file.txt").unwrap();
                assert_eq!(error.0.error_kind(), ErrorKind::FileNotFound);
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
#[cfg(feature = "alloc")]
test_extension_captured! {
    module = diagnostic,
    envelope = crate::envelope::Diagnostic<ErrorKind>,
}

// -----------------------------------------------------------------------------
test_extension_non_captured! {
    module = enveloped,
    envelope = crate::envelope::Enveloped<ErrorKind>,
}
