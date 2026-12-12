//! A link's reading, for its node, of what the asks its node handed
//! it answer, which `../carried.rs` keeps apart from itself for its
//! length.

use std::collections::HashMap;

use tokio::sync::mpsc;
use tokio::task::{AbortHandle, JoinSet};

use super::{Handed, Pieces, RUN_AHEAD, ToLink};
use crate::lend::Lent;
use crate::link::Piece;
use crate::wire::{Entered, Ran};

/// A link's reading, for its node, of what each lend, each run and
/// each ask for a session's entries its node handed it answers: each
/// ends as the node hangs up.
pub(super) struct Readers {
    pub(super) reading: JoinSet<()>,
    pub(super) lends: HashMap<u64, AbortHandle>,
    /// The reading of each run, and of each ask for a session's
    /// entries, with where the node's word that its asker took a
    /// piece goes.
    pub(super) runs: HashMap<u64, (AbortHandle, mpsc::Sender<()>)>,
    pub(super) lending: mpsc::Sender<(u64, Option<Lent>)>,
    pub(super) running: mpsc::Sender<(u64, Option<Ran>)>,
    pub(super) entering: mpsc::Sender<(u64, Option<Entered>)>,
}

impl Readers {
    /// The ask the node handed as `said`, or none where it said of a
    /// lend, a run or a session's entries handed before that it is
    /// let go, which dropping its reader does there, or that the
    /// asker of a run or of entries took a piece, so one more is
    /// said.
    pub(super) fn told(&mut self, said: ToLink) -> Option<Handed> {
        match said {
            ToLink::Handed(handed) => return Some(*handed),
            ToLink::Unlend { unlend } => {
                if let Some(reader) = self.lends.remove(&unlend) {
                    reader.abort();
                }
            }
            ToLink::Unrun { unrun } => {
                if let Some((reader, _)) = self.runs.remove(&unrun) {
                    reader.abort();
                }
            }
            ToLink::Took { took } => {
                // More taken than were said counts for nothing.
                if let Some((_, taken)) = self.runs.get(&took) {
                    let _ = taken.try_send(());
                }
            }
            ToLink::Feed { .. } => {}
        }
        None
    }

    /// Reads what the lend, the run or the ask for a session's
    /// entries handed as `ask` answers, for the node. The reading of
    /// a run or of entries may say [`RUN_AHEAD`] pieces before the
    /// node says any was taken.
    pub(super) fn read(&mut self, ask: u64, pieces: Option<Pieces>) {
        match pieces {
            Some(Pieces::Lent(answers)) => {
                let reading = read_lend(ask, answers, self.lending.clone());
                self.lends.insert(ask, self.reading.spawn(reading));
            }
            Some(Pieces::Ran(said)) => self.read_paced(ask, said, self.running.clone()),
            Some(Pieces::Entered(said)) => self.read_paced(ask, said, self.entering.clone()),
            None => {}
        }
    }

    /// Reads what the run handed as `ask` says, or what is said of
    /// the entries it asked, for the node through `saying`, no more
    /// than [`RUN_AHEAD`] pieces ahead of those the node says were
    /// taken. The two are kept as one, since an ask is one or the
    /// other and the node's words of it are the same.
    fn read_paced<T: Piece>(
        &mut self,
        ask: u64,
        said: mpsc::Receiver<T>,
        saying: mpsc::Sender<(u64, Option<T>)>,
    ) {
        let (taken, took) = mpsc::channel(RUN_AHEAD);
        for _ in 0..RUN_AHEAD {
            // It holds that many, so each goes in.
            let _ = taken.try_send(());
        }
        let reading = read_run(ask, said, saying, took);
        self.runs.insert(ask, (self.reading.spawn(reading), taken));
    }
}

/// Hands each piece the link lends for `ask` to `lending`, a line each
/// for the node, waiting while the node's connection is behind, then that
/// the lend ended.
async fn read_lend(
    ask: u64,
    mut answers: mpsc::Receiver<Lent>,
    lending: mpsc::Sender<(u64, Option<Lent>)>,
) {
    while let Some(piece) = answers.recv().await {
        if lending.send((ask, Some(piece))).await.is_err() {
            return;
        }
    }
    // The connection may have closed; then nobody needs telling.
    let _ = lending.send((ask, None)).await;
}

/// Hands each piece the link's end says of the run `ask`, or of the
/// entries it asked, to `running`, a line each for the node, waiting
/// while the node's connection is behind, and no more than
/// [`RUN_AHEAD`] ahead of those the node said its asker `took`; then
/// that it ended.
async fn read_run<T: Piece>(
    ask: u64,
    mut said: mpsc::Receiver<T>,
    running: mpsc::Sender<(u64, Option<T>)>,
    mut took: mpsc::Receiver<()>,
) {
    // None once the run is let go, and this reading with it.
    while took.recv().await.is_some() {
        let Some(piece) = said.recv().await else {
            break;
        };
        let ends = piece.last();
        if running.send((ask, Some(piece))).await.is_err() {
            return;
        }
        if ends {
            break;
        }
    }
    // The connection may have closed; then nobody needs telling.
    let _ = running.send((ask, None)).await;
}
