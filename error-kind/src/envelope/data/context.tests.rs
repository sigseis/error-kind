// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use super::*;
use crate::details::SourceError;
use crate::envelope::{Disabled, Enabled};
use crate::test::{
    ExternalError, assert_alt_fmt, assert_dbg, assert_fmt, assert_loc, assert_reg_dbg,
    assert_reg_fmt,
};

// =============================================================================
// CONSTANTS
// =============================================================================

// -----------------------------------------------------------------------------
const FILE: &str = file!();

// =============================================================================
// TESTS
// =============================================================================

// -----------------------------------------------------------------------------
mod without_location {
    use super::*;

    // -------------------------------------------------------------------------
    type ContextData = super::ContextData<Disabled>;

    // -------------------------------------------------------------------------
    #[test]
    fn as_slice() {
        let mut data = ContextData::default();
        assert!(data.as_slice().is_empty());

        data.push("context 0");
        assert_eq!(data.as_slice().len(), 1);
        assert_fmt!(data.as_slice()[0], "context 0");

        data.push("context 1");
        assert_eq!(data.as_slice().len(), 2);
        assert_fmt!(data.as_slice()[0], "context 0");
        assert_fmt!(data.as_slice()[1], "context 1");

        data.push("context 2");
        assert_eq!(data.as_slice().len(), 3);
        assert_fmt!(data.as_slice()[0], "context 0");
        assert_fmt!(data.as_slice()[1], "context 1");
        assert_fmt!(data.as_slice()[2], "context 2");
    }

    // -------------------------------------------------------------------------
    #[test]
    fn source() {
        let mut data = ContextData::default();
        assert!(data.source().is_none());

        // Pushing data context isn't an error, so that won't return.
        data.push("data context");
        assert!(data.source().is_none());

        // Pushing a regular error (not a source error) won't return.
        data.push(ExternalError("regular error"));
        assert!(data.source().is_none());

        // Pushing an actual source error will finally get this to return.
        data.push(SourceError(ExternalError("source error")));
        let source_error = data.source().unwrap();
        assert_fmt!(source_error, "external error: source error");

        // Adding more data context doesn't change this.
        data.push("post-error data context");
        let source_error = data.source().unwrap();
        assert_fmt!(source_error, "external error: source error");

        // Adding more regular errors doesn't change this.
        data.push(ExternalError("post-error regular error"));
        let source_error = data.source().unwrap();
        assert_fmt!(source_error, "external error: source error");

        // Adding another error doesn't change this.
        data.push(SourceError(ExternalError("post-error source error")));
        let source_error = data.source().unwrap();
        assert_fmt!(source_error, "external error: source error");
    }

    // -------------------------------------------------------------------------
    #[test]
    fn debug() {
        let mut data = ContextData::default();
        assert_dbg!(data, "[]");

        data.push("context 0");
        #[rustfmt::skip]
        assert_reg_dbg!(
            data,
            concat!(
                "[",
                r#"ContextEntry {{ data: "context 0" }}"#,
                "]",
            )
        );

        data.push("context 1");
        #[rustfmt::skip]
        assert_reg_dbg!(
            data,
            concat!(
                "[",
                r#"ContextEntry {{ data: "context 0" }}, "#,
                r#"ContextEntry {{ data: "context 1" }}"#,
                "]",
            )
        );

        data.push(ExternalError("error 2"));
        #[rustfmt::skip]
        assert_reg_dbg!(
            data,
            concat!(
                "[",
                r#"ContextEntry {{ data: "context 0" }}, "#,
                r#"ContextEntry {{ data: "context 1" }}, "#,
                r#"ContextEntry {{ data: ExternalError("error 2") }}"#,
                "]",
            )
        );

        data.push(SourceError(ExternalError("error 3")));
        #[rustfmt::skip]
        assert_reg_dbg!(
            data,
            concat!(
                "[",
                r#"ContextEntry {{ data: "context 0" }}, "#,
                r#"ContextEntry {{ data: "context 1" }}, "#,
                r#"ContextEntry {{ data: ExternalError("error 2") }}, "#,
                r#"ContextEntry {{ data: ExternalError("error 3") }}"#,
                "]",
            )
        );
    }

