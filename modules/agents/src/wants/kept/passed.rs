//! A kept yes passes one gate: one its session read is spent, and
//! each passing of one to a gate raised anew is said and served.
//!
//! His yes kept for an unheard session is owed the gate that says
//! the same words, under whatever id or raising its session comes
//! back with, for twelve hours (`kept.rs`). The node taking a
//! handing is no word that its session read it, so an answer the
//! node took is owed again once its session goes (`owed_again`).
//! That road handed one yes twice: a session that read his yes, ran
//! what the gate held, started again and raised a gate in the same
//! words was handed the same yes for it, and he was never asked
//! (VV0WMB's ruling and DM2UB0's terms, 2026-12-18).
//!
//! Each handing names a talk of the daemon's minting, and its
//! session says on that talk whether its ask took the answer
//! (`turned.rs`, `receipts.rs`). Where any handing of his answer
//! reads taken, the answer is marked read, in memory and in what
//! the service manager is handed (`owed.rs`), the mark lying on the
//! answer itself. A yes to a gate read so is spent: it is held
//! taken, is owed nobody again, and its ask leaves as answered and
//! taken once its session goes, so the same words raised anew are a
//! new ask of his. That ask says when the spent yes was handed
//! (`yesUsedAt`), for as long as it sums as the gate that yes was
//! to, so his row can say he is asked again and why (Y2YBTS,
//! 2026-12-18).
//!
//! A yes the node took that no word of its session says was read
//! stays owed and is handed again: dropped, it would be an answer
//! of his not delivered, the graver wrong (DM2UB0, 2026-12-18). So
//! each handing the node takes for a gate raised anew, at another
//! start or raising than his row showed him, is said in one line of
//! the journal with when he gave the yes and when it was handed,
//! and is served as a record of a kind of its own (`KIND`), which
//! asks nothing, bears no row and rings nothing. Where the node had
//! taken an earlier handing of that yes, the line and the record
//! say so, since what the gate held may have run twice.
//!
//! An answer to a question is no yes: his words run nothing, and
//! the same words asked anew are the same ask, so one its session
//! read is still handed a question raised anew (DM2UB0, 2026-12-18).
//! The journal says one line of that too, and no record is made.
//!
//! What it doesn't do, each known:
//! - A receipt read while a later handing is with the node calls
//!   nothing back: where the node takes that one, the line says the
//!   first handing was read.
//! - Once its session says the gate under another id, the talks of
//!   the handings before are tied to it no more (`said_again`), so
//!   a word that one of them was read, coming after, is read by
//!   nothing: only one read by the making that hears the gate
//!   raised anew, or before it, spends the yes.
//! - A session whose harness writes no receipt, or whose talks
//!   never reach this daemon, reads as unread for good.
//! - A yes handed again to the very raising he answered says no
//!   line and makes no record: it passed the gate his row showed.
//! - The second a line says is when the daemon handed the answer;
//!   the node takes it within the time it is given to answer.
//! - The records are the newest `STAND_AT_MOST`, and nothing clears
//!   one. Past a log-out a spent yes is forgotten with every answer
//!   (`owed.rs`), though what it passed stands in the file.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::{Kept, Stood, capitals, left, next_first, quoted, raised, sums_alike, unwritten};
use crate::clock;
use crate::receipts::Went;
use crate::served::PLACE;

/// The record kind each passing is served as: never a want, and
/// with no row of its own.
pub const KIND: &str = "answer-passed";

/// The file beside the keep's own that the passings are kept in.
pub const FILE: &str = "answers-passed.json";

/// The most passings that stand, and the most spent yeses a later
/// ask is told of: the newest.
const STAND_AT_MOST: usize = 32;

/// Where his answer says what his row showed him as he gave it: the
/// start and the raising of the ask (`showed_before`).
const SHOWED: &str = "showed";

/// Where his answer says its session read it.
const READ: &str = "read";

/// Where his answer says how many handings of it the node took, and
/// when the last of them was handed.
const TOOK: &str = "took";
const TOOK_AT: &str = "tookAt";

/// How a passing's line ends where the node took an earlier handing
/// of that yes and no word of its session says it read it.
const UNREAD: &str = ": handed again, its first handing unread by any word";

/// How it ends where its session read the first handing while this
/// one was with the node.
const READ_SINCE: &str = ": handed again as its session read the first handing";

