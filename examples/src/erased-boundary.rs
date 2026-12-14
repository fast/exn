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

//! How to pass heterogeneous errors across a callback or trait boundary with bare `Exn`?
//!
//! Accept `Result<T, Exn>` at callbacks or plugin hooks that cannot name one concrete error
//! type. Implementations return typed `exn::Result<_, E>` or plain `Error` values and erase
//! them via `?` without extra allocation for typed exceptions; callers above the boundary
//! attach a typed parent with `.or_raise(...)` while preserving child trees and runtime types.

use exn::Exn;
use exn::Result;
use exn::ResultExt;
use parse_display::Display;

use crate::storage::StorageError;

fn main() {
    if let Err(err) = run_step("restore", || {
        storage::load_checkpoint()?;
        Ok(())
    }) {
        eprintln!("{err:?}");
        eprintln!(
            "StorageError preserved: {}",
            err.frame().children()[0].error().is::<StorageError>()
        );
    }

    if let Err(err) = run_step("configure", || {
        config::read_config()?;
        Ok(())
    }) {
        eprintln!("{err:?}");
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
