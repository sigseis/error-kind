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
struct BareErrorTmpl<K: error_kind::ErrorKind>(
    #[error_kind] error_kind::envelope::Enveloped<K, Enabled>,
    bool,
);

// -----------------------------------------------------------------------------
impl<K: error_kind::ErrorKind> BareErrorTmpl<K> {
    #[track_caller]
    pub fn new(error_kind: K) -> Self {
        use error_kind::envelope::Envelope;
        Self(Envelope::new(error_kind), Default::default())
    }
    #[track_caller]
    pub fn with_description(error_kind: K, s: impl Into<String>) -> Self {
        use error_kind::envelope::Envelope;
        Self(
            Envelope::with_description(error_kind, s.into()),
            Default::default(),
        )
    }
    pub fn error_kind(&self) -> K {
        self.0.error_kind()
    }
}

// -----------------------------------------------------------------------------
type Error<K> = BareErrorTmpl<K>;

// =============================================================================
// TESTS
// =============================================================================

// -----------------------------------------------------------------------------
include!("../../../templates/conversions.rs");