/// One passing: his yes handed to a gate raised anew.
#[derive(Clone, Debug, PartialEq)]
struct One {
    /// Its session's address, in capitals.
    address: String,
    /// The want record of the gate as its session said it at the
    /// passing, with nothing that rings.
    ask: Value,
    /// When he gave the yes.
    answered_at: i64,
    /// When it was handed the node, which took it.
    passed_at: i64,
    /// The start and the raising of the gate his row showed him.
    shown: (Value, Value),
    /// Whether the node had taken an earlier handing of that yes.
    handed_again: bool,
    /// The label of what he chose; none where he typed words, which
    /// are written to no file.
    label: Option<String>,
}

impl One {
    /// The key it is served under, in Agents' place, as an answer
    /// that reached nobody is keyed (`ungiven.rs`).
    fn key(&self) -> String {
        let want = super::id(&self.ask);
        format!("{KIND}:{PLACE}:{}:{want}:{}", self.address, self.passed_at)
    }

    /// What the file keeps of it, which is all a record says but
    /// its kind and its key.
    fn entry(&self) -> Value {
        let mut entry = json!({
            "address": self.address,
            "ask": self.ask,
            "answeredAt": self.answered_at,
            "passedAt": self.passed_at,
            "shownSince": self.shown.0,
            "shownRaised": self.shown.1,
        });
        if self.handed_again {
            entry["handedAgain"] = json!(true);
        }
        if let Some(label) = &self.label {
            entry["answerLabel"] = json!(label);
        }
        entry
    }

    /// One entry of the file, or none where it says no address, no
    /// ask or no time. It grants nothing, whoever wrote it: a record
    /// is read by him and handed to no session.
    fn of_entry(said: &Value) -> Option<Self> {
        let address = said["address"].as_str().filter(|one| !one.is_empty())?;
        Some(Self {
            address: capitals(address),
            ask: Value::Object(said["ask"].as_object()?.clone()),
            answered_at: said["answeredAt"].as_i64()?,
            passed_at: said["passedAt"].as_i64()?,
            shown: (said["shownSince"].clone(), said["shownRaised"].clone()),
            handed_again: said["handedAgain"] == true,
            label: said["answerLabel"].as_str().map(str::to_owned),
        })
    }

    /// The whole record served of it.
    fn record(&self) -> Value {
        let mut record = self.entry();
        record["kind"] = json!(KIND);
        record["key"] = json!(self.key());
        record
    }
}

/// A yes its session read: whose gate it was to, what that gate
/// summed to and when the yes was handed.
#[derive(Clone, Debug, PartialEq)]
struct Used {
    address: String,
    sum: Value,
    at: i64,
}

/// The passings that stand and the yeses spent, the oldest first.
/// No part of whether two keeps are alike, as nothing held beside
/// the asks is.
#[derive(Clone, Debug, Default)]
pub(super) struct Passed {
    all: Vec<One>,
    used: Vec<Used>,
    /// The file they are kept in; none for a keep read from no
    /// file, as a case's is.
    path: Option<PathBuf>,
    /// Whether the file lacks what stands.
    unwritten: bool,
}

impl PartialEq for Passed {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// The count a line says a raising by, or that it has none.
fn counted(raising: &Value) -> String {
    raising
        .as_u64()
        .map_or_else(|| "none".to_owned(), |count| count.to_string())
}

impl Stood {
    /// When he gave the answer kept, where one is.
    fn given_at(&self) -> Option<i64> {
        self.answer.as_ref()?["at"].as_i64()
    }

    /// Whether its session said it took a handing of his answer.
    fn read(&self) -> bool {
        self.answer
            .as_ref()
            .is_some_and(|answer| answer[READ] == true)
    }

    /// Whether it holds his yes to a gate that its session read:
    /// spent, and handed no gate again.
    pub(super) fn spent(&self) -> bool {
        self.gate() && self.read()
    }

    /// Lets go the ask of a yes that is spent, its session gone, and
    /// says among `lines` that it left as answered and taken. Gives
    /// whether anything of it stands: what its session asked beside
    /// that gate is his to answer still, as an ask of its own, since
    /// a session unheard says none of it again.
    pub(super) fn spent_leaves(&mut self, lines: &mut Vec<String>) -> bool {
        lines.push(self.left(left::TAKEN));
        let Some(next) = next_first(&self.record) else {
            return false;
        };
        *self = Self {
            unheard: true,
            park: self.park.past(),
            listing: self.listing,
            askers: self.askers.clone(),
            ..Self::new(self.address.clone(), next)
        };
        true
    }

