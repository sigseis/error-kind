// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use super::*;

// =============================================================================
// TESTS
// =============================================================================

// -----------------------------------------------------------------------------
mod inline {
    type Diagnostic<K, L> = super::Diagnostic<K, L>;
    include!("diagnostic.tests.template.rs");
}

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
mod arc {
    type Diagnostic<K, L> = std_alloc::sync::Arc<super::Diagnostic<K, L>>;
    include!("diagnostic.tests.template.rs");
}

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
mod boxed {
    type Diagnostic<K, L> = std_alloc::boxed::Box<super::Diagnostic<K, L>>;
    include!("diagnostic.tests.template.rs");
}

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
mod rc {
    type Diagnostic<K, L> = std_alloc::rc::Rc<super::Diagnostic<K, L>>;
    include!("diagnostic.tests.template.rs");
}
