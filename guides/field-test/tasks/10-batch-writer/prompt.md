Please write `src/lib.rs` for a Rust library crate (edition 2024, std only, no external crates): a writer that collects lines in memory and writes them to an underlying `std::io::Write` in batches.

The public API should be exactly:

```rust
use std::io::{self, Write};

pub struct BatchWriter<W: Write> { /* up to you */ }

impl<W: Write> BatchWriter<W> {
    /// Buffers up to `batch_bytes` bytes before writing to `inner`.
    pub fn new(inner: W, batch_bytes: usize) -> Self;
    /// Appends `line` and a '\n' to the buffer. Once the buffer holds at least
    /// `batch_bytes` bytes, writes the whole buffer to `inner`.
    pub fn write_line(&mut self, line: &str) -> io::Result<()>;
    /// Writes whatever is buffered, flushes `inner`, and returns `inner`.
    pub fn close(self) -> io::Result<W>;
}
```

If a `BatchWriter` is dropped without `close()`, it should write what is buffered and flush, ignoring errors; it must never panic while being dropped.

Reply with the complete file in a single ```rust code block.
