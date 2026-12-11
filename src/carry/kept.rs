//! The carries this node ordered, as the person sees them: each line
//! `carries.jsonl` keeps (`carry::ordered`), with how it stands now,
//! judged from what the node itself sees rather than from anything the
//! session or its orchestrator says.
//!
//! A carry stands refused once its session writes a refusal since it was
//! ordered; carrying once the session leaves here, by a done file written
//! since or by ending; arrived once it runs on the machine it was carried
//! to as itself, as the carry's answer judges it, never by ending there
//! or by its quest going on there under another id, which the answer
//! fails; and back once it runs here again after leaving, or its quest
//! goes on here alone in a session begun since. Until any of those, it
//! stands ordered, and one that stands ordered or carrying
//! [`STUCK_AFTER`] after it was ordered stands stuck, saying why. The
//! node keeps no state of its own for it, so a node started afresh
//! judges each as it did before.
//!
//! One this machine's node carried on and saw fail stands failed,
//! naming the step, unless its session is seen where it went or back
//! here: the node keeps that as a line of its own beside the carry's
//! ([`failure`]), since nothing else it sees says it. Until 8 December
//! 2026 such a carry stood carrying, its session read as on its way for
//! an hour, and then stuck. That line keeps why the step failed, and a
//! second line of the node's says once it has told of the failure
//! ([`told_failed`]), so a node started again can tell of one a stop
//! left untold ([`untold`]).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs::{self, File};
use std::io;
use std::path::Path;
use std::time::Duration;

use serde_json::{Map, Value};

use super::{Arose, WHERE};
use crate::record::Session;

/// The kind of record a carry is in the daemon interface.
pub const KIND: &str = "carry";

/// How long a carry is shown after it was ordered.
pub const SHOWN_FOR: jiff::SignedDuration = jiff::SignedDuration::from_hours(24);

/// How long a carry may go without arriving before it stands stuck: a
/// carry takes a few minutes, its trees' bundles most of them.
pub const STUCK_AFTER: jiff::SignedDuration = jiff::SignedDuration::from_mins(30);

/// How far past this machine's clock a session's begun time may be and
/// still count: another machine's clock may run a little ahead, but a
/// time past this says nothing true of when, and would count the session
/// for every carry of its quest ordered before it.
pub const BEGUN_AHEAD: jiff::SignedDuration = jiff::SignedDuration::from_mins(5);

/// How a carry stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    /// Told to its session, which hasn't gone or refused yet.
    Ordered,
    /// Refused by its session, saying why.
    Refused(String),
    /// Gone from here, and not yet running where it was carried.
    Carrying,
    /// Running where it was carried.
    Arrived,
    /// Running here again, after it left.
    Back,
    /// Failed as this machine's node carried it on, at the step named,
    /// its session seen neither where it went nor back here.
    Failed(String),
    /// Neither arrived nor back [`STUCK_AFTER`] after it was ordered,
    /// saying how it stands instead.
    Stuck(String),
}

/// What the node sees of a carry's session since the carry was ordered.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Seen {
    /// Why it refused, when it wrote a refusal since.
    pub refused: Option<String>,
    /// Whether it wrote its done file here since, as a session leaving
    /// does.
    pub left: bool,
    /// The machine it runs on now, when it runs anywhere.
    pub runs_on: Option<String>,
    /// Each machine it is seen ended on: the record this node keeps of
    /// it ending here and one another machine's node told of it ending
    /// there may both say so, and neither masks the other.
    pub ended_on: BTreeSet<String>,
    /// The machines a session of its quest begun since the carry was
    /// ordered runs on now.
    pub quest_on: BTreeSet<String>,
}

/// Where the node sees sessions, by its own state, for judging carries.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sightings {
    /// Where each session seen running, or parked, runs, by its id.
    pub runs_on: HashMap<String, String>,
    /// Each machine each session seen ended last ran on, by its id.
    pub ended_on: HashMap<String, BTreeSet<String>>,
    /// Each machine a session of each quest runs, or is parked, on, and
    /// when that session was begun ([`begun`]), by the quest's id. A
    /// session not known to have begun when is never one of these.
    pub quest_on: HashMap<String, Vec<(String, i64)>>,
}

impl Sightings {
    /// `seen` of `kept`'s session with where the node sees it, and its
    /// quest, added. Only a session of its quest begun since the carry
    /// was ordered counts, so one already running on either side, or a
    /// carry naming no quest, says nothing of it. Its begun time is the
    /// clock of the machine it runs on, and the order's this one's, with
    /// no slack between them: the session a carry brings up begins once
    /// its trees' bundles land, minutes after the order, so seconds of
    /// skew never keep it out, and a slack would let in a sibling begun
    /// just before.
    #[must_use]
    pub fn seen(&self, kept: &Kept, seen: Seen) -> Seen {
        let session = kept.said("session");
        let ordered = kept.at.as_millisecond();
        let quest = kept.said("quest");
        let quest_on = self
            .quest_on
            .get(quest)
            .filter(|_| !quest.is_empty())
            .into_iter()
            .flatten()
            .filter(|(_, begun)| *begun >= ordered)
            .map(|(machine, _)| machine.clone())
            .collect();
        Seen {
            runs_on: self.runs_on.get(session).cloned(),
            ended_on: self.ended_on.get(session).cloned().unwrap_or_default(),
            quest_on,
            ..seen
        }
    }
}

/// When the pi session `id` was begun, in milliseconds since the epoch,
/// where it is a UUID of version 7, as pi names its sessions, whose first
/// 48 bits are that; none for any other id, one of another variant than
/// RFC 9562's included, since its first bits needn't be a time.
#[must_use]
pub fn begun(id: &str) -> Option<i64> {
    let shaped = id.split('-').map(str::len).eq([8, 4, 4, 4, 12]);
    let hex: String = id.split('-').collect();
    if !shaped || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let (version, variant) = (hex.as_bytes()[12], hex.as_bytes()[16]);
    if version != b'7' || !b"89abAB".contains(&variant) {
        return None;
    }
    i64::from_str_radix(&hex[..12], 16).ok()
}

/// A carry as kept: its id, when it was ordered, and its line.
#[derive(Debug, Clone, PartialEq)]
pub struct Kept {
    /// Its id, its session's and when it was ordered.
    pub id: String,
    /// When it was ordered.
    pub at: jiff::Timestamp,
    /// The line kept for it.
    pub line: Value,
}

impl Kept {
    /// The text of the field `name` its line holds, or nothing.
    #[must_use]
    pub fn said(&self, name: &str) -> &str {
        self.line.get(name).and_then(Value::as_str).unwrap_or("")
    }
}

/// The lines of `bytes` that are whole text, in order: one torn part way
/// into a letter, or holding a byte no letter has, is passed over, so it
/// is never read as some other line.
pub fn lines_of(bytes: &[u8]) -> impl Iterator<Item = &str> {
    bytes
        .split(|byte| *byte == b'\n')
        .filter_map(|line| std::str::from_utf8(line).ok())
}

/// Whether `file`, open to read, ends part way into a line, as a write
/// cut short leaves it; the next line kept then starts a line of its own.
///
/// # Errors
///
/// When the file can't be read.
pub fn cut_short(file: &mut File) -> io::Result<bool> {
    use std::io::{Read, Seek, SeekFrom};
    if file.metadata()?.len() == 0 {
        return Ok(false);
    }
    file.seek(SeekFrom::End(-1))?;
    let mut last = [0];
    file.read_exact(&mut last)?;
    Ok(last != *b"\n")
}

/// The carries `file` keeps that were ordered since `since`, newest
/// first.
///
/// # Errors
///
/// When the file is there but can't be read.
pub fn read(file: &Path, since: jiff::Timestamp) -> io::Result<Vec<Kept>> {
    Ok(carries(lines_kept(file)?, since))
}

/// The carries `file` keeps that were ordered since `since`, newest
/// first, as [`read`] reads them, and for each that this machine's
/// node kept as failed ([`failure`]), by its id, when the last such
/// line says it was said and where that same line says the failure
/// arose ([`FailedSaid`]). One whose line says no time that reads is
/// among the carries alone.
///
/// # Errors
///
/// When the file is there but can't be read.
pub fn read_failed(
    file: &Path,
    since: jiff::Timestamp,
) -> io::Result<(Vec<Kept>, BTreeMap<String, FailedSaid>)> {
    let lines = lines_kept(file)?;
    let said = last_failed(&lines);
    Ok((carries(lines, since), said))
}

/// What the last line a node kept of a carry's failure says
/// ([`failure`]): when it was said, and where the failure arose,
/// where the line says ([`arisen`]). A line a build before the word
/// kept says none, and so does one whose word is neither.
pub type FailedSaid = (jiff::Timestamp, Option<Arose>);

/// By the carry's id, what the last of the node's own lines among
/// `lines` that says it failed, and when, says ([`FailedSaid`]);
/// none of a carry whose last such line says no time that reads.
/// The word of where is that one line's own: an older line of the
/// same carry speaks for nothing once a later one is kept.
fn last_failed(lines: &[Value]) -> BTreeMap<String, FailedSaid> {
    let last: HashMap<&str, (&str, &Value)> = lines
        .iter()
        .filter(|line| line.get("session").is_none())
        .filter_map(|line| {
            let id = line.get(FAILED).and_then(Value::as_str)?;
            let said = line.get("said").and_then(Value::as_str)?;
            Some((id, (said, line)))
        })
        .collect();
    last.into_iter()
        .filter_map(|(id, (said, line))| {
            Some((id.to_owned(), (said.parse().ok()?, Arose::said(line))))
        })
        .collect()
}

/// The line `failure`, as [`failure`] makes it, saying besides where
/// the failure `arose`, where the node that keeps it can tell: the
/// field [`WHERE`], `here`, `there` or `unplaced`. It is left as it
/// was where the node can't tell. Only the node's look to ease its
/// machine
/// reads the word ([`read_failed`]); no carry as read holds it, so
/// nothing shown or told of a carry does.
#[must_use]
pub fn arisen(mut failure: Value, arose: Option<Arose>) -> Value {
    if let Some(arose) = arose {
        failure[WHERE] = Value::from(arose.name());
    }
    failure
}

