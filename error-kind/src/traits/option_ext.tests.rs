// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use super::*;
use crate::ResultExt;
use crate::envelope::Envelope;
#[cfg(feature = "alloc")]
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
fn read_file(file: &str) -> Option<&'static str> {
    match file {
        "missing-file.txt" => None,
        "invalid-file.txt" => Some("invalid-file"),
        _ => Some("0"),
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
            fn ok_or_err_kind() {
                fn some_function(file: &str) -> Result<u64, Error> {
                    read_file(file)
                        .ok_or_err_kind(ErrorKind::FileNotFound)?
                        .parse()
                        .map_err_kind_source(|_| ErrorKind::FailedToConvert)
                }
                let error = some_function("missing-file.txt").unwrap_err();
                assert_eq!(error.0.error_kind(), ErrorKind::FileNotFound);
                assert!(error.0.context().is_empty());
                assert!(error.0.source().is_none()); // No error to capture.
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
            fn ok_or_err_kind() {
                fn some_function(file: &str) -> Result<u64, Error> {
                    read_file(file)
                        .ok_or_err_kind(ErrorKind::FileNotFound)?
                        .parse()
                        .map_err_kind_source(|_| ErrorKind::FailedToConvert)
                }
                let error = some_function("missing-file.txt").unwrap_err();
                assert_eq!(error.0.error_kind(), ErrorKind::FileNotFound);
                let error = some_function("invalid-file.txt").unwrap_err();
                assert_eq!(error.0.error_kind(), ErrorKind::FailedToConvert);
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
