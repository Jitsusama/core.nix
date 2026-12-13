//! A fed run's input as its node hands it to a link the other
//! machine dialled, which `../carried.rs` keeps apart from itself
//! for its length. The link's process says when it takes a piece
//! (`{"fed": ask}`), first once its end took the run to ask and
//! again as each piece leaves it for that end ([`super::readers`]);
//! the node says a piece (`{"feed": ask, "piece"}`) only against
//! that word. So a run the link's end refused had none of its input
//! leave its node, and one piece at most waits in the link's
//! process, ahead of the other machine's word that it takes one.
//! The node holds the first itself, whatever its link says: a word
//! said before the link answered its run is paid no piece. It holds
//! the second only against a link that keeps its turn: a word said
//! again while its asker's piece is still awaited is paid no piece
//! more, and one read after that piece went is paid the next, since
//! the word names no piece.

use std::collections::HashMap;

use tokio::sync::mpsc;

use super::{Carries, Newer, OfRun};
use crate::link::asks::feeding::feeding;
use crate::link::starts::Asked;
use crate::run::fed::Pieces;

/// What tells the feeding of each fed run a link was handed that
/// the link takes one more piece, by the run's ask.
#[derive(Default)]
pub(super) struct Fed(HashMap<u64, mpsc::Sender<()>>);

impl Fed {
    /// Feeds the run handed a link as `ask` its `pieces`, one each
    /// time the link says it takes one, the first too, through
    /// `told`, until they end or the run is let go ([`Self::still`]).
    pub(super) fn feed(&mut self, ask: u64, pieces: Pieces, told: mpsc::UnboundedSender<OfRun>) {
        let (turn, turns) = mpsc::channel(1);
        self.0.insert(ask, turn);
        let says = move |feed| told.send(OfRun::Feed(ask, feed)).is_ok();
        tokio::spawn(feeding(pieces, turns, says));
    }

    /// The link said it takes one more piece of the input of the run
    /// handed it as `ask`. One said of a run still among `unanswered`,
    /// which the link's end may yet refuse, lets none go. One said
    /// again while its asker's piece is still awaited lets no piece
    /// more go, one read after that piece went lets the next go, and
    /// one for a run that ended or was let go lets none.
    pub(super) fn takes<T>(&self, ask: u64, unanswered: &HashMap<u64, T>) {
        let answered = !unanswered.contains_key(&ask);
        if let Some(turn) = self.0.get(&ask).filter(|_| answered) {
            let _ = turn.try_send(());
        }
    }

    /// Lets go the feeding of each run that is no longer among
    /// `running`, having ended, been refused or been let go, so
    /// nothing of its input is said after it.
    pub(super) fn still<T>(&mut self, running: &HashMap<u64, T>) {
        self.0.retain(|ask, _| running.contains_key(ask));
    }
}

impl Carries {
    /// Whether the link said it carries a run's input, a piece a
    /// line.
    pub(super) fn feeds(&self) -> bool {
        self.0.contains(&Newer::Feeds)
    }
}

/// Whether `asked` is a run that is fed its asker's input.
pub(super) fn is_fed(asked: &Asked) -> bool {
    matches!(asked, Asked::Run(run, _, fed) if fed.is_some() || run.fed.is_some())
}

/// `asked` apart from the input it is fed, where it is a run that
/// is: the run crosses as an ask, and its input after it.
pub(super) fn apart(asked: Asked) -> (Asked, Option<Pieces>) {
    match asked {
        Asked::Run(run, ran, fed) => (Asked::Run(run, ran, None), fed),
        asked => (asked, None),
    }
}
