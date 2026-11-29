# Porting orders.py to Rust: what "done" means

The port is done when `bash compare.sh` says `same` on every line and
`cargo test` passes. Each behaviour below has a file in `data/` that shows it.
Found a new one? Add the file first, see it say `different`, then fix the port.

## Behaviours, and the file that checks each

| What the original does | File | How a port tends to break it |
|---|---|---|
| Prints the report: header, a line per customer, totals; skips cancelled orders; reads a quoted name with a comma | `data/orders.csv` | It rarely does. This is the file everyone checks by hand. |
| A word for a number, or a row with too few fields: a warning, the run goes on, `N row(s) skipped`, exit 0 | `data/bad-rows.csv` | The csv crate rejects a short row unless the reader is `flexible`, and an `unwrap` makes that a crash. |
| Spaces around a number are fine: `int(" 3")` is 3 | `data/spaces.csv` | `" 3".parse()` is an error, so every row is skipped. |
| A quantity can be any size | `data/big.csv` | `i32` can't hold 3000000000, so the row is skipped. |
| A sum can be any size | `data/sum.csv` | An `i64` sum panics in a debug build and wraps to a negative number in release. |
| A name is cut to 14 characters | `data/names.csv` | `&name[..14]` cuts 14 bytes, and panics inside a character. |
| Equal totals keep the order customers first appear in | `data/ties.csv` | A `HashMap` changes the order every run; a `BTreeMap` makes it alphabetical. |
| A missing column: `error:` on stderr, exit 1 | `data/columns.csv` | A panic, exit 101. |
| A file that can't be opened: `error:` on stderr, exit 1 | `data/missing.csv` (absent on purpose) | A panic, exit 101. |
| An empty file: `no orders`, exit 0 | `data/empty.csv` | |

`compare.sh` runs both programs on every file above. One behaviour it doesn't cover:
with no file argument, both print a usage line on stderr and exit 2. Run both by hand.

## Not compared

stderr. The port may word warnings and errors better than the original, as long as
stdout and the exit code stay the same.

## Differences kept on purpose

Write each one down here, and pin it with a test, so it is a decision, not an accident.

- `1_000` is a quantity of 1000 in Python and a bad row in the port
  (unit test `an_underscore_in_a_number_is_a_bad_row`).
- A single quantity above `i64::MAX` is a number in Python and a bad row in the port
  (no file or test for it yet).

## Not checked yet

- A file with a byte-order mark, or in an encoding other than UTF-8.
- Whatever your real files contain that `data/` doesn't. Copy a few in before you
  retire the original.
