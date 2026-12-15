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

use alloc::boxed::Box;
use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;
use core::error::Error;
use core::fmt;
use core::iter::FusedIterator;
use core::marker::PhantomData;
use core::ops::Deref;
use core::panic::Location;

use crate::iterator::IteratorExt;

/// An exception type that can hold an error tree and additional context.
///
/// `E` identifies the root error type but is not stored inline, so it may be unsized. Operations
/// that construct a new root error, such as [`Exn::new`] and [`Exn::raise`], still accept their new
/// error by value and therefore require that type to be sized.
///
/// Without an explicit `E`, `Exn` erases the compile-time root error type. This is useful at
/// boundaries such as callbacks that need one error type for implementations with different
/// concrete root errors. Both errors and typed exceptions convert into a bare `Exn`, allowing `?`
/// to perform the erasure. Converting a typed exception preserves its tree and the runtime types
/// stored in its frames.
pub struct Exn<E: Error + Send + Sync + 'static + ?Sized = dyn Error + Send + Sync + 'static> {
    // trade one more indirection for less stack size
    frame: Box<Frame>,
    phantom: PhantomData<E>,
}

impl<E: Error + Send + Sync + 'static> From<E> for Exn<E> {
    #[track_caller]
    fn from(error: E) -> Self {
        Exn::new(error)
    }
}

impl<E: Error + Send + Sync + 'static> From<E> for Exn {
    #[track_caller]
    fn from(error: E) -> Self {
        let exn = Exn::new(error);
        Exn {
            frame: exn.frame,
            phantom: PhantomData,
        }
    }
}

// Keep `E` sized so this stays disjoint from the standard identity conversion for a bare `Exn`.
impl<E: Error + Send + Sync + 'static> From<Exn<E>> for Exn {
    fn from(exn: Exn<E>) -> Self {
        Exn {
            frame: exn.frame,
            phantom: PhantomData,
        }
    }
}

impl<E: Error + Send + Sync + 'static> Exn<E> {
    /// Creates a new exception with the given error.
    ///
    /// This will automatically walk the [source chain of the error] and add them as children
    /// frames.
    ///
    /// See also [`ErrorExt::raise`](crate::ErrorExt::raise) for a fluent way to convert an error
    /// into an `Exn` instance.
    ///
    /// Note that **sources of `error` are degenerated to their string representation** and all type
    /// information is erased.
    ///
    /// [source chain of the error]: Error::source
    #[track_caller]
    pub fn new(error: E) -> Self {
        struct SourceError(String);

        impl fmt::Debug for SourceError {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::Debug::fmt(&self.0, f)
            }
        }

        impl fmt::Display for SourceError {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::Display::fmt(&self.0, f)
            }
        }

        impl Error for SourceError {}

        fn walk(error: &dyn Error, location: &'static Location<'static>) -> Children {
            if let Some(source) = error.source() {
                Children::Single(Box::new(Frame {
                    error: Box::new(SourceError(source.to_string())),
                    location,
                    children: walk(source, location),
                }))
            } else {
                Children::Empty
            }
        }

        let location = Location::caller();
        let children = walk(&error, location);
        let frame = Frame {
            error: Box::new(error),
            location,
            children,
        };

        Self {
            frame: Box::new(frame),
            phantom: PhantomData,
        }
    }
}

impl<E: Error + Send + Sync + 'static + ?Sized> Exn<E> {
    /// Raises a new exception; this makes the current exception a child of the new one.
    #[track_caller]
    pub fn raise<T: Error + Send + Sync + 'static>(self, err: T) -> Exn<T> {
        let mut new_exn = Exn::new(err);
        new_exn.frame.children.push(self.frame, (0, Some(0)));
        new_exn
    }

    /// Returns the underlying exception frame.
    pub fn frame(&self) -> &Frame {
        &self.frame
    }
}

impl Exn {
    /// Attempts to recover the concrete root error type `E`.
    ///
    /// Returns `Ok(Exn<E>)` without allocating if the root frame holds an error of type `E`,
    /// preserving the full exception tree. Returns `Err(self)` unchanged otherwise.
    ///
    /// Only the root frame is checked; this does not search child frames.
    pub fn downcast<E: Error + Send + Sync + 'static>(self) -> core::result::Result<Exn<E>, Self> {
        if self.frame.error().is::<E>() {
            Ok(Exn {
                frame: self.frame,
                phantom: PhantomData,
            })
        } else {
            Err(self)
        }
    }
}

impl<I: Iterator> IteratorExt for I {
    #[track_caller]
    fn raise<P>(self, parent: P) -> Exn<P>
    where
        P: Error + Send + Sync + 'static,
        I::Item: Into<Exn>,
    {
        let mut new_exn = Exn::new(parent);
        let mut iter = self;
        while let Some(item) = iter.next() {
            let child: Exn = item.into();
            new_exn.frame.children.push(child.frame, iter.size_hint());
        }
        new_exn
    }
}

