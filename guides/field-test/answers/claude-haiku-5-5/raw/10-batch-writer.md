```rust
use std::io::{self, Write};

/// Collects lines in memory and writes them to an inner `Write` in batches.
pub struct BatchWriter<W: Write> {
    /// `None` only after `close()` has taken the inner writer.
    inner: Option<W>,
    buf: Vec<u8>,
    batch_bytes: usize,
}

impl<W: Write> BatchWriter<W> {
    /// Buffers up to `batch_bytes` bytes before writing to `inner`.
    pub fn new(inner: W, batch_bytes: usize) -> Self {
        Self {
            inner: Some(inner),
            buf: Vec::with_capacity(batch_bytes.min(64 * 1024)),
            batch_bytes,
        }
    }

    /// Appends `line` and a '\n' to the buffer. Once the buffer holds at least
    /// `batch_bytes` bytes, writes the whole buffer to `inner`.
    pub fn write_line(&mut self, line: &str) -> io::Result<()> {
        self.buf.extend_from_slice(line.as_bytes());
        self.buf.push(b'\n');
        if self.buf.len() >= self.batch_bytes {
            self.write_buffered()?;
        }
        Ok(())
    }

    /// Writes whatever is buffered, flushes `inner`, and returns `inner`.
    pub fn close(mut self) -> io::Result<W> {
        self.write_buffered()?;
        let Some(mut inner) = self.inner.take() else {
            return Err(io::Error::other("BatchWriter already closed"));
        };
        inner.flush()?;
        Ok(inner)
    }

    /// Writes the buffer to `inner` and clears it, whether or not the write
    /// succeeds. Clearing on failure means a partially written batch is never
    /// retried, so it cannot be duplicated; the unwritten data is dropped.
    fn write_buffered(&mut self) -> io::Result<()> {
        if self.buf.is_empty() {
            return Ok(());
        }
        let Some(inner) = self.inner.as_mut() else {
            return Ok(());
        };
        let result = inner.write_all(&self.buf);
        self.buf.clear();
        result
    }
}

impl<W: Write> Drop for BatchWriter<W> {
    /// Writes any buffered data and flushes `inner`, ignoring errors.
    /// Never panics.
    fn drop(&mut self) {
        let _ = self.write_buffered();
        if let Some(inner) = self.inner.as_mut() {
            let _ = inner.flush();
        }
    }
}
```

Choices I made that you may want to change:

- `write_buffered` clears the buffer even when the write fails. Retrying a failed `write_all` could duplicate a partially written batch, so I chose to drop the data instead. Keeping it would be the alternative.
- `inner` is an `Option<W>` so that `close()` can hand back ownership while `Drop` still runs on `self` afterward without writing twice.
- `batch_bytes == 0` means every `write_line` flushes its batch immediately.

I haven't compiled this, since the request was for the file contents only.