# Repository Guidelines

This document is the single source of truth for workspace layout, development commands, Rust style, documentation and testing conventions, changelog rules, and pull request conventions for both human contributors and coding agents. Keep documented workflows synchronized with structural changes, and run `cargo x test` and `cargo x lint` before submitting changes.

For first-time setup (`rustup`, MSRV, and nightly toolchain), see [CONTRIBUTING.md](CONTRIBUTING.md).

## Workspace Layout

| Crate        | Purpose                                                                                                     |
| ------------ | ----------------------------------------------------------------------------------------------------------- |
| `exn`        | Core `no_std` (with `alloc`) exception tree library crate.                                                  |
| `exn-anyhow` | Standalone interoperability helpers between `exn` and `anyhow`, released on its own cadence.                |
| `examples`   | Standalone runnable usage examples with `insta` snapshot and coverage tests.                                |
| `xtask`      | Workspace automation entrypoint (`x`) exposed via the `cargo x` alias defined in `.cargo/config.toml`.      |

## Workflows

Use `cargo x` as the single entrypoint for repository checks and automation (run `cargo x --help` and `<subcommand> --help` for options):

```shell
cargo x build              # Compile all workspace packages and targets with all features
cargo x test               # Run all workspace unit, integration, example, and doc tests (--no-capture supported)
cargo x lint               # Run nightly clippy, rustfmt, taplo, typos, hawkeye, and docsrs rustdoc checks
cargo x lint --fix         # Automatically apply clippy, rustfmt, taplo, and hawkeye fixes
```

`cargo x lint` requires a nightly toolchain with `rustfmt` and `clippy`. CI also verifies the workspace MSRV declared in `Cargo.toml`, `Cargo.lock` cleanliness (`cargo update -w --locked`), and `no_std` compilation for `exn` (`cargo check -p exn --target thumbv7em-none-eabihf`).

## Rust Style

- Keep `exn` free of `unsafe` code (`unsafe_code = "deny"` is enforced at the workspace level) and compatible with `#![no_std]` plus `alloc`.
- Let module visibility define the boundary for internal items; use `pub` inside a private module when an item is meant to be reachable from its parent, and keep `pub use self::...` when re-exporting a module's children as public API.
- Start intra-crate imports at `crate`; avoid explicit `super::...` paths outside test modules (`use super::*`).
- Prefer importing referenced symbols with their original names and enough module qualification to make context clear; avoid `use ... as ...` aliases unless needed to resolve a concrete conflict.

## Documentation and Testing

- Keep each Markdown prose paragraph and list item on a single source line, and align Markdown table columns and separators.
- Write public API documentation from observable caller contracts rather than implementation details. All public items in `exn` must be documented (`#![deny(missing_docs)]`), and doctests should keep imports visible.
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
