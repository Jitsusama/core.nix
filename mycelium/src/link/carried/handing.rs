//! The handing of a lend's pieces on to the reader that takes them,
//! and of a run's or a session's entries' on to their asker, which
//! `../carried.rs` keeps apart from itself for its length.

use tokio::sync::mpsc;

use super::crossed::Crossed;
use super::{OfRun, RUN_AHEAD};
use crate::lend::Lent;

/// How many pieces of a lend's answer the node holds for a reader that
/// has stopped taking them, before it lets the lend go. A streamed answer
/// comes in many small pieces, a few bytes each, so a reader busy for a
/// moment must not count as one that stopped: at most 16 KiB each, these
/// hold 16 MiB at the very most.
pub(super) const STALLED_AFTER: usize = 1024;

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

/// Hands the pieces the link says of the run `ask` asked of `machine`,
/// or of the entries it asked, on to `ran` as its asker takes them,
/// telling `told` each time one is taken, so the link says one more,
/// and once that asker hangs up. Answers where the node puts each
/// piece, which holds [`RUN_AHEAD`], all a link says ahead of what
/// was taken, so a reader that stops reading never holds up the
/// node's other asks. An asker whose ask is let go before it ended
/// hears so.
pub(super) fn running_on<T: Crossed>(
    (ask, machine): (u64, &str),
    ran: mpsc::Sender<T>,
    told: mpsc::UnboundedSender<OfRun>,
) -> mpsc::Sender<T> {
    let (handing, mut held) = mpsc::channel::<T>(RUN_AHEAD);
    let let_go = T::let_go(machine);
    tokio::spawn(async move {
        loop {
            tokio::select! {
                biased;
                piece = held.recv() => {
                    // None once the run is let go: one that ended has
                    // said so by its last piece, and never comes here.
                    let Some(piece) = piece else {
                        let _ = ran.send(let_go).await;
                        return;
                    };
                    let ends = piece.last();
                    if ran.send(piece).await.is_err() {
                        break;
                    }
                    if ends {
                        return;
                    }
                    // The connection may have closed; then nobody counts.
                    let _ = told.send(OfRun::Took(ask));
                }
                () = ran.closed() => break,
            }
        }
        // The connection may have closed; then there is nothing to let go.
        let _ = told.send(OfRun::Gone(ask));
    });
    handing
}
