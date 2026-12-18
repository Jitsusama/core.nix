//! A pass ahead: the parts of a session's scratch sent to a machine
//! before any carry of the session is ordered, so the carry itself
//! brings only what changed since.
//!
//! No done file stands then, and no carry's mark. What stands in
//! their place is the session's ahead file, which its harness writes
//! in its machine's handover as it packs a pass and which names that
//! pass's parts as a done file names a carry's, and the mark that
//! binds the ahead file as it stands to one machine, which lies in
//! the handover as a carry's mark does. Both ends read them as they read a
//! done file and a carry's mark ([`super::done::said_in`],
//! [`super::going::marked`]), and no looser: the end that sends
//! sends a pass only where the mark names the machine for the file
//! as it stands, and the end that lands takes a part only where the
//! ahead file it holds from the sender stands at the part's pass and
//! names it. A pass is never fetched: a fetch names a session, and
//! is served its carry's parts alone.

use super::done::{Named, Naming, said_in};
use super::going::{self, Bound};
use super::ground::Folder;
use super::lines::{AHEAD, PARTS_MOST};

/// What the file a session's pass ahead is named in ends with, after
/// its session's id: the ahead file.
pub const AHEAD_FILE: &str = ".ahead.json";

/// What the mark of where a pass ahead is bound ends with, after its
/// session's id.
pub const BOUND: &str = ".ahead.bound";

/// The ahead file, and the most of it that is read: it names one
/// pass's parts and what left the scratch since the pass before.
const NAMING: Naming = Naming {
    ending: AHEAD_FILE,
    most: 256 * 1024,
};

/// Whether `pass` numbers a pass ahead: from 1 to [`PARTS_MOST`].
#[must_use]
pub fn numbers_a_pass(pass: u64) -> bool {
    (1..=PARTS_MOST).contains(&pass)
}

/// The parts of `session`'s pass ahead `pass`, as its ahead file in
/// the handover of `machine` under the scratch `quest` names them,
/// in its order. None where no such file is held, it is its
/// session's own no longer, it stands at another pass, or a part it
/// names is of another pass or session.
#[must_use]
pub fn parts_of(quest: &Folder, machine: &str, session: &str, pass: u64) -> Option<Vec<Named>> {
    let (said, parts) = said_in(quest, machine, session, NAMING)?;
    if said.get("ahead")?.get("pass")?.as_u64()? != pass {
        return None;
    }
    let of_the_pass = format!("{session}{AHEAD}{pass}.");
    parts
        .iter()
        .all(|part| part.file.starts_with(&of_the_pass))
        .then_some(parts)
}

/// Whether `session`'s ahead file, as it stands in the handover of
/// `machine` under the scratch `quest`, reads as one and stands at
/// a pass after `pass`: the session was sent ahead again since.
#[must_use]
pub fn stands_past(quest: &Folder, machine: &str, session: &str, pass: u64) -> bool {
    said_in(quest, machine, session, NAMING)
        .and_then(|(said, _)| said.get("ahead")?.get("pass")?.as_u64())
        .is_some_and(|stands| stands > pass)
}

/// What the mark of `session`'s ahead file binds to `to`, where
/// that file, as it stands in the handover of `machine` under the
/// scratch `quest`, is bound there: the mark beside it names, a line
/// each, the session, `to` and the hash of the ahead file as it
/// stands, and is no older than it, read as a carry's mark is. None
/// where it isn't bound so.
#[must_use]
pub fn bound_on(quest: &Folder, machine: &str, session: &str, to: &str) -> Option<Bound> {
    going::bound(quest, machine, session, to, (NAMING, BOUND))
}
