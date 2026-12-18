//! A starter's end of a lane a carry brought here.
//!
//! A lane moves: its machine is emptied, and its session is carried
//! to this one, where it stands in a hold the starter's machine
//! relayed no start of. The machine it came from said, on the
//! arrival it relayed, which cell its session left started by, and
//! this node's book keeps that word only of an arrival relayed over
//! a link a key proved ([`starts::Kept::left_started_by`]). The
//! machine it came from could end the lane itself, so its word of
//! whose the lane is gives that cell no more than it held already.
//!
//! So this node ends such a hold for a cell where all of these
//! hold, each by its own reading ([`Shared::arrived_started_by`]):
//!
//! - the newest line its book keeps of the hold names that cell as
//!   the starter its session left with;
//! - its book names that cell the hold's starter and no other, and
//!   no two sessions claim the hold;
//! - and it hears a session that goes by that cell's address stand,
//!   busy or idle, on the machine whose link the end came over, which
//!   is the link's own word and never a machine the ask names.
//!
//! Anything else is refused as an end of no start relayed from the
//! asking machine is, in the same words, which say the rule and
//! nothing of the hold, so an asker learns nothing of a hold that
//! is another cell's. The node's own bringing back of such a lane,
//! after a boot or a carry that failed, keeps that starter on its
//! line in turn, and is ended by the same three. A lane whose carry was kept
//! before the machine it left said a starter of it has a line that
//! names none, and is ended for no cell.

use super::super::{Shared, starts};
use crate::record::{Session, State};
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// Whether the hold `held` here is the arrival of a lane this
    /// node ends for `cell`, asked over the link from `from`, by the
    /// terms this file opens with. The log says which of them failed
    /// where the book's line names the cell and the end is refused.
    pub(super) fn arrived_started_by(&self, held: &str, from: &str, cell: &str) -> bool {
        let named = |start: &starts::Kept| {
            let left = start.left_started_by.as_deref();
            left.is_some_and(|left| left.eq_ignore_ascii_case(cell))
        };
        let kept = self.starts.started(held, &self.machine);
        if !kept.as_ref().is_some_and(named) {
            return false;
        }
        let sessions = self.lock().state.sessions();
        let stands = |one: &Session| {
            matches!(one.state, State::Busy | State::Idle)
                && one.machine == from
                && one.address.eq_ignore_ascii_case(cell)
        };
        let why = if !self.started_here(held, cell, &sessions) {
            "this node's book names that address the starter of no hold one session alone claims"
        } else if !sessions.iter().any(stands) {
            "this node hears no session at that address on the asking machine"
        } else {
            return true;
        };
        said!(
            "{from:?} asked to end {held:?}, which arrived here started by {cell:?}, refused: {why}"
        );
        false
    }
}
