//! What a lender was handed, held: how long it stands with a link to
//! the machine that handed it and with none, how it is weighed at a
//! look, and its ending in its turn among the hands, said once.

use std::path::Path;
use std::time::{Duration, Instant};

use crate::lend::Hands;

use super::answering::spelt;
use super::past::Past;
use super::spend::usd;
use super::written::handed_written;
use super::{Lender, Source, kept};

/// How long a lend handed here stands after it was last handed, while a
/// link reaches the machine that handed it: past two of the lender's
/// [`crate::link::hands::EVERY`] and then some, so one a wedged lender
/// can no longer take back still ends.
pub const HANDED_LASTS: Duration = Duration::from_secs(25 * 60);

/// How long a lend handed here stands after it was last handed, while no
/// link reaches the machine that handed it, which can then neither hand
/// it again nor take it back: a day, held meanwhile by its own day's
/// count and cap, so a machine goes on working while its lender is out
/// of reach, and a budget cut there bites once a link is back or the
/// day ends.
pub const HANDED_APART_MOST: Duration = Duration::from_secs(24 * 60 * 60);

/// What a lender was handed last, and how it has stood since.
pub(super) struct Held {
    /// What it was handed.
    hands: Hands,
    /// When this lender came to hold it: as it was handed, or as this
    /// lender was made holding what the one before it kept.
    pub(super) at: Instant,
    /// How long before that it was handed: nothing, but for one kept
    /// through its node's start.
    before: Duration,
    /// When it was handed by the clock, in whole seconds since the
    /// epoch, which goes on while the machine sleeps.
    handed: i64,
    /// When no link was last seen to reach the machine that handed it,
    /// if one ever wasn't.
    apart: Option<Instant>,
    /// Whether it has ended for good, as only being handed again
    /// undoes: at its time while a link reached the machine that handed
    /// it, or a day after it was handed.
    ended: bool,
    /// The lends made of it past the time it stands with a link.
    pub(super) past: Past,
}

impl Held {
    /// `hands`, handed `before` ago by a clock that reads `clock` now.
    pub(super) fn of(hands: Hands, before: Duration, clock: i64) -> Self {
        Self {
            hands,
            at: Instant::now(),
            before,
            handed: clock.saturating_sub(i64::try_from(before.as_secs()).unwrap_or(i64::MAX)),
            apart: None,
            ended: false,
            past: Past::default(),
        }
    }

    /// How long ago it was handed, at `now`.
    pub(super) fn ago(&self, now: Instant) -> Duration {
        now.saturating_duration_since(self.at)
            .saturating_add(self.before)
    }

    /// How long ago it was handed at `now`, as its day is weighed: the
    /// longer of that and of what a clock reading `clock` says, so
    /// neither a machine asleep, which only the clock counts, nor a
    /// clock set back carries it past [`HANDED_APART_MOST`].
    fn day_ago(&self, now: Instant, clock: i64) -> Duration {
        let by_clock = u64::try_from(clock.saturating_sub(self.handed)).unwrap_or(0);
        self.ago(now).max(Duration::from_secs(by_clock))
    }

    /// How it stands at `now`, where it stands `lasts` with a link, for
    /// a lender `told` how the machine that handed it is seen, which no
    /// link reaches where `apart`: seen apart, that is noted. It ends
    /// nothing itself ([`Lender::stands_in_turn`]).
    fn weighed(&mut self, now: Instant, lasts: Duration, (told, apart): (bool, bool)) -> Weighed {
        if self.ended {
            return Weighed::Over;
        }
        if apart {
            self.apart = Some(now);
        }
        let ago = self.ago(now);
        let stood = self
            .apart
            .filter(|apart| *apart > self.at)
            .map_or(ago, |apart| now.saturating_duration_since(apart));
        let day_ago = self.day_ago(now, clock());
        let within_day = day_ago < HANDED_APART_MOST;
        if within_day && (apart || stood < lasts) {
            return Weighed::Stands;
        }
        if !told {
            return Weighed::Over;
        }
        let a_day_apart = !within_day && apart;
        Weighed::Ends {
            ago: if a_day_apart { day_ago } else { ago },
            past: a_day_apart.then_some((self.past.lends, self.past.charged)),
        }
    }
}

