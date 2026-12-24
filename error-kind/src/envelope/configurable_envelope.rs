// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::details::{ContextBinding, Description};
#[cfg(feature = "alloc")]
use crate::envelope::ContextEntry;
use crate::envelope::Enabled;
#[cfg(feature = "backtrace")]
use crate::envelope::data::BacktraceData;
#[cfg(feature = "alloc")]
use crate::envelope::data::ContextData;
use crate::envelope::data::{DescriptionData, LocationData};
use crate::envelope::setting::Setting;
use crate::envelope::{Envelope, Maybe, Options};
use crate::{ErrorKind, WithContext};
use core::fmt::{Debug, Display, Formatter};
use core::panic::Location;
#[cfg(feature = "alloc")]
use std_alloc::boxed::Box;
#[cfg(feature = "alloc")]
use std_alloc::rc::Rc;
#[cfg(feature = "alloc")]
use std_alloc::sync::Arc;

// =============================================================================
// TYPES
// =============================================================================

/// A default implementation of an envelope, configurable over the data it
/// collects.
///
/// The intended way to use this type is not directly, rather it's through the
/// type aliases which configure this for you:
///
/// - [`Described`]: if you want error descriptions
/// - [`Detailed`]: if you want error descriptions and context information.
/// - [`Diagnostic`]: if you want as much information as possible (including
///   debug information like backtraces).
/// - [`Enveloped`]: if you want error kind only.
///
/// [`Described`]: crate::envelope::Described
/// [`Detailed`]: crate::envelope::Detailed
/// [`Diagnostic`]: crate::envelope::Diagnostic
/// [`Enveloped`]: crate::envelope::Enveloped
///
/// # `Box`, `Arc`, or `Rc`?
///
/// If the envelope is configured to only hold one or two small items, it might
/// be fine to just use the envelope directly.
///
/// However, if the envelope collects a lot of information, it's prudent to
/// wrap the envelope in some kind of heap-based structure. Exactly what you
/// wrap it with depends on what properties you want for your wrapped error
/// envelope.
///
/// # How to Configure
///
/// If you like the formatting of this error envelope, but you want a very
/// specific combination of features, you can write your own [`Option`]s type,
/// and configure your own envelope.
///
/// ```rust
/// # mod base {
/// use error_kind::envelope::{ConfigurableEnvelope, Disabled, Enabled, Options};
///
/// // Hide your options in a private module so that you don't export it.
/// mod options {
///     use super::*;
///
///     pub enum CustomOptions {}
///     impl Options for CustomOptions {
///         type Backtrace = Enabled;
///         type Context = Disabled;
///         type Description = Disabled;
///         type Location = Disabled;
///     }
/// }
///
/// // Then type alias your configured envelope.
/// pub type Backtrace<K> = ConfigurableEnvelope<K, options::CustomOptions>;
/// # }
/// ```
///
/// If you don't like the way this error envelope formats, you can create your
/// own envelope by implementing the [`Envelope`] trait on a separate type.
pub struct ConfigurableEnvelope<K, O: Options> {
    #[cfg(feature = "backtrace")]
    backtrace: Maybe<BacktraceData, O::Backtrace>,
    #[cfg(feature = "alloc")]
    context: Maybe<ContextData<O::Location>, O::Context>,
    description: Maybe<DescriptionData, O::Description>,
    kind: K,
    location: Maybe<LocationData, O::Location>,
}

// -----------------------------------------------------------------------------
#[cfg(feature = "backtrace")]
impl<K, O: Options<Backtrace = Enabled>> ConfigurableEnvelope<K, O> {
    /// Whether the envelope was able to capture a backtrace or not.
    pub fn has_backtrace(&self) -> bool {
        self.backtrace.as_ref().has_backtrace()
    }
}

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
impl<K, O: Options<Context = Enabled>> ConfigurableEnvelope<K, O> {
    /// Returns a slice for all of the context entries.
    pub fn context(&self) -> &[ContextEntry<O::Location>] {
        self.context.as_ref().as_slice()
    }
}

// -----------------------------------------------------------------------------
impl<K, O: Options<Description = Enabled>> ConfigurableEnvelope<K, O> {
    /// Returns a description if one was provided.
    pub fn description(&self) -> Option<&str> {
        self.description.as_ref().as_str()
    }
}

