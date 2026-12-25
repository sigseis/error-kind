// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::WithContext;
use crate::envelope::{Disabled, Enabled, Envelope};
use crate::test::{
    SampleErrorKind, assert_alt_fmt, assert_fmt, assert_loc, assert_reg_dbg, assert_reg_fmt,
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
    type Diagnostic = super::Diagnostic<SampleErrorKind, Disabled>;

    // -------------------------------------------------------------------------
    #[test]
    fn description() {
        let envelope: Diagnostic = Envelope::new(SampleErrorKind::Variant1);
        assert_eq!(envelope.description(), None);

        let envelope: Diagnostic = Envelope::with_description(SampleErrorKind::Variant1, " \t \n ");
        assert_eq!(envelope.description(), None);

        let envelope: Diagnostic =
            Envelope::with_description(SampleErrorKind::Variant1, " example description ");
        assert_eq!(envelope.description(), Some("example description"));
    }

    // -------------------------------------------------------------------------
    #[test]
    fn context() {
        let envelope: Diagnostic = Envelope::new(SampleErrorKind::Variant1);
        assert!(envelope.context().is_empty());

        let envelope: Diagnostic = <Diagnostic as Envelope>::new(SampleErrorKind::Variant1)
            .with_context(|| "example context");
        assert_eq!(envelope.context().len(), 1);
        assert_fmt!(envelope.context()[0], "example context");

        let envelope: Diagnostic = <Diagnostic as Envelope>::new(SampleErrorKind::Variant1)
            .with_context(|| "example context")
            .with_context(|| "other context");
        assert_eq!(envelope.context().len(), 2);
        assert_fmt!(envelope.context()[0], "example context");
        assert_fmt!(envelope.context()[1], "other context");
    }

    // -------------------------------------------------------------------------
    #[test]
    fn debug() {
        let envelope: Diagnostic = Envelope::new(SampleErrorKind::Variant1);
        assert_reg_dbg!(
            envelope,
            "Envelope {{ backtrace: None, context: [], description: None, kind: Variant1 }}"
        );

        let envelope: Diagnostic = Envelope::with_description(SampleErrorKind::Variant1, " \t \n ");
        assert_reg_dbg!(
            envelope,
            "Envelope {{ backtrace: None, context: [], description: None, kind: Variant1 }}"
        );

        let envelope: Diagnostic =
            Envelope::with_description(SampleErrorKind::Variant1, " example description ");
        assert_reg_dbg!(
            envelope,
            r#"Envelope {{ backtrace: None, context: [], description: Some("example description"), kind: Variant1 }}"#
        );

        let envelope: Diagnostic = <Diagnostic as Envelope>::with_description(
            SampleErrorKind::Variant1,
            " example description ",
        )
        .with_context(|| "example context");
        assert_reg_dbg!(
            envelope,
            r#"Envelope {{ backtrace: None, context: [ContextEntry {{ data: "example context" }}], description: Some("example description"), kind: Variant1 }}"#
        );
    }

    // -------------------------------------------------------------------------
    #[test]
    fn display() {
        let envelope: Diagnostic = Envelope::new(SampleErrorKind::Variant1);
        assert_fmt!(envelope, "error: variant1");

        let envelope: Diagnostic = <Diagnostic as Envelope>::new(SampleErrorKind::Variant1)
            .with_context(|| "example context");
        #[rustfmt::skip]
        assert_fmt!(
            envelope,
            concat!(
                "error: variant1\n",
                "\n",
                "context:\n",
                "╰─ example context",
            ),
        );

        let envelope: Diagnostic =
            Envelope::with_description(SampleErrorKind::Variant1, " example description ");
        #[rustfmt::skip]
        assert_fmt!(
            envelope,
            concat!(
                "error: variant1\n",
                "\n",
                "description:\n",
                "  example description",
            ),
        );

        let envelope: Diagnostic = <Diagnostic as Envelope>::with_description(
            SampleErrorKind::Variant1,
            " example description ",
        )
        .with_context(|| "example context");
        #[rustfmt::skip]
        assert_fmt!(
            envelope,
            concat!(
                "error: variant1\n",
                "\n",
                "description:\n",
                "  example description\n",
                "\n",
                "context:\n",
                "╰─ example context",
            ),
        );
    }
}

// -----------------------------------------------------------------------------
mod with_location {
    use super::*;

    // -------------------------------------------------------------------------
    type Diagnostic = super::Diagnostic<SampleErrorKind, Enabled>;

    // -------------------------------------------------------------------------
    #[test]
    fn description() {
        let envelope: Diagnostic = Envelope::new(SampleErrorKind::Variant1);
        assert_eq!(envelope.description(), None);

        let envelope: Diagnostic = Envelope::with_description(SampleErrorKind::Variant1, " \t \n ");
        assert_eq!(envelope.description(), None);

        let envelope: Diagnostic =
            Envelope::with_description(SampleErrorKind::Variant1, " example description ");
        assert_eq!(envelope.description(), Some("example description"));
    }

