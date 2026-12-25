// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use error_kind::ErrorKind;

// =============================================================================
// TYPES
// =============================================================================

// -----------------------------------------------------------------------------
#[non_exhaustive]
#[derive(Copy, Clone, Debug, ErrorKind, Eq, Hash, Ord, PartialEq, PartialOrd)]
enum ErrorKinds {
    ExampleVariantA,
    ExampleVariantB,
    #[error("change the error text")]
    ExampleVariantC,
}

// =============================================================================
// TESTS
// =============================================================================

// -----------------------------------------------------------------------------
#[test]
fn display() {
    assert_eq!(
        format!("{}", ErrorKinds::ExampleVariantA),
        "example variant a",
    );
    assert_eq!(
        format!("{}", ErrorKinds::ExampleVariantB),
        "example variant b",
    );
    assert_eq!(
        format!("{}", ErrorKinds::ExampleVariantC),
        "change the error text",
    );
}

// -----------------------------------------------------------------------------
#[test]
fn error_kind() {
    fn implements_trait<T: ErrorKind>() {}
    implements_trait::<ErrorKinds>();
}
