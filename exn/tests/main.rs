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
    assert_eq!(children.len(), 2);
    assert_eq!(children[0].error().to_string(), "source");
    assert_eq!(children[1].error().to_string(), "child");
}

#[test]
fn iterator_raise_with_parent_source() {
    let err = [Error("first"), Error("second")]
        .into_iter()
        .raise(ErrorWithSource("parent", Error("source")));
    let children = err.frame().children();
    assert_eq!(children.len(), 3);
    assert_eq!(children[0].error().to_string(), "source");
    assert_eq!(children[1].error().to_string(), "first");
    assert_eq!(children[2].error().to_string(), "second");
}

#[test]
fn frame_iter_pre_order_dfs() {
    fn assert_fused_clone<I: core::iter::FusedIterator + Clone>(_: &I) {}

    fn messages(frame: &exn::Frame) -> Vec<String> {
        frame
            .iter()
            .map(|frame| frame.error().to_string())
            .collect()
    }

    let root = Error("root").raise();
    let mut frames = root.frame().iter();
    assert!(core::ptr::eq(frames.next().unwrap(), root.frame()));
    assert!(frames.next().is_none());
    assert!(frames.next().is_none());

    let linear = common::new_linear_error().raise(Error("topmost"));
    assert_eq!(
        messages(linear.frame()),
        ["topmost", "E5", "E4", "E3", "E2", "E1"]
    );

    let tree = common::new_tree_error().raise(Error("topmost"));
    let expected = [
        "topmost", "E6", "E5", "E3", "E1", "E10", "E9", "E12", "E11", "E4", "E2", "E8", "E7",
    ];
    assert_eq!(messages(tree.frame()), expected);

    let mut frames: exn::FrameIter<'_> = tree.frame().iter();
    assert_fused_clone(&frames);
    assert_eq!(frames.nth(2).unwrap().error().to_string(), "E5");
    let cloned = frames.clone();
    for remaining in [frames, cloned] {
        let messages: Vec<_> = remaining.map(|frame| frame.error().to_string()).collect();
        assert_eq!(messages, &expected[3..]);
    }

    let child = &tree.frame().children()[0].children()[0];
    assert_eq!(
        messages(child),
        ["E5", "E3", "E1", "E10", "E9", "E12", "E11"]
    );
}