    // -------------------------------------------------------------------------
    #[test]
    fn context() {
        let envelope: Diagnostic = Envelope::new(SampleErrorKind::Variant1);
        assert!(envelope.context().is_empty());

        const LINE_0: u32 = line!() + 2;
        let envelope: Diagnostic = <Diagnostic as Envelope>::new(SampleErrorKind::Variant1)
            .with_context(|| "example context");
        assert_eq!(envelope.context().len(), 1);
        assert_fmt!(envelope.context()[0], "example context");
        assert_loc!(envelope.context()[0].location(), FILE, LINE_0, 14);

        const LINE_1: u32 = line!() + 2;
        let envelope: Diagnostic = <Diagnostic as Envelope>::new(SampleErrorKind::Variant1)
            .with_context(|| "example context")
            .with_context(|| "other context");
        assert_eq!(envelope.context().len(), 2);
        assert_fmt!(envelope.context()[0], "example context");
        assert_loc!(envelope.context()[0].location(), FILE, LINE_1, 14);
        assert_fmt!(envelope.context()[1], "other context");
        assert_loc!(envelope.context()[1].location(), FILE, LINE_1 + 1, 14);
    }

    // -------------------------------------------------------------------------
    #[test]
    fn location() {
        {
            const LINE: u32 = line!() + 1;
            let envelope: Diagnostic = Envelope::new(SampleErrorKind::Variant1);
            assert_loc!(envelope.location().unwrap(), FILE, LINE, 40);
        }
        {
            const LINE: u32 = line!() + 2;
            let envelope: Diagnostic =
                Envelope::with_description(SampleErrorKind::Variant1, " \t \n ");
            assert_loc!(envelope.location().unwrap(), FILE, LINE, 17);
        }
        {
            const LINE: u32 = line!() + 2;
            let envelope: Diagnostic =
                Envelope::with_description(SampleErrorKind::Variant1, " example description ");
            assert_loc!(envelope.location().unwrap(), FILE, LINE, 17);
        }
    }

    // -------------------------------------------------------------------------
    #[test]
    fn display() {
        {
            const LINE: u32 = line!() + 1;
            let envelope: Diagnostic = Envelope::new(SampleErrorKind::Variant1);
            assert_reg_fmt!(envelope, "error: variant1");
            #[rustfmt::skip]
            assert_alt_fmt!(
                envelope,
                concat!(
                    "error: variant1\n",
                    "  at {file}:{line}:40",
                ),
                file = FILE,
                line = LINE,
            );
        }
        {
            const LINE: u32 = line!() + 1;
            let envelope: Diagnostic = <Diagnostic as Envelope>::new(SampleErrorKind::Variant1)
                .with_context(|| "example context");
            #[rustfmt::skip]
            assert_reg_fmt!(
                envelope,
                concat!(
                    "error: variant1\n",
                    "\n",
                    "context:\n",
                    "╰─ example context",
                ),
            );
            #[rustfmt::skip]
            assert_alt_fmt!(
                envelope,
                concat!(
                    "error: variant1\n",
                    "  at {file}:{line}:40\n",
                    "\n",
                    "context:\n",
                    "╰─ example context\n",
                    "   at {file}:{context_line}:18",
                ),
                file = FILE,
                line = LINE,
                context_line = LINE + 1,
            );
        }
        {
            const LINE: u32 = line!() + 2;
            let envelope: Diagnostic =
                Envelope::with_description(SampleErrorKind::Variant1, " example description ");
            #[rustfmt::skip]
            assert_reg_fmt!(
                envelope,
                concat!(
                    "error: variant1\n",
                    "\n",
                    "description:\n",
                    "  example description",
                ),
            );
            #[rustfmt::skip]
            assert_alt_fmt!(
                envelope,
                concat!(
                    "error: variant1\n",
                    "  at {file}:{line}:17\n",
                    "\n",
                    "description:\n",
                    "  example description",
                ),
                file = FILE,
                line = LINE,
            );
        }
        {
            const LINE: u32 = line!() + 1;
            let envelope: Diagnostic = <Diagnostic as Envelope>::with_description(
                SampleErrorKind::Variant1,
                " example description ",
            )
            .with_context(|| "example context");
            #[rustfmt::skip]
            assert_reg_fmt!(
                envelope,
                concat!(
                    "error: variant1\n",
                    "\n",
                    "description:\n",
                    "  example description\n",
                    "\n",
                    "context:\n",
                    "╰─ example context",
                ),
            );
            #[rustfmt::skip]
            assert_alt_fmt!(
                envelope,
                concat!(
                    "error: variant1\n",
                    "  at {file}:{line}:40\n",
                    "\n",
                    "description:\n",
                    "  example description\n",
                    "\n",
                    "context:\n",
                    "╰─ example context\n",
                    "   at {file}:{context_line}:14",
                ),
                file = FILE,
                line = LINE,
                context_line = LINE + 4,
            );
        }
    }
}
