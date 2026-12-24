// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::SimpleErrorKind;
use error_kind::envelope::Enabled;

// =============================================================================
// TYPES UNDER TEST
// =============================================================================

// -----------------------------------------------------------------------------
#[derive(Clone, Debug, error_kind::Error, PartialEq)]
struct LocatedErrorTmpl<K> {
    error_kind: error_kind::envelope::Enveloped<K, Enabled>,
}

// -----------------------------------------------------------------------------
impl<K: error_kind::ErrorKind> LocatedErrorTmpl<K> {
    #[track_caller]
    pub fn new(error_kind: K) -> Self {
        use error_kind::envelope::Envelope;
        Self {
            error_kind: Envelope::new(error_kind),
        }
    }
    #[track_caller]
    pub fn with_description(error_kind: K, _s: impl Into<String>) -> Self {
        use error_kind::envelope::Envelope;
        Self {
            error_kind: Envelope::new(error_kind),
        }
    }
}

// -----------------------------------------------------------------------------
#[derive(Clone, Debug, error_kind::Error, PartialEq)]
struct LocatedErrorTmplAlt<K> {
    #[error_kind]
    error_kind: error_kind::envelope::Enveloped<K, Enabled>,
}

// -----------------------------------------------------------------------------
type LocatedError = LocatedErrorTmpl<SimpleErrorKind>;
type LocatedErrorAlt = LocatedErrorTmplAlt<SimpleErrorKind>;

// =============================================================================
// TESTS
// =============================================================================

// -----------------------------------------------------------------------------
include!("../../../templates/located.rs");
