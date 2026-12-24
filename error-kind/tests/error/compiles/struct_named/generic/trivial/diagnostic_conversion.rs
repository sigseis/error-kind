// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::{
    AlternateErrorDomain, AlternateErrorKind, ComplexErrorDomain, SimpleErrorDomain,
    SimpleErrorKind,
};

// =============================================================================
// TYPES UNDER TEST
// =============================================================================

// -----------------------------------------------------------------------------
#[derive(Clone, Debug, error_kind::Error, PartialEq)]
#[error(domains(AlternateErrorDomain, ComplexErrorDomain, SimpleErrorDomain))]
struct DiagnosticErrorTmpl<K: error_kind::ErrorKind> {
    #[error_kind]
    error_kind: error_kind::envelope::Diagnostic<K>,
}

// -----------------------------------------------------------------------------
impl<K: error_kind::ErrorKind> DiagnosticErrorTmpl<K> {
    #[track_caller]
    pub fn new(error_kind: K) -> Self {
        use ::error_kind::envelope::Envelope;
        Self {
            error_kind: Envelope::new(error_kind),
        }
    }
    #[track_caller]
    pub fn with_description(error_kind: K, s: impl Into<String>) -> Self {
        use ::error_kind::envelope::Envelope;
        Self {
            error_kind: Envelope::with_description(error_kind, s.into()),
        }
    }
    pub fn error_kind(&self) -> K {
        self.error_kind.error_kind()
    }
}

// -----------------------------------------------------------------------------
type Error<K> = DiagnosticErrorTmpl<K>;

// =============================================================================
// TESTS
// =============================================================================

// -----------------------------------------------------------------------------
include!("../../../templates/conversions.rs");
