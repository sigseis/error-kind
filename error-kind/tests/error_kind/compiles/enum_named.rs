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
    ExampleVariantA {},
    ExampleVariantB {
        value: bool,
    },
    ExampleVariantC {
        #[name = "named"]
        value: bool,
        other: u32,
    },
    #[error("change the error text: {value}")]
    ExampleVariantD {
        value: bool,
    },
    ExampleVariantE {
        borrowed: &'a str,
        owned: T,
    },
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
        format!("{}", ErrorKinds::ExampleVariantA {}),
        "example variant a",
    );
    #[rustfmt::skip]
    assert_eq!(
        format!("{}", ErrorKinds::ExampleVariantB { value: true }),
        concat!(
            "example variant b\n",
            "  value: true"
        ),
    );
    #[rustfmt::skip]
    assert_eq!(
        format!("{}", ErrorKinds::ExampleVariantC { value: true, other: 123 }),
        concat!(
            "example variant c\n",
            "  named: true\n",
            "  other: 123",
        ),
    );
    assert_eq!(
        format!("{}", ErrorKinds::ExampleVariantD { value: false }),
        "change the error text: false",
    );
    #[rustfmt::skip]
    assert_eq!(
        format!(
            "{}",
            ErrorKinds::ExampleVariantE {
                borrowed: "value",
                owned: true
            }
        ),
        concat!(
            "example variant e\n",
            "  borrowed: value\n",
            "  owned: true",
        ),
    );
}

// -----------------------------------------------------------------------------
#[test]
fn error_kind() {
    fn implements_trait<T: ErrorKind>() {}
    implements_trait::<ErrorKinds>();
}
