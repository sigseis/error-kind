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
