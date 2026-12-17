//! The sessions this machine's viewers show, as the end that names
//! them to the other end says it.
//!
//! A program that draws for a viewer tells its machine's node which
//! sessions it shows (`shows`, on the daemon's interface), whole each
//! time, and the node hands its links what all such programs show
//! together ([`Asks::shown_told`]). Each end names to the other end
//! those of them that end's machine runs ([`Frame::Watched`]): as
//! its link comes up, an empty set too, and as the set moves. The
//! end that hears it paces by it ([`super::watched`]): a session
//! named keeps its pace, and one that nobody there is shown waits.
//!
//! Nothing is named until a program has said what it shows, so a
//! machine whose viewers say nothing is told as it was. And nothing
//! is named to an end whose hello says no `watched_most`: it takes
//! eight names and drops a longer frame whole with a line in its
//! log. To an end that says the word every session shown is named,
//! past the number too: that end then drops the frame whole and
//! takes what is shown as not known, which keeps each row a viewer
//! draws no older than it was before any was named.
//!
//! A session is one the other end's machine runs where this link
//! heard that end say its presence as its own. One shown that the
//! end has yet to say is named as it is heard
//! ([`End::shown_heard`]); one that left the machine is named until
//! the set next moves, which costs that end a name it matches with
//! nothing. A link the other machine dialled runs apart from the
//! node and is handed nothing, so it names none.
//!
//! [`Frame::Watched`]: crate::link::Frame::Watched
//! [`Asks::shown_told`]: crate::link::starts::Asks::shown_told

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::sync::Arc;

use tokio::io::AsyncWrite;

use crate::link::frames::read_and_sent::send;
use crate::link::starts::Asks;
use crate::link::tally::Counted;
use crate::link::{End, Frame, speaks_for, stubs};
use crate::store::Store;

/// What the programs that draw for this machine's viewers said they
/// show, as the node holds it for its links: each program's own set,
/// by its connection, and all of them together.
#[derive(Debug, Clone, Default)]
pub(in crate::link) struct Shown {
    /// What each program showed as it last said, by its connection.
    by: Arc<BTreeMap<u64, BTreeSet<String>>>,
    /// Every session any of them shows: none until one has said.
    all: Option<Arc<BTreeSet<String>>>,
}

impl Shown {
    /// Takes `sessions` as all the program on connection `program`
    /// shows, in place of what it said before, or as nothing once
    /// its connection ended (`None`). Answers whether what is shown
    /// together moved by it.
    fn told(&mut self, program: u64, sessions: Option<BTreeSet<String>>) -> bool {
        let by = Arc::make_mut(&mut self.by);
        match sessions {
            Some(sessions) => {
                by.insert(program, sessions);
            }
            None if by.remove(&program).is_none() => return false,
            None => {}
        }
        let all: BTreeSet<String> = by.values().flatten().cloned().collect();
        if self.all.as_deref() == Some(&all) {
            return false;
        }
        self.all = Some(Arc::new(all));
        true
    }

    /// Every session shown, as the node last held them.
    pub(in crate::link) fn all(&self) -> Option<Arc<BTreeSet<String>>> {
        self.all.clone()
    }
}

/// What one end holds of naming the sessions shown to the other end.
#[derive(Debug, Default)]
pub(in crate::link) struct Naming {
    /// Every session shown, as the node handed them when this end
    /// last looked.
    shown: Option<Arc<BTreeSet<String>>>,
    /// Those this end named last: none until it names any.
    named: Option<BTreeSet<String>>,
}

impl Asks {
    /// Hands each link the node keeps in its own process what the
    /// program on connection `program` shows now, `sessions`, or
    /// that its connection ended (`None`), so each end names to the
    /// other end those shown that it runs. Only a set that moves
    /// what all programs show together wakes a link.
    pub fn shown_told(&self, program: u64, sessions: Option<BTreeSet<String>>) {
        self.moves_said()
            .send_if_modified(|woke| woke.shown.told(program, sessions));
    }
}

impl<S: Store> End<S> {
    /// Whether the other end's machine runs `session`, as this link
    /// heard that end say it: a presence of its own, not one it
    /// relays or says of another machine.
    fn runs_there(&self, session: &str) -> bool {
        (self.heard_bodies.body_of(session)).is_some_and(|body| {
            body.get(stubs::RELAYED_FROM).is_none() && speaks_for(body, &self.other)
        })
    }

    /// Names to the other end those of `shown`, every session this
    /// machine's viewers show, that its machine runs, where they are
    /// others than this end named last, an empty set as any. Says
    /// nothing while no program has said what it shows, nor to an end
    /// whose hello names no `watched_most`.
    pub(in crate::link) async fn say_shown(
        &mut self,
        shown: Option<Arc<BTreeSet<String>>>,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let Some(shown) = shown else {
            return Ok(());
        };
        if self.said.watched_most.is_none() {
            return Ok(());
        }
        let named: BTreeSet<String> = (shown.iter())
            .filter(|session| self.runs_there(session))
            .cloned()
            .collect();
        let naming = &mut self.handed_on.naming;
        naming.shown = Some(shown);
        if naming.named.as_ref() == Some(&named) {
            return Ok(());
        }
        let sessions = named.iter().cloned().collect();
        naming.named = Some(named);
        send(writing, &Frame::Watched { sessions }).await
    }

    /// Wakes this end to name what is shown again where `session`,
    /// whose presence the other end just said, is one shown that
    /// this end has yet to name to it.
    pub(in crate::link) fn shown_heard(&mut self, session: &str) {
        let naming = &self.handed_on.naming;
        let shown = |held: &Arc<BTreeSet<String>>| held.contains(session);
        let unnamed = |named: &BTreeSet<String>| !named.contains(session);
        let owed = naming.shown.as_ref().is_some_and(shown)
            && naming.named.as_ref().is_some_and(unnamed)
            && self.runs_there(session);
        if owed && let Some(wakes) = self.moved.as_mut() {
            wakes.mark_changed();
        }
    }
}
