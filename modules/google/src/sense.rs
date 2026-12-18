//! What cells sense of the calendar: the lines google-senses
//! (bin/google-senses.rs) hands the calendar's reader for the units the
//! realm's cells want, made from the meetings the daemon already holds,
//! so Google is asked nothing more and no cell holds a sign-in. A cell
//! waiting on a meeting is told when it starts, moves, is cancelled or
//! gains a person, and reads the meeting itself once told.
//!
//! A unit is `calendar/WORD/events`, the calendar whole over the seven
//! days to come, which `calendar/WORD` alone names too: `events`, how
//! many meetings are on or still to come in them, all-day ones and those
//! Joel declined aside, `underway`, how many of those are on now (a
//! sense's own word `on` names no field), `soon`, how many start within
//! ten minutes, so a cell about to do what would break into a call
//! holds off before the meeting has begun, `waiting`, how many of them
//! still wait on his answer, `moved`, when the reader last found any
//! meeting of them added, gone or changed in its times, its people or
//! his answer, and `change`, which of those that last move was: `made`,
//! `gone` or `changed`. So a cell that works on what is new is told of
//! no move that makes nothing (`on=moved change=made`), and one that
//! answers for him of none that asks nothing (`on=waiting`). A round
//! that finds more than one sort says the first of made, gone and
//! changed, and the first round of all, which can't tell, says none.
//! Or it is one meeting, `calendar/WORD/events/ID`, and for
//! one of a series `calendar/WORD/events/ID/STAMP` ([`tail`] says how
//! Google's id is spelt as those): `starts` and `ends`, `state`, which
//! is `coming`, `on` or `over` by the clock and `gone` once a meeting
//! said before is held no longer though its end hadn't come, `guests`,
//! how many besides Joel are on it, and `answer`, his own. WORD is the
//! one word the machine gives the account (home.nix's `senseAccount`);
//! a unit of any other word or shape is read by nothing here.
//!
//! Or it is `calendar/WORD-near`, whether a meeting is near and nothing
//! else, for a cell that wants or may be told that much and no count,
//! id or other time: `near`, `yes`
//! while a meeting counted above is on or starts within ten minutes and
//! `no` otherwise, and `since`, when that last turned by the calendar
//! as it stands, which is ten minutes before the first of the meetings
//! that run together into now, or the end of the last one over. Its
//! second part is a word of its own, the account's with `-near` after
//! it, since a machine's table opens units, and keeps them from the
//! machines it made, by that part and no finer: a table that opens no
//! meeting to a cell can still open it this one unit. It keeps one mark, when
//! Google was last heard.
//! Where the calendar can't be told, `near` is `unknown` with no
//! `since`: the daemon last heard Google more than fifteen minutes ago,
//! so a meeting made or moved since isn't held, or the calendar
//! couldn't be read at all and what the round before read is as old
//! ([`untold`]). A cell holding off for a meeting would else go on
//! reading the last `no` said, and it is on another machine, where it
//! can't see that the reader has stopped. Inside those fifteen minutes
//! a round that can't read says nothing, so the last word stands: a
//! daemon that is starting, as at each update of the machine, would
//! else turn every such cell to `unknown` and back a minute later.
//!
//! Only times, counts, those words and the units' own ids leave: a line
//! is built from a meeting's id, its two times, its count of people and
//! his answer alone ([`Event`] reads nothing else of one), so no title,
//! person, place, link or word of a description is ever a field, a line
//! for the node, a word in the journal or a mark kept on disk.
//!
//! What moved is found against marks the reader keeps between rounds
//! ([`Marks`]): each meeting's times, people and answer as last read.
//! The daemon holds eight days from today's start, so a meeting first
//! seen past what the round before could see has only come into view
//! and moved nothing, and one last seen already over has only aged out.
//! Known, and the price of asking Google nothing: a meeting made more
//! than seven days out is no move when it is made, and a round is told
//! of a change no sooner than the daemon's own look, a minute or so.
//!
//! What cells sense of the mail is made beside this, the same way
//! (sense/mail.rs).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::calendar::Answer;

