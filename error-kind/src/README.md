# Overview

**Generate `Error` and `ErrorKind` types, with conditionally compiled diagnostics information!**

<div class="warning">

**Alpha Software:** This crate is currently in alpha. Until the crate enters beta, it has no stability promise and may contain breaking changes with every update.

</div>

## Usage

The most basic usage of `error-kind` is with a simple error/kind combo.

```rust
use error_kind::{ResultExt, TrivialError, WithContext};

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
        .map_err_kind(|_| ErrorKind::InvalidData)
        .with_context(|| format!("failed to parse: '{data}'"))
}

// Some example error displays:
assert_eq!(
    parse_u64("").unwrap_err().to_string(),
    "error: empty data",
);
assert_eq!(
    parse_u64("abc").unwrap_err().to_string(),
    "error: invalid data",
);
```

If an error type doesn't capture provided diagnostics information (like the example above), **the compiler is free to optimize it away**.

You only need to change the error definition to capture the information.

```rust
# use error_kind::{WithContext, ResultExt, TrivialError};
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
// - - - - - snip - - - - - snip - - - - - snip - - - - - snip - - - - -

#[derive(Clone, Debug, error_kind::Error)]
pub struct Error {
    // To capture diagnostics, wrap the error kind in an envelope.
    //      ***This is the only thing we need to change!***
    envelope: Box<error_kind::envelope::Diagnostic<ErrorKind>>,
}

// - - - - - snip - - - - - snip - - - - - snip - - - - - snip - - - - -

// Now, the error displays differently (with no other changes!):
assert_eq!(
    parse_u64("").unwrap_err().to_string(),
    "error: empty data",
);
assert_eq!(
    parse_u64("abc").unwrap_err().to_string(),
    concat!(
        "error: invalid data\n",
        "\n",
        "context:\n",
        "╰─ failed to parse: 'abc'",
    ),
);
```

You can expose the underlying error kind for your users to inspect.

```rust
# use error_kind::{WithContext, ResultExt, TrivialError};
# #[derive(Copy, Clone, Debug, error_kind::ErrorKind, Eq, PartialEq)]
# pub enum ErrorKind { EmptyData, InvalidData }
# fn parse_u64(data: &str) -> Result<u64, Error> {
#     if data.is_empty() {
#         return Err(Error::new(ErrorKind::EmptyData));
#     }
#     u64::from_str_radix(data, 10)
#         .map_err_kind(|_| ErrorKind::InvalidData)
#         .with_context(|| format!("failed to parse: '{data}'"))
# }
# #[derive(Clone, Debug, error_kind::Error)]
# pub struct Error { envelope: Box<error_kind::envelope::Diagnostic<ErrorKind>> }
// - - - - - snip - - - - - snip - - - - - snip - - - - - snip - - - - -

impl Error {
    pub fn error_kind(&self) -> ErrorKind {
        self.envelope.error_kind()
    }
}

// - - - - - snip - - - - - snip - - - - - snip - - - - - snip - - - - -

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

This is just basic usage, see the [full documentation](https://docs.rs/error-kind) for more details.

## Examples

Click the following collapsed sections to explore some simple examples.

<details>
<summary><strong>Use configurations to enable/disable diagnostics.</strong></summary>
<hr>

The only thing you need to change to collect diagnostics is a single field type. Because of this, you can trivially enable/disable diagnostics using `#[cfg(...)]`.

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
    #[cfg(debug_assertions)]
    envelope: Box<error_kind::envelope::Diagnostic<ErrorKind>>,

    #[cfg(not(debug_assertions))]
    envelope: ErrorKind,
}
```

<br />
</details>

<details>
<summary><strong>Use <code>ErrorDomain</code>s to compose error kinds.</strong></summary>
<hr>

Multiple kinds of errors can occur down some code-paths.

You can compose them together by creating an [`ErrorDomain`](https://docs.rs/error-kind/latest/error_kind/trait.ErrorDomain.html).

```rust
# use std::path::Path;
use error_kind::{error, WithContext, ErrorKind, ResultExt, TrivialError};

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
    envelope: Box<error_kind::envelope::Diagnostic<K>>,
}

