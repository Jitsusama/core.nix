//! An asker of a follow that stands, held to taking what it is
//! written: no clock ends such an answer, so each line of it has a
//! time of its own to be taken in, and the asker that leaves one
//! longer is hung up on. A node knows a line untaken only by its
//! own write of it waiting, so its end of such a connection is
//! asked to hold the least, and the write waits soon.

use super::{LAST_WITHIN, write};
use crate::wire::Entries;

/// The bytes the node asks its end of a connection to hold unsent
/// at the most, where a follow stands on it. As a connection comes
/// on Linux it takes 278 lines of `"Quiet"` before a write to it
/// waits, so an asker that stayed and read nothing of a session at
/// rest was left its turn for 70 minutes. Linux gives any ask
/// under its least that least, 4608 bytes, which was measured to
/// take 6 such lines; a Mac gives the 256 asked, and was measured
/// to take 28 lines, the answer's first among them (`RETRIES.md`).
/// No system was measured to take 32: that is the most a case of
/// the node's lets any take, a ceiling over both.
const HOLDS_MOST: usize = 256;

/// Asks that the node's end of the connection `writing` hold the
/// least it may of what its asker has not taken (`SO_SNDBUF`). It
/// is asked of a follow that stands alone, whose asker no clock
/// hangs up on: every line of such an answer is then written as
/// its asker takes it, no more at a time than its system holds
/// for the ask, 4608 bytes on Linux and the 256 asked on a Mac.
pub(super) fn holds_least(writing: &tokio::net::unix::OwnedWriteHalf) {
    let end: &tokio::net::UnixStream = writing.as_ref();
    // A system that refuses leaves the connection as it came, and
    // its asker is hung up on later than it would be, never wrongly.
    let _ = rustix::net::sockopt::set_socket_send_buffer_size(end, HOLDS_MOST);
}

/// Writes `line` of an answer to its asker, and answers whether it
/// was written whole. A line of an answer that stands, to the ask
/// `stands` holds, has [`LAST_WITHIN`] to be taken, since no clock
/// ends that answer: past it the asker is hung up on, within the
/// line, and the log says so, once, as the answer ends there, and
/// names the asker by what it asked alone.
pub(super) async fn offered(
    writing: &mut tokio::net::unix::OwnedWriteHalf,
    line: &impl serde::Serialize,
    stands: Option<&Entries>,
) -> bool {
    let Some(asked) = stands else {
        return write(writing, line).await.is_ok();
    };
    let taken = tokio::time::timeout(LAST_WITHIN, write(writing, line)).await;
    if taken.is_err() {
        let after = asked.after.as_ref().map(|after| format!("entry {after}"));
        said!(
            "a follow of session {}, asked after {}, was hung up on: its asker took no line \
             within {} seconds",
            asked.session,
            after.as_deref().unwrap_or("no entry"),
            LAST_WITHIN.as_secs()
        );
    }
    taken.is_ok_and(|wrote| wrote.is_ok())
}