impl<E> Deref for Exn<E>
where
    E: Error + Send + Sync + 'static,
{
    type Target = E;

    fn deref(&self) -> &Self::Target {
        self.frame
            .error()
            .downcast_ref()
            .expect("error type must match")
    }
}

impl Deref for Exn {
    type Target = dyn Error + Send + Sync + 'static;

    fn deref(&self) -> &Self::Target {
        self.frame.error()
    }
}

/// A borrowed view of a node in the exception tree, with its error value, creation location,
/// and zero or more child frames.
///
/// Because [`Error`] models a single linear chain, [`Error::source`] follows only the first
/// child. Use [`Frame::children`] for direct children or [`Frame::iter`] for the entire subtree.
pub struct Frame {
    /// The error that occurred at this frame.
    error: Box<dyn Error + Send + Sync + 'static>,
    /// The source code location where this exception frame was created.
    location: &'static Location<'static>,
    /// Child exception frames that provide additional context or source errors.
    children: Children,
}

enum Children {
    Empty,
    Single(Box<Frame>),
    Many(Vec<Frame>),
}

impl Children {
    fn as_slice(&self) -> &[Frame] {
        match self {
            Self::Empty => &[],
            Self::Single(child) => core::slice::from_ref(child),
            Self::Many(children) => children,
        }
    }

    fn push(&mut self, child: Box<Frame>, remaining: (usize, Option<usize>)) {
        match self {
            Self::Empty => *self = Self::Single(child),
            Self::Many(children) => children.push(*child),
            Self::Single(_) => {
                let Self::Single(first) = core::mem::replace(self, Self::Empty) else {
                    unreachable!()
                };
                let mut children = match remaining {
                    (0, Some(0)) => Vec::with_capacity(2),
                    (0, _) => Vec::new(),
                    (lower, _) => Vec::with_capacity(lower.saturating_add(2)),
                };
                children.push(*first);
                children.push(*child);
                *self = Self::Many(children);
            }
        }
    }
}

impl Frame {
    /// Returns the error that occurred at this frame.
    pub fn error(&self) -> &(dyn Error + Send + Sync + 'static) {
        &*self.error
    }

    /// Returns the source code location where this exception frame was created.
    pub fn location(&self) -> &'static Location<'static> {
        self.location
    }

    /// Returns a slice of the children of the exception.
    pub fn children(&self) -> &[Frame] {
        self.children.as_slice()
    }

    /// Returns an iterator over this frame and its descendants in pre-order depth-first order.
    ///
    /// Frames appear in the same order as in [`Debug`](fmt::Debug) output. Traversing a linear
    /// chain requires no heap allocation. Use [`Iterator::find_map`] to extract the first matching
    /// error or [`Iterator::filter_map`] to extract all matches.
    ///
    /// ```
    /// use std::num::ParseIntError;
    ///
    /// use exn::ErrorExt;
    ///
    /// let err = "abc".parse::<u32>().unwrap_err().raise();
    /// let cause = err
    ///     .frame()
    ///     .iter()
    ///     .find_map(|frame| frame.error().downcast_ref::<ParseIntError>());
    /// assert!(cause.is_some());
    /// ```
    pub fn iter(&self) -> FrameIter<'_> {
        FrameIter {
            next: Some(self),
            stack: Vec::new(),
        }
    }
}

/// An iterator over a [`Frame`] and its descendants in pre-order depth-first order.
///
/// Created by [`Frame::iter`].
#[derive(Clone)]
pub struct FrameIter<'a> {
    next: Option<&'a Frame>,
    stack: Vec<&'a Frame>,
}

impl<'a> Iterator for FrameIter<'a> {
    type Item = &'a Frame;

    fn next(&mut self) -> Option<Self::Item> {
        let current = self.next.take()?;
        match current.children() {
            [] => self.next = self.stack.pop(),
            [only] => self.next = Some(only),
            [first, rest @ ..] => {
                self.stack.extend(rest.iter().rev());
                self.next = Some(first);
            }
        }
        Some(current)
    }
}

impl FusedIterator for FrameIter<'_> {}

/// [`Error::source`] returns only the first child frame (`self.children().first()`).
/// Use [`Frame::children`] to traverse all children of a multi-child frame.
impl Error for Frame {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.children()
            .first()
            .map(|child| child as &(dyn Error + 'static))
    }
}

impl<E: Error + Send + Sync + 'static + ?Sized> From<Exn<E>> for Box<dyn Error + 'static> {
    fn from(exn: Exn<E>) -> Self {
        exn.frame
    }
}

impl<E: Error + Send + Sync + 'static + ?Sized> From<Exn<E>> for Box<dyn Error + Send + 'static> {
    fn from(exn: Exn<E>) -> Self {
        exn.frame
    }
}

impl<E: Error + Send + Sync + 'static + ?Sized> From<Exn<E>>
    for Box<dyn Error + Send + Sync + 'static>
{
    fn from(exn: Exn<E>) -> Self {
        exn.frame
    }
}
