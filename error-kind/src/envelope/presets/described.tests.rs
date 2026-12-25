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
    type Described<K, L> = super::Described<K, L>;
    include!("described.tests.template.rs");
}

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
mod arc {
    type Described<K, L> = std_alloc::sync::Arc<super::Described<K, L>>;
    include!("described.tests.template.rs");
}

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
mod boxed {
    type Described<K, L> = std_alloc::boxed::Box<super::Described<K, L>>;
    include!("described.tests.template.rs");
}

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
mod rc {
    type Described<K, L> = std_alloc::rc::Rc<super::Described<K, L>>;
    include!("described.tests.template.rs");
}
