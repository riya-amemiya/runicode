# Contributing to runicode

Please read [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) before opening an issue or
pull request.

## Setup

This repository is a Rust 2024 workspace of two packages. The root is the
`runicode` crate, and `generate/` holds the program that writes its tables.
Stable Rust builds, tests, formats, and lints both. The fuzz targets under
`fuzz/` are a workspace of their own and need nightly Rust and
[cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz).

```sh
cargo build --workspace
cargo test --workspace
```

## Checks

Pull requests run these commands, and the tests run on macOS arm64 and on
Linux x86-64:

```sh
cargo test --workspace --locked
cargo package --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --manifest-path fuzz/Cargo.toml -- --check
cargo doc --no-deps --locked
```

CI also downloads the Unicode data, writes `src/tables.rs` again with
`cargo run -p generate`, and fails when the file differs, so do not edit
`src/tables.rs` by hand. A pull request that changes `src/`, `fuzz/`, or the
manifest runs the fuzz targets for 10 minutes, and CodeQL checks every pull
request to `main`. [CI](docs/claude/ci.md) describes each workflow.

## Tests

`src/tests.rs` holds the unit tests of the crate, `tests/grapheme_break_test.rs`
compares `grapheme_joins` with the test file of Unicode, and `generate/src/tests.rs`
tests the generator. Write characters outside ASCII as `\u{...}` escapes.

[Unicode version](docs/architecture.md#unicode-version) lists the steps of an
update to a new version of Unicode.

## Pull requests

Target `main` and fill in the pull request template. Titles and commit messages
follow [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/).
Mergify merges a pull request through its merge queue once CI passes. A pull
request from a contributor also needs an approving review from `riya-amemiya`.
A Dependabot pull request enters the queue without a review as long as every
commit is verified, authored by Dependabot or Mergify, and committed by
`noreply@github.com`.

CI compares the public API of a pull request that changes `src/` or `Cargo.toml`
with its base through
[cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks). A
breaking change fails the check unless the title has `!` before the colon, such
as `feat!: ...`.

The `benchmark` label runs `cargo bench` on the base and the head of a pull
request and writes both to the job summary.

## Releases

A release changes `version` in `Cargo.toml` and `Cargo.lock` in a pull request.
After it is merged, the maintainer pushes a tag with the bare version number,
for example `0.1.1`, and `.github/workflows/release.yml` publishes the crate to
crates.io.

## Security

Report vulnerabilities as described in [SECURITY.md](SECURITY.md). Do not open
a public issue for a security problem.
