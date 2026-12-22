# Overview

**Generate [`Error`] and [`ErrorKind`] types, with conditionally compiled diagnostics information!**

<div class="warning">

**Alpha Software:** This crate is currently in alpha. Until the crate enters beta, it has no stability promise and may contain breaking changes with every update.

</div>

## Usage

The most basic usage of `error-kind` is with a simple error/kind combo.

```rust
use error_kind::{ResultExt, TrivialError};

#[derive(Copy, Clone, Debug, error_kind::ErrorKind, Eq, PartialEq)]
pub enum ErrorKind {
    EmptyData,
    InvalidData,
    // ...
}

#[derive(Clone, Debug, error_kind::Error)]
pub struct Error {
    error_kind: ErrorKind,
}

// Example function using our error type:
fn parse_u64(data: &str) -> Result<u64, Error> {
    if data.is_empty() {
        return Err(Error::new(ErrorKind::EmptyData));
    }

    u64::from_str_radix(data, 10)
        .map_err(|_| Error::new(ErrorKind::InvalidData))
        .with_context(|| format!("failed to parse: '{data}'"))
}

// Some example error displays:
assert_eq!(
    parse_u64("").unwrap_err().to_string(),
    "empty data",
);
assert_eq!(
    parse_u64("abc").unwrap_err().to_string(),
    "invalid data",
);
```

Error details will be **compiled-out** unless your error type is configured to capture it.

This works by depending on compiler optimizations. If an error type doesn't capture provided diagnostics information, the compiler is free to optimize it away entirely.

```rust
# use error_kind::{ResultExt, TrivialError};
# #[derive(Copy, Clone, Debug, error_kind::ErrorKind, Eq, PartialEq)]
# pub enum ErrorKind { EmptyData, InvalidData }
# fn parse_u64(data: &str) -> Result<u64, Error> {
#     if data.is_empty() {
#         return Err(Error::new(ErrorKind::EmptyData));
#     }
#     u64::from_str_radix(data, 10)
#         .map_err(|_| Error::new(ErrorKind::InvalidData))
#         .with_context(|| format!("failed to parse: '{data}'"))
# }
// - - - - - - - - - - - - - - - - snip - - - - - - - - - - - - - - - -

#[derive(Clone, Debug, error_kind::Error)]
pub struct Error {
    // To capture diagnostics, wrap the error kind in an envelope.
    //      ***This is the only thing we need to change!***
    envelope: error_kind::envelopes::Diagnostic<ErrorKind>,
}

// - - - - - - - - - - - - - - - - snip - - - - - - - - - - - - - - - -

// Now, the error displays differently (with no other changes!):
assert_eq!(
    parse_u64("").unwrap_err().to_string(),
    "empty data",
);
assert_eq!(
    parse_u64("abc").unwrap_err().to_string(),
    concat!(
        "invalid data\n",
        "\n",
        "with context:\n",
        "╰─ failed to parse: 'abc'",
    ),
);
```

You can expose the underlying error kind for your users to inspect.

```rust
# use error_kind::{ResultExt, TrivialError};
# #[derive(Copy, Clone, Debug, error_kind::ErrorKind, Eq, PartialEq)]
# pub enum ErrorKind { EmptyData, InvalidData }
# fn parse_u64(data: &str) -> Result<u64, Error> {
#     if data.is_empty() {
#         return Err(Error::new(ErrorKind::EmptyData));
#     }
#     u64::from_str_radix(data, 10)
#         .map_err(|_| Error::new(ErrorKind::InvalidData))
#         .with_context(|| format!("failed to parse: '{data}'"))
# }
// - - - - - - - - - - - - - - - - snip - - - - - - - - - - - - - - - -

#[derive(Clone, Debug, error_kind::Error)]
pub struct Error {
    envelope: error_kind::envelopes::Diagnostic<ErrorKind>,
}

impl Error {
    pub fn error_kind(&self) -> ErrorKind {
        use crate::error_kind::envelopes::ErrorEnvelope;
        self.envelope.error_kind()
    }
}

// - - - - - - - - - - - - - - - - snip - - - - - - - - - - - - - - - -

// Users can now access the error kind for inspection:
assert_eq!(
    parse_u64("").unwrap_err().error_kind(),
    ErrorKind::EmptyData,
);
assert_eq!(
    parse_u64("abc").unwrap_err().error_kind(),
    ErrorKind::InvalidData,
);
```

