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

use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt as _};
use tokio::net::UnixStream;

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
    let stream = UnixStream::connect(socket).await?;
    // Kept for as long as this join lives, as a join from a terminal
    // here keeps its own.
    let _mark = super::joins::mark(socket);
    between(stream, input, output).await
}

/// Carries a stream between `stream` and the two ends given: every
/// byte `input` gives goes to it and every byte it says goes to
/// `output`, until it is let go or `input` ends.
pub(super) async fn between(
    stream: UnixStream,
    mut input: impl AsyncRead + Unpin,
    mut output: impl AsyncWrite + Unpin,
) -> io::Result<()> {
    let (mut from, mut to) = stream.into_split();
    let showing = async {
        match tokio::io::copy(&mut from, &mut output).await {
            // A holder that ends with something said to it unread
            // resets the connection after all it showed.
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::ConnectionReset => {}
            Err(error) => return Err(error),
        }
        // The far terminal reads the stream's end as the holder's.
        output.shutdown().await
    };
    // An input that ends and one that fails are both a near end
    // gone, and a holder that takes no more ends the showing too.
    let typing = async {
        let _ = tokio::io::copy(&mut input, &mut to).await;
    };
    tokio::pin!(showing);
    tokio::select! {
        shown = &mut showing => shown,
        // Returning lets the connection go, which its holder reads
        // as this join leaving.
        () = typing => Ok(()),
    }
}
