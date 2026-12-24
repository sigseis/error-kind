// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::{
    AlternateErrorDomain, AlternateErrorKind, ComplexErrorDomain, SimpleErrorDomain,
    SimpleErrorKind,
};
use error_kind::envelope::Enabled;

// =============================================================================
// TYPES UNDER TEST
// =============================================================================

// -----------------------------------------------------------------------------
#[derive(Clone, Debug, error_kind::Error, PartialEq)]
#[error(domains(AlternateErrorDomain, ComplexErrorDomain, SimpleErrorDomain))]
struct LocatedErrorTmpl<K: error_kind::ErrorKind> {
    #[error_kind]
    error_kind: error_kind::envelope::Enveloped<K, Enabled>,
    _other_data: bool,
}

// -----------------------------------------------------------------------------
impl<K: error_kind::ErrorKind> LocatedErrorTmpl<K> {
    #[track_caller]
    pub fn new(error_kind: K) -> Self {
        use ::error_kind::envelope::Envelope;
        Self {
            error_kind: Envelope::new(error_kind),
            _other_data: Default::default(),
        }
    }
    #[track_caller]
    pub fn with_description(error_kind: K, s: impl Into<String>) -> Self {
        use ::error_kind::envelope::Envelope;
        Self {
            error_kind: Envelope::with_description(error_kind, s.into()),
            _other_data: Default::default(),
        }
    }
    pub fn error_kind(&self) -> K {
        self.error_kind.error_kind()
    }
}

// -----------------------------------------------------------------------------
type Error<K> = LocatedErrorTmpl<K>;

// =============================================================================
// TESTS
// =============================================================================

// -----------------------------------------------------------------------------
include!("../../../templates/conversions.rs");
