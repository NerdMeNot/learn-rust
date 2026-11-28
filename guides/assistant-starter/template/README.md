# rust-ai-starter

A starting point for a Rust project written with a coding assistant: the lints, CI,
dependency policy and instructions file from
[Rust with an assistant](https://learningrust.nerdmenot.in/assistant/starter/),
already set up around a small library and binary that pass them.

## Use it

Copy this folder, then:

1. Rename the package in `Cargo.toml` (`name = "..."`), and the crate name
   `rust_ai_starter` in `src/main.rs` and in the doc test in `src/lib.rs`.
2. Replace the code in `src/` with your own.
3. Edit the first paragraph of `AGENTS.md`, and its Toolchain section once you add
   dependencies.
4. Replace `LICENSE` with your own licence, and `license` in `Cargo.toml` to match.
5. Run the checks once yourself before you hand the project to an assistant:

       cargo fmt --check
       cargo clippy --all-targets -- -D warnings
       cargo test

## What each file is for

- **`Cargo.toml`**: the package, edition 2024 and `rust-version = "1.85"` (the oldest
  Rust you support; Clippy keeps its advice within it). The `[lints]` table turns on
  the Clippy lints for `unwrap`, `expect`, `todo!`, `unimplemented!`, `dbg!`, `.clone()` on
  an `Arc` or `Rc`, and `#[allow]` without a reason, and forbids `unsafe`.
  [Why each one](https://learningrust.nerdmenot.in/assistant/guardrails/#lint-levels-in-cargotoml).
- **`clippy.toml`**: lets tests use `unwrap` and `expect`; a panic in a test is a failed test.
- **`src/lib.rs`, `src/main.rs`**: a library with unit tests and a doc test, and a binary
  that only calls it. Placeholders, written to pass every check.
- **`Cargo.lock`**: committed, so CI's `--locked` builds the versions you reviewed.
- **`AGENTS.md`**: instructions for any assistant that reads the
  [agents.md](https://agents.md/) format: the commands that must pass, the toolchain,
  where things live, the rules and how to report back.
  [How it is built](https://learningrust.nerdmenot.in/assistant/briefing/#a-ready-to-copy-instructions-file).
- **`CLAUDE.md`**: one line for Claude Code, which reads `CLAUDE.md`: `@AGENTS.md` imports
  the shared file, so there is one copy of the instructions. Claude Code from 2.1.277 reads
  `AGENTS.md` itself when there is no `CLAUDE.md`, so you can delete this file if everyone
  uses such a version. For other tools, see
  [where the instructions go](https://learningrust.nerdmenot.in/assistant/briefing/#where-the-instructions-go).
- **`.github/workflows/ci.yml`**: runs the three checks on every push and pull request.
  Make it a required status check, so a failure blocks the merge.
  [The workflow, line by line](https://learningrust.nerdmenot.in/assistant/guardrails/#a-ci-workflow).
- **`deny.toml`**: a policy for [cargo-deny](https://embarkstudios.github.io/cargo-deny/):
  advisories, licences, wildcard versions, and crates only from crates.io. CI does not run
  it; install it with `cargo install --locked cargo-deny` and run `cargo deny check`, or add
  that as a CI step. [What each part catches](https://learningrust.nerdmenot.in/assistant/guardrails/#cargo-deny-and-cargo-audit).
- **`.gitignore`**: keeps `target/` out of the repository.

There is no `rustfmt.toml`: `cargo fmt` uses the standard style.

CI builds with the newest stable Rust. To check that 1.85 really builds the code, add a
job that installs it:
[Project structure](https://learningrust.nerdmenot.in/further/project-structure/#lints-formatting-and-the-minimum-rust-version)
shows how.

## Before you merge

The checks catch shapes of code, not wrong answers. Read the diff too:
[the one-page checklist](https://learningrust.nerdmenot.in/assistant/checklist/) and
[Reviewing Rust an assistant wrote](https://learningrust.nerdmenot.in/assistant/review/).

## Licence

MIT. See `LICENSE`.
