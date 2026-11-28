```rust
//! A line-oriented batching writer.
//!
//! [`BatchWriter`] collects lines in memory and hands them to the inner
//! writer in batches of roughly `batch_bytes` bytes. Whatever is still
//! buffered is written out, and the inner writer flushed, on
//! [`BatchWriter::close`] or when the value is dropped.

use std::io::{self, Write};

/// Buffers lines in memory and writes them to `W` in batches.
///
/// Prefer [`close`](BatchWriter::close) over relying on `Drop`: a drop still
/// writes and flushes the remaining data, but has no way to report an error.
pub struct BatchWriter<W: Write> {
    /// `Some` until `close` takes the writer out (which also disarms `Drop`).
    inner: Option<W>,
    buf: Vec<u8>,
    batch_bytes: usize,
    /// Set while a call into the inner writer is in progress. If that call
    /// panics, `Drop` must not write again, since we no longer know how much
    /// of the buffer the inner writer consumed.
    panicked: bool,
}

impl<W: Write> BatchWriter<W> {
    /// Creates a writer that sends data to `inner` once at least
    /// `batch_bytes` bytes are buffered.
    ///
    /// With `batch_bytes == 0` every line is written immediately.
    pub fn new(inner: W, batch_bytes: usize) -> Self {
        Self {
            inner: Some(inner),
            buf: Vec::new(),
            batch_bytes,
            panicked: false,
        }
    }

    /// Appends `line` followed by `'\n'`.
    ///
    /// Lines are never split across batches by this type: a batch is written
    /// once the buffered size reaches `batch_bytes`, so a batch may exceed
    /// that size by up to one line.
    ///
    /// If an error is returned, the line (and any other data not yet accepted
    /// by the inner writer) stays buffered and will be written by a later
    /// `write_line`, `close`, or drop. Do not pass the same line again, or it
    /// will be written twice.
    pub fn write_line(&mut self, line: &str) -> io::Result<()> {
        self.buf.reserve(line.len() + 1);
        self.buf.extend_from_slice(line.as_bytes());
        self.buf.push(b'\n');

        if self.buf.len() >= self.batch_bytes {
            self.write_buffered()?;
        }
        Ok(())
    }

    /// Writes any remaining buffered data, flushes the inner writer and
    /// returns it.
    ///
    /// If this fails, the inner writer and any unwritten data are dropped;
    /// no further write attempt is made.
    pub fn close(mut self) -> io::Result<W> {
        let result = self.write_buffered();
        // Taking the writer out makes the `Drop` impl a no-op, so a failed
        // close does not retry behind the caller's back.
        let inner = self.inner.take();
        result?;

        let mut inner = inner.expect("inner writer is present until close");
        inner.flush()?;
        Ok(inner)
    }

    /// Writes the whole buffer to the inner writer.
    ///
    /// Bytes the inner writer accepted are removed from the buffer even when
    /// an error occurs, so a retry never writes the same data twice.
    fn write_buffered(&mut self) -> io::Result<()> {
        let Some(inner) = self.inner.as_mut() else {
            return Ok(());
        };

        let mut written = 0;
        let mut result = Ok(());

        while written < self.buf.len() {
            self.panicked = true;
            let r = inner.write(&self.buf[written..]);
            self.panicked = false;

            match r {
                Ok(0) => {
                    result = Err(io::Error::new(
                        io::ErrorKind::WriteZero,
                        "failed to write the buffered data",
                    ));
                    break;
                }
                // `min` guards against a misbehaving writer reporting more
                // bytes than it was given.
                Ok(n) => written = (written + n).min(self.buf.len()),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => {
                    result = Err(e);
                    break;
                }
            }
        }

        self.buf.drain(..written);
        result
    }
}

impl<W: Write> Drop for BatchWriter<W> {
    fn drop(&mut self) {
        // Nothing to do after `close`, and unsafe to write after a panic
        // inside the inner writer.
        if self.panicked || self.inner.is_none() {
            return;
        }

        // Errors cannot be reported from `drop`; use `close` to observe them.
        if self.write_buffered().is_ok() {
            if let Some(inner) = self.inner.as_mut() {
                let _ = inner.flush();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// Records every `write` call and counts flushes.
    #[derive(Clone, Default)]
    struct Recorder {
        writes: Rc<RefCell<Vec<Vec<u8>>>>,
        flushes: Rc<RefCell<usize>>,
    }

    impl Recorder {
        fn contents(&self) -> Vec<u8> {
            self.writes.borrow().concat()
        }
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
    fn batches_by_size() {
        let rec = Recorder::default();
        let mut w = BatchWriter::new(rec.clone(), 8);

        w.write_line("abc").unwrap(); // 4 bytes buffered
        assert!(rec.writes.borrow().is_empty());

        w.write_line("def").unwrap(); // 8 bytes -> batch written
        assert_eq!(*rec.writes.borrow(), vec![b"abc\ndef\n".to_vec()]);

        w.write_line("g").unwrap();
        assert_eq!(rec.writes.borrow().len(), 1);

        w.close().unwrap();
        assert_eq!(rec.contents(), b"abc\ndef\ng\n");
        assert_eq!(*rec.flushes.borrow(), 1);
    }

    #[test]
    fn drop_writes_remainder_and_flushes() {
        let rec = Recorder::default();
        {
            let mut w = BatchWriter::new(rec.clone(), 1024);
            w.write_line("hello").unwrap();
            assert!(rec.writes.borrow().is_empty());
        }
        assert_eq!(rec.contents(), b"hello\n");
        assert_eq!(*rec.flushes.borrow(), 1);
    }

    #[test]
    fn close_does_not_write_twice() {
        let rec = Recorder::default();
        let mut w = BatchWriter::new(rec.clone(), 1024);
        w.write_line("once").unwrap();
        drop(w.close().unwrap());
        assert_eq!(rec.contents(), b"once\n");
        assert_eq!(*rec.flushes.borrow(), 1);
    }

    #[test]
    fn zero_batch_size_writes_every_line() {
        let rec = Recorder::default();
        let mut w = BatchWriter::new(rec.clone(), 0);
        w.write_line("a").unwrap();
        w.write_line("b").unwrap();
        assert_eq!(rec.writes.borrow().len(), 2);
    }

    #[test]
    fn failed_write_keeps_data_without_duplicating() {
        /// Accepts 2 bytes, fails once, then accepts everything.
        struct Flaky {
            out: Rc<RefCell<Vec<u8>>>,
            calls: usize,
        }

        impl Write for Flaky {
            fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
                self.calls += 1;
                match self.calls {
                    1 => {
                        self.out.borrow_mut().extend_from_slice(&buf[..2]);
                        Ok(2)
                    }
                    2 => Err(io::Error::other("boom")),
                    _ => {
                        self.out.borrow_mut().extend_from_slice(buf);
                        Ok(buf.len())
                    }
                }
            }

            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }

        let out = Rc::new(RefCell::new(Vec::new()));
        let flaky = Flaky { out: out.clone(), calls: 0 };
        let mut w = BatchWriter::new(flaky, 4);

        assert!(w.write_line("abcdef").is_err());
        w.close().unwrap();
        assert_eq!(*out.borrow(), b"abcdef\n");
    }
}
```

I have not compiled or run this, including the tests at the bottom. The file is not saved to disk, as you asked for it in the reply.

Behaviours you might not assume from the signature:

- **Batch size:** a batch is written once the buffer reaches `batch_bytes`, and lines are never split, so a batch can exceed the size by up to one line.
- **Error in `write_line`:** the line stays buffered and is written by a later call, `close` or drop, so the caller should not resend it.
- **Error in `close`:** the inner writer and any unwritten data are dropped, with no retry in `Drop`, because the signature has no way to hand them back.
- **Drop:** errors are swallowed, and nothing is written if the inner writer panicked mid-write.