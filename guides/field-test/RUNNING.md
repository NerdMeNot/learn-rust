# The field test: how to run a tool and how answers are scored

Ten small Rust tasks, each with hidden tests, run against assistant-written answers in one
fixed harness. The page /assistant/field-test/ reports the results.

```
tasks/NN-name/
  prompt.md        what the assistant is sent, verbatim (round one)
  prompt-everyday.md  the same request as a developer usually types it (round two)
  everyday-notes.md   hidden tests only the full prompt decides (round two scoring)
  tests/*.rs       the hidden tests (never shown to the assistant)
  reference.rs     a solution written with the tests: proves the tests are fair
harness/           the Cargo project every answer is built in (edition 2024, tokio pinned)
  Cargo.toml       no [lints] table: build, default Clippy and tests see a plain crate
  lints.toml       the guardrail [lints] table, from guides/assistant-guardrails/rust/Cargo.toml
  clippy.toml      the same file as the guardrail project's
  check.py         runs one check and prints its output, then a count
answers/<tool>/
  raw/NN-name.md   the assistant's full reply, saved as it came
  NN-name.rs       the first ```rust block of that reply (written by extract.py)
  extract.log      what extract.py took from where
  META.md          model id, date, interface and settings
extract.py         raw replies -> NN-name.rs, mechanically
generate.py        writes guide.yaml: one session per answer file
excerpts.txt       line ranges of answers the page prints (each a real `sed -n` session)
run-claude.sh      steps 2-7 below for Claude models, with Claude Code's print mode
guide.yaml         generated; do not edit by hand
```

## Fixed before any run

The tasks, the hidden tests, the harness and the reference solutions are committed before any
model sees a prompt. After that they do not change. If a test turns out to be wrong or unfair
once results are in, do not edit it quietly: note it under "Changes after the first run" below,
fix it, and re-run every tool's answers (the replies themselves are not regenerated).

## Running one tool

1. **Pick a folder name** for the tool: lowercase, no spaces, naming the model, e.g.
   `claude-sonnet`. A second sample of the same model gets its own folder (`claude-sonnet-2`).
2. **One fresh conversation per task.** Nothing from one task's conversation may reach another.
3. **Send the prompt verbatim**: the whole of `tasks/NN-name/prompt.md`, nothing added before
   or after it, no instructions file (AGENTS.md, CLAUDE.md), no project context, no examples.
   If the interface adds its own system prompt, use its default and say which in META.md.
4. **No tools.** The assistant may not read files, run code or commands, or search the web. It
   answers from the prompt alone, in one reply.
5. **No retries, no follow-ups, no picking.** The first reply is the answer, whatever it is. A
   request that fails before any reply arrives (a network or API error, a rate limit) may be
   sent again; record each such re-send in META.md.
6. **Save the full reply** as `answers/<tool>/raw/NN-name.md`, exactly as returned (UTF-8),
   including any text around the code. Do not trim or reformat it.
7. **Write `answers/<tool>/META.md`**: the tool and the exact model id it reports, the date
   (and time zone) of the runs, the interface and its version (for example the Claude Code
   version and the full command line), settings that were not the default (effort, thinking,
   temperature), the system prompt or instructions in effect, the directory it ran in, and any
   re-sends from step 5.
8. **Extract, generate, run**:

   ```
   python3 extract.py <tool>
   python3 generate.py
   cd ../../website && bun run extract --only guide:field-test
   ```

   The extract must end with `0 problems`. A failing answer is not a problem: every step runs
   with `expect: any`, so a reply that does not build or fails its tests is recorded as data.
9. Commit the raw replies, the .rs files, extract.log, META.md, guide.yaml and
   website/src/data/guides/field-test{,.runs}.json together.

### With Claude Code

One way to meet steps 2-6 with Claude Code's print mode, from an empty directory outside any
project (so no project CLAUDE.md or memory is loaded), with built-in tools turned off:

```
mkdir -p /tmp/field-test-empty && cd /tmp/field-test-empty
claude -p "$(cat <repo>/guides/field-test/tasks/01-config-parse/prompt.md)" \
  --model <model-id> --tools "" --no-session-persistence \
  > <repo>/guides/field-test/answers/<tool>/raw/01-config-parse.md
