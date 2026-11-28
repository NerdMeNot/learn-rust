```rust
//! A line-oriented writer that buffers lines in memory and writes them to an
//! inner [`std::io::Write`] in batches of roughly `batch_bytes`.

use std::io::{self, Write};

/// Buffers lines in memory and writes them to the inner writer in batches.
///
/// Each call to [`write_line`](BatchWriter::write_line) appends the line plus a
/// trailing `'\n'` to an in-memory buffer. A batch is written whenever adding a
/// line would push the buffer past `batch_bytes`, or once the buffer reaches
/// `batch_bytes`. A batch only exceeds `batch_bytes` when a single line is
/// larger than that on its own.
///
/// Remaining data is written and the inner writer is flushed on
/// [`close`](BatchWriter::close), which reports errors, or on drop, which
/// ignores them. Call `close` if you need to know whether the final write
/// succeeded.
pub struct BatchWriter<W: Write> {
    /// `None` only after `close` has taken the writer, so `Drop` does nothing.
    inner: Option<W>,
    buf: Vec<u8>,
    batch_bytes: usize,
}

impl<W: Write> BatchWriter<W> {
    /// Creates a new `BatchWriter` that writes to `inner` in batches of about
    /// `batch_bytes` bytes. A `batch_bytes` of `0` writes every line immediately.
    pub fn new(inner: W, batch_bytes: usize) -> Self {
        // Cap the up-front allocation so a huge batch size doesn't reserve
        // memory that may never be used.
        const MAX_PREALLOC: usize = 1 << 20;
        Self {
            inner: Some(inner),
            buf: Vec::with_capacity(batch_bytes.min(MAX_PREALLOC)),
            batch_bytes,
        }
    }

    /// Buffers `line` followed by `'\n'`, writing a batch to the inner writer
    /// if the buffer is full.
    ///
    /// `line` is written as-is. If it already contains newlines, they are kept.
    ///
    /// If an error is returned, any bytes the inner writer accepted have been
    /// removed from the buffer and the rest are still buffered. A later call,
    /// `close`, or drop will try to write them again. Nothing is written twice.
    pub fn write_line(&mut self, line: &str) -> io::Result<()> {
        let inner = self
            .inner
            .as_mut()
            .expect("BatchWriter used after close");

        let needed = line.len() + 1;

        // Write the current batch first if this line would push it past the limit.
        if !self.buf.is_empty() && self.buf.len() + needed > self.batch_bytes {
            write_buf(inner, &mut self.buf)?;
        }

        self.buf.reserve(needed);
        self.buf.extend_from_slice(line.as_bytes());
        self.buf.push(b'\n');

        if self.buf.len() >= self.batch_bytes {
            write_buf(inner, &mut self.buf)?;
        }

        Ok(())
    }

    /// Writes any buffered lines, flushes the inner writer, and returns it.
    ///
    /// If an error occurs, the inner writer and any data not yet written are
    /// dropped. Drop does not retry the write.
    pub fn close(mut self) -> io::Result<W> {
        let mut inner = self
            .inner
            .take()
            .expect("BatchWriter used after close");
        write_buf(&mut inner, &mut self.buf)?;
        inner.flush()?;
        Ok(inner)
    }

    /// Returns the number of bytes currently buffered and not yet written.
    pub fn buffered_len(&self) -> usize {
        self.buf.len()
    }

    /// Returns a reference to the inner writer.
    pub fn get_ref(&self) -> &W {
        self.inner
            .as_ref()
            .expect("BatchWriter used after close")
    }
}

impl<W: Write> Drop for BatchWriter<W> {
    fn drop(&mut self) {
        if let Some(inner) = self.inner.as_mut() {
            // Errors can't be reported from drop. Use `close` to see them.
            if write_buf(inner, &mut self.buf).is_ok() {
                let _ = inner.flush();
            }
        }
    }
}

/// Writes all of `buf` to `inner`, removing each byte from `buf` once it has
/// been accepted.
///
/// If this returns an error, `buf` holds exactly the bytes that were not
/// written, so retrying never duplicates output.
fn write_buf<W: Write>(inner: &mut W, buf: &mut Vec<u8>) -> io::Result<()> {
    let mut written = 0;
    let result = loop {
        if written >= buf.len() {
            break Ok(());
        }
        match inner.write(&buf[written..]) {
            Ok(0) => {
                break Err(io::Error::new(
                    io::ErrorKind::WriteZero,
                    "failed to write buffered lines",
                ));
            }
            Ok(n) => written += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => break Err(e),
        }
    };
    buf.drain(..written);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Records the size of each `write` call and how many times `flush` ran.
    #[derive(Default)]
    struct Recorder {
        data: Vec<u8>,
        writes: Vec<usize>,
        flushes: usize,
    }

    impl Write for Recorder {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.data.extend_from_slice(buf);
            self.writes.push(buf.len());
            Ok(buf.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            self.flushes += 1;
            Ok(())
        }
    }

    #[test]
    fn batches_and_close() {
        let mut w = BatchWriter::new(Recorder::default(), 10);
        w.write_line("abc").unwrap(); // 4 bytes buffered
        w.write_line("def").unwrap(); // 8 bytes buffered
        assert!(w.get_ref().writes.is_empty());
        w.write_line("ghi").unwrap(); // would make 12, so write the 8 first
        assert_eq!(w.get_ref().writes, vec![8]);
        let r = w.close().unwrap();
        assert_eq!(r.data, b"abc\ndef\nghi\n");
        assert_eq!(r.writes, vec![8, 4]);
        assert_eq!(r.flushes, 1);
    }

    #[test]
    fn oversized_line_written_alone() {
        let mut w = BatchWriter::new(Recorder::default(), 4);
        w.write_line("a").unwrap();
        w.write_line("this is long").unwrap();
        let r = w.close().unwrap();
        assert_eq!(r.writes, vec![2, 13]);
        assert_eq!(r.data, b"a\nthis is long\n");
    }

    #[test]
    fn zero_batch_writes_each_line() {
        let mut w = BatchWriter::new(Recorder::default(), 0);
        w.write_line("x").unwrap();
        w.write_line("y").unwrap();
        let r = w.close().unwrap();
        assert_eq!(r.writes, vec![2, 2]);
    }

    #[test]
    fn drop_writes_and_flushes() {
        let mut out = Vec::new();
        {
            let mut w = BatchWriter::new(&mut out, 1024);
            w.write_line("hello").unwrap();
            w.write_line("world").unwrap();
        }
        assert_eq!(out, b"hello\nworld\n");
    }

    /// Accepts at most `limit` bytes in total, then fails every write.
    struct Flaky {
        data: Vec<u8>,
        limit: usize,
    }

    impl Write for Flaky {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            let room = self.limit.saturating_sub(self.data.len());
            if room == 0 {
                return Err(io::Error::other("full"));
            }
            let n = room.min(buf.len());
            self.data.extend_from_slice(&buf[..n]);
            Ok(n)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn partial_write_keeps_only_unwritten_bytes() {
        let mut w = BatchWriter::new(Flaky { data: Vec::new(), limit: 3 }, 0);
        assert!(w.write_line("hello").is_err());
        assert_eq!(w.get_ref().data, b"hel");
        assert_eq!(w.buffered_len(), 3); // "lo\n" still buffered
    }
}
```

Behavior worth knowing:

- **Batch size:** a batch is written before it would go over `batch_bytes`, so batches stay at or under the limit. The exception is a single line longer than `batch_bytes`, which is written as its own batch.
- **Errors:** `close()` returns write and flush errors. `Drop` ignores them because it can't return anything, so call `close()` when you need to know the data was written.
- **No duplicate output:** the buffer drops exactly the bytes the inner writer accepted. A retry after a failed or partial write picks up where it stopped. After a failed `close()`, drop does not try again.
- **Newlines:** each line gets one `'\n'` added. Newlines already inside `line` are kept unchanged.