    /// Lays on his answer what his row showed him as he gave it,
    /// its start and its raising, as its session says the ask at
    /// another of either in `record`: until then what is kept is
    /// what he was shown. Whatever of it the answer says already
    /// stands.
    pub(super) fn showed_before(&mut self, record: &Value) {
        let shown = (self.record["since"].clone(), raised(&self.record).clone());
        if shown.0 == record["since"] && shown.1 == *raised(record) {
            return;
        }
        let Some(answer) = self.answer.as_mut() else {
            return;
        };
        if answer[SHOWED]["since"].is_null() {
            answer[SHOWED]["since"] = shown.0;
        }
        if answer[SHOWED].get("raised").is_none() {
            answer[SHOWED]["raised"] = shown.1;
        }
    }

    /// What his row showed him, where the ask stands at another
    /// start or raising now: a gate raised anew.
    fn raised_anew(&self) -> Option<(Value, Value)> {
        let showed = &self.answer.as_ref()?[SHOWED];
        let count = showed.get("raised")?;
        let anew = showed["since"] != self.record["since"] || count != raised(&self.record);
        anew.then(|| (showed["since"].clone(), count.clone()))
    }

    /// Marks his answer read where its session says, among `went`,
    /// that it took a handing of it, and gives whether that is new.
    /// A yes to a gate is held taken from then, whatever of it is
    /// with the node.
    fn read_among(&mut self, went: &[Went]) -> bool {
        let given = self.given_at();
        if self.read() || !self.turned.read_taken(&self.address, went, given) {
            return false;
        }
        let gate = self.gate();
        if let Some(answer) = self.answer.as_mut() {
            answer[READ] = json!(true);
        }
        self.taken |= gate;
        true
    }

    /// Takes that the node took his answer, handed at `tried_ms`,
    /// and gives the journal's line where that is a passing to say,
    /// with the record of it where it is a yes to a gate.
    fn passing(&mut self, tried_ms: i64) -> Option<(String, Option<One>)> {
        let answer = self.answer.as_mut()?;
        let earlier = answer[TOOK].as_u64().unwrap_or(0);
        answer[TOOK] = json!(earlier + 1);
        answer[TOOK_AT] = json!(tried_ms);
        let again = earlier > 0;
        let (gate, read) = (self.gate(), self.read());
        if !gate && (!read || !again || self.record["wants"] == "approval") {
            return None;
        }
        let shown = self.raised_anew()?;
        let given = self.given_at().unwrap_or(tried_ms);
        let (opens, what, ends) = if gate {
            let ends = match (again, read) {
                (false, _) => "",
                (true, false) => UNREAD,
                (true, true) => READ_SINCE,
            };
            (
                "a kept yes passed a gate raised anew: the person's yes",
                "the gate it raises",
                ends,
            )
        } else {
            (
                "a read answer to a question was handed again: the person's answer",
                "what it asks",
                "",
            )
        };
        let line = format!(
            "agents: {opens} to what {} asked ({}) at \"{}\", raising {}, given at {}, was \
             handed the node at {}, which took it, for {what} at \"{}\", raising {}, {} s \
             after they gave it{ends}",
            self.address,
            quoted(left::kind(&self.record)),
            quoted(shown.0.as_str().unwrap_or("")),
            counted(&shown.1),
            clock::text_of(given),
            clock::text_of(tried_ms),
            quoted(self.record["since"].as_str().unwrap_or("")),
            counted(raised(&self.record)),
            (tried_ms - given) / 1_000
        );
        let made = gate.then(|| {
            let mut ask = self.record.clone();
            unwritten(&mut ask);
            if let Some(fields) = ask.as_object_mut() {
                let _ = fields.remove("rings");
            }
            One {
                address: self.address.clone(),
                ask,
                answered_at: given,
                passed_at: tried_ms,
                shown,
                handed_again: again,
                label: self.chose(),
            }
        });
        Some((line, made))
    }

    /// The label of what he chose among the answers it offers, else
    /// the value; none where he typed words.
    fn chose(&self) -> Option<String> {
        let value = self.answer.as_ref()?["value"].as_str()?;
        let choices = self.record["answers"]["choices"].as_array();
        let label = choices
            .into_iter()
            .flatten()
            .find_map(|choice| (choice["value"] == value).then(|| choice["label"].as_str())?);
        Some(label.unwrap_or(value).to_owned())
    }
}

impl Passed {
    /// The passings and spent yeses `path` keeps, or none where it
    /// isn't there, with the journal's line where a file that is
    /// there can't be read: it is a history, so none then stands
    /// and the next passing writes it anew.
    pub(super) fn kept_at(path: &Path) -> (Self, Vec<String>) {
        let said = match fs::read(path) {
            Ok(bytes) => serde_json::from_slice::<Value>(&bytes).map_err(|why| why.to_string()),
            Err(why) if why.kind() == io::ErrorKind::NotFound => Ok(Value::Null),
            Err(why) => Err(why.to_string()),
        };
        let (said, lines) = match said {
            Ok(said) => (said, Vec::new()),
            Err(why) => {
                let line = format!(
                    "agents: can't read the passings of the person's kept yeses, {}, so \
                     none stands: {why}",
                    path.display()
                );
                (Value::Null, vec![line])
            }
        };
        let listed = |field: &str| said[field].as_array().map_or(&[][..], Vec::as_slice);
        let used = |said: &Value| {
            Some(Used {
                address: capitals(said["address"].as_str()?),
                sum: said["sum"].clone(),
                at: said["at"].as_i64()?,
            })
        };
        let mut kept = Self {
            all: listed("passed").iter().filter_map(One::of_entry).collect(),
            used: listed("used").iter().filter_map(used).collect(),
            path: Some(path.to_owned()),
            unwritten: false,
        };
        kept.bounded();
        (kept, lines)
    }

