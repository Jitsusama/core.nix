//! The machines an armed node's look reads past: those it may
//! never stop, so that one of them standing as the pack's
//! emptiest holds back no stop of another. A node acts on the one
//! machine its watch names ([`super::acts::due_to`]), and its watch
//! names the emptiest its reading says; read plainly, a machine
//! root's file doesn't name, as one made since the file was laid,
//! stops every stop for as long as it is the emptiest.
//!
//! A look passes its own machine ([`Why::Own`]), each machine
//! root's file doesn't name ([`Why::Unarmed`]) and each a placer
//! lists to place runs on and doesn't let go ([`Why::Listed`],
//! [`listed`]), and no other but one that booted lately
//! ([`Why::Booted`]). A machine a placer's count stands on may
//! stand idle between two runs, and its own record doesn't say
//! the count: read plainly it is the emptiest, and was stopped
//! once with the count still on it. One just started is as idle
//! until what it was started for reaches it. Both are words of a
//! machine's own record, so a look is handed the machines as the
//! node believes them ([`super::believes`]): a list only of a
//! placer root's file names, and a boot only of a machine the node
//! itself read stopped. A
//! machine it asked to stop or to empty, and may ask again no
//! sooner than [`super::acts::ASKED_AGAIN_AFTER`], is named still:
//! the watch says a stop only of a machine named for that long
//! together, so one passed meanwhile gave the next no time to be
//! said and began its own count anew, and a cordoned one passed
//! could turn the verdict and lift its cordon. So a machine whose
//! stop is refused again and again holds back those behind it. A
//! look at which root's file isn't taken passes none and reads
//! plainly, so the watch's count of a machine behind an unarmed
//! one begins again there: a stop twenty minutes late, said by the
//! one line that the file wasn't taken.
//!
//! The reading is made past them ([`balance::read_past`]): each is
//! weighed as any machine and is never the one to go. It says which
//! of them stood before the machine it names, and the look's line
//! keeps those with why ([`Passed`], [`super::whys::Said`]), so a
//! day of lines says which machines each stop went past.

use std::collections::BTreeMap;

use serde::Serialize;

use super::NAMED_AT_MOST;
use super::armed::May;
use crate::balance::{self, Reading};
use crate::facts;
use crate::record::Session;

/// Why a look passes a machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Why {
    /// It is the node's own.
    Own,
    /// Root's file doesn't name it.
    Unarmed,
    /// A placer lists it to place runs on and doesn't let it go.
    Listed,
    /// It booted too lately for what it was started for to have
    /// reached it.
    Booted,
}

/// For how many seconds after it booted a machine is passed:
/// twenty minutes. Whatever started it, a node at need or a hand,
/// the work it was started for takes minutes to reach it and a
/// placer as long to list it; its watch's count begins once this
/// ends, so one nothing came to goes some forty-five minutes after
/// its boot.
pub(super) const BOOTED_HOLDS: i64 = 1200;

/// By how many seconds a boot may be said ahead of this node's
/// clock and the machine still be passed for it: two minutes, the
/// drift of two clocks.
const BOOT_AHEAD_MOST: i64 = 120;

/// A machine a look passed to name another, as its kept line says
/// it.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub(super) struct Passed {
    /// The machine.
    machine: String,
    /// Why the node may never let it go.
    why: Why,
}

/// The machines a look passes, each with why, by name.
pub(super) type Passes = BTreeMap<String, Why>;

/// The machines the look of the node on `own` passes among
/// `machines` as of `now`: its own, each the node `may` not stop,
/// and of the rest each a placer lists and doesn't let go and
/// each that booted within [`BOOTED_HOLDS`].
pub(super) fn of(
    own: &str,
    machines: &[facts::Machine],
    may: &May,
    now: jiff::Timestamp,
) -> Passes {
    let names = machines.iter().map(|one| one.name.as_str());
    let unarmed = names.filter(|name| !may.contains_key(*name));
    let mut passes: Passes = unarmed
        .map(|name| (name.to_owned(), Why::Unarmed))
        .collect();
    for name in listed(machines) {
        passes.entry(name.to_owned()).or_insert(Why::Listed);
    }
    let lately = machines.iter().filter(|one| booted_lately(one, now));
    for one in lately {
        passes.entry(one.name.clone()).or_insert(Why::Booted);
    }
    passes.insert(own.to_owned(), Why::Own);
    passes
}

/// Whether `machine` says it booted within [`BOOTED_HOLDS`] of
/// `now`: never where it says no boot, or one at no time that is
/// read or further ahead than two clocks drift.
fn booted_lately(machine: &facts::Machine, now: jiff::Timestamp) -> bool {
    let at = machine.booted.as_ref().map(|booted| booted.at.as_str());
    let at = at.and_then(|at| at.parse::<jiff::Timestamp>().ok());
    let since = at.map(|at| now.as_second().saturating_sub(at.as_second()));
    since.is_some_and(|since| (-BOOT_AHEAD_MOST..=BOOTED_HOLDS).contains(&since))
}

/// Those of `machines` that a placer lists to place runs on and
/// doesn't let go: each that a list names, by whichever machine's
/// record says the list, less the one a list lets go. A list is
/// taken only from a machine a link reaches as the node looks
/// ([`facts::RunsListed::reached`]): a
/// placer that stops is said no longer within minutes
/// ([`facts::RunsListed`]), and that word reaches this node only
/// over a link, so the list of a machine out of reach or stopped
/// keeps none and lets none go, and a list holds no machine up
/// past its placer's machine. A list lets one go only where it is
/// the one list said: where two machines say a list each, no one
/// placer speaks for the count, so what either names is kept.
fn listed(machines: &[facts::Machine]) -> Vec<&str> {
    let lists: Vec<&facts::RunsListed> = facts::RunsListed::reached(machines).collect();
    let lets_go = match lists.as_slice() {
        [one] => one.lets_go.as_deref(),
        _ => None,
    };
    let names = machines.iter().map(|one| one.name.as_str());
    let kept = |name: &&str| {
        lists
            .iter()
            .any(|list| list.machines.iter().any(|one| one == name))
    };
    names
        .filter(kept)
        .filter(|name| Some(*name) != lets_go)
        .collect()
}

/// The realm's balance read of `machines` and `sessions` as of
/// `now` past each of `past`, with what a look's line says of
/// those it passed ([`said`]).
pub(super) fn read(
    machines: &[facts::Machine],
    sessions: &[Session],
    now: jiff::Timestamp,
    past: &Passes,
) -> (Reading, Vec<Passed>, usize) {
    let names: Vec<String> = past.keys().cloned().collect();
    let reading = balance::read_past(machines, sessions, now, &names);
    let (passed, more) = said(past, &reading);
    (reading, passed, more)
}

/// Those of `past` that `reading`, made past them, says stood
/// before the machine it names, each with why, in its order:
/// [`NAMED_AT_MOST`] at the most, and how many more there were.
pub(super) fn said(past: &Passes, reading: &Reading) -> (Vec<Passed>, usize) {
    let before = reading.pack.as_deref().map_or(&[][..], |pack| &pack.passed);
    let passed = |machine: &String| {
        let why = past.get(machine).copied()?;
        let machine = machine.clone();
        Some(Passed { machine, why })
    };
    let mut passed: Vec<Passed> = before.iter().filter_map(passed).collect();
    let more = passed.len().saturating_sub(NAMED_AT_MOST);
    passed.truncate(NAMED_AT_MOST);
    (passed, more)
}
