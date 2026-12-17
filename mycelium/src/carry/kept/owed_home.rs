//! The carries a made machine's node owes the machine that made it
//! a word of: those it made to a worker beside it that the machine
//! that made it has yet to hear of, however long ago they left, and
//! what the node and its link's end keep to know which those are.
//!
//! A node tells its links of the carries of its last day
//! ([`SHOWN_FOR`]), and a made machine told the one that made it
//! only those. A machine that made two workers and was out of reach
//! for longer, as a laptop shut over a weekend is, then never heard
//! of a session one carried to the other, and gave the worker it
//! landed on nothing of its quest. So such a carry is owed until
//! the maker has heard it, and a clock ends its telling only after:
//! at its day's end where the maker heard it within that day, as
//! every carry's does, and a day after it was heard where it was
//! heard later ([`Beside::owed`]), so the maker's node judges it at
//! each of its minutes for as long as it does one heard at once.
//!
//! Nothing on the wire says a maker heard. The end that tells it
//! keeps, as it tells, which carries it told as left and when, with
//! the mark its link was let in at ([`keep_told`]). The node reads
//! a carry as heard once that same link is marked as standing
//! [`HEARD_AFTER`] past the telling ([`stood_past`]), and keeps a
//! line of its own beside the carry's ([`heard_home`]), so neither a
//! node nor a link begun again owes it a second time.
//!
//! What is owed the node lays apart from what it tells every link
//! ([`keep_owed`]), where only the end that tells its maker reads it
//! ([`owed`]). So what any other machine is told, and every reader
//! of what this node tells, holds the day's carries and no more.
//! Only the newest [`MOST_OWED`] are owed at once.

use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use serde_json::{Value, json};

use super::lines::{held, lines_kept};
use super::{Kept, SHOWN_FOR, carries, heard, said_of};
use crate::share::ledger::is_quest;

/// The most carries a node owes the machine that made it at once,
/// the newest: a maker that never comes back would otherwise be owed
/// every carry a worker ever made beside it. Each owed costs its
/// node two looks at a handover a minute, and the node of the
/// machine that hears it a look at its marks a minute. It is more
/// than the sessions a worker holds at once as a rule, so a worker
/// emptied onto those beside it owes each, and under a third of
/// what a machine may tell at once ([`super::MOST_TOLD`]), so the
/// day's carries are told beside them.
pub const MOST_OWED: usize = 64;

/// How long a link stands past a telling before what was told over
/// it reads as heard. The end told keeps a telling as it comes, and
/// its node gives by what is kept at its next minute, off its
/// thread; a link's mark moves at each keep, a minute apart, to
/// when its far end was last heard. Three minutes cover that
/// minute, a keep and the gift.
pub const HEARD_AFTER: jiff::SignedDuration = jiff::SignedDuration::from_mins(3);

/// The field of the node's own line that says the machine that made
/// this one heard of a carry, naming the carry ([`heard_home`]).
const HEARD: &str = "heard";

/// The file, in mycelium's own folder, of the carries the node owes
/// the machine that made it, a line each as the node tells one.
const OWED: &str = "carries-owed-home.jsonl";

/// The file, beside it, of what the end that tells that machine
/// told it as left, a line each: the carry's id, the mark of the
/// link it was told over, and when it was first told over it.
const TOLD: &str = "carries-told-home.jsonl";

/// Held while either file is put, so no two puts in this process
/// write through the same file set aside.
static PUTS: Mutex<()> = Mutex::new(());

/// The line this machine's node keeps, beside the carries' own, once
/// it reads the machine that made it as having heard of the carry
/// `id`, said at `at`. It holds no `session`, so a reader of the
/// carries, of any age, takes it for no carry; a node from before it
/// reads nothing of it.
#[must_use]
pub fn heard_home(id: &str, at: jiff::Timestamp) -> Value {
    json!({ HEARD: id, "said": at.to_string() })
}

/// A carry this machine's node made to a worker beside it, and when
/// it read the machine that made it as having heard of it.
#[derive(Debug, Clone, PartialEq)]
pub struct Beside {
    /// The carry, as [`super::read`] reads it.
    pub carry: Kept,
    /// When the node said its maker heard it, as its line says; none
    /// where no line does, or its time doesn't read.
    pub heard: Option<jiff::Timestamp>,
}

impl Beside {
    /// Whether the carry is owed the machine that made this one at
    /// `since`, a day before now: ordered before then, so no link
    /// is told of it for its day, and unheard, or heard since and
    /// past its own day.
    #[must_use]
    pub fn owed(&self, since: jiff::Timestamp) -> bool {
        let late = |heard: jiff::Timestamp| heard.duration_since(self.carry.at) > SHOWN_FOR;
        self.carry.at < since && self.heard.is_none_or(|heard| heard >= since && late(heard))
    }
}

/// Each carry `file` keeps that went from `machine` to a worker
/// beside it ([`goes_beside`]), however long ago, newest first, with
/// when `machine`'s node said `maker` heard it.
///
/// # Errors
///
/// When the file is there but can't be read.
pub fn beside(file: &Path, (machine, maker): (&str, &str)) -> io::Result<Vec<Beside>> {
    let lines = lines_kept(file)?;
    let said = said_of(&lines, HEARD, "said");
    let kept = carries(lines, jiff::Timestamp::MIN).into_iter();
    let kept = kept.filter(|carry| goes_beside(&carry.line, machine, maker));
    Ok(kept
        .map(|carry| Beside {
            heard: said.get(&carry.id).and_then(|said| said.parse().ok()),
            carry,
        })
        .collect())
}