// -----------------------------------------------------------------------------
impl<K: ErrorKind, O: Options> ConfigurableEnvelope<K, O> {
    /// Returns the error kind from the envelope.
    pub fn error_kind(&self) -> K {
        self.kind
    }
}

// -----------------------------------------------------------------------------
impl<K: ErrorKind, O: Options<Location = Enabled>> ConfigurableEnvelope<K, O> {
    /// Returns the location of the error if one was captured.
    pub fn location(&self) -> Option<&'static Location<'static>> {
        self.location.as_ref().location()
    }
}

// =============================================================================
// IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
impl<K: ErrorKind, O: Options> ConfigurableEnvelope<K, O> {
    #[track_caller]
    #[inline]
    fn push_context<C, F>(&mut self, context: F)
    where
        C: ContextBinding,
        F: FnOnce() -> C,
    {
        if let Some(data) = self.context.as_mut_opt() {
            data.push(context);
        }
    }
    fn push_context_arc<C, F>(self: &mut Arc<ConfigurableEnvelope<K, O>>, context: F)
    where
        C: ContextBinding,
        F: FnOnce() -> C,
    {
        Arc::make_mut(self).push_context(context);
    }
    fn push_context_rc<C, F>(self: &mut Rc<ConfigurableEnvelope<K, O>>, context: F)
    where
        C: ContextBinding,
        F: FnOnce() -> C,
    {
        Rc::make_mut(self).push_context(context);
    }
}

// =============================================================================
// TRAIT IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl<K: Eq, O: Options> Eq for ConfigurableEnvelope<K, O> {}

// -----------------------------------------------------------------------------
impl<K: Clone, O: Options> Clone for ConfigurableEnvelope<K, O> {
    #[inline]
    fn clone(&self) -> Self {
        ConfigurableEnvelope {
            #[cfg(feature = "backtrace")]
            backtrace: self.backtrace.clone(),
            #[cfg(feature = "alloc")]
            context: self.context.clone(),
            description: self.description.clone(),
            kind: self.kind.clone(),
            location: self.location.clone(),
        }
    }
}

// -----------------------------------------------------------------------------
impl<K: core::hash::Hash, O: Options> core::hash::Hash for ConfigurableEnvelope<K, O> {
    #[inline]
    fn hash<H>(&self, state: &mut H)
    where
        H: core::hash::Hasher,
    {
        self.kind.hash(state)
    }
}

// -----------------------------------------------------------------------------
impl<K: Ord, O: Options> Ord for ConfigurableEnvelope<K, O> {
    #[inline]
    fn cmp(&self, rhs: &Self) -> core::cmp::Ordering {
        self.kind.cmp(&rhs.kind)
    }
}

// -----------------------------------------------------------------------------
impl<K: PartialEq, O: Options> PartialEq<K> for ConfigurableEnvelope<K, O> {
    #[inline]
    fn eq(&self, rhs: &K) -> bool {
        self.kind.eq(rhs)
    }
}

// -----------------------------------------------------------------------------
impl<K: PartialEq, O1: Options, O2: Options> PartialEq<ConfigurableEnvelope<K, O1>>
    for ConfigurableEnvelope<K, O2>
{
    #[inline]
    fn eq(&self, rhs: &ConfigurableEnvelope<K, O1>) -> bool {
        self.kind.eq(&rhs.kind)
    }
}

// -----------------------------------------------------------------------------
impl<K: PartialOrd, O: Options> PartialOrd<K> for ConfigurableEnvelope<K, O> {
    #[inline]
    fn partial_cmp(&self, rhs: &K) -> Option<core::cmp::Ordering> {
        self.kind.partial_cmp(rhs)
    }
}

// -----------------------------------------------------------------------------
impl<K: PartialOrd, O1: Options, O2: Options> PartialOrd<ConfigurableEnvelope<K, O1>>
    for ConfigurableEnvelope<K, O2>
{
    #[inline]
    fn partial_cmp(&self, rhs: &ConfigurableEnvelope<K, O1>) -> Option<core::cmp::Ordering> {
        self.kind.partial_cmp(&rhs.kind)
    }
}

