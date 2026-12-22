// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use super::*;
#[cfg(feature = "alloc")]
use core::assert_matches;

// =============================================================================
// TESTS
// =============================================================================

// -----------------------------------------------------------------------------
mod r#str {
    use super::*;

    #[test]
    fn into_borrowed() {
        assert_eq!("example".into_borrowed(), Some("example"));
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn into_cow() {
        assert_eq!("example".into_cow(), "example");
        assert_matches!("example".into_cow(), Cow::Borrowed(_));
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn into_owned() {
        assert_eq!("example".into_owned(), String::from("example"));
    }
}

// -----------------------------------------------------------------------------
mod closure {
    use super::*;

    fn make_closure<T>(value: T) -> impl FnOnce() -> T {
        || value
    }

    mod r#str {
        use super::*;

        #[test]
        fn into_borrowed() {
            assert_eq!(make_closure("example").into_borrowed(), Some("example"));
        }

        #[cfg(feature = "alloc")]
        #[test]
        fn into_cow() {
            assert_eq!(make_closure("example").into_cow(), "example");
            assert_matches!(make_closure("example").into_cow(), Cow::Borrowed(_));
        }

        #[cfg(feature = "alloc")]
        #[test]
        fn into_owned() {
            assert_eq!(
                make_closure("example").into_owned(),
                String::from("example")
            );
        }
    }

    #[cfg(feature = "alloc")]
    mod cow {
        use super::*;

        #[test]
        fn into_borrowed() {
            assert_eq!(
                make_closure(Cow::Borrowed("example")).into_borrowed(),
                Some("example"),
            );
            assert_eq!(
                make_closure(Cow::<str>::Owned(String::from("example"))).into_borrowed(),
                None,
            );
        }

        #[test]
        fn into_cow() {
            assert_eq!(make_closure(Cow::Borrowed("example")).into_cow(), "example",);
            assert_eq!(
                make_closure(Cow::<str>::Owned(String::from("example"))).into_cow(),
                "example",
            );
            assert_matches!(
                make_closure(Cow::Borrowed("example")).into_cow(),
                Cow::Borrowed(_),
            );
            assert_matches!(
                make_closure(Cow::<str>::Owned(String::from("example"))).into_cow(),
                Cow::Owned(_),
            );
        }

        #[test]
        fn into_owned() {
            assert_eq!(
                make_closure(Cow::Borrowed("example")).into_owned(),
                String::from("example"),
            );
            assert_eq!(
                make_closure(Cow::<str>::Owned(String::from("example"))).into_owned(),
                String::from("example"),
            );
        }
    }

    #[cfg(feature = "alloc")]
    mod string {
        use super::*;

        #[test]
        fn into_borrowed() {
            assert_eq!(make_closure(String::from("example")).into_borrowed(), None);
        }

        #[test]
        fn into_cow() {
            assert_eq!(
                make_closure(String::from("example")).into_cow(),
                String::from("example"),
            );
            assert_matches!(
                make_closure(String::from("example")).into_cow(),
                Cow::Owned(_),
            );
        }

        #[test]
        fn into_owned() {
            assert_eq!(
                make_closure(String::from("example")).into_owned(),
                String::from("example"),
            );
        }
    }
}

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
mod cow {
    use super::*;

    #[test]
    fn into_borrowed() {
        assert_eq!(Cow::Borrowed("example").into_borrowed(), Some("example"));
        assert_eq!(
            Cow::<str>::Owned(String::from("example")).into_borrowed(),
            None,
        );
    }

    #[test]
    fn into_cow() {
        assert_eq!(Cow::Borrowed("example").into_cow(), "example");
        assert_eq!(
            Cow::<str>::Owned(String::from("example")).into_cow(),
            "example",
        );
        assert_matches!(Cow::Borrowed("example").into_cow(), Cow::Borrowed(_));
        assert_matches!(
            Cow::<str>::Owned(String::from("example")).into_cow(),
            Cow::Owned(_),
        );
    }

    #[test]
    fn into_owned() {
        assert_eq!(
            Cow::Borrowed("example").into_owned(),
            String::from("example"),
        );
        assert_eq!(
            Cow::<str>::Owned(String::from("example")).into_owned(),
            String::from("example"),
        );
    }
}

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
mod string {
    use super::*;

    #[test]
    fn into_borrowed() {
        assert_eq!(String::from("example").into_borrowed(), None);
    }

    #[test]
    fn into_cow() {
        assert_eq!(String::from("example").into_cow(), String::from("example"));
        assert_matches!(String::from("example").into_cow(), Cow::Owned(_));
    }

    #[test]
    fn into_owned() {
        assert_eq!(
            String::from("example").into_owned(),
            String::from("example"),
        );
    }
}
