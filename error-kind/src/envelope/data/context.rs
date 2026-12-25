// =============================================================================
// MODULES
// =============================================================================

// -----------------------------------------------------------------------------
#[cfg(test)]
#[path = "context.tests.rs"]
mod tests;

// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::details::ContextBinding;
use crate::envelope::ContextEntry;
use crate::envelope::setting::Setting;
use core::error::Error;
use core::fmt::{Debug, Display, Formatter, Write};
use std_alloc::vec::Vec;

// =============================================================================
// TYPES
// =============================================================================

// -----------------------------------------------------------------------------
pub(crate) struct ContextData<L: Setting> {
    inner: Vec<ContextEntry<L>>,
}

// -----------------------------------------------------------------------------
struct IndentedWriter<'a, 'b> {
    formatter: &'a mut Formatter<'b>,
    newline: bool,
    prefix: &'static str,
}
impl<'a, 'b> IndentedWriter<'a, 'b> {
    fn new(formatter: &'a mut Formatter<'b>, prefix: &'static str) -> Self {
        Self {
            formatter,
            newline: false,
            prefix,
        }
    }
}
impl<'a, 'b> Write for IndentedWriter<'a, 'b> {
    fn write_str(&mut self, mut s: &str) -> core::fmt::Result {
        while !s.is_empty() {
            // If we should be on a new line, and we are going to write more
            // data, then we should insert a newline and indent with the prefix.
            if self.newline {
                self.newline = false;
                self.formatter.write_char('\n')?;
                self.formatter.write_str(self.prefix)?;
            }

            // If there's no newline, then we just need to write the data.
            let Some((left, right)) = s.split_once("\n") else {
                return self.formatter.write_str(s);
            };

            // If there is a newline, then we need to write then indent.
            self.formatter.write_str(left)?;
            self.newline = true;
            s = right; // Advance the string slice.
        }
        Ok(())
    }
}

// =============================================================================
// IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<L: Setting> ContextData<L> {
    #[cfg(test)]
    pub fn as_slice(&self) -> &[ContextEntry<L>] {
        self.inner.as_slice()
    }

    #[track_caller]
    #[inline]
    pub fn push<C>(&mut self, context: C)
    where
        C: ContextBinding,
    {
        self.inner.push(ContextEntry::new(context));
    }

    #[inline]
    pub fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.inner.iter().filter_map(|c| c.as_error()).next()
    }
}

// =============================================================================
// TRAIT IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<L: Setting> Clone for ContextData<L> {
    #[inline]
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }
}

// -----------------------------------------------------------------------------
impl<L: Setting> Debug for ContextData<L> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        Debug::fmt(&self.inner, f)
    }
}

// -----------------------------------------------------------------------------
impl<L: Setting> Default for ContextData<L> {
    #[inline]
    fn default() -> Self {
        Self {
            inner: Default::default(),
        }
    }
}

// -----------------------------------------------------------------------------
impl<L: Setting> Display for ContextData<L> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        if !self.inner.is_empty() {
            let mut contexts = self.inner.iter().peekable();
            write!(f, "\n\ncontext:")?;
            while let Some(context) = contexts.next() {
                let (start, next) = match contexts.peek() {
                    Some(_) => ("├─ ", "│  "),
                    None => ("╰─ ", "   "),
                };
                write!(f, "\n{start}")?;
                write!(IndentedWriter::new(f, next), "{context}")?;
                if L::ENABLED
                    && f.alternate()
                    && let Some(location) = context.location_opt()
                {
                    write!(f, "\n{next}at {location}")?;
                }
            }
        }
        Ok(())
    }
}