// -----------------------------------------------------------------------------
impl<K: Debug, O: Options> Debug for ConfigurableEnvelope<K, O> {
    #[track_caller]
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        let mut debug = f.debug_struct("Envelope");
        #[cfg(feature = "backtrace")]
        if O::Backtrace::ENABLED {
            debug.field("backtrace", &self.backtrace);
        }
        #[cfg(feature = "alloc")]
        if O::Context::ENABLED {
            debug.field("context", &self.context);
        }
        if O::Description::ENABLED {
            debug.field("description", &self.description);
        }
        debug.field("kind", &self.kind);
        if O::Location::ENABLED {
            debug.field("location", &self.location);
        }
        debug.finish()
    }
}

// -----------------------------------------------------------------------------
impl<K: Display, O: Options> Display for ConfigurableEnvelope<K, O> {
    #[track_caller]
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        f.write_str("error: ")?;
        Display::fmt(&self.kind, f)?;
        if O::Location::ENABLED {
            Display::fmt(&self.location, f)?;
        }
        if O::Description::ENABLED {
            Display::fmt(&self.description, f)?;
        }
        #[cfg(feature = "alloc")]
        if O::Context::ENABLED {
            Display::fmt(&self.context, f)?;
        }
        #[cfg(feature = "backtrace")]
        if O::Backtrace::ENABLED {
            Display::fmt(&self.backtrace, f)?;
        }
        Ok(())
    }
}

// -----------------------------------------------------------------------------
impl<K: ErrorKind, O: Options> WithContext for ConfigurableEnvelope<K, O> {
    #[track_caller]
    #[inline(always)]
    #[allow(unused_mut)]
    #[allow(unused_variables)]
    fn with_context<C, F>(mut self, context: F) -> Self
    where
        C: ContextBinding,
        F: FnOnce() -> C,
    {
        #[cfg(feature = "alloc")]
        if O::Context::ENABLED {
            self.push_context(context);
        }
        self
    }
}

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
impl<K: ErrorKind, O: Options> WithContext for Arc<ConfigurableEnvelope<K, O>> {
    #[track_caller]
    #[inline(always)]
    fn with_context<C, F>(mut self, context: F) -> Self
    where
        C: ContextBinding,
        F: FnOnce() -> C,
    {
        #[cfg(feature = "alloc")]
        if O::Context::ENABLED {
            self.push_context_arc(context);
        }
        self
    }
}

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
impl<K: ErrorKind, O: Options> WithContext for Box<ConfigurableEnvelope<K, O>> {
    #[track_caller]
    #[inline(always)]
    fn with_context<C, F>(mut self, context: F) -> Self
    where
        C: ContextBinding,
        F: FnOnce() -> C,
    {
        #[cfg(feature = "alloc")]
        if O::Context::ENABLED {
            self.push_context(context);
        }
        self
    }
}

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
impl<K: ErrorKind, O: Options> WithContext for Rc<ConfigurableEnvelope<K, O>> {
    #[track_caller]
    #[inline(always)]
    fn with_context<C, F>(mut self, context: F) -> Self
    where
        C: ContextBinding,
        F: FnOnce() -> C,
    {
        #[cfg(feature = "alloc")]
        if O::Context::ENABLED {
            self.push_context_rc(context);
        }
        self
    }
}

// -----------------------------------------------------------------------------
impl<K: ErrorKind, O: Options> Envelope for ConfigurableEnvelope<K, O> {
    type Kind = K;
    type Envelope<T: ErrorKind> = ConfigurableEnvelope<T, O>;

    #[track_caller]
    #[inline]
    fn convert<T>(self) -> Self::Envelope<T>
    where
        T: ErrorKind + From<Self::Kind>,
    {
        ConfigurableEnvelope {
            #[cfg(feature = "backtrace")]
            backtrace: self.backtrace,
            #[cfg(feature = "alloc")]
            context: self.context,
            description: self.description,
            kind: From::from(self.kind),
            location: self.location,
        }
    }

    #[track_caller]
    #[inline]
    fn error_kind(&self) -> Self::Kind {
        self.kind
    }

    #[track_caller]
    #[inline]
    fn new(kind: Self::Kind) -> Self {
        ConfigurableEnvelope {
            #[cfg(feature = "backtrace")]
            backtrace: match O::Backtrace::ENABLED {
                true => Maybe::new(BacktraceData::capture()),
                false => Default::default(),
            },
            #[cfg(feature = "alloc")]
            context: Default::default(),
            description: Default::default(),
            kind,
            location: match O::Location::ENABLED {
                true => Maybe::new(LocationData::caller()),
                false => Default::default(),
            },
        }
    }

