//! How a session stands on this machine, answered by its id: exactly
//! one of five ways ([`crate::wire::Stands`]), to whoever asks at the
//! node's own socket or its worker socket.
//!
//! A tree is cut for a session and claimed in its name, and what
//! purges trees asks this of each claim. So it keeps one rule above
//! the rest: it says ended of no session the record of every end
//! ([`super::every`]) wouldn't tell as it is asked, and everything
//! the node can't know reads as not known, which keeps the claim.
//!
//! What stands here is answered first, from the sessions as they are
//! now: one whose process runs here runs; one coming back through a
//! turn, or parked where its holder can wake it, is parked. Then what
//! the record keeps: one it saw leave is carried, only where the
//! mark of its start named the machine that started it, which that
//! machine alone wrote the answer for; one it tells as ended, ended.
//! Anything else is not known: an id of no session here, another
//! machine's session, one that left with no start marked, one that
//! ended before the record began or is yet to settle, and every
//! session ended here while the park markers can't be read, one the
//! node holds a presence of or none.
//!
//! Beside a session that runs here, is parked here or isn't known,
//! the answer says its newest carry from here where this node kept
//! that carry as failed ([`Shared::failed_from_here`]): whoever
//! asked the carry reads there that it failed, and at which step,
//! and the word beside it is as it was.

use std::collections::{BTreeMap, HashMap};

use super::super::{ENDS_SETTLE, Shared, standing, turns::Turns};
use super::every::{self, Stood};
use crate::carry::{kept, settle};
use crate::record::{Session, State};
use crate::store::Store;
use crate::wire::{FailedCarry, Stands, StandsSaid};

/// Whether the session `session`, kept as ended having last said
/// `at` here, still stands so among `sessions` as this is asked: no
/// turn holds it, and every presence of its id is `here`'s own, ended,
/// and says what it said then. A node holds one presence a session,
/// so one another machine says anything of stands as that machine
/// says.
pub(in crate::node) fn still<'a>(
    turns: &'a Turns,
    sessions: &'a [Session],
    here: &'a str,
) -> impl Fn(&str, &str) -> bool + 'a {
    move |session, at| {
        !turns.holds(session)
            && (sessions.iter().filter(|one| one.id == session))
                .all(|one| one.machine == here && one.state == State::Ended && one.at == at)
    }
}

impl<S: Store> Shared<S> {
    /// The newest carry from this machine of each session of
    /// `asked`, by the session's id, where this node kept that carry
    /// as failed ([`kept::failure`]): read off its record of carries
    /// as far back as settling looks ([`settle::LOOKED_FOR`]). A
    /// session whose newest carry from here didn't fail has none,
    /// whatever an older one came to, and so has one whose carry's
    /// words are none a node says ([`FailedCarry::said`]). Where the
    /// record can't be read none is said, which says nothing of
    /// whether one failed.
    fn failed_from_here(&self, asked: &[String]) -> HashMap<String, FailedCarry> {
        let now = jiff::Timestamp::now();
        let since = now.checked_sub(settle::LOOKED_FOR).unwrap_or(now);
        let carries = kept::read(&self.carries, since).unwrap_or_default();
        // Newest first, so the first of a session is its newest.
        let mut newest: HashMap<&str, &kept::Kept> = HashMap::new();
        for carry in (carries.iter()).filter(|carry| carry.said("from") == self.machine) {
            newest.entry(carry.said("session")).or_insert(carry);
        }
        let failed = |id: &String| {
            let carry = newest.get(id.as_str())?;
            let said =
                FailedCarry::said(carry.said("to"), kept::failed_at(carry)?, carry.said("at"));
            Some((id.clone(), said?))
        };
        asked.iter().filter_map(failed).collect()
    }

    /// How each session of `asked` stands here, by its id.
    ///
    /// # Errors
    ///
    /// Where more than [`Stands::MOST`] are asked of, in words.
    pub(in crate::node) fn stands(
        &self,
        asked: &[String],
    ) -> Result<BTreeMap<String, StandsSaid>, String> {
        if asked.len() > Stands::MOST {
            return Err(format!(
                "how sessions stand is asked of {} at most, and this names {}",
                Stands::MOST,
                asked.len()
            ));
        }
        // Read before anything is held, since each reads files.
        let parked = every::parked(&self.parked, &self.held).ok();
        let failed = self.failed_from_here(asked);
        let now = jiff::Timestamp::now();
        let inner = self.lock();
        let sessions = inner.state.sessions();
        let still = still(&inner.turns, &sessions, &self.machine);
        let one = |id: &String| {
            let here = (sessions.iter()).find(|one| one.id == *id && one.machine == self.machine);
            if here.is_some_and(|one| matches!(one.state, State::Busy | State::Idle)) {
                return Stands::Runs;
            }
            if inner.turns.holds(id) {
                return Stands::Parked;
            }
            if let Some(one) = here {
                // Which sessions are parked can't be read, so one
                // ended here may be parked to be woken.
                let Some(parked) = &parked else {
                    return Stands::Unknown;
                };
                if standing::standing(one, true, parked, &self.boot) == Some("parked") {
                    return Stands::Parked;
                }
            }
            match self.ends.kept_of(id, now, ENDS_SETTLE, &still) {
                // An agents' machine's node keeps no presence of a session
                // whose hold is over, so nothing above asked whether the
                // parks could be read. A mark that reads holds no
                // answer back: a park is woken through a presence
                // here that says so, which was asked above, and a
                // marker outlives the boot its holder ran in.
                Some(Stood::Ended(..)) if parked.is_none() => Stands::Unknown,
                Some(Stood::Ended(since, by)) => {
                    // How its hold ended, the code its program left
                    // and who asked that, as the record of the end
                    // says them.
                    let how = self.ends.how_of(id);
                    Stands::Ended {
                        since: since.to_string(),
                        by,
                        asked_by: how.as_ref().and_then(|how| how.asked_by.clone()),
                        code: how.as_ref().and_then(|how| how.code),
                        how: how.map(|how| how.how),
                    }
                }
                Some(Stood::Left(Some(to))) => Stands::Carried { to },
                Some(Stood::Left(None)) | None => Stands::Unknown,
            }
        };
        let said = |id: &String| {
            let stands = one(id);
            let beside = matches!(stands, Stands::Runs | Stands::Parked | Stands::Unknown);
            let carry = failed.get(id).filter(|_| beside).cloned();
            StandsSaid { stands, carry }
        };
        Ok(asked.iter().map(|id| (id.clone(), said(id))).collect())
    }
}
