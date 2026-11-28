# 10-batch-writer: tests decided only by the full prompt

The everyday prompt (`prompt-everyday.md`) leaves these choices open, so an answer to it can
fail these tests and still be a reasonable reading of the request. Round two is scored twice:
on every hidden test, and with the tests below left out. Each line is `<test file>::<test>`,
as `check.py test` prints it.

- `batch_writer::the_buffer_is_written_once_it_reaches_the_batch_size`: the exact threshold ("about `batch_bytes`"), and writing the whole buffer
- `batch_writer::exactly_the_batch_size_is_written`: whether reaching exactly `batch_bytes` triggers a write
- `batch_writer::the_batch_size_counts_bytes_not_chars`: it sits on the same exact threshold (5 bytes, batch 5)

## Judgment calls

Kept as normal expectations: lines end in `\n`, `close` and drop write the rest and flush (stated), nothing is written twice, short writes and `Interrupted` are handled as `io::Write` requires, errors from writing and flushing are returned, and dropping never panics.
