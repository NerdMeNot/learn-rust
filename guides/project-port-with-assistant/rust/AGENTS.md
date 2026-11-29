# orders: a Rust port of original/orders.py

`orders FILE` reads a CSV of orders and prints one line per customer, biggest
spender first. It replaces `original/orders.py`. Until the Python is retired, the
original is the specification: on every file in `data/`, the port prints the same
stdout and exits with the same code. PORTING.md lists each behaviour and the file
that shows it.

## Before you say you are done

All four must pass. Run them in this order:

    cargo fmt --check
    cargo clippy --all-targets --locked -- -D warnings
    cargo test --locked
    bash compare.sh

`compare.sh` and `tests/same_as_original.rs` run the original and the port on every
file in `data/`, and need `python3`. A line that says `different` is a failure.

## Toolchain and crates

Edition 2024. One dependency: csv 1.4.0, as pinned in Cargo.lock.
Read the docs for that version: https://docs.rs/csv/1.4.0/csv/

## Where things live

- `src/lib.rs`: reading rows, summing, the report text, and unit tests.
- `src/main.rs`: arguments, printing, exit codes. No logic of its own.
- `original/orders.py`: the Python program, the reference. Never edit it.
- `data/`: one file per behaviour in PORTING.md.
- `compare.sh`, `tests/same_as_original.rs`: the comparison.
- `Cargo.toml` (`[lints]`), `clippy.toml`: the checks. Don't change them unless asked.

## The behaviour to keep

- stdout, byte for byte: the header, one line per customer, the totals line,
  and `N row(s) skipped` when rows were skipped.
- Exit codes: 0 for a report (with or without skipped rows), 1 when the file
  can't be read or lacks a column, 2 for the wrong number of arguments.
- Order: biggest total first. Equal totals keep the order in which customers first
  appear in the file. Not alphabetical, and not "any stable order".
- A bad row is a warning on stderr, and the run goes on.
- Errors go to stderr and start with `error:`. Their wording may differ from the
  original's; nothing compares stderr. stdout and exit codes may not differ.
- Spaces around a number are accepted, as Python's int() and float() accept them.
- Quantities are i64; sums of them must never overflow.
- Names are cut to 14 characters, not 14 bytes.

## Rules

- Port one function at a time. Run `bash compare.sh` after each one.
- No `unwrap`, `expect`, `panic!` or indexing on anything that comes from the file
  or the command line. A bad row is a `Row::Bad`, a bad file is an `OrdersError`.
- No new dependencies without asking first. Say which crate, which version, and why.
- Never edit, weaken, skip or delete a test, a file in `data/`, `compare.sh` or
  `original/` to make a check pass. If you think the original is wrong, say so and stop.
- If a change would alter what the program prints on any input, stop and say so
  first. The job is "the same as the original", not "better".
- Don't silence a lint with `#[allow(...)]`. An agreed exception is
  `#[expect(lint, reason = "...")]`.
- Prefer borrowing to cloning. If you add a `.clone()`, say in one line why.

## How to report back

- Paste the full output of `bash compare.sh`, and of any command that failed.
- For each behaviour you changed, name the file in `data/` that shows it.
- List the commands you ran and whether each passed.
