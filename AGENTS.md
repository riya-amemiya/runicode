# AI Assistant Guide for runicode

## Project Overview

`runicode` is a Rust library with the Unicode character data of every code
point, Normalization Form C, the IDNA mapping of UTS #46, and sets of code
points.

| Path | Contents |
| --- | --- |
| `src/lib.rs` | The functions that read the tables |
| `src/values.rs` | `Property` and the enums of the property values |
| `src/charset.rs` | `CharSet` and `CaseMode` |
| `src/tables.rs` | The tables, `Script`, and `BinaryProperty`, written by `generate` |
| `src/tests.rs`, `tests/` | The unit tests, and the grapheme break test file of Unicode |
| `generate/` | The program that downloads the Unicode data and writes `src/tables.rs` |
| `benches/speed.rs` | The time of the lookups, of `nfc`, and of `CharSet` |
| `fuzz/` | The fuzz targets `normalize` and `charset`, a workspace of its own |

Read [`docs/architecture.md`](docs/architecture.md) before changing a table, a
lookup, or the generator, and update it in the same change. Its last sections
hold the rule of each table and the steps of an update to a new version of
Unicode. Read [`docs/claude/ci.md`](docs/claude/ci.md) before changing a
workflow, Dependabot, or the Mergify rules, or when a CI job fails.

## Commands

```sh
cargo test --workspace
cargo run -p generate
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo bench
cargo +nightly fuzz run normalize -- -runs=100000
cargo +nightly fuzz run charset -- -runs=100000
```

## Code Conventions

- The crate has no `unsafe`, calls no C code, and has no dependency. Neither
  has `generate`, which runs `curl` and `rustfmt` as commands. A dependency
  needs the approval of the maintainer.
- `src/tables.rs` is never edited by hand. Change the rule in
  `generate/src/tables.rs` and run the generator.
- The names and the order of the variants of an enum are part of the API, so a
  change of one is a breaking change. A new variant goes to the end of its enum.
- A function takes any `u32` as a code point and does not panic on one above
  `0x10FFFF`.
- Every public item has a doc comment. It says what a function returns, also
  for a code point above `0x10FFFF`, and when it panics if it can. The generator
  writes those of `src/tables.rs`. Source files carry no other comments. Add one
  only when the maintainer asks for it.
- Clippy pedantic passes with `-D warnings`. The lints that are off stand in
  `[workspace.lints.clippy]` of `Cargo.toml`, and no file adds an `#[allow]`.
- Code, tests, commits, and documentation are in English. Characters outside
  ASCII in tests are written as `\u{...}` escapes.
- A test checks one behavior and is named as a sentence.

## Pull Requests

- Commit messages and pull request titles follow Conventional Commits and are a
  single line.
- Put `!` before the colon of the title of a pull request that breaks the public
  API on purpose, such as `feat!: ...`. Without it the job `semver` fails.
- Open a pull request as soon as the change is written, formatted, and linted.
  CI runs the tests, the generator, the fuzzing, and CodeQL.
- Put the `benchmark` label on a pull request that changes a lookup, `nfc`, or
  `CharSet`, and compare the head with the base.
- Describe a change by what it does for this crate. No file, commit, or pull
  request names a project that depends on the crate.
- Only the maintainer pushes a version tag, because the tag publishes the crate.
