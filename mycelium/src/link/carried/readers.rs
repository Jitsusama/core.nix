//! A link's reading, for its node, of what the asks its node handed
//! it answer, which `../carried.rs` keeps apart from itself for its
//! length; and its taking, from its node, of the input of each fed
//! run among them, a piece at a time.

use std::collections::HashMap;

use tokio::sync::mpsc;
use tokio::task::{AbortHandle, JoinSet};

use super::{Handed, Pieces, RUN_AHEAD, ToLink, moved};
use crate::lend::Lent;
use crate::link::Piece;
use crate::link::starts::Asked;
use crate::run::fed::{self, Feed};
use crate::wire::{Entered, Ran};

/// Where a link's end takes the input of a fed run from.
type ToEnd = mpsc::Sender<Option<Vec<u8>>>;

/// The input of a fed run the link's end took to ask, as the link's
/// process holds it: one piece at most, and whose turn it is.
struct Feeding {
    /// What takes each piece on to the link's end ([`take_on`]).
    taking: AbortHandle,
    /// Where the bytes of a piece the node said go, or the input's
    /// end. There is room for one.
    said: ToEnd,
    /// Whether the link said it takes a piece and none has come
    /// since: the only time one may.
    takes: bool,
}

/// A link's reading, for its node, of what each lend, each run and
/// each ask for a session's entries its node handed it answers: each
/// ends as the node hangs up.
pub(super) struct Readers {
    pub(super) reading: JoinSet<()>,
    pub(super) lends: HashMap<u64, AbortHandle>,
    /// The reading of each run, and of each ask for a session's
    /// entries, with where the node's word that its asker took a
    /// piece goes.
    runs: HashMap<u64, (AbortHandle, mpsc::Sender<()>)>,
    lending: mpsc::Sender<(u64, Option<Lent>)>,
    running: mpsc::Sender<(u64, Option<Ran>)>,
    entering: mpsc::Sender<(u64, Option<Entered>)>,
    /// Where the input of each fed run comes at the link's end,
    /// until that end answers the run.
    unfed: HashMap<u64, ToEnd>,
    /// The input of each fed run the link's end took to ask.
    feeds: HashMap<u64, Feeding>,
    /// Where the taking of a run's input says it takes one more
    /// piece, for the link to say so to its node.
    takes: mpsc::Sender<u64>,
    /// The machine the link reaches, which a piece its node said
    /// out of turn is told by.
    machine: String,
}

impl Readers {
    /// Readers of nothing yet, which say each piece of a lend, of a
    /// run and of a session's entries through `lending`, `running`
    /// and `entering`, and through `takes` each time a fed run takes
    /// one more piece of its input, for the link that reaches
    /// `machine`.
    pub(super) fn new(
        lending: mpsc::Sender<(u64, Option<Lent>)>,
        running: mpsc::Sender<(u64, Option<Ran>)>,
        entering: mpsc::Sender<(u64, Option<Entered>)>,
        takes: mpsc::Sender<u64>,
        machine: &str,
    ) -> Self {
        Self {
            reading: JoinSet::new(),
            lends: HashMap::new(),
            runs: HashMap::new(),
            lending,
            running,
            entering,
            unfed: HashMap::new(),
            feeds: HashMap::new(),
            takes,
            machine: machine.to_owned(),
        }
    }

    /// The ask the node handed as `said`, or none where it said of a
    /// lend, a run or a session's entries handed before that it is
    /// let go, which dropping its reader does there, that the asker
    /// of a run or of entries took a piece, so one more is said, a
    /// piece of a fed run's input, or that its machine moved, which
    /// wakes the link's end through `woken`.
    pub(super) fn told(&mut self, said: ToLink, woken: &moved::Woken) -> Option<Handed> {
        match said {
            ToLink::Handed(handed) => return Some(*handed),
            ToLink::Unlend { unlend } => {
                if let Some(reader) = self.lends.remove(&unlend) {
                    reader.abort();
                }
            }
            ToLink::Unrun { unrun } => self.let_go(unrun),
            ToLink::Took { took } => {
                // More taken than were said counts for nothing.
                if let Some((_, taken)) = self.runs.get(&took) {
                    let _ = taken.try_send(());
                }
            }
            ToLink::Feed { feed, piece } => self.fed(feed, piece),
            ToLink::MachineMoved { machine_moved } => moved::heard(woken, machine_moved),
        }
        None
    }

    /// Lets go the run handed as `ask`, or the saying of the entries
    /// it asked, and with a run what it was fed: the link's end
    /// hears its input stop short of its end.
    fn let_go(&mut self, ask: u64) {
        if let Some((reader, _)) = self.runs.remove(&ask) {
            reader.abort();
        }
        self.ended(ask);
    }