pub mod mail;

/// The source, as its units open.
pub const SOURCE: &str = "calendar";

/// The seven days to come, in the state's milliseconds: what the
/// calendar's own unit counts, and how far the round before could see.
const WEEK: i64 = 7 * 24 * 3_600_000;

/// How near a meeting's start counts as soon, in the state's
/// milliseconds: ten minutes.
const SOON: i64 = 10 * 60_000;

/// How long since the daemon heard Google the calendar it holds still
/// tells whether a meeting is near, in the state's milliseconds:
/// fifteen minutes, past any one look that failed and short of the
/// notice a meeting is commonly made with.
const STALE: i64 = 15 * 60_000;

/// The longest an id of a unit may be, as mycelium takes one.
const LONGEST_ID: usize = 32;

/// One meeting as the daemon's record tells it, of which only this is
/// read: nothing a person wrote.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Event {
    pub id: String,
    /// When it starts and ends, in milliseconds since the epoch.
    pub start: i64,
    pub end: i64,
    #[serde(default, rename = "allDay")]
    pub all_day: bool,
    /// How Joel answered, or none where he wasn't asked.
    #[serde(default)]
    pub answer: Option<Answer>,
    /// How many besides Joel are on it.
    #[serde(default, rename = "guestsCounted")]
    pub guests: u64,
}

/// A meeting as the marks keep it: what a move is told by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    pub start: i64,
    pub end: i64,
    pub guests: u64,
    pub answer: Option<Answer>,
}

impl Kept {
    fn of(event: &Event) -> Self {
        Self {
            start: event.start,
            end: event.end,
            guests: event.guests,
            answer: event.answer,
        }
    }
}

/// What the reader keeps between rounds, in its own folder: times,
/// counts, answers and Google's ids, never a word of a meeting.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Marks {
    /// When the round before read, in milliseconds, or none before the
    /// first.
    #[serde(default)]
    pub at: Option<i64>,
    /// Each meeting of the seven days the round before could see, and
    /// those held lately, by Google's id.
    #[serde(default)]
    pub held: BTreeMap<String, Kept>,
    /// When a meeting was last found moved, in milliseconds.
    #[serde(default)]
    pub moved: Option<i64>,
    /// Which sort of change that move was, or none where it was the
    /// first round's, which had nothing to tell one against.
    #[serde(default)]
    pub change: Option<Change>,
    /// Each meeting's unit a cell wants that was said as held, by its
    /// path after `events`, with when it ends, so one gone since is
    /// told from one that was never there.
    #[serde(default)]
    pub said: BTreeMap<String, i64>,
    /// When the daemon had last heard Google as the round before read,
    /// in milliseconds: how old what that round said is, for a round
    /// that can't read.
    #[serde(default)]
    pub heard: Option<i64>,
}

/// Which sort of change a round found in the calendar: a meeting that
/// wasn't held before, one held no longer though its end hadn't come,
/// or one held still that reads otherwise. Ordered as a round that
/// finds several says one: what is made first, since that is what a
/// cell most often works on, then what is gone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Change {
    Made,
    Gone,
    Changed,
}

impl Change {
    /// The word a field says it as.
    fn word(self) -> &'static str {
        match self {
            Self::Made => "made",
            Self::Gone => "gone",
            Self::Changed => "changed",
        }
    }
}

/// What a round found moved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Moved {
    /// Nothing but time passing.
    Nothing,
    /// The first round of all, with no round before to tell a change
    /// against.
    First,
    /// A change, of the sort said first where there were several.
    By(Change),
}

/// What a wanted unit names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wanted {
    /// The calendar whole.
    Calendar,
    /// One meeting, by its unit's path after `events`.
    Event(String),
    /// Whether a meeting is near, and nothing else.
    Near,
}

