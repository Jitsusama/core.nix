//! An answer of the person's let go where no ask is left to bear it,
//! kept as a record of its own until they clear it.
//!
//! An answer kept is owed its session (`kept.rs`). Where it is let go
//! and its ask stands again, the ask says so (`let_go.rs`). Where its
//! session asks that no more, or its ask goes with it, nothing at
//! their side said it: they had answered, and it reached nobody, and
//! only the journal knew (`unborne.rs`). Each such let-go now makes a
//! record here, served in the listing the wants ride in, of a kind of
//! its own: it is no want, bears no row and rings nothing, and says
//! who asked, what, when they answered, why that reached nobody and
//! what they chose or typed (the person, 2026-12-17: "i just don't
//! like undelivered things being closed without me having a say").

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::{Value, json};

use super::{AT_MOST, Kept, Stood, WORDS_AT_MOST, capitals, id, let_go, quoted, unwritten};
use crate::clock;
use crate::served::PLACE;

/// The record kind each such answer is served as: never a want, and
/// with no row of its own.
pub const KIND: &str = "answer-ungiven";

/// The file beside the keep's own that the records are kept in.
pub const FILE: &str = "answers-ungiven.json";

/// The most records that stand.
const STAND_AT_MOST: usize = 200;

/// Why a yes to a gate reached nobody once it is `YES_STANDS_MS` old
/// and its session raises that gate no more, as its row says it.
pub(super) const OLD_YES: &str =
    "your yes was more than twelve hours old and its session no longer asks that";

/// Why a yes kept for reach reached nobody where its session is
/// heard again and raises that gate no more. Each why here is what
/// his row says after a colon, in his words and never the journal's:
/// he has never said «gate» or «heard» of a session, and the row
/// shows what was asked, so a why names it as «that» (VV0WMB,
/// 2026-12-17).
pub(super) const BACK_WITHOUT: &str = "its session is back and no longer asks that";

/// As `BACK_WITHOUT`, its session asking him something else.
pub(super) const BACK_ASKING_ELSE: &str = "its session is back and asks something else now";

/// Why his answer to a question reached nobody where the node was
/// handed it as words `WORDS_AT_MOST` times and took it none.
pub(super) const NEVER_TAKEN: &str = "it was handed on five times and never taken";

/// Why his answer reached nobody where its ask was let go as the
/// oldest past the `AT_MOST` kept.
pub(super) const PAST_THE_MOST: &str =
    "more than 64 answers were being kept and this was the oldest";

// Two whys say a figure in words he reads, so each holds to its own.
const _: () = assert!(WORDS_AT_MOST == 5 && AT_MOST == 64);

/// The most characters of what he typed that a record says.
const TYPED_AT_MOST: usize = 600;

/// What he answered, as a record says it: what he chose, by its
/// label, or what he typed.
#[derive(Clone, Debug, PartialEq)]
enum Said {
    Label(String),
    Words(String),
}

/// One such answer.
#[derive(Clone, Debug, PartialEq)]
struct One {
    /// Its session's address, in capitals.
    address: String,
    /// The want record as last made of its session, with nothing
    /// that rings.
    ask: Value,
    /// When he answered.
    answered_at: i64,
    /// Why that reached nobody, on one line and never empty.
    why: String,
    /// When it was let go.
    let_go_at: i64,
    /// What he answered, held in memory alone.
    said: Option<Said>,
}

impl One {
    /// The key it is served under, in Agents' place, which a watch
    /// reads from a key's second part: no reader takes more from it,
    /// its want's id holding colons of its own.
    fn key(&self) -> String {
        let (address, want) = (&self.address, id(&self.ask));
        format!("{KIND}:{PLACE}:{address}:{want}:{}", self.answered_at)
    }

    /// What the file keeps of it: who asked, what, when he answered,
    /// why that reached nobody and when it was let go. Never what he
    /// answered, which is written to no file (`kept.rs`).
    fn entry(&self) -> Value {
        json!({
            "address": self.address,
            "ask": self.ask,
            "answeredAt": self.answered_at,
            "answerRefused": self.why,
            "letGoAt": self.let_go_at,
        })
    }

    /// One entry of the file, or none where it says no address, no
    /// ask or no time: its why is read on one line, and it holds
    /// nothing he answered, whatever the entry says of that.
    fn of_entry(said: &Value) -> Option<Self> {
        let address = said["address"].as_str().filter(|one| !one.is_empty())?;
        Some(Self {
            address: capitals(address),
            ask: Value::Object(said["ask"].as_object()?.clone()),
            answered_at: said["answeredAt"].as_i64()?,
            why: let_go::said_why(said["answerRefused"].as_str().unwrap_or("")),
            let_go_at: said["letGoAt"].as_i64()?,
            said: None,
        })
    }

    /// The whole record served of it.
    fn record(&self) -> Value {
        let mut record = self.entry();
        record["kind"] = json!(KIND);
        record["key"] = json!(self.key());
        match &self.said {
            Some(Said::Label(label)) => record["answerLabel"] = json!(label),
            Some(Said::Words(words)) => record["answerWords"] = json!(words),
            None => {}
        }
        record
    }
}

