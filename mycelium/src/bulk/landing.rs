//! The landing end of a bulk stream: the process sshd started for a
//! pinned key's `bulk` ask, which lays each part a sender names
//! where this machine keeps it, or refuses it in words.

use std::io;

use tokio::io::{AsyncRead, AsyncWrite};

use super::ground::Ground;

/// Lands the bulk stream `from` sends, the machine a pinned key
/// proved, reading its lines from `reading` and answering on
/// `writing`, until it ends or is refused.
///
/// # Errors
///
/// When the stream itself can't be read or written. A part refused,
/// and a stream that ends midway, are no error: the one is answered
/// in words and the other leaves what is staged for the next.
pub async fn land(
    ground: &impl Ground,
    from: &str,
    reading: impl AsyncRead + Unpin,
    writing: impl AsyncWrite + Unpin,
) -> io::Result<()> {
    let _ = (reading, writing);
    todo!("{} lands what {from} sends", ground.here())
}