    /// Holds each list to the newest `STAND_AT_MOST`.
    fn bounded(&mut self) {
        let over = self.all.len().saturating_sub(STAND_AT_MOST);
        drop(self.all.drain(..over));
        let over = self.used.len().saturating_sub(STAND_AT_MOST);
        drop(self.used.drain(..over));
    }

    /// Takes that the node took the answer `one` holds, handed at
    /// `tried_ms`: keeps the record of a passing, and gives the
    /// journal's line of it.
    pub(super) fn took(&mut self, one: &mut Stood, tried_ms: i64) -> Option<String> {
        let (line, made) = one.passing(tried_ms)?;
        if let Some(made) = made {
            self.all.push(made);
            self.bounded();
            self.unwritten = true;
        }
        Some(line)
    }

    /// Reads among `went` whether the session of `one` took a
    /// handing of his answer (`Stood::read_among`), and gives
    /// whether that is new. A yes to a gate read so is spent, and
    /// is kept as one, by its gate's sum and when it was last
    /// handed, `now_ms` where nothing says.
    pub(super) fn read(&mut self, one: &mut Stood, went: &[Went], now_ms: i64) -> bool {
        if !one.read_among(went) {
            return false;
        }
        if one.spent() {
            let answer = one.answer.as_ref();
            let at = answer.and_then(|answer| answer[TOOK_AT].as_i64());
            let sum = one.record["sum"].clone();
            self.used
                .retain(|used| used.address != one.address || used.sum != sum);
            self.used.push(Used {
                address: one.address.clone(),
                sum,
                at: at.unwrap_or(now_ms),
            });
            self.bounded();
            self.unwritten = true;
        }
        true
    }

    /// Says on a `record` served, a gate's, when a yes of his to a
    /// gate of its session's that summed the same was handed and
    /// read (`yesUsedAt`): he is asked again because that yes is
    /// spent.
    pub(super) fn says_used(&self, record: &mut Value) {
        if record["wants"] != "approval" || super::super::shown_alone(record) {
            return;
        }
        let at = super::address(record);
        let its =
            |used: &&Used| used.address == at && sums_alike(&json!({"sum": used.sum}), record);
        if let Some(used) = self.used.iter().rev().find(its) {
            record["yesUsedAt"] = json!(used.at);
        }
    }

    /// Writes them to their file whole, renamed into place, where
    /// they moved since it was written, and says where that can't
    /// be done: they stand in memory, and are written at the next
    /// move.
    pub(super) fn keep(&mut self) {
        let Some(path) = self.path.as_ref().filter(|_| self.unwritten) else {
            return;
        };
        let passed: Vec<Value> = self.all.iter().map(One::entry).collect();
        let used = self.used.iter();
        let used: Vec<Value> = used
            .map(|one| json!({"address": one.address, "sum": one.sum, "at": one.at}))
            .collect();
        let writing = path.with_extension("json.new");
        let whole = json!({"v": 1, "passed": passed, "used": used}).to_string();
        let written = path
            .parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::write(&writing, whole))
            .and_then(|()| fs::rename(&writing, path));
        match written {
            Ok(()) => self.unwritten = false,
            Err(why) => eprintln!("agents: can't keep {}: {why}", path.display()),
        }
    }

    /// Each passing standing, a whole record, the oldest first.
    pub(super) fn records(&self) -> Vec<Value> {
        self.all.iter().map(One::record).collect()
    }
}

impl Kept {
    /// The passings of his kept yeses, each a whole record, as a
    /// making serves them after the wants.
    #[must_use]
    pub fn passed(&self) -> Vec<Value> {
        self.passed.records()
    }
}

#[cfg(test)]
mod tests;
