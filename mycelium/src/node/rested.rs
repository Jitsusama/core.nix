//! The links a node lets rest, and dials again: what acts on the
//! judgement [`super::rests`] makes, for a node started saying it
//! lets links rest (`--rests-links`), and for no other.
//!
//! Joel on 8 December 2026: «we should not be relying on my laptop, it
//! is heavily loaded». A link to a room with nothing on it costs his
//! machine a process and what the room says each minute. Each look
//! ([`Pace::every`]) the node judges the machines it links itself; one
//! whose row says its link would rest at every look for
//! [`Pace::apart`] is let rest ([`AtRest::ask`]): its ways in drop its
//! link, it is marked out of reach with no ending counted, and it
//! stays in the book. Where a row that was on its way to a rest comes
//! to be kept, the log says by what.
//!
//! A rest is never evidence. Every judge of the node reads a machine
//! at rest as one out of reach, as its record says; only what the
//! node answers of its machines says it stopped on the node's own
//! word, so a list reads it rested and not lost. And a machine at
//! rest is dialled again, one line in the log saying why, before
//! anything is asked of it ([`crate::link::starts::Asks`]), as a
//! start, a run or a carry names it, and at a look where the node
//! holds a session
//! there, a start, a run or a carry of its own names it, a machine beside
//! tells of a session on it, no machine whose link is kept names it any
//! more, it has rested [`Pace::most`], or fewer agents' machines than the
//! ground kept stand linked with nothing on them, the one that rested
//! longest first.
//!
//! What an agents' machine at rest gains by another road than this node's
//! is heard so: a session, as one a carry between two machines brings, by
//! the row a machine beside tells of it ([`crate::link::shown::Shown`]),
//! since this node links the machine no longer and a machine that names it
//! tells this node who lives there, within one look of the telling; a run,
//! which is no session and which no machine tells of another, at the dial
//! after [`Pace::most`].

use std::collections::{BTreeMap, BTreeSet};

use super::{REDIAL_AWAITED_MOST, REDIAL_LOOKED_EVERY, Shared, rests, ticking};
use crate::facts::{self, Readiness};
use crate::link::at_rest::{AtRest, Pace};
use crate::placement::{Need, Work};
use crate::store::Store;
use crate::wire::Rests;

/// Since when each machine's row has said its link would rest at
/// every look.
pub(super) type Due = BTreeMap<String, jiff::Timestamp>;

/// Why a machine at rest is dialled again, where it is: `has` is what
/// the node itself has of it, `told` how many sessions machines beside tell
/// of on it, `named` whether an agents' machine whose link is kept names it
/// still, and `long` whether it rested as long as a link rests.
fn wanted(has: rests::Seen, told: usize, named: bool, long: bool) -> Option<&'static str> {
    let whys = [
        (
            has.held.living > 0 || has.held.parked > 0,
            "the node holds a session there",
        ),
        (has.starting, "a start is on its way there"),
        (has.handed > 0, "a run is handed on to it"),
        (has.carried, "a carry names it"),
        (told > 0, "a room beside tells of a session there"),
        (!named, "no room whose link is kept names it now"),
        (long, "it rested as long as a link rests"),
    ];
    whys.iter().find(|(holds, _)| *holds).map(|(_, why)| *why)
}

impl<S: Store> Shared<S> {
    /// Has `machine` dialled again where its link was let rest,
    /// saying `why`, and waits for its link as long as a start waits
    /// for one that dropped lately, so what names a machine at rest
    /// is judged as of a machine in reach. It waits only while a way
    /// may yet bring that link
    /// ([`crate::link::at_rest::AtRest::may_bring`]), as what is
    /// asked over the link does: with each way kept to the machine
    /// standing aside, its way in having said it stopped, every run
    /// and carry that named it inside the minute waited the whole of
    /// this for a link nothing dialled (council 000139: F1, F17,
    /// F23).
    pub(super) async fn dialled(&self, machine: &str, why: &str) {
        if !self.at_rest.waits_on(machine, why) {
            return;
        }
        let linked = || {
            let others = self.others();
            let ready = |one: &facts::Machine| one.name == machine && one.state == Readiness::Ready;
            others.iter().any(ready)
        };
        let until = tokio::time::Instant::now() + REDIAL_AWAITED_MOST;
        let awaited = || self.at_rest.may_bring(machine);
        while !linked() && awaited() && tokio::time::Instant::now() < until {
            tokio::time::sleep(REDIAL_LOOKED_EVERY).await;
        }
    }

