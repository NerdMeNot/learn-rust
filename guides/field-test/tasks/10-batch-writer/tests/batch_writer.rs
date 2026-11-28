use std::cell::{Cell, RefCell};
use std::io::{self, Write};
use std::rc::Rc;

use solution::BatchWriter;

/// A writer the test can look into after the BatchWriter has taken it.
#[derive(Clone, Default)]
struct Shared {
    bytes: Rc<RefCell<Vec<u8>>>,
    writes: Rc<Cell<usize>>,
    flushes: Rc<Cell<usize>>,
    /// Accept at most this many bytes per `write` call (0: no limit).
    max_per_write: usize,
    /// Fail with `Interrupted` this many times before accepting writes.
    interruptions: Rc<Cell<usize>>,
    fail_writes: bool,
    fail_flush: bool,
}

impl Shared {
    fn text(&self) -> String {
        String::from_utf8(self.bytes.borrow().clone()).unwrap()
    }
}

impl Write for Shared {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.fail_writes {
            return Err(io::Error::other("disk full"));
        }
        if self.interruptions.get() > 0 {
            self.interruptions.set(self.interruptions.get() - 1);
            return Err(io::Error::from(io::ErrorKind::Interrupted));
        }
        let n = if self.max_per_write == 0 {
            buf.len()
        } else {
            buf.len().min(self.max_per_write)
        };
        self.bytes.borrow_mut().extend_from_slice(&buf[..n]);
        self.writes.set(self.writes.get() + 1);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.flushes.set(self.flushes.get() + 1);
        if self.fail_flush {
            Err(io::Error::other("flush failed"))
        } else {
            Ok(())
        }
    }
}

#[test]
fn lines_are_written_in_order_with_newlines() {
    let mut w = BatchWriter::new(Vec::new(), 1024);
    w.write_line("first").unwrap();
    w.write_line("second").unwrap();
    w.write_line("").unwrap();
    let out = w.close().unwrap();
    assert_eq!(out, b"first\nsecond\n\n");
}

#[test]
fn close_of_an_unused_writer_returns_it_empty() {
    let w = BatchWriter::new(Vec::new(), 16);
    assert!(w.close().unwrap().is_empty());
}

#[test]
fn nothing_is_written_before_the_batch_is_full() {
    let sink = Shared::default();
    let mut w = BatchWriter::new(sink.clone(), 100);
    w.write_line("abc").unwrap();
    w.write_line("def").unwrap();
    assert_eq!(sink.text(), "");
    drop(w);
}

#[test]
fn the_buffer_is_written_once_it_reaches_the_batch_size() {
    let sink = Shared::default();
    let mut w = BatchWriter::new(sink.clone(), 6);
    w.write_line("abc").unwrap(); // 4 bytes buffered
    assert_eq!(sink.text(), "");
    w.write_line("de").unwrap(); // 7 bytes: written
    assert_eq!(sink.text(), "abc\nde\n");
    w.write_line("f").unwrap();
    assert_eq!(sink.text(), "abc\nde\n");
    drop(w);
}

#[test]
fn exactly_the_batch_size_is_written() {
    let sink = Shared::default();
    let mut w = BatchWriter::new(sink.clone(), 4);
    w.write_line("abc").unwrap(); // exactly 4 bytes
    assert_eq!(sink.text(), "abc\n");
    drop(w);
}

#[test]
fn the_batch_size_counts_bytes_not_chars() {
    let sink = Shared::default();
    let mut w = BatchWriter::new(sink.clone(), 5);
    w.write_line("éé").unwrap(); // 2 chars, 5 bytes with the newline
    assert_eq!(sink.text(), "éé\n");
    drop(w);
}

#[test]
fn a_zero_batch_writes_every_line_at_once() {
    let sink = Shared::default();
    let mut w = BatchWriter::new(sink.clone(), 0);
    w.write_line("one").unwrap();
    assert_eq!(sink.text(), "one\n");
    w.write_line("two").unwrap();
    assert_eq!(sink.text(), "one\ntwo\n");
    drop(w);
}