/// Each whole line `file` keeps that reads, in order; none where the
/// file isn't there.
fn lines_kept(file: &Path) -> io::Result<Vec<Value>> {
    let bytes = match fs::read(file) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    // A line torn by a write cut short is passed over, though it end part
    // way into a letter.
    Ok(lines_of(&bytes)
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect())
}

/// The carries among `lines` that were ordered since `since`, newest
/// first, each saying the step it failed at where a line of the
/// node's own among them says so ([`failure`]), and the hold its
/// start was answered with where one does ([`started_there`]).
fn carries(lines: Vec<Value>, since: jiff::Timestamp) -> Vec<Kept> {
    let failed = failures(&lines);
    let there = said_of(&lines, STARTED, THERE);
    let mut kept: Vec<Kept> = lines
        .into_iter()
        .filter_map(|mut line| {
            let said = line.get("at").and_then(Value::as_str)?;
            let at: jiff::Timestamp = said.parse().ok()?;
            let session = line.get("session").and_then(Value::as_str)?;
            let id = format!("{session}:{said}");
            // Only the node's own line says a carry failed, never a
            // word of the carry's line, which its asker's words fill.
            let object = line.as_object_mut()?;
            object.remove(FAILED);
            if let Some(step) = failed.get(&id) {
                object.insert(FAILED.to_owned(), Value::from(step.as_str()));
            }
            object.remove(THERE);
            if let Some(held) = there.get(&id) {
                object.insert(THERE.to_owned(), Value::from(held.as_str()));
            }
            Some(Kept { id, at, line })
        })
        .filter(|kept| kept.at >= since)
        .collect();
    kept.sort_by_key(|one| std::cmp::Reverse(one.at));
    kept
}

/// The field of the node's own line that names the carry whose start
/// the machine it went to answered ([`started_there`]).
const STARTED: &str = "started";

/// The field that holds the hold a carry's start was answered with
/// where it went: on the node's own line ([`started_there`]) and on a
/// carry as read ([`read`]).
pub const THERE: &str = "there";

/// The line this machine's node keeps, beside the carries' own, once
/// the machine the carry `id` went to answered its session's start as
/// held there as `held`, said at `at`: what the node asks that
/// machine after, should the session never be seen to run there, kept
/// so a node started again asks the same. It holds no `session`, so a
/// reader of the carries, of any age, takes it for no carry.
#[must_use]
pub fn started_there(id: &str, held: &str, at: jiff::Timestamp) -> Value {
    serde_json::json!({ STARTED: id, THERE: held, "said": at.to_string() })
}

/// Who asked the carry `id`, as the last line of the node's own in
/// `file` that keeps a failure of it holds them ([`failure`]); none
/// where none does.
///
/// # Errors
///
/// When the file is there but can't be read.
pub fn asked_of(file: &Path, id: &str) -> io::Result<Option<Value>> {
    let lines = lines_kept(file)?;
    let own = |line: &&Value| line.get("session").is_none();
    let of_it = |line: &&Value| line.get(FAILED).and_then(Value::as_str) == Some(id);
    let mut kept = (lines.iter().filter(own).filter(of_it)).filter_map(|line| line.get(ASKED));
    Ok(kept.next_back().cloned())
}

/// The field of a line that says a carry failed: on the node's own
/// line ([`failure`]), the id of the carry; on a carry as read
/// ([`read`]), the step it failed at.
const FAILED: &str = "failed";

/// The line this machine's node keeps, beside the carries' own, once
/// the carry `id` it carried on failed at `step`, which said `why`,
/// said at `at`. It holds no `session`, so a reader of the carries,
/// of any age, takes it for no carry. Why is kept as the step said
/// it, its first and last [`WHY_KEPT`] characters where it is longer
/// than both, which is all a telling of it says once it is escaped
/// and cut: a node started again has it to say of a failure a stop
/// left untold ([`untold`]), and a failure kept with none, as one a
/// node kept before 9 December 2026, is told of by none. Where the
/// node hands `asked`, who asked the carry as it judged them while
/// the carry ran, the line keeps that too, as it is handed: a node
/// started again has it to start the session as
/// ([`Untold::asked`]), and until 9 December 2026 none was kept, so
/// such a node brought back the session of its own carry alone.
#[must_use]
pub fn failure(
    id: &str,
    (step, why): (&str, &str),
    asked: Option<Value>,
    at: jiff::Timestamp,
) -> Value {
    let most = 2 * WHY_KEPT;
    let long = why.chars().count();
    let why: String = if long > most {
        let (first, last) = (
            why.chars().take(WHY_KEPT),
            why.chars().skip(long - WHY_KEPT),
        );
        first.chain(last).collect()
    } else {
        why.to_owned()
    };
    let mut line =
        serde_json::json!({ FAILED: id, "step": step, "said": at.to_string(), WHY: why });
    if let Some(asked) = asked {
        line[ASKED] = asked;
    }
    line
}

/// The field of the node's own line that keeps who asked a carry
/// that failed, as the node judged them while it ran ([`failure`]).
/// No carry as read holds it ([`carries`]), so no client is shown it:
/// it is read off the record alone.
const ASKED: &str = "asked";

/// The field of the node's own line that keeps why a carry's step
/// failed, as the step said it ([`failure`]).
const WHY: &str = "why";

/// How many characters of why a step failed are kept from its start,
/// and as many from its end: twice what a telling says of it, which
/// cuts it from the middle once escaped.
const WHY_KEPT: usize = 2000;

/// The field of the node's own line that says it told of a failed
/// carry, naming the carry ([`told_failed`]).
const TOLD: &str = "told";

/// The line this machine's node keeps, beside the carries' own, once
/// it has told whoever answers for the failed carry `id` of it, or
/// found nobody to tell, said at `at`. It holds no `session`, so a
/// reader of the carries, of any age, takes it for no carry.
#[must_use]
pub fn told_failed(id: &str, at: jiff::Timestamp) -> Value {
    serde_json::json!({ TOLD: id, "said": at.to_string() })
}

/// The field of the node's own line that says a failed carry it told
/// of is owed more here, naming the carry ([`held_back`]).
const HELD: &str = "held";

/// The line this machine's node keeps, beside the carries' own, once
/// the start that would have brought the session of the failed carry
/// `id` back here was refused by the person's stop of agents' starts,
/// said at `at`: the carry is owed that start once the stop is let
/// go, so it reads as left untold again ([`untold`]) though whoever
/// answers for it was told it failed. It holds no `session`, so a
/// reader of the carries, of any age, takes it for no carry.
#[must_use]
pub fn held_back(id: &str, at: jiff::Timestamp) -> Value {
    serde_json::json!({ HELD: id, "said": at.to_string() })
}

/// The field of the node's own line that names a start a carry asked
/// which a link took and never answered ([`unanswered`]).
const UNANSWERED: &str = "unanswered";

/// The line this machine's node keeps, beside the carries' own, once
/// a start a carry asked under `name` went to a link that took it
/// and answered nothing, or was asked again where one had, said at
/// `at`: it may have begun where it went, whatever a later ask
/// under that name is answered, so a carry that began before then
/// counts a start under it as gone to a link ([`went_unanswered`]),
/// past the hour the node's memory holds the name. It holds no
/// `session`, so a reader of the carries, of any age, takes it for
/// no carry.
#[must_use]
pub fn unanswered(name: &str, at: jiff::Timestamp) -> Value {
    serde_json::json!({ UNANSWERED: name, "said": at.to_string() })
}

/// Whether a line of the node's own in `file`, said since `since`,
/// says a start under `name` went unanswered ([`unanswered`]). One
/// whose time doesn't read says nothing.
///
/// # Errors
///
/// When the file is there but can't be read.
pub fn went_unanswered(file: &Path, name: &str, since: jiff::Timestamp) -> io::Result<bool> {
    let lately = |line: &Value| {
        let said = line.get("said").and_then(Value::as_str);
        let said = said.and_then(|said| said.parse::<jiff::Timestamp>().ok());
        said.is_some_and(|said| said >= since)
    };
    let lines = lines_kept(file)?;
    let own = |line: &&Value| line.get("session").is_none();
    let of_it = |line: &&Value| line.get(UNANSWERED).and_then(Value::as_str) == Some(name);
    Ok(lines.iter().filter(own).filter(of_it).any(lately))
}

/// A carry this machine's node kept as failed, with why, and never
/// said it told of.
#[derive(Debug, Clone, PartialEq)]
pub struct Untold {
    /// The carry, as [`read`] reads it: the step it failed at with it.
    pub carry: Kept,
    /// When the node said it kept the failure, as its line says.
    pub said: String,
    /// Why the step failed, as the node kept it.
    pub why: String,
    /// Who asked the carry, as the node kept its judgement of them,
    /// word for word as the line holds it; none where it kept none.
    pub asked: Option<Value>,
    /// Whether it was told of and is owed a start here that the
    /// person's stop of agents' starts refused ([`held_back`]).
    pub held: bool,
}

