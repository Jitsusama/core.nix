//! What cells sense of the mail: the lines google-senses
//! (../bin/google-senses.rs) hands the mail's reader for the units the
//! realm's cells want, made from the mail the daemon already holds, so
//! Gmail is asked nothing more and no cell holds a sign-in. A cell
//! waiting on mail is told that some came, or that a conversation it
//! follows gained a message, and reads the mail itself once told.
//!
//! A unit is `mail/WORD/inbox`, the mail that wants Joel, which
//! `mail/WORD` alone names too: `waiting`, how many pieces want him
//! (unread, in the inbox and marked important by Gmail, as the shell
//! lists them), `latest`, when the newest of those came, and `thread`,
//! the conversation that one is of. Or it is one sort of the mail,
//! `mail/WORD/sorted/SORT`, with the same three fields over the pieces
//! of that sort alone, and `mail/WORD/sorted` names all four. A sort
//! lies beside the inbox and never beneath it: the node tells a sense
//! every unit beneath its own, so a part beneath the inbox would be
//! told to each cell that keeps the whole inbox, in the inbox's own
//! field names, and wake it for mail it never asked of. The sorts
//! are `direct`, what one writer sent him, `list`, what came by a
//! mailing list, `notice`, what a program sent, and `summary`, a
//! meeting's notes sent after it. So a cell that answers
//! people is woken by no program's mail, and one that reads a
//! meeting's notes by nothing else. A part reaches past what wants
//! him: it counts every unread piece of its sort in the inbox, those
//! Gmail marked important and the newest of those it didn't (the
//! rest, ../rest.rs), since a meeting's notes, a list's mail and a
//! program's are seldom marked. The daemon holds that rest only while
//! it is asked to, which google-senses does each round a part is
//! wanted, and a round in which it isn't held yet says no part at
//! all rather than a count that would grow a round later. A piece's
//! sort is what its headers say (../sorted.rs), but for `summary`, which is any piece
//! from an address the machine names as sending such notes
//! (senses.nix's `summarySenders`), whatever its headers. Or it is one
//! conversation,
//! `mail/WORD/threads/ID`, Gmail's own id of it said in capitals
//! ([`thread`] says how): `messages`, how many pieces of it the daemon
//! holds, `latest`, when the newest of those came, `from`, whether
//! that one is `him` or an `other`, and `state`, which is `waiting`
//! while a piece of it wants him, `quiet` while it is held and none
//! does, and `none` where the daemon holds nothing of it. WORD is the
//! one word the machine gives the account (home.nix's `senseAccount`);
//! a unit of any other word or shape is read by nothing here.
//!
//! Only times, counts, those words and Gmail's ids leave: a line is
//! built from a piece's own id, its conversation's, when it came,
//! whether Joel sent it, whether it still wants him and which sort it
//! is alone ([`Letter`] reads nothing else of one, and its sender's
//! address only to tell that sort, keeping none), so no sender,
//! address, subject, file's name or word of a body is ever a field, a
//! line for the node or a word in the journal.
//!
//! Nothing is kept between rounds: the daemon's mail is the record.
//! Known, and the price of asking Gmail little: the daemon holds what
//! wants Joel, twenty at most, what he sent or read in thirty days, a
//! hundred at most, and while a part is wanted the rest, fifty at
//! most. So the whole inbox's unit and a conversation's tell a piece
//! that came unread and not marked important only once he has read
//! it, a part's count stops at those fifty, and a conversation older
//! than thirty days reads as `none` though Gmail still has it.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use crate::sorted::Sort;

/// The source, as its units open.
pub const SOURCE: &str = "mail";

/// One piece of mail as the daemon's record tells it, of which only
/// this is read: nothing a person wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Letter {
    /// Gmail's own id of the piece.
    pub id: String,
    /// Its conversation, as a unit holds one, or none where a unit
    /// can't.
    pub thread: Option<String>,
    /// When it came, in milliseconds.
    pub at: i64,
    /// Whether Joel sent it.
    pub sent: bool,
    /// Whether it still wants him.
    pub waiting: bool,
    /// Whether it is held only as one of the rest: unread in the inbox
    /// and not marked important, which a part counts and nothing else
    /// tells.
    pub rest: bool,
    /// Which sort of mail it is.
    pub sort: Sort,
}

