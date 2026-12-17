//! Whether what read a command's output has gone, as `| head` goes
//! once it has read all it wanted.

use std::io;
use std::os::fd::AsFd;

/// Whether `error` is `out`'s reader having gone, as when `| head` has
/// read all it wanted. The answer was taken as far as it was wanted, so
/// nothing is said and the command succeeds. A broken pipe while `out`
/// is still read is the node hanging up, and is said. A platform whose
/// gone reader polls as neither an error nor a hang-up, as macOS may,
/// has the error said too, which errs on the safe side.
pub(super) fn reader_left(error: &io::Error, out: impl AsFd) -> bool {
    // A pipe's writing end polls as an error once nothing reads it, so
    // the look is at `out` itself rather than at whatever broke.
    error.kind() == io::ErrorKind::BrokenPipe && left(out)
}

/// Whether what read `out` has gone, as a pipe's writing end says
/// once nothing reads it: looked at now, waiting for nothing. Not
/// so of a file or a terminal, nor on a platform whose gone reader
/// polls as neither an error nor a hang-up, as macOS may.
pub(super) fn left(out: impl AsFd) -> bool {
    use rustix::event::{PollFd, PollFlags, Timespec, poll};
    let mut looked = [PollFd::new(&out, PollFlags::OUT)];
    let now = Timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    poll(&mut looked, Some(&now)).is_ok()
        && looked[0]
            .revents()
            .intersects(PollFlags::ERR | PollFlags::HUP)
}
