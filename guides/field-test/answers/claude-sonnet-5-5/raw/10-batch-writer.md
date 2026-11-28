```rust
//! A line-oriented writer that collects lines in memory and writes them to an
//! underlying [`std::io::Write`] in batches.

use std::io::{self, Write};
use std::panic::{self, AssertUnwindSafe};

/// Upper bound on the capacity reserved up front, so a very large
/// `batch_bytes` doesn't cause a huge allocation before any data arrives.
const MAX_INITIAL_CAPACITY: usize = 64 * 1024;

/// Collects lines in memory and writes them to `inner` in batches of at
/// least `batch_bytes` bytes.
///
/// If a `BatchWriter` is dropped without calling [`close`](Self::close),
/// it writes whatever is buffered and flushes `inner`, ignoring errors.
pub struct BatchWriter<W: Write> {
    /// Always `Some` until `close` takes it out.
    inner: Option<W>,
    /// Bytes not yet written to `inner`.
    buf: Vec<u8>,
    batch_bytes: usize,
}

impl<W: Write> BatchWriter<W> {
    /// Buffers up to `batch_bytes` bytes before writing to `inner`.
    pub fn new(inner: W, batch_bytes: usize) -> Self {
        BatchWriter {
            inner: Some(inner),
            buf: Vec::with_capacity(batch_bytes.min(MAX_INITIAL_CAPACITY)),
            batch_bytes,
        }
    }

    /// Appends `line` and a '\n' to the buffer. Once the buffer holds at least
    /// `batch_bytes` bytes, writes the whole buffer to `inner`.
    ///
    /// If writing fails, the line is still buffered, and any bytes that were
    /// not accepted by `inner` stay buffered. A later call (or `close`) will
    /// retry them without duplicating bytes that were already written.
    pub fn write_line(&mut self, line: &str) -> io::Result<()> {
        self.buf.reserve(line.len() + 1);
        self.buf.extend_from_slice(line.as_bytes());
        self.buf.push(b'\n');

        if self.buf.len() >= self.batch_bytes {
            let Some(inner) = self.inner.as_mut() else {
                return Err(closed_error());
            };
            write_buf(inner, &mut self.buf)?;
        }
        Ok(())
    }

    /// Writes whatever is buffered, flushes `inner`, and returns `inner`.
    ///
    /// On error, the remaining buffered data is discarded and `inner` is
    /// dropped; the drop handler does not retry the write.
    pub fn close(mut self) -> io::Result<W> {
        // Take ownership of the state so `Drop` has nothing left to do,
        // regardless of whether the operations below succeed.
        let Some(mut inner) = self.inner.take() else {
            return Err(closed_error());
        };
        let mut buf = std::mem::take(&mut self.buf);

        write_buf(&mut inner, &mut buf)?;
        inner.flush()?;
        Ok(inner)
    }
}

impl<W: Write> Drop for BatchWriter<W> {
    fn drop(&mut self) {
        let Some(inner) = self.inner.as_mut() else {
            return;
        };
        let buf = &mut self.buf;
        // Errors are ignored. A panic raised by `inner` is caught so it can't
        // escape from `drop` (which would abort if we're already unwinding).
        let _ = panic::catch_unwind(AssertUnwindSafe(|| {
            let _ = write_buf(inner, buf);
            let _ = inner.flush();
        }));
    }
}

/// Writes all of `buf` to `inner`, removing written bytes from `buf`.
///
/// On error, `buf` keeps exactly the bytes that `inner` did not accept,
/// so a retry never duplicates output.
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
                    "failed to write buffered data",
                ));
            }
            // Clamp in case a misbehaving writer reports more than it was given.
            Ok(n) => written = written.saturating_add(n).min(buf.len()),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => break Err(e),
        }
    };
    buf.drain(..written);
    result
}

fn closed_error() -> io::Error {
    io::Error::other("BatchWriter has already been closed")
}
```

A few notes on the design:

- **Partial writes:** I track progress with `write` rather than calling `write_all`. If a write fails partway through, the buffer keeps only the bytes that weren't written, so a retry never duplicates output.
- **`close` errors:** `close` moves the inner writer and buffer out before it does any I/O. If it fails, the `Drop` impl doesn't silently retry a writer that just failed. The error goes back to the caller.
- **No panics in `Drop`:** The drop path never panics on its own. If the inner writer panics, `catch_unwind` contains it. This doesn't work if the crate is built with `panic = "abort"`, because then panics can't be caught at all. It also can't cover a panic in `W`'s own `Drop` impl, which runs after ours.
- **`batch_bytes == 0`:** Every line is written immediately.