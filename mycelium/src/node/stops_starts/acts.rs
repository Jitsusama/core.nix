//! What an armed node does by its look: it stops the machine its
//! watch says to stop, and nothing more yet. A machine its watch
//! would empty, and one more it would start, are still only said.
//!
//! A look says to stop a machine once one fewer has been held of it
//! for twenty quiet minutes with no session on it and under a core
//! taken ([`crate::balance::Would`]). An armed node that is the one
//! to act ([`crate::facts::acts`]) then asks ([`due`]) where the
//! file root laid names the machine ([`super::armed`]), one machine
//! at a time, and no machine again inside [`ASKED_AGAIN_AFTER`] of
//! its last asking's end, however that ended ([`Acting`]).
//!
//! An asking stops nothing on the look's word, which is what this
//! node knew of the machine a minute at a time. It judges anew, as
//! it is made ([`Shared::stop_held_nothing`]): the machine is a
//! make this node's book holds standing, its time not up, whose
//! provider the node still asks, or else one the arming file says
//! the place and the asker of, which itself says this node made it,
//! stopped by the one provider the node asks ([`Shared::how_to_stop`]);
//! and nothing is there, by the
//! machine's own record, said under [`SAID_WITHIN`] ago, and by what
//! this node holds of it, weighed as a link that would rest is
//! ([`rests::kept`]): no session living or parked, no program its
//! node holds, no heavy run in hand, no leaving declared, no
//! session told of beside it, and no start, run or carry of this
//! node's on its way there. Only then is its provider asked to stop
//! it ([`made::stop`]), told whom it was made for. Any doubt leaves the
//! machine up: a record gone old, a count the machine doesn't say,
//! a book that can't be read, a provider that refuses.
//!
//! What this costs, known: the machine is judged by the record it
//! last said and not by an ask it answers in the act, so a start
//! that lands on it between that record and its provider's stop,
//! two minutes or so, is cut by a stop that keeps its disk. The ask
//! a machine answers by refusing work from then on is to take this
//! judgement's place.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use jiff::Timestamp;
use serde::Serialize;
use tokio::time::Instant;

use super::super::{Shared, rests, still_asked};
use super::armed::{ARMED, May, Outside};
use super::emptied_by::OTHERS;
use super::{Line, keep_as, starts, timed};
use crate::balance::{self, Act};
use crate::facts::{self, Readiness};
use crate::made;
use crate::store::Store;

/// How long after an asking of a machine ended, however it ended,
/// before the node asks of that machine again: twenty minutes, the
/// time its watch holds one fewer of a machine before it says to
/// stop it, so a machine kept up, or one its provider refused to
/// stop, is judged again no sooner than it was first.
pub(super) const ASKED_AGAIN_AFTER: Duration = Duration::from_secs(20 * 60);

/// For how many seconds a machine's record of itself counts as said
/// now, where a stop is judged by it: a minute and a half, one of
/// the minutes it says its machine by and half of the next.
const SAID_WITHIN: i64 = 90;

/// By how many seconds a machine's record of itself may be ahead of
/// this node's clock and still count: the two clocks' drift.
const AHEAD_MOST: i64 = 60;

/// What a record gone old, or said by a machine out of reach, is
/// named among what keeps a machine up.
pub(super) const OLD: &str = "old";

/// What a machine that says it is kept is named among what keeps
/// it up: by its own word it is never software's to stop.
pub(super) const SAYS_KEPT: &str = "kept";

/// Why a line isn't kept in a day's file that holds all it may.
pub(super) const FULL: &str = "its day's file is full";

/// What an armed node keeps of its askings, in memory alone: a node
/// that starts again asks of nothing until its watch has held one
/// fewer anew.
#[derive(Debug, Default, Clone)]
pub(super) struct Acting(Arc<Mutex<Asked>>);

/// The asking under way, and when each machine's last ended.
#[derive(Debug, Default)]
struct Asked {
    asking: Option<String>,
    ended: BTreeMap<String, Instant>,
}

