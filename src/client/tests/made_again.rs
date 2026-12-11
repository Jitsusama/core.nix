//! Cases of a bounded read and a bounded write that end well where
//! the cases beside them only give up: interrupted well inside their
//! bound, and bytes that go one at a time for longer than the bound.
//! Our council 000162 found both unheld.

use std::cell::RefCell;
use std::io::{self, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

use super::Interrupts;
use crate::client::{Bounds, line_bounded, written_through};

/// A read and a write interrupted well inside their bound are made
/// again and end with the line, whichever the bound is kept for: an
/// interrupt alone gives up on nothing. Every interrupted case beside
/// this one ends in giving up, so a read or a write that gave up
/// because it was interrupted passed them all.
#[test]
fn a_read_and_a_write_interrupted_inside_their_bound_are_made_again_to_their_end() {
    let (near, _far) = UnixStream::pair().expect("a pair of sockets");
    let within = Duration::from_secs(30);
    let waits = |_: Duration| Ok(());
    let interrupted = || Interrupts {
        times: 3,
        each: Duration::from_millis(10),
        line: b"said\n",
        held: false,
    };
    for bounds in [Bounds::Whole, Bounds::Each] {
        let mut reading = interrupted();
        let mut writing = interrupted();

        let read = line_bounded(&near, &mut reading, u64::MAX, within, bounds);
        let written = written_through(&mut writing, waits, b"asked\n", within, bounds);

        assert_eq!(read.expect("read on"), b"said\n", "{bounds:?}: its line");
        assert_eq!(reading.times, 0, "{bounds:?}: read past each interrupt");
        written.expect("written on");
        assert_eq!(writing.times, 0, "{bounds:?}: written past each interrupt");
    }
}

/// What takes bytes one at a time, each after `each`.
struct Sips {
    each: Duration,
    took: Vec<u8>,
}

impl Write for Sips {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        std::thread::sleep(self.each);
        self.took.extend(bytes.first());
        Ok(bytes.len().min(1))
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Bytes that go one at a time, every write well inside the bound and
/// all of them longer than it, are written whole where the bound is
/// each write's, begun anew by each write that took something, and
/// given up on where it is the whole's. The waits the socket is told
/// say the same: each write's is most of the bound again, and the
/// whole's only runs down, by at least what each write took. No case
/// held that a write's wait begins anew, nor read the waits a socket
/// is told.
#[test]
fn bytes_longer_in_going_than_the_bound_are_written_on_where_each_write_is_bounded() {
    let within = Duration::from_secs(2);
    let each = Duration::from_millis(300);
    let sips = || Sips {
        each,
        took: Vec::new(),
    };
    let told = RefCell::new(Vec::new());
    let waits = |left: Duration| {
        told.borrow_mut().push(left);
        Ok(())
    };

    let mut on = sips();
    let went = written_through(&mut on, waits, b"a line!\n", within, Bounds::Each);
    let anew = told.take();
    let mut over = sips();
    let gave_up = written_through(&mut over, waits, b"a line!\n", within, Bounds::Whole);
    let down = told.take();

    went.expect("each write inside its bound");
    assert_eq!(on.took, b"a line!\n", "written whole");
    assert_eq!(anew.len(), 8, "a wait told before each write: {anew:?}");
    assert!(
        anew.iter().all(|left| *left > within / 2),
        "each of them begun anew: {anew:?}"
    );
    let kind = gave_up.expect_err("longer than the bound").kind();
    assert_eq!(kind, io::ErrorKind::TimedOut, "the whole's bound is over");
    assert!(over.took.len() < 8, "not all of it went: {:?}", over.took);
    assert!(
        down.windows(2).all(|told| told[1] + each <= told[0]),
        "the whole's wait only ran down: {down:?}"
    );
}
