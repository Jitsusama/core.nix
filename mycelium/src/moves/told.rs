//! The carries another machine's node told this machine's of, read as
//! the lines that node would keep of them.
//!
//! A node tells the machine that made it of each carry that left its
//! machine, and that machine's node keeps what it was told in a file
//! named for the machine that told it. Once such a carry has ended
//! its line says what it took under `timed`: the carry's own time
//! and steps and where it failed, when it was asked, and of its
//! session how long until its handover began and that handover. So a
//! carry between two machines this one made is read here whichever
//! of them began its quest, where no outbox of that quest comes
//! home.
//!
//! What a machine told is its claim. A line is taken only as from
//! the machine its file is named for, which is the name the link it
//! came over was held to, of a quest named by an id, and in plain
//! names; what it took is read by the one reader a carry's line has
//! ([`Timed::said`]). A line that says nothing of what its carry
//! took is a carry all the same where its session left and refused
//! nothing: a node from before says no more, and no node says more
//! of a carry on its way.
//!
//! No file of such a carry's arrival comes home, so how it landed
//! is what the machine it went to told of it ([`Told::landed`]).

use std::path::Path;

use serde_json::Value;

use super::landed::Heard;
use super::{End, Landed, Move, NAME_MOST, ended, folders, named, plain};
use crate::carry::kept::MOST_TOLD;
use crate::carry::through;
use crate::share::ledger::is_quest;
use crate::store::folders::TOLD;
use crate::timings::{Act, Carry, Moved, Record, Timed};

/// A carry a machine's node told of.
pub(super) struct Told {
    /// Its line, as the node that carried it on would keep it: one
    /// that says nothing of what it took ended when it was ordered
    /// and took no time.
    pub(super) carry: Carry,
    /// Whether its node said what it took.
    timed: bool,
    /// When its node kept its order, as its line says it.
    ordered: String,
}

/// The carries each machine but `here` told this one's node of, as
/// `folder` keeps them, a file a machine: of each file its first
/// [`MOST_TOLD`], which is all a node keeps of one telling.
pub(super) fn carries(folder: &Path, here: &str) -> Vec<Told> {
    let mut told = Vec::new();
    for file in folders(folder) {
        let machine = named(&file).and_then(|name| name.strip_suffix(TOLD));
        let Some(machine) = machine.filter(|name| *name != here && plain(name, NAME_MOST)) else {
            continue;
        };
        let whole = through::done_read(&file).unwrap_or_default();
        let lines: Vec<Value> = serde_json::from_str(&whole).unwrap_or_default();
        let lines = lines.iter().take(MOST_TOLD);
        told.extend(lines.filter_map(|line| carry(line, machine)));
    }
    told
}

/// What `said`, the `timed` of a told carry, says the carry took,
/// when it was asked and what it says of its session; nothing where
/// it says no time or no asking that reads.
fn took(said: &Value) -> Option<(Timed, jiff::Timestamp, Moved)> {
    let whole = Timed::said(said)?;
    let asked = said.get("asked")?.as_str()?;
    let moved = Moved {
        asked: Some(asked.to_owned()),
        told: said.get("told").and_then(Value::as_u64),
        handover: said.get("handover").and_then(Timed::said),
        ..Moved::default()
    };
    Some((whole, asked.parse().ok()?, moved))
}

