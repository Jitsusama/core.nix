//! A hypha's turn of a pair of machines, let go on the word of the
//! machine its sessions left.
//!
//! A turn is held until this node sees the session where it went or
//! again where it left, or an hour has gone. A carry that fails
//! shows it neither where the session stays closed, or where it
//! came back while no link here reached its machine, so its asker
//! was refused for the turn until the hour had gone. The machine the
//! session left keeps the carry as failed and says so beside how the
//! session stands ([`crate::wire::StandsSaid`]). So where a
//! program's carry would be refused for the hypha's own turn, this
//! node asks that machine first, once an ask and on no clock, and a
//! carry to the turn's machine that it says failed lets the turn go.
//!
//! That word is taken unproved, and all it gains its sayer is a
//! carry asked of it sooner, which it judges by its own rules. It is
//! read only of a turn whose carry that machine answered to carry
//! on: its node keeps the order before it answers, so what it says
//! after of the session's newest carry is of that order or a later
//! one, never of a carry from before the turn. A turn whose ask got
//! no answer is let go by no word.

use std::sync::PoisonError;

use super::{Shared, Turns};
use crate::carry::easing;
use crate::record::Session;
use crate::store::Store;
use crate::wire::{Response, StandsOn};

/// What the machine asked a turn's carry answered to carry on: the
/// sessions of the hypha that stood there as it was asked, each by
/// its id, the machine they leave and the machine they go to.
pub(super) struct Carried {
    sessions: Vec<String>,
    from: String,
    to: String,
}

impl Carried {
    /// The sessions of `quest` on `from`, among `sessions`, carried
    /// on to `to`.
    pub(super) fn of(sessions: &[Session], (quest, from, to): (&str, &str, &str)) -> Self {
        let its = |one: &&Session| one.machine == from && one.quest.as_deref() == Some(quest);
        Self {
            sessions: (sessions.iter().filter(its))
                .map(|one| easing::id(one).to_owned())
                .collect(),
            from: from.to_owned(),
            to: to.to_owned(),
        }
    }
}

impl Turns {
    /// Keeps with the turn of `pair` that `taking` still holds what
    /// the machine asked its carry answered to carry on.
    pub(super) fn carried_on(&self, pair: &(String, String), taking: u64, carried: Carried) {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let mut turns = held.get_mut(pair).into_iter().flatten();
        if let Some(turn) = turns.find(|turn| turn.taking == taking) {
            turn.carried = Some(carried);
        }
    }

    /// The turn of `pair` that a carry of `quest` holds, where the
    /// machine asked that carry answered to carry it on: which
    /// taking it is, the ask of that machine how the sessions it
    /// carried on stand there, and the machine they go to.
    fn carried_of(&self, pair: &(String, String), quest: &str) -> Option<(u64, StandsOn, String)> {
        let held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let own = held.get(pair)?.iter().find(|turn| turn.quest == quest)?;
        let carried = own.carried.as_ref()?;
        let on = StandsOn {
            machine: carried.from.clone(),
            sessions: carried.sessions.clone(),
        };
        Some((own.taking, on, carried.to.clone()))
    }
}

impl<S: Store> Shared<S> {
    /// Lets go the turn of `pair` that a carry of `quest` holds,
    /// where the machine asked that carry answered to carry it on
    /// and now says, of a session it carried on, that its newest
    /// carry from there, to the turn's machine, failed: asked of
    /// that machine as any ask of how sessions stand there is
    /// ([`Self::stands_on`]), over the link that reaches it now,
    /// once, and the log says whose word let the turn go. Where that
    /// machine can't be asked, answers nothing, or says no such
    /// carry failed, the turn stands.
    pub(super) async fn let_go_where_failed(&self, pair: &(String, String), quest: &str) {
        let Some((taking, on, to)) = self.turns.carried_of(pair, quest) else {
            return;
        };
        let Ok(Response::Stands(said)) = self.stands_on(&on).await else {
            return;
        };
        let failed = on.sessions.iter().find_map(|id| {
            let carry = said.get(id)?.carry.as_ref()?;
            (carry.to() == to).then(|| (id, carry.failed().to_owned()))
        });
        let Some((session, step)) = failed else {
            return;
        };
        self.turns.let_go(pair, taking);
        said!(
            "let go of the turn of {} and {} that {}'s carry held: {} says its carry of {} to \
             {to} failed at its {} step",
            pair.0,
            pair.1,
            quest.escape_debug(),
            on.machine,
            session.escape_debug(),
            step.escape_debug()
        );
    }
}
