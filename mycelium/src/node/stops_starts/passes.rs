//! The machines an armed node's look reads past: those it may
//! never stop, so that one of them standing as the pack's
//! emptiest holds back no stop of another. A node acts on the one
//! machine its watch names ([`super::acts::due_to`]), and its watch
//! names the emptiest its reading says; read plainly, a machine
//! root's file doesn't name, as one made since the file was laid,
//! stops every stop for as long as it is the emptiest.
//!
//! A look passes its own machine ([`Why::Own`]) and each machine
//! root's file doesn't name ([`Why::Unarmed`]), and no other. A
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
/// twenty minutes.
pub(super) const BOOTED_HOLDS: i64 = 1200;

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
/// `machines`: its own, and each the node `may` not stop.
pub(super) fn of(
    own: &str,
    machines: &[facts::Machine],
    may: &May,
    now: jiff::Timestamp,
) -> Passes {
    let _ = (now, BOOTED_HOLDS);
    let names = machines.iter().map(|one| one.name.as_str());
    let unarmed = names.filter(|name| !may.contains_key(*name));
    let mut passes: Passes = unarmed
        .map(|name| (name.to_owned(), Why::Unarmed))
        .collect();
    passes.insert(own.to_owned(), Why::Own);
    passes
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