impl Stood {
    /// His answer to it as one that reached nobody for `why`, let go
    /// at `now_ms`: answered when the answer says, else then, and
    /// saying what he typed, cut at `TYPED_AT_MOST` characters, or
    /// the label of what he chose, else its value.
    fn ungiven(&self, why: &str, now_ms: i64) -> One {
        let answer = self.answer.as_ref();
        let typed = answer.and_then(|answer| answer["other"].as_str());
        let chose = answer.and_then(|answer| {
            let value = answer["value"].as_str()?;
            let choices = self.record["answers"]["choices"].as_array();
            let label = choices
                .into_iter()
                .flatten()
                .find_map(|choice| (choice["value"] == value).then(|| choice["label"].as_str())?);
            Some(label.unwrap_or(value).to_owned())
        });
        let mut ask = self.record.clone();
        unwritten(&mut ask);
        if let Some(fields) = ask.as_object_mut() {
            let _ = fields.remove("rings");
        }
        One {
            address: self.address.clone(),
            ask,
            answered_at: answer
                .and_then(|answer| answer["at"].as_i64())
                .unwrap_or(now_ms),
            why: let_go::said_why(why),
            let_go_at: now_ms,
            said: typed
                .map(|typed| Said::Words(typed.chars().take(TYPED_AT_MOST).collect()))
                .or_else(|| chose.map(Said::Label)),
        }
    }
}

/// Every such answer standing, oldest first.
#[derive(Debug, Default)]
struct Records {
    all: Vec<One>,
    /// The file they are kept in; none for a keep read from no file,
    /// as a case's is.
    path: Option<PathBuf>,
    /// Whether the file lacks what stands, a write having failed.
    unwritten: bool,
}

impl Records {
    /// Keeps `made`, in place of one under its key, and gives the
    /// journal's line where that is one past `STAND_AT_MOST`: the
    /// oldest is then let go unread, which nothing else does, so the
    /// line says whose it was, what it asked and why it had reached
    /// nobody, for him to be told by hand (DM2UB0, 2026-12-17).
    fn made(&mut self, made: One) -> Option<String> {
        self.all.retain(|kept| kept.key() != made.key());
        self.all.push(made);
        if self.all.len() <= STAND_AT_MOST {
            return None;
        }
        let gone = self.all.remove(0);
        let said = |field: &str| gone.ask[field].as_str().map_or("", str::trim);
        let asked = Some(said("said")).filter(|said| !said.is_empty());
        Some(format!(
            "agents: an answer of the person's that reached nobody is let go unread, the \
             oldest of more than {STAND_AT_MOST} standing: what {} asked ({}) at {}: \"{}\", \
             answered at {}: \"{}\"",
            gone.address,
            said("wants"),
            quoted(said("since")),
            quoted(asked.unwrap_or_else(|| said("asked"))),
            clock::text_of(gone.answered_at),
            gone.why
        ))
    }

    /// Writes the records to their file whole, renamed into place, so
    /// a daemon stopped mid-write finds the last whole one: each as
    /// `One::entry` has it, with nothing he answered.
    fn write(&mut self) -> io::Result<()> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let answers: Vec<Value> = self.all.iter().map(One::entry).collect();
        let writing = path.with_extension("json.new");
        fs::write(&writing, json!({"v": 1, "answers": answers}).to_string())?;
        fs::rename(&writing, path)?;
        self.unwritten = false;
        Ok(())
    }

    /// Writes them (`write`), and says where that can't be done: they
    /// stand in memory all the same, and are written again at the
    /// next change.
    fn keep(&mut self) {
        if let Err(why) = self.write() {
            self.unwritten = true;
            let file = self.path.as_deref().unwrap_or(Path::new(FILE)).display();
            eprintln!("agents: can't keep {file}: {why}");
        }
    }
}

/// The answers that reached nobody, shared by the keep that makes
/// them and the ask that clears them. No part of whether two keeps
/// are alike, as nothing held beside the asks is.
#[derive(Clone, Debug, Default)]
pub struct Ungiven {
    records: Arc<Mutex<Records>>,
}

impl PartialEq for Ungiven {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Ungiven {
    /// The records, held for this call: one that panicked holding
    /// them left them whole, each change being made in one step.
    fn held(&self) -> MutexGuard<'_, Records> {
        self.records.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps that the answer `one` held reached nobody, for `why`, as
    /// it is let go at `now_ms`: every let-go that leaves no ask to
    /// say so comes through here.
    pub(super) fn made(&self, one: &Stood, why: &str, now_ms: i64) {
        let made = one.ungiven(why, now_ms);
        let mut records = self.held();
        if let Some(line) = records.made(made) {
            eprintln!("{line}");
        }
        records.keep();
    }

