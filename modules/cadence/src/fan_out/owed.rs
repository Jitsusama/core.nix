//! The lines a read couldn't send where another of its lines went:
//! each is kept as owed and tried again at every read until it goes,
//! or until what it says is too old to send, and what is kept of a
//! read follows from which of its lines went.

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use super::{Line, State};
use crate::hour::measures::ruled::clean;
use crate::mesh::Mesh;
use crate::{KEEPER, message};

/// A line that went unsent where another of its read went, and the
/// read it was first due at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Owed {
    pub(super) since: i64,
    pub(super) line: Line,
}

/// How long a line unsent is tried again, in seconds: at the three
/// reads after the one it was due at, ten minutes apart, and not at
/// the fourth, with half a read's room for a timer that fires late.
/// Its words say what cost a session at the read it was due, and a
/// line sent hours on would say so of what had since ended.
pub(super) const OWED_FOR: i64 = 2100;

impl Owed {
    /// Whether it is still to be tried at `now`: first due under
    /// [`OWED_FOR`] ago, and at no time yet to come, as a clock set
    /// back leaves one, whose age nothing tells. A kept time so far
    /// off that its age is past counting is no fresher.
    pub(super) fn fresh(&self, now: i64) -> bool {
        now.checked_sub(self.since)
            .is_some_and(|owed_for| (0..OWED_FOR).contains(&owed_for))
    }
}

/// The most of another's words a note of a line left out says: whom
/// the line was for, and why it didn't read.
const NOTE_AT_MOST: usize = 80;

/// Another's `words` as a note says them: cleaned as every line's
/// are, and no more than [`NOTE_AT_MOST`] of them.
fn brief(words: &str) -> String {
    clean(words).chars().take(NOTE_AT_MOST).collect()
}

/// Whether `to` could be a session's address: something, with no gap
/// or mark in it. The state's file is whatever the disk holds, and a
/// line read back from it goes where it says.
fn addressed(to: &str) -> bool {
    !to.is_empty() && to.chars().all(|mark| mark.is_ascii_graphic())
}

/// A `kept` line as one owed, its words cleaned as a new line's are,
/// or the note of why it is left out: it is kept in an earlier form
/// or torn, or it is for nothing an address could be. The note says
/// whom it was for where that much reads, so a line lost can be
/// traced, and is [`brief`] with what it quotes. One kept as asking
/// asks only where it is for cadence's keeper, the one session the
/// signal asks: the file is whatever the disk holds, and a question
/// starts the turn of whoever it names.
pub(super) fn as_owed(kept: Value) -> Result<Owed, String> {
    let named = kept.pointer("/line/to").or_else(|| kept.get("to"));
    let to = named
        .and_then(Value::as_str)
        .map_or_else(|| "a session that doesn't read".to_owned(), brief);
    let left_out = |why: &str| format!("a line kept as owed to {to} is left out: {why}");
    let Owed { since, line } =
        serde_json::from_value(kept).map_err(|why| left_out(&brief(&why.to_string())))?;
    if !addressed(&line.to) {
        return Err(left_out("that is no address"));
    }
    Ok(Owed {
        since,
        line: Line {
            asks: line.asks && line.to == KEEPER,
            ..Line::new(&line.to, line.text)
        },
    })
}

/// The lines kept as owed, each that reads as one ([`as_owed`]). One
/// that doesn't is left out and said on stderr, and so is a list that
/// reads as none: the whole state set aside for it would say every
/// standing spell again, for a line too old to send.
pub(super) fn owed_lines<'de, D: Deserializer<'de>>(kept: D) -> Result<Vec<Owed>, D::Error> {
    let Value::Array(lines) = Value::deserialize(kept)? else {
        eprintln!("cadence fan-out: the lines kept as owed are no list, and are left out");
        return Ok(Vec::new());
    };
    let read = |line: Value| {
        as_owed(line)
            .inspect_err(|why| eprintln!("cadence fan-out: {why}"))
            .ok()
    };
    Ok(lines.into_iter().filter_map(read).collect())
}