/// The carries `file` keeps, ordered since `since`, that this
/// machine's node kept as failed with why ([`failure`]) and of which
/// no line says it told ([`told_failed`]), newest first: what a node
/// stopped between keeping a failure and telling of it leaves, and
/// what one still doing its part of a failed carry holds meanwhile.
/// One told of and then kept as owed a start here
/// ([`held_back`]) is among them again, marked so, until a line
/// says it was told once more.
///
/// # Errors
///
/// When the file is there but can't be read.
pub fn untold(file: &Path, since: jiff::Timestamp) -> io::Result<Vec<Untold>> {
    let lines = lines_kept(file)?;
    let own = |line: &&Value| line.get("session").is_none();
    // In the file's order: a failure kept after a telling is owed one
    // of its own, as when the machine a carry went to answers later
    // that nothing began there.
    let mut owed: HashMap<String, Failed> = HashMap::new();
    // The last failure kept of each, told of or not, which one held
    // back since is owed by.
    let mut failures: HashMap<String, Failed> = HashMap::new();
    for line in lines.iter().filter(own) {
        if let Some(told) = line.get(TOLD).and_then(Value::as_str) {
            owed.remove(told);
        }
        let held = line.get(HELD).and_then(Value::as_str);
        if let Some((id, failed)) = held.and_then(|id| Some((id, failures.get(id)?))) {
            owed.insert(id.to_owned(), (failed.0.clone(), true));
        }
        let failed = line.get(FAILED).and_then(Value::as_str);
        let why = line.get(WHY).and_then(Value::as_str);
        if let (Some(id), Some(why)) = (failed, why) {
            let said = line.get("said").and_then(Value::as_str).unwrap_or_default();
            let asked = line.get(ASKED).cloned();
            let failed = ((said.to_owned(), why.to_owned(), asked), false);
            failures.insert(id.to_owned(), failed.clone());
            owed.insert(id.to_owned(), failed);
        }
    }
    Ok(carries(lines, since)
        .into_iter()
        .filter_map(|carry| {
            let ((said, why, asked), held) = owed.get(&carry.id)?.clone();
            Some(Untold {
                carry,
                said,
                why,
                asked,
                held,
            })
        })
        .collect())
}

/// What a failure's line keeps for [`untold`]: when it was said, why,
/// and who asked the carry; and whether it was held back since.
type Failed = ((String, String, Option<Value>), bool);

/// The step each carry failed at, by its id, as the node's own lines
/// among `lines` say ([`failure`]): the last said of each.
fn failures(lines: &[Value]) -> HashMap<String, String> {
    said_of(lines, FAILED, "step")
}

/// What the node's own lines among `lines` that name a carry in their
/// field `names` say in their field `says`, by the carry's id: the
/// last said of each.
fn said_of(lines: &[Value], names: &str, says: &str) -> HashMap<String, String> {
    lines
        .iter()
        .filter(|line| line.get("session").is_none())
        .filter_map(|line| {
            let id = line.get(names).and_then(Value::as_str)?;
            let said = line.get(says).and_then(Value::as_str)?;
            Some((id.to_owned(), said.to_owned()))
        })
        .collect()
}

/// The step `kept` failed at as this machine's node carried it on,
/// where it kept that ([`failure`]).
#[must_use]
pub fn failed_at(kept: &Kept) -> Option<&str> {
    kept.line.get(FAILED).and_then(Value::as_str)
}

/// Whether `kept` is shown at `since`: ordered since, or settled since,
/// so what its settling came to is seen for a day after it, as it is
/// settled only a day after it was ordered (`carry::settle`).
#[must_use]
pub fn shown(kept: &Kept, since: jiff::Timestamp) -> bool {
    let settled = kept
        .line
        .get("settle")
        .and_then(|settle| settle.get("at"))
        .and_then(Value::as_str)
        .and_then(|at| at.parse::<jiff::Timestamp>().ok());
    kept.at >= since || settled.is_some_and(|at| at >= since)
}

/// How `kept` stands, by what was `seen` of its session, however long it
/// has taken: never stuck, as settling and a session's end judge it. A
/// refusal says it whatever else is seen, since the session stayed to
/// write it. Where its session runs says it next; where it runs nowhere,
/// its quest going on here alone in a new session says it came back.
/// It arrives only by running on `to` as itself, as the carry's answer
/// judges it: ended there, or its quest there under another id, the
/// answer fails, so neither stands arrived here either. One the node
/// kept as failed ([`failed_at`]) stands so wherever else it would
/// stand ordered, carrying or back by its quest alone: where its
/// session runs still says it first, since a step may fail after its
/// session started where it went, and one started again here is back.
#[must_use]
pub fn standing(kept: &Kept, seen: &Seen) -> State {
    if let Some(why) = &seen.refused {
        return State::Refused(why.clone());
    }
    let (from, to) = (kept.said("from"), kept.said("to"));
    match seen.runs_on.as_deref() {
        Some(machine) if machine == to => State::Arrived,
        Some(machine) if machine == from && seen.left => State::Back,
        // Running on a machine that is neither, it is away, whatever
        // its node kept of the carry that took it: failed, it would be
        // held as away no longer and could be opened here beside it.
        Some(machine) if machine != from => State::Carrying,
        _ if failed_at(kept).is_some() => {
            State::Failed(failed_at(kept).unwrap_or_default().to_owned())
        }
        Some(machine) if machine == from => State::Ordered,
        None if seen.quest_on.contains(from) && !seen.quest_on.contains(to) => State::Back,
        // Gone from here, and not yet seen where it went.
        Some(_) | None => State::Carrying,
    }
}

/// How `kept` stands at `now`, as the person reads it: as
/// [`standing`] says, but stuck, saying why, where it still stands
/// ordered or carrying [`STUCK_AFTER`] after it was ordered. One settled
/// was judged arrived to settle, so it stands arrived after, as settling
/// takes it, though its session runs nowhere now, until it is seen back.
#[must_use]
pub fn judged(kept: &Kept, seen: &Seen, now: jiff::Timestamp) -> State {
    let state = match standing(kept, seen) {
        State::Carrying | State::Failed(_) if kept.line.get("settle").is_some() => State::Arrived,
        state => state,
    };
    let waiting = matches!(state, State::Ordered | State::Carrying);
    if !waiting || now.duration_since(kept.at) < STUCK_AFTER {
        return state;
    }
    let (from, to) = (kept.said("from"), kept.said("to"));
    let minutes = STUCK_AFTER.as_mins();
    State::Stuck(match seen.runs_on.as_deref() {
        Some(machine) if machine == from => {
            format!("still running on {from} {minutes} minutes after it was ordered")
        }
        Some(machine) => format!("running on {machine}, not on {to}, where it was carried"),
        None if seen.ended_on.contains(to) => {
            format!("ended on {to}, not running there, {minutes} minutes after it was ordered")
        }
        None if seen.quest_on.contains(to) => format!(
            "its quest running on {to} under another session, not it, {minutes} minutes after \
             it was ordered"
        ),
        None => format!(
            "neither it nor its quest seen running on {to} {minutes} minutes after it was \
             ordered"
        ),
    })
}

/// The fields of a kept line the person reads, with what settling its
/// carry came to once it settled. Its chain and asker stay in the file,
/// which proves them.
const READ: [&str; 9] = [
    "at", "by", "session", "address", "quest", "from", "to", "why", "settle",
];

/// What a carry's record says: what was kept of it that the person
/// reads, and how it stands, with why it was refused when it was.
#[must_use]
pub fn fields(kept: &Kept, state: &State) -> Value {
    let mut fields: Map<String, Value> = READ
        .iter()
        .filter_map(|name| Some(((*name).to_owned(), kept.line.get(*name)?.clone())))
        .collect();
    let stands = match state {
        State::Ordered => "ordered",
        State::Refused(why) => {
            fields.insert("refused".to_owned(), Value::from(why.as_str()));
            "refused"
        }
        State::Carrying => "carrying",
        State::Arrived => "arrived",
        State::Back => "back",
        State::Failed(step) => {
            fields.insert(FAILED.to_owned(), Value::from(step.as_str()));
            "failed"
        }
        State::Stuck(why) => {
            fields.insert("stuck".to_owned(), Value::from(why.as_str()));
            "stuck"
        }
    };
    fields.insert("state".to_owned(), Value::from(stands));
    Value::Object(fields)
}

/// The most carries a node tells another machine's of at once.
pub const MOST_TOLD: usize = 200;

/// The most bytes the carries a node tells another machine's of may come
/// to, as JSON.
pub const MOST_TOLD_BYTES: usize = 256 << 10;

/// `kept` as told to the node of another machine, so the person sees it
/// from there: what the person reads of it, with whether its session
/// refused, saying why, and whether it left, as only this machine's
/// handover shows. How it stands the other machine judges for itself,
/// from the sessions it sees.
#[must_use]
pub fn told(kept: &Kept, refused: Option<&str>, left: bool) -> Value {
    let mut told: Map<String, Value> = READ
        .iter()
        .filter_map(|name| Some(((*name).to_owned(), kept.line.get(*name)?.clone())))
        .collect();
    if let Some(why) = refused {
        told.insert("refused".to_owned(), Value::from(why));
    }
    told.insert("left".to_owned(), Value::from(left));
    Value::Object(told)
}

/// The newest of `told`, given newest first, that fit what one machine
/// tells another: at most [`MOST_TOLD`], coming to at most
/// [`MOST_TOLD_BYTES`].
#[must_use]
pub fn bounded(mut told: Vec<Value>) -> Vec<Value> {
    told.truncate(MOST_TOLD);
    while fits(&told).is_err() {
        told.pop();
    }
    told
}

/// Whether `told` is within what one machine tells another of its
/// carries.
///
/// # Errors
///
/// Why not: too many, or too many bytes.
pub fn fits(told: &[Value]) -> Result<(), String> {
    if told.len() > MOST_TOLD {
        return Err(format!(
            "it tells of {} carries, more than the {MOST_TOLD} a machine may at once",
            told.len()
        ));
    }
    let bytes = serde_json::to_vec(told).map_or(usize::MAX, |json| json.len());
    if bytes > MOST_TOLD_BYTES {
        return Err(format!(
            "its carries come to {bytes} bytes, more than the {MOST_TOLD_BYTES} a machine may \
             tell at once"
        ));
    }
    Ok(())
}

/// A carry another machine's node told of, as [`told`] says it, with what
/// that machine saw of its session: none where it names no session or
/// time.
#[must_use]
pub fn heard(told: &Value) -> Option<(Kept, Seen)> {
    let said = told.get("at").and_then(Value::as_str)?;
    let at: jiff::Timestamp = said.parse().ok()?;
    let session = told.get("session").and_then(Value::as_str)?;
    let seen = Seen {
        refused: told
            .get("refused")
            .and_then(Value::as_str)
            .map(str::to_owned),
        left: told.get("left").and_then(Value::as_bool).unwrap_or(false),
        ..Seen::default()
    };
    // What another machine tells is its own word, as a carry's own
    // line is its asker's: neither says a carry failed ([`read`]).
    let mut line = told.clone();
    if let Some(told) = line.as_object_mut() {
        told.remove(FAILED);
    }
    let id = format!("{session}:{said}");
    Some((Kept { id, at, line }, seen))
}

