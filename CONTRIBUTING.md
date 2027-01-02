## Setting up the environment

This repository contains a Rust crate generated from an OpenAPI specification by [Stainless](https://stainless.com).

Most of the code in this repository is generated. The `lib/` and `examples/` directories are never modified by the generator, so they are safe places for hand-written code.

### Prerequisites

Install the stable Rust toolchain (1.88 or later), for example with [rustup](https://rustup.rs):

```sh
rustup toolchain install stable
```

Or install the pinned tools with [Homebrew](https://brew.sh):

```sh
brew bundle
```

You can run `./scripts/bootstrap` to verify your toolchain and fetch dependencies.

## Modifying/adding code

Most of the SDK is generated, so direct modifications to generated files will be overwritten on the next generation. Add hand-written code under `lib/` or `examples/`.

## Adding and running examples

All files in the `examples/` directory are standalone runnable programs. Add a file such as `examples/my_example.rs`, register it in `Cargo.toml` under `[[example]]`, and run it with:

```sh
cargo run --example my_example
```

## Building and linting

```sh
./scripts/format   # cargo fmt
./scripts/lint     # cargo fmt --check && cargo clippy --all-targets -- -D warnings
./scripts/build    # cargo build --all-targets
```

## Running tests

```sh
./scripts/test     # cargo test
```

The tests in `tests/` start their own mock server on the local machine. They need no API key.

The crate in `tests/readme` compiles the Rust samples of the README:

```sh
cargo check --manifest-path tests/readme/Cargo.toml --target-dir target
```

## Releases

Releases are managed with [release-please](https://github.com/googleapis/release-please). Version bumps and changelog entries are derived from [Conventional Commits](https://www.conventionalcommits.org), so please format your commit messages accordingly.