impl Acting {
    /// Begins an asking of `machine` at `now`, answering whether it
    /// may: none is under way, and none of this machine ended inside
    /// [`ASKED_AGAIN_AFTER`]. What ended longer ago is let go.
    pub(super) fn begin(&self, machine: &str, now: Instant) -> bool {
        let mut asked = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        (asked.ended).retain(|_, ended| now.saturating_duration_since(*ended) < ASKED_AGAIN_AFTER);
        if asked.asking.is_some() || asked.ended.contains_key(machine) {
            return false;
        }
        asked.asking = Some(machine.to_owned());
        true
    }

    /// Whether an asking of `machine` is under way, so a start at
    /// need begins none beside it.
    pub(super) fn asks(&self, machine: &str) -> bool {
        let asked = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        asked.asking.as_deref() == Some(machine)
    }

    /// The machine whose asking is under way, and those whose last
    /// asking ended inside [`ASKED_AGAIN_AFTER`] of `now`: what a
    /// look reads to say what holds a start ([`super::unstarted`]).
    pub(super) fn held(&self, now: Instant) -> (Option<String>, Vec<String>) {
        let asked = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let lately = |ended: &Instant| now.saturating_duration_since(*ended) < ASKED_AGAIN_AFTER;
        let ended = asked.ended.iter().filter(|(_, ended)| lately(ended));
        (
            asked.asking.clone(),
            ended.map(|(machine, _)| machine.clone()).collect(),
        )
    }

    /// Ends the asking of `machine` at `now`.
    pub(super) fn end(&self, machine: &str, now: Instant) {
        let mut asked = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        asked.asking = None;
        asked.ended.insert(machine.to_owned(), now);
    }

    /// Lets go of the asking under way and keeps no end of it, so
    /// its machine may be asked again at once: for one begun only
    /// to judge whether an asking is to be made.
    pub(super) fn let_go(&self) {
        (self.0.lock().unwrap_or_else(PoisonError::into_inner)).asking = None;
    }
}

/// The machine a look's `line` has an armed node ask to stop, where
/// it `may`: the node is the one to act, its watch would stop a
/// machine, and that machine is another than its own that the
/// arming file names.
pub(super) fn due<'a>(line: &'a Line, may: &May) -> Option<&'a str> {
    due_to(line, may, Act::Stop)
}

/// The machine a look's `line` has an armed node `act` on, where it
/// `may`: the node is the one to act, or the one to empty where the
/// act is an emptying, its watch would do that with a machine, and
/// that machine is another than its own that the arming file names.
pub(super) fn due_to<'a>(line: &'a Line, may: &May, act: Act) -> Option<&'a str> {
    let the_one = if act == Act::Empty {
        line.to_empty.empties
    } else {
        line.acts
    };
    let would = line.would.as_ref().filter(|_| the_one)?;
    let machine = would.machine.as_deref().filter(|_| would.act == act)?;
    (machine != line.machine && may.contains_key(machine)).then_some(machine)
}

/// How a machine is stopped: the program asked, the place it knows
/// the machine by, and whom it is told asks.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct ToStop {
    provider: String,
    place: String,
    asker: String,
}

/// How an asking to stop a machine ended, as its kept line says it.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Ended {
    /// Its provider stopped it.
    Stopped,
    /// It was left up for what is there, or unknown of it, each by
    /// the name [`rests::kept`] weighs it under, and [`OLD`] for a
    /// record it said too long ago.
    Kept(Vec<String>),
    /// It is no machine of this node's to stop, and why.
    NotOurs(String),
    /// Its provider didn't stop it, in the provider's words.
    Refused(String),
}

