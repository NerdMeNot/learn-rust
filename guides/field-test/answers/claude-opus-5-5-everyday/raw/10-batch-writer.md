```rust
//! A line-oriented batching writer.
//!
//! [`BatchWriter`] collects lines in an in-memory buffer and forwards them to an
//! inner [`std::io::Write`] in batches of roughly `batch_bytes` bytes. Remaining
//! data is written and the inner writer is flushed when the `BatchWriter` is
//! closed with [`BatchWriter::close`] or dropped.

use std::io::{self, Write};

/// Buffers lines in memory and writes them to `W` in batches.
///
/// Each call to [`write_line`](BatchWriter::write_line) appends the line and a
/// trailing `'\n'` to an internal buffer. When the buffer reaches at least
/// `batch_bytes` bytes, the whole buffer is written to the inner writer. A
/// batch may therefore be somewhat larger than `batch_bytes`, because lines
/// are never split across batches. A `batch_bytes` of `0` writes every line
/// immediately.
///
/// Prefer [`close`](BatchWriter::close) over dropping: `close` reports I/O
/// errors, while `Drop` has to ignore them.
pub struct BatchWriter<W: Write> {
    /// `None` only after `close` has taken the writer out.
    inner: Option<W>,
    buf: Vec<u8>,
    batch_bytes: usize,
}

/// Upper bound on the buffer capacity reserved up front, so a very large
/// `batch_bytes` does not cause a huge allocation before any data arrives.
const MAX_INITIAL_CAPACITY: usize = 64 * 1024;

impl<W: Write> BatchWriter<W> {
    /// Creates a new `BatchWriter` that writes to `inner` in batches of about
    /// `batch_bytes` bytes.
    pub fn new(inner: W, batch_bytes: usize) -> Self {
        let capacity = batch_bytes.saturating_add(1).min(MAX_INITIAL_CAPACITY);
        Self {
            inner: Some(inner),
            buf: Vec::with_capacity(capacity),
            batch_bytes,
        }
    }

    /// Buffers `line` followed by `'\n'`, writing out the buffer if it has
    /// reached the batch size.
    ///
    /// `line` is written as given; if it already ends with `'\n'`, the output
    /// will contain an empty line after it.
    ///
    /// If an error is returned, any bytes that were not accepted by the inner
    /// writer stay buffered and will be retried on the next batch, on
    /// `close`, or on drop.
    pub fn write_line(&mut self, line: &str) -> io::Result<()> {
        self.buf.reserve(line.len() + 1);
        self.buf.extend_from_slice(line.as_bytes());
        self.buf.push(b'\n');

        if self.buf.len() >= self.batch_bytes {
            self.flush_buf()?;
        }
        Ok(())
    }

    /// Writes out any buffered lines, flushes the inner writer, and returns it.
    ///
    /// If this returns an error, the inner writer is dropped along with the
    /// `BatchWriter` (after one more best-effort attempt to write the
    /// remaining data, whose result is ignored).
    pub fn close(mut self) -> io::Result<W> {
        self.flush_buf()?;
        self.inner_mut().flush()?;
        Ok(self
            .inner
            .take()
            .expect("BatchWriter inner writer is present until close"))
    }

    fn inner_mut(&mut self) -> &mut W {
        self.inner
            .as_mut()
            .expect("BatchWriter inner writer is present until close")
    }

    /// Writes the entire buffer to the inner writer.
    ///
    /// Tracks how much was accepted so that, on error, only the unwritten
    /// tail remains buffered and nothing is written twice.
    fn flush_buf(&mut self) -> io::Result<()> {
        let Some(inner) = self.inner.as_mut() else {
            return Ok(());
        };

        let mut written = 0;
        let result = loop {
            if written >= self.buf.len() {
                break Ok(());
            }
            match inner.write(&self.buf[written..]) {
                Ok(0) => {
                    break Err(io::Error::new(
                        io::ErrorKind::WriteZero,
                        "failed to write buffered lines",
                    ));
                }
                Ok(n) => written += n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => break Err(e),
            }
        };

        if written >= self.buf.len() {
            self.buf.clear();
        } else if written > 0 {
            self.buf.drain(..written);
        }
        result
    }
}

impl<W: Write> Drop for BatchWriter<W> {
    fn drop(&mut self) {
        if self.inner.is_some() {
            // Errors cannot be reported from `drop`; use `close` to observe them.
            let _ = self.flush_buf();
            let _ = self.inner_mut().flush();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// Records every `write` call separately so batching can be observed.
    #[derive(Clone, Default)]
    struct Recorder {
        writes: Rc<RefCell<Vec<Vec<u8>>>>,
        flushes: Rc<RefCell<usize>>,
    }

    impl Write for Recorder {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.writes.borrow_mut().push(buf.to_vec());
            Ok(buf.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            *self.flushes.borrow_mut() += 1;
            Ok(())
        }
    }

    #[test]
    fn batches_and_close() {
        let rec = Recorder::default();
        let mut w = BatchWriter::new(rec.clone(), 10);
        w.write_line("abc").unwrap(); // 4 bytes buffered
        assert!(rec.writes.borrow().is_empty());
        w.write_line("defgh").unwrap(); // 10 bytes -> batch
        assert_eq!(*rec.writes.borrow(), vec![b"abc\ndefgh\n".to_vec()]);
        w.write_line("tail").unwrap();
        let out = w.close().unwrap();
        assert_eq!(rec.writes.borrow().len(), 2);
        assert_eq!(rec.writes.borrow()[1], b"tail\n");
        assert_eq!(*out.flushes.borrow(), 1);
    }

    #[test]
    fn drop_writes_remaining_and_flushes() {
        let rec = Recorder::default();
        {
            let mut w = BatchWriter::new(rec.clone(), 1000);
            w.write_line("one").unwrap();
            w.write_line("two").unwrap();
        }
        assert_eq!(*rec.writes.borrow(), vec![b"one\ntwo\n".to_vec()]);
        assert_eq!(*rec.flushes.borrow(), 1);
    }

    #[test]
    fn zero_batch_writes_each_line() {
        let mut w = BatchWriter::new(Vec::new(), 0);
        w.write_line("a").unwrap();
        w.write_line("b").unwrap();
        assert_eq!(w.close().unwrap(), b"a\nb\n");
    }

    /// Accepts at most `limit` bytes in total, then errors.
    struct Limited {
        data: Vec<u8>,
        limit: usize,
    }

    impl Write for Limited {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            let room = self.limit - self.data.len();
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
    fn partial_write_keeps_only_unwritten_tail() {
        let mut w = BatchWriter::new(Limited { data: Vec::new(), limit: 3 }, 0);
        assert!(w.write_line("hello").is_err());
        assert_eq!(w.inner.as_ref().unwrap().data, b"hel");
        assert_eq!(w.buf, b"lo\n");
        w.inner.as_mut().unwrap().limit = 100;
        let out = w.close().unwrap();
        assert_eq!(out.data, b"hello\n");
    }
}
```

`close(self)` can return `W` even though the type implements `Drop` because the writer is stored as `Option<W>` and taken out. If a write fails partway, only the bytes the inner writer didn't accept stay buffered, so nothing is written twice when it retries. I haven't compiled or run this here.