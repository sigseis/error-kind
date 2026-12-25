// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use super::*;
use crate::test::{assert_dbg, assert_fmt, assert_reg_dbg};

// =============================================================================
// TESTS
// =============================================================================

// -----------------------------------------------------------------------------
#[test]
fn as_str() {
    let data = DescriptionData::default();
    assert_eq!(data.as_str(), None);

    let data = DescriptionData::new("");
    assert_eq!(data.as_str(), None);

    let data = DescriptionData::new("  \t \n  ");
    assert_eq!(data.as_str(), None);

    let data = DescriptionData::new("  example  ");
    assert_eq!(data.as_str(), Some("example"));
}

// -----------------------------------------------------------------------------
#[test]
fn debug() {
    let data = DescriptionData::default();
    assert_dbg!(data, r#"None"#);

    let data = DescriptionData::new("");
    assert_dbg!(data, r#"None"#);

    let data = DescriptionData::new("  \t \n  ");
    assert_dbg!(data, r#"None"#);

    let data = DescriptionData::new("  example  ");
    assert_reg_dbg!(data, r#"Some("example")"#);

    let data = DescriptionData::new("  multi\nline  ");
    assert_reg_dbg!(data, r#"Some("multi\nline")"#);
}

// -----------------------------------------------------------------------------
#[test]
fn display() {
    let data = DescriptionData::default();
    assert_fmt!(data, "");

    let data = DescriptionData::new("");
    assert_fmt!(data, "");

    let data = DescriptionData::new("  \t \n  ");
    assert_fmt!(data, "");

    let data = DescriptionData::new("  example single-line description  ");
    #[rustfmt::skip]
    assert_fmt!(
        data,
        concat!(
            "\n\n",
            "description:\n",
            "  example single-line description",
        )
    );

    let data = DescriptionData::new(concat!(
        "  ",
        "example multi-line description\n",
        "when the user provides a ton of information\n",
        "they can split the description across multiple lines\n",
        "\n",
        "  they can even indent and have inner newlines!\n",
        "  ",
    ));
    #[rustfmt::skip]
    assert_fmt!(
        data,
        concat!(
            "\n\n",
            "description:\n",
            "  example multi-line description\n",
            "  when the user provides a ton of information\n",
            "  they can split the description across multiple lines\n",
            "  \n",
            "    they can even indent and have inner newlines!"
        )
    );
}