    // -------------------------------------------------------------------------
    #[test]
    fn display() {
        let mut data = ContextData::default();
        assert_fmt!(data, "");

        data.push("context 0");
        #[rustfmt::skip]
        assert_fmt!(
            data,
            concat!(
                "\n\n",
                "context:\n",
                "╰─ context 0",
            )
        );

        data.push("context 1");
        #[rustfmt::skip]
        assert_fmt!(
            data,
            concat!(
                "\n\n",
                "context:\n",
                "├─ context 0\n",
                "╰─ context 1",
            )
        );

        data.push(ExternalError("error 2"));
        #[rustfmt::skip]
        assert_fmt!(
            data,
            concat!(
                "\n\n",
                "context:\n",
                "├─ context 0\n",
                "├─ context 1\n",
                "╰─ external error: error 2",
            )
        );

        data.push(SourceError(ExternalError("error 3")));
        #[rustfmt::skip]
        assert_fmt!(
            data,
            concat!(
                "\n\n",
                "context:\n",
                "├─ context 0\n",
                "├─ context 1\n",
                "├─ external error: error 2\n",
                "╰─ external error: error 3",
            )
        );
    }

    // -------------------------------------------------------------------------
    #[test]
    fn multi_line_display() {
        let mut data = ContextData::default();
        assert_fmt!(data, "");

        data.push("multi-line context 0\nhere's the next line");
        #[rustfmt::skip]
        assert_fmt!(
            data,
            concat!(
                "\n\n",
                "context:\n",
                "╰─ multi-line context 0\n",
                "   here's the next line",
            )
        );

        data.push("multi-line context 1\nhere's the next line");
        #[rustfmt::skip]
        assert_fmt!(
            data,
            concat!(
                "\n\n",
                "context:\n",
                "├─ multi-line context 0\n",
                "│  here's the next line\n",
                "╰─ multi-line context 1\n",
                "   here's the next line",
            )
        );

        data.push(ExternalError("multi-line error 2\nhere's the next line"));
        #[rustfmt::skip]
        assert_fmt!(
            data,
            concat!(
                "\n\n",
                "context:\n",
                "├─ multi-line context 0\n",
                "│  here's the next line\n",
                "├─ multi-line context 1\n",
                "│  here's the next line\n",
                "╰─ external error: multi-line error 2\n",
                "   here's the next line",
            )
        );

        data.push(SourceError(ExternalError(
            "multi-line error 3\nhere's the next line",
        )));
        #[rustfmt::skip]
        assert_fmt!(
            data,
            concat!(
                "\n\n",
                "context:\n",
                "├─ multi-line context 0\n",
                "│  here's the next line\n",
                "├─ multi-line context 1\n",
                "│  here's the next line\n",
                "├─ external error: multi-line error 2\n",
                "│  here's the next line\n",
                "╰─ external error: multi-line error 3\n",
                "   here's the next line",
            )
        );
    }
}

// -----------------------------------------------------------------------------
mod with_location {
    use super::*;

    // -------------------------------------------------------------------------
    type ContextData = super::ContextData<Enabled>;

    // -------------------------------------------------------------------------
    #[test]
    fn as_slice() {
        let mut data = ContextData::default();
        assert!(data.as_slice().is_empty());

        const CONTEXT_0_LINE: u32 = line!() + 1;
        data.push("context 0");
        assert_eq!(data.as_slice().len(), 1);
        assert_fmt!(data.as_slice()[0], "context 0");
        assert_loc!(data.as_slice()[0].location(), FILE, CONTEXT_0_LINE, 14);

        const CONTEXT_1_LINE: u32 = line!() + 1;
        data.push("context 1");
        assert_eq!(data.as_slice().len(), 2);
        assert_fmt!(data.as_slice()[0], "context 0");
        assert_loc!(data.as_slice()[0].location(), FILE, CONTEXT_0_LINE, 14);
        assert_fmt!(data.as_slice()[1], "context 1");
        assert_loc!(data.as_slice()[1].location(), FILE, CONTEXT_1_LINE, 14);

        const CONTEXT_2_LINE: u32 = line!() + 1;
        data.push("context 2");
        assert_eq!(data.as_slice().len(), 3);
        assert_fmt!(data.as_slice()[0], "context 0");
        assert_loc!(data.as_slice()[0].location(), FILE, CONTEXT_0_LINE, 14);
        assert_fmt!(data.as_slice()[1], "context 1");
        assert_loc!(data.as_slice()[1].location(), FILE, CONTEXT_1_LINE, 14);
        assert_fmt!(data.as_slice()[2], "context 2");
        assert_loc!(data.as_slice()[2].location(), FILE, CONTEXT_2_LINE, 14);
    }

