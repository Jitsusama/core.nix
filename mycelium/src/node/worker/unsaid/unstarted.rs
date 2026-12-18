//! What a hold's holder couldn't start, told once to whoever leads
//! its session.
//!
//! A holder whose start of its program fails keeps what it tried
//! beside its hold ([`unstarted`]) and falls back to the command it
//! held before, or parks. Its window says so, and nothing else did:
//! a session that came up as it was held before told nobody its
//! naming was wrong, and one parked was told, where it was told at
//! all, as a park this node couldn't tell from another. So the node
//! tells what was tried, the program and the error and never the
//! words, which the holder keeps none of:
//!
//! - in the one notice of a session let go as its hold parks with no
//!   word of a park ([`parked`]), in place of that it can't tell;
//! - in a notice of its own, at the look the node already makes
//!   ([`super::super::Holdings::tell_unstarted`]), of a hold that
//!   fell back and runs, of one that stays parked under a session
//!   kept for it, and of one this node reads no session of.
//!
//! It is told to the cells a session not said again is told to
//! ([`super::Present::led_by`]): its hold's starter and owner by the
//! book of starts and the orchestrator its session named; of a hold
//! no session presents in, to the book's alone, once a session has
//! had [`NOT_PRESENTING_AFTER`] from the failure to present there.
//! For a hold kept parked whose program did not start, the same
//! notice goes to the askers of questions the node woke it for or
//! settled against that wake.
//! Where there is none of them the log says so, which is all the
//! machine's keeper reads of it.
//!
//! Each failure is told once: the node marks beside the hold when
//! the start it told of failed ([`unstarted::told`]), before it
//! tells, so a node started after this one tells none twice. And of
//! one hold no more than one is told in [`PACE`], by that mark's
//! age, since a program below a hold may name a command that can't
//! start as often as it runs; the last kept is told once that is
//! over. It takes none of the pace its hold's other findings keep,
//! so a session judged not presenting is told as soon as it was.
//!
//! Known. A mark made as the notice of a park is written stands
//! though that notice is then held back by its hold's pace and
//! another takes its place. What the store refuses of a notice made
//! here is owed as any finding's is, and dropped where its hold
//! keeps no pace, which the log says. And what is kept of a hold
//! whose record no longer reads is told to nobody: its end is said
//! by what says a hold's end.

use std::path::Path;
use std::sync::Arc;
use std::time::SystemTime;

use super::notice::{self, SessionStood};
use super::{Closed, Finding, NOT_PRESENTING_AFTER, PACE, Remains};
use crate::forage;
use crate::hold::Held;
use crate::hold::outcome::unstarted::{self, AsHeld, Unstarted};
use crate::node::Shared;
use crate::node::worker::holding::Holding;
use crate::node::worker::{Holdings, Present, stands};
use crate::store::{Reading, Store};

/// What the holder of the hold `held` in `dir` tried that this node
/// has told nobody: what is kept of it, where the node's mark names
/// no start that failed when that one did.
fn untold(dir: &Path, held: &str) -> Option<Unstarted> {
    let tried = unstarted::read(dir, held).filter(|_| crate::hold::is_an_id(held))?;
    let told = crate::hold::read_small(&unstarted::told(dir, held));
    told.is_none_or(|told| told.trim() != tried.at)
        .then_some(tried)
}

/// Marks beside its hold in `dir` that this node tells `tried`, and
/// whether it did: one it can't mark it would tell at each look, so
/// it tells none of it, and the log says why.
fn marks(dir: &Path, tried: &Unstarted) -> bool {
    let mark = unstarted::told(dir, &tried.id);
    // The node's other mark beside a hold is written as this one is.
    let marked = stands::mark_kept(&mark, &tried.at);
    if let Err(error) = &marked {
        said!(
            "nobody is told what the holder of {} couldn't start: this node's mark of it \
             at {} can't be made: {error}",
            tried.id,
            mark.display()
        );
    }
    marked.is_ok()
}

/// Whether the node marked something told of the hold `held` in
/// `dir` inside [`PACE`], by the mark's own age.
fn paced(dir: &Path, held: &str) -> bool {
    let written = std::fs::symlink_metadata(unstarted::told(dir, held))
        .and_then(|mark| mark.modified())
        .ok();
    let age = written.and_then(|written| SystemTime::now().duration_since(written).ok());
    age.is_some_and(|age| age < PACE)
}

/// Whether the start `tried` says failed did so inside
/// [`NOT_PRESENTING_AFTER`], so a session may present in its hold
/// yet. A time that won't read is no wait.
fn fresh(tried: &Unstarted) -> bool {
    let at: Option<jiff::Timestamp> = tried.at.parse().ok();
    at.and_then(|at| jiff::Timestamp::now().duration_since(at).try_into().ok())
        .is_some_and(|age: std::time::Duration| age < NOT_PRESENTING_AFTER)
}

/// How the log says the start `tried` keeps couldn't be made.
const fn started(tried: &Unstarted) -> &'static str {
    if tried.named.is_some() {
        "couldn't be started as it was named"
    } else {
        "couldn't be started again"
    }
}

/// What a notice says of the start `tried` keeps: when it failed,
/// the program, how it was named and the error, and that the command
/// held before failed too where it did.
fn failed(tried: &Unstarted) -> String {
    let how = if tried.named.is_some() {
        "as it was named"
    } else {
        "again"
    };
    let nor = match tried.as_held {
        Some(AsHeld::Unstarted) => "; nor could it start the command held before",
        _ => "",
    };
    format!(
        "at {} its holder couldn't start {} {how}: {}{nor}",
        forage::one_line(&tried.at),
        forage::one_line(&tried.program),
        forage::one_line(&tried.error)
    )
}

