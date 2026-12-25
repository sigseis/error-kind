// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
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
    type Described = super::Described<SampleErrorKind, Disabled>;

    // -------------------------------------------------------------------------
    #[test]
    fn description() {
        let envelope: Described = Envelope::new(SampleErrorKind::Variant1);
        assert_eq!(envelope.description(), None);

        let envelope: Described = Envelope::with_description(SampleErrorKind::Variant1, " \t \n ");
        assert_eq!(envelope.description(), None);

        let envelope: Described =
            Envelope::with_description(SampleErrorKind::Variant1, " example description ");
        assert_eq!(envelope.description(), Some("example description"));
    }

    // -------------------------------------------------------------------------
    #[test]
    fn debug() {
        let envelope: Described = Envelope::new(SampleErrorKind::Variant1);
        assert_reg_dbg!(envelope, "Envelope {{ description: None, kind: Variant1 }}");

        let envelope: Described = Envelope::with_description(SampleErrorKind::Variant1, " \t \n ");
        assert_reg_dbg!(envelope, "Envelope {{ description: None, kind: Variant1 }}");

        let envelope: Described =
            Envelope::with_description(SampleErrorKind::Variant1, " example description ");
        assert_reg_dbg!(
            envelope,
            r#"Envelope {{ description: Some("example description"), kind: Variant1 }}"#
        );
    }

    // -------------------------------------------------------------------------
    #[test]
    fn display() {
        let envelope: Described = Envelope::new(SampleErrorKind::Variant1);
        assert_fmt!(envelope, "error: variant1");

        let envelope: Described = Envelope::with_description(SampleErrorKind::Variant1, " \t \n ");
        assert_fmt!(envelope, "error: variant1");

        let envelope: Described =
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
    }
}

// -----------------------------------------------------------------------------
mod with_location {
    use super::*;

    // -------------------------------------------------------------------------
    type Described = super::Described<SampleErrorKind, Enabled>;

    // -------------------------------------------------------------------------
    #[test]
    fn description() {
        let envelope: Described = Envelope::new(SampleErrorKind::Variant1);
        assert_eq!(envelope.description(), None);

        let envelope: Described = Envelope::with_description(SampleErrorKind::Variant1, " \t \n ");
        assert_eq!(envelope.description(), None);

        let envelope: Described =
            Envelope::with_description(SampleErrorKind::Variant1, " example description ");
        assert_eq!(envelope.description(), Some("example description"));
    }

    // -------------------------------------------------------------------------
    #[test]
    fn location() {
        {
            const LINE: u32 = line!() + 1;
            let envelope: Described = Envelope::new(SampleErrorKind::Variant1);
            assert_loc!(envelope.location().unwrap(), FILE, LINE, 39);
        }
        {
            const LINE: u32 = line!() + 2;
            let envelope: Described =
                Envelope::with_description(SampleErrorKind::Variant1, " \t \n ");
            assert_loc!(envelope.location().unwrap(), FILE, LINE, 17);
        }
        {
            const LINE: u32 = line!() + 2;
            let envelope: Described =
                Envelope::with_description(SampleErrorKind::Variant1, " example description ");
            assert_loc!(envelope.location().unwrap(), FILE, LINE, 17);
        }
    }

    // -------------------------------------------------------------------------
    #[test]
    fn display() {
        {
            const LINE: u32 = line!() + 1;
            let envelope: Described = Envelope::new(SampleErrorKind::Variant1);
            assert_reg_fmt!(envelope, "error: variant1");
            #[rustfmt::skip]
            assert_alt_fmt!(
                envelope,
                concat!(
                    "error: variant1\n",
                    "  at {file}:{line}:39",
                ),
                file = FILE,
                line = LINE,
            );
        }
        {
            const LINE: u32 = line!() + 2;
            let envelope: Described =
                Envelope::with_description(SampleErrorKind::Variant1, " \t \n ");
            assert_reg_fmt!(envelope, "error: variant1");
            #[rustfmt::skip]
            assert_alt_fmt!(
                envelope,
                concat!(
                    "error: variant1\n",
                    "  at {file}:{line}:17",
                ),
                file = FILE,
                line = LINE,
            );
        }
        {
            const LINE: u32 = line!() + 2;
            let envelope: Described =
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
    }
}
