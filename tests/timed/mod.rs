//! What the tests that read a holder's window share: one read of it
//! that waits no longer than a patience, and is made again where it
//! was interrupted.

use std::io::{self, Read};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

/// What is read under a wait that can be set: a window's socket, or
/// a case's stand-in for one.
pub trait Timed: Read {
    /// Has each read from now wait no longer than `left`.
    ///
    /// # Errors
    ///
    /// Where the wait can't be set.
    fn waits(&mut self, left: Duration) -> io::Result<()>;
}

impl Timed for UnixStream {
    fn waits(&mut self, left: Duration) -> io::Result<()> {
        self.set_read_timeout(Some(left))
    }
}

/// Reads `from` into `buffer` once, as [`Read::read`] does, waiting
/// no longer than `within`, and leaves `from` waiting that long. A
/// read that was interrupted is made again for what is left of
/// `within`, so the wait stays the bound it was: made again for the
/// whole of it, a read's patience bounded nothing where reads were
/// interrupted (our council 000150). The bound is this one read's: a
/// look that reads on after each chunk shown gives each read
/// `within` anew.
///
/// A read under a wait ends interrupted, nothing read, when the word
/// of a signal wakes its thread. With every case of a file in one
/// process, the end of one case's child does that to another's read,
/// seen where the thread that started the child was starting one
/// more. Taken for the window's end, such a read failed cases of
/// `tests/windowed.rs` whose window, holder and join all stood, well
/// inside their patience (a gate of 10 December 2026, and 5 of 360
/// runs of that file twelve at once). Where a case reads until a
/// window falls quiet, such a read would cut the quiet short.
///
/// # Errors
///
/// As the read itself ends, a wait that ran out among them, which a
/// socket says as `WouldBlock`; as `TimedOut` once `within` has
/// passed with every read interrupted; and where the wait can't be
/// set.
pub fn read(from: &mut impl Timed, buffer: &mut [u8], within: Duration) -> io::Result<usize> {
    let until = Instant::now() + within;
    from.waits(within)?;
    let mut shortened = false;
    let read = loop {
        match from.read(buffer) {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {
                let left = until.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    break Err(io::ErrorKind::TimedOut.into());
                }
                from.waits(left)?;
                shortened = true;
            }
            read => break read,
        }
    };
    if shortened {
        from.waits(within)?;
    }
    read
}
