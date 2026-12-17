//! A join carried to its holder through a pipe. A terminal on another
//! machine says the frames a join says ([`super::Said`]) into a stream
//! that crosses machines beside their link, and the end of that stream
//! on the machine that holds the session is this: what comes in goes
//! to the holder as it came, and what the holder shows goes back as it
//! came, with no terminal here and nothing read of either.
//!
//! It is a join all the same: marked beside its hold's record for as
//! long as it lasts where its holder counts none itself
//! ([`super::joins`]), and over once either side is. A pipe whose near
//! end went leaves its holder at once, so a window that dropped is
//! never counted as one still joined.

use std::io;
use std::path::Path;

use tokio::io::{AsyncRead, AsyncWrite};

/// Joins the holder serving `socket` for a terminal elsewhere: every
/// byte `input` gives goes to the holder and every byte the holder
/// shows goes to `output`, until the holder lets go or `input` ends.
///
/// # Errors
///
/// When the holder can't be joined, or `output` takes no more.
pub async fn piped(
    socket: &Path,
    input: impl AsyncRead + Unpin,
    output: impl AsyncWrite + Unpin,
) -> io::Result<()> {
    let _ = (socket, input, output);
    Err(io::Error::other("a join through a pipe isn't written yet"))
}
