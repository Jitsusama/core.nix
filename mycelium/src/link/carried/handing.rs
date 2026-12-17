//! The handing of a lend's pieces on to the reader that takes them,
//! which `../carried.rs` keeps apart from itself for its length.

use tokio::sync::mpsc;

use super::STALLED_AFTER;
use crate::lend::Lent;

/// Hands the pieces the link lends for `ask` on to `lent` as its reader
/// takes them, telling `gone` once that reader hangs up. Answers where
/// the node puts each piece, which holds [`STALLED_AFTER`] at most, so a
/// reader that stops reading never holds up the node's other asks.
pub(super) fn handing_on(
    ask: u64,
    lent: mpsc::Sender<Lent>,
    gone: mpsc::UnboundedSender<u64>,
) -> mpsc::Sender<Lent> {
    let (handing, mut held) = mpsc::channel(STALLED_AFTER);
    tokio::spawn(async move {
        loop {
            tokio::select! {
                biased;
                piece = held.recv() => {
                    // None once the lend ended, or was let go.
                    let Some(piece) = piece else { return };
                    if lent.send(piece).await.is_err() {
                        break;
                    }
                }
                () = lent.closed() => break,
            }
        }
        // The connection may have closed; then there is nothing to let go.
        let _ = gone.send(ask);
    });
    handing
}