    // -------------------------------------------------------------------------
    #[test]
    fn source() {
        let mut data = ContextData::default();
        assert!(data.source().is_none());

        // Pushing data context isn't an error, so that won't return.
        data.push("data context");
        assert!(data.source().is_none());

        // Pushing a regular error (not a source error) won't return.
        data.push(ExternalError("regular error"));
        assert!(data.source().is_none());

        // Pushing an actual source error will finally get this to return.
        data.push(SourceError(ExternalError("source error")));
        let source_error = data.source().unwrap();
        assert_fmt!(source_error, "external error: source error");

        // Adding more data context doesn't change this.
        data.push("post-error data context");
        let source_error = data.source().unwrap();
        assert_fmt!(source_error, "external error: source error");

        // Adding more regular errors doesn't change this.
        data.push(ExternalError("post-error regular error"));
        let source_error = data.source().unwrap();
        assert_fmt!(source_error, "external error: source error");

        // Adding another error doesn't change this.
        data.push(SourceError(ExternalError("post-error source error")));
        let source_error = data.source().unwrap();
        assert_fmt!(source_error, "external error: source error");
    }

    // -------------------------------------------------------------------------
    #[test]
    fn display() {
        let mut data = ContextData::default();
        assert_fmt!(data, "");

        const CONTEXT_0_LINE: u32 = line!() + 1;
        data.push("context 0");
        #[rustfmt::skip]
        assert_reg_fmt!(
            data,
            concat!(
                "\n\n",
                "context:\n",
                "╰─ context 0",
            )
        );
        #[rustfmt::skip]
        assert_alt_fmt!(
            data,
            concat!(
                "\n\n",
                "context:\n",
                "╰─ context 0\n",
                "   at {file}:{line_0}:14",
            ),
            file = FILE,
            line_0 = CONTEXT_0_LINE,
        );

        const CONTEXT_1_LINE: u32 = line!() + 1;
        data.push("context 1");
        #[rustfmt::skip]
        assert_reg_fmt!(
            data,
            concat!(
                "\n\n",
                "context:\n",
                "├─ context 0\n",
                "╰─ context 1",
            )
        );
        #[rustfmt::skip]
        assert_alt_fmt!(
            data,
            concat!(
                "\n\n",
                "context:\n",
                "├─ context 0\n",
                "│  at {file}:{line_0}:14\n",
                "╰─ context 1\n",
                "   at {file}:{line_1}:14",
            ),
            file = FILE,
            line_0 = CONTEXT_0_LINE,
            line_1 = CONTEXT_1_LINE,
        );

        const CONTEXT_2_LINE: u32 = line!() + 1;
        data.push(ExternalError("error 2"));
        #[rustfmt::skip]
        assert_reg_fmt!(
            data,
            concat!(
                "\n\n",
                "context:\n",
                "├─ context 0\n",
                "├─ context 1\n",
                "╰─ external error: error 2",
            )
        );
        #[rustfmt::skip]
        assert_alt_fmt!(
            data,
            concat!(
                "\n\n",
                "context:\n",
                "├─ context 0\n",
                "│  at {file}:{line_0}:14\n",
                "├─ context 1\n",
                "│  at {file}:{line_1}:14\n",
                "╰─ external error: error 2\n",
                "   at {file}:{line_2}:14",
            ),
            file = FILE,
            line_0 = CONTEXT_0_LINE,
            line_1 = CONTEXT_1_LINE,
            line_2 = CONTEXT_2_LINE,
        );

        const CONTEXT_3_LINE: u32 = line!() + 1;
        data.push(SourceError(ExternalError("error 3")));
        #[rustfmt::skip]
        assert_reg_fmt!(
            data,
            concat!(
                "\n\n",
                "context:\n",
                "├─ context 0\n",
                "├─ context 1\n",
                "├─ external error: error 2\n",
                "╰─ external error: error 3",
            )
        );
        #[rustfmt::skip]
        assert_alt_fmt!(
            data,
            concat!(
                "\n\n",
                "context:\n",
                "├─ context 0\n",
                "│  at {file}:{line_0}:14\n",
                "├─ context 1\n",
                "│  at {file}:{line_1}:14\n",
                "├─ external error: error 2\n",
                "│  at {file}:{line_2}:14\n",
                "╰─ external error: error 3\n",
                "   at {file}:{line_3}:14",
            ),
            file = FILE,
            line_0 = CONTEXT_0_LINE,
            line_1 = CONTEXT_1_LINE,
            line_2 = CONTEXT_2_LINE,
            line_3 = CONTEXT_3_LINE,
        );
    }

