//! How far apart the runs of an act are held, where its machine
//! declares that (`apart_s`). An act may end what every cell of its
//! machine leans on, as one that ends a watcher of files so the
//! system starts it anew does: twenty cells that meet it deaf must
//! not end it twenty times one after another. [`super::Going`] holds
//! a machine to one act of a name at a time; this holds the next of
//! that name off until the seconds its machine declares have passed
//! since the last ended.
//!
//! It is counted from the end of the last run of the act this node
//! began, however that run ended, one whose program never started
//! among them. A node keeps nothing of this on disk, so one started
//! again counts each act as ended at its own start: it can't know how
//! lately the node before it ran one. Nothing is queued: an ask
//! inside the seconds is refused, in words that say the second to
//! ask it again at, and an ask at that second runs. Every cell
//! refused in one wait is told the same second, and the run they
//! were refused for may have mended what each met, so a refusal
//! counted from a run says to look again first and to ask only where
//! the fault still stands: told the second alone, one of them would
//! run the act again each time the seconds were up.
//!
//! What it doesn't hold: a run ends, for this, when the node's own
//! command for it ended or its asker let go, and what that command
//! started as another account runs on unwaited for; a run still going
//! when its node stopped is unknown to the node after it; and each
//! realm's node on a machine keeps its own, so two of them hold an
//! act apart each for what it began.
//!
//! All of it is whole seconds of the machine's clock, each time kept
//! being the first whole second not before it, so the second a
//! refusal says is never sooner than the seconds declared. A clock
//! set back would hold an act for as long as it was set back by, so
//! a time kept that the clock hasn't reached is taken as the clock's
//! own: no act is held longer than its seconds from any ask.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use jiff::Timestamp;
use serde::{Deserialize, Deserializer};

/// The seconds an act's row declares its runs are held apart
/// (`apart_s`), where it says the key: a whole number from one to
/// the most 32 bits hold. A row that leaves the key out names none,
/// which serde's `default` gives without asking this.
///
/// # Errors
///
/// When what the key holds is anything else: nothing, none, a
/// number with a part, one below one, words. Its row is then no act
/// ([`super::declared`]), as one whose `runs` are in no shape is,
/// and never an act held by nothing.
pub(super) fn declared<'de, D: Deserializer<'de>>(said: D) -> Result<Option<NonZeroU32>, D::Error> {
    NonZeroU32::deserialize(said).map(Some)
}

/// What a row's `apart_s` holds where that is no whole number of
/// seconds from one to the most 32 bits hold, cut ([`cut`]), for the
/// line the node's log keeps of a row left unread for it and for
/// what its asker is told: whoever declared it reads the cause on
/// that machine, not only an act that is missing. None where the row
/// leaves the key out or holds such a number.
pub(super) fn unread(row: &serde_json::Value) -> Option<String> {
    let held = row.get("apart_s")?;
    if NonZeroU32::deserialize(held).is_ok() {
        return None;
    }
    Some(cut(held.to_string()))
}

/// `said`, what a row held where it isn't read for that, in at most
/// [`HELD_MOST`] letters, three dots after them where it held more:
/// no row fills a line of the log or a refusal.
pub(super) fn cut(said: String) -> String {
    if said.chars().count() > HELD_MOST {
        let opening: String = said.chars().take(HELD_MOST).collect();
        format!("{opening}...")
    } else {
        said
    }
}

/// The most letters said of what a row held that left it unread.
const HELD_MOST: usize = 64;

/// The first whole second of the clock not before `at`.
fn whole(at: Timestamp) -> i64 {
    let second = at.as_second();
    if at.as_nanosecond() > i128::from(second) * 1_000_000_000 {
        second.saturating_add(1)
    } else {
        second
    }
}

/// The whole `second` of the clock as a refusal says it at `now`: its
/// time of day with its Z, and its day too where that is not the day
/// `now` is in, so a second past midnight isn't read as one gone by,
/// and its year where that is not `now`'s, since an act may be held
/// apart for longer than a year.
pub(super) fn said(second: i64, now: Timestamp) -> String {
    let Ok(at) = Timestamp::from_second(second) else {
        return format!("second {second} of its clock");
    };
    let same = |form: &str| at.strftime(form).to_string() == now.strftime(form).to_string();
    if same("%Y-%m-%d") {
        at.strftime("%H:%M:%SZ").to_string()
    } else if same("%Y") {
        at.strftime("%H:%M:%SZ on %-d %b").to_string()
    } else {
        at.strftime("%H:%M:%SZ on %-d %b %Y").to_string()
    }
}

/// When this node started and when each act it began last ended, in
/// whole seconds of the machine's clock: what an act held apart is
/// counted from.
#[derive(Debug)]
pub(super) struct Ends {
    /// When the node started: what an act it has run none of counts
    /// from.
    started: i64,
    /// When the last run of each act this node began ended, by name.
    ended: BTreeMap<String, i64>,
}

impl Default for Ends {
    /// A node's own, made as the node starts.
    fn default() -> Self {
        Self::since(Timestamp::now())
    }
}