This is just basic usage, there are lots of useful patterns provided by this crate.

See the [full documentation](https://docs.rs/error-kind) for more information.

## Examples

Click the following collapsed sections to explore some simple examples.

<details>
<summary><strong>Use features to enable/disable diagnostics.</strong></summary>

You can conditionally include diagnostics depending on the envelope you use.

Because of this, you can trivially enable/disable diagnostics using features.

```rust
use error_kind::{TrivialError};

#[derive(Copy, Clone, Debug, error_kind::ErrorKind, Eq, PartialEq)]
pub enum ErrorKind {
    EmptyData,
    InvalidData,
    // ...
}

#[derive(Clone, Debug, error_kind::Error)]
pub struct Error {
    #[cfg(feature = "debug")]
    envelope: error_kind::envelopes::Diagnostic<ErrorKind>,

    #[cfg(not(feature = "debug"))]
    envelope: ErrorKind,
}
```

> **NOTE: You should be really aware of what it means to do this.**
>
> If you are a common dependency, this could be an issue because anyone setting `debug` could enable diagnostics for *every* usage of your crate.
>
> This may be desirable, our recommendation for this pattern is for library crates to **never enable `debug`**, and then binary crates get to explicitly enable this.
>
> But, if that doesn't feel safe, you can opt for something more explicit - like using *generics* (see the next example).
</details>

<details>
<summary><strong>Use generics to enable/disable diagnostics.</strong></summary>

Because errors implement a common interface, you can write functions to generically use different configurations of errors.

```rust
use error_kind::{ResultExt, TrivialError};

#[derive(Copy, Clone, Debug, error_kind::ErrorKind, Eq, PartialEq)]
pub enum ErrorKind {
    EmptyData,
    InvalidData,
    // ...
}

// Create error-generic functions:
mod generic {
    use super::*;

    pub fn parse_u64<E>(data: &str) -> Result<u64, E>
    where
        E: error_kind::Error<Kind = ErrorKind> + TrivialError,
    {
        if data.is_empty() {
            return Err(E::new(ErrorKind::EmptyData));
        }

        u64::from_str_radix(data, 10)
            .map_err(|_| E::new(ErrorKind::InvalidData))
            .with_context(|| format!("failed to parse: '{data}'"))
    }
}

// Provide a debug module:
pub mod debug {
    use super::*;

    #[derive(Clone, Debug, error_kind::Error)]
    pub struct Error {
        envelope: error_kind::envelopes::Diagnostic<ErrorKind>,
    }

    pub fn parse_u64(data: &str) -> Result<u64, Error> {
        generic::parse_u64(data)
    }
}

// Provide a release module (just for organizing purposes):
mod release {
    use super::*;

    #[derive(Clone, Debug, error_kind::Error)]
    pub struct Error {
        error_kind: ErrorKind,
    }

    pub fn parse_u64(data: &str) -> Result<u64, Error> {
        generic::parse_u64(data)
    }
}

// Then, users can enable diagnostics in certain code paths:
# fn main() {
assert_eq!(
    release::parse_u64("abc").unwrap_err().to_string(),
    "invalid data",
);
assert_eq!(
    debug::parse_u64("abc").unwrap_err().to_string(),
    concat!(
        "invalid data\n",
        "\n",
        "with context:\n",
        "╰─ failed to parse: 'abc'",
    ),
);
# }
```
</details>

<details>
<summary><strong>Use <code>ErrorDomain</code>s to compose error kinds.</strong></summary>

Multiple kinds of errors can occur down some code-paths.

You can compose them together by creating an [`ErrorDomain`].

```rust
# use std::path::Path;
use error_kind::{error, ErrorKind, ResultExt, TrivialError};

#[derive(Copy, Clone, Debug, ErrorKind, Eq, PartialEq)]
pub enum ParseErrorKind {
    InvalidData,
    // ...
}

#[derive(Copy, Clone, Debug, ErrorKind, Eq, PartialEq)]
pub enum ReadErrorKind {
    FileNotFound,
    PermissionDenied,
    // ...
}

// Simply compose all your error kinds in a flat list:
#[derive(Copy, Clone, Debug, error_kind::ErrorDomain, Eq, PartialEq)]
pub enum ErrorDomain {
    ParseError(ParseErrorKind),
    ReadError(ReadErrorKind),
    // ...
}

// And have a generic error type instead:
#[derive(Clone, Debug, error_kind::Error)]
#[error(domains(ErrorDomain))] // Register the domain.
pub struct Error<K: ErrorKind = ErrorDomain> {
    envelope: error_kind::envelopes::Diagnostic<K>,
}

// Specific functions can still explicitly limit their error kind:
fn parse_u64(data: &str) -> Result<u64, Error<ParseErrorKind>> {
    u64::from_str_radix(data, 10)
        .map_err(|_| Error::new(ParseErrorKind::InvalidData))
        .with_context(|| format!(r#"failed to parse: "{data}""#))
}
fn read_file(file: &Path) -> Result<String, Error<ReadErrorKind>> {
    # use std::borrow::Borrow;
    # match file.as_os_str().to_string_lossy().borrow() {
    #     "non-existent" => Err(Error::new(ReadErrorKind::FileNotFound)),
    #     "bad-content" => Ok(String::from("abc")),
    #     _ => todo!(),
    # }
    // ...
}

// Your functions that compose the two can use a domain:
#[error("while reading file: {file:?}")]
fn general_function(file: &Path) -> Result<u64, Error> {
    // Look, we can use the try-operator!
    let data = read_file(file)?;
    let value = parse_u64(&data)?;
    Ok(value)
}

// Your error kinds are now properly namespaced:
assert_eq!(
    general_function(Path::new("non-existent")).unwrap_err().to_string(),
    concat!(
        r#"read error: file not found"#, '\n',
        '\n',
        r#"with context:"#, '\n',
        r#"╰─ while reading file: "non-existent""#,
    ),
);
assert_eq!(
    general_function(Path::new("bad-content")).unwrap_err().to_string(),
    concat!(
        r#"parse error: invalid data"#, '\n',
        '\n',
        r#"with context:"#, '\n',
        r#"├─ failed to parse: "abc""#, '\n',
        r#"╰─ while reading file: "bad-content""#,
    ),
);
```

You can create multiple domains, and they can automatically compose into other superset domains.

See the [`ErrorDomain`] documentation for more information.
</details>


<details>
<summary><strong>Alternate display formats show file & line numbers.</strong></summary>

Normal formatting doesn't print file and line numbers, because that may confuse end-users. However, it can still be printed by using the alternate formatting (`{error:#}`).

*This depends on using envelopes that can capture this information.*

```rust
use error_kind::{ResultExt, TrivialError};

#[derive(Copy, Clone, Debug, error_kind::ErrorKind, Eq, PartialEq)]
pub enum ErrorKind {
    EmptyData,
    InvalidData,
    // ...
}

#[derive(Clone, Debug, error_kind::Error)]
pub struct Error {
    // Use an envelope that can capture file/line.
    envelope: error_kind::envelopes::Diagnostic<ErrorKind>,
}

// Example function using our error type:
fn parse_u64(data: &str) -> Result<u64, Error> {
    if data.is_empty() {
        return Err(Error::new(ErrorKind::EmptyData));
    }

    u64::from_str_radix(data, 10)
        .map_err(|_| Error::new(ErrorKind::InvalidData))
        .with_context(|| format!("failed to parse: '{data}'"))
}

// Some example error displays:
assert_eq!(
    format!("{:#}", parse_u64("").unwrap_err()),
    concat!(
        "empty data\n",
        "  at error-kind/src/README.md:23:20",
    ),
);
assert_eq!(
    format!("{:#}", parse_u64("abc").unwrap_err()),
    concat!(
        "invalid data\n",
        "  at error-kind/src/README.md:27:22\n",
        "\n",
        "with context:\n",
        "╰─ failed to parse: 'abc'\n",
        "   at error-kind/src/README.md:28:10",
    ),
);
```

</details>

<details>
<summary><strong>Use helper macros to reduce boilerplate.</strong></summary>

Aside from the aforementioned derive macros, there are a few other helpful macros.

**[`#[error(...)]`](`error`) allows you to automatically add context on a function.**

The context will only be constructed on an error, and it will be attached on *any error*.

Context is a stack, so this pushes some new context onto the stack. And, like usual, this will be optimized-out if the error type doesn't collect it.

```rust
# use std::path::Path;
# #[derive(Clone, Copy, Debug, error_kind::ErrorKind)]
# enum MyErrorKind { Variant }
# #[derive(Clone, Copy, Debug, error_kind::Error)]
# struct MyError(MyErrorKind);
# fn read_file(file: &Path) -> Result<String, MyError> { todo!() }
use error_kind::error;

// On error, add the context "while attempting to read '...'".
#[error("while attempting to read '{file:?}'")]
fn process_file(file: &Path) -> Result<String, MyError> {
    let contents = read_file(file)?; // Some other helper function.
    # todo!("{contents}");
    // ...
}
```

Semantically, this is equivalent to rewriting the function like so:

```rust
# use std::path::Path;
# #[derive(Clone, Copy, Debug, error_kind::ErrorKind)]
# enum MyErrorKind { Variant }
# #[derive(Clone, Copy, Debug, error_kind::Error)]
# struct MyError(MyErrorKind);
# fn read_file(file: &Path) -> Result<String, MyError> { todo!() }
use error_kind::error;

fn process_file(file: &Path) -> Result<String, MyError> {
    use error_kind::ResultExt;
    fn __process_file(file: &Path) -> Result<String, MyError> {
        // ... Original function body here ...
        # todo!()
    };
    __process_file(file)
        .with_context(|| format!("while attempting to read '{file:?}'"))
}
```

**[`Err!(...)`](`Err!`) can be used to conditionally compile-out `alloc` functionality.**

Aside from context information, errors can have an attached description:

```rust
# use std::path::Path;
# #[derive(Clone, Copy, Debug, error_kind::ErrorKind)]
# enum MyErrorKind { EmptyData, UnexpectedZero }
# #[derive(Clone, Copy, Debug, error_kind::Error)]
# struct MyError(MyErrorKind);
# fn read_file(file: &Path) -> Result<String, MyError> { todo!() }
use error_kind::{error, TrivialError};

const VERSION: &str = "0.2.0";

fn process_data(data: &str) -> Result<u64, MyError> {
    match data {
        "" => return Err(MyError::with_description(
            MyErrorKind::EmptyData,
            format!("you aren't allowed to provide empty data after version 0.1.0 of this crate (current version = {VERSION})"),
        )),
        "0" => return Err(MyError::new(MyErrorKind::UnexpectedZero)),
        _ => // ... actually process the data ...
        # todo!(),
    }
}
```

There are two issues here:

1. There's a lot of boilerplate here (`MyError`, `format!`, etc).
2. If your crate supports no-alloc, you now have a `format!` call you have to somehow remove.

Both of these issues can be solved with `Err!(...)` (~= `Err(`[`err!`]`(...))`):

```rust
# use std::path::Path;
# #[derive(Clone, Copy, Debug, error_kind::ErrorKind)]
# enum MyErrorKind { EmptyData, UnexpectedZero }
# #[derive(Clone, Copy, Debug, error_kind::Error)]
# struct MyError(MyErrorKind);
# fn read_file(file: &Path) -> Result<String, MyError> { todo!() }
use error_kind::Err;

const VERSION: &str = "0.2.0";

// `Err!(...)` uses type inference to expand to the expected error type.
//
// It's the same as (depending on datas):
// - `Err(_::new(kind))` *or...*
// - `Err(_::with_description(kind, description))`
fn process_data(data: &str) -> Result<u64, MyError> {
    match data {
        "" => return Err!(
            MyErrorKind::EmptyData,
            "you aren't allowed to provide empty data after version 0.1.0 of this crate (current version = {VERSION})",
        ),
        "0" => return Err!(MyErrorKind::UnexpectedZero),
        _ => // ... actually process the data ...
        # todo!(),
    }
}
```

If you don't have the `alloc` feature enabled for this crate, the description format will be checked, but the expanded code will **not** contain a `format!` call.

This allows no-alloc crates to write dynamic error descriptions which they can only conditionally enable on platforms that actually support them.
</details>

## When to Use

You should use `error-kind` when you can accept a separation between the [`Error`] and [`ErrorKind`] types.

As demonstrated, this separation is valuable because it grants you flexibility in how you format your errors depending on configuration. It also allows us to provide trait interfaces to let surrounding code stay marked-up with diagnostics information.

If you are creating a binary, it's recommended to use an error-erasing crate like [`anyhow`](https://crates.io/crates/anyhow).

If you want error and error kind to be the same type, you should use [`thiserror`](https://crates.io/crates/thiserror).

If your error type is simple (or you don't need diagnostics), consider implementing your errors manually.

# Crate Details

## Core Types

This crate is intended to be used by defining types in your own crate, and then implementing the following traits as needed:

| **Trait**       | **Purpose**                                                       |
|-----------------|-------------------------------------------------------------------|
| [`Error`]       | Denotes the type that wraps an [`ErrorKind`].                     |
| [`ErrorKind`]   | Denotes an enum for categorizing semantically-related errors.     |
| [`ErrorDomain`] | Denotes a composition of [`ErrorKind`]s (multiple failure kinds). |

The `Error` type has a supertrait of `core::error::Error`, so it should be compatible with other error handling systems as well.

**All of these error traits support derive macros functionality!**

When defining your error type, you can optionally wrap it in an [`ErrorEnvelope`] to collect additional information.

| **Envelope**   | **Collects**                                                                        |
|----------------|-------------------------------------------------------------------------------------|
| *No Envelope*  | No additional information.                                                          |
| [`Described`]  | The error description stated at the failure-site.                                   |
| [`Diagnostic`] | As much information as possible; backtrace, context, description, source locations. |
| [`Located`]    | The source location where the failure occurred.                                     |

The absence or presence of a wrapping envelope does **not** alter which traits the [`Error`] macro implements.

The only differences are:

- The size of the type that contains the error.
- The runtime cost of the type (e.g. diagnostic envelopes will allocate).
- The information that can be displayed when printing the error.

We try to keep even the traits implemented by an envelope identical, but this may not always be possible.

There are also some additional macros to help make using the system easier.

| **Macro**           | **Kind**   | **Purpose**                                                                                     |
|---------------------|------------|-------------------------------------------------------------------------------------------------|
| [`Err!`] / [`err!`] | Functional | Easily construct an error from an [`ErrorKind`], and accepts optional description information.  |
| [`error`]           | Attribute  | Automatically append error context information when bubbling an error up the stack.             |

The `#[error(...)]` attribute is attached to functions, and automatically appends more error diagnostics to errors propagating up the stack (from the attributed function or deeper).

[`Described`]: crate::envelopes::Described
[`Diagnostic`]: crate::envelopes::Diagnostic
[`ErrorEnvelope`]: crate::envelopes::ErrorEnvelope
[`Located`]: crate::envelopes::Located
