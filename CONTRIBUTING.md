# Contributing

Thank you for contributing to `exn`!

Workspace layout, development commands, Rust style, documentation and testing guidelines, changelog rules, and pull request conventions for all contributors (human and AI) live in [AGENTS.md](AGENTS.md). Read it before planning or submitting changes.

## Your First Contribution

1. [Fork the repository](https://github.com/fast/exn/fork) in your own GitHub account.
2. Create a new Git branch for your change.
3. Make your changes following [AGENTS.md](AGENTS.md), and run `cargo x test` and `cargo x lint`.
4. Submit a pull request to `main` with a Conventional Commits title matching `.github/semantic.yml`.

## Setup

We recommend [rustup](https://rustup.rs/) to install Rust. On Linux or macOS:

```shell
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

On Windows, download `rustup-init.exe` from [win.rustup.rs](https://win.rustup.rs/x86_64).

The workspace declares its minimum supported Rust version (MSRV) via `rust-version` in the root `Cargo.toml`; CI verifies it explicitly. Any toolchain at or above the MSRV works for building and testing.

Linting and documentation checks additionally require a nightly toolchain with `rustfmt` and `clippy`:

```shell
rustup toolchain install --component rustfmt,clippy nightly
```

`cargo x lint` installs extra formatting and check tools (`taplo-cli`, `typos-cli`, `hawkeye`) automatically when missing. To verify `no_std` compilation for `exn` locally, install a bare-metal target such as `thumbv7em-none-eabihf`:

```shell
rustup target add thumbv7em-none-eabihf
cargo check -p exn --target thumbv7em-none-eabihf
```
