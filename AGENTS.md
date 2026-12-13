# Repository Guidelines

This document is the single source of truth for workspace layout, local setup, development commands, Rust style, documentation and testing conventions, changelog rules, and pull request conventions for both human contributors and coding agents. Keep documented workflows synchronized with structural changes, and run `cargo x test` and `cargo x lint` before submitting changes.

## Workspace Layout

| Crate        | Purpose                                                                                                |
| ------------ | ------------------------------------------------------------------------------------------------------ |
| `exn`        | Core `no_std` (with `alloc`) exception tree library crate.                                             |
| `exn-anyhow` | Standalone interoperability helpers between `exn` and `anyhow`, released on its own cadence.           |
| `examples`   | Standalone runnable usage examples with `insta` snapshot and coverage tests.                           |
| `xtask`      | Workspace automation entrypoint (`x`) exposed via the `cargo x` alias defined in `.cargo/config.toml`. |

## Setup and Workflows

The workspace declares its minimum supported Rust version (MSRV) via `rust-version` in the root `Cargo.toml`; CI verifies it explicitly. Any toolchain installed via [rustup](https://rustup.rs/) at or above the MSRV works for building and testing.

Linting and documentation checks require a nightly toolchain with `rustfmt` and `clippy`:

```shell
rustup toolchain install --component rustfmt,clippy nightly
```

Use `cargo x` as the single entrypoint for repository checks and automation (run `cargo x --help` and `<subcommand> --help` for options):

```shell
cargo x build              # Compile all workspace packages and targets with all features
cargo x test               # Run all workspace unit, integration, example, and doc tests (--no-capture supported)
cargo x lint               # Run nightly clippy, rustfmt, taplo, typos, hawkeye, and docsrs rustdoc checks
cargo x lint --fix         # Automatically apply clippy, rustfmt, taplo, and hawkeye fixes
```

`cargo x lint` installs extra formatting and check tools (`taplo-cli`, `typos-cli`, `hawkeye`) automatically when missing. CI also checks lockfile freshness (`cargo update -w --locked`) and `no_std` compilation for `exn`:

```shell
rustup target add thumbv7em-none-eabihf
cargo check -p exn --target thumbv7em-none-eabihf
```

## Rust Style

- Keep the workspace free of `unsafe` code (`unsafe_code = "deny"` is enforced at the workspace level), and keep `exn` compatible with `#![no_std]` plus `alloc`.
- Let module visibility define the boundary for internal items; use `pub` inside a private module when an item is meant to be reachable from its parent, and keep `pub use self::...` when re-exporting a module's children as public API.
- Start intra-crate imports at `crate`; avoid explicit `super::...` paths outside test modules (`use super::*`).
- Prefer importing referenced symbols with their original names and enough module qualification to make context clear; avoid `use ... as ...` aliases unless needed to resolve a concrete conflict.

## Documentation and Testing

- Keep each Markdown prose paragraph and list item on a single source line, and align Markdown table columns and separators.
- Write public API documentation from observable caller contracts rather than implementation details. Describe types with noun phrases and functions or methods with third-person present-tense verbs (`Creates`, `Raises`, `Returns`, `Converts`, `Ensures`), ending summary sentences with a period.
- Document all public items in `exn` (`#![deny(missing_docs)]`) and keep imports visible in doctests.
- Test observable behavior boundaries, error tree structure, location tracking, and type-erasure contracts rather than private layout or redundant trivial cases.
- When adding or editing files in `examples/src/`, keep `examples/tests/snapshots/` synchronized so the `coverage` and `snapshots` tests pass.

## Changelog

- Update `CHANGELOG.md` in the same pull request for significant user-visible changes by comparing the final behavior with the latest release tag rather than recording commit history.
- Include public API migrations, new capabilities, correctness or compatibility changes, and packaging changes. Exclude tests, internal refactors, documentation, CI, tooling, and dependency maintenance unless they change supported or observable behavior.
- Keep the permanent `## Unreleased` section at the top. Group entries under `### Breaking Changes`, `### New Features`, `### Improvements`, `### Bug Fixes`, and `### Packaging`, adding only categories that contain entries.
- Write one concise, user-facing bullet per coherent change, naming affected public APIs and required migrations for breaking changes. Omit pull request numbers, issue numbers, and intermediate implementation details.
- During release preparation, insert `## vX.Y.Z` without a date immediately below `## Unreleased` and move accumulated entries into it. Record the actual UTC release date (`YYYY-MM-DD`) once published rather than guessing it in advance.

## Pull Requests

Format pull request titles according to `.github/semantic.yml` (Conventional Commits) and keep descriptions concise. Explain the motivation and user-facing impact; include design notes when a change introduces non-obvious API or compatibility tradeoffs.