    /// The run handed as `ask`, or the saying of the entries it
    /// asked, ended: nothing more is read of it, and none of a run's
    /// input is taken after it.
    pub(super) fn ended(&mut self, ask: u64) {
        self.runs.remove(&ask);
        self.unfed.remove(&ask);
        if let Some(feeding) = self.feeds.remove(&ask) {
            feeding.taking.abort();
        }
    }

    /// `asked`, handed as `ask`, with somewhere for its input to
    /// come where it is a run that is fed, kept until the link's
    /// end answers the run ([`Self::answered`]).
    pub(super) fn feeding(&mut self, ask: u64, asked: Asked) -> Asked {
        match asked {
            Asked::Run(run, ran, None) if run.fed.is_some() => {
                let (to_end, comes) = fed::pieces();
                self.unfed.insert(ask, to_end);
                Asked::Run(run, ran, Some(comes))
            }
            asked => asked,
        }
    }

    /// The link's end answered the ask handed as `ask`. A fed run
    /// it `runs` has its input taken from the node from now
    /// ([`take_on`]); one it refused has where its input would have
    /// come let go, no piece of it asked for.
    pub(super) fn answered(&mut self, ask: u64, runs: bool) {
        let Some(to_end) = self.unfed.remove(&ask) else {
            return;
        };
        if !runs {
            return;
        }
        let (said, says) = mpsc::channel(1);
        let taking = take_on(ask, to_end, says, self.takes.clone());
        let taking = self.reading.spawn(taking);
        let takes = false;
        self.feeds.insert(
            ask,
            Feeding {
                taking,
                said,
                takes,
            },
        );
    }

    /// Whether the link says to its node that it takes one more
    /// piece of the input of the run handed as `ask`, as it does
    /// where that run still stands: the turn is then the node's.
    pub(super) fn takes(&mut self, ask: u64) -> bool {
        let feeding = self.feeds.get_mut(&ask);
        feeding.map(|feeding| feeding.takes = true).is_some()
    }

    /// Takes `piece`, which the node said of the input of the run
    /// handed as `ask`, without waiting. One for a run that isn't
    /// fed, or that ended or was let go, is dropped; one out of
    /// turn, before the link said it takes one, and one that isn't
    /// base64 each let its run go, which says why as its end,
    /// naming the link by the machine it reaches. A piece that
    /// isn't base64 has no bytes to hand on, and handed on as the
    /// input's end it would have the command take what came before
    /// it for the whole.
    fn fed(&mut self, ask: u64, piece: Feed) {
        let Some(feeding) = self.feeds.get_mut(&ask) else {
            return;
        };
        let why = if std::mem::take(&mut feeding.takes) {
            let bytes = match piece {
                Feed::Piece(piece) => crate::run::bytes(&piece).map(Some),
                Feed::End => Ok(None),
            };
            if let Ok(bytes) = bytes {
                // In turn there is room.
                let _ = feeding.said.try_send(bytes);
                return;
            }
            fed::not_base64_at_a_link(&self.machine)
        } else {
            fed::out_of_the_nodes_turn(&self.machine)
        };
        self.let_go(ask);
        let running = self.running.clone();
        let stopped = Ran::Failed(why);
        self.reading.spawn(async move {
            // The connection may have closed; then nobody needs telling.
            let _ = running.send((ask, Some(stopped))).await;
        });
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

/// Takes the input of the fed run handed as `ask` from the node for
/// the link's end, a piece at a time: it says through `takes` that
/// it takes one only once `to_end` has room for it, the first too,
/// and hands on the piece the node `says` against that word. So one
/// piece at most waits in the link's process, ahead of the other
/// machine's word that it takes one. It ends with the input's end,
/// and once the link's end takes no more, its run having ended.
/// What the node `says` comes as its bytes, or as the input's end.
async fn take_on(
    ask: u64,
    to_end: ToEnd,
    mut says: mpsc::Receiver<Option<Vec<u8>>>,
    takes: mpsc::Sender<u64>,
) {
    // An error once the link's end takes no more.
    while let Ok(room) = to_end.reserve().await {
        if takes.send(ask).await.is_err() {
            return;
        }
        let said = tokio::select! {
            said = says.recv() => said,
            () = to_end.closed() => return,
        };
        // None once the run was let go, and this with it.
        let Some(bytes) = said else {
            return;
        };
        let ends = bytes.is_none();
        room.send(bytes);
        if ends {
            return;
        }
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