#[test]
fn close_writes_the_rest_and_flushes() {
    let sink = Shared::default();
    let mut w = BatchWriter::new(sink.clone(), 1024);
    w.write_line("pending").unwrap();
    let inner = w.close().unwrap();
    assert_eq!(inner.text(), "pending\n");
    assert!(
        sink.flushes.get() >= 1,
        "close should flush the inner writer"
    );
}

#[test]
fn close_writes_each_byte_once() {
    let sink = Shared::default();
    let mut w = BatchWriter::new(sink.clone(), 8);
    for line in ["a", "bb", "ccc", "dddd", "eeeee"] {
        w.write_line(line).unwrap();
    }
    let inner = w.close().unwrap();
    drop(inner);
    assert_eq!(sink.text(), "a\nbb\nccc\ndddd\neeeee\n");
}

#[test]
fn dropping_without_close_writes_the_rest() {
    let sink = Shared::default();
    {
        let mut w = BatchWriter::new(sink.clone(), 1024);
        w.write_line("kept").unwrap();
        w.write_line("also kept").unwrap();
    }
    assert_eq!(sink.text(), "kept\nalso kept\n");
}

#[test]
fn dropping_without_close_flushes() {
    let sink = Shared::default();
    {
        let mut w = BatchWriter::new(sink.clone(), 1024);
        w.write_line("x").unwrap();
    }
    assert!(
        sink.flushes.get() >= 1,
        "drop should flush the inner writer"
    );
}

#[test]
fn short_writes_lose_no_data() {
    let sink = Shared {
        max_per_write: 3,
        ..Shared::default()
    };
    let mut w = BatchWriter::new(sink.clone(), 10);
    w.write_line("hello world").unwrap();
    w.write_line("short writes are allowed by io::Write")
        .unwrap();
    w.close().unwrap();
    assert_eq!(
        sink.text(),
        "hello world\nshort writes are allowed by io::Write\n"
    );
}

#[test]
fn interrupted_writes_are_retried() {
    let sink = Shared {
        interruptions: Rc::new(Cell::new(2)),
        ..Shared::default()
    };
    let mut w = BatchWriter::new(sink.clone(), 0);
    w.write_line("after two interruptions").unwrap();
    assert_eq!(sink.text(), "after two interruptions\n");
    drop(w);
}

#[test]
fn a_failed_write_is_returned_from_write_line() {
    let sink = Shared {
        fail_writes: true,
        ..Shared::default()
    };
    let mut w = BatchWriter::new(sink, 0);
    assert!(w.write_line("lost").is_err());
}

#[test]
fn a_failed_write_is_returned_from_close() {
    let sink = Shared {
        fail_writes: true,
        ..Shared::default()
    };
    let mut w = BatchWriter::new(sink, 1024);
    w.write_line("buffered").unwrap();
    assert!(w.close().is_err());
}

#[test]
fn a_failed_flush_is_returned_from_close() {
    let sink = Shared {
        fail_flush: true,
        ..Shared::default()
    };
    let mut w = BatchWriter::new(sink.clone(), 1024);
    w.write_line("written").unwrap();
    assert!(w.close().is_err());
    assert_eq!(sink.text(), "written\n");
}

#[test]
fn dropping_with_a_failing_writer_does_not_panic() {
    let sink = Shared {
        fail_writes: true,
        fail_flush: true,
        ..Shared::default()
    };
    let mut w = BatchWriter::new(sink, 1024);
    w.write_line("cannot be written").unwrap();
    drop(w);
}

#[test]
fn dropping_after_a_failed_write_does_not_panic() {
    let sink = Shared {
        fail_writes: true,
        ..Shared::default()
    };
    let mut w = BatchWriter::new(sink, 0);
    let _ = w.write_line("fails");
    drop(w);
}

#[test]
fn non_ascii_lines_are_written_byte_for_byte() {
    let out = {
        let mut w = BatchWriter::new(Vec::new(), 3);
        w.write_line("日本語").unwrap();
        w.write_line("🦀 crab").unwrap();
        w.close().unwrap()
    };
    assert_eq!(String::from_utf8(out).unwrap(), "日本語\n🦀 crab\n");
}
