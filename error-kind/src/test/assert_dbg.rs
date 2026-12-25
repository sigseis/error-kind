// =============================================================================
// MACROS
// =============================================================================

// -----------------------------------------------------------------------------
macro_rules! assert_dbg {
    ($actual:expr, $($expected:tt)+) => {{
        crate::test::assert_reg_dbg!($actual, $($expected)*);
        crate::test::assert_alt_dbg!($actual, $($expected)*);
    }};
}
pub(crate) use assert_dbg;

// -----------------------------------------------------------------------------
macro_rules! assert_alt_dbg {
    ($actual:expr, $($expected:tt)+) => {{
        use core::fmt::Write;
        let mut actual_stack = arrayvec::ArrayString::<2048>::new();
        let mut expected_stack = arrayvec::ArrayString::<2048>::new();
        write!(&mut actual_stack, "{:#?}", $actual).unwrap();
        write!(&mut expected_stack, $($expected)*).unwrap();
        assert_eq!(actual_stack.as_str(), expected_stack.as_str());
    }};
}
pub(crate) use assert_alt_dbg;

// -----------------------------------------------------------------------------
macro_rules! assert_reg_dbg {
    ($actual:expr, $($expected:tt)+) => {{
        use core::fmt::Write;
        let mut actual_stack = arrayvec::ArrayString::<2048>::new();
        let mut expected_stack = arrayvec::ArrayString::<2048>::new();
        write!(&mut actual_stack, "{:?}", $actual).unwrap();
        write!(&mut expected_stack, $($expected)*).unwrap();
        assert_eq!(actual_stack.as_str(), expected_stack.as_str());
    }};
}
pub(crate) use assert_reg_dbg;
