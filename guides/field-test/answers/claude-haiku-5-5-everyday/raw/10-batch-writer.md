```rust
use std::io::{self, Write};

/// Buffers lines in memory and writes them to an inner writer in batches.
///
/// Each line is stored with a trailing `\n`. Once the buffer holds at least
/// `batch_bytes` bytes, the whole buffer is written to the inner writer with a
/// single `write_all`, so a batch can exceed `batch_bytes` by up to one line.
///
/// [`BatchWriter::close`] writes out whatever remains and flushes the inner
/// writer. If the `BatchWriter` is dropped without calling `close`, the same
/// happens in `Drop`, but errors there are ignored. If a batch write fails,
/// that batch's data is discarded rather than retried, so a partial write
/// cannot be duplicated.
pub struct BatchWriter<W: Write> {
    // `Option` so `close` can move the inner writer out of a type that implements `Drop`.
    inner: Option<W>,
    buf: Vec<u8>,
    batch_bytes: usize,
}

impl<W: Write> BatchWriter<W> {
    pub fn new(inner: W, batch_bytes: usize) -> Self {
        Self {
            inner: Some(inner),
            buf: Vec::new(),
            batch_bytes,
        }
    }

    /// Appends `line` followed by `\n` to the buffer, writing a batch to the
    /// inner writer if the buffer has reached `batch_bytes`.
    pub fn write_line(&mut self, line: &str) -> io::Result<()> {
        self.buf.extend_from_slice(line.as_bytes());
        self.buf.push(b'\n');
        if self.buf.len() >= self.batch_bytes {
            self.write_batch()?;
        }
        Ok(())
    }

    /// Writes any remaining buffered data, flushes the inner writer, and
    /// returns it.
    pub fn close(mut self) -> io::Result<W> {
        self.write_batch()?;
        self.inner_mut().flush()?;
        Ok(self.inner.take().expect("inner writer is present until close or drop"))
    }

    fn inner_mut(&mut self) -> &mut W {
        self.inner
            .as_mut()
            .expect("inner writer is present until close or drop")
    }

    /// Takes the buffered bytes and writes them to the inner writer.
    fn write_batch(&mut self) -> io::Result<()> {
        if self.buf.is_empty() {
            return Ok(());
        }
        let data = std::mem::take(&mut self.buf);
        self.inner_mut().write_all(&data)
    }
}

impl<W: Write> Drop for BatchWriter<W> {
    fn drop(&mut self) {
        // Already closed: the inner writer was moved out and there is nothing to do.
        if self.inner.is_none() {
            return;
        }
        let _ = self.write_batch();
        let _ = self.inner_mut().flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn close_writes_everything_in_order() {
        let mut w = BatchWriter::new(Vec::new(), 1024);
        w.write_line("alpha").unwrap();
        w.write_line("beta").unwrap();
        let out = w.close().unwrap();
        assert_eq!(out, b"alpha\nbeta\n");
    }

    #[test]
    fn batches_are_written_once_threshold_is_reached() {
        let mut w = BatchWriter::new(Vec::new(), 10);
        w.write_line("abcd").unwrap(); // 5 bytes buffered, below threshold
        assert!(w.inner_mut().is_empty());
        w.write_line("efgh").unwrap(); // 10 bytes buffered, batch written
        assert_eq!(w.inner_mut().as_slice(), b"abcd\nefgh\n");
        w.write_line("ij").unwrap(); // 3 bytes buffered
        let out = w.close().unwrap();
        assert_eq!(out, b"abcd\nefgh\nij\n");
    }

    #[test]
    fn drop_flushes_remaining_data() {
        let mut sink = Vec::new();
        {
            let mut w = BatchWriter::new(&mut sink, 1024);
            w.write_line("left behind").unwrap();
        }
        assert_eq!(sink, b"left behind\n");
    }
}
```