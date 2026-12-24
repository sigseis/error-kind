// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use core::fmt::{Debug, Display, Formatter};

// =============================================================================
// TRAITS
// =============================================================================

// -----------------------------------------------------------------------------
pub trait Storage<T> {
    fn new(value: T) -> Self;
    fn as_mut(&mut self) -> Option<&mut T>;
    fn as_ref(&self) -> Option<&T>;
    fn clone(&self) -> Self
    where
        T: Clone;
    fn debug(&self, f: &mut Formatter<'_>) -> core::fmt::Result
    where
        T: Debug;
    fn default() -> Self
    where
        T: Default;
    fn display(&self, f: &mut Formatter<'_>) -> core::fmt::Result
    where
        T: Display;
}

// =============================================================================
// TRAIT IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<T> Storage<T> for () {
    #[inline(always)]
    fn new(_value: T) -> Self {}
    #[inline(always)]
    fn as_mut(&mut self) -> Option<&mut T> {
        None
    }
    #[inline(always)]
    fn as_ref(&self) -> Option<&T> {
        None
    }
    #[inline(always)]
    fn clone(&self) -> Self
    where
        T: Clone,
    {
    }
    #[inline(always)]
    fn debug(&self, f: &mut Formatter<'_>) -> core::fmt::Result
    where
        T: Debug,
    {
        Debug::fmt(&self, f)
    }
    #[inline(always)]
    fn default() -> Self
    where
        T: Default,
    {
    }
    #[inline(always)]
    fn display(&self, _f: &mut Formatter<'_>) -> core::fmt::Result
    where
        T: Display,
    {
        Ok(())
    }
}

// -----------------------------------------------------------------------------
impl<T> Storage<T> for [T; 1] {
    #[inline(always)]
    fn new(value: T) -> Self {
        [value]
    }
    #[inline(always)]
    fn as_mut(&mut self) -> Option<&mut T> {
        Some(&mut self[0])
    }
    #[inline(always)]
    fn as_ref(&self) -> Option<&T> {
        Some(&self[0])
    }
    #[inline(always)]
    fn clone(&self) -> Self
    where
        T: Clone,
    {
        [self[0].clone()]
    }
    #[inline(always)]
    fn debug(&self, f: &mut Formatter<'_>) -> core::fmt::Result
    where
        T: Debug,
    {
        Debug::fmt(&self[0], f)
    }
    #[inline(always)]
    fn default() -> Self
    where
        T: Default,
    {
        [Default::default()]
    }
    #[inline(always)]
    fn display(&self, f: &mut Formatter<'_>) -> core::fmt::Result
    where
        T: Display,
    {
        Display::fmt(&self[0], f)
    }
}