    // -------------------------------------------------------------------------
    #[test]
    fn multi_line_display() {
        let mut data = ContextData::default();
        assert_fmt!(data, "");

        const CONTEXT_0_LINE: u32 = line!() + 1;
        data.push("multi-line context 0\nhere's the next line");
        #[rustfmt::skip]
        assert_reg_fmt!(
            data,
            concat!(
                "\n\n",
                "context:\n",
                "╰─ multi-line context 0\n",
                "   here's the next line",
            )
        );
        #[rustfmt::skip]
        assert_alt_fmt!(
            data,
            concat!(
                "\n\n",
                "context:\n",
                "╰─ multi-line context 0\n",
                "   here's the next line\n",
                "   at {file}:{line_0}:14",
            ),
            file = FILE,
            line_0 = CONTEXT_0_LINE,
        );

        const CONTEXT_1_LINE: u32 = line!() + 1;
        data.push("multi-line context 1\nhere's the next line");
        #[rustfmt::skip]
        assert_reg_fmt!(
            data,
            concat!(
                "\n\n",
                "context:\n",
                "├─ multi-line context 0\n",
                "│  here's the next line\n",
                "╰─ multi-line context 1\n",
                "   here's the next line",
            )
        );
        #[rustfmt::skip]
        assert_alt_fmt!(
            data,
            concat!(
                "\n\n",
                "context:\n",
                "├─ multi-line context 0\n",
                "│  here's the next line\n",
                "│  at {file}:{line_0}:14\n",
                "╰─ multi-line context 1\n",
                "   here's the next line\n",
                "   at {file}:{line_1}:14",
            ),
            file = FILE,
            line_0 = CONTEXT_0_LINE,
            line_1 = CONTEXT_1_LINE,
        );

        const CONTEXT_2_LINE: u32 = line!() + 1;
        data.push(ExternalError("multi-line error 2\nhere's the next line"));
        #[rustfmt::skip]
        assert_reg_fmt!(
            data,
            concat!(
                "\n\n",
                "context:\n",
                "├─ multi-line context 0\n",
                "│  here's the next line\n",
                "├─ multi-line context 1\n",
                "│  here's the next line\n",
                "╰─ external error: multi-line error 2\n",
                "   here's the next line",
            )
        );
        #[rustfmt::skip]
        assert_alt_fmt!(
            data,
            concat!(
                "\n\n",
                "context:\n",
                "├─ multi-line context 0\n",
                "│  here's the next line\n",
                "│  at {file}:{line_0}:14\n",
                "├─ multi-line context 1\n",
                "│  here's the next line\n",
                "│  at {file}:{line_1}:14\n",
                "╰─ external error: multi-line error 2\n",
                "   here's the next line\n",
                "   at {file}:{line_2}:14",
            ),
            file = FILE,
            line_0 = CONTEXT_0_LINE,
            line_1 = CONTEXT_1_LINE,
            line_2 = CONTEXT_2_LINE,
        );

        const CONTEXT_3_LINE: u32 = line!() + 1;
        data.push(SourceError(ExternalError(
            "multi-line error 3\nhere's the next line",
        )));
        #[rustfmt::skip]
        assert_reg_fmt!(
            data,
            concat!(
                "\n\n",
                "context:\n",
                "├─ multi-line context 0\n",
                "│  here's the next line\n",
                "├─ multi-line context 1\n",
                "│  here's the next line\n",
                "├─ external error: multi-line error 2\n",
                "│  here's the next line\n",
                "╰─ external error: multi-line error 3\n",
                "   here's the next line",
            )
        );
        #[rustfmt::skip]
        assert_alt_fmt!(
            data,
            concat!(
                "\n\n",
                "context:\n",
                "├─ multi-line context 0\n",
                "│  here's the next line\n",
                "│  at {file}:{line_0}:14\n",
                "├─ multi-line context 1\n",
                "│  here's the next line\n",
                "│  at {file}:{line_1}:14\n",
                "├─ external error: multi-line error 2\n",
                "│  here's the next line\n",
                "│  at {file}:{line_2}:14\n",
                "╰─ external error: multi-line error 3\n",
                "   here's the next line\n",
                "   at {file}:{line_3}:14",
            ),
            file = FILE,
            line_0 = CONTEXT_0_LINE,
            line_1 = CONTEXT_1_LINE,
            line_2 = CONTEXT_2_LINE,
            line_3 = CONTEXT_3_LINE,
        );
    }
}
