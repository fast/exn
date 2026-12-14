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

use alloc::string::String;
use core::error::Error;
use core::fmt;

use crate::Exn;
use crate::Frame;

impl<E: Error + Send + Sync + 'static + ?Sized> fmt::Debug for Exn<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.frame(), f)
    }
}

impl fmt::Debug for Frame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_exn(f, Node::Frame(self), 0, &mut String::new())
    }
}

enum Node<'a> {
    Frame(&'a Frame),
    Source(&'a (dyn Error + 'static)),
}

impl<'a> Node<'a> {
    fn from_source(source: &'a (dyn Error + 'static)) -> Self {
        match source.downcast_ref::<Frame>() {
            Some(frame) => Self::Frame(frame),
            None => Self::Source(source),
        }
    }

    fn children(&self) -> (Option<Self>, &'a [Frame]) {
        match *self {
            Self::Frame(frame) => (
                frame.error().source().map(Self::from_source),
                frame.children(),
            ),
            Self::Source(error) => (error.source().map(Self::from_source), &[]),
        }
    }

    fn child_count(&self) -> usize {
        let (source, frames) = self.children();
        usize::from(source.is_some()) + frames.len()
    }
}

fn write_exn(
    f: &mut fmt::Formatter<'_>,
    node: Node<'_>,
    level: usize,
    prefix: &mut String,
) -> fmt::Result {
    match node {
        Node::Frame(frame) => {
            let location = frame.location();
            write!(
                f,
                "{}, at {}:{}:{}",
                frame.error(),
                location.file(),
                location.line(),
                location.column()
            )?;
        }
        Node::Source(error) => write!(f, "{error}")?,
    }

    let (source_child, frame_children) = node.children();
    let children_len = usize::from(source_child.is_some()) + frame_children.len();
    let children = source_child
        .into_iter()
        .chain(frame_children.iter().map(Node::Frame));

    for (i, child) in children.enumerate() {
        let child_child_len = child.child_count();
        let is_linear = level == 0 && children_len == 1 && child_child_len == 1;

        if i != children_len - 1 || is_linear {
            write!(f, "\n{}|-- ", prefix)?;
        } else {
            write!(f, "\n{}`-- ", prefix)?;
        }

        if is_linear {
            write_exn(f, child, 0, prefix)?;
        } else if child_child_len == 0 {
            write_exn(f, child, level + 1, prefix)?;
        } else {
            let prev_len = prefix.len();
            prefix.push_str(if i < children_len - 1 { "|   " } else { "    " });
            let result = write_exn(f, child, level + 1, prefix);
            prefix.truncate(prev_len);
            result?;
        }
    }

    Ok(())
}
