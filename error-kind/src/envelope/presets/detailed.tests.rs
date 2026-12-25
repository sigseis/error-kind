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
    type Detailed<K, L> = super::Detailed<K, L>;
    include!("detailed.tests.template.rs");
}

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
mod arc {
    type Detailed<K, L> = std_alloc::sync::Arc<super::Detailed<K, L>>;
    include!("detailed.tests.template.rs");
}

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
mod boxed {
    type Detailed<K, L> = std_alloc::boxed::Box<super::Detailed<K, L>>;
    include!("detailed.tests.template.rs");
}

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
mod rc {
    type Detailed<K, L> = std_alloc::rc::Rc<super::Detailed<K, L>>;
    include!("detailed.tests.template.rs");
}
