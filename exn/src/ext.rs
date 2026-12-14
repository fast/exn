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

use core::error::Error;

use crate::Exn;
use crate::Result;

/// Equivalent to `Ok::<_, Exn<E>>(value)`.
///
/// Use `exn::Ok(value)` when another branch determines `E`, or specify it explicitly with
/// `exn::Ok::<_, MyError>(value)`. Writing `exn::Result::Ok(value)` alone cannot determine
/// `E` because the success value only constrains `T`.
///
/// ```console
/// error[E0282]: type annotations needed for `core::result::Result<i32, E>`
///   --> src/main.rs:11:13
///    |
/// 11 |     let _ = exn::Result::Ok(1);
///    |         -   ^^^^^^^^^^^^^^^ cannot infer type for type parameter `E` declared on the enum `Result`
///    |         |
///    |         consider giving this pattern the explicit type `core::result::Result<i32, E>`, where the type parameter `E` is specified
/// ```
///
/// # Type inference with `?` and [`or_raise`](crate::ResultExt::or_raise)
///
/// Both `Exn<E>` and bare `Exn` implement `From<E>`, and bare `Exn` also implements
/// `From<Exn<E>>`. When a closure or `async` block propagates errors with `?` and its result
/// goes straight into `.or_raise(...)`, Rust cannot infer whether the error type of
/// `exn::Ok(value)` should be a typed `Exn<E>` or a type-erased `Exn` from the parent alone.
///
/// For a single error type, use `exn::Ok::<_, MyError>(value)`. To erase errors converted by
/// `?`, including heterogeneous errors, use `Ok::<_, Exn>(value)` or annotate the closure
/// with `-> core::result::Result<_, Exn>`.
///
/// ```
/// use std::io;
///
/// use exn::Exn;
/// use exn::ResultExt;
///
/// let read = || {
///     let text = io::read_to_string(&b"8080"[..])?;
///     exn::Ok::<_, io::Error>(text)
/// };
/// let text = read().or_raise(|| io::Error::other("failed to read port"));
///
/// let parse = || {
///     let port = text?.parse::<u16>()?;
///     Ok::<_, Exn>(port)
/// };
/// let port = parse().or_raise(|| io::Error::other("invalid configuration"));
/// assert_eq!(port.unwrap(), 8080);
/// ```
#[expect(non_snake_case)]
pub fn Ok<T, E: Error + Send + Sync + 'static + ?Sized>(value: T) -> Result<T, E> {
    Result::Ok(value)
}

/// An extension trait for error types to raise them as exceptions.
pub trait ErrorExt: Error + Send + Sync + 'static {
    /// Raises this error as a new exception.
    #[track_caller]
    fn raise(self) -> Exn<Self>
    where
        Self: Sized,
    {
        Exn::new(self)
    }
}

impl<T> ErrorExt for T where T: Error + Send + Sync + 'static {}