impl Ends {
    /// Those of a node started at `started`, which has run no act.
    pub(super) fn since(started: Timestamp) -> Self {
        Self {
            started: whole(started),
            ended: BTreeMap::new(),
        }
    }

    /// Keeps that a run of the act `name` ended at `at`.
    pub(super) fn ended(&mut self, name: &str, at: Timestamp) {
        self.ended.insert(name.to_owned(), whole(at));
    }

    /// What refuses the act `name` on `machine` at `now`, where its
    /// runs are held `apart` seconds apart and fewer have passed
    /// since its last ended, or since this node started where it has
    /// run none: the act's name, the seconds, which of the two it
    /// counts from and when that was, then the second to ask it
    /// again at and the ask that works ([`super::asked_as`]); one
    /// counted from a run says first that the run may have mended
    /// what the ask was for. None once the seconds have passed, the
    /// second said among them.
    pub(super) fn refuses(
        &mut self,
        machine: &str,
        name: &str,
        apart: NonZeroU32,
        now: Timestamp,
    ) -> Option<String> {
        let reached = whole(now);
        let (last, counted, then) = if let Some(ended) = self.ended.get_mut(name) {
            *ended = (*ended).min(reached);
            (
                *ended,
                format!("which was at {}", said(*ended, now)),
                "and that run may have mended what this ask was for, so look again first \
                 and, where it still stands, ask it again at",
            )
        } else {
            self.started = self.started.min(reached);
            let started = said(self.started, now);
            (
                self.started,
                format!(
                    "and its node, which has run none since it started at {started}, \
                     counts from that start"
                ),
                "so ask it again at",
            )
        };
        let again = last.saturating_add(i64::from(apart.get()));
        if now.as_second() >= again {
            return None;
        }
        Some(format!(
            "{machine} runs {name} no sooner than {apart} s after its last run there \
             ended, {counted}: nothing is queued, {then} {}, {}",
            said(again, now),
            super::asked_as(name, machine)
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The instant `written` says, as `2026-12-12T14:00:00Z`.
    fn at(written: &str) -> Timestamp {
        written.parse().expect("a time")
    }

    /// Ten minutes, as an act's row declares them.
    fn ten_minutes() -> NonZeroU32 {
        NonZeroU32::new(600).expect("above none")
    }

    #[test]
    fn an_act_its_node_has_run_none_of_counts_from_the_nodes_start() {
        let mut ends = Ends::since(at("2026-12-12T14:00:00Z"));
        assert_eq!(
            ends.refuses(
                "kestrel",
                "wake-watcher",
                ten_minutes(),
                at("2026-12-12T14:03:20Z")
            ),
            Some(
                "kestrel runs wake-watcher no sooner than 600 s after its last run there \
                 ended, and its node, which has run none since it started at 14:00:00Z, \
                 counts from that start: nothing is queued, so ask it again at 14:10:00Z, \
                 as `mycelium act wake-watcher --on kestrel`"
                    .to_owned()
            ),
            "inside its seconds of the node's start it is refused, saying its name, the \
             seconds, that it counts from the start and when that was, the second to \
             ask again at and the ask that works"
        );
        assert!(
            ends.refuses(
                "kestrel",
                "wake-watcher",
                ten_minutes(),
                at("2026-12-12T14:09:59.999Z")
            )
            .is_some(),
            "it is refused still a moment short of the second said"
        );
        assert_eq!(
            ends.refuses(
                "kestrel",
                "wake-watcher",
                ten_minutes(),
                at("2026-12-12T14:10:00Z")
            ),
            None,
            "and at the second said it runs"
        );
    }

    #[test]
    fn an_act_counts_from_the_end_of_its_last_run_and_runs_at_the_second_it_said() {
        let mut ends = Ends::since(at("2026-12-12T14:00:00Z"));
        ends.ended("wake-watcher", at("2026-12-12T15:00:07.25Z"));
        assert_eq!(
            ends.refuses(
                "kestrel",
                "wake-watcher",
                ten_minutes(),
                at("2026-12-12T15:00:30Z")
            ),
            Some(
                "kestrel runs wake-watcher no sooner than 600 s after its last run there \
                 ended, which was at 15:00:08Z: nothing is queued, and that run may have \
                 mended what this ask was for, so look again first and, where it still \
                 stands, ask it again at 15:10:08Z, as `mycelium act wake-watcher --on \
                 kestrel`"
                    .to_owned()
            ),
            "inside its seconds of its last run's end it is refused, the end said as \
             the first whole second not before it, so the second to ask again at is \
             never sooner than the seconds declared, and told to look again first, \
             since that run may have mended what it met"
        );
        assert!(
            ends.refuses(
                "kestrel",
                "wake-watcher",
                ten_minutes(),
                at("2026-12-12T15:10:07.999Z")
            )
            .is_some(),
            "it is refused still a moment short of the second said"
        );
        assert_eq!(
            ends.refuses(
                "kestrel",
                "wake-watcher",
                ten_minutes(),
                at("2026-12-12T15:10:08Z")
            ),
            None,
            "and an ask at the second said runs"
        );
        assert_eq!(
            ends.refuses(
                "kestrel",
                "mend-clock",
                ten_minutes(),
                at("2026-12-12T15:00:30Z")
            ),
            None,
            "the end of one act holds no other: one the node has run none of counts \
             from the node's start, an hour gone"
        );
    }

    #[test]
    fn a_second_in_another_day_than_the_asks_is_said_with_its_day() {
        let mut ends = Ends::since(at("2026-12-12T14:00:00Z"));
        let hour = NonZeroU32::new(3600).expect("above none");
        ends.ended("wake-watcher", at("2026-12-12T23:59:30Z"));
        assert_eq!(
            ends.refuses("kestrel", "wake-watcher", hour, at("2026-12-12T23:59:40Z")),
            Some(
                "kestrel runs wake-watcher no sooner than 3600 s after its last run there \
                 ended, which was at 23:59:30Z: nothing is queued, and that run may have \
                 mended what this ask was for, so look again first and, where it still \
                 stands, ask it again at 00:59:30Z on 13 Dec, as `mycelium act \
                 wake-watcher --on kestrel`"
                    .to_owned()
            ),
            "a second to ask again at that falls past midnight says its day, so it \
             isn't read as a time of the day the ask was made in"
        );
        assert_eq!(
            ends.refuses("kestrel", "wake-watcher", hour, at("2026-12-13T00:10:00Z")),
            Some(
                "kestrel runs wake-watcher no sooner than 3600 s after its last run there \
                 ended, which was at 23:59:30Z on 12 Dec: nothing is queued, and that run \
                 may have mended what this ask was for, so look again first and, where it \
                 still stands, ask it again at 00:59:30Z, as `mycelium act wake-watcher \
                 --on kestrel`"
                    .to_owned()
            ),
            "and an end in the day before the ask's says its day likewise"
        );
    }

    #[test]
    fn a_second_in_another_year_than_the_asks_is_said_with_its_day_and_year() {
        let mut ends = Ends::since(at("2026-12-12T14:00:00Z"));
        let hour = NonZeroU32::new(3600).expect("above none");
        ends.ended("wake-watcher", at("2026-12-31T23:59:30Z"));
        assert_eq!(
            ends.refuses("kestrel", "wake-watcher", hour, at("2026-12-31T23:59:40Z")),
            Some(
                "kestrel runs wake-watcher no sooner than 3600 s after its last run there \
                 ended, which was at 23:59:30Z: nothing is queued, and that run may have \
                 mended what this ask was for, so look again first and, where it still \
                 stands, ask it again at 00:59:30Z on 1 Jan 2027, as `mycelium act \
                 wake-watcher --on kestrel`"
                    .to_owned()
            ),
            "a second to ask again at that falls in another year says its day, in one \
             digit where it has one, and its year, so it isn't read as a day of the \
             ask's own year"
        );
    }

    #[test]
    fn a_clock_set_back_holds_an_act_no_longer_than_its_seconds_from_the_ask_that_met_it() {
        let mut ends = Ends::since(at("2026-12-12T14:00:00Z"));
        ends.ended("wake-watcher", at("2026-12-12T15:00:00Z"));
        assert_eq!(
            ends.refuses(
                "kestrel",
                "wake-watcher",
                ten_minutes(),
                at("2026-12-12T09:00:00.5Z")
            ),
            Some(
                "kestrel runs wake-watcher no sooner than 600 s after its last run there \
                 ended, which was at 09:00:01Z: nothing is queued, and that run may have \
                 mended what this ask was for, so look again first and, where it still \
                 stands, ask it again at 09:10:01Z, as `mycelium act wake-watcher --on \
                 kestrel`"
                    .to_owned()
            ),
            "an end the clock hasn't reached, as after the clock was set back six \
             hours, is taken as the clock's own, so the act is held ten minutes from \
             this ask and not six hours"
        );
        assert!(
            ends.refuses(
                "kestrel",
                "wake-watcher",
                ten_minutes(),
                at("2026-12-12T09:05:00Z")
            )
            .is_some_and(|why| why.contains("ask it again at 09:10:01Z")),
            "a later ask inside those ten minutes is told the same second, not one ten \
             minutes on from itself"
        );
        assert_eq!(
            ends.refuses(
                "kestrel",
                "wake-watcher",
                ten_minutes(),
                at("2026-12-12T09:10:01Z")
            ),
            None,
            "and at that second it runs"
        );
        let mut started = Ends::since(at("2026-12-12T14:00:00Z"));
        let early = at("2026-12-12T09:00:00Z");
        let told = "since it started at 09:00:00Z, counts from that start: nothing is queued, \
                    so ask it again at 09:10:00Z";
        assert!(
            started
                .refuses("kestrel", "wake-watcher", ten_minutes(), early)
                .is_some_and(|why| why.contains(told)),
            "a node's start the clock hasn't reached is taken as the clock's own too"
        );
    }
}
