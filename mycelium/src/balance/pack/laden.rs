//! The machines that cost money and refuse work, and which of them
//! hold work that lands on the rest.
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
//! A machine that refuses may hold work all the same. One that
//! refuses by another key than the cordon's keeps what it holds,
//! the runs that tolerate its key among it: nothing of it lands
//! elsewhere, so it changes no verdict. One being emptied, which
//! refuses by the cordon's key ([`placement::CORDONED`]), holds
//! what it took before: where it says a heavy run in hand, running
//! or waiting, or holds a session, by its node's count or by what
//! the mesh knows there, it is laden. Its work is on no machine
//! weighed and lands on them as it empties, so it is weighed as
//! one already going: its cores taken and its memory in use are
//! carried by the rest beside their own, and its sessions land
//! only where a session may ([`emptiest_first::carried`]). One
//! fewer is said only where the rest carry that too. A laden
//! machine that doesn't say its figures is weighed as nothing
//! known, so while one is, one fewer isn't said. One more is said
//! as it would be without them.
//!
//! It is what machines say: one that says no runs in hand and
//! counts no session, as one silent does, isn't laden, so the list
//! is a floor.

use super::{Weighed, emptiest_first, weigh};
use crate::declared::Effect;
use crate::facts::Machine;
use crate::placement;
use crate::record::{Session, State};

/// The machines being emptied that hold work still.
pub(super) struct Laden<'a> {
    /// Each, by name, in order.
    each: Vec<&'a Machine>,
    /// Those of them that say their figures, weighed as the rest
    /// are: one takes sessions where it holds one to land.
    going: Vec<Weighed<'a>>,
}

/// Those of `refusing`, the machines a pack names so, that are being
/// emptied and say a heavy run in hand or hold a session, their
/// node's count or one of `sessions` that runs there, as of `now`.
pub(super) fn read<'a>(
    refusing: &[&'a Machine],
    sessions: &[Session],
    now: jiff::Timestamp,
) -> Laden<'a> {
    let emptied = |one: &Machine| {
        let cordon = |taint: &crate::declared::Taint| {
            taint.key == placement::CORDONED && taint.effect == Effect::Never
        };
        placement::taints(one).iter().any(cordon)
    };
    let runs = |one: &Machine| {
        let in_hand = one.room.as_ref().and_then(|room| room.in_hand.as_ref());
        in_hand.is_some_and(|runs| runs.running.saturating_add(runs.waiting) > 0)
    };
    let runs_on = |known: &&Session| matches!(known.state, State::Busy | State::Idle);
    let known =
        |one: &Machine| (sessions.iter().filter(runs_on)).any(|known| known.machine == one.name);
    let holds = |one: &Machine| one.holds.is_some_and(|holds| holds > 0);
    let laden = |one: &&Machine| emptied(one) && (runs(one) || holds(one) || known(one));
    let mut each: Vec<&Machine> = refusing.iter().copied().filter(laden).collect();
    each.sort_by(|one, other| one.name.cmp(&other.name));
    let weighed = |one: &&'a Machine| weigh(one, sessions, false, now).ok();
    let lands = |one: Weighed<'a>| Weighed {
        takes_sessions: one.sessions > 0,
        ..one
    };
    let going = each.iter().filter_map(weighed).map(lands).collect();
    Laden { each, going }
}

impl Laden<'_> {
    /// Their names, in order.
    pub(super) fn names(&self) -> Vec<String> {
        self.each.iter().map(|one| one.name.clone()).collect()
    }

    /// Whether each says its figures, as none does of none.
    fn says(&self) -> bool {
        self.going.len() == self.each.len()
    }

    /// The cores taken on them, which the rest must carry: none
    /// where none is laden or one doesn't say its figures.
    pub(super) fn cores(&self) -> Option<f64> {
        let taken = || self.going.iter().map(|one| one.taken).sum();
        (self.says() && !self.each.is_empty()).then(taken)
    }

    /// Whether the rest of `weighed` would carry the work of them
    /// all with each of `gone` gone, and the work of these beside it
    /// ([`emptiest_first::carried`]): never while one of these
    /// doesn't say its figures.
    pub(super) fn carried(
        &self,
        weighed: &[Weighed],
        gone: &[&Weighed],
        silent: u32,
        held: f64,
    ) -> bool {
        self.says() && emptiest_first::carried(weighed, gone, &self.going, silent, held)
    }

    /// What a reading whose verdict is one fewer says beside it,
    /// with the work of these to carry too ([`emptiest_first::said`]).
    pub(super) fn said(
        &self,
        weighed: &[Weighed],
        ranked: &[&Weighed],
        silent: u32,
        held: f64,
    ) -> (Vec<String>, Option<usize>) {
        emptiest_first::said(weighed, ranked, &self.going, silent, held)
    }
}