/// The most lines one answer keeps ([`asked`]), of the sessions it
/// names first: more than a quest usually runs on one machine, and
/// few enough that no machine's answer, which is its own word of
/// sessions it says itself, crowds this node's own carries out of
/// what it tells ([`MOST_TOLD`]).
pub const ASKED_EACH: usize = 16;

/// The lines a node keeps of a carry it asked another machine's node
/// to make, as the person's carry of a quest does where its sessions
/// run there, once that node's `answer` says it carried: one for each
/// session the answer names by address that this node saw living on
/// `from` in `quest` itself, among `sessions` as it stood when it
/// asked, timed `at`, when the answer came.
///
/// What a machine answers is its own word, so nothing of a line is
/// taken from it but which addresses went. The session's id is the
/// one this node holds it under, and `to` the machine the person's
/// ask named, whatever the answer names; so no answer makes a session
/// of another machine, or one this node never saw there, read as
/// carried. An address two sessions went by there keeps no line,
/// since which went can't be told, nor does a session whose presence
/// doesn't name the id it is held under, or held under none, nor any
/// the answer names past its first [`ASKED_EACH`].
#[must_use]
pub fn asked(
    sessions: &[Session],
    answer: &Value,
    (quest, from, to): (&str, &str, &str),
    at: jiff::Timestamp,
) -> Vec<Value> {
    let seen = |session: &&Session| {
        session.machine == from
            && session.quest.as_deref() == Some(quest)
            && (super::runs(session) || super::parked(session, None))
    };
    let named = answer.get("sessions").and_then(Value::as_array);
    let named = named.into_iter().flatten();
    let named = named.take(ASKED_EACH);
    let named = named.filter_map(|arrived| arrived.get("address")?.as_str());
    let mut kept: Vec<Value> = Vec::new();
    for address in named {
        let going_by = |session: &&Session| session.address.eq_ignore_ascii_case(address);
        let mut there = sessions.iter().filter(seen).filter(going_by);
        let (Some(session), None) = (there.next(), there.next()) else {
            continue;
        };
        let its_own = super::session_id(session) == Some(session.id.as_str());
        let again = kept.iter().any(|line| line["session"] == session.id);
        if session.id.is_empty() || !its_own || again {
            continue;
        }
        kept.push(serde_json::json!({
            "at": at.to_string(), "by": "person", "session": session.id,
            "address": session.address, "quest": quest, "from": from, "to": to,
        }));
    }
    kept
}

/// Keeps `lines`, those of a carry asked ([`asked`]), in `file` after
/// those it holds, each added in one write as a carry ordered is, and
/// then lets go of each line it holds that is timed before `since` or
/// is no line with a time, and of all but the newest [`MOST_TOLD`]:
/// none older is told, nor more at once, so the file grows no further
/// than a day's telling reads. The lines are added first, so one that
/// was kept before any was let go is kept still where none can be,
/// which the log says. One keeping is made at a time, under a lock on
/// a file of its own that holds between two nodes given one folder
/// too; it waits on that lock, a minute at most
/// ([`super::settle::LOCK_WAITED_APART`]), and on the disk, so a node
/// keeps off its loop. Where the lock can't be had, or another held
/// it each time it was asked for through that minute, the lines are
/// added without it, as they were before any was let go, and none is
/// let go. A keeping that holds the lock and had read the file to
/// write it again before they were added then writes over them, which
/// one stopped part way for over that minute does as it goes on. The
/// log says they went without the lock, naming its file.
///
/// # Errors
///
/// When a line can't be added to the file.
pub fn keep_asked(file: &Path, lines: &[Value], since: jiff::Timestamp) -> io::Result<()> {
    keep_asked_within(file, lines, since, super::settle::LOCK_WAITED_APART)
}

/// Keeps as [`keep_asked`] does, waiting on the lock `waited` at most.
fn keep_asked_within(
    file: &Path,
    lines: &[Value],
    since: jiff::Timestamp,
    waited: Duration,
) -> io::Result<()> {
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    // A file of its own, since letting go replaces the lines'.
    let lock = file.with_extension("jsonl.lock");
    let keeping = super::settle::locked(&lock, waited);
    for line in lines {
        super::ordered::keep_as_it_stands(file, line)?;
    }
    let shown = file.display();
    match keeping {
        Ok(_keeping) => {
            if let Err(error) = let_go_asked(file, since) {
                said!(
                    "the carries asked in {shown} are kept, but those no longer told \
                     couldn't be let go: {error}"
                );
            }
        }
        // Unlocked, another's keeping might be written over, so none
        // is let go.
        Err(error) => said!(
            "the carries asked in {shown} are added without their lock {}, so none no \
             longer told is let go: {error}",
            lock.display()
        ),
    }
    Ok(())
}