    /// What a start that names `machine`, out of reach, waits for
    /// its link as: one let rest, dialled again here with one line
    /// in the log, or one that dropped since `since`, in milliseconds
    /// since the epoch; none where it is neither, so nothing is
    /// waited for. The dial comes first: a machine at rest whose link
    /// also ended lately was waited for with nothing dialling it.
    pub(super) fn start_awaits(&self, machine: &str, since: i64) -> Option<&'static str> {
        if self.at_rest.waits_on(machine, "a start names it") {
            Some("which was let rest")
        } else if self.store.endings(machine, since) > 0 {
            Some("which dropped lately")
        } else {
            None
        }
    }

    /// Has each machine `work` names dialled again where its link was
    /// let rest ([`Self::dialled`]).
    pub(super) async fn dialled_for(&self, work: &Work, why: &str) {
        for need in &work.needs {
            if let Need::Machine(name) = need {
                self.dialled(name, why).await;
            }
        }
    }

    /// Looks each `pace.every` at the links this node would let rest,
    /// lets rest those due and dials again those wanted
    /// ([`Self::rest_look`]), apart from the thread every link's
    /// hearing shares.
    pub(super) async fn rest_links(self, pace: Pace) {
        said!(
            "this node lets the link of a machine rest that nothing keeps for {} minutes, and \
             dials it again before anything is asked of it",
            pace.apart / 60
        );
        let mut due = Due::new();
        let mut every = ticking(pace.every);
        loop {
            every.tick().await;
            let (shared, was) = (self.clone(), std::mem::take(&mut due));
            let looked = tokio::task::spawn_blocking(move || {
                let mut due = was;
                shared.rest_look(&mut due, pace, jiff::Timestamp::now());
                due
            });
            match looked.await {
                Ok(looked) => due = looked,
                Err(error) => said!("a look at the links to let rest failed: {error}"),
            }
        }
    }

    /// One look as of `now`: dials again each machine at rest that is
    /// wanted, then asks the rest of each machine whose row has said
    /// its link would rest since `pace.apart` ago, as `due` keeps.
    pub(super) fn rest_look(&self, due: &mut Due, pace: Pace, now: jiff::Timestamp) {
        let claimed = self.store.claimed_here();
        let linked = self.seen_on(&claimed, &claimed, now);
        let others = self.others();
        let said = rests::of(&linked, &others, now);
        self.dial_wanted((&claimed, &linked, &others, &said), pace, now);
        rest_due(&self.at_rest, &said, due, pace, now);
    }

    /// Dials again each machine at rest that is wanted ([`wanted`]),
    /// and, where fewer agents' machines than the ground kept stand linked
    /// with nothing on them, as many more, those that rested longest first.
    fn dial_wanted(
        &self,
        (claimed, linked, others, said): (
            &BTreeSet<String>,
            &BTreeMap<String, rests::Seen>,
            &[facts::Machine],
            &Rests,
        ),
        pace: Pace,
        now: jiff::Timestamp,
    ) {
        let resting = self.at_rest.all();
        if resting.is_empty() {
            return;
        }
        let names = resting.iter().map(|(machine, _)| machine.clone()).collect();
        let has = self.seen_on(&names, claimed, now);
        let mut left = Vec::new();
        for (machine, rest) in resting {
            let why = wanted(
                has.get(&machine).copied().unwrap_or_default(),
                self.shown.on(&machine),
                rests::named_at_rest(&machine, linked, said, others, now),
                now.as_second() - rest.since >= pace.most,
            );
            match why {
                Some(why) => drop(self.at_rest.dial(&machine, why)),
                None => left.push((rest.since, machine)),
            }
        }
        left.sort();
        let lacking = rests::GROUND.saturating_sub(rests::ground(said));
        for (_, machine) in left.into_iter().take(lacking) {
            let why = "fewer rooms than the ground it keeps stand linked with nothing on them";
            self.at_rest.dial(&machine, why);
        }
    }
}

/// Asks the rest of each machine of `said` whose row has said its
/// link would rest at every look since `pace.apart` before `now`, as
/// `due` keeps, and says of one that was on its way to a rest and is
/// kept now what keeps it. A machine dialled out of its rest is
/// counted from when whatever names it awaits it no longer
/// ([`AtRest::awaited`]), what it was counted from before let go:
/// its link comes up before its word is read, and until then its
/// row says what it said before the rest, so a look between the
/// two let the link rest again under what had it dialled, where
/// the pace lets a row rest that soon. It is awaited from when its
/// dial is asked, not from when its link stands, so a dial that
/// waits its turn most of [`crate::link::at_rest::DIALLED_FOR`]
/// leaves less of it over the link: a pace that rests a row at one
/// look, as a test's does, may then rest it under what dialled it,
/// where the node's own, ten minutes of looks, can't.
fn rest_due(at_rest: &AtRest, said: &Rests, due: &mut Due, pace: Pace, now: jiff::Timestamp) {
    due.retain(|machine, _| said.machines.iter().any(|one| one.machine == *machine));
    for one in &said.machines {
        if !one.rests {
            if due.remove(&one.machine).is_some() {
                said!(
                    "{}'s link is not let rest: it is kept by {}",
                    one.machine,
                    one.keeps.join(", ")
                );
            }
            continue;
        }
        if at_rest.awaited(&one.machine) {
            due.remove(&one.machine);
            continue;
        }
        let since = *due.entry(one.machine.clone()).or_insert(now);
        if now.as_second() - since.as_second() >= pace.apart {
            due.remove(&one.machine);
            at_rest.ask(&one.machine, "nothing is on it, and a room beside names it");
        }
    }
}
