# AI Assistant Guide for radixty

## Project Overview

`radixty` is a Rust library that encodes bytes as Base64 and base64url, the two
alphabets of RFC 4648, and decodes them back.

| Path | Contents |
| --- | --- |
| `src/lib.rs` | The whole crate, with the four public functions, `Error`, and the tables |
| `src/tests.rs` | The unit tests |
| `benches/speed.rs` | The rates next to those of the `base64` crate |
| `fuzz/` | The fuzz targets `encode` and `decode`, a workspace of its own |

Read [`docs/architecture.md`](docs/architecture.md) before changing the tables,
the loops, or the checks, and update it in the same change. Read
[`docs/claude/ci.md`](docs/claude/ci.md) before changing a workflow, Dependabot,
or the Mergify rules, or when a CI job fails.

## Commands

```sh
cargo test
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo bench
cargo +nightly fuzz run decode -- -runs=100000
cargo +nightly fuzz run encode -- -runs=100000
```

## Code Conventions

- The crate has no `unsafe`, calls no C code, and has no dependency. `base64`
  is a dev-dependency for the benchmark. A new dependency needs the approval of
  the maintainer and an exact version when it is a dev-dependency.
- A decoder accepts a text only when it is the encoding of the bytes that it
  returns, apart from the padding that `decode` leaves open. Bits after the last
  byte that are not zero are refused.
- A valid text takes no branch per group. The check of all letters runs once
  after the loop.
- The crate and each public item have a doc comment that says what the item does
  and when it fails or panics, and that of a function shows an example. Source
  files carry no other comments. Add one only when the maintainer asks for it.
- Clippy pedantic passes with `-D warnings`. The lints that are off stand in
  `[lints.clippy]` of `Cargo.toml`, and no file adds an `#[allow]`.
- Code, tests, commits, and documentation are in English. Characters outside
  ASCII in tests are written as `\u{...}` escapes.
- A test checks one behavior and is named as a sentence.

## Pull Requests

- Commit messages and pull request titles follow Conventional Commits and are a
  single line.
- Put `!` before the colon of the title of a pull request that breaks the public
  API on purpose, such as `feat!: ...`. Without it the job `semver` fails.
- Open a pull request as soon as the change is written, formatted, and linted.
  CI runs the tests, the fuzzing, and CodeQL.
- Put the `benchmark` label on a pull request that changes the encoder or a
  decoder, and compare the head with the base. Neither gets slower.
- Describe a change by what it does for this crate. No file, commit, or pull
  request names a project that depends on the crate.
- Only the maintainer pushes a version tag, because the tag publishes the crate.