impl Ended {
    /// What the node's log is told of `machine`'s asking.
    pub(super) fn said(&self, machine: &str) -> String {
        match self {
            Self::Stopped => format!(
                "stopped {machine} by its look: its watch held one fewer of it, the machine's \
                 own record and what this node holds of it said nothing was there, and its \
                 provider stopped it, keeping its disks"
            ),
            Self::Kept(keeps) => format!(
                "left {machine} up, which its look would stop: kept by {}",
                keeps.join(", ")
            ),
            Self::NotOurs(why) => format!(
                "left {machine} up, which its look would stop: it isn't this node's to \
                 stop, since {why}"
            ),
            Self::Refused(refused) => format!(
                "left {machine} up, which its look would stop: its provider didn't stop it: \
                 {}",
                refused.escape_debug()
            ),
        }
    }
}

/// An asking's end as a line of the day's file keeps it, beside the
/// lines of the looks.
#[derive(Debug, Serialize)]
struct Kept<'a> {
    at: String,
    /// The machine whose node asked.
    machine: &'a str,
    word: &'static str,
    /// The machine it asked to stop.
    stop: &'a str,
    ended: &'a Ended,
}

/// Whether `one`'s record of itself is said now, as of `now`: it
/// is in reach and measured itself within [`SAID_WITHIN`], never
/// where its time can't be read or is ahead by more than
/// [`AHEAD_MOST`].
pub(super) fn said_now(one: &facts::Machine, now: Timestamp) -> bool {
    let Ok(at) = one.measured_at.parse::<Timestamp>() else {
        return false;
    };
    let ago = now.as_second() - at.as_second();
    one.state == Readiness::Ready && (-AHEAD_MOST..=SAID_WITHIN).contains(&ago)
}

impl<S: Store> Shared<S> {
    /// What keeps `machine` up as of `now`, none where nothing is
    /// there: what this node holds of it and its own record weighed
    /// as a link that would rest is ([`rests::kept`]), [`OLD`]
    /// where that record wasn't said within [`SAID_WITHIN`], and
    /// [`SAYS_KEPT`] where it says the machine is kept, however
    /// long ago: an asking is judged as it is made, so a machine
    /// that says so after a look chose it is left up all the same.
    /// And [`OTHERS`] where it names another machine's node as its
    /// emptier: that node alone says when the machine may go.
    pub(super) fn keeps_up(&self, machine: &str, now: Timestamp) -> Vec<String> {
        let claimed = self.store.claimed_here();
        let one = BTreeSet::from([machine.to_owned()]);
        let seen = self.seen_on(&one, &claimed, now);
        let seen = seen.get(machine).copied().unwrap_or_default();
        let others = self.others();
        let own = others.iter().find(|one| one.name == machine);
        let mut keeps = rests::kept(seen, own, now);
        if !own.is_some_and(|own| said_now(own, now)) {
            keeps.push(OLD.to_owned());
        }
        if own.is_some_and(balance::kept) {
            keeps.push(SAYS_KEPT.to_owned());
        }
        if self.another_empties(own) {
            keeps.push(OTHERS.to_owned());
        }
        keeps
    }