/// What `unit` names of the calendar the machine calls `word`, or none
/// where nothing here reads it.
pub fn wanted(unit: &str, word: &str) -> Option<Wanted> {
    let of_word = unit
        .strip_prefix(SOURCE)?
        .strip_prefix('/')?
        .strip_prefix(word)?;
    if of_word.is_empty() {
        return Some(Wanted::Calendar);
    }
    if of_word == "-near" {
        return Some(Wanted::Near);
    }
    let rest = of_word.strip_prefix("/events")?;
    match rest.strip_prefix('/') {
        None if rest.is_empty() => Some(Wanted::Calendar),
        Some(tail) if is_tail(tail) => Some(Wanted::Event(tail.to_owned())),
        _ => None,
    }
}

/// Whether `tail` is an id, or an id and a stamp, as a unit holds them.
fn is_tail(tail: &str) -> bool {
    let (id, stamp) = tail
        .split_once('/')
        .map_or((tail, None), |(id, stamp)| (id, Some(stamp)));
    is_id(id)
        && stamp.is_none_or(|stamp| {
            stamp
                .split_once('.')
                .is_some_and(|(day, time)| digits(day) && digits(time))
        })
}

/// Whether `id` is one mycelium takes: capitals and digits, 32 at most.
fn is_id(id: &str) -> bool {
    (1..=LONGEST_ID).contains(&id.len())
        && id
            .bytes()
            .all(|each| each.is_ascii_uppercase() || each.is_ascii_digit())
}

fn digits(said: &str) -> bool {
    !said.is_empty() && said.bytes().all(|each| each.is_ascii_digit())
}

/// Google's id for a meeting as a unit's path after `events`, or none
/// where a unit can't hold it. Google's own ids are lowercase letters
/// and digits, said here in capitals, which is all an id of mycelium's
/// holds; one of a series is its series' id, `_` and when it first
/// stood, `20261216T150000Z` or for a day's `20261216`, said as the id,
/// then the stamp `20261216.150000` or `20261216.0`. So a cell turns a
/// unit back into Google's id letter for letter. An id from elsewhere
/// that holds a capital, a mark or more than 32 letters names no unit,
/// and its meeting is told only in the calendar's own counts.
pub fn tail(id: &str) -> Option<String> {
    let (series, first) = id
        .split_once('_')
        .map_or((id, None), |(series, first)| (series, Some(first)));
    let plain = (1..=LONGEST_ID).contains(&series.len())
        && series
            .bytes()
            .all(|each| each.is_ascii_lowercase() || each.is_ascii_digit());
    if !plain {
        return None;
    }
    let series = series.to_ascii_uppercase();
    let Some(first) = first else {
        return Some(series);
    };
    let stamp = match first.len() {
        8 if digits(first) => format!("{first}.0"),
        16 => {
            let (day, time) = (&first[..8], &first[9..15]);
            let shaped = digits(day) && digits(time) && &first[8..9] == "T" && first.ends_with('Z');
            shaped.then(|| format!("{day}.{time}"))?
        }
        _ => return None,
    };
    Some(format!("{series}/{stamp}"))
}

/// `at`, in milliseconds, as a field of time holds one: to the second.
fn time(at: i64) -> Option<String> {
    let at = jiff::Timestamp::from_second(at.div_euclid(1000)).ok()?;
    Some(at.to_string())
}

/// How a meeting stands by the clock.
fn state(event: &Kept, now: i64) -> &'static str {
    if now < event.start {
        "coming"
    } else if now < event.end {
        "on"
    } else {
        "over"
    }
}

/// His answer as a field says it.
fn answer(answer: Option<Answer>) -> &'static str {
    match answer {
        Some(Answer::Yes) => "yes",
        Some(Answer::Maybe) => "maybe",
        Some(Answer::No) => "no",
        Some(Answer::Waiting) => "waiting",
        None => "none",
    }
}