/// The carry `line` tells of, as one that left `machine`: none where
/// it names another machine as left, no session, no quest by its id,
/// no time it was ordered at, or anything unplainly, where it failed
/// among them; and none where it says nothing of what it took and
/// its session stayed or refused.
fn carry(line: &Value, machine: &str) -> Option<Told> {
    let said = |name: &str| line.get(name).and_then(Value::as_str);
    let plainly = |name: &str| said(name).filter(|value| plain(value, NAME_MOST));
    let (session, to) = (plainly("session")?, plainly("to")?);
    let quest = said("quest").filter(|quest| is_quest(quest))?;
    let ordered = said("at").filter(|at| at.parse::<jiff::Timestamp>().is_ok())?;
    if said("from") != Some(machine) {
        return None;
    }
    let timed = line.get("timed");
    let its = timed.and_then(took);
    let says = its.is_some();
    let left = line.get("left") == Some(&Value::Bool(true)) && line.get("refused").is_none();
    let (whole, ended, moved) = match its {
        Some((whole, asked, moved)) => {
            // Where it failed is said in a plain name or the line is
            // no line, as a line laid in an outbox is read.
            if timed?.get("failed").is_some() && whole.failed.is_none() {
                return None;
            }
            let took = jiff::SignedDuration::from_millis(i64::try_from(whole.ms).ok()?);
            (whole, asked.checked_add(took).ok()?.to_string(), moved)
        }
        None if left => {
            let none = Timed {
                ms: 0,
                steps: Vec::new(),
                failed: None,
            };
            (none, ordered.to_owned(), Moved::default())
        }
        None => return None,
    };
    let record = Record {
        at: ended,
        act: Act::Carry,
        subject: quest.to_owned(),
        from: machine.to_owned(),
        to: Some(to.to_owned()),
        failed: whole.failed,
        ms: whole.ms,
        steps: whole.steps,
    };
    let moved = Moved {
        session: session.to_owned(),
        ..moved
    };
    let carry = Carry {
        record,
        by: said("by").map(str::to_owned),
        sessions: vec![moved],
    };
    Some(Told {
        carry,
        timed: says,
        ordered: ordered.to_owned(),
    })
}

impl Told {
    /// How this carry landed, as `heard` holds the machine it went
    /// to saying of the carry these five words name: a word stamped
    /// from when it was ordered until it ended, where it did. Not
    /// known where that machine said nothing of it.
    pub(super) fn landed(&self, heard: &mut Heard) -> Landed {
        let record = &self.carry.record;
        let time = |at: &str| at.parse::<jiff::Timestamp>().ok();
        let moved = self.carry.sessions.first();
        let to = record.to.as_deref();
        let (Some(moved), Some(to)) = (moved, to) else {
            return Landed::Unknown;
        };
        let ended = (ended(&self.carry) != End::Unsaid)
            .then(|| time(&record.at))
            .flatten();
        let words = [
            record.from.as_str(),
            to,
            record.subject.as_str(),
            moved.session.as_str(),
            self.ordered.as_str(),
        ];
        heard.landed(words, ended)
    }

    /// Adds `one`, a move of this carry, to `moves`, those read so
    /// far, unless one of them is the same move: a move is one line.
    /// A carry whose node said what it took is the move another line
    /// says left the same machine as the same session, asked at the
    /// same time, and stands in its place where that one's end
    /// wasn't said. One whose node said nothing is the move that
    /// left so and went where it did, ordered between that one's
    /// asking and its end, and else a move that says no time. The
    /// move that stands lands as `word` says, what the machine the
    /// carry went to said of this very carry, and where that is not
    /// known as `one` does, where nothing said how it landed.
    pub(super) fn joins(&self, moves: &mut Vec<Move>, mut one: Move, word: Landed) {
        let time = |at: &str| at.parse::<jiff::Timestamp>().ok();
        let at = time(&one.at);
        let same = |other: &Move| other.from == one.from && other.of == one.of;
        let lands = |other: &mut Move, landed: Landed| {
            if word != Landed::Unknown {
                other.landed = word;
            } else if other.landed == Landed::Unknown {
                other.landed = landed;
            }
        };
        if self.timed {
            let asked_then = |other: &&mut Move| same(other) && time(&other.at) == at;
            match moves.iter_mut().find(asked_then) {
                Some(other) if other.end == End::Unsaid && one.end != End::Unsaid => *other = one,
                Some(other) => lands(other, one.landed),
                None => moves.push(one),
            }
            return;
        }
        let holds = |other: &Move| {
            let took = i64::try_from(other.ms.unwrap_or(0)).ok();
            let took = took.map(jiff::SignedDuration::from_millis);
            let between = |(asked, took): (jiff::Timestamp, _)| {
                let ended = asked.checked_add(took).ok();
                at.zip(ended)
                    .is_some_and(|(at, ended)| asked <= at && at <= ended)
            };
            other.to == one.to && time(&other.at).zip(took).is_some_and(between)
        };
        if let Some(other) = moves.iter_mut().find(|other| same(other) && holds(other)) {
            lands(other, one.landed);
        } else {
            one.ms = None;
            moves.push(one);
        }
    }
}
