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

//! When and how to use bare `Exn` across a callback or trait boundary?
//!
//! - Accept `Result<T, Exn>` from callbacks, plugins, or trait hooks that cannot name a single
//!   concrete error type.
//! - Use `?` to erase errors from typed `exn::Result<_, E>` values or plain `core::error::Error`
//!   values. Erasing an `Exn<E>` requires no extra allocation.
//! - Above the boundary, attach a typed parent with `.or_raise(...)` or use `Exn::downcast` to
//!   recover a specific concrete root error without reallocating.

use exn::Exn;
use exn::Result;
use exn::ResultExt;
use parse_display::Display;

use crate::storage::StorageError;

fn main() {
    let restore = || -> std::result::Result<(), Exn> {
        storage::load_checkpoint()?;
        Ok(())
    };

    if let Err(err) = run_step("restore", restore) {
        eprintln!("{err:?}");
    }

    eprintln!();
    if let Err(err) = run_step("configure", || {
        config::read_config()?;
        Ok(())
    }) {
        eprintln!("{err:?}");
    }

    eprintln!();
    if let Err(err) = restore() {
        let typed = err
            .downcast::<StorageError>()
            .expect("expected StorageError");
        eprintln!("Recovered typed error: {typed:?}");
    }
}

#[derive(Debug, Display)]
struct RunnerError(String);
impl std::error::Error for RunnerError {}

fn run_step(
    name: &'static str,
    step: impl FnOnce() -> std::result::Result<(), Exn>,
) -> Result<(), RunnerError> {
    step().or_raise(|| RunnerError(format!("step `{name}` failed")))
}

mod storage {
    use std::io::Read;

    use super::*;

    #[derive(Debug, Display)]
    #[display("failed to read checkpoint header")]
    pub struct StorageError;
    impl std::error::Error for StorageError {}

    pub fn load_checkpoint() -> Result<(), StorageError> {
        let mut checkpoint = &b"EX"[..];
        let mut header = [0; 4];
        checkpoint.read_exact(&mut header).or_raise(|| StorageError)
    }
}

mod config {
    use std::io;

    pub fn read_config() -> io::Result<String> {
        io::read_to_string(&b"port=\xff"[..])
    }
}
