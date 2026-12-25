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
    type Enveloped<K, L> = super::Enveloped<K, L>;
    include!("enveloped.tests.template.rs");
}

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
mod arc {
    type Enveloped<K, L> = std_alloc::sync::Arc<super::Enveloped<K, L>>;
    include!("enveloped.tests.template.rs");
}

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
mod boxed {
    type Enveloped<K, L> = std_alloc::boxed::Box<super::Enveloped<K, L>>;
    include!("enveloped.tests.template.rs");
}

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
mod rc {
    type Enveloped<K, L> = std_alloc::rc::Rc<super::Enveloped<K, L>>;
    include!("enveloped.tests.template.rs");
}
