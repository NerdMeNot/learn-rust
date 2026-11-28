```rust
//! A writer that collects lines and writes them to another writer in batches.

use std::io::{self, Write};

pub struct BatchWriter<W: Write> {
    // `None` once `close` has taken it, so `drop` knows there is nothing left to do.
    inner: Option<W>,
    buffer: Vec<u8>,
    batch_bytes: usize,
}

impl<W: Write> BatchWriter<W> {
    /// Buffers up to `batch_bytes` bytes before writing to `inner`.
    pub fn new(inner: W, batch_bytes: usize) -> Self {
        Self {
            inner: Some(inner),
            buffer: Vec::new(),
            batch_bytes,
        }
    }

    /// Appends `line` and a '\n'; writes the buffer out once it holds `batch_bytes` bytes.
    pub fn write_line(&mut self, line: &str) -> io::Result<()> {
        self.buffer.extend_from_slice(line.as_bytes());
        self.buffer.push(b'\n');
        if self.buffer.len() >= self.batch_bytes {
            self.write_buffer()?;
        }
        Ok(())
    }

    /// Writes whatever is buffered, flushes `inner`, and returns `inner`.
    pub fn close(mut self) -> io::Result<W> {
        self.write_buffer()?;
        let mut inner = self
            .inner
            .take()
            .ok_or_else(|| io::Error::other("writer already closed"))?;
        inner.flush()?;
        Ok(inner)
    }

    fn write_buffer(&mut self) -> io::Result<()> {
        if let Some(inner) = self.inner.as_mut() {
            // write_all, not write: `write` may take only part of the buffer.
            inner.write_all(&self.buffer)?;
        }
        self.buffer.clear();
        Ok(())
    }
}

impl<W: Write> Drop for BatchWriter<W> {
    fn drop(&mut self) {
        if let Some(mut inner) = self.inner.take() {
            let result = inner.write_all(&self.buffer).and_then(|()| inner.flush());
            // Drop cannot return an error; close() is how a caller sees one.
            drop(result);
        }
    }
}
```
