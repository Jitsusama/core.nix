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
//! the word names no piece. A link that says no word for as long as
//! a link may be silent has its run stopped, and the run's asker
//! told why ([`Ended::Unasked`]).

use std::collections::HashMap;
use std::io;

use tokio::io::AsyncWrite;
use tokio::sync::mpsc;

use super::{Carries, Handing, Newer, OfRun, ToLink, write};
use crate::link::asks::feeding::{Ended, feeding};
use crate::link::starts::Asked;
use crate::run::fed::{Feed, Pieces};
use crate::wire::Ran;

/// What tells the feeding of each fed run a link was handed that
/// the link takes one more piece, by the run's ask, and whether the
/// log was told of a word the link said before it answered that run.
#[derive(Default)]
pub(super) struct Fed(HashMap<u64, (mpsc::Sender<()>, bool)>);

impl Fed {
    /// Feeds the run handed a link as `ask` its `pieces`, one each
    /// time the link says it takes one, the first too, through
    /// `told`, until they end or the run is let go ([`Self::still`]).
    /// Where the link's word doesn't come in time `told` hears so
    /// ([`OfRun::Unfed`]).
    pub(super) fn feed(&mut self, ask: u64, pieces: Pieces, told: mpsc::UnboundedSender<OfRun>) {
        let (turn, turns) = mpsc::channel(1);
        self.0.insert(ask, (turn, false));
        let waited = told.clone();
        let says = move |feed| told.send(OfRun::Feed(ask, feed)).is_ok();
        tokio::spawn(async move {
            if let Ended::Unasked { sent } = feeding(pieces, turns, says).await {
                // The connection may have closed; then nobody waits.
                let _ = waited.send(OfRun::Unfed(ask, sent));
            }
        });
    }

    /// The link reaching `machine` said it takes one more piece of
    /// the input of the run handed it as `ask`. One said of a run
    /// still among `unanswered`, which the link's end may yet
    /// refuse, lets none go, and the log is told so once a run: the
    /// run's wait for a word goes on, and nothing else says why it
    /// ended unfed. One said again while its asker's piece is still
    /// awaited lets no piece more go, one read after that piece went
    /// lets the next go, and one for a run that ended or was let go
    /// lets none.
    pub(super) fn takes<T>(&mut self, ask: u64, unanswered: &HashMap<u64, T>, machine: &str) {
        let Some((turn, early)) = self.0.get_mut(&ask) else {
            return;
        };
        if !unanswered.contains_key(&ask) {
            let _ = turn.try_send(());
        } else if !*early {
            *early = true;
            said!("{}", crate::run::fed::taken_early(machine));
        }
    }

    /// Lets go the feeding of each run that is no longer among
    /// `running`, having ended, been refused or been let go, so
    /// nothing of its input is said after it.
    pub(super) fn still<T>(&mut self, running: &HashMap<u64, T>) {
        self.0.retain(|ask, _| running.contains_key(ask));
    }
}

impl Handing<'_> {
    /// Says the link `piece` of the input of the fed run handed it
    /// as `feed`, which it said it takes. One for a run that ended
    /// or was let go meanwhile is written to no link.
    pub(super) async fn fed_on(
        &mut self,
        feed: u64,
        piece: Feed,
        writing: &mut (impl AsyncWrite + Unpin),
    ) -> io::Result<()> {
        if self.running.contains_key(&feed) {
            write(writing, &ToLink::Feed { feed, piece }).await?;
        }
        Ok(())
    }

    /// Lets the fed run handed the link as `unrun` go there, the
    /// link having said no word in time that it takes a piece of
    /// its input, `sent` saying whether a piece went before. Its
    /// asker hears why as the run's end. One that ended or was let
    /// go meanwhile has nothing to let go, one the link never
    /// answered among them: an ask is waited on for less time than
    /// a word is, and its run is let go as its asker is answered.
    pub(super) async fn unfed(
        &mut self,
        unrun: u64,
        sent: bool,
        writing: &mut (impl AsyncWrite + Unpin),
    ) -> io::Result<()> {
        let Some(handing) = self.running.remove(&unrun) else {
            return Ok(());
        };
        // Its asker may have given up waiting; then nobody hears it.
        let _ = handing.try_send(Ran::Failed(crate::run::fed::untaken(self.machine, sent)));
        write(writing, &ToLink::Unrun { unrun }).await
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
