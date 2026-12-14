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

use exn::ErrorExt;
use exn::IteratorExt;
use exn::OptionExt;
use exn::ResultExt;

mod common;
use common::Error;
use common::ErrorWithSource;

#[test]
fn linear_error() {
    let e = common::new_linear_error().raise(Error("topmost"));
    assert_eq!(e.to_string(), "topmost");
    insta::assert_debug_snapshot!(e);
}

#[test]
fn tree_then_linear_error() {
    let t1 = common::new_linear_error().raise(Error("T1"));
    let t2 = Error("T2").raise();
    let e = [t1, t2].into_iter().raise(Error("topmost"));
    assert_eq!(e.to_string(), "topmost");
    insta::assert_debug_snapshot!(e);
}

#[test]
fn tree_error() {
    let e = common::new_tree_error().raise(Error("topmost"));
    assert_eq!(e.to_string(), "topmost");
    insta::assert_debug_snapshot!(e);
}

#[test]
fn new_with_source() {
    let e = exn::Exn::new(ErrorWithSource("top", Error("source")));
    insta::assert_debug_snapshot!(e);
}

#[test]
fn result_ext() {
    let result: Result<(), Error> = Err(Error("An error"));
    let result = result.or_raise(|| Error("Another error"));
    insta::assert_debug_snapshot!(result.unwrap_err());
}

#[test]
fn option_ext() {
    let result: Option<()> = None;
    let result = result.ok_or_raise(|| Error("An error"));
    insta::assert_debug_snapshot!(result.unwrap_err());
}

#[test]
fn from_error() {
    fn foo() -> exn::Result<(), Error> {
        Err(Error("An error"))?;
        Ok(())
    }

    let result = foo();
    insta::assert_debug_snapshot!(result.unwrap_err());
}

#[test]
fn bail() {
    fn foo() -> exn::Result<(), Error> {
        exn::bail!(Error("An error"));
    }

    let result = foo();
    insta::assert_debug_snapshot!(result.unwrap_err());
}

#[test]
fn ensure_ok() {
    fn foo() -> exn::Result<(), Error> {
        exn::ensure!(true, Error("An error"));
        Ok(())
    }

    foo().unwrap();
}

#[test]
fn ensure_fail() {
    fn foo() -> exn::Result<(), Error> {
        exn::ensure!(false, Error("An error"));
        Ok(())
    }

    let result = foo();
    insta::assert_debug_snapshot!(result.unwrap_err());
}

#[test]
fn std_error_roundtrip() {
    let err = exn::Exn::new(Error("An error"));
    let err = Box::<dyn std::error::Error>::from(err);
    assert!(err.downcast_ref::<exn::Frame>().is_some());
}

#[test]
fn iterator_ext() {
    let err = [Error("first"), Error("second")]
        .into_iter()
        .raise(Error("parent"));
    let children = err.frame().children();

    assert_eq!(children.len(), 2);
    assert_eq!(children[0].error().to_string(), "first");
    assert_eq!(children[1].error().to_string(), "second");

    let err = core::iter::empty::<Error>().raise(Error("parent"));
    assert!(err.frame().children().is_empty());

    let err = [Error("only")].into_iter().raise(Error("parent"));
    let children = err.frame().children();
    assert_eq!(children.len(), 1);
    assert_eq!(children[0].error().to_string(), "only");
    assert_eq!(children[0].location().file(), file!());
    assert_eq!(children[0].location(), err.frame().location());
}

#[test]
fn raise_with_parent_source() {
    let err = Error("child")
        .raise()
        .raise(ErrorWithSource("parent", Error("source")));
    let children = err.frame().children();
    assert_eq!(children.len(), 1);
    assert_eq!(children[0].error().to_string(), "child");
    assert_native_source(err.frame());
}

#[test]
fn iterator_raise_with_parent_source() {
    let err = [Error("first"), Error("second")]
        .into_iter()
        .raise(ErrorWithSource("parent", Error("source")));
    let children = err.frame().children();
    assert_eq!(children.len(), 2);
    assert_eq!(children[0].error().to_string(), "first");
    assert_eq!(children[1].error().to_string(), "second");
    assert_native_source(err.frame());
}

fn assert_native_source(frame: &exn::Frame) {
    for source in [frame.error().source(), std::error::Error::source(frame)] {
        assert_eq!(
            source
                .and_then(|err| err.downcast_ref::<Error>())
                .map(|err| err.0),
            Some("source")
        );
    }
}

#[test]
fn native_source_through_wrapper() {
    let leaf = exn::Exn::new(ErrorWithSource("leaf", Error("source")));
    assert!(leaf.frame().children().is_empty());
    assert_native_source(leaf.frame());

    let err = leaf.raise(Error("wrapper"));
    let leaf = std::error::Error::source(err.frame())
        .unwrap()
        .downcast_ref::<exn::Frame>()
        .unwrap();
    assert_native_source(leaf);
    assert_eq!(
        format!("{err:?}"),
        format!(
            "wrapper, at {}\n|-- leaf, at {}\n`-- source",
            err.frame().location(),
            leaf.location()
        )
    );
}

#[derive(Debug)]
struct Top(Box<dyn std::error::Error + Send + Sync>);

impl std::fmt::Display for Top {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("top")
    }
}

impl std::error::Error for Top {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.0.as_ref())
    }
}

#[test]
fn native_source_chain() {
    let err = exn::Exn::new(Top(Box::new(ErrorWithSource("mid", Error("leaf")))));
    let mid = std::error::Error::source(err.frame()).unwrap();
    assert_eq!(mid.downcast_ref::<ErrorWithSource>().unwrap().0, "mid");
    let leaf = mid.source().unwrap();
    assert_eq!(leaf.downcast_ref::<Error>().unwrap().0, "leaf");
    assert_eq!(
        format!("{err:?}"),
        format!("top, at {}\n|-- mid\n`-- leaf", err.frame().location())
    );
}

#[test]
fn native_source_precedes_explicit_child() {
    let err = Error("child")
        .raise()
        .raise(ErrorWithSource("parent", Error("source")));
    assert_eq!(
        format!("{err:?}"),
        format!(
            "parent, at {}\n|-- source\n`-- child, at {}",
            err.frame().location(),
            err.frame().children()[0].location()
        )
    );
}

#[test]
fn nested_frame_source_preserves_branches() {
    let first = Error("first").raise();
    let second = Error("second").raise();
    let inner = [first, second].into_iter().raise(Error("inner"));
    let frame = inner.frame();
    let expected = format!(
        "`-- inner, at {}\n    |-- first, at {}\n    `-- second, at {}",
        frame.location(),
        frame.children()[0].location(),
        frame.children()[1].location()
    );
    let err = exn::Exn::new(Top(inner.into()));
    assert_eq!(
        format!("{err:?}"),
        format!("top, at {}\n{expected}", err.frame().location())
    );
}
