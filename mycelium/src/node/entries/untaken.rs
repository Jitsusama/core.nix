//! An asker of a follow that stands, held to taking what it is
//! written: no clock ends such an answer, so each line of it has a
//! time of its own to be taken in, and the asker that leaves one
//! longer is hung up on.

use super::{LAST_WITHIN, write};
use crate::wire::Entries;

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
