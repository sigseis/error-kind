// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use super::*;
use crate::test::{ExternalError, assert_fmt, assert_reg_dbg};

// =============================================================================
// TESTS
// =============================================================================

// -----------------------------------------------------------------------------
// Regular context binding will bind context as purely data.
//
// Context is anything satisfying:
//   Any + Debug + Display + Send + Sync + 'static
// -----------------------------------------------------------------------------
mod data {
    use super::*;

    #[test]
    fn as_context() {
        let context = ExternalError("error description");
        let dyn_context = context.as_context();
        assert_fmt!(dyn_context, "external error: error description");
        assert_reg_dbg!(dyn_context, r#"ExternalError("error description")"#);
        let downcasted = dyn_context.downcast_ref::<ExternalError>();
        assert_eq!(downcasted, Some(&context));
    }

    #[test]
    fn as_error() {
        let context = ExternalError("error description");

        // Because we haven't wrapped this in a `SourceError` binding,
        // we aren't classifying this as an error, just as some context.
        assert!(context.as_error().is_none());
    }
}

// -----------------------------------------------------------------------------
// Source error context binding will bind context as an error.
//
// Source errors are anything satisfying:
//   core::error::Error + Any + Debug + Display + Send + Sync + 'static
// -----------------------------------------------------------------------------
mod error {
    use super::*;

    #[test]
    fn as_context() {
        let source_error = ExternalError("error description");
        let context = SourceError(source_error);
        let dyn_context = context.as_context();
        assert_fmt!(dyn_context, "external error: error description");
        assert_reg_dbg!(dyn_context, r#"ExternalError("error description")"#);
        let downcasted = dyn_context.downcast_ref::<ExternalError>();
        assert_eq!(downcasted, Some(&source_error));
    }

    #[test]
    fn as_error() {
        let source_error = ExternalError("error description");
        let context = SourceError(source_error);
        let dyn_error = context.as_error().unwrap();
        assert_fmt!(dyn_error, "external error: error description");
        assert_reg_dbg!(dyn_error, r#"ExternalError("error description")"#);
        let downcasted = dyn_error.downcast_ref::<ExternalError>();
        assert_eq!(downcasted, Some(&source_error));
    }
}