    /// The records `path` keeps, or none where it isn't there, with
    /// the journal's line where a file that is there can't be read,
    /// or holds entries that are no record as this daemon writes
    /// one. Of more than `STAND_AT_MOST` the newest are read. None
    /// says what he answered, whatever the file says: a program he
    /// runs may write there, and the record would show it as his.
    #[must_use = "its lines are the journal's"]
    pub fn kept_at(path: &Path) -> (Self, Vec<String>) {
        let file = path.display();
        let unread = |why: String| {
            format!(
                "agents: can't read the answers of the person's that reached nobody, {file}, \
                 so none stands: {why}"
            )
        };
        let said = match fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|why| unread(why.to_string())),
            Err(why) if why.kind() == io::ErrorKind::NotFound => Ok(Value::Null),
            Err(why) => Err(unread(why.to_string())),
        };
        let (said, mut lines) = match said {
            Ok(said) => (said, Vec::new()),
            Err(line) => (Value::Null, vec![line]),
        };
        let entries = said["answers"].as_array().map_or(&[][..], Vec::as_slice);
        let mut all: Vec<One> = entries.iter().filter_map(One::of_entry).collect();
        let left = entries.len() - all.len();
        if left > 0 {
            lines.push(format!(
                "agents: left out {left} of the {} entries in the answers of the person's \
                 that reached nobody, {file}, each with no address, no ask or no time as \
                 this daemon writes one",
                entries.len()
            ));
        }
        let over = all.len().saturating_sub(STAND_AT_MOST);
        let _ = all.drain(..over);
        let records = Records {
            all,
            path: Some(path.to_owned()),
            unwritten: false,
        };
        let kept = Self {
            records: Arc::new(Mutex::new(records)),
        };
        (kept, lines)
    }

    /// Clears each of `keys` that stands, he having read it, and
    /// gives how many did: a key unknown, or cleared before, is none.
    /// The file is written before this returns, so a daemon stopped
    /// just after serves none of them again.
    ///
    /// # Errors
    ///
    /// Why the file couldn't be written, and then nothing is cleared:
    /// the asker is told, and clears again.
    pub fn cleared(&self, keys: &[String]) -> io::Result<usize> {
        let mut records = self.held();
        let stood = records.all.clone();
        records.all.retain(|one| !keys.contains(&one.key()));
        let cleared = stood.len() - records.all.len();
        if cleared == 0 {
            return Ok(0);
        }
        if let Err(why) = records.write() {
            records.all = stood;
            return Err(why);
        }
        Ok(cleared)
    }

    /// What he answered of each record that says it, by its key, for
    /// the sealed hand-over his answers owed go by (owed.rs): the one
    /// road it takes past a start of the daemon, and it ends with his
    /// login.
    pub(super) fn answers(&self) -> Value {
        let records = self.held();
        let said = records.all.iter().filter_map(|one| {
            Some(match one.said.as_ref()? {
                Said::Label(label) => json!({"key": one.key(), "label": label}),
                Said::Words(words) => json!({"key": one.key(), "words": words}),
            })
        });
        said.collect()
    }

    /// Gives each record read from the file what he answered of it,
    /// where `handed`, what the manager hands back, says it under
    /// that record's key. One it says for a key that stands no more,
    /// he having cleared it, is served by nothing.
    pub(super) fn given_back(&self, handed: Option<&Value>) {
        let answers = handed.and_then(|handed| handed["ungiven"].as_array());
        let mut records = self.held();
        for answer in answers.into_iter().flatten() {
            let its = |one: &&mut One| one.said.is_none() && answer["key"] == one.key().as_str();
            let cut = |said: &str| said.chars().take(TYPED_AT_MOST).collect();
            let label = answer["label"]
                .as_str()
                .map(|label| Said::Label(cut(label)));
            let words = answer["words"]
                .as_str()
                .map(|words| Said::Words(cut(words)));
            if let Some(one) = records.all.iter_mut().find(its) {
                one.said = words.or(label);
            }
        }
    }

    /// The journal's line of the hour.
    pub(super) fn said(&self, _now_ms: i64) -> Option<String> {
        None
    }

    /// Writes the records again where a write of them failed.
    pub(super) fn keep(&self) {
        let mut records = self.held();
        if records.unwritten {
            records.keep();
        }
    }

    /// Each answer standing, a whole record, the oldest first.
    #[must_use]
    pub fn records(&self) -> Vec<Value> {
        self.held().all.iter().map(One::record).collect()
    }
}

impl Kept {
    /// The answers of the person's that reached nobody.
    #[must_use]
    pub fn ungiven(&self) -> Ungiven {
        self.ungiven.clone()
    }

    /// What is served of what the sessions ask: the want records
    /// (`standing`), and after them each answer that reached nobody,
    /// which is no ask and stands until he clears it.
    #[must_use]
    pub fn served(&self, made: Vec<Value>) -> Vec<Value> {
        let mut served = self.standing(made);
        served.extend(self.ungiven.records());
        served
    }
}

#[cfg(test)]
mod tests;