/// How what a lender was handed stands at one look ([`Held::weighed`]).
enum Weighed {
    /// It stands.
    Stands,
    /// It ended before, or its lender can't tell that it has.
    Over,
    /// It is past its time, and ends at this look.
    Ends {
        /// How long ago it was handed.
        ago: Duration,
        /// How many lends were made of it past the time it stands with
        /// a link and what they were charged, where it ends a day on
        /// with no link.
        past: Option<(u64, u64)>,
    },
}

/// What finds a lend past its time ([`Lender::stands_in_turn`]).
#[derive(Clone, Copy)]
pub(super) enum Finds {
    /// A look at what is held, as a lend asked makes.
    ALook,
    /// A hand being taken that is a lend, which stands in its place.
    ALend,
    /// A hand being taken that is none, a take-back or what is no
    /// lend: word of it, which leaves the machine holding none.
    NoHand,
}

/// What the lender before this one kept through its node's start, held
/// again by the one a node makes as it starts, where it is still a lend
/// this machine may take, upstream within `runtime`: as old as it was,
/// and as one not yet seen apart from the machine that handed it. One
/// that is no such lend is removed, as one that fails any other check
/// is ([`kept::Keeps::kept`]).
pub(super) fn held_again(kept: &kept::Keeps, runtime: Option<&Path>) -> Option<Held> {
    let clock = clock();
    let (hands, ago) = kept.kept(clock)?;
    if hands.is_taken_back() || handed_written(&hands, runtime).is_err() {
        kept.removed("it is no lend");
        return None;
    }
    said!(
        "mycelium: this machine holds again what it was handed {} ago, kept through its \
         node's start in {}",
        spelt(ago),
        kept.file().display()
    );
    Some(Held::of(hands, ago, clock))
}

/// The clock now, in whole seconds since the epoch.
pub(super) fn clock() -> i64 {
    jiff::Timestamp::now().as_second()
}

impl Lender {
    /// Keeps `held` through its node's start in place of what was kept,
    /// or nothing where it holds nothing; why it isn't kept, where it
    /// should be and can't.
    pub(super) fn keep(&self, held: Option<&Held>) -> Option<String> {
        let kept = self.kept.as_ref()?;
        let Some(held) = held else {
            kept.forget();
            return None;
        };
        kept.keep(&held.hands, held.handed).err()
    }

    /// What it was handed last, while that stands: none once it is taken
    /// back or its time has passed, as [`Self::held_at`] weighs it.
    pub(super) fn held(&self) -> Option<Hands> {
        self.held_at(Instant::now())
    }

    /// What it was handed last, as it stands at `now`. While a link
    /// reaches the machine that handed it, it stands [`Self::lasts`]:
    /// from when it was handed, or from when no link was last seen to
    /// reach that machine, if later, so an answer under way as a link
    /// comes back isn't ended before that machine's word, sent as the
    /// link comes up, arrives. While no link reaches it, it stands on,
    /// until [`HANDED_APART_MOST`] after it was handed whichever way.
    ///
    /// Once it is seen not to stand it has ended for good, and a link
    /// that falls after doesn't bring it back: only being handed again
    /// does. So a lender that stopped handing with its link up, as one
    /// whose lend file was taken away does, isn't lent from again when
    /// that link blinks. A lender not yet told how that machine is seen
    /// ([`Self::sees`]) ends nothing for good, since it can't tell a
    /// link from none. What has ended for good is kept through its
    /// node's start no more, so no node started after holds it again.
    ///
    /// The look that finds it past its time ends it in its turn among
    /// the hands ([`Self::stands_in_turn`]), where the log says so: at
    /// that look, which may come long after the time itself.
    pub(super) fn held_at(&self, now: Instant) -> Option<Hands> {
        let Source::Handed(held) = &self.source else {
            return None;
        };
        let (told, apart) = (self.from.get().is_some(), !self.reached());
        {
            let mut held = held
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let held = held.as_mut()?;
            match held.weighed(now, self.lasts, (told, apart)) {
                Weighed::Stands => return Some(held.hands.clone()),
                Weighed::Over => return None,
                Weighed::Ends { .. } => {}
            }
        }
        let _in_turn = self
            .hearing
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        self.stands_in_turn(now, Finds::ALook)
    }