impl Letter {
    /// The piece `record` tells, or none where it tells none: a record
    /// of mail that wants Joel or did within the day (`mail`), of what
    /// he sent or read lately (`lately`), or of the rest of the unread
    /// inbox (`rest`). Its sort is the one the
    /// record says, a writer's own where it says none, or a meeting's
    /// notes where it came from one of `summaries`, each an address,
    /// whatever the letters' case.
    pub fn read(record: &Value, summaries: &[String]) -> Option<Self> {
        let kind = record.get("kind").and_then(Value::as_str)?;
        if !matches!(kind, "mail" | "lately" | "rest") {
            return None;
        }
        let told = record.get(kind)?;
        let done = told.get("done").is_some_and(|done| !done.is_null());
        let said = |field: &str| told.get(field).and_then(Value::as_str);
        let from = said("address").unwrap_or_default();
        let sort = if summaries.iter().any(|each| each.eq_ignore_ascii_case(from)) {
            Sort::Summary
        } else {
            said("sort").and_then(Sort::named).unwrap_or_default()
        };
        Some(Self {
            id: told.get("id").and_then(Value::as_str)?.to_owned(),
            thread: told
                .get("page")
                .and_then(Value::as_str)
                .and_then(|page| page.rsplit_once('/'))
                .and_then(|(_, id)| thread(id)),
            at: told.get("at").and_then(Value::as_i64)?,
            sent: told.get("sent").and_then(Value::as_bool).unwrap_or(false),
            waiting: kind == "mail" && !done,
            rest: kind == "rest",
            sort,
        })
    }
}

/// Gmail's id of a conversation as a unit holds it, or none where a
/// unit can't. Gmail's own are lowercase letters and digits, said here
/// in capitals, which is all an id of mycelium's holds, so a cell turns
/// a unit back into Gmail's id letter for letter. One that holds a
/// capital, a mark or more than 32 letters names no unit, and its mail
/// is told only in the inbox's own count.
pub fn thread(id: &str) -> Option<String> {
    let plain = id
        .bytes()
        .all(|each| each.is_ascii_lowercase() || each.is_ascii_digit());
    let said = id.to_ascii_uppercase();
    (plain && super::is_id(&said)).then_some(said)
}

/// What a wanted unit names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wanted {
    /// The mail that wants Joel.
    Inbox,
    /// The mail of one sort that wants him.
    Part(Sort),
    /// Each sort of it, a part apiece.
    Parts,
    /// One conversation, by its id as a unit holds it.
    Thread(String),
}

/// What `unit` names of the mail the machine calls `word`, or none
/// where nothing here reads it.
pub fn wanted(unit: &str, word: &str) -> Option<Wanted> {
    let of_word = unit
        .strip_prefix(SOURCE)?
        .strip_prefix('/')?
        .strip_prefix(word)?;
    match of_word {
        "" | "/inbox" => Some(Wanted::Inbox),
        "/sorted" => Some(Wanted::Parts),
        _ => {
            if let Some(sort) = of_word.strip_prefix("/sorted/") {
                return Sort::named(sort).map(Wanted::Part);
            }
            let id = of_word.strip_prefix("/threads/")?;
            super::is_id(id).then(|| Wanted::Thread(id.to_owned()))
        }
    }
}

/// Whether any of `units` names one part of the mail `word`, which
/// wants the rest of the unread inbox held.
pub fn wants_rest(units: &[String], word: &str) -> bool {
    units
        .iter()
        .any(|unit| matches!(wanted(unit, word), Some(Wanted::Part(_) | Wanted::Parts)))
}