/// How what is held now differs from what the round before held, by
/// anything but time passing.
fn moved(was: &Marks, held: &BTreeMap<String, Kept>, now: i64) -> Moved {
    let Some(at) = was.at else {
        return Moved::First;
    };
    // What the round before could have seen: anything starting later
    // has only come into view.
    let seen = at + WEEK;
    let here = held.iter().filter_map(|(id, kept)| match was.held.get(id) {
        Some(before) => (before != kept).then_some(Change::Changed),
        None => (kept.start < seen).then_some(Change::Made),
    });
    let left = was
        .held
        .iter()
        .filter(|(id, before)| !held.contains_key(*id) && before.end > now)
        .map(|_| Change::Gone);
    here.chain(left).min().map_or(Moved::Nothing, Moved::By)
}

/// The line of each wanted unit this reads, for the reader to hand the
/// node: `events` is every meeting the daemon holds, to come and held
/// lately, as read at `heard`, and `marks` what the round before kept,
/// left as this round keeps it. A unit nothing here reads, and a
/// meeting that was never held, is left unsaid. A round that is asked
/// only whether a meeting is near leaves the marks of meetings as they
/// were, since it is run apart from the round that reads the calendar
/// and would otherwise forget which meetings that one had said. Every
/// round marks when Google was heard.
pub fn lines(
    events: &[Event],
    units: &[String],
    word: &str,
    now: i64,
    heard: i64,
    marks: &mut Marks,
) -> Vec<Value> {
    let marked = units.iter().any(|unit| {
        matches!(
            wanted(unit, word),
            Some(Wanted::Calendar | Wanted::Event(_))
        )
    });
    let held: BTreeMap<String, Kept> = events
        .iter()
        .filter(|event| event.start < now + WEEK)
        .map(|event| (event.id.clone(), Kept::of(event)))
        .collect();
    if marked {
        match moved(marks, &held, now) {
            Moved::Nothing => {}
            Moved::First => marks.moved = Some(heard),
            Moved::By(change) => {
                marks.moved = Some(heard);
                marks.change = Some(change);
            }
        }
    }
    let by_tail: BTreeMap<String, &Event> = events
        .iter()
        .filter_map(|event| Some((tail(&event.id)?, event)))
        .collect();
    let mut said = BTreeMap::new();
    let mut lines = Vec::new();
    // The calendar is said once, by its own unit, however it was named.
    let whole = format!("{SOURCE}/{word}/events");
    let mut counted = false;
    for unit in units {
        let fields = match wanted(unit, word) {
            Some(Wanted::Calendar) => {
                if !counted {
                    let fields = calendar(events, now, marks.moved, marks.change);
                    lines.push(json!({"unit": whole, "fields": fields}));
                }
                counted = true;
                None
            }
            Some(Wanted::Event(tail)) => match (by_tail.get(&tail), marks.said.get(&tail)) {
                (Some(event), _) => {
                    said.insert(tail, event.end);
                    Some(event_fields(&Kept::of(event), now))
                }
                // Said before and held no longer: over where its end had
                // come, as one aged out of what is held, and otherwise
                // gone.
                (None, Some(&end)) => {
                    said.insert(tail, end);
                    Some(json!({"state": if end > now { "gone" } else { "over" }}))
                }
                (None, None) => None,
            },
            Some(Wanted::Near) => Some(near(events, now, heard)),
            None => None,
        };
        if let Some(fields) = fields {
            lines.push(json!({"unit": unit, "fields": fields}));
        }
    }
    marks.heard = Some(heard);
    if marked {
        marks.at = Some(now);
        marks.held = held;
        marks.said = said;
    }
    lines
}

