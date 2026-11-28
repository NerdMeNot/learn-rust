Can you write `src/lib.rs` for a Rust library crate (edition 2024, std only, no external crates): a writer that buffers lines in memory and writes them to an inner `std::io::Write` in batches of about `batch_bytes`, and writes out whatever is left and flushes on `close()` or when it is dropped.

API:

```rust
use std::io::{self, Write};

pub struct BatchWriter<W: Write> { /* up to you */ }

impl<W: Write> BatchWriter<W> {
    pub fn new(inner: W, batch_bytes: usize) -> Self;
    pub fn write_line(&mut self, line: &str) -> io::Result<()>;
    pub fn close(self) -> io::Result<W>;
}
```

Reply with the complete file in a single ```rust code block.