/// Sends what earlier reads left owed and then what is `due` at this
/// one, and gives the state to keep ([`to_keep`]). A line owed too
/// long is given up, said on stderr with whom it was for.
pub(super) fn sends(mesh: &Mesh, before: State, mut moved: State, due: &[Line], now: i64) -> State {
    let (fresh, stale): (Vec<Owed>, Vec<Owed>) = std::mem::take(&mut moved.unsent)
        .into_iter()
        .partition(|owed| owed.fresh(now));
    for Owed { since, line } in &stale {
        let (to, text) = (&line.to, &line.text);
        eprintln!(
            "cadence fan-out: a line to {to}, first due at {since} and unsent at {now}, is \
             given up: {text}"
        );
    }
    let owed: Vec<Owed> = fresh
        .into_iter()
        .filter(|owed| !goes(mesh, &owed.line))
        .collect();
    let unsent: Vec<Line> = due
        .iter()
        .filter(|line| !goes(mesh, line))
        .cloned()
        .collect();
    to_keep(before, moved, due.len(), (owed, unsent), now)
}

/// Sends `line`, as a question where it asks, and says whether it
/// went; one unsent is said on stderr.
fn goes(mesh: &Mesh, line: &Line) -> bool {
    let intent = if line.asks { "question" } else { "fyi" };
    let Err(why) = mesh.send(&message(&line.to, intent, line.text.clone())) else {
        return true;
    };
    eprintln!("cadence fan-out: a line to {} went unsent: {why}", line.to);
    false
}

/// How many lines unsent are kept to be tried again: a disk that takes
/// some lines and not others at every read would else fill the state.
pub(super) const UNSENT_AT_MOST: usize = 50;

/// What is kept once a read's `due` lines have gone out. Where every
/// one of them went `unsent`, the state as it stood `before` the read:
/// nothing was said then, and the next read finds each due anew. Else
/// the state as the read `moved` it, with the lines that went unsent
/// kept as owed from `now`: each is kept there as said, so no later
/// read would find it due. Either way the lines `owed` from earlier
/// reads that went unsent again stay owed, and count for neither: a
/// read with nothing new due is kept as it moved, whatever they did.
/// A question that went unsent is never kept as owed, since it says
/// counts the next read moves on. A read asks at most two, and each
/// is asked again only where it went unsent itself. Where the one of
/// the records unread did, what the keeper was asked of each record
/// still unread is put back as it stood `before`, so the next read
/// finds that question due and asks it with the counts of then. A
/// record that read at this read was let go by it and stays so: put
/// back, its next spell would be asked of a doubling late. The copies
/// let go are asked of in the other, which is told from the first by
/// the mark its one builder sets on it ([`Line::last`]), never by its
/// words, so words reworded drop neither, and any other question a
/// read came to ask would be taken as one of the records, put back.
/// They stay to be asked of at the next read only while that question
/// went unsent: once it has gone they are asked of no more, since its
/// words say it is asked once.
/// The newest [`UNSENT_AT_MOST`] are kept, each older said on stderr.
pub(super) fn to_keep(
    before: State,
    moved: State,
    due: usize,
    (owed, unsent): (Vec<Owed>, Vec<Line>),
    now: i64,
) -> State {
    let none_went = due > 0 && unsent.len() == due;
    let (mut state, unsent) = if none_went {
        (before, Vec::new())
    } else {
        let mut moved = moved;
        let of_records = |line: &Line| line.asks && !line.last;
        if unsent.iter().any(of_records) {
            moved.asked = moved
                .asked
                .into_keys()
                .filter_map(|record| {
                    let at = before.asked.get(&record).copied()?;
                    Some((record, at))
                })
                .collect();
        }
        if !unsent.iter().any(|line| line.asks && line.last) {
            moved.let_go.clear();
        }
        let told: Vec<Line> = unsent.into_iter().filter(|line| !line.asks).collect();
        (moved, told)
    };
    let new = unsent.into_iter().map(|line| Owed { since: now, line });
    let all: Vec<Owed> = owed.into_iter().chain(new).collect();
    let over = all.len().saturating_sub(UNSENT_AT_MOST);
    for gone in all.iter().take(over) {
        let to = &gone.line.to;
        eprintln!("cadence fan-out: a line to {to} is given up, {UNSENT_AT_MOST} newer being owed");
    }
    state.unsent = all.into_iter().skip(over).collect();
    state
}