    /// What it was handed last, as [`Self::held_at`] weighs it at `now`,
    /// asked in its turn: by a hand being taken or by a look that found
    /// it past its time, either holding [`Self::hearing`]. Where it is
    /// past its time it is ended here, for good, and the log says so
    /// before the turn is over, so the flag and the line move with the
    /// change and no hand is taken between them. It is weighed afresh,
    /// since a hand taken while a look waited its turn stands.
    ///
    /// One that ended with a link reaching the machine that handed it,
    /// which sent no word, is said once: by a look as lapsed with no
    /// word since, and by the hand that `finds` it as past its time as
    /// that hand, the next word, comes. A hand says no more of the time
    /// before it than that, since a lend a link came back to stood, and
    /// was lent of, until the hand found it. One that ended a
    /// day on with no link says what was lent of it past its time.
    /// Either leaves the log's last word that it holds none, so a
    /// take-back after adds no line.
    pub(super) fn stands_in_turn(&self, now: Instant, finds: Finds) -> Option<Hands> {
        let Source::Handed(held) = &self.source else {
            return None;
        };
        let (told, apart) = (self.from.get().is_some(), !self.reached());
        let (ago, past) = {
            let mut held = held
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let held = held.as_mut()?;
            match held.weighed(now, self.lasts, (told, apart)) {
                Weighed::Stands => return Some(held.hands.clone()),
                Weighed::Over => return None,
                Weighed::Ends { ago, past } => {
                    held.ended = true;
                    if let Some(kept) = &self.kept {
                        kept.forget();
                    }
                    (ago, past)
                }
            }
        };
        let from = self.from();
        let told_none = self
            .told_none
            .swap(true, std::sync::atomic::Ordering::Relaxed);
        match (past, finds) {
            (Some((lends, charged)), _) => said!(
                "mycelium: what {from} handed this machine {} ago has ended, a day on with \
                 no link reaching {from}: it lent {lends} past when that stands with a link, \
                 charged ${} by now",
                spelt(ago),
                usd(charged)
            ),
            // It ended with a link reaching the machine that handed it,
            // which sent no word: said, or the log's last word of it
            // stays that a lend was handed.
            (None, _) if told_none => {}
            (None, Finds::ALook) => said!(
                "mycelium: what {from} handed this machine {} ago has lapsed, with no word \
                 of it from {from} since, so it holds none and borrows each from {from}",
                spelt(ago)
            ),
            // A hand that is a lend takes its place in the same turn,
            // and a node takes its hands and its looks on one thread,
            // with no wait between this end and that lend being held:
            // so no look finds the machine holding none, and the line
            // says none. The turn alone wouldn't keep a look made on
            // another thread out of that gap, which weighs what is
            // held before it waits for the turn.
            (None, Finds::ALend) => said!(
                "mycelium: what {from} handed this machine {} ago is past its time as \
                 {from}'s next word comes",
                spelt(ago)
            ),
            (None, Finds::NoHand) => said!(
                "mycelium: what {from} handed this machine {} ago is past its time as \
                 {from}'s next word comes, so it holds none and borrows each from {from}",
                spelt(ago)
            ),
        }
        None
    }

    /// When what it holds was last handed it, if it holds anything, so a
    /// test can weigh when it ends without waiting for it to.
    #[cfg(test)]
    pub(super) fn handed_at(&self) -> Option<Instant> {
        let Source::Handed(held) = &self.source else {
            return None;
        };
        held.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_ref()
            .map(|held| held.at)
    }

    /// Has the clock say what it holds was handed `seconds` earlier, as
    /// it would had the machine slept that long since, so a test can
    /// weigh its day by the clock without the clock being set.
    #[cfg(test)]
    pub(super) fn handed_earlier_by_clock(&self, seconds: i64) {
        let Source::Handed(held) = &self.source else {
            return;
        };
        if let Some(held) = held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_mut()
        {
            held.handed -= seconds;
        }
    }
}