    /// How `machine` is stopped, or why it isn't this node's to
    /// stop. The newest make of it the node's book holds standing
    /// says, where its time isn't up and the node still asks its
    /// provider: at its place, for its asker. Where the book holds
    /// none, what the arming file says of it does, `outside`, by
    /// the one provider the node asks, and only of a machine whose
    /// own record says this node made it: the file's word and the
    /// machine's must meet, though neither alone is believed.
    pub(super) async fn how_to_stop(
        &self,
        machine: &str,
        outside: Option<&Outside>,
    ) -> Result<ToStop, String> {
        let book = self.book.clone();
        let standing = tokio::task::spawn_blocking(move || book.standing())
            .await
            .map_err(|error| error.to_string())
            .and_then(|read| read.map_err(|error| error.to_string()))
            .map_err(|error| format!("its book of makes can't be read: {error}"))?;
        self.empties_it(machine)?;
        let made = (standing.made.into_iter().rev()).find(|made| made.machine == machine);
        if let Some(made) = made {
            if made.until <= Timestamp::now() {
                return Err("its make's time is up, and its provider ends it".to_owned());
            }
            let Some(provider) = still_asked(&self.providers, &made.provider).cloned() else {
                return Err(format!(
                    "it was made by {}, which this node no longer asks",
                    made.provider
                ));
            };
            let asker = made.asker.unwrap_or_else(|| made::UNKNOWN.to_owned());
            return Ok(ToStop {
                provider,
                place: made.place,
                asker,
            });
        }
        let Some(outside) = outside else {
            return Err(
                "its book holds no make of it standing, and the file that arms the node \
                 says no place of it"
                    .to_owned(),
            );
        };
        let [provider] = &*self.providers else {
            return Err(format!(
                "its book holds no make of it standing, and the node asks {} providers, \
                 not the one it would take to know whose it is",
                self.providers.len()
            ));
        };
        let says_made_here = |one: &facts::Machine| {
            one.name == machine && one.made_by.as_deref() == Some(self.machine.as_str())
        };
        if !self.others().iter().any(says_made_here) {
            return Err(
                "its book holds no make of it standing, and the machine doesn't say this \
                 node made it"
                    .to_owned(),
            );
        }
        Ok(ToStop {
            provider: provider.clone(),
            place: outside.place.clone(),
            asker: outside.asker.clone(),
        })
    }

    /// Asks `machine`'s provider to stop it where it is this node's
    /// to stop, `outside` being what the arming file says of one its
    /// book doesn't hold, and nothing is there, judged as the asking
    /// is made. How long its provider's call took is a line of the
    /// node's timings ([`timed::stopped`]).
    pub(super) async fn stop_held_nothing(
        &self,
        machine: &str,
        outside: Option<&Outside>,
    ) -> Ended {
        let how = match self.how_to_stop(machine, outside).await {
            Ok(how) => how,
            Err(why) => return Ended::NotOurs(why),
        };
        let keeps = self.keeps_up(machine, Timestamp::now());
        if !keeps.is_empty() {
            return Ended::Kept(keeps);
        }
        let began = Instant::now();
        let ended = match made::stop(&how.provider, &how.place, &how.asker).await {
            Ok(()) => Ended::Stopped,
            Err(refused) => Ended::Refused(refused),
        };
        let took = (began.elapsed(), Timestamp::now());
        if let Some(line) = timed::stopped(&ended, (machine, &self.machine), took) {
            self.keeps_timed(line).await;
        }
        ended
    }

    /// One asking to stop `machine`, begun by a look: made, its end
    /// told the node's log and kept as a line of the day's file in
    /// `folder`, and laid in `acting` so the next may begin. A
    /// machine stopped is cordoned no longer, where it was.
    pub(super) async fn asks_stop(
        self,
        (machine, outside): (String, Option<Outside>),
        acting: Acting,
        folder: PathBuf,
    ) {
        let ended = (self.stop_left_nothing(&machine, outside.as_ref(), &folder)).await;
        acting.end(&machine, Instant::now());
        if ended == Ended::Stopped {
            starts::stopped_now(&folder, &machine).await;
            self.demand.uncordon(&machine);
        }
        said!("{}", ended.said(&machine));
        let at = Timestamp::now().to_string();
        let kept = tokio::task::spawn_blocking(move || {
            let line = Kept {
                at: at.clone(),
                machine: &self.machine,
                word: ARMED,
                stop: &machine,
                ended: &ended,
            };
            keep_as(&folder, &at, &line)
        })
        .await
        .map_err(|error| error.to_string())
        .and_then(|kept| kept.map_err(|error| error.to_string()));
        match kept {
            Ok(true) => {}
            Ok(false) => said!("how its asking to stop a machine ended isn't kept: {FULL}"),
            Err(error) => said!("how its asking to stop a machine ended isn't kept: {error}"),
        }
    }
}
