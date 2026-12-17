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
//! as any does, and asks the node for no join until the node has
//! let the cell go and holds it again, which is its session begun
//! again by itself; one that never is ends the wait at its minute
//! as before, with nothing asked. A join made again that ends so is
//! asked for no more on the same terms.
//!
//! The words are read exact and last, since a session may print
//! them itself: any line after them, and any other end than 0, is
//! waited on as it was.

use std::io::Write;
use std::time::Instant;

use super::super::super::Window;
use super::{Rejoins, after};
use crate::cells;

/// What a host says last of a conversation closed for everyone, as
/// the node's join passes it on.
const CLOSED: &str = "mycelium: Conversation closed";

/// How the journal says a wait that asks for no join began, after
/// the code its join ended with.
pub(super) const UNASKED: &str = "closed for everyone, waited for unasked";

/// How a wait whose join ended closed for everyone stands with the
/// node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Closed {
    /// The node has held its cell ever since: no join is asked.
    Held,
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
        if !held && waited.closed == Some(Closed::Held) {
            waited.closed = Some(Closed::LetGo);
        }
        waited.closed == Some(Closed::Held)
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

    /// Whether the join shown ended as that of a session closed for
    /// everyone does: with 0, the last line on its screen its host's
    /// word for it and nothing else.
    pub(super) fn closed_for_everyone(&self) -> bool {
        let lines = self.joined.lines(1);
        let mut said = lines.iter().map(|line| line.trim());
        self.went == Some(0) && said.rfind(|line| !line.is_empty()) == Some(CLOSED)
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
