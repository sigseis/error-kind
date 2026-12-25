// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::envelope::setting::Setting;
use crate::envelope::{Enabled, Storage};
use core::fmt::{Debug, Display};

// =============================================================================
// TYPES
// =============================================================================

// -----------------------------------------------------------------------------
#[repr(transparent)]
pub(crate) struct Maybe<T, S: Setting>(S::Storage<T>);

// =============================================================================
// IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<T, S: Setting> Maybe<T, S> {
    #[inline(always)]
    pub fn new(value: T) -> Self {
        Self(Storage::new(value))
    }
    #[inline(always)]
    pub fn as_mut_opt(&mut self) -> Option<&mut T> {
        self.0.as_mut()
    }
    #[inline(always)]
    pub fn as_ref_opt(&self) -> Option<&T> {
        self.0.as_ref()
    }
}

// =============================================================================
// TRAIT IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<T> AsMut<T> for Maybe<T, Enabled> {
    #[inline(always)]
    fn as_mut(&mut self) -> &mut T {
        self.as_mut_opt().unwrap()
    }
}

// -----------------------------------------------------------------------------
impl<T> AsRef<T> for Maybe<T, Enabled> {
    #[inline(always)]
    fn as_ref(&self) -> &T {
        self.as_ref_opt().unwrap()
    }
}

// -----------------------------------------------------------------------------
impl<T: Clone, S: Setting> Clone for Maybe<T, S> {
    #[inline(always)]
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

// -----------------------------------------------------------------------------
impl<T: Default, S: Setting> Default for Maybe<T, S> {
    #[track_caller]
    #[inline(always)]
    fn default() -> Self {
        Self(Storage::<T>::default())
    }
}

// -----------------------------------------------------------------------------
impl<T: Debug, S: Setting> Debug for Maybe<T, S> {
    #[track_caller]
    #[inline(always)]
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.0.debug(f)
    }
}

// -----------------------------------------------------------------------------
impl<T: Display, S: Setting> Display for Maybe<T, S> {
    #[track_caller]
    #[inline(always)]
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.0.display(f)
    }
}
