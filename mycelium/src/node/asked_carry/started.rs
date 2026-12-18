//! The carry of a lane that the cell that started it asks, from the
//! machine that cell stands on ([`crate::wire::Request::CarryStart`]).
//!
//! A cell that sprouts a lane on another machine ends it by the id
//! its sprout was answered ([`super::super::starter_ends`]), and
//! carries it by that id too, beside the person, the lane's own
//! session and a program on the machine that made the lane's
//! machine, so a lane on a machine being emptied, or on the wrong
//! one, waits on none of those. This is the lane's machine's half
//! of the carry such a cell asks: the
//! end of the link from the cell's machine hands this node the ask,
//! and the node tells the lane's sessions, keeps the carry under
//! its own name and carries it on, as it carries on a program's
//! ([`super`]).
//!
//! Whose lane it is this node reads of its own book, and of nothing
//! the ask says. Every session of the hypha named that stands here
//! must stand in a hold this node's own word of its presence names,
//! which its book kept either as a start relayed from the asking
//! machine whose line says that cell asked it, or as the arrival of
//! a lane that cell began, asked from the machine this node hears
//! the cell stand on ([`Shared::arrival_is`]); no two sessions may
//! claim such a hold; and one of them must stand in the hold the
//! ask names. One session that fails refuses them all, in words
//! that say the rule and nothing of the hold that failed, so an
//! asker learns nothing of a hold that is another cell's. A hold
//! this node began the lane's session in again, after a boot or a
//! regrow, is neither, and is carried for no starter.
//!
//! A starter's asking gives no machine a hypha. The lane lands
//! where the machine that made this one said the hypha was given,
//! or where this machine may carry it on its own word
//! ([`Shared::on_whose_word`]), which the machine it goes to is
//! asked of first. Nothing is kept as given by it, whichever
//! machine asks: one asked from the machine that made this one, or
//! from the one it names as its emptier, is judged by this file
//! alone and never as a program's of that machine. It orders
//! nothing that stands and takes no order back. While this machine
//! names a node as its emptier, only a cell on that node's machine
//! carries its lane ([`Shared::takes_its_emptiers`]).
//!
//! The asker is taken as a starter's end is: the end of a link, on
//! a machine where no person works or as the node's own process or
//! the person's login. Which session asks is the asking machine's
//! node's word, as it is of every start that machine relays.

use super::super::carried::together::{Partly, carries, told_as};
use super::super::weighed::Owing;
use super::super::{Shared, asker, carries_whole, claims, since_unlisted};
use super::AskedBy;
use crate::carry::easing;
use crate::record::Session;
use crate::store::Store;
use crate::wire::{CarryStart, Reply, Response, Starter};

/// The most bytes of the hold a starter says it asks from.
const UNIT_MOST: usize = 128;

/// Who asks a starter's carry and of what: the machine it is asked
/// from, the cell, and the hold its lane stands in here.
type Whose<'a> = (&'a str, &'a str, &'a str);

