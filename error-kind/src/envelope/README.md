Envelopes an [`ErrorKind`] to collect optional diagnostic information.

- [`Described`] collects an error description.
- [`Detailed`] collects all possible diagnostics information.
- [`Diagnostic`] collects all possible diagnostics information, as well as source locations and a backtrace.
- [`Enveloped`] collects only the error kind.

These types **do not compose**, so you cannot `Described<Diagnostic<K>>`.

However, they're just convenient type aliases to [`ConfigurableEnvelope`] with certain [`Options`] set, so you can configure your own envelope if you'd like. Or, if you disagree with how errors are displayed, you can define your own envelope.

Using an envelope is optional, `ErrorKind` by itself just ignores all diagnostic information.

[`ErrorKind`]: crate::ErrorKind

## About Envelopes

The [`Envelope`] types exist to wrap an [`ErrorKind`], allowing it to collect additional information littered around the codebase during error propagation.

**This allows us to control how detailed our error message will be without changing other parts of the code!**

```rust
use error_kind::{error, Err, Error, ErrorKind};

#[derive(Copy, Clone, Debug, ErrorKind, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum MyErrorKind {
    SomeSimpleError,
}

#[derive(Clone, Debug, Error)]
pub struct MyError {
    // This error envelope contains a lot of information.
    // As such, we will wrap it in a `Box` (or `Arc`, or `Rc`).
    error: Box<error_kind::envelope::Diagnostic<MyErrorKind>>,
}

#[error("calling some_function with fail={fail}")]
fn some_function(fail: bool) -> Result<(), MyError> {
    if fail {
        return Err!(
            MyErrorKind::SomeSimpleError,
            "asked to fail explicitly",
        );
    }
    Ok(())
}

fn main() {
    let err = some_function(true).unwrap_err();
    println!("{err}");
}
```

Since the envelope is [`Diagnostic`], all the additional context is captured and presented!

```text
error: some simple error

description:
  asked to fail explicitly

context:
╰─ calling some_function with fail=true
```

The [`Diagnostic`] envelope even collects source lines and backtraces, which can be printed when formatting with the alternate error format (`"{error:#}"`).

**This system takes advantage of the heavy optimizations of the Rust compiler.**

If an envelope type *doesn't* capture some piece of debugging information, it will aggressively inline to suggest to the calling code that the data is not needed.

## Printing Locations and Backtraces

The default display format for any envelope provided by this crate work in the following way:

- `"{error}"` will print all collected *user-relevant* information.
  - **Will Print:** description, context, and error kind.
  - **Will Omit:** backtraces and source locations.
- `"{error:#}"` will print all collected information.
  - **Will Print:** Everything.
  - **Will Omit:** Nothing.

```rust
# fn some_function(_: bool) -> Result<(), &'static str> { Err("") }
fn main() {
    let err = some_function(true).unwrap_err();

    // Backtrace & locations printed (if captured)!
    println!("{err:#}");
}
```
