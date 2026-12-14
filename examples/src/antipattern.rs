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

//! How to write layer context messages without repeating child errors?
//!
//! Repeating "failed to send request" hides what the app was trying to do. Use
//! "failed to run app" at the app layer and leave the request details to the HTTP layer.

use exn::Result;
use exn::ResultExt;
use exn::bail;
use parse_display::Display;

fn main() -> Result<(), MainError> {
    app::run().or_raise(|| MainError)?;
    Ok(())
}

#[derive(Debug, Display)]
#[display("fatal error occurred in application")]
struct MainError;
impl std::error::Error for MainError {}

mod app {
    use std::net::IpAddr;

    use super::*;

    pub fn run() -> Result<(), AppError> {
        // CORRECT: Describe what this layer does
        // let make_error = || AppError("failed to run app".to_string());
        // let host = "127.0.0.1".parse::<IpAddr>().or_raise(make_error)?;
        // crate::http::send_request(host).or_raise(make_error)?;

        // ANTI-PATTERN: Describing the HTTP layer's job, not the app layer's purpose
        let host = "127.0.0.1"
            .parse::<IpAddr>()
            .or_raise(|| AppError("failed to parse host".to_string()))?;
        http::send_request(host).or_raise(|| AppError("failed to send request".to_string()))?;

        Ok(())
    }

    #[derive(Debug, Display)]
    pub struct AppError(String);
    impl std::error::Error for AppError {}
}

mod http {
    use std::net::IpAddr;

    use super::*;

    pub fn send_request(host: IpAddr) -> Result<(), HttpError> {
        bail!(HttpError {
            url: host.to_string(),
        });
    }

    #[derive(Debug, Display)]
    #[display("failed to send request to server: {url}")]
    pub struct HttpError {
        url: String,
    }
    impl std::error::Error for HttpError {}
}
