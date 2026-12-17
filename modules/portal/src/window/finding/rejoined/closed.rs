//! A session closed for everyone, waited for unasked. A session
//! that takes up newer tools and one he quit both end their join
//! with 0, and the window waited a minute on each, asking the node
//! each second for a join of its cell: over one he had quit that
//! join woke the conversation its host still kept, and the line
//! said it began again (2026-12-15). A host now says which it was as
//! the join ends: of a conversation closed for good its last words
//! are `CLOSED`, and of one it only stopped, to resume, others.
//!
//! A host from before that said the same words of both, so they
//! are no proof of an end for good, and a window that turned away
//! on them would leave a session that was beginning again. They are
//! read as this much: nothing here is to wake it. The wait stands
//! as any does, and asks the node for no join while its session is
//! in the run that closed. Two things say it is in another. The
//! node lets the cell go and holds it again. Or the session says
//! another word of when its run began (`presence.began`) than it
//! said as the join ended: a host that only stopped a conversation
//! keeps its cell held, and the wait that went by the cell alone
//! turned from such a session at its minute (2026-12-17). So the
//! node is asked how its sessions stand as the join ends and at
//! each second of the wait, and the first word it gives of the
//! run is the one that closed.
//!
//! A session that says no such word is one of a host from before
//! it, which says the closing words of a stop too: nothing tells
//! its runs apart, so it is asked for a second on, as it was before
//! the words were read. What the node doesn't say changes nothing:
//! no list, a list without the session, or no word of a run once
//! one was said. A wait that hears of no other run ends at its
//! minute as before, with nothing asked. A join made again that
//! ends so is asked for no more on the same terms.
//!
//! The words are read exact and last, since a session may print
//! them itself: any line after them, and any other end than 0, is
//! waited on as it was.

use std::io::Write;
use std::time::Instant;

use serde_json::Value;

use super::super::super::Window;
use super::{Rejoins, after};
use crate::cells;
use crate::reach::Asked;

/// What a host says last of a conversation closed for everyone, as
/// the node's join passes it on.
const CLOSED: &str = "mycelium: Conversation closed";

/// How the journal says a wait that asks for no join began, after
/// the code its join ended with.
pub(super) const UNASKED: &str = "closed for everyone, waited for unasked";

/// Why the journal says a wait that asked for no join asks again:
/// its session is in another run, or says none to tell one by.
const ANOTHER: &str = "its session began another run";
const UNSAID: &str = "its session says no run to tell another by";

/// How a wait whose join ended closed for everyone stands with the
/// node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Closed {
    /// The node has held its cell ever since, and its session says
    /// the run this names, where the node has said one since the
    /// join ended: no join is asked.
    Held(Option<String>),
    /// The node has let its cell go since: it is asked for as any
    /// is once the node holds it again.
    LetGo,
}

impl Rejoins {
    /// Whether the wait asks the node for no join yet, its join
    /// having ended closed for everyone and the node not having let
    /// its cell go since; `held` says whether the node holds it now.
    pub(super) fn waits_unasked(&mut self, held: bool) -> bool {
        let Some(waited) = &mut self.waited else {
            return false;
        };
        if !held && matches!(waited.closed, Some(Closed::Held(_))) {
            waited.closed = Some(Closed::LetGo);
        }
        matches!(waited.closed, Some(Closed::Held(_)))
    }

    /// Takes the word the session waited for says of when its run
    /// began, `began`, none where it says none: the first is the
    /// run that closed. Gives why the wait asks for a join from
    /// here on, where it does: its session says another run, or
    /// none before it has said any.
    fn hears_its_run(&mut self, began: Option<&str>) -> Option<&'static str> {
        let waited = self.waited.as_mut()?;
        let Some(Closed::Held(run)) = &mut waited.closed else {
            return None;
        };
        let why = match (run.as_deref(), began) {
            (None, Some(first)) => {
                *run = Some(first.to_owned());
                return None;
            }
            (None, None) => UNSAID,
            (Some(closed), Some(now)) if closed != now => ANOTHER,
            (Some(_), _) => return None,
        };
        waited.closed = None;
        Some(why)
    }
}

impl<Out: Write> Window<Out> {
    /// Notes, at each thing the node says of its cells, whether it
    /// holds the cell waited for still: one let go and held again
    /// between two looks at the wait is told so.
    pub(in crate::window) fn sees_the_cell_waited_for(&mut self) {
        let held = |waited: &super::Waited| cells::at(&self.held, &waited.address).is_some();
        let held = self.rejoins.waited.as_ref().is_some_and(held);
        self.rejoins.waits_unasked(held);
    }

    /// Whether the wait asks the node for no join yet (`Rejoins`'
    /// own), `held` saying whether the node holds its cell now.
    /// While it asks for none it asks how the node's sessions
    /// stand, which says what run its session is in.
    pub(super) fn waits_unasked(&mut self, held: bool) -> bool {
        let unasked = self.rejoins.waits_unasked(held);
        if unasked {
            self.asks_its_run();
        }
        unasked
    }

    /// Asks the node how its sessions stand. A thread that has gone
    /// answers nothing, and the wait then hears of no other run.
    fn asks_its_run(&self) {
        let _ = self.states.send(Asked::States);
    }

    /// Takes what the node says of how its `sessions` stand for the
    /// wait: the word the session waited for says of when its run
    /// began. In another run than the one that closed, or saying
    /// none at all, it is asked for from here on as any is, and the
    /// journal says why.
    pub(in crate::window) fn hears_its_run(&mut self, sessions: Option<&[Value]>) {
        let Some(waited) = &self.rejoins.waited else {
            return;
        };
        let Some(cell) = cells::at(&self.held, &waited.address) else {
            return;
        };
        let (key, took) = (format!("session:{}", cell.session), waited.since.elapsed());
        let its = |session: &&Value| session["key"].as_str() == Some(&key);
        let Some(session) = sessions.into_iter().flatten().find(its) else {
            return;
        };
        let began = session.pointer("/presence/began").and_then(Value::as_str);
        if let Some(why) = self.rejoins.hears_its_run(began) {
            let how = format!("{}: {why}", after("is asked for again", took));
            self.journal.rejoined(&cell, &how);
        }
    }

    /// Whether the join shown ended as that of a session closed for
    /// everyone does: with 0, the last line on its screen its host's
    /// word for it and nothing else. Where it did, the node is asked
    /// at once how its sessions stand, so the run that closed is
    /// read before another can begin.
    pub(super) fn closed_for_everyone(&self) -> bool {
        let lines = self.joined.lines(1);
        let mut said = lines.iter().map(|line| line.trim());
        let shut = self.went == Some(0) && said.rfind(|line| !line.is_empty()) == Some(CLOSED);
        if shut {
            self.asks_its_run();
        }
        shut
    }

    /// Tells the journal at `at` that a join made again in the wait
    /// for the session shown ended closed for everyone, after which
    /// the wait asks for no join as one that began so does.
    pub(super) fn closed_in_its_wait(&mut self, at: Instant) {
        let Some(waited) = &self.rejoins.waited else {
            return;
        };
        let took = at.saturating_duration_since(waited.since);
        let how = after("was closed for everyone, asked for no more", took);
        self.journal.rejoined(&self.cell, &how);
    }
}