// Specific functions can still explicitly limit their error kind:
fn parse_u64(data: &str) -> Result<u64, Error<ParseErrorKind>> {
    u64::from_str_radix(data, 10)
        .map_err_kind(|_| ParseErrorKind::InvalidData)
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
        r#"error: read error: file not found"#, '\n',
        '\n',
        r#"context:"#, '\n',
        r#"╰─ while reading file: "non-existent""#,
    ),
);
assert_eq!(
    general_function(Path::new("bad-content")).unwrap_err().to_string(),
    concat!(
        r#"error: parse error: invalid data"#, '\n',
        '\n',
        r#"context:"#, '\n',
        r#"├─ failed to parse: "abc""#, '\n',
        r#"╰─ while reading file: "bad-content""#,
    ),
);
```

You can create multiple domains, and they can automatically compose into other superset domains.

See the [`ErrorDomain`](https://docs.rs/error-kind/latest/error_kind/trait.ErrorDomain.html) documentation for more information.
<br />
</details>

<details>
<summary><strong>Alternate display formats show file & line numbers.</strong></summary>
<hr>

Normal formatting doesn't print file and line numbers, because that may confuse end-users. However, it can still be printed by using the alternate formatting (`{error:#}`).

_This depends on using envelopes that can capture this information._

```rust
use error_kind::{ResultExt, TrivialError, WithContext};

#[derive(Copy, Clone, Debug, error_kind::ErrorKind, Eq, PartialEq)]
pub enum ErrorKind {
    EmptyData,
    InvalidData,
    // ...
}

#[derive(Clone, Debug, error_kind::Error)]
pub struct Error {
    // Use an envelope that can capture file/line.
    envelope: Box<error_kind::envelope::Diagnostic<ErrorKind>>,
}

// Example function using our error type:
fn parse_u64(data: &str) -> Result<u64, Error> {
    if data.is_empty() {
        return Err(Error::new(ErrorKind::EmptyData));
    }

    u64::from_str_radix(data, 10)
        .map_err_kind(|_| ErrorKind::InvalidData)
        .with_context(|| format!("failed to parse: '{data}'"))
}

// An example without additional context:
println!("{:#}", parse_u64("").unwrap_err());
//
// Prints:
// > error: empty data
// >   at your-crate/src/main.rs:23:20

// An example with additional context:
println!("{:#}", parse_u64("abc").unwrap_err());
//
// Prints:
// > invalid data
// >   at your-crate/src/main.rs:27:22
// >
// > with context:
// > ╰─ failed to parse: 'abc'
// >    at your-crate/src/main.rs:28:10
```

<br />
</details>

<details>
<summary><strong>Use helper macros to reduce boilerplate.</strong></summary>
<hr>

Aside from the aforementioned derive macros, there are a few other helpful macros.

**[`#[error(...)]`](https://docs.rs/error-kind/latest/error_kind/attr.error.html) allows you to automatically add context on a function.**

The context will only be constructed on an error, and it will be attached on _any error_ (even failed calls returning an error from a try-operator).

Exactly how (and if) context is collected depends on the envelope.

```rust
# use std::path::Path;
# #[derive(Clone, Copy, Debug, error_kind::ErrorKind)]
# enum MyErrorKind { Variant }
# #[derive(Clone, Debug, error_kind::Error)]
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
# #[derive(Clone, Debug, error_kind::Error)]
# struct MyError(MyErrorKind);
# fn read_file(file: &Path) -> Result<String, MyError> { todo!() }
fn process_file(file: &Path) -> Result<String, MyError> {
    ::error_kind::WithContext::with_context(
        (|| -> Result<String, MyError> {
            /* Original function body here. */
            # todo!()
        })(),
        || format!("while attempting to read '{file:?}'"),
    )
}
```

**[`Err!(...)`](https://docs.rs/error-kind/latest/error_kind/macro.Err.html) can be used to conditionally compile-out `alloc` functionality.**

Aside from context information, errors can have an attached description:

```rust
# use std::path::Path;
# #[derive(Clone, Copy, Debug, error_kind::ErrorKind)]
# enum MyErrorKind { EmptyData, UnexpectedZero }
# #[derive(Clone, Debug, error_kind::Error)]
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

The purpose of a description is to explain the error in greater detail, and give suggestions for how to fix it (if known).

However, there are two issues here:

1. There's a lot of boilerplate here (`MyError`, `format!`, etc).
2. If your crate supports no-alloc, you now have a `format!` call you have to somehow remove.

Both of these issues can be solved with `Err!(...)`:

```rust
# use std::path::Path;
# #[derive(Clone, Copy, Debug, error_kind::ErrorKind)]
# enum MyErrorKind { EmptyData, UnexpectedZero }
# #[derive(Clone, Debug, error_kind::Error)]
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

If you don't have the `alloc` feature enabled for this crate, the description format will be checked using `format_args!`, but the expanded code will **not** actually contain a `format!` call (no description will be provided).

This allows no-alloc crates to write dynamic error descriptions which they can only conditionally enable on platforms that actually support them.
<br />
</details>

## Features

| **Name** | **Description**                                                                |
| -------- | ------------------------------------------------------------------------------ |
| `alloc`  | Allows you to allocate diagnostic information, and wrap errors in `Arc`/`Box`. |
| `std`    | Allows capturing of a backtraces on error using `std::backtrace`.              |
| `macros` | Allows for use of all derive and attribute macros. _(enabled by default)_      |

## When to Use

You should use `error-kind` when you can accept a separation between the `Error` and `ErrorKind` types.

As demonstrated, this separation is valuable because it grants you flexibility in how you format your errors depending on configuration. It also allows us to provide trait interfaces to let surrounding code stay marked-up with diagnostics information.

If you are creating a binary, it's recommended to use an error-erasing crate like [`anyhow`](https://crates.io/crates/anyhow).

If you want error and error kind to be the same type, you should use [`thiserror`](https://crates.io/crates/thiserror).

If your error type is simple (or you don't need diagnostics), consider implementing your errors manually.

# Crate Details

## Traits

This crate is intended to be used by defining types in your own crate, and then implementing the following traits as needed:

| **Trait**       | **Purpose**                                                       |
| --------------- | ----------------------------------------------------------------- |
| [`Error`]       | Denotes the type that wraps an [`ErrorKind`].                     |
| [`ErrorKind`]   | Denotes an enum for categorizing semantically-related errors.     |
| [`ErrorDomain`] | Denotes a composition of [`ErrorKind`]s (multiple failure kinds). |

The `Error` trait has a supertrait of `core::error::Error`, so it should be compatible with other error handling systems as well.

**All of these error traits support derive macros functionality!**

## Envelopes

When defining your error type, you can optionally wrap it in an [`Envelope`] to collect additional information.

| **Envelope**   | **Collects**                                                                        |
| -------------- | ----------------------------------------------------------------------------------- |
| _No Envelope_  | No additional information.                                                          |
| [`Described`]  | The error description stated at the failure-site.                                   |
| [`Detailed`]   | The error description stated at the failure-site, and any context collected.        |
| [`Diagnostic`] | As much information as possible; backtrace, context, description, source locations. |
| [`Enveloped`]  | Only captures the error kind itself (for consistency of implementation).            |

Some things can differ depending on the envelope you use:

- The size of the type that contains the error.
- The runtime cost of the type (e.g. diagnostic envelope will allocate).
- The information that can be displayed when printing the error.
- The auto-traits (or other traits) your error type is able to implement.

## Macros

There are also some additional macros to help make using the system easier.

| **Macro**           | **Kind**   | **Purpose**                                                                                    |
| ------------------- | ---------- | ---------------------------------------------------------------------------------------------- |
| [`Err!`] / [`err!`] | Functional | Easily construct an error from an [`ErrorKind`], and accepts optional description information. |
| [`error`]           | Attribute  | Automatically append error context information when bubbling an error up the stack.            |

The `#[error(...)]` attribute is attached to functions, and automatically appends more error diagnostics to errors propagating up the stack (from the attributed function or deeper).

[`Described`]: crate::envelope::Described
[`Detailed`]: crate::envelope::Detailed
[`Diagnostic`]: crate::envelope::Diagnostic
[`Envelope`]: crate::envelope::Envelope
[`Enveloped`]: crate::envelope::Enveloped