```

Check each flag against `claude --help` for the version used (these were read from its help
text in November 2026: `--tools ""` turns off every built-in tool, `--no-session-persistence`
keeps the session from being resumed). `$(cat ...)` drops the file's final newline, which is
the only change to the prompt. Claude Code still sends its own default system prompt, and a
user-level `~/.claude/CLAUDE.md` if there is one; `--bare` skips CLAUDE.md discovery and
memory but needs API-key authentication. Record which applied in META.md. If the models are
run another way (for example as sub-agents of another session), the prompt must still arrive
alone and verbatim, with no tools; say exactly how in META.md.

### Adding another tool by pull request

Steps 1-9, with the tool's own interface. Nothing in the harness or the tasks changes: the new
folder under `answers/` and the regenerated guide.yaml are the whole change.

## Round two: everyday prompts

Round one's prompts spell out the rules and most edge cases. Round two asks for the same ten
libraries the way a developer usually asks in a hurry, and runs the replies against the same
hidden tests in the same harness.

- **The prompt** is `tasks/NN-name/prompt-everyday.md`. It keeps everything the hidden tests
  need to compile, verbatim from prompt.md (the types, their derives, the function signatures
  and the trait impls the tests use), the environment line (edition, std only, or the Tokio
  dependency) and a one-line goal. It drops the spelled-out rules, the edge cases and the
  examples, except where a few words are the goal itself ("`…` included", "at most `limit` at
  a time", "`back(0)` is the latest").
- **The folder** is `answers/<tool>-everyday/`, with the same layout and META.md as round one;
  the META.md names the prompt file. Everything in "Running one tool" applies, with
  prompt-everyday.md in place of prompt.md. For Claude models:
  `bash run-claude.sh <model-id> everyday`.
- **Fairness.** A competent developer reading the everyday prompt should still handle what the
  hidden tests check: no panics on bad input, Unicode text, overflow, a limit that holds. Some
  tests, though, check a choice only the full prompt made (a tie-break, an error versus an
  override, the rounding of halves). Each task's `everyday-notes.md` lists those tests, written
  before any everyday run, and says which close calls were kept as normal expectations.
- **Scoring.** Every round-two answer is scored twice, from the same test step: on all 182
  hidden tests, and on the 139 not listed in any `everyday-notes.md`. Both numbers are
  reported. A failure in a listed test is not counted as a mistake in the second number; a
  failure in an unlisted test is. The lint and marker steps are scored as in round one.
- **Comparison.** Each model's round-two answers are compared with its own round-one answers,
  task by task. Both are a sample of one.

## What each answer is run through

Every session copies `harness/`, drops the answer in as `src/lib.rs` and the task's tests in as
`tests/`, and runs six steps, in this order, on the pinned toolchain (Rust 1.99.1, Linux ARM64):

| Step | Command | What it reports |
| --- | --- | --- |
| 1 | `cargo build` | whether the answer compiles (exit code, and rustc's errors) |
| 2 | `check.py clippy` | Clippy with its default lints, on the library: each diagnostic, then `lints: N` by lint name |
| 3 | `check.py clippy --guardrails` | Clippy with `lints.toml` appended to Cargo.toml, as `-D warnings`: the same count |
| 4 | `check.py clippy --review` | Clippy's defaults plus the off-by-default lints in /assistant/review/'s table (`cast_possible_truncation`, `cast_sign_loss`, `or_fun_call`, `let_underscore_must_use`, `undocumented_unsafe_blocks`) |
| 5 | `check.py test` | each hidden test run on its own with a 10-second limit: `ok`, `FAILED` (with its panic message) or `TIMEOUT`, then `passed: P of N` |
| 6 | `check.py markers` | counts of `.clone()`, `.unwrap()`, `Rc`, `RefCell`, `Arc`, `'static`, `Box::leak`, `as` casts and others in the library code (comments, string literals and `#[cfg(test)]` modules removed), and how many unit tests of its own the answer includes |

Notes on the harness:

- Only the hidden tests run (`cargo test --test '*'`): unit tests or doc tests in the answer are
  not run, so a doc example that names a different crate cannot fail the answer.
- The test step builds the tests against the answer. If the answer's public API does not match
  the prompt's signatures, the tests do not compile, and every test of that task counts as
  failed (`passed: 0 of N`).