/// Whether `line`, a carry's own or one told of it, names `machine`
/// as where its session left, another machine than it and than
/// `maker`, which made it, as where it went, and its quest by an
/// id: what the node of `maker` gives by, once the session left.
#[must_use]
pub fn goes_beside(line: &Value, machine: &str, maker: &str) -> bool {
    let said = |name: &str| line.get(name).and_then(Value::as_str);
    let beside = said("to").is_some_and(|to| to != machine && to != maker);
    said("from") == Some(machine) && beside && said("quest").is_some_and(is_quest)
}

/// Whether `told`, a carry as a node tells of it, says its session
/// left and refused nothing.
#[must_use]
pub fn left(told: &Value) -> bool {
    told.get("left") == Some(&Value::Bool(true)) && told.get("refused").is_none()
}

/// Whether a link whose mark says it stood `until` stood
/// [`HEARD_AFTER`] past a telling made over it at `told`, each in
/// milliseconds since the epoch; not where it bears no mark.
#[must_use]
pub fn stood_past(told: i64, until: Option<i64>) -> bool {
    let after = HEARD_AFTER.as_millis().try_into().unwrap_or(i64::MAX);
    until.is_some_and(|until| until >= told.saturating_add(after))
}

/// `lines`, each on a line of its own, as a file keeps them.
fn laid(lines: impl Iterator<Item = Value>) -> String {
    lines.fold(String::new(), |whole, line| {
        whole + &line.to_string() + "\n"
    })
}

/// Puts `whole` in the place of `file`, written beside it and moved
/// in, so a reader sees what stood or what stands, and open to its
/// own account alone, as the record of carries is: it names who
/// asked each carry.
fn put(file: &Path, whole: &[u8]) -> io::Result<()> {
    use std::os::unix::fs::OpenOptionsExt as _;
    let _putting = PUTS.lock().unwrap_or_else(PoisonError::into_inner);
    let aside = file.with_extension("jsonl.new");
    match fs::remove_file(&aside) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    let mut made = OpenOptions::new();
    made.write(true).create_new(true).mode(0o600);
    let written = made.open(&aside).and_then(|mut aside| {
        aside.write_all(whole)?;
        aside.sync_all()
    });
    let moved = written.and_then(|()| fs::rename(&aside, file));
    if moved.is_err() {
        // What was set aside is half the lines at most; the old stand.
        let _ = fs::remove_file(&aside);
    }
    moved
}

/// Lays `owed`, the carries this machine's node owes the machine
/// that made it, as it tells each, in mycelium's own folder `state`,
/// whole in place of what was laid, where they differ from it; so
/// nothing is written while none is owed and none was.
///
/// # Errors
///
/// When what was laid can't be read, or what is owed can't be
/// written; what was laid then stands.
pub fn keep_owed(state: &Path, owed: &[Value]) -> io::Result<()> {
    let file = state.join(OWED);
    let whole = laid(owed.iter().cloned());
    if held(&file)? == whole.as_bytes() {
        return Ok(());
    }
    put(&file, whole.as_bytes())
}

/// The carries this machine's node laid in `state` as owed the
/// machine that made it ([`keep_owed`]), in its order; none where it
/// laid none.
///
/// # Errors
///
/// When what it laid is there but can't be read.
pub fn owed(state: &Path) -> io::Result<Vec<Value>> {
    lines_kept(&state.join(OWED))
}

/// Keeps in `state`, for this machine's node, each of `told` that
/// says its session left ([`left`]): the carries an end told the
/// machine that made this one, at `now`, over the link let in at
/// `link`, each in milliseconds since the epoch. One it told before
/// over that link keeps when it first was, and what any other link
/// told is let go.
///
/// # Errors
///
/// When it can't be written; what was kept then stands.
pub fn keep_told(state: &Path, link: i64, told: &[Value], now: i64) -> io::Result<()> {
    let before = told_over(state, link).unwrap_or_default();
    let gone = told.iter().filter(|carry| left(carry)).filter_map(heard);
    let whole = laid(gone.map(|(carry, _)| {
        let at = before.get(&carry.id).copied().unwrap_or(now);
        json!({"told": carry.id, "link": link, "at": at})
    }));
    put(&state.join(TOLD), whole.as_bytes())
}

/// When each carry an end told the machine that made this one as
/// left was first told over the link let in at `link`, by the
/// carry's id, as kept in `state` ([`keep_told`]): none of what
/// another link told.
///
/// # Errors
///
/// When what was kept is there but can't be read.
pub fn told_over(state: &Path, link: i64) -> io::Result<HashMap<String, i64>> {
    let lines = lines_kept(&state.join(TOLD))?;
    let over = |line: &&Value| line.get("link").and_then(Value::as_i64) == Some(link);
    Ok((lines.iter().filter(over))
        .filter_map(|line| {
            let id = line.get("told").and_then(Value::as_str)?;
            Some((id.to_owned(), line.get("at").and_then(Value::as_i64)?))
        })
        .collect())
}
