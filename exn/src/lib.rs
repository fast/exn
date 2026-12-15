// Copyright 2025 FastLabs Developers
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! A context-aware concrete Error type built on `core::error::Error`.
//!
//! # Examples
//!
//! ```
//! use exn::Result;
//! use exn::ResultExt;
//! use exn::bail;
//!
//! // It's recommended to define errors as structs. Exn will maintain the error tree automatically.
//! #[derive(Debug)]
//! struct LogicError(String);
//!
//! impl core::fmt::Display for LogicError {
//!     fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
//!         write!(f, "logic error: {}", self.0)
//!     }
//! }
//!
//! impl core::error::Error for LogicError {}
//!
//! fn do_logic() -> Result<(), LogicError> {
//!     bail!(LogicError("0 == 1".to_string()));
//! }
//!
//! // Errors can be enum but notably don't need to chain source error.
//! #[derive(Debug)]
//! enum AppError {
//!     Fatal { consequences: &'static str },
//!     Trivial,
//! }
//!
//! impl core::fmt::Display for AppError {
//!     fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
//!         match self {
//!             AppError::Fatal { consequences } => write!(f, "fatal error: {consequences}"),
//!             AppError::Trivial => write!(f, "trivial error"),
//!         }
//!     }
//! }
//!
//! impl core::error::Error for AppError {}
//!
//! fn main() {
//!     if let Err(err) = do_logic().or_raise(|| AppError::Fatal {
//!         consequences: "math no longer works",
//!     }) {
//!         eprintln!("{err:?}");
//!     }
//! }
//! ```
//!
//! The above program will print an error message like:
//!
//! ```text
//! fatal error: math no longer works, at exn/src/lib.rs:44:16
//! `-- logic error: 0 == 1, at exn/src/lib.rs:40:5
//! ```
//!
//! # Typed and erased boundaries
//!
//! Prefer [`Result`] with a concrete root error type inside modules and in domain APIs. Use a bare
//! [`Exn`] when a boundary, such as a callback or delegate, cannot name one concrete root error
//! type. Concrete errors and typed exceptions convert into a bare `Exn` through `From` and `?`.
//! Converting a typed exception preserves its frame tree and runtime error types without another
//! allocation. Add a typed parent with [`ResultExt::or_raise`] when the surrounding component
//! incorporates the failure into its own API. If the root error has the expected type,
//! [`Exn::downcast`] recovers the typed `Exn<E>` from a bare `Exn` without reallocating.
//!
//! ```
//! use core::fmt;
//! use std::io;
//!
//! use exn::ErrorExt;
//! use exn::Exn;
//! use exn::ResultExt;
//!
//! fn read_config() -> exn::Result<(), io::Error> {
//!     Err(io::Error::other("cannot read config").raise())
//! }
//!
//! fn callback() -> Result<(), Exn> {
//!     read_config()?;
//!     Ok(())
//! }
//!
//! fn run_callback(callback: impl FnOnce() -> Result<(), Exn>) -> exn::Result<(), fmt::Error> {
//!     callback().or_raise(|| fmt::Error)
//! }
//!
//! let error = run_callback(callback).unwrap_err();
//! assert!(
//!     error.frame().children()[0]
//!         .error()
//!         .downcast_ref::<io::Error>()
//!         .is_some()
//! );
//! ```
//!
//! A bare `Exn` also lets failures with different concrete root types share a collection.
//! [`IteratorExt::raise`] can then aggregate them beneath one typed parent.

#![cfg_attr(docsrs, feature(doc_cfg))]
#![deny(missing_docs)]
#![no_std]

extern crate alloc;

mod debug;
mod display;
mod ext;
mod impls;
mod iterator;
mod macros;
mod option;
mod result;

pub use self::ext::ErrorExt;
pub use self::ext::Ok;
pub use self::impls::Exn;
pub use self::impls::Frame;
pub use self::impls::FrameIter;
pub use self::iterator::IteratorExt;
pub use self::option::OptionExt;
pub use self::result::Result;
pub use self::result::ResultExt;
