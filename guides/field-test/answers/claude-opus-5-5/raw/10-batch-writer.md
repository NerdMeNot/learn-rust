```rust
//! A line-oriented writer that batches output in memory before handing it to
//! an underlying [`std::io::Write`].

use std::io::{self, Write};
use std::panic::{self, AssertUnwindSafe};

/// Upper bound on the buffer capacity reserved up front, so a very large
/// `batch_bytes` doesn't trigger a huge allocation before any data arrives.
const MAX_INITIAL_CAPACITY: usize = 64 * 1024;

/// Collects lines in memory and writes them to `inner` in batches.
pub struct BatchWriter<W: Write> {
    /// Always `Some` until `close` takes it. `close` consumes `self`, so no
    /// other method can observe `None`.
    inner: Option<W>,
    buf: Vec<u8>,
    batch_bytes: usize,
}

impl<W: Write> BatchWriter<W> {
    /// Buffers up to `batch_bytes` bytes before writing to `inner`.
    pub fn new(inner: W, batch_bytes: usize) -> Self {
        let capacity = batch_bytes.saturating_add(1).min(MAX_INITIAL_CAPACITY);
        Self {
            inner: Some(inner),
            buf: Vec::with_capacity(capacity),
            batch_bytes,
        }
    }

    /// Appends `line` and a '\n' to the buffer. Once the buffer holds at least
    /// `batch_bytes` bytes, writes the whole buffer to `inner`.
    ///
    /// If writing fails, any bytes that were not accepted by `inner` stay
    /// buffered, so nothing is duplicated or silently lost on a later attempt.
    pub fn write_line(&mut self, line: &str) -> io::Result<()> {
        self.buf.reserve(line.len().saturating_add(1));
        self.buf.extend_from_slice(line.as_bytes());
        self.buf.push(b'\n');

        if self.buf.len() >= self.batch_bytes {
            let inner = self
                .inner
                .as_mut()
                .expect("inner writer is present until close()");
            write_out(inner, &mut self.buf)?;
        }
        Ok(())
    }

    /// Writes whatever is buffered, flushes `inner`, and returns `inner`.
    ///
    /// On error, `inner` and any unwritten data are dropped; the drop handler
    /// does not retry.
    pub fn close(mut self) -> io::Result<W> {
        // Taking `inner` turns the `Drop` impl into a no-op for this value.
        let mut inner = self
            .inner
            .take()
            .expect("inner writer is present until close()");
        write_out(&mut inner, &mut self.buf)?;
        inner.flush()?;
        Ok(inner)
    }
}

impl<W: Write> Drop for BatchWriter<W> {
    fn drop(&mut self) {
        let Some(inner) = self.inner.as_mut() else {
            return; // already closed
        };
        let buf = &mut self.buf;
        // Errors are ignored, and a panic from the inner writer is contained
        // so it can never escape this destructor (which would abort if the
        // thread were already unwinding).
        let _ = panic::catch_unwind(AssertUnwindSafe(|| {
            let _ = write_out(inner, buf);
            let _ = inner.flush();
        }));
    }
}

/// Writes all of `buf` to `inner`, removing from `buf` exactly the bytes that
/// `inner` accepted. On success `buf` is empty; on error it holds only the
/// bytes that were not written.
fn write_out<W: Write>(inner: &mut W, buf: &mut Vec<u8>) -> io::Result<()> {
    let mut written = 0;
    let result = loop {
        if written == buf.len() {
            break Ok(());
        }
        match inner.write(&buf[written..]) {
            Ok(0) => {
                break Err(io::Error::new(
                    io::ErrorKind::WriteZero,
                    "failed to write buffered data",
                ));
            }
            // Clamp in case a misbehaving writer reports more than it was given.
            Ok(n) => written += n.min(buf.len() - written),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => break Err(e),
        }
    };
    buf.drain(..written);
    result
}
```

Notes:
- `inner` is an `Option<W>` so `close(self)` can move it out despite the `Drop` impl.
- I write with a manual `write` loop instead of `write_all`. That way, after a partial write failure, only the unwritten bytes stay buffered, and a retry or the drop handler won't send duplicate data.
- The drop handler uses `catch_unwind`, so a panicking inner writer can't propagate out of `drop`. That protection doesn't apply under `panic = "abort"`, and it doesn't cover `W`'s own destructor, which runs after ours.
- `batch_bytes == 0` means every `write_line` writes immediately.