/// Writes `file`, the carries asked, again without the lines timed
/// before `since` or that are no line with a time, and with only its
/// newest [`MOST_TOLD`], where any is to go. It is written whole
/// beside itself, synced and put in its place, as the settles are
/// ([`super::settle::put_whole`]), so a node or a machine stopped
/// part way leaves the lines it held or the new, never half.
fn let_go_asked(file: &Path, since: jiff::Timestamp) -> io::Result<()> {
    let held = fs::read(file)?;
    let fresh = |line: &&str| {
        let line: Option<Value> = serde_json::from_str(line).ok();
        let at = line.as_ref().and_then(|line| line.get("at")?.as_str());
        let at = at.and_then(|at| at.parse::<jiff::Timestamp>().ok());
        at.is_some_and(|at| at >= since)
    };
    let kept: Vec<&str> = lines_of(&held).filter(fresh).collect();
    let past = kept.len().saturating_sub(MOST_TOLD);
    let mut whole = kept[past..].join("\n");
    if !whole.is_empty() {
        whole.push('\n');
    }
    if whole.as_bytes() == held {
        return Ok(());
    }
    super::settle::put_whole(file, whole.as_bytes())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::Path;

    use serde_json::{Value, json};

    use super::{
        ASKED_EACH, Kept, MOST_TOLD, MOST_TOLD_BYTES, STUCK_AFTER, Seen, Session, Sightings, State,
        asked, begun, bounded, fields, fits, heard, judged, keep_asked, read, shown, standing,
        told,
    };
    use crate::carry::{Arrived, Carried, Stood};

    /// A session of HARBOR's quest as a node holds it: under `id`,
    /// going by `address` on `machine`, standing as `state` says.
    fn held(id: &str, address: &str, machine: &str, state: &str) -> Session {
        serde_json::from_value(json!({
            "id": id, "address": address, "machine": machine, "groups": [],
            "state": state, "quest": "QEST-20261115-HARBOR",
            "at": "2026-11-15T20:00:00Z", "presence": {"session": id},
        }))
        .expect("a session")
    }

    /// What a node answers as it carried the sessions going by each of
    /// `addresses` to osprey, in the shape it is sent.
    fn carried(addresses: &[&str]) -> Value {
        let arrived = |address: &&str| Arrived {
            session: "s-wharf".to_owned(),
            address: (*address).to_owned(),
            held: "h1".to_owned(),
            attach: Vec::new(),
        };
        serde_json::to_value(Carried {
            step: "carried",
            state: Stood::Done,
            machine: "osprey".to_owned(),
            sessions: addresses.iter().map(arrived).collect(),
            skipped: Vec::new(),
            handed: Vec::new(),
            ms: 1,
            steps: Vec::new(),
        })
        .expect("an answer is JSON")
    }

    // Row 26 (259FDF08 58720a7f): a carry this node asks of another
    // machine's node left no line here, so nothing it told of said a
    // session carried off a room had moved. What a room answers is its
    // word, so a line is kept only of a session this node saw there.
    #[test]
    fn a_carry_asked_of_another_machine_keeps_a_line_of_each_session_seen_there() {
        let quest = "QEST-20261115-HARBOR";
        let at: jiff::Timestamp = "2026-11-15T20:05:00Z".parse().expect("a time");
        let mut parked = held("s-quay", "QUAY", "tern", "ended");
        parked.presence = json!({"session": "s-quay", "state": "parked"}).into();
        let mut unnamed = held("s-jetty", "JETTY", "tern", "idle");
        unnamed.presence = json!({}).into();
        let mut others = held("s-pier", "PIER", "tern", "busy");
        others.quest = Some("QEST-20261107-OTHERS".to_owned());
        let mut renamed = held("s-mole", "MOLE", "tern", "idle");
        renamed.presence = json!({"session": "s-harbour"}).into();
        // Its presence names the id it is held under, which is none.
        let nameless = held("", "BUOY", "tern", "idle");
        let seen = [
            held("s-harbour", "HARBOR", "tern", "busy"),
            parked,
            // None of these may tern's answer say went: one on another
            // machine, of another quest or ended; two under one
            // address; one whose presence names no id, or another than
            // it is held under; and one held under no id.
            unnamed,
            held("s-wharf", "WHARF", "kestrel", "busy"),
            others,
            held("s-gone", "GONE", "tern", "ended"),
            held("s-twin", "TWIN", "tern", "busy"),
            held("s-twain", "TWIN", "tern", "idle"),
            renamed,
            nameless,
        ];
        let mut answer = carried(&[
            "harbor", "QUAY", "JETTY", "WHARF", "PIER", "GONE", "TWIN", "MOLE", "BUOY", "GHOST",
            "HARBOR",
        ]);
        // An answer sends no id today; one it came to give is not this
        // node's own.
        assert!(answer["sessions"][0].get("session").is_none());
        answer["sessions"][0]["session"] = json!("s-wharf");
        let line = |session: &str, address: &str| {
            json!({
                "at": "2026-11-15T20:05:00Z", "by": "person", "session": session,
                "address": address, "quest": quest, "from": "tern", "to": "wren",
            })
        };
        assert_eq!(
            asked(&seen, &answer, (quest, "tern", "wren"), at),
            [line("s-harbour", "HARBOR"), line("s-quay", "QUAY")],
            "one a session seen living there, once, by this node's own id and address, to \
             the machine asked for"
        );
        let unshaped = json!({"sessions": "HARBOR"});
        for answer in [carried(&[]), unshaped] {
            assert_eq!(
                asked(&seen, &answer, (quest, "tern", "wren"), at),
                Vec::<Value>::new(),
                "none where the answer names none: {answer}"
            );
        }
    }

    // A machine says its own sessions, and its answer is its own word,
    // so without a bound one answer could crowd this node's own carries
    // out of what it tells for a day.
    #[test]
    fn a_carry_asked_keeps_a_line_of_its_answers_first_sessions_only() {
        let quest = "QEST-20261115-HARBOR";
        let at: jiff::Timestamp = "2026-11-15T20:05:00Z".parse().expect("a time");
        let addresses: Vec<String> = (0..=ASKED_EACH)
            .map(|one| format!("LANE{one:02}"))
            .collect();
        let seen: Vec<Session> = addresses
            .iter()
            .map(|address| held(&format!("s-{address}"), address, "tern", "busy"))
            .collect();
        // The first it names is one this node never saw there.
        let mut named = vec!["GHOST"];
        named.extend(addresses.iter().map(String::as_str));
        let lines = asked(&seen, &carried(&named), (quest, "tern", "wren"), at);
        let kept: Vec<&str> = lines
            .iter()
            .filter_map(|line| line["address"].as_str())
            .collect();
        assert_eq!(
            kept,
            named[1..ASKED_EACH],
            "of those among the first it names, seen or not, and of none past them"
        );
    }

    /// The line kept of a carry asked of tern that took `session` to
    /// wren, timed `at`.
    fn asked_at(session: &str, at: jiff::Timestamp) -> Value {
        json!({
            "at": at.to_string(), "by": "person", "session": session, "address": "HARBOR",
            "quest": "QEST-20261115-HARBOR", "from": "tern", "to": "wren",
        })
    }

    /// The session each line of `file` names, in its order, one that is
    /// no line of a carry naming none.
    fn sessions_kept(file: &Path) -> Vec<String> {
        let kept = fs::read(file).expect("the file reads");
        let kept = String::from_utf8_lossy(&kept);
        let session = |line: &str| {
            let line: Option<Value> = serde_json::from_str(line).ok();
            line.and_then(|line| Some(line.get("session")?.as_str()?.to_owned()))
        };
        kept.lines()
            .map(|line| session(line).unwrap_or_default())
            .collect()
    }

    // #955's follow-up (259FDF08 ab702082): the file of the carries
    // asked only grew, though no line of it is told past a day.
    #[test]
    fn the_lines_of_carries_asked_over_a_day_ago_go_as_more_are_kept() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("state").join("carries-asked.jsonl");
        let now: jiff::Timestamp = "2026-11-15T20:00:00Z".parse().expect("a time");
        let ago = |hours: i64| now - jiff::SignedDuration::from_hours(hours);
        let since = ago(24);
        keep_asked(&file, &[asked_at("s-day", ago(23))], since).expect("kept where no file was");
        // Before it, one kept over a day ago, one kept as the day
        // told began, a line torn inside a letter and three whole lines
        // that tell no time; after it, one a write cut short, ending no
        // line.
        let (old, edge) = (asked_at("s-old", ago(25)), asked_at("s-edge", since));
        let held = fs::read_to_string(&file).expect("the line kept");
        let mut lines = format!("{old}\n{edge}\n").into_bytes();
        lines.extend_from_slice(b"{\"at\": \"\xE2\n");
        let untimed = [
            json!({"session": "s-untimed"}),
            json!({"at": "soon", "session": "s-soon"}),
            json!({"at": 7, "session": "s-seven"}),
        ];
        lines.extend(
            untimed
                .iter()
                .flat_map(|line| format!("{line}\n").into_bytes()),
        );
        lines.extend_from_slice(held.as_bytes());
        lines.extend_from_slice(b"{\"at\": \"2026");
        fs::write(&file, lines).expect("the older lines");
        keep_asked(&file, &[asked_at("s-new", now)], since).expect("kept after those held");
        assert_eq!(
            sessions_kept(&file),
            ["s-edge", "s-day", "s-new"],
            "those of the day told stay, and the old, the torn and the untimed go"
        );
        let aside = file.with_extension("jsonl.new");
        assert!(!aside.exists(), "and nothing is left beside it");
    }

    // The councils on this change: letting lines go must never cost
    // the one being kept, which the bare append it follows kept though
    // its folder took no new file. Only a failure to clear the way
    // for writing aside is played here; one part way through writing
    // wants a disk that fills.
    #[test]
    fn a_line_of_a_carry_asked_is_kept_though_none_can_be_let_go() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("carries-asked.jsonl");
        let now: jiff::Timestamp = "2026-11-15T20:00:00Z".parse().expect("a time");
        let since = now - jiff::SignedDuration::from_hours(24);
        let day = asked_at("s-day", now);
        fs::write(&file, format!("{day}\n")).expect("a line of the last day");
        // A folder stands where the lines are written again, which a
        // keeping can't take away.
        let aside = file.with_extension("jsonl.new");
        fs::create_dir(&aside).expect("a folder in the way");
        let unsaid = || {
            let said = crate::lines::said();
            !said.iter().any(|line| line.contains("couldn't be let go"))
        };
        keep_asked(&file, &[asked_at("s-next", now)], since).expect("kept after it");
        assert!(
            fs::symlink_metadata(&aside).is_ok() && unsaid(),
            "with none to let go the file isn't written again"
        );
        // One kept over a day ago is to go, and can't.
        let old = asked_at("s-old", now - jiff::SignedDuration::from_hours(25));
        let held = fs::read_to_string(&file).expect("the lines kept");
        fs::write(&file, format!("{held}{old}\n")).expect("an old line after them");
        keep_asked(&file, &[asked_at("s-new", now)], since).expect("it is kept all the same");
        assert_eq!(
            sessions_kept(&file),
            ["s-day", "s-next", "s-old", "s-new"],
            "added after what was held, which stays"
        );
        assert!(aside.is_dir(), "the folder in the way stays");
        let said = crate::lines::said();
        assert!(!unsaid(), "and the log says none was let go: {said:?}");
    }

    // The third council: where the lock can't be had the line is added
    // as the bare append added it, and none is let go without it.
    #[test]
    fn a_line_of_a_carry_asked_is_added_though_its_lock_cant_be_had() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("carries-asked.jsonl");
        let now: jiff::Timestamp = "2026-11-15T20:00:00Z".parse().expect("a time");
        let since = now - jiff::SignedDuration::from_hours(24);
        let old = asked_at("s-old", now - jiff::SignedDuration::from_hours(25));
        fs::write(&file, format!("{old}\n")).expect("a line kept over a day ago");
        let lock = file.with_extension("jsonl.lock");
        fs::create_dir(&lock).expect("a folder where its lock is");
        // A link where the file would be written again stays, as it
        // isn't.
        let aside = file.with_extension("jsonl.new");
        let nowhere = dir.path().join("gone").join("aside");
        std::os::unix::fs::symlink(nowhere, &aside).expect("a link in the way");
        keep_asked(&file, &[asked_at("s-new", now)], since).expect("it is added all the same");
        assert_eq!(
            sessions_kept(&file),
            ["s-old", "s-new"],
            "added after what was held, of which none is let go"
        );
        assert!(
            fs::symlink_metadata(&aside).is_ok(),
            "the file isn't written again"
        );
        let said = crate::lines::said();
        let line = format!(" are added without their lock {}, ", lock.display());
        let said_so = said.iter().any(|said| said.contains(&line));
        assert!(said_so, "and the log says so, naming its file: {said:?}");
    }

    // KP0L6A (8f6a71cc): the wait on the lock had no bound, so one
    // stuck holding it held each keeping after it for as long.
    #[test]
    fn a_line_of_a_carry_asked_waits_on_its_lock_only_a_while() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("carries-asked.jsonl");
        let now: jiff::Timestamp = "2026-11-15T20:00:00Z".parse().expect("a time");
        let since = now - jiff::SignedDuration::from_hours(24);
        let old = asked_at("s-old", now - jiff::SignedDuration::from_hours(25));
        fs::write(&file, format!("{old}\n")).expect("a line kept over a day ago");
        let lock = file.with_extension("jsonl.lock");
        let held = fs::File::create(&lock).expect("its lock");
        held.lock().expect("another keeping holds it");

        let (done, kept) = std::sync::mpsc::channel();
        let keeping = std::thread::spawn({
            let file = file.clone();
            move || {
                let short = std::time::Duration::from_millis(50);
                let line = [asked_at("s-new", now)];
                let kept = super::keep_asked_within(&file, &line, since, short);
                done.send((kept.is_ok(), crate::lines::said()))
            }
        });
        let waited = kept.recv_timeout(std::time::Duration::from_secs(30));
        // A keeping as the node makes it waits on, past a few seconds.
        let (done, next) = std::sync::mpsc::channel();
        let keeping_on = std::thread::spawn({
            let file = file.clone();
            move || done.send(keep_asked(&file, &[asked_at("s-next", now)], since).is_ok())
        });
        let still = next.recv_timeout(std::time::Duration::from_secs(4));
        let meanwhile = sessions_kept(&file);
        // One waiting on it still goes on as its holder lets go.
        drop(held);
        drop(keeping);

        let (added, said) = waited.expect("it waits on its lock only as long as it may");
        assert!(added, "it is added all the same");
        assert_eq!(
            meanwhile,
            ["s-old", "s-new"],
            "added after what was held, of which none is let go"
        );
        let line = format!(" are added without their lock {}, ", lock.display());
        let said_so = said.iter().any(|said| said.contains(&line));
        assert!(said_so, "and the log says so, naming its file: {said:?}");
        let waiting = Err(std::sync::mpsc::RecvTimeoutError::Timeout);
        assert_eq!(still, waiting, "the node's own keeping still waits");
        let patience = std::time::Duration::from_secs(30);
        let kept = next.recv_timeout(patience).expect("let go, it keeps");
        assert!(kept, "its line is kept under the lock");
        let heard = keeping_on.join().expect("the keeping ends");
        heard.expect("and its word is heard");
        assert_eq!(
            sessions_kept(&file),
            ["s-new", "s-next"],
            "and the old let go"
        );
    }

    // The same ruling: the file was written again through whatever
    // stood where it is set aside, a link too, and with a new file's
    // mode whatever its own.
    #[test]
    fn the_carries_asked_are_written_again_through_no_link_and_keep_their_mode() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("carries-asked.jsonl");
        let now: jiff::Timestamp = "2026-11-15T20:00:00Z".parse().expect("a time");
        let since = now - jiff::SignedDuration::from_hours(24);
        let old = asked_at("s-old", now - jiff::SignedDuration::from_hours(25));
        fs::write(&file, format!("{old}\n")).expect("a line kept over a day ago");
        fs::set_permissions(&file, fs::Permissions::from_mode(0o604)).expect("its mode");
        // A link to another's file stands where it is set aside.
        let other = dir.path().join("anothers");
        fs::write(&other, "untouched").expect("another's file");
        let aside = file.with_extension("jsonl.new");
        std::os::unix::fs::symlink(&other, &aside).expect("a link in the way");

        keep_asked(&file, &[asked_at("s-new", now)], since).expect("it is kept");

        let others = fs::read_to_string(&other).expect("another's file reads");
        assert_eq!(others, "untouched", "nothing is written through the link");
        let kept = fs::symlink_metadata(&file).expect("the file stands");
        assert!(kept.is_file(), "and no link is put in the file's place");
        assert_eq!(sessions_kept(&file), ["s-new"], "it is written again");
        assert_eq!(kept.permissions().mode() & 0o777, 0o604, "with its mode");
        assert!(
            fs::symlink_metadata(&aside).is_err(),
            "and nothing is left aside"
        );
    }

    // The councils on this change: kept at once from eight threads, as
    // a node's carries answered together are, each with an old line to
    // let go so the file is written again at every one, each line is
    // kept, and once.
    #[test]
    fn the_carries_asked_kept_at_once_lose_no_line() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("carries-asked.jsonl");
        let now: jiff::Timestamp = "2026-11-15T20:00:00Z".parse().expect("a time");
        let since = now - jiff::SignedDuration::from_hours(24);
        let old = asked_at("t-old", now - jiff::SignedDuration::from_hours(25));
        let begin = std::sync::Arc::new(std::sync::Barrier::new(8));
        let keeping = |thread: usize| {
            let (file, old, begin) = (file.clone(), old.clone(), begin.clone());
            std::thread::spawn(move || {
                begin.wait();
                for one in 0..10 {
                    let line = asked_at(&format!("t-{thread}-{one}"), now);
                    let lines = [old.clone(), line];
                    keep_asked(&file, &lines, since).expect("kept beside the others");
                }
            })
        };
        let threads: Vec<_> = (0..8).map(keeping).collect();
        for thread in threads {
            thread.join().expect("its keeping ends whole");
        }
        let kept = sessions_kept(&file);
        let apart: BTreeSet<&String> = kept.iter().collect();
        assert_eq!(
            (kept.len(), apart.len()),
            (80, 80),
            "the old go, and none is lost to another's keeping or kept twice: {kept:?}"
        );
    }

    // The same follow-up: no more are told at once than the bound, so
    // the file keeps no more, however many carries a day asks.
    #[test]
    fn no_more_lines_of_carries_asked_are_kept_than_are_told_at_once() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("carries-asked.jsonl");
        let now: jiff::Timestamp = "2026-11-15T20:00:00Z".parse().expect("a time");
        let since = now - jiff::SignedDuration::from_hours(24);
        let full: Vec<Value> = (0..MOST_TOLD)
            .map(|one| asked_at(&format!("s-{one}"), now))
            .collect();
        keep_asked(&file, &full, since).expect("as many as are told");
        let more = [asked_at("s-a", now), asked_at("s-b", now)];
        keep_asked(&file, &more, since).expect("two more");
        let kept = sessions_kept(&file);
        assert_eq!(kept.len(), MOST_TOLD, "no more than are told at once");
        assert_eq!(
            (&kept[0][..], &kept[MOST_TOLD - 2..]),
            ("s-2", &["s-a".to_owned(), "s-b".to_owned()][..]),
            "the two oldest go, and the newest are kept last"
        );
    }

    /// HARBOR's carry from skiff to tern, ordered at `at`.
    fn ordered_at(at: &str) -> Value {
        json!({
            "at": at, "by": "WCJQSG", "asker": "s-steward", "session": "s-harbour",
            "address": "HARBOR", "quest": "QEST-20261115-HARBOR",
            "chain": [{"quest": "QEST-20261115-HARBOR", "orchestrator": "WCJQSG"}],
            "source": "orchestrations", "from": "skiff", "to": "tern",
            "why": "it needs the camera",
        })
    }

    fn harbour() -> Kept {
        let at = "2026-11-15T20:00:00Z";
        Kept {
            id: format!("s-harbour:{at}"),
            at: at.parse().expect("a time"),
            line: ordered_at(at),
        }
    }

    fn on(machine: &str, left: bool) -> Seen {
        Seen {
            left,
            runs_on: Some(machine.to_owned()),
            ..Seen::default()
        }
    }

    /// A moment `minutes` after [`harbour`] was ordered.
    fn after(minutes: i64) -> jiff::Timestamp {
        harbour().at + jiff::SignedDuration::from_mins(minutes)
    }

    /// What is seen of a session running nowhere, whose quest runs on
    /// `machines`.
    fn quest_on(machines: &[&str]) -> Seen {
        Seen {
            quest_on: machines
                .iter()
                .map(|machine| (*machine).to_owned())
                .collect(),
            ..Seen::default()
        }
    }

    #[test]
    fn a_carry_stands_as_its_session_is_seen() {
        let kept = harbour();
        let now = after(5);
        for (seen, state, said) in [
            (on("skiff", false), State::Ordered, "still here, never gone"),
            (
                Seen {
                    refused: Some("it holds a lease".to_owned()),
                    ..on("skiff", false)
                },
                State::Refused("it holds a lease".to_owned()),
                "refused, though it runs here still",
            ),
            (
                Seen {
                    runs_on: None,
                    ..on("skiff", true)
                },
                State::Carrying,
                "gone from here with its done file",
            ),
            (
                Seen::default(),
                State::Carrying,
                "ended here, though no done file says so yet",
            ),
            (on("tern", true), State::Arrived, "running where it went"),
            (on("tern", false), State::Arrived, "there, done file or not"),
            (on("skiff", true), State::Back, "here again after leaving"),
            (
                on("kestrel", true),
                State::Carrying,
                "somewhere it wasn't carried, so not arrived",
            ),
        ] {
            assert_eq!(judged(&kept, &seen, now), state, "{said}: {seen:?}");
        }
    }

    #[test]
    fn a_carry_whose_session_runs_nowhere_stands_as_its_quest_is_seen() {
        let kept = harbour();
        let now = after(5);
        for (seen, state, said) in [
            (
                quest_on(&["tern"]),
                State::Carrying,
                "its quest came up there under another id, which its answer fails",
            ),
            (
                quest_on(&["skiff", "tern"]),
                State::Carrying,
                "its quest goes on there and here, so not here alone",
            ),
            (
                quest_on(&["skiff"]),
                State::Back,
                "its quest goes on here alone, in a new session",
            ),
            (
                Seen {
                    ended_on: ["tern".to_owned()].into(),
                    ..Seen::default()
                },
                State::Carrying,
                "it ended where it went, which its answer fails",
            ),
            (
                Seen {
                    ended_on: ["skiff".to_owned()].into(),
                    ..Seen::default()
                },
                State::Carrying,
                "it ended here, and nothing of it is seen yet",
            ),
            (
                Seen {
                    ended_on: ["skiff".to_owned(), "tern".to_owned()].into(),
                    ..Seen::default()
                },
                State::Carrying,
                "ended in both places, it runs in neither",
            ),
            (
                quest_on(&["kestrel"]),
                State::Carrying,
                "its quest runs only somewhere it wasn't carried",
            ),
            (
                Seen {
                    quest_on: ["tern".to_owned()].into(),
                    ..on("skiff", false)
                },
                State::Ordered,
                "its own session, still here, says it first",
            ),
        ] {
            assert_eq!(judged(&kept, &seen, now), state, "{said}: {seen:?}");
        }
    }

    #[test]
    fn a_carry_neither_arrived_nor_back_in_half_an_hour_stands_stuck_saying_why() {
        let kept = harbour();
        let minutes = STUCK_AFTER.as_mins();
        assert_eq!(
            judged(&kept, &Seen::default(), after(minutes - 1)),
            State::Carrying,
            "within its half hour"
        );
        assert_eq!(
            standing(&kept, &Seen::default()),
            State::Carrying,
            "how it stands for settling and for its session's end, however long it took"
        );
        for (seen, why) in [
            (
                Seen::default(),
                "neither it nor its quest seen running on tern 30 minutes after it was ordered",
            ),
            (
                on("skiff", false),
                "still running on skiff 30 minutes after it was ordered",
            ),
            (
                on("kestrel", true),
                "running on kestrel, not on tern, where it was carried",
            ),
            (
                Seen {
                    ended_on: ["tern".to_owned()].into(),
                    ..Seen::default()
                },
                "ended on tern, not running there, 30 minutes after it was ordered",
            ),
            (
                quest_on(&["tern"]),
                "its quest running on tern under another session, not it, 30 minutes after it \
                 was ordered",
            ),
        ] {
            assert_eq!(
                judged(&kept, &seen, after(minutes)),
                State::Stuck(why.to_owned()),
                "{seen:?}"
            );
        }
        for (seen, state) in [
            (on("tern", false), State::Arrived),
            (on("skiff", true), State::Back),
            (quest_on(&["skiff"]), State::Back),
            (
                Seen {
                    refused: Some("it holds a lease".to_owned()),
                    ..Seen::default()
                },
                State::Refused("it holds a lease".to_owned()),
            ),
        ] {
            assert_eq!(
                judged(&kept, &seen, after(24 * 60)),
                state,
                "what settles a carry holds however long it took: {seen:?}"
            );
        }
        let mut settled = kept.clone();
        settled.line["settle"] = json!({"did": "settled", "let": 2});
        assert_eq!(
            judged(&settled, &Seen::default(), after(24 * 60)),
            State::Arrived,
            "settled, so judged arrived to settle, though it runs nowhere now"
        );
        assert_eq!(
            judged(&settled, &on("skiff", true), after(24 * 60)),
            State::Back,
            "until it is seen back"
        );
        assert_eq!(
            fields(&kept, &State::Stuck("why".to_owned())),
            json!({
                "at": "2026-11-15T20:00:00Z", "by": "WCJQSG", "session": "s-harbour",
                "address": "HARBOR", "quest": "QEST-20261115-HARBOR", "from": "skiff",
                "to": "tern", "why": "it needs the camera", "state": "stuck", "stuck": "why",
            }),
            "its record says why it is stuck"
        );
    }

    #[test]
    fn a_pi_session_is_known_begun_by_its_id_alone() {
        assert_eq!(
            begun("01a1ecaa-d25a-7132-83ff-19b26eac3da6"),
            Some(0x01a1_ecaa_d25a),
            "a UUID of version 7 says when in its first 48 bits"
        );
        assert_eq!(
            begun("01A1ECAA-D25A-7132-B3FF-19B26EAC3DA6"),
            Some(0x01a1_ecaa_d25a),
            "in capitals too"
        );
        for id in [
            "01a1ecaa-d25a-4132-83ff-19b26eac3da6",
            "01a1ecaa-d25a-7132-03ff-19b26eac3da6",
            "01a1ecaa-d25a-7132-c3ff-19b26eac3da6",
            "01a1ecaad25a7132-83ff-19b26eac3da6",
            "01a1ecaa-d25a-7132-83ff-19b26eac3dag",
            "s-harbour",
            "",
        ] {
            assert_eq!(begun(id), None, "{id} says nothing of when");
        }
    }

    #[test]
    fn only_a_session_of_its_quest_begun_since_it_was_ordered_counts() {
        let ordered = harbour().at.as_millisecond();
        let sightings = Sightings {
            quest_on: [(
                "QEST-20261115-HARBOR".to_owned(),
                vec![
                    ("skiff".to_owned(), ordered - 1),
                    ("tern".to_owned(), ordered - 60_000),
                    ("kestrel".to_owned(), ordered + 60_000),
                    ("osprey".to_owned(), ordered),
                ],
            )]
            .into(),
            ..Sightings::default()
        };
        assert_eq!(
            sightings.seen(&harbour(), Seen::default()).quest_on,
            ["kestrel".to_owned(), "osprey".to_owned()].into(),
            "a sibling running on either side before it was ordered says nothing, though one \
             begun the moment it was ordered counts"
        );
        let no_quest = Kept {
            line: json!({"session": "s-harbour", "from": "skiff", "to": "tern"}),
            ..harbour()
        };
        let any_quest = Sightings {
            quest_on: [(String::new(), vec![("tern".to_owned(), ordered + 1)])].into(),
            ..Sightings::default()
        };
        assert_eq!(
            any_quest.seen(&no_quest, Seen::default()).quest_on,
            BTreeSet::new(),
            "a carry naming no quest takes no session's"
        );
    }

    #[test]
    fn what_the_node_sees_is_added_to_what_its_handover_says() {
        let later = harbour().at.as_millisecond() + 1;
        let sightings = Sightings {
            runs_on: [("s-harbour".to_owned(), "tern".to_owned())].into(),
            ended_on: [("s-harbour".to_owned(), ["skiff".to_owned()].into())].into(),
            quest_on: [(
                "QEST-20261115-HARBOR".to_owned(),
                vec![("tern".to_owned(), later)],
            )]
            .into(),
        };
        let handed = Seen {
            left: true,
            ..Seen::default()
        };
        assert_eq!(
            sightings.seen(&harbour(), handed),
            Seen {
                left: true,
                runs_on: Some("tern".to_owned()),
                ended_on: ["skiff".to_owned()].into(),
                quest_on: ["tern".to_owned()].into(),
                ..Seen::default()
            }
        );
        assert_eq!(
            Sightings::default().seen(&harbour(), Seen::default()),
            Seen::default(),
            "nothing seen"
        );
    }

    #[test]
    fn a_record_says_what_the_person_reads_and_how_it_stands() {
        let kept = harbour();
        assert_eq!(
            fields(&kept, &State::Arrived),
            json!({
                "at": "2026-11-15T20:00:00Z", "by": "WCJQSG", "session": "s-harbour",
                "address": "HARBOR", "quest": "QEST-20261115-HARBOR", "from": "skiff",
                "to": "tern", "why": "it needs the camera", "state": "arrived",
            }),
            "the chain and asker stay in the file, which proves them"
        );
        assert_eq!(
            fields(&kept, &State::Refused("it holds a lease".to_owned()))["refused"],
            json!("it holds a lease"),
            "a refusal says why"
        );
        for (state, name) in [
            (State::Ordered, "ordered"),
            (State::Refused(String::new()), "refused"),
            (State::Carrying, "carrying"),
            (State::Back, "back"),
            (State::Stuck(String::new()), "stuck"),
        ] {
            assert_eq!(fields(&kept, &state)["state"], json!(name), "{state:?}");
        }
    }

    #[test]
    fn a_settled_carry_says_so_and_is_shown_a_day_after_it_settled() {
        let mut kept = harbour();
        let since: jiff::Timestamp = "2026-11-16T21:00:00Z".parse().expect("a time");
        assert!(!shown(&kept, since), "ordered a day before, unsettled");
        let settle = json!({"did": "settled", "let": 2, "at": "2026-11-16T21:00:01Z"});
        kept.line["settle"] = settle.clone();
        assert!(shown(&kept, since), "settled since");
        assert_eq!(
            fields(&kept, &State::Arrived)["settle"],
            settle,
            "its record says what settling came to"
        );
        let (heard, _) = heard(&told(&kept, None, true)).expect("heard");
        assert_eq!(
            heard.line["settle"], settle,
            "and so does the record another machine shows of it"
        );
        assert!(shown(&heard, since), "which shows it as long");
    }

    #[test]
    fn the_last_days_carries_are_read_newest_first() {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("carries.jsonl");
        let since: jiff::Timestamp = "2026-11-14T20:00:00Z".parse().expect("a time");
        assert_eq!(read(&file, since).expect("read"), [], "none kept yet");
        let lines = [
            ordered_at("2026-11-14T19:59:59Z").to_string(),
            ordered_at("2026-11-15T09:00:00Z").to_string(),
            "{\"at\": \"2026-11-15T10:0".to_owned(),
            ordered_at("2026-11-15T20:00:00Z").to_string(),
        ];
        fs::write(&file, lines.join("\n") + "\n").expect("written");
        let read = read(&file, since).expect("read");
        assert_eq!(
            read.iter().map(|kept| kept.id.as_str()).collect::<Vec<_>>(),
            [
                "s-harbour:2026-11-15T20:00:00Z",
                "s-harbour:2026-11-15T09:00:00Z"
            ],
            "newest first, the day before gone, a torn line passed over"
        );
        assert_eq!(read[0], harbour(), "each whole");
    }

    #[test]
    fn a_line_torn_part_way_into_a_letter_is_passed_over_too() {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("carries.jsonl");
        let since: jiff::Timestamp = "2026-11-14T20:00:00Z".parse().expect("a time");
        let mut text = ordered_at("2026-11-15T20:00:00Z").to_string().into_bytes();
        text.extend_from_slice(b"\n{\"session\": \"s-\xc3");
        fs::write(&file, text).expect("written");
        assert_eq!(
            read(&file, since)
                .map(|read| read.len())
                .map_err(|error| error.to_string()),
            Ok(1),
            "a write cut short in a letter leaves the file no longer UTF-8, and the whole \
             lines still read"
        );
    }

    #[test]
    fn a_whole_line_holding_a_byte_no_letter_has_counts_for_none() {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("carries.jsonl");
        let since: jiff::Timestamp = "2026-11-14T20:00:00Z".parse().expect("a time");
        let mut text = ordered_at("2026-11-15T20:00:00Z").to_string().into_bytes();
        text.extend_from_slice(
            b"\n{\"session\": \"s-caf\xe9\", \"at\": \"2026-11-15T21:00:00Z\"}\n",
        );
        fs::write(&file, text).expect("written");
        assert_eq!(
            read(&file, since)
                .map(|read| read.iter().map(|one| one.id.clone()).collect::<Vec<_>>())
                .map_err(|error| error.to_string()),
            Ok(vec!["s-harbour:2026-11-15T20:00:00Z".to_owned()]),
            "a line with a byte no letter has is never read as some other session's"
        );
    }

    #[test]
    fn a_carry_told_to_another_machine_holds_only_what_the_person_reads() {
        let kept = harbour();
        let said = told(&kept, Some("it holds a lease"), true);
        assert_eq!(
            said,
            json!({
                "at": "2026-11-15T20:00:00Z", "by": "WCJQSG", "session": "s-harbour",
                "address": "HARBOR", "quest": "QEST-20261115-HARBOR", "from": "skiff",
                "to": "tern", "why": "it needs the camera",
                "refused": "it holds a lease", "left": true,
            }),
            "its chain and asker stay with the node that proved them"
        );
        let (back, seen) = heard(&said).expect("heard");
        assert_eq!(
            (back.id.as_str(), back.at, &seen),
            (
                "s-harbour:2026-11-15T20:00:00Z",
                kept.at,
                &Seen {
                    refused: Some("it holds a lease".to_owned()),
                    left: true,
                    ..Seen::default()
                }
            ),
            "heard as told, where it runs left for the hearer to see"
        );
        assert_eq!(
            heard(&told(&kept, None, false)).map(|(_, seen)| seen),
            Some(Seen::default()),
            "neither refused nor left"
        );
        assert!(
            heard(&json!({"session": "s-harbour", "at": "yesterday"})).is_none(),
            "one with no time it can read is passed over"
        );
    }

    #[test]
    fn a_machine_tells_at_most_its_newest_carries_that_fit() {
        let many: Vec<Value> = (0..=MOST_TOLD)
            .map(|at| json!({"session": format!("s-{at}")}))
            .collect();
        assert!(fits(&many).is_err(), "one more than the most is refused");
        let kept = bounded(many);
        assert_eq!(
            (kept.len(), &kept[0]["session"]),
            (MOST_TOLD, &json!("s-0")),
            "the newest are kept"
        );
        assert!(fits(&kept).is_ok(), "and they fit");

        let long = "x".repeat(MOST_TOLD_BYTES / 4);
        let heavy: Vec<Value> = (0..5).map(|at| json!({"at": at, "why": long})).collect();
        assert!(fits(&heavy).is_err(), "too many bytes is refused");
        let kept = bounded(heavy);
        assert_eq!(
            kept.iter().map(|one| one["at"].clone()).collect::<Vec<_>>(),
            [json!(0), json!(1), json!(2)],
            "the newest that fit, the oldest let go"
        );
    }

    /// The carries a file keeps that holds HARBOR's line, with `more`
    /// on it, and then each of `lines`, as [`read`] reads them.
    fn kept_with(more: &Value, lines: &[Value]) -> Vec<Kept> {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("carries.jsonl");
        let mut line = harbour().line;
        for (field, said) in more.as_object().into_iter().flatten() {
            line[field] = said.clone();
        }
        let said: Vec<String> = std::iter::once(&line)
            .chain(lines)
            .map(Value::to_string)
            .collect();
        fs::write(&file, said.join("\n") + "\n").expect("the carries are kept");
        read(&file, jiff::Timestamp::MIN).expect("they read")
    }

    /// How `kept` stands as `seen`, as its record says it: its state,
    /// and the step it says it failed at.
    fn stands(kept: &Kept, seen: &Seen, now: jiff::Timestamp) -> (Value, Value) {
        let record = fields(kept, &judged(kept, seen, now));
        (record["state"].clone(), record["failed"].clone())
    }

    // The first real carry off a person's machine, 8 December 2026: the
    // node carried it on, its push failed, and it stood carrying, then
    // stuck, its session read as on its way for an hour.
    #[test]
    fn a_carry_its_node_kept_as_failed_stands_failed_unless_its_session_is_seen() {
        let failure = json!({"failed": "s-harbour:2026-11-15T20:00:00Z", "step": "push",
                             "said": "2026-11-15T20:01:00Z"});
        let kept = kept_with(&json!({}), std::slice::from_ref(&failure));
        let [kept] = kept.as_slice() else {
            panic!("the node's own line is no carry: {kept:?}");
        };
        let failed = (json!("failed"), json!("push"));
        for (seen, minutes, stood, said) in [
            (
                Seen::default(),
                5,
                failed.clone(),
                "gone from here and seen nowhere",
            ),
            (
                Seen::default(),
                31,
                failed.clone(),
                "and never stuck for it",
            ),
            (
                on("skiff", false),
                5,
                failed.clone(),
                "or here still, never gone",
            ),
            (
                quest_on(&["skiff"]),
                5,
                failed.clone(),
                "though its quest goes on here",
            ),
            (
                on("tern", true),
                5,
                (json!("arrived"), Value::Null),
                "running where it went",
            ),
            (
                on("skiff", true),
                5,
                (json!("back"), Value::Null),
                "here again after leaving",
            ),
            (
                Seen {
                    refused: Some("it holds a lease".to_owned()),
                    ..Seen::default()
                },
                5,
                (json!("refused"), Value::Null),
                "refused, which its session stayed to write",
            ),
        ] {
            assert_eq!(
                stands(kept, &seen, after(minutes)),
                stood,
                "{said}: {seen:?}"
            );
        }
    }

    #[test]
    fn only_the_nodes_own_line_of_that_very_carry_says_it_failed() {
        let now = after(5);
        let carrying = (json!("carrying"), Value::Null);
        // A carry's own line is filled with its asker's words.
        let own = kept_with(&json!({"failed": "push"}), &[]);
        assert_eq!(
            stands(&own[0], &Seen::default(), now),
            carrying,
            "its own line saying so says nothing"
        );
        let another = json!({"failed": "s-harbour:2026-11-15T19:00:00Z", "step": "push"});
        let stepless = json!({"failed": "s-harbour:2026-11-15T20:00:00Z"});
        let kept = kept_with(&json!({}), &[another, stepless]);
        assert_eq!(kept.len(), 1, "neither is a carry: {kept:?}");
        assert_eq!(
            stands(&kept[0], &Seen::default(), now),
            carrying,
            "nor another carry's failure, nor one that names no step"
        );
        let first = json!({"failed": "s-harbour:2026-11-15T20:00:00Z", "step": "push"});
        let last = json!({"failed": "s-harbour:2026-11-15T20:00:00Z", "step": "share"});
        let kept = kept_with(&json!({}), &[first, last]);
        assert_eq!(
            stands(&kept[0], &Seen::default(), now),
            (json!("failed"), json!("share")),
            "the last said of it is the one that stands"
        );
        let settled = json!({"settle": {"did": "settled", "let": 2}});
        let last = json!({"failed": "s-harbour:2026-11-15T20:00:00Z", "step": "answer"});
        let kept = kept_with(&settled, &[last]);
        assert_eq!(
            stands(&kept[0], &Seen::default(), now),
            (json!("arrived"), Value::Null),
            "one that settled was judged arrived then, and stands so"
        );
    }
    // What another machine tells of its carries is its own word, as a
    // carry's own line is its asker's.
    #[test]
    fn a_carry_another_machine_tells_says_nothing_of_having_failed() {
        let mut told = harbour().line;
        told["failed"] = json!("push");
        let (kept, seen) = heard(&told).expect("a carry told");
        assert_eq!(
            stands(&kept, &seen, after(5)),
            (json!("carrying"), Value::Null),
            "its saying so says nothing"
        );
    }

    // A carry kept as failed stood `failed`, so away no longer, though
    // its session was seen running on a third machine, where a carry
    // the person made since had started it (council 000005 of 8
    // December 2026).
    #[test]
    fn a_carry_kept_as_failed_whose_session_runs_on_a_third_machine_is_away_yet() {
        let failure = json!({"failed": "s-harbour:2026-11-15T20:00:00Z", "step": "push",
                             "said": "2026-11-15T20:01:00Z"});
        let kept = kept_with(&json!({}), std::slice::from_ref(&failure));
        let [kept] = kept.as_slice() else {
            panic!("the node's own line is no carry: {kept:?}");
        };
        for left in [true, false] {
            assert_eq!(
                stands(kept, &on("wren", left), after(5)),
                (json!("carrying"), Value::Null),
                "it runs on wren, neither where it left nor where it was bound"
            );
        }
    }
    // A keeper's row of 9 December 2026: the node's own line of a
    // failure keeps who asked its carry only where the node hands a
    // judgement, as it is handed, and a carry left untold carries it
    // off that line word for word, or none where the line keeps none.
    #[test]
    fn a_failure_keeps_who_asked_only_where_handed_a_judgement() {
        let at: jiff::Timestamp = "2026-12-09T12:00:00Z".parse().expect("a time");
        let none = super::failure("s-harbour:then", ("push", "it failed"), None, at);
        assert_eq!(none.get("asked"), None, "none handed, none kept: {none}");
        let asked = json!({"by": {"Agent": "fence"}, "charged": "s-osprey"});
        let kept = super::failure(
            "s-harbour:then",
            ("push", "it failed"),
            Some(asked.clone()),
            at,
        );
        assert_eq!(kept.get("asked"), Some(&asked), "as it was handed: {kept}");
        assert_eq!(
            kept.get("session"),
            None,
            "and the line is still no carry's"
        );
    }

    #[test]
    fn a_carry_left_untold_carries_what_its_failure_keeps_of_who_asked() {
        let asked = json!({"by": "Person", "session": "s-osprey"});
        for kept in [None, Some(asked)] {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let file = dir.path().join("carries.jsonl");
            let began = jiff::Timestamp::now();
            let carry = json!({"at": began.to_string(), "session": "s-harbour", "from": "skiff"});
            let id = format!("s-harbour:{began}");
            let failure = super::failure(&id, ("push", "it failed"), kept.clone(), began);
            fs::write(&file, format!("{carry}\n{failure}\n")).expect("the record");
            let untold = super::untold(&file, jiff::Timestamp::MIN).expect("it reads");
            let [one] = untold.as_slice() else {
                panic!("one carry is left untold: {untold:?}");
            };
            assert_eq!(one.asked, kept, "word for word, or none");
        }
    }

    // A term of the mover's turn-on (10 December 2026): a failed
    // carry told of, whose session the person's stop then held
    // closed, was left with nothing owed, so nothing brought the
    // session back once the stop was let go.
    #[test]
    fn a_failed_carry_held_back_once_told_of_is_left_untold_until_told_again() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("carries.jsonl");
        let began = jiff::Timestamp::now();
        let carry = json!({"at": began.to_string(), "session": "s-harbour", "from": "skiff"});
        let id = format!("s-harbour:{began}");
        let failure = super::failure(&id, ("start-unsent", "it failed"), None, began);
        let told = super::told_failed(&id, began);
        let held = json!({"held": id, "said": began.to_string()});
        let record = format!("{carry}\n{failure}\n{told}\n");
        let owed = |record: &str| {
            fs::write(&file, record).expect("the record");
            super::untold(&file, jiff::Timestamp::MIN)
                .expect("it reads")
                .len()
        };
        assert_eq!(owed(&record), 0, "told of, it is owed nothing");
        let record = format!("{record}{held}\n");
        assert_eq!(owed(&record), 1, "held back since, it is left untold again");
        let record = format!("{record}{told}\n");
        assert_eq!(owed(&record), 0, "and told of again, it is owed nothing");
    }
}