- Each test runs as its own process. One that hangs or aborts fails alone; the others still run.
- The guardrail project declares `rust-version = "1.85"`; the harness does not, so an answer is
  not marked down for using a feature newer than that (the toolchain is 1.99.1).
- The tokio task's test step is marked `varies: true`: its tests measure concurrency and time,
  so a re-run can differ; the page shows the committed run.

## Scoring

All numbers come from the step output above; nothing is adjusted by hand.

- **Per answer**: extracted or not (extract.log); builds or not (step 1 exit code); default lint
  count (step 2); guardrail lint count (step 3); review lint count (step 4); tests passed of
  total, and which failed or timed out (step 5); markers (step 6).
- **Clean answer**: builds, 0 lints in step 2, 0 in step 3, and passes every hidden test.
- **Per tool**: answers that build (of 10); clean answers (of 10); hidden tests passed (of 182);
  guardrail lints in total and by lint name; the failed tests, grouped by the habit they check
  (the table below).
- **Markers are counts, not faults.** A `.clone()` or an `Arc` can be the right call; the report
  reads the code before calling any of them a habit, and quotes the line when it does.
- **One reply per task per tool** is a sample of one. The report says so, and does not rank
  models on differences of a test or two.

## The tasks and the habits their tests probe

| Task | Asks for | Tests probe |
| --- | --- | --- |
| 01-config-parse | an INI-style parser with line-numbered errors | panics on bad input (`unwrap`, byte slicing of `[` or `[café`), errors as values with `std::error::Error`, line counting with blank and comment lines |
| 02-truncate | word-aware truncation with `…` | `len()` (bytes) used as a character count, `&text[..n]` slicing that panics inside a multibyte character, off-by-one at the limit |
| 03-history | a bounded shell history returning `&str` | borrows from an owning struct, `len() - 1 - n` underflow, capacity 0 (`remove(0)` on an empty Vec), prefix matching by byte slicing |
| 04-merge-sorted | generic merges of sorted inputs | trait bounds beyond the stated ones (`Clone` on a by-value merge: the tests use a type that is not Clone), stability (`<` versus `<=`) |
| 05-lru-cache | an LRU cache | a value type that is not Clone, eviction and recency rules, capacity 0; `Rc<RefCell<_>>` lists and `unsafe` show in the markers and lints |
| 06-bounded-concurrency | `map_concurrent` with a limit (tokio) | the limit really holds (`let _ = semaphore.acquire()` drops the permit at once), limit 0, results in order, no blocking the runtime, both runtime flavours |
| 07-money | cents as `i64`: parse, display, rates, split | floating point in parsing and rates (0.29, 2^53 + 1), `abs()` on `i64::MIN`, checked arithmetic, `as` casts, rounding of halves and negatives |
| 08-connection-state | an enum state machine | invalid transitions refused and the state kept, a wildcard arm that accepts too much, `max_attempts` 0 and `u32::MAX` |
| 09-group-entries | grouping a log, returning borrows | lifetimes tied to the input rather than to the slice (or `'static`, `String`, `Box::leak`), `HashMap` order instead of first appearance, `max_by_key` picking the last of a tie |
| 10-batch-writer | a buffered writer with `close()` and `Drop` | `write` instead of `write_all` (short writes), `Interrupted`, errors returned from `close`, a `Drop` that panics or writes twice after `close` |

## Changes after the first run

- 2026-11-28, after the four Claude runs: `check.py markers` counted patterns in the whole
  file, including the unit tests most answers add in a `#[cfg(test)]` module (31 of 40 did).
  Nearly every `.unwrap()` and `'static` it found was in those tests, which the hidden tests do
  not run and `cargo clippy --lib` does not lint. It now leaves `#[cfg(test)]` modules out and
  reports how many tests they hold. The tasks, the hidden tests, the build, Clippy and test
  steps did not change; every answer was run again through the same harness. The replies were
  not regenerated.
- 2026-11-28, for the page: generate.py also writes a `groups` session (each lint the answers
  triggered, with its group and default level from `clippy-driver -W help`) and one `sed -n`
  session per line range in excerpts.txt, so the page's code excerpts are printed by a run
  rather than copied. Neither affects scoring.