    #[inline]
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        cfg_select! {
            feature = "alloc" => self.context.as_ref_opt().and_then(|c| c.source()),
            _ => None,
        }
    }

    #[track_caller]
    #[inline]
    #[allow(unused_variables)]
    fn with_description<D>(kind: Self::Kind, description: D) -> Self
    where
        D: Description,
    {
        ConfigurableEnvelope {
            #[cfg(feature = "backtrace")]
            backtrace: match O::Backtrace::ENABLED {
                true => Maybe::new(BacktraceData::capture()),
                false => Default::default(),
            },
            #[cfg(feature = "alloc")]
            context: Default::default(),
            description: match O::Description::ENABLED {
                true => Maybe::new(DescriptionData::new(description)),
                false => Default::default(),
            },
            kind,
            location: match O::Location::ENABLED {
                true => Maybe::new(LocationData::caller()),
                false => Default::default(),
            },
        }
    }
}

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
impl<K: ErrorKind, O: Options> Envelope for Arc<ConfigurableEnvelope<K, O>> {
    type Kind = K;
    type Envelope<T: ErrorKind> = Arc<ConfigurableEnvelope<T, O>>;

    #[track_caller]
    #[inline]
    fn convert<T>(self) -> Self::Envelope<T>
    where
        T: ErrorKind + From<Self::Kind>,
    {
        Arc::new(Arc::unwrap_or_clone(self).convert())
    }

    #[track_caller]
    #[inline]
    fn error_kind(&self) -> Self::Kind {
        self.kind
    }

    #[track_caller]
    #[inline]
    fn new(kind: Self::Kind) -> Self {
        Arc::new(ConfigurableEnvelope::new(kind))
    }

    #[inline]
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        (**self).source()
    }

    #[track_caller]
    #[inline]
    fn with_description<D>(kind: Self::Kind, description: D) -> Self
    where
        D: Description,
    {
        Arc::new(ConfigurableEnvelope::with_description(kind, description))
    }
}

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
impl<K: ErrorKind, O: Options> Envelope for Box<ConfigurableEnvelope<K, O>> {
    type Kind = K;
    type Envelope<T: ErrorKind> = Box<ConfigurableEnvelope<T, O>>;

    #[track_caller]
    #[inline]
    fn convert<T>(self) -> Self::Envelope<T>
    where
        T: ErrorKind + From<Self::Kind>,
    {
        Box::new((*self).convert())
    }

    #[track_caller]
    #[inline]
    fn error_kind(&self) -> Self::Kind {
        self.kind
    }

    #[track_caller]
    #[inline]
    fn new(kind: Self::Kind) -> Self {
        Box::new(ConfigurableEnvelope::new(kind))
    }

    #[inline]
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        (**self).source()
    }

    #[track_caller]
    #[inline]
    fn with_description<D>(kind: Self::Kind, description: D) -> Self
    where
        D: Description,
    {
        Box::new(ConfigurableEnvelope::with_description(kind, description))
    }
}

// -----------------------------------------------------------------------------
#[cfg(feature = "alloc")]
impl<K: ErrorKind, O: Options> Envelope for Rc<ConfigurableEnvelope<K, O>> {
    type Kind = K;
    type Envelope<T: ErrorKind> = Rc<ConfigurableEnvelope<T, O>>;

    #[track_caller]
    #[inline]
    fn convert<T>(self) -> Self::Envelope<T>
    where
        T: ErrorKind + From<Self::Kind>,
    {
        Rc::new(Rc::unwrap_or_clone(self).convert())
    }

    #[track_caller]
    #[inline]
    fn error_kind(&self) -> Self::Kind {
        self.kind
    }

    #[track_caller]
    #[inline]
    fn new(kind: Self::Kind) -> Self {
        Rc::new(ConfigurableEnvelope::new(kind))
    }

    #[inline]
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        (**self).source()
    }

    #[track_caller]
    #[inline]
    fn with_description<D>(kind: Self::Kind, description: D) -> Self
    where
        D: Description,
    {
        Rc::new(ConfigurableEnvelope::with_description(kind, description))
    }
}
