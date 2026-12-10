//! A start the other end asks while this machine's node is away, as
//! it is for the seconds a take of a build restarts it.
//!
//! A link another machine dialled runs apart from its node and hands
//! it each start over the node's socket. While the node restarts no
//! node answers there, and until 9 December 2026 such a start was
//! refused at once, though nothing of it had left this link: an asker
//! that placed a session in those seconds lost it to a restart it
//! could not see. This end alone sees its node come back, since its
//! own asking of the node ([`super::carried::from_node`]) is taken
//! anew then, so the start is held here until that happens and
//! handed on once: the hold asks nothing by itself and dials
//! nothing.
//!
//! The asker isn't told how long it is held, and waits thirty
//! seconds at the least, so the hold ends inside that: a start that
//! names itself ([`crate::wire::Start::once`]) is held
//! [`NAMED_HELD`], since one that lands after its asker gave up is
//! joined by the same start asked again; one that names nothing is
//! held [`UNNAMED_HELD`], which leaves its node the ten seconds a
//! holder has to hold and a margin, since such a start landing late
//! is a session nobody knows of. Past its bound, or where
//! [`HELD_MOST`] are held already, a start is refused in the words
//! it always was.

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{Mutex, Semaphore, watch};

/// How long a start that names itself is held for its node to come
/// back: five seconds short of the thirty every asker waits at the
/// least.
pub(super) const NAMED_HELD: Duration = Duration::from_secs(25);

/// How long a start that names nothing is held: half of what every
/// asker waits at the least, so its node has ten seconds to hold it
/// and five to spare before its asker gives up.
pub(super) const UNNAMED_HELD: Duration = Duration::from_secs(15);

/// The most starts one link holds at once. A node seconds old is
/// handed them one after another, [`HANDED_APART`] apart, so eight
/// are all handed on two seconds after it came back, well inside
/// the shorter hold.
pub(super) const HELD_MOST: usize = 8;

/// How long after its node came back, or after the start handed on
/// before it, a held start is handed on: no two reach a node that
/// just started in the same instant.
pub(super) const HANDED_APART: Duration = Duration::from_millis(250);

/// What a link holds a start by while its node is away.
#[derive(Clone)]
pub(super) struct Away {
    /// How often this link's node has taken its asks, where the
    /// link asks it for them; none for a link its node keeps in its
    /// own process, which holds nothing.
    took: Option<watch::Receiver<u64>>,
    /// A place for each start held.
    held: Arc<Semaphore>,
    /// The turn to be handed on, one start at a time.
    turn: Arc<Mutex<()>>,
}

impl Away {
    /// What holds starts for a link whose node's taking of its asks
    /// is counted in `took`, or holds none where it is none.
    pub(super) fn new(took: Option<watch::Receiver<u64>>) -> Self {
        Self {
            took,
            held: Arc::new(Semaphore::new(HELD_MOST)),
            turn: Arc::new(Mutex::new(())),
        }
    }

    /// How often the node has taken this link's asks so far, read
    /// before a start is handed on, so a node that came back between
    /// that handing and the hold is not waited on again.
    pub(super) fn seen(&self) -> Option<u64> {
        self.took.as_ref().map(|took| *took.borrow())
    }

    /// Holds a start no node was there to take until the node takes
    /// this link's asks anew since `seen`, and then until its turn
    /// among those held, and says whether it is to be handed on:
    /// not where this link holds nothing, holds [`HELD_MOST`]
    /// already, its asking of the node ended, or the hold ran past
    /// what a start that is `named` or not may be held.
    pub(super) async fn back(&self, seen: Option<u64>, named: bool) -> bool {
        let (Some(mut took), Some(seen)) = (self.took.clone(), seen) else {
            return false;
        };
        let Ok(_held) = Arc::clone(&self.held).try_acquire_owned() else {
            return false;
        };
        let within = if named { NAMED_HELD } else { UNNAMED_HELD };
        let turn = async {
            if took.wait_for(|count| *count != seen).await.is_err() {
                return false;
            }
            let _turn = self.turn.lock().await;
            tokio::time::sleep(HANDED_APART).await;
            true
        };
        tokio::time::timeout(within, turn).await.unwrap_or(false)
    }
}