/// The line of each wanted unit this reads, for the reader to hand the
/// node: `letters` is every piece the daemon holds, the rest of the
/// unread inbox among them where `reached` says the daemon holds it.
/// A unit nothing here reads is left unsaid, and so is a part while
/// the rest isn't held.
pub fn lines(letters: &[Letter], units: &[String], word: &str, reached: bool) -> Vec<Value> {
    // A piece is counted once, however many of the daemon's lists hold
    // it, wants Joel where any of them says so, and is one of the rest
    // only where no other list holds it.
    let mut held: BTreeMap<&str, Letter> = BTreeMap::new();
    for letter in letters {
        held.entry(&letter.id)
            .and_modify(|kept| {
                kept.waiting |= letter.waiting;
                kept.rest &= letter.rest;
            })
            .or_insert_with(|| letter.clone());
    }
    let held: Vec<&Letter> = held.values().collect();
    let mut lines = Vec::new();
    // The inbox is said once, by its own unit, however it was named.
    let whole = format!("{SOURCE}/{word}/inbox");
    let part = |sort: Sort| format!("{SOURCE}/{word}/sorted/{}", sort.word());
    let mut said = BTreeSet::new();
    let mut say = |unit: String, fields: Value| {
        if said.insert(unit.clone()) {
            lines.push(json!({"unit": unit, "fields": fields}));
        }
    };
    for unit in units {
        match wanted(unit, word) {
            Some(Wanted::Inbox) => say(whole.clone(), inbox(&held, None)),
            Some(Wanted::Part(_) | Wanted::Parts) if !reached => {}
            Some(Wanted::Part(sort)) => say(part(sort), inbox(&held, Some(sort))),
            // The sorts named from above are said each by its own unit,
            // which is how the node tells them to a sense above them.
            Some(Wanted::Parts) => {
                for sort in Sort::ALL {
                    say(part(sort), inbox(&held, Some(sort)));
                }
            }
            Some(Wanted::Thread(id)) => say(unit.clone(), conversation(&held, &id)),
            None => {}
        }
    }
    lines
}

/// The newest of `letters`, the later held winning a tie so the same
/// one is named each round.
fn newest<'a>(letters: impl Iterator<Item = &'a &'a Letter>) -> Option<&'a Letter> {
    letters.max_by_key(|letter| letter.at).copied()
}

/// A count as a field holds one.
fn count(most: usize) -> usize {
    most.min(999_999_999)
}

/// The inbox's own fields: over every piece that wants him, or over
/// those of `sort` alone, the rest of the unread inbox counted with
/// them.
fn inbox(held: &[&Letter], sort: Option<Sort>) -> Value {
    let waiting: Vec<&&Letter> = held
        .iter()
        .filter(|letter| match sort {
            None => letter.waiting,
            Some(sort) => (letter.waiting || letter.rest) && letter.sort == sort,
        })
        .collect();
    let mut fields = json!({"waiting": count(waiting.len())});
    if let Some(latest) = newest(waiting.into_iter()) {
        if let Some(came) = super::time(latest.at) {
            fields["latest"] = json!(came);
        }
        if let Some(thread) = &latest.thread {
            fields["thread"] = json!(thread);
        }
    }
    fields
}

/// One conversation's fields, read without the rest of the unread
/// inbox, which is held only while a part is wanted: counted here, a
/// conversation's pieces would come and go with another cell's want.
fn conversation(held: &[&Letter], id: &str) -> Value {
    let of: Vec<&&Letter> = held
        .iter()
        .filter(|letter| !letter.rest && letter.thread.as_deref() == Some(id))
        .collect();
    let Some(latest) = newest(of.iter().copied()) else {
        return json!({"state": "none"});
    };
    let waits = of.iter().any(|letter| letter.waiting);
    let mut fields = json!({
        "messages": count(of.len()),
        "from": if latest.sent { "him" } else { "other" },
        "state": if waits { "waiting" } else { "quiet" },
    });
    if let Some(came) = super::time(latest.at) {
        fields["latest"] = json!(came);
    }
    fields
}

#[cfg(test)]
mod tests;
