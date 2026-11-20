# Freight

A package manager and build tool for C++, written in Rust and inspired by Cargo.

> Status: early development. Nothing here is usable yet. This README describes the
> design goals and the intended workflow, and it will change as the project takes shape.

## Why

C++ has no standard way to declare dependencies, fetch them, and build a project.
Teams end up stitching together CMake, a separate package manager, and shell scripts.
Freight aims to give C++ what Cargo gives Rust: a single manifest, a lockfile, and one tool that uses both.

## Goals

- A `Freight.toml` manifest describes the package, its dependencies, and its targets.
- A `Freight.lock` file pins exact versions and source hashes, so builds are reproducible.
- Dependency resolution understands semver and reports conflicts clearly.
- Dependencies can come from a registry, a git repository, or a local path.
- A conventional layout (`src/`, `include/`, `tests/`) means most projects need no build configuration.
- Freight detects and drives GCC, Clang, and MSVC, with `dev` and `release` profiles and per-target flags.
- It can consume existing CMake and pkg-config libraries, and it emits `compile_commands.json` for editors and tooling.

## Non-goals (for now)

- Replacing the compiler or inventing a new build language.
- Hosting a public registry. That design comes after the core workflow works.

## Intended workflow

The commands below are the target UX and don't work yet.

```sh
freight new hello          # scaffold a project
cd hello
freight add fmt            # add a dependency
freight build              # resolve, fetch, and compile
freight run                # build and run the binary
freight test               # build and run tests
```

Example manifest (subject to change):

```toml
[package]
name = "hello"
version = "0.1.0"
standard = "c++20"

[dependencies]
fmt = "11"
spdlog = { git = "https://github.com/gabime/spdlog", tag = "v1.14.1" }
mylib = { path = "../mylib" }

[dev-dependencies]
catch2 = "3"
```

## Roadmap

- [ ] Manifest parsing and validation
- [ ] Project scaffolding (`new`, `init`)
- [ ] Toolchain detection (Clang first, then GCC and MSVC)
- [ ] Build graph and incremental compilation
- [ ] Dependency resolution and lockfile
- [ ] Git and path dependencies
- [ ] Registry support
- [ ] Tests, benchmarks, and examples as targets
- [ ] `compile_commands.json` generation
- [ ] CMake / pkg-config interop

## Building from source

Requires Rust 1.98 or newer (see `rust-version` in `Cargo.toml`).

```sh
git clone https://github.com/MaharshiAJ/freight
cd freight
cargo build
cargo lint     # clippy with warnings denied
```

## Project layout

Freight is a Cargo workspace. Each crate lives under `crates/`.

## Contributing

The project is too young for outside code contributions, but issues describing ideas or use cases are welcome.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))
