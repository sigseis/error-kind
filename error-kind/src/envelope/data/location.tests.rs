// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use super::*;
use crate::test::{assert_alt_fmt, assert_dbg, assert_fmt, assert_loc, assert_reg_fmt};

// =============================================================================
// CONSTANTS
// =============================================================================

// -----------------------------------------------------------------------------
const FILE: &str = file!();

// =============================================================================
// TESTS
// =============================================================================

// -----------------------------------------------------------------------------
#[test]
fn location() {
    let data = LocationData::default();
    assert_eq!(data.location(), None);

    const LINE: u32 = line!() + 1;
    let data = LocationData::caller();
    assert_loc!(data.location().unwrap(), FILE, LINE, 16);
}

// -----------------------------------------------------------------------------
#[test]
fn debug() {
    let data = LocationData::default();
    assert_dbg!(data, r#"None"#);

    // I don't want to test the debug format of `location`.
    // So we'll at least check that it's an option (None).
}

// -----------------------------------------------------------------------------
#[test]
fn display() {
    let data = LocationData::default();
    assert_fmt!(data, "");

    const LINE: u32 = line!() + 1;
    let data = LocationData::caller();
    assert_reg_fmt!(data, "");
    assert_alt_fmt!(data, "\n  at {FILE}:{LINE}:16");
}