/// What a notice of its own says of the start `tried` keeps and of
/// its hold, `parked` now or not: that it runs as it was held
/// before, that it stays parked and what tries the start again, or
/// that it runs a program since.
fn became(tried: &Unstarted, parked: bool) -> String {
    let failed = failed(tried);
    match (tried.as_held, parked) {
        (Some(AsHeld::Started), _) => {
            format!("{failed}; the holder started its program as it was held before")
        }
        (_, true) => format!(
            "its hold is parked, and {failed}; the hold stays parked, and a key or a \
             message tries that start again"
        ),
        (_, false) => format!("{failed}; its hold runs a program now"),
    }
}

/// What is told of a session let go as its hold in `dir` parks with
/// no word of a park ([`super::Became::Parked`]): what its holder
/// couldn't start, where that is kept and untold, which this marks
/// told.
pub(super) fn parked(stood: &SessionStood, dir: &Path) -> String {
    let tried = untold(dir, stood.held).filter(|tried| marks(dir, tried));
    stood.parked(tried.as_ref().map(failed).as_deref())
}

impl Holdings {
    /// Tells what the holder of each hold here couldn't start and
    /// this node has told nobody, at the look it already makes
    /// ([`Self::let_go_ended`]), after what that look lets go is
    /// told: once a failure, and of one hold once in [`PACE`].
    pub(in crate::node::worker) fn tell_unstarted<S: Store>(&self, shared: &Shared<S>) {
        let dir = &shared.held;
        let (mut holds, mut read) = (None, None);
        for id in unstarted::kept_in(dir) {
            let Some(tried) = untold(dir, &id).filter(|_| !paced(dir, &id)) else {
                continue;
            };
            let holds = holds.get_or_insert_with(|| crate::hold::held(dir));
            if let Some(hold) = holds.iter().find(|hold| hold.id == id) {
                self.tells(shared, hold, &tried, &mut read);
            }
        }
    }

    /// The connection that holds a session of the hold `wake` wakes,
    /// one that stands before any other: its id, its process and
    /// what it holds.
    fn session_of(&self, wake: &str) -> Option<(u64, i32, Holding)> {
        let held = self.lock();
        let of = (held.connections.iter())
            .filter(|(_, one)| one.wake.as_deref() == Some(wake) && one.holding.is_some());
        let (id, one) = of.min_by_key(|(id, one)| (!one.stands, **id))?;
        Some((*id, one.pid, one.holding.clone()?))
    }

    /// Tells `tried`, what the holder of `record` couldn't start, to
    /// whoever leads the session this node reads of that hold, or to
    /// the book's cells of a hold it reads none of; nothing yet
    /// where one may still present there.
    fn tells<S: Store>(
        &self,
        shared: &Shared<S>,
        record: &Held,
        tried: &Unstarted,
        read: &mut Option<Arc<Reading>>,
    ) {
        let Some(wake) = crate::hold::wake(&shared.held, &record.id)
            .to_str()
            .map(str::to_owned)
        else {
            return;
        };
        let session = self.session_of(&wake);
        if session.is_none() && fresh(tried) {
            return;
        }
        if !marks(&shared.held, tried) {
            return;
        }
        let reading = read.get_or_insert_with(|| shared.store.reading());
        let (id, pid, answered) = session.clone().unwrap_or_else(|| (u64::MAX, 0, nobody()));
        let present = Present {
            shared,
            holdings: self,
            id,
            pid,
            started: None,
        };
        let own = (reading.presences.iter())
            .find(|one| one.elsewhere.is_none() && one.session == answered.session);
        let last = own.and_then(|one| crate::mesh::session(one, &shared.machine));
        let (mut cells, by) = present.led_by(reading, &answered, last.as_ref(), &record.id);
        let asked = record.parked
            && tried.as_held != Some(AsHeld::Started)
            && shared.rousing.askers(&wake, &tried.at, &mut cells);
        let (held, how) = (&record.id, started(tried));
        let became = became(tried, record.parked);
        let (of, text) = if session.is_some() {
            let of = format!("{}, held as {held}, {how}", answered.session);
            if cells.is_empty() {
                said!("nobody is told that {of}: {}", by.nobody(last.as_ref()));
                return;
            }
            let stood = SessionStood {
                session: &answered.session,
                machine: &shared.machine,
                held,
                last: last.as_ref(),
                by: &by,
                closed: Closed::now(),
            };
            let own = notice::own(&answered, &cells, &of);
            let text = stood.unstarted(&became, asked) + &stood.itself(own.as_deref());
            (of, text)
        } else {
            let of = format!("the hold {held} {how}");
            if cells.is_empty() {
                said!(
                    "nobody is told that {of}: this node reads no session of it and the \
                     book names no starter or owner of it"
                );
                return;
            }
            let machine = forage::one_line(&shared.machine);
            let whom = if asked {
                "This node tells whoever asked a question it woke the hold for and the starter \
                 and owner its book of starts names."
            } else {
                "This is told to the starter and owner the book of starts names for that hold."
            };
            let text = format!(
                "The hold {held} on {machine}: {became}; this node reads no session of that \
                 hold.\nThis node woke no program, started none and ended none by it, and \
                 says this once. {whom} `mycelium holds {held}` on {machine} says what it tried."
            );
            (of, text)
        };
        let finding = Finding {
            cells,
            text,
            of,
            at: jiff::Timestamp::now(),
            again: false,
        };
        if let Remains::Owed(left) = finding.say(shared, None, false) {
            self.lock().told.owe(&wake, left);
        }
    }
}

/// What a hold this node reads no session of is led by: no session,
/// so the book's cells alone.
fn nobody() -> Holding {
    Holding {
        session: String::new(),
        names: Vec::new(),
        first: None,
        quest: None,
        groups: Vec::new(),
    }
}
