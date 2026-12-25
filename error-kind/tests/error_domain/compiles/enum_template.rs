// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use error_kind::{ErrorDomain, ErrorKind};

// =============================================================================
// TYPES
// =============================================================================

// -----------------------------------------------------------------------------
#[non_exhaustive]
#[derive(Copy, Clone, Debug, ErrorKind, Eq, Hash, Ord, PartialEq, PartialOrd)]
enum FooErrorKindTmpl<'a, T> {
    Foo1(&'a str),
    Foo2(T),
}

// -----------------------------------------------------------------------------
#[non_exhaustive]
#[derive(Copy, Clone, Debug, ErrorKind, Eq, Hash, Ord, PartialEq, PartialOrd)]
enum BarErrorKindTmpl<'a, T> {
    Bar1(&'a str),
    Bar2(T),
}

// -----------------------------------------------------------------------------
#[non_exhaustive]
#[derive(Copy, Clone, Debug, ErrorKind, Eq, Hash, Ord, PartialEq, PartialOrd)]
enum BazErrorKindTmpl<'a, T> {
    Baz1(&'a str),
    Baz2(T),
}

// -----------------------------------------------------------------------------
#[non_exhaustive]
#[derive(Copy, Clone, Debug, ErrorDomain, Eq, Hash, Ord, PartialEq, PartialOrd)]
enum FooBarErrorDomainTmpl<'a, 'b, T, U> {
    Foo(FooErrorKindTmpl<'a, T>),
    Bar(BarErrorKindTmpl<'b, U>),
}

// -----------------------------------------------------------------------------
#[non_exhaustive]
#[derive(Copy, Clone, Debug, ErrorDomain, Eq, Hash, Ord, PartialEq, PartialOrd)]
enum FooBazErrorDomainTmpl<'a, 'b, T, U> {
    Foo(FooErrorKindTmpl<'a, T>),
    #[error("custom error text: {field_0}")]
    Baz(BazErrorKindTmpl<'b, U>),
}

// -----------------------------------------------------------------------------
#[non_exhaustive]
#[derive(Copy, Clone, Debug, ErrorDomain, Eq, Hash, Ord, PartialEq, PartialOrd)]
enum BarBazErrorDomainTmpl<'a, 'b, T, U> {
    Bar(BarErrorKindTmpl<'a, T>),
    #[error("custom error text: {field_0}")]
    Baz(BazErrorKindTmpl<'b, U>),
}

// -----------------------------------------------------------------------------
#[non_exhaustive]
#[derive(Copy, Clone, Debug, ErrorDomain, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[error(domains(FooBarErrorDomainTmpl<'a, 'b, T, U>, FooBazErrorDomainTmpl<'a, 'c, T, V>))]
#[error(domains(BarBazErrorDomainTmpl<'b, 'c, U, V>))]
enum FooBarBazErrorDomainTmpl<'a, 'b, 'c, T, U, V> {
    Foo(FooErrorKindTmpl<'a, T>),
    #[error("custom error text")]
    Bar(BarErrorKindTmpl<'b, U>),
    #[error("custom error text: {field_0}")]
    Baz(BazErrorKindTmpl<'c, V>),
}

// -----------------------------------------------------------------------------
type FooErrorKind = FooErrorKindTmpl<'static, bool>;
type BarErrorKind = BarErrorKindTmpl<'static, char>;
type BazErrorKind = BazErrorKindTmpl<'static, u32>;
type FooBarErrorDomain = FooBarErrorDomainTmpl<'static, 'static, bool, char>;
type FooBazErrorDomain = FooBazErrorDomainTmpl<'static, 'static, bool, u32>;
type BarBazErrorDomain = BarBazErrorDomainTmpl<'static, 'static, char, u32>;
type FooBarBazErrorDomain = FooBarBazErrorDomainTmpl<'static, 'static, 'static, bool, char, u32>;

// =============================================================================
// TESTS
// =============================================================================

// -----------------------------------------------------------------------------
#[rustfmt::skip]
#[test]
fn display() {
    assert_eq!(
        FooBarBazErrorDomain::Foo(FooErrorKind::Foo1("string")).to_string(),
        concat!(
            "foo: foo1\n",
            "  0: string",
        ),
    );
    assert_eq!(
        FooBarBazErrorDomain::Foo(FooErrorKind::Foo2(true)).to_string(),
        concat!(
            "foo: foo2\n",
            "  0: true",
        ),
    );
    assert_eq!(
        FooBarBazErrorDomain::Bar(BarErrorKind::Bar1("string")).to_string(),
        "custom error text",
    );
    assert_eq!(
        FooBarBazErrorDomain::Bar(BarErrorKind::Bar2('a')).to_string(),
        "custom error text",
    );
    assert_eq!(
        FooBarBazErrorDomain::Baz(BazErrorKind::Baz1("string")).to_string(),
        concat!(
            "custom error text: baz1\n",
            "  0: string",
        ),
    );
    assert_eq!(
        FooBarBazErrorDomain::Baz(BazErrorKind::Baz2(123)).to_string(),
        concat!(
            "custom error text: baz2\n",
            "  0: 123",
        ),
    );
}

// -----------------------------------------------------------------------------
#[test]
fn from() {
    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    // Relating to: FooErrorKind
    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    assert_eq!(
        FooBarErrorDomain::from(FooErrorKind::Foo1("string")),
        FooBarErrorDomain::Foo(FooErrorKind::Foo1("string")),
    );
    assert_eq!(
        FooBarErrorDomain::from(FooErrorKind::Foo2(true)),
        FooBarErrorDomain::Foo(FooErrorKind::Foo2(true)),
    );
    assert_eq!(
        FooBazErrorDomain::from(FooErrorKind::Foo1("string")),
        FooBazErrorDomain::Foo(FooErrorKind::Foo1("string")),
    );
    assert_eq!(
        FooBazErrorDomain::from(FooErrorKind::Foo2(true)),
        FooBazErrorDomain::Foo(FooErrorKind::Foo2(true)),
    );
    assert_eq!(
        FooBarBazErrorDomain::from(FooErrorKind::Foo1("string")),
        FooBarBazErrorDomain::Foo(FooErrorKind::Foo1("string")),
    );
    assert_eq!(
        FooBarBazErrorDomain::from(FooErrorKind::Foo2(true)),
        FooBarBazErrorDomain::Foo(FooErrorKind::Foo2(true)),
    );
    assert_eq!(
        FooBarBazErrorDomain::from(FooBarErrorDomain::Foo(FooErrorKind::Foo1("string"))),
        FooBarBazErrorDomain::Foo(FooErrorKind::Foo1("string")),
    );
    assert_eq!(
        FooBarBazErrorDomain::from(FooBarErrorDomain::Foo(FooErrorKind::Foo2(true))),
        FooBarBazErrorDomain::Foo(FooErrorKind::Foo2(true)),
    );
    assert_eq!(
        FooBarBazErrorDomain::from(FooBazErrorDomain::Foo(FooErrorKind::Foo1("string"))),
        FooBarBazErrorDomain::Foo(FooErrorKind::Foo1("string")),
    );
    assert_eq!(
        FooBarBazErrorDomain::from(FooBazErrorDomain::Foo(FooErrorKind::Foo2(true))),
        FooBarBazErrorDomain::Foo(FooErrorKind::Foo2(true)),
    );

    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    // Relating to: BarErrorKind
    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    assert_eq!(
        FooBarErrorDomain::from(BarErrorKind::Bar1("string")),
        FooBarErrorDomain::Bar(BarErrorKind::Bar1("string")),
    );
    assert_eq!(
        FooBarErrorDomain::from(BarErrorKind::Bar2('a')),
        FooBarErrorDomain::Bar(BarErrorKind::Bar2('a')),
    );
    assert_eq!(
        BarBazErrorDomain::from(BarErrorKind::Bar1("string")),
        BarBazErrorDomain::Bar(BarErrorKind::Bar1("string")),
    );
    assert_eq!(
        BarBazErrorDomain::from(BarErrorKind::Bar2('a')),
        BarBazErrorDomain::Bar(BarErrorKind::Bar2('a')),
    );
    assert_eq!(
        FooBarBazErrorDomain::from(BarErrorKind::Bar1("string")),
        FooBarBazErrorDomain::Bar(BarErrorKind::Bar1("string")),
    );
    assert_eq!(
        FooBarBazErrorDomain::from(BarErrorKind::Bar2('a')),
        FooBarBazErrorDomain::Bar(BarErrorKind::Bar2('a')),
    );
    assert_eq!(
        FooBarBazErrorDomain::from(FooBarErrorDomain::Bar(BarErrorKind::Bar1("string"))),
        FooBarBazErrorDomain::Bar(BarErrorKind::Bar1("string")),
    );
    assert_eq!(
        FooBarBazErrorDomain::from(FooBarErrorDomain::Bar(BarErrorKind::Bar2('a'))),
        FooBarBazErrorDomain::Bar(BarErrorKind::Bar2('a')),
    );
    assert_eq!(
        FooBarBazErrorDomain::from(BarBazErrorDomain::Bar(BarErrorKind::Bar1("string"))),
        FooBarBazErrorDomain::Bar(BarErrorKind::Bar1("string")),
    );
    assert_eq!(
        FooBarBazErrorDomain::from(BarBazErrorDomain::Bar(BarErrorKind::Bar2('a'))),
        FooBarBazErrorDomain::Bar(BarErrorKind::Bar2('a')),
    );

    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    // Relating to: BazErrorKind
    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    assert_eq!(
        FooBazErrorDomain::from(BazErrorKind::Baz1("string")),
        FooBazErrorDomain::Baz(BazErrorKind::Baz1("string")),
    );
    assert_eq!(
        FooBazErrorDomain::from(BazErrorKind::Baz2(123)),
        FooBazErrorDomain::Baz(BazErrorKind::Baz2(123)),
    );
    assert_eq!(
        BarBazErrorDomain::from(BazErrorKind::Baz1("string")),
        BarBazErrorDomain::Baz(BazErrorKind::Baz1("string")),
    );
    assert_eq!(
        BarBazErrorDomain::from(BazErrorKind::Baz2(123)),
        BarBazErrorDomain::Baz(BazErrorKind::Baz2(123)),
    );
    assert_eq!(
        FooBarBazErrorDomain::from(BazErrorKind::Baz1("string")),
        FooBarBazErrorDomain::Baz(BazErrorKind::Baz1("string")),
    );
    assert_eq!(
        FooBarBazErrorDomain::from(BazErrorKind::Baz2(123)),
        FooBarBazErrorDomain::Baz(BazErrorKind::Baz2(123)),
    );
    assert_eq!(
        FooBarBazErrorDomain::from(FooBazErrorDomain::Baz(BazErrorKind::Baz1("string"))),
        FooBarBazErrorDomain::Baz(BazErrorKind::Baz1("string")),
    );
    assert_eq!(
        FooBarBazErrorDomain::from(FooBazErrorDomain::Baz(BazErrorKind::Baz2(123))),
        FooBarBazErrorDomain::Baz(BazErrorKind::Baz2(123)),
    );
    assert_eq!(
        FooBarBazErrorDomain::from(BarBazErrorDomain::Baz(BazErrorKind::Baz1("string"))),
        FooBarBazErrorDomain::Baz(BazErrorKind::Baz1("string")),
    );
    assert_eq!(
        FooBarBazErrorDomain::from(BarBazErrorDomain::Baz(BazErrorKind::Baz2(123))),
        FooBarBazErrorDomain::Baz(BazErrorKind::Baz2(123)),
    );
}

// -----------------------------------------------------------------------------
#[test]
fn is_not() {
    fn implements_trait<A: error_kind::details::IsNot<B>, B: error_kind::details::IsNot<A>>() {}
    implements_trait::<BarBazErrorDomain, BarErrorKind>();
    implements_trait::<BarBazErrorDomain, BazErrorKind>();
    implements_trait::<FooBarBazErrorDomain, BarBazErrorDomain>();
    implements_trait::<FooBarBazErrorDomain, BarErrorKind>();
    implements_trait::<FooBarBazErrorDomain, BazErrorKind>();
    implements_trait::<FooBarBazErrorDomain, FooBarErrorDomain>();
    implements_trait::<FooBarBazErrorDomain, FooBazErrorDomain>();
    implements_trait::<FooBarBazErrorDomain, FooErrorKind>();
    implements_trait::<FooBarErrorDomain, BarErrorKind>();
    implements_trait::<FooBarErrorDomain, FooErrorKind>();
    implements_trait::<FooBazErrorDomain, BazErrorKind>();
    implements_trait::<FooBazErrorDomain, FooErrorKind>();
}

// -----------------------------------------------------------------------------
#[test]
fn match_into() {
    fn implements_trait<From: error_kind::details::MatchInto<Into>, Into>() {}
    implements_trait::<BarBazErrorDomain, FooBarBazErrorDomain>();
    implements_trait::<FooBarErrorDomain, FooBarBazErrorDomain>();
    implements_trait::<FooBazErrorDomain, FooBarBazErrorDomain>();
}
