# exn Examples

Runnable, self-contained examples covering common error-handling patterns when building applications and libraries with `exn`.

Each example lives under [`src/`](src) as an independent binary target declared in [`Cargo.toml`](Cargo.toml), with its stderr output verified by `insta` snapshots in [`tests/snapshots/`](tests/snapshots). Run any scenario from the workspace root with:

```shell
cargo run -p examples --example <name>
```

## How to ...

- **How to structure error types per module and attach context across boundaries?** See [`basic.rs`](src/basic.rs).
- **How to write layer context messages without repeating child errors?** See [`antipattern.rs`](src/antipattern.rs).
- **How to aggregate multiple failures into one error tree with `IteratorExt::raise`?** See [`aggregate-errors.rs`](src/aggregate-errors.rs).
- **How to pass heterogeneous errors across a callback or trait boundary with bare `Exn`?** See [`erased-boundary.rs`](src/erased-boundary.rs).
- **How to inspect or extract structured data from an error anywhere in the error tree?** See [`downcast.rs`](src/downcast.rs).
- **How to expose a flat public error type at a library boundary while keeping internal errors private?** See [`library-boundary.rs`](src/library-boundary.rs).
- **How to traverse an `Exn` tree and render a custom error format?** See [`custom-layout.rs`](src/custom-layout.rs).
- **How to convert `anyhow::Result` from legacy code into `exn::Result`?** See [`from-anyhow.rs`](src/from-anyhow.rs).
- **How to return `anyhow::Result` at a boundary from `exn::Result` internals?** See [`into-anyhow.rs`](src/into-anyhow.rs).
- **How to return `Box<dyn std::error::Error>` at a boundary from `exn::Result` internals?** See [`into-std-error.rs`](src/into-std-error.rs).