impl<S: Store> Shared<S> {
    /// Carries every session of the hypha `asked` names that stands
    /// here to the machine beside it names, for the cell it says
    /// started their lane: told, kept and carried on by this node
    /// under its own name, or refused with no session told, by the
    /// terms this file opens with. Answers each session as handed
    /// to this node, as a program's carry is answered. The log says
    /// each ask of an asker it took, the hold the cell asked from
    /// and how it ended.
    pub(in crate::node) async fn carry_start(&self, asked: CarryStart) -> Reply {
        let CarryStart {
            quest,
            to,
            from,
            unit,
            why,
            starter: Starter { cell, held },
        } = asked;
        let asks = format!(
            "the carry of {} to {} that {} asks as its starter from {} on {}",
            quest.escape_debug(),
            to.escape_debug(),
            cell.escape_debug(),
            unit.escape_debug(),
            from.escape_debug()
        );
        let ((by, ..), unlisted) = self.judged_noting().await?;
        if !(self.processes.is_unattended() || asker::relays(self.client, by)) {
            said!("{asks} isn't made: asked by {by}");
            return Err(format!(
                "{} takes a starter's carry only where no person works, as from a link's \
                 end, and a person works here, so this asker, judged {by}, isn't taken{}",
                self.machine,
                since_unlisted(unlisted.as_ref())
            ));
        }
        self.takes_its_emptiers(&from)?;
        let why = self.starters_reason((&cell, &unit), &from, &why)?;
        let whose = (from.as_str(), cell.as_str(), held.as_str());
        let told = self.carry_start_asked((&quest, &to), whose, &why).await;
        match told {
            Ok(addresses) => {
                said!(
                    "{} {asks}, and this node {}",
                    told_as(&addresses),
                    carries(&addresses)
                );
                Ok(Response::Carried(serde_json::json!({
                    "step": "handed", "state": "done", "machine": to,
                    "sessions": [], "handed": addresses,
                })))
            }
            Err(why) => {
                said!("{asks} isn't made: {why}");
                Err(why)
            }
        }
    }

    /// The reason a carry that `cell` asks as a lane's starter from
    /// the hold `unit` on `from`, for `why`, is told and kept by:
    /// who asked, then its own words. The whole is held to what a
    /// machine beside takes of a session's own arrival
    /// ([`crate::carry::sessions_why_holds`]), so a reason that
    /// machine would refuse is refused here, before a session is
    /// told; a blank reason says nothing, and is refused too, as is
    /// a hold that is blank or past [`UNIT_MOST`] bytes.
    fn starters_reason(
        &self,
        (cell, unit): (&str, &str),
        from: &str,
        why: &str,
    ) -> Result<String, String> {
        let named = !unit.trim().is_empty() && unit.len() <= UNIT_MOST;
        let whole = format!("asked by its starter {cell} on {from}: {why}");
        if named && !why.trim().is_empty() && crate::carry::sessions_why_holds(&whole) {
            return Ok(whole);
        }
        Err(format!(
            "{} takes a starter's carry only with the hold asked from, {UNIT_MOST} bytes at \
             most, and a reason that with its starter and machine is one plain line of \
             1024 bytes at most, so none was told: say a shorter reason",
            self.machine
        ))
    }

    /// [`Self::carry_start_judged`], judged again once the machine
    /// the lane goes to said yes to what the first judging left
    /// owing it ([`Self::asks_first`]), as a program's carry is.
    async fn carry_start_asked(
        &self,
        quest_to: (&str, &str),
        whose: Whose<'_>,
        why: &str,
    ) -> Result<Vec<String>, String> {
        let mut first = Owing::default();
        let asked = (quest_to, whose, why);
        let came = self.carry_start_judged(asked, &mut first).await;
        if !self.asks_first(&mut first).await? {
            return came.map_err(|unmade| unmade.why);
        }
        let came = self.carry_start_judged(asked, &mut first).await;
        came.map_err(|unmade| unmade.why)
    }

