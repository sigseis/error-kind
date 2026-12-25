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
enum ErrorKindsTmpl<'a, T> {
    ExampleVariantA(),
    ExampleVariantB(bool),
    ExampleVariantC(#[name = "named"] bool, u32),
    #[error("change the error text: {field_0}")]
    ExampleVariantD(bool),
    ExampleVariantE(&'a str, T),
}

// -----------------------------------------------------------------------------
type ErrorKinds = ErrorKindsTmpl<'static, bool>;

// =============================================================================
// TESTS
// =============================================================================

// -----------------------------------------------------------------------------
#[test]
fn display() {
    assert_eq!(
        format!("{}", ErrorKinds::ExampleVariantA()),
        "example variant a",
    );
    #[rustfmt::skip]
    assert_eq!(
        format!("{}", ErrorKinds::ExampleVariantB(true)),
        concat!(
            "example variant b\n",
            "  0: true"
        ),
    );
    #[rustfmt::skip]
    assert_eq!(
        format!("{}", ErrorKinds::ExampleVariantC(true, 123)),
        concat!(
            "example variant c\n",
            "  named: true\n",
            "  1: 123"
        ),
    );
    assert_eq!(
        format!("{}", ErrorKinds::ExampleVariantD(false)),
        "change the error text: false",
    );
    #[rustfmt::skip]
    assert_eq!(
        format!("{}", ErrorKinds::ExampleVariantE("value", true)),
        concat!(
            "example variant e\n",
            "  0: value\n",
            "  1: true",
        ),
    );
}

// -----------------------------------------------------------------------------
#[test]
fn error_kind() {
    fn implements_trait<T: ErrorKind>() {}
    implements_trait::<ErrorKinds>();
}
