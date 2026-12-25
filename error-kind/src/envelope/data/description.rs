// =============================================================================
// MODULES
// =============================================================================

// -----------------------------------------------------------------------------
#[cfg(test)]
#[path = "description.tests.rs"]
mod tests;

// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::details::Description;
use core::fmt::{Debug, Display, Formatter};
#[cfg(feature = "alloc")]
use std_alloc::borrow::{Borrow, Cow};

// =============================================================================
// TYPES
// =============================================================================

// -----------------------------------------------------------------------------
#[derive(Clone, Default)]
pub(crate) struct DescriptionData {
    #[cfg(feature = "alloc")]
    inner: Cow<'static, str>,
    #[cfg(not(feature = "alloc"))]
    inner: Option<&'static str>,
}

// =============================================================================
// IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
impl DescriptionData {
    #[inline]
    pub fn as_str(&self) -> Option<&str> {
        let s: &str = self.inner.borrow();
        let s = s.trim();
        match s.is_empty() {
            false => Some(s),
            true => None,
        }
    }

    #[inline]
    pub fn new<D>(description: D) -> Self
    where
        D: Description,
    {
        Self {
            inner: description.into_cow(),
        }
    }
}

// -----------------------------------------------------------------------------
#[cfg(not(feature = "alloc"))]
impl DescriptionData {
    #[inline]
    pub fn as_str(&self) -> Option<&str> {
        let s = self.inner?.trim();
        match s.is_empty() {
            false => Some(s),
            true => None,
        }
    }

    #[track_caller]
    #[inline]
    pub fn new<D>(description: D) -> Self
    where
        D: Description,
    {
        Self {
            inner: description.into_borrowed(),
        }
    }
}

// =============================================================================
// TRAIT IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl Debug for DescriptionData {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        Debug::fmt(&self.as_str(), f)
    }
}

// -----------------------------------------------------------------------------
impl Display for DescriptionData {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        if let Some(value) = self.as_str() {
            write!(f, "\n\ndescription:")?;
            for line in value.lines() {
                write!(f, "\n  {}", line.trim_end())?;
            }
        }
        Ok(())
    }
}
