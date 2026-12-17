//! The line a node writes the end of a link another machine dialled
//! as what its machine says of itself moves, and that end's reading
//! of it.
//!
//! Such an end runs apart from its node, which wakes nothing there:
//! it said its machine as it opened and at each keep, a minute
//! apart. A worker machine started from stopped is dialled by the
//! machine that made it and by each worker beside it, so a token it
//! was fed as its first link came up was read by each of those as
//! lacking for up to a minute more. The node writes the line each
//! time it wakes the links it keeps for a move, with all it read
//! for one: the word of whether the person is here and what its
//! queue's record sums to, null of either where it read none. The
//! end wakes on it as an end the node keeps wakes, and says its
//! machine anew only where either is another than it said last.
//!
//! A link says as it connects that it reads the line (`Carry`'s
//! `machine_moved`): a link's process from before the line reads it
//! as none of a node's and ends its connection, with every ask and
//! lend it carries, so one that doesn't say is written none and
//! says its machine at its keep as before. A link that connects
//! after a move is written what moved last, as it connects: its
//! node may have started again beneath it, and read another than
//! the end said.

use serde::{Deserialize, Serialize};
use tokio::sync::{oneshot, watch};

use super::{Carries, Node, ToLink};
use crate::facts::Here;
use crate::lend::Hands;
use crate::link::starts::{Asks, Moved};

/// What a link's end gives its asking of its node: what the other
/// machine handed this one last, the sessions held twice, and where
/// a move its node writes goes.
pub(in crate::link) type FromEnd = (
    watch::Receiver<Option<Hands>>,
    watch::Receiver<Vec<String>>,
    Woken,
);

/// Where a move the node writes goes: what wakes the link's end.
pub(in crate::link) type Woken = watch::Sender<Moved>;

/// What a link's asking of its node tells as a node takes its
/// asks: whatever waits on the first to, what it last knew of
/// whether a node is there, and the link's end of each move the
/// node writes.
pub(super) type Taken = (Option<oneshot::Sender<()>>, watch::Sender<Node>, Woken);

/// What a node read as it said its machine moved, as the line says
/// it: null where it read none, and never left out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Said {
    /// The word the file that marks whether the person is here
    /// holds. A word a later node says that this build can't read
    /// is read as none, which costs the end one measure and not
    /// the connection that carries its asks.
    #[serde(default, deserialize_with = "crate::record::word_or_none")]
    here: Option<Here>,
    /// What its queue's record says a session started on the
    /// machine would lack, summed
    /// ([`crate::link::lacks_watch::sum_of`]): compared for
    /// sameness alone, never read as a count or a list.
    lacks_sum: Option<u64>,
}

/// A node's saying of each move of its machine to one link that
/// carries its asks.
pub(super) struct Moves {
    /// What says each move, where the link reads the line.
    said: Option<watch::Receiver<Moved>>,
    /// How many moves the node had said as this last wrote one.
    seen: u64,
}

impl Moves {
    /// The moves the node says through `asks`, for a link that said
    /// `carries`: none written to one that didn't say it reads the
    /// line. A move said before the link connected is written
    /// first.
    pub(super) fn of(asks: &Asks, carries: &Carries) -> Self {
        let said = (carries.reads_moves()).then(|| asks.moves_said().subscribe());
        Self { said, seen: 0 }
    }

    /// The line of the next move the node says, once it says one.
    /// What else wakes the node's links, as what it hands them to
    /// tell, is no move and writes nothing. Never, for a link that
    /// reads no such line.
    pub(super) async fn next(&mut self) -> ToLink {
        loop {
            let Some(said) = self.said.as_mut() else {
                return std::future::pending().await;
            };
            let (moves, (here, lacks_sum)) = {
                let woke = said.borrow_and_update();
                (woke.moves, woke.read())
            };
            if moves != self.seen {
                self.seen = moves;
                let machine_moved = Said { here, lacks_sum };
                return ToLink::MachineMoved { machine_moved };
            }
            if said.changed().await.is_err() {
                self.said = None;
            }
        }
    }
}

/// Wakes the link's end through `woken` with what its node wrote
/// that it read, `said`, as a node wakes an end it keeps in its own
/// process.
pub(super) fn heard(woken: &Woken, said: Said) {
    woken.send_modify(|woke| woke.heard(said.here, said.lacks_sum));
}
