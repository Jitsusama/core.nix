//! What this node's worker socket counts as a difference between a
//! worker's session and one on a machine made for the person
//! ([`crate::unlike`]): each such refusal counted in the file of the
//! node's realm, which kind a machine named and refused is, and the
//! ask a session's harness says one of its own refusals by
//! ([`Saying`]), held to a bound for each hold ([`Says`]). And what
//! the node says, as it answers what the realm's machines are, of the
//! counts of those that have left ([`Shared::machines_and_left`]).

use std::collections::BTreeMap;

use serde::Deserialize;

use super::super::Shared;
use super::asks::{Reply, Said};
use super::sprout::Asks;
use crate::store::Store;
use crate::unlike::{BAR, Kind};

/// How many times a UTC day one hold's sessions have a kind counted
/// by saying it: one under the bar, so a kind passes its bar only
/// where more than one hold met it, and a harness that says one over
/// and over starts no need by itself. Past it a saying is dropped
/// and answered so.
pub(super) const SAID_MOST: u64 = BAR - 1;

/// How much of a name that is no kind's a refusal says back.
const NAME_SHOWN: usize = 64;

/// A refusal a session's own harness made because its machine is a
/// worker's, said by its kind's name and nothing else: a key beside
/// it reads as no ask, so no word a session wrote rides a count.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Saying {
    /// The kind's name, one of those [`Kind::said`] takes.
    kind: String,
}

/// How often each hold has said each kind on the UTC day it last
/// said one, kept in this node's memory alone: a node that starts
/// again counts each hold from nothing, which lets a hold be counted
/// [`SAID_MOST`] times more that day and no more.
pub(super) struct Says {
    /// What says the second it is: the machine's clock, but where a
    /// case gives its own, so none is judged by the day it runs on.
    clock: fn() -> i64,
    day: i64,
    said: BTreeMap<(String, Kind), u64>,
}

impl Default for Says {
    fn default() -> Self {
        Self {
            clock: || jiff::Timestamp::now().as_second(),
            day: 0,
            said: BTreeMap::new(),
        }
    }
}

impl Says {
    /// Whether `hold`'s saying of `kind` now, by this count's clock,
    /// is one it takes ([`Self::takes`]).
    pub(super) fn takes_now(&mut self, hold: &str, kind: Kind) -> bool {
        let now = (self.clock)();
        self.takes(hold, kind, now)
    }

    /// Whether `hold`'s saying of `kind` at `now`, in seconds, is one
    /// of its first [`SAID_MOST`] of the UTC day, noting it where it
    /// is. A day that began since the last drops every count before.
    fn takes(&mut self, hold: &str, kind: Kind, now: i64) -> bool {
        let day = now.div_euclid(86_400);
        if day != self.day {
            (self.day, self.said) = (day, BTreeMap::new());
        }
        let said = self.said.entry((hold.to_owned(), kind)).or_default();
        let takes = *said < SAID_MOST;
        *said += u64::from(takes);
        takes
    }

    /// Has this count read `clock` for the second it is, in place of
    /// the machine's own: a case names its day by it.
    #[cfg(test)]
    pub(super) fn told_by(&mut self, clock: fn() -> i64) {
        self.clock = clock;
    }
}

/// The answer to `saying`, of a session in `hold` present as `by`:
/// counted as any refusal of its kind where `takes` says its hold is
/// within its bound, dropped and said so past it.
///
/// # Errors
///
/// Where it names no kind a session's harness refuses, in words that
/// name those it may.
pub(super) fn said<S: Store>(
    shared: &Shared<S>,
    saying: &Saying,
    by: Option<&str>,
    takes: impl FnOnce(Kind) -> bool,
) -> Reply {
    let Some(kind) = Kind::said(&saying.kind) else {
        let shown: String = saying.kind.chars().take(NAME_SHOWN).collect();
        let named = Kind::ALL.map(Kind::name);
        let harness: Vec<&str> = (named.into_iter())
            .filter(|name| Kind::said(name).is_some())
            .collect();
        return Err(format!(
            "{shown:?} is no refusal a session's harness makes, and every other is counted \
             where this node makes it: say one of {}",
            harness.join(", ")
        ));
    };
    let name = kind.name();
    if !takes(kind) {
        return Ok(Said::Uncounted {
            kind: name,
            most: SAID_MOST,
        });
    }
    counted(shared, kind, by);
    Ok(Said::Counted { kind: name })
}

/// Counts a refusal of `kind`, made because its asker is a worker's
/// session, `by` where the refusal knows its name, as one a session on
/// a machine made for the person wouldn't meet: in the file of this
/// node's realm in its own folder, where it says one.
pub(super) fn counted<S: Store>(shared: &Shared<S>, kind: Kind, by: Option<&str>) {
    if let Ok(keeps) = &*shared.keeps {
        let kept = crate::unlike::kept_in(&keeps.state, &shared.realm);
        crate::unlike::count_in(&kept, kind, by);
    }
}

impl<S: Store> Shared<S> {
    /// Every machine of the realm as the node lists them
    /// ([`Shared::machines`]), this one's count saying too what each
    /// machine that has left last counted
    /// ([`crate::unlike::Unlike::says_left`]): each record the store
    /// keeps that the list holds no more, by when it said it leaves
    /// or, where it said no leaving, when it was last measured. A
    /// made machine that left took its day's refusals out of every
    /// answer with it. Said as the node answers and nowhere else, so
    /// no link carries it, and only where this machine counts.
    pub(in crate::node) fn machines_and_left(&self) -> Vec<crate::facts::Machine> {
        let mut all = self.machines();
        let gone: Vec<_> = (self.store.machines().into_iter())
            .filter(|one| all.iter().all(|listed| listed.name != one.name))
            .filter_map(|one| {
                let said = one.declared.as_ref().and_then(|said| said.leaves_at);
                let at = said.or_else(|| one.measured_at.parse().ok())?;
                Some((one.name, at.as_second(), *one.unlike?))
            })
            .collect();
        let now = jiff::Timestamp::now().as_second();
        if let Some(own) = all.first_mut().and_then(|here| here.unlike.as_mut()) {
            own.says_left(gone, now);
        }
        all
    }
}

impl From<Asks> for Kind {
    /// The difference a machine named for `asks` and refused is: a
    /// session on a machine made for the person names any machine.
    fn from(asks: Asks) -> Self {
        match asks {
            Asks::Sprout => Self::SproutThere,
            Asks::Run => Self::RunThere,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Midnight as 16 December 2026 began, in seconds.
    const MIDNIGHT: i64 = 1_797_379_200;

    // The bound is each hold's, each kind's and each UTC day's: one
    // kept for a machine, or for good, would have a busy machine or
    // an old hold count nothing it is refused.
    #[test]
    fn a_hold_is_taken_twice_a_day_for_a_kind_and_anew_the_day_after() {
        let mut says = Says::default();
        let mut takes = |hold: &str, kind, after| says.takes(hold, kind, MIDNIGHT + after);
        let first: Vec<bool> = (0..3).map(|n| takes("5e55", Kind::Steer, n)).collect();
        assert_eq!(first, [true, true, false], "twice, and no third");
        assert!(takes("5e55", Kind::RunThere, 3), "another kind is its own");
        assert!(takes("7e7e", Kind::Steer, 4), "another hold is its own");
        assert!(!takes("5e55", Kind::Steer, 86_399), "to the day's end");
        assert!(takes("5e55", Kind::Steer, 86_400), "and anew the day after");
    }
}
