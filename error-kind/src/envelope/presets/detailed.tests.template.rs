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
    type Detailed = super::Detailed<SampleErrorKind, Disabled>;

    // -------------------------------------------------------------------------
    #[test]
    fn description() {
        let envelope: Detailed = Envelope::new(SampleErrorKind::Variant1);
        assert_eq!(envelope.description(), None);

        let envelope: Detailed = Envelope::with_description(SampleErrorKind::Variant1, " \t \n ");
        assert_eq!(envelope.description(), None);

        let envelope: Detailed =
            Envelope::with_description(SampleErrorKind::Variant1, " example description ");
        assert_eq!(envelope.description(), Some("example description"));
    }

    // -------------------------------------------------------------------------
    #[test]
    fn context() {
        let envelope: Detailed = Envelope::new(SampleErrorKind::Variant1);
        assert!(envelope.context().is_empty());

        let envelope: Detailed = <Detailed as Envelope>::new(SampleErrorKind::Variant1)
            .with_context(|| "example context");
        assert_eq!(envelope.context().len(), 1);
        assert_fmt!(envelope.context()[0], "example context");

        let envelope: Detailed = <Detailed as Envelope>::new(SampleErrorKind::Variant1)
            .with_context(|| "example context")
            .with_context(|| "context 1");
        assert_eq!(envelope.context().len(), 2);
        assert_fmt!(envelope.context()[0], "example context");
        assert_fmt!(envelope.context()[1], "context 1");
    }

    // -------------------------------------------------------------------------
    #[test]
    fn debug() {
        let envelope: Detailed = Envelope::new(SampleErrorKind::Variant1);
        assert_reg_dbg!(
            envelope,
            "Envelope {{ context: [], description: None, kind: Variant1 }}"
        );

        let envelope: Detailed = Envelope::with_description(SampleErrorKind::Variant1, " \t \n ");
        assert_reg_dbg!(
            envelope,
            "Envelope {{ context: [], description: None, kind: Variant1 }}"
        );

        let envelope: Detailed =
            Envelope::with_description(SampleErrorKind::Variant1, " example description ");
        assert_reg_dbg!(
            envelope,
            r#"Envelope {{ context: [], description: Some("example description"), kind: Variant1 }}"#
        );

        let envelope: Detailed = <Detailed as Envelope>::with_description(
            SampleErrorKind::Variant1,
            " example description ",
        )
        .with_context(|| "example context");
        assert_reg_dbg!(
            envelope,
            r#"Envelope {{ context: [ContextEntry {{ data: "example context" }}], description: Some("example description"), kind: Variant1 }}"#
        );
    }

    // -------------------------------------------------------------------------
    #[test]
    fn display() {
        let envelope: Detailed = Envelope::new(SampleErrorKind::Variant1);
        assert_fmt!(envelope, "error: variant1");

        let envelope: Detailed = <Detailed as Envelope>::new(SampleErrorKind::Variant1)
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

        let envelope: Detailed =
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

        let envelope: Detailed = <Detailed as Envelope>::with_description(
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
    type Detailed = super::Detailed<SampleErrorKind, Enabled>;

    // -------------------------------------------------------------------------
    #[test]
    fn description() {
        let envelope: Detailed = Envelope::new(SampleErrorKind::Variant1);
        assert_eq!(envelope.description(), None);

        let envelope: Detailed = Envelope::with_description(SampleErrorKind::Variant1, " \t \n ");
        assert_eq!(envelope.description(), None);

        let envelope: Detailed =
            Envelope::with_description(SampleErrorKind::Variant1, " example description ");
        assert_eq!(envelope.description(), Some("example description"));
    }

    // -------------------------------------------------------------------------
    #[test]
    fn context() {
        let envelope: Detailed = Envelope::new(SampleErrorKind::Variant1);
        assert!(envelope.context().is_empty());

        const LINE_0: u32 = line!() + 2;
        let envelope: Detailed = <Detailed as Envelope>::new(SampleErrorKind::Variant1)
            .with_context(|| "example context");
        assert_eq!(envelope.context().len(), 1);
        assert_fmt!(envelope.context()[0], "example context");
        assert_loc!(envelope.context()[0].location(), FILE, LINE_0, 14);

        const LINE_1: u32 = line!() + 2;
        let envelope: Detailed = <Detailed as Envelope>::new(SampleErrorKind::Variant1)
            .with_context(|| "example context")
            .with_context(|| "context 1");
        assert_eq!(envelope.context().len(), 2);
        assert_fmt!(envelope.context()[0], "example context");
        assert_loc!(envelope.context()[0].location(), FILE, LINE_1, 14);
        assert_fmt!(envelope.context()[1], "context 1");
        assert_loc!(envelope.context()[1].location(), FILE, LINE_1 + 1, 14);
    }

    // -------------------------------------------------------------------------
    #[test]
    fn location() {
        {
            const LINE: u32 = line!() + 1;
            let envelope: Detailed = Envelope::new(SampleErrorKind::Variant1);
            assert_loc!(envelope.location().unwrap(), FILE, LINE, 38);
        }
        {
            const LINE: u32 = line!() + 2;
            let envelope: Detailed =
                Envelope::with_description(SampleErrorKind::Variant1, " \t \n ");
            assert_loc!(envelope.location().unwrap(), FILE, LINE, 17);
        }
        {
            const LINE: u32 = line!() + 2;
            let envelope: Detailed =
                Envelope::with_description(SampleErrorKind::Variant1, " example description ");
            assert_loc!(envelope.location().unwrap(), FILE, LINE, 17);
        }
    }

    // -------------------------------------------------------------------------
    #[test]
    fn display() {
        {
            const LINE: u32 = line!() + 1;
            let envelope: Detailed = Envelope::new(SampleErrorKind::Variant1);
            assert_reg_fmt!(envelope, "error: variant1");
            #[rustfmt::skip]
            assert_alt_fmt!(
                envelope,
                concat!(
                    "error: variant1\n",
                    "  at {file}:{line}:38",
                ),
                file = FILE,
                line = LINE,
            );
        }
        {
            const LINE: u32 = line!() + 1;
            let envelope: Detailed = <Detailed as Envelope>::new(SampleErrorKind::Variant1)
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
                    "  at {file}:{line}:38\n",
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
            let envelope: Detailed =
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
            let envelope: Detailed = <Detailed as Envelope>::with_description(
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
                    "  at {file}:{line}:38\n",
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