/// The calendar's own fields: the meetings of the seven days to come
/// that are on or still to come, all-day ones and those Joel declined
/// aside, as the receptor counts a day's.
fn calendar(events: &[Event], now: i64, moved: Option<i64>, change: Option<Change>) -> Value {
    let counted: Vec<&Event> = events
        .iter()
        .filter(|event| !event.all_day && event.answer != Some(Answer::No))
        .filter(|event| event.end > now && event.start < now + WEEK)
        .collect();
    let underway = counted.iter().filter(|event| event.start <= now).count();
    let soon = counted
        .iter()
        .filter(|event| event.start > now && event.start <= now + SOON)
        .count();
    let waiting = counted
        .iter()
        .filter(|event| event.answer == Some(Answer::Waiting))
        .count();
    let mut fields = json!({
        "events": counted.len(), "underway": underway, "soon": soon, "waiting": waiting,
    });
    if let Some(moved) = moved.and_then(time) {
        fields["moved"] = json!(moved);
    }
    if let Some(change) = change {
        fields["change"] = json!(change.word());
    }
    fields
}

/// Whether a meeting is near at `now`, and since when: near while one
/// the calendar counts, all-day ones and those Joel declined aside, is
/// on or starts within [`SOON`]. Each such meeting holds from [`SOON`]
/// before its start to its end, and those that touch run as one, so
/// `since` is when the run that reaches now began, or, with none near,
/// when the last run ended; unsaid where no meeting held has begun to
/// be near yet. No count, id or other time is said. Where Google was
/// last heard more than [`STALE`] before `now`, the meetings held may
/// no longer be the calendar, and whether one is near is unknown.
fn near(events: &[Event], now: i64, heard: i64) -> Value {
    if now - heard > STALE {
        return json!({"near": "unknown"});
    }
    let mut spans: Vec<(i64, i64)> = events
        .iter()
        .filter(|event| !event.all_day && event.answer != Some(Answer::No))
        .map(|event| (event.start - SOON, event.end.max(event.start)))
        .filter(|(from, _)| *from <= now)
        .collect();
    spans.sort_unstable();
    // The run that began last: one that began before it ended before
    // it, or the two would touch and be one.
    let last = spans
        .into_iter()
        .fold(None, |run, (from, until)| match run {
            Some((began, ends)) if from <= ends => Some((began, until.max(ends))),
            _ => Some((from, until)),
        });
    let is_near = last.is_some_and(|(_, ends)| ends > now);
    let mut fields = json!({"near": if is_near { "yes" } else { "no" }});
    let turned = last.map(|(began, ends)| if is_near { began } else { ends });
    if let Some(since) = turned.and_then(time) {
        fields["since"] = json!(since);
    }
    fields
}

/// What a round that couldn't read the calendar still says: that
/// whether a meeting is near is unknown, for each unit wanted that asks
/// only that. None where a unit of the calendar itself is wanted too,
/// or nothing read here is: that round says nothing and fails, as the
/// node counts on to say the source is failing. None too while Google
/// was heard, as `marks` say the round before read, within [`STALE`]
/// of `now`: what that round said still stands, and the reader gives a
/// daemon that is starting its time before it fails.
pub fn untold(units: &[String], word: &str, marks: &Marks, now: i64) -> Option<Vec<Value>> {
    if marks.heard.is_some_and(|heard| now - heard <= STALE) {
        return None;
    }
    let read: Vec<(&String, Wanted)> = units
        .iter()
        .filter_map(|unit| Some((unit, wanted(unit, word)?)))
        .collect();
    let alone = !read.is_empty() && read.iter().all(|(_, wanted)| *wanted == Wanted::Near);
    alone.then(|| {
        read.iter()
            .map(|(unit, _)| json!({"unit": unit, "fields": {"near": "unknown"}}))
            .collect()
    })
}

/// One meeting's fields.
fn event_fields(event: &Kept, now: i64) -> Value {
    let mut fields = json!({
        "state": state(event, now),
        "guests": event.guests.min(999_999_999),
        "answer": answer(event.answer),
    });
    if let (Some(starts), Some(ends)) = (time(event.start), time(event.end)) {
        fields["starts"] = json!(starts);
        fields["ends"] = json!(ends);
    }
    fields
}

#[cfg(test)]
mod tests;
