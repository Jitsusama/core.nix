//! Which failures to take a client pass by themselves, so the node
//! rests and takes the next rather than ending.

use std::io;

/// Whether a client that couldn't be taken leaves the socket able to take
/// the next: the process or the system out of files, buffers or memory, or
/// a client that left before it was taken. Each passes as clients end, so
/// the node rests and carries on rather than ending every link it holds.
pub(super) fn accept_passes(error: &io::Error) -> bool {
    use rustix::io::Errno;
    matches!(
        Errno::from_io_error(error),
        Some(
            Errno::MFILE
                | Errno::NFILE
                | Errno::NOBUFS
                | Errno::NOMEM
                | Errno::CONNABORTED
                | Errno::INTR
        )
    )
}
