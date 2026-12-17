//! The machines that cost money and refuse work, and which of them
//! hold work still.
//!
//! A machine is named as refusing where it is ready and refuses by
//! a taint that says never, as its row says
//! ([`crate::balance::Load::refuses`]). Placement sends it no work
//! that doesn't tolerate the key, so none is weighed: it isn't
//! counted among the machines, lends no room or cores, lacks
//! nothing that stops a verdict, and is never the one to go. One
//! that takes runs still ([`crate::balance::Load::takes_runs`]) is
//! weighed and not named so: it may go as any may, and nothing a
//! machine that takes sessions holds is weighed as landing on it.
//!
//! A machine that refuses may hold work all the same: what it took
//! before it refused, or what tolerates its key. One that says a
//! heavy run in hand, running or waiting, or that holds a session,
//! by its node's count or by what the mesh knows there, is laden.
//! Its work is on no machine weighed, so those weighed read lighter
//! than the realm is, and they are where that work lands once its
//! machine is emptied. While any is laden no machine is let go: one
//! fewer isn't said. One more is said as it would be without them.
//!
//! It is what machines say: one that says no runs in hand and
//! counts no session, as one silent does, isn't laden, so the list
//! is a floor.

use super::Pack;
use crate::facts::Machine;
use crate::record::{Session, State};

/// Those of `refusing`, the machines a pack names so, that say a
/// heavy run in hand or hold a session, their node's count or one
/// of `sessions` that runs there: by name, in order.
pub(super) fn read(refusing: &[&Machine], sessions: &[Session]) -> Vec<String> {
    let runs = |one: &Machine| {
        let in_hand = one.room.as_ref().and_then(|room| room.in_hand.as_ref());
        in_hand.is_some_and(|runs| runs.running.saturating_add(runs.waiting) > 0)
    };
    let runs_on = |known: &&Session| matches!(known.state, State::Busy | State::Idle);
    let known =
        |one: &Machine| (sessions.iter().filter(runs_on)).any(|known| known.machine == one.name);
    let holds = |one: &Machine| one.holds.is_some_and(|holds| holds > 0);
    let laden = |one: &&&Machine| runs(one) || holds(one) || known(one);
    let mut names: Vec<String> = (refusing.iter().filter(laden))
        .map(|one| one.name.clone())
        .collect();
    names.sort();
    names
}

impl Pack {
    /// Whether what the pack names beside its figures lets a machine
    /// go: no run a node turned away, and no machine laden.
    pub(super) fn lets_go(&self) -> bool {
        self.waited.is_none() && self.laden.is_empty()
    }
}
