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
struct LocatedError {
    error_kind: error_kind::envelope::Enveloped<SimpleErrorKind, Enabled>,
}

// -----------------------------------------------------------------------------
impl LocatedError {
    #[track_caller]
    pub fn new(error_kind: SimpleErrorKind) -> Self {
        use error_kind::envelope::Envelope;
        Self {
            error_kind: Envelope::new(error_kind),
        }
    }
    #[track_caller]
    pub fn with_description(error_kind: SimpleErrorKind, _s: impl Into<String>) -> Self {
        use error_kind::envelope::Envelope;
        Self {
            error_kind: Envelope::new(error_kind),
        }
    }
}

// -----------------------------------------------------------------------------
#[derive(Clone, Debug, error_kind::Error, PartialEq)]
struct LocatedErrorAlt {
    #[error_kind]
    error_kind: error_kind::envelope::Enveloped<SimpleErrorKind, Enabled>,
}

// =============================================================================
// TESTS
// =============================================================================

// -----------------------------------------------------------------------------
include!("../../../templates/located.rs");