    /// Tells every session of `quest` standing here the carry to
    /// `to` that `cell` on `from` asks as the starter of the lane
    /// held here as `held`, for `why`, the reason whole, and carries
    /// them on together, under the lock carries are made under;
    /// answers the address each goes by. Each thing this refuses it
    /// refuses for them all, before any is told: whose lane each is
    /// first ([`Self::each_its_lane`]), and then what a program's
    /// carry is refused for and paced as, but that no word here
    /// gives `to` the hypha ([`Self::on_whose_word`]).
    async fn carry_start_judged(
        &self,
        ((quest, to), (from, cell, held), why): ((&str, &str), Whose<'_>, &str),
        first: &mut Owing,
    ) -> Result<Vec<String>, Partly> {
        let none = |why: String| Partly { told: 0, why };
        self.agents_may_start().map_err(none)?;
        // Its sessions are read once the lock is held, so one told a
        // carry since is seen.
        let _carrying = self.carrying.lock().await;
        self.takes_its_emptiers(from).map_err(none)?;
        let sessions = self.lock().state.sessions();
        let (all, shares, recorded) = self.quests_all_here(&sessions, quest).map_err(none)?;
        self.each_its_lane(&all, (from, cell, held), &sessions)
            .map_err(none)?;
        let word =
            |address: &str, id: &str| self.on_whose_word(&shares, (to, quest), (address, id));
        let going = self
            .each_going(all, &shares, (quest, to), first, word)
            .map_err(none)?;
        let ids: Vec<&str> = going.iter().map(|one| easing::id(one.target)).collect();
        let whole = carries_whole(recorded, (quest, &ids, &self.machine), &sessions);
        let asked_by = AskedBy::Starter {
            machine: from,
            cell,
        };
        self.told_and_carried_on(
            &going,
            (quest, to),
            (shares, whole),
            (asked_by, (why, None)),
            first,
        )
        .await?;
        Ok(going.into_iter().map(|one| one.address).collect())
    }

    /// Refuses the carry of `all`, the sessions of one hypha standing
    /// here, for `cell` asking from `from` as the starter of the lane
    /// held as `held`, unless each stands in a hold that is that
    /// cell's lane by this node's own book ([`Self::its_lane`]) and
    /// one of them stands in `held`. The refusal says the rule and
    /// nothing of which session or hold failed it; the log says
    /// which, and why.
    fn each_its_lane(
        &self,
        all: &[(&Session, String)],
        (from, cell, held): Whose<'_>,
        sessions: &[Session],
    ) -> Result<(), String> {
        let mut named = false;
        let mut failed = None;
        for (target, address) in all {
            let stands =
                Self::hold_by_wake(target).filter(|hold| target.held.as_deref() == Some(*hold));
            let judged = stands.map_or(
                Err("this node names no hold of its own that it runs in"),
                |hold| self.its_lane(hold, (from, cell), sessions),
            );
            named |= stands == Some(held);
            if let Err(why) = judged {
                failed = failed.or(Some((address.as_str(), why)));
            }
        }
        let (whom, why) = match failed {
            Some(failed) => failed,
            None if named => return Ok(()),
            None => (
                held,
                "no session of the hypha asked stands in that hold here",
            ),
        };
        said!(
            "{from:?} asked a carry for {cell:?} as the starter of {held:?}, refused of \
             {whom:?}: {why}"
        );
        Err(format!(
            "{}'s book doesn't say the session asking on {from} began the hold named and \
             every other a session of that hypha stands in here, so none was told: ask that \
             session to carry itself",
            self.machine
        ))
    }

    /// Whether the hold `hold` here is a lane this node carries for
    /// `cell`, asked over the link from `from`: a start its book let
    /// go ahead as relayed from `from` whose line says that cell
    /// asked it ([`super::super::starts::Starts::said`]), with no
    /// second session claiming the hold; or the arrival of a lane
    /// that cell began ([`Self::arrival_is`]).
    ///
    /// # Errors
    ///
    /// Which of those failed, for the log alone.
    fn its_lane(
        &self,
        hold: &str,
        (from, cell): (&str, &str),
        sessions: &[Session],
    ) -> Result<(), &'static str> {
        let here = &self.machine;
        if self.starts.relayed_from(hold, here).as_deref() == Some(from) {
            let said = self.starts.said().but_shared(claims(sessions));
            let its = said
                .of(here, hold)
                .is_some_and(|starter| starter.eq_ignore_ascii_case(cell));
            return its.then_some(()).ok_or(
                "this node's book says another cell, or none, asked the start relayed of its \
                 hold, or two sessions claim it",
            );
        }
        match self.arrival_is(hold, from, cell) {
            Ok(true) => Ok(()),
            Ok(false) => Err(
                "this node's book keeps its hold as no start relayed from the asking machine \
                 and no arrival that cell began",
            ),
            Err(why) => Err(why),
        }
    }
}
