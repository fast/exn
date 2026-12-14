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

//! How to aggregate multiple failures into one error tree with `IteratorExt::raise`?
//!
//! Run all independent startup checks and report their failures together.
//!
//! - Erase each typed exception with `.into()` to collect different error types in a `Vec<Exn>`.
//! - Group the failures under one typed parent with `errors.into_iter().raise(StartupError)`.
//! - Inspect `frame().children()` to see each complete subtree with its original source locations.

use exn::Exn;
use exn::IteratorExt;
use exn::Result;
use exn::ResultExt;
use parse_display::Display;

fn main() -> Result<(), startup::StartupError> {
    startup::preflight()
}

mod startup {
    use super::*;

    #[derive(Debug, Display)]
    #[display("startup checks failed")]
    pub struct StartupError;
    impl std::error::Error for StartupError {}

    pub fn preflight() -> Result<(), StartupError> {
        let mut errors: Vec<Exn> = Vec::new();
        if let Err(err) = config::parse_port("eight") {
            errors.push(err.into());
        }
        if let Err(err) = storage::check_disk(64) {
            errors.push(err.into());
        }

        if errors.is_empty() {
            return Ok(());
        }
        Err(errors.into_iter().raise(StartupError))
    }
}

mod config {
    use super::*;

    #[derive(Debug, Display)]
    #[display("invalid port {0:?}")]
    pub struct ConfigError(String);
    impl std::error::Error for ConfigError {}

    pub fn parse_port(raw: &str) -> Result<u16, ConfigError> {
        raw.parse::<u16>().or_raise(|| ConfigError(raw.to_owned()))
    }
}

mod storage {
    use super::*;

    #[derive(Debug, Display)]
    #[display("need 128 MiB of free disk space, only {0} MiB available")]
    pub struct StorageError(u64);
    impl std::error::Error for StorageError {}

    pub fn check_disk(free_mib: u64) -> Result<(), StorageError> {
        if free_mib < 128 {
            exn::bail!(StorageError(free_mib));
        }
        Ok(())
    }
}
