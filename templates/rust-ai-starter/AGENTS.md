# rust-ai-starter

<!-- Replace this paragraph with two lines on what your project is. -->
A library (`src/lib.rs`) and a small command-line program (`src/main.rs`) that uses it.

## Before you say you are done

All three must pass. Run them in this order:

    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test

CI runs the same three with `--locked`, so commit `Cargo.lock` with any dependency change.

## Toolchain

Edition 2024, `rust-version = "1.85"` in Cargo.toml. Do not use anything newer than
Rust 1.85; Clippy's `incompatible_msrv` warns when code does.
No dependencies yet. When there are some, name the main ones and their versions here,
as pinned in Cargo.lock, and read the docs for those versions,
e.g. https://docs.rs/anyhow/1.0.104/anyhow/

## Where things live

- `src/lib.rs`: the library and its unit tests. The logic goes here.
- `src/main.rs`: the binary. Reads input, calls the library, prints. No logic of its own.
- `tests/`: integration tests, through the public API only (create it when needed).
- `Cargo.toml` (`[lints]`), `clippy.toml`, `deny.toml`, `.github/workflows/ci.yml`:
  the project's checks. Do not change them unless asked.

## Rules

- Errors: a function that can fail returns a `Result` with an error type of its own.
- No `unwrap` or `expect` outside tests. Return an error instead.
- No `unsafe`. `unsafe_code = "forbid"` makes any `unsafe` block an error.
  If you think you need it, stop and ask.
- No `todo!()`, `unimplemented!()` or `dbg!()` left in the code.
- No new dependencies without asking first. Say which crate, which version, and why.
- Keep the public API stable: do not rename or change the signature of a `pub` item
  unless asked.
- Never weaken, skip or delete a test to make it pass. If a test looks wrong, say so.
- Do not silence a warning with `#[allow(...)]` unless asked. Fix the cause. An agreed
  exception is written `#[expect(lint, reason = "...")]`.
- Prefer borrowing to cloning. If you add a `.clone()`, say in one line why
  the copy is needed.

## How to report back

- If a command fails, paste its full output. Do not summarise compiler errors.
- If you changed who owns a value (a parameter from `T` to `&T`, a new `clone`,
  an `Rc` or `Arc`), say which and why.
- List the commands you ran and whether each passed.
