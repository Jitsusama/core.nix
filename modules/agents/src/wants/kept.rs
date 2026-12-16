//! What each session asks Joel, kept at his side: the want record the
//! daemon last made of a session (wants.rs's `records`), held in a file
//! so it stands while that session is unheard, which a session moving,
//! starting again or ended is, and the node not answering makes every
//! one. Read from a session's presence alone, a question left his list
//! the moment its session's record did and came back as a new one (a
//! session's of 2026-12-15, off his list for seven minutes of a move).
//!
//! One stands until he answers it, or until its session, heard, asks
//! it no more; one he puts off stands on, said put off. His answer to
//! one whose session is unheard is kept with it and is owed that
//! session: given once it says an ask that says the same (its `sum`),
//! under whatever id or raising it comes back with, since a session
//! moved or started again counts its raisings anew. From the node
//! taking it, the ask is shown no more while its session says that
//! very raising, and is let go as its session says its presence
//! without it. Only what a record serves is kept, so no line the
//! daemon holds back and no secret's ask is in the file.
//!
//! His answer is held in this daemon's memory alone, never in the
//! file: a program he runs may write there, and an answer read from
//! it would be handed to a session as his with no press of his. So a
//! daemon started again holds each ask and no answer, and one he had
//! answered whose session is still unheard is his to answer again.
//! That is no silent loss: the file says that he answered and when,
//! never what, so the ask comes back saying when he answered it, and
//! the journal says the loss once. A mark laid there by another hand
//! makes a row say he answered before, and grants nothing.
//!
//! Long because near half of it is its cases, which reach the fields
//! no other file may: when an ask stands and when it is let go are one
//! table, and each row of it has a case.

use std::fs;
use std::io;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use crate::address::capitals;

/// The file beside the daemon's others that keeps the asks, so a daemon
/// started again still holds each one standing.
pub const FILE: &str = "wants-kept.json";

/// How long an ask whose session was unheard still stands once that
/// session is heard again without it: a session started again says its
/// presence before it raises again what it was asking, and the shell
/// gives a seat started again these thirty seconds too before it lets
/// go what he took out of For You (ForYouGone.js's `ENDED_AFTER`).
pub const BACK_FOR_MS: i64 = 30_000;

/// How long after an answer was handed to the node it may be handed
/// again, at a making of the rows, where nothing said how it went:
/// the five seconds the node is given to answer an act (acts.rs), so
/// no second try meets the first. Nothing wakes for it: the rows are
/// made as the node next says its sessions.
pub const GIVEN_AGAIN_MS: i64 = 5_000;

/// The most asks kept: each is a record and is read at every making,
/// and an ended session's ask he never answers stands for good, so
/// past these the one asked longest ago is let go, and said.
const AT_MOST: usize = 64;

/// How long his yes to an approval stays owed: a gate that says the
/// same words half a day on may guard another thing, so past this it
/// is asked of him again. The shell's own figure for an ask he took
/// out that is raised again (ForYouAsks.js, WantsLeft.js): twelve
/// hours from his press. An answer to a question stands.
const YES_STANDS_MS: i64 = 12 * 3_600_000;

/// How a session that asks him nothing now stands, as its address is
/// heard: with a presence and no ask of his, or not at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heard {
    /// It runs or is parked and says its presence, with no ask of his.
    Without,
    /// No session running or parked says a presence under the address.
    Unheard,
}

/// One ask kept.
#[derive(Clone, Debug, PartialEq)]
struct Stood {
    /// Its session's address, in capitals.
    address: String,
    /// The want record as last made of its session.
    record: Value,
    /// Whether its session was unheard when last weighed.
    unheard: bool,
    /// Since when its session, unheard before, is heard without it.
    back_at: Option<i64>,
    /// His answer, owed its session or taken for it by the node:
    /// `{ want, value | other, at }`.
    answer: Option<Value>,
    /// Whether the node took that answer for its session, which says
    /// the ask on until it reads it.
    taken: bool,
    /// When that answer was last handed to the node, untaken so far.
    tried_at: Option<i64>,
    /// Whether a line said the node missed it, so it is said once.
    missed: bool,
    /// When he gave an answer that went with the daemon holding it,
    /// before its session got it: the ask says so until he answers
    /// again or it says otherwise.
    lost_at: Option<i64>,
}

/// How handing the node an answer kept went.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Gave {
    /// The node took it for the session.
    Took,
    /// It is no answer to what the session asks now, and why.
    Refused(String),
    /// The node was never handed it, and why.
    Missed(String),
}

/// An answer to hand the node now: the session's address, the ask the
/// daemon's socket takes of an answer (wants.rs's `answer_of`), and
/// the record it answers.
#[derive(Clone, Debug, PartialEq)]
pub struct Give {
    pub address: String,
    pub ask: Value,
    pub record: Value,
}

/// The asks kept, each by its session's address and its want's id.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kept {
    asks: Vec<Stood>,
    /// Whether what the file should hold moved since it was written.
    unwritten: bool,
}

/// The id a record's want is known to its session by, its kind and
/// its start as the record says them.
fn id(record: &Value) -> String {
    format!(
        "{}@{}",
        record["wants"].as_str().unwrap_or(""),
        record["since"].as_str().unwrap_or("")
    )
}

/// The address a record's session goes by, in capitals.
fn address(record: &Value) -> String {
    capitals(record["address"].as_str().unwrap_or(""))
}

/// The count of a record's raising, null where its session says none.
fn raised(record: &Value) -> &Value {
    &record["answers"]["raised"]
}

/// Whether two records of one session are one raising of one ask:
/// the same id, saying the same, raised the same time.
fn same(kept: &Value, made: &Value) -> bool {
    id(kept) == id(made) && kept["sum"] == made["sum"] && raised(kept) == raised(made)
}

impl Stood {
    /// Whether his answer is still owed its session: given, and not
    /// yet taken for it by the node.
    fn owed(&self) -> bool {
        self.answer.is_some() && !self.taken
    }

    /// Whether his answer, a yes to an approval, is past the time one
    /// stays owed at `now_ms`.
    fn yes_is_old(&self, now_ms: i64) -> bool {
        let at = self
            .answer
            .as_ref()
            .and_then(|answer| answer["at"].as_i64());
        self.record["wants"] == "approval" && at.is_some_and(|at| now_ms - at >= YES_STANDS_MS)
    }
}

impl Kept {
    /// What `path` keeps, or none where it isn't there, with the
    /// journal's line where a file that is there can't be read, or
    /// holds entries that are no ask, so each says why none stands.
    #[must_use = "its lines are the journal's"]
    pub fn read(path: &Path) -> (Self, Vec<String>) {
        let file = path.display();
        let bytes = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return (Self::default(), Vec::new());
            }
            Err(why) => {
                let line =
                    format!("agents: can't read the asks kept, {file}, so none stands: {why}");
                return (Self::default(), vec![line]);
            }
        };
        let said: Value = match serde_json::from_slice(&bytes) {
            Ok(said) => said,
            Err(why) => {
                let line =
                    format!("agents: can't read the asks kept, {file}, so none stands: {why}");
                return (Self::default(), vec![line]);
            }
        };
        let entries = said["asks"].as_array().map_or(&[][..], Vec::as_slice);
        let read: Vec<(Stood, bool)> = entries.iter().filter_map(entry).collect();
        let left = entries.len() - read.len();
        let mut lines: Vec<String> = (left > 0)
            .then(|| {
                format!(
                    "agents: left out {left} of the {} entries in the asks kept, {file}, each \
                     with no address or no record as this daemon writes one",
                    entries.len()
                )
            })
            .into_iter()
            .collect();
        // Each answer the daemon before this one held and gave no
        // session is said once, so a reader of the journal counts it;
        // written back as lost, it is said by no later start.
        let lost = read.iter().filter(|(_, anew)| *anew);
        lines.extend(lost.map(|(one, _)| {
            format!(
                "agents: the person's answer to what {} asked at {} was lost when the \
                 daemon that held it stopped, before its session got it: it is asked of \
                 them again, saying so",
                one.address,
                one.record["since"].as_str().unwrap_or("")
            )
        }));
        let kept = Self {
            unwritten: read.iter().any(|(_, anew)| *anew),
            asks: read.into_iter().map(|(one, _)| one).collect(),
        };
        (kept, lines)
    }

    /// Writes the asks to `path` whole, renamed into place, where what
    /// it should hold moved since it was last written.
    ///
    /// # Errors
    ///
    /// Why the file couldn't be written; it is written again at the
    /// next move.
    pub fn write(&mut self, path: &Path) -> io::Result<()> {
        if !self.unwritten {
            return Ok(());
        }
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let asks: Vec<Value> = self
            .asks
            .iter()
            .map(|one| {
                // That he answered and when, never what: the time of
                // an answer still owed, which a daemon started again
                // reads as lost, and of one lost before.
                let owed = one.answer.as_ref().filter(|_| one.owed());
                json!({
                    "address": one.address,
                    "record": one.record,
                    "unheard": one.unheard,
                    "backAt": one.back_at,
                    "answeredAt": owed.and_then(|answer| answer["at"].as_i64()),
                    "lostAt": one.lost_at,
                })
            })
            .collect();
        let writing = path.with_extension("json.new");
        fs::write(&writing, json!({"v": 1, "asks": asks}).to_string())?;
        fs::rename(&writing, path)?;
        self.unwritten = false;
        Ok(())
    }

    /// Takes what the sessions ask now, `made` (wants.rs's `records`),
    /// at `now_ms`, with how each address that asks nothing stands
    /// (`heard`), and gives the journal's lines of what that ended.
    ///
    /// Each record made is kept, in place of the one kept of its ask.
    /// One kept that no record is made of stands on where its session
    /// is unheard; where that session is heard without it, it is let
    /// go at once, he having answered in its window or it having taken
    /// the ask back, unless the session was unheard until then, which
    /// keeps it for `BACK_FOR_MS`. One whose answer is owed is never
    /// let go for being asked no more; one whose answer the node took
    /// is, its session having read it, and where that session went
    /// unheard instead, the answer is owed again.
    #[must_use = "its lines are the journal's"]
    pub fn heard(
        &mut self,
        made: &[Value],
        heard: impl Fn(&str) -> Heard,
        now_ms: i64,
    ) -> Vec<String> {
        let before = self.asks.clone();
        let mut lines = Vec::new();
        for record in made {
            lines.extend(self.asked(record, now_ms));
        }
        let asking: Vec<String> = made.iter().map(address).collect();
        self.asks.retain_mut(|one| {
            if asking.contains(&one.address) {
                return true;
            }
            match (heard(&one.address), one.unheard, one.answer.is_some()) {
                (Heard::Unheard, ..) => {
                    one.unheard = true;
                    one.back_at = None;
                    one.taken = false;
                    true
                }
                (Heard::Without, _, true) => !one.taken,
                (Heard::Without, false, false) => false,
                (Heard::Without, true, false) => {
                    let back = *one.back_at.get_or_insert(now_ms);
                    now_ms - back < BACK_FOR_MS
                }
            }
        });
        lines.extend(self.bounded());
        self.unwritten |= self.asks != before;
        lines
    }

    /// Keeps the `record` a session's presence makes at `now_ms`, and
    /// lets go what else was kept of that session with no answer owed,
    /// since it asks something else now. It is the ask kept under its
    /// id, or, before that, one kept with an answer owed that says the
    /// same, whatever id or raising it had: a session moved or started
    /// again raises what it asked anew.
    ///
    /// Where his answer is owed it, the answer is marked to hand the
    /// node now (`to_give`), unless it was handed within
    /// `GIVEN_AGAIN_MS`. One whose answer was lost with a daemon is
    /// found by what it says as well, and says so on, having no
    /// answer to hand. It is let go instead, with a line, where the
    /// ask under that id says otherwise now, his words being to the
    /// other, and where it is a yes past `YES_STANDS_MS`. Where the
    /// node took his answer and this is another raising, or says
    /// otherwise, it is another ask and the answer is let go unsaid.
    fn asked(&mut self, record: &Value, now_ms: i64) -> Option<String> {
        let (address, id) = (address(record), id(record));
        let owed = self.asks.iter().find(|one| {
            one.address == address
                && (one.owed() || one.lost_at.is_some())
                && one.record["sum"] == record["sum"]
        });
        let kept = owed.map_or_else(|| id.clone(), |one| self::id(&one.record));
        self.asks
            .retain(|one| one.address != address || self::id(&one.record) == kept || one.owed());
        let at = self
            .asks
            .iter()
            .position(|one| one.address == address && self::id(&one.record) == kept);
        let Some(one) = at.map(|at| &mut self.asks[at]) else {
            self.asks.push(Stood {
                address,
                record: record.clone(),
                unheard: false,
                back_at: None,
                answer: None,
                taken: false,
                tried_at: None,
                missed: false,
                lost_at: None,
            });
            return None;
        };
        let reworded = one.record["sum"] != record["sum"];
        if reworded {
            one.lost_at = None;
        }
        let another = reworded || raised(&one.record) != raised(record);
        one.record = record.clone();
        one.unheard = false;
        one.back_at = None;
        if one.taken && another {
            one.answer = None;
            one.taken = false;
        }
        if !one.owed() {
            return None;
        }
        let why = if reworded {
            format!("what it asks under {id} says otherwise now than when he answered")
        } else if one.yes_is_old(now_ms) {
            format!(
                "his yes to what it asks under {id} is twelve hours old or more, so it is \
                 asked of him again"
            )
        } else {
            let due = one
                .tried_at
                .is_none_or(|tried| now_ms - tried >= GIVEN_AGAIN_MS);
            if due {
                one.tried_at = Some(now_ms);
            }
            return None;
        };
        one.tried_at = None;
        one.answer = None;
        Some(format!(
            "agents: his answer kept for {address} wasn't given: {why}"
        ))
    }

    /// Lets go the asks past `AT_MOST`: those whose session is unheard
    /// first, which an ended session's stay for good; among them one
    /// he answered before one he didn't, since an answer let go costs
    /// him a press when its session is back and an ask let go is off
    /// his list unmet; and of those the one asked longest ago, each
    /// with the journal's line. One whose session is heard is made
    /// again of its presence, so it costs him nothing and goes unsaid.
    fn bounded(&mut self) -> Vec<String> {
        let mut lines = Vec::new();
        while self.asks.len() > AT_MOST {
            let since = |one: &Stood| one.record["since"].as_str().unwrap_or("").to_owned();
            let first = |at: &usize| {
                let one = &self.asks[*at];
                (!one.unheard, one.answer.is_none(), since(one))
            };
            let Some(oldest) = (0..self.asks.len()).min_by_key(first) else {
                break;
            };
            let gone = self.asks.remove(oldest);
            // Said by what it costs him, so a reader of the journal
            // counts each ask that left his list unanswered.
            if !gone.unheard {
                continue;
            }
            let how = if gone.answer.is_some() {
                "his answer to it never given"
            } else {
                "unanswered, and off his list from now"
            };
            lines.push(format!(
                "agents: let go what {} asked at {}, {how}: the oldest of the asks kept, \
                 past the {AT_MOST} kept at most",
                gone.address,
                since(&gone)
            ));
        }
        lines
    }

    /// The want records served: those `made` of the sessions' presences
    /// but any that is the raising his answer is kept for, owed or
    /// taken, which is answered from what is kept and shown no more
    /// (`asked` makes what is kept say the raising made); and each ask
    /// kept whose session is unheard, said so (`unheard`) and ringing
    /// for nothing, as what stands beside it does (`also`), the oldest
    /// ask first as the records come. One of either whose answer went
    /// with a daemon says when he gave it (`answeredAt`, the name the
    /// file gives that moment), so its row tells him he answered and
    /// is asked again.
    #[must_use]
    pub fn standing(&self, made: Vec<Value>) -> Vec<Value> {
        let asking: Vec<String> = made.iter().map(address).collect();
        let answered = |record: &Value| {
            self.asks.iter().any(|one| {
                one.answer.is_some() && one.address == address(record) && same(&one.record, record)
            })
        };
        // When he gave an answer to that very raising which went with
        // the daemon holding it, so its row says he answered before.
        let lost = |record: &Value| {
            let kept = self.asks.iter().find(|one| {
                one.answer.is_none() && one.address == address(record) && same(&one.record, record)
            });
            kept.and_then(|one| one.lost_at)
        };
        let mut all: Vec<Value> = made
            .into_iter()
            .filter(|record| !answered(record))
            .map(|mut record| {
                if let Some(at) = lost(&record) {
                    record["answeredAt"] = json!(at);
                }
                record
            })
            .collect();
        for one in &self.asks {
            if one.unheard && one.answer.is_none() && !asking.contains(&one.address) {
                let mut record = one.record.clone();
                record["unheard"] = json!(true);
                if let Some(at) = one.lost_at {
                    record["answeredAt"] = json!(at);
                }
                record["rings"] = json!(false);
                for beside in record["also"].as_array_mut().into_iter().flatten() {
                    beside["rings"] = json!(false);
                }
                all.push(record);
            }
        }
        all.sort_by(|a, b| a["since"].as_str().cmp(&b["since"].as_str()));
        all
    }

    /// Keeps his `answer` to what the session at `address` asks, its
    /// session unheard, at `now_ms`; false where no such ask is kept,
    /// or it is answered already.
    pub fn answered(&mut self, address: &str, answer: &Value, now_ms: i64) -> bool {
        let address = capitals(address);
        let Some(one) = self
            .asks
            .iter_mut()
            .find(|one| one.address == address && one.unheard && one.answer.is_none())
        else {
            return false;
        };
        let mut kept = answer.clone();
        kept["at"] = json!(now_ms);
        one.answer = Some(kept);
        one.taken = false;
        one.lost_at = None;
        self.unwritten = true;
        true
    }

    /// Says put off the ask the daemon knows as `known`, where its
    /// session is unheard: no presence makes its record anew to say
    /// so (wants.rs's `asks`), and the shell leaves out of what needs
    /// him one that says it. It stands kept all the same, and is made
    /// again of its session, heard, as any put off is (`PutOff`).
    pub fn put_off(&mut self, known: &str) -> bool {
        let asked = self
            .asks
            .iter_mut()
            .find(|one| one.unheard && one.record["known"].as_str() == Some(known));
        let Some(one) = asked else {
            return false;
        };
        one.record["putOff"] = json!(true);
        self.unwritten = true;
        true
    }

    /// The answers marked at `now_ms` to hand the node (`asked`): each
    /// to the ask its session says again, named by the want that ask
    /// goes by now, which a session started again may have named
    /// anew. It names no raising, so it goes with the count the
    /// session's ask says now (wants.rs's `answer_of`).
    #[must_use]
    pub fn to_give(&self, now_ms: i64) -> Vec<Give> {
        self.asks
            .iter()
            .filter(|one| one.tried_at == Some(now_ms))
            .filter_map(|one| {
                let answer = one.answer.as_ref()?;
                let mut ask = json!({"ask": "answer", "address": one.address,
                    "want": one.record["answers"]["want"]});
                for field in ["value", "other"] {
                    if answer[field].is_string() {
                        ask[field] = answer[field].clone();
                    }
                }
                Some(Give {
                    address: one.address.clone(),
                    ask,
                    record: one.record.clone(),
                })
            })
            .collect()
    }

    /// Takes how handing the node the answer owed `address` went, and
    /// gives the journal's line where it didn't go. Taken, it is owed
    /// no more and is kept as taken, so the ask stays out of what is
    /// served while its session says that raising (`standing`).
    /// Refused, it is let go, being no answer to what stands, which is
    /// served again. Missed, it stays owed and is handed again
    /// (`asked`), which is said once.
    #[must_use = "its line is the journal's"]
    pub fn given(&mut self, address: &str, gave: &Gave) -> Option<String> {
        let address = capitals(address);
        let one = self
            .asks
            .iter_mut()
            .find(|one| one.address == address && one.tried_at.is_some())?;
        match gave {
            Gave::Took | Gave::Refused(_) => {
                one.taken = matches!(gave, Gave::Took);
                if !one.taken {
                    one.answer = None;
                }
                one.tried_at = None;
                one.missed = false;
                self.unwritten = true;
            }
            Gave::Missed(_) if one.missed => return None,
            Gave::Missed(_) => one.missed = true,
        }
        match gave {
            Gave::Took => None,
            Gave::Refused(why) => Some(format!(
                "agents: his answer kept for {address} wasn't given, so what it asks stands \
                 again: {why}"
            )),
            Gave::Missed(why) => Some(format!(
                "agents: couldn't hand the node his answer kept for {address}, so it is \
                 handed again as the rows are next made: {why}"
            )),
        }
    }

    /// How long from `now_ms` until an ask whose session came back
    /// without it is let go, so the rows are made again then with
    /// nothing heard; none while none waits.
    #[must_use]
    pub fn wait(&self, now_ms: i64) -> Option<Duration> {
        self.asks
            .iter()
            .filter_map(|one| one.back_at)
            .map(|back| back + BACK_FOR_MS)
            .min()
            .map(|due| Duration::from_millis(u64::try_from(due - now_ms).unwrap_or(0)))
    }
}

/// One entry of the file as an ask kept, or none where it says no
/// address or no record. It is read with no answer of his, whatever
/// the entry says of one: the file is no word of what he pressed.
/// What it says is when he answered, so that the ask says an answer
/// was lost, and with it whether that loss is new: of an answer the
/// daemon that wrote the file still held, rather than one said lost
/// already. A time that is no number is none.
fn entry(said: &Value) -> Option<(Stood, bool)> {
    let address = said["address"].as_str().filter(|one| !one.is_empty())?;
    let record = said["record"].as_object()?;
    let held = said["answeredAt"].as_i64();
    let stood = Stood {
        address: capitals(address),
        record: Value::Object(record.clone()),
        unheard: said["unheard"] == true,
        back_at: said["backAt"].as_i64(),
        answer: None,
        taken: false,
        tried_at: None,
        missed: false,
        lost_at: held.or_else(|| said["lostAt"].as_i64()),
    };
    Some((stood, held.is_some()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The record wants.rs makes of a question `address` asks, begun
    /// at `since` and summing as `sum`.
    fn asks(address: &str, since: &str, sum: &str) -> Value {
        json!({
            "key": format!("want:agents:{address}"),
            "kind": "want",
            "address": address,
            "wants": "question",
            "since": since,
            "sum": sum,
            "known": format!("{address} question@{since} raised:1"),
            "rings": true,
            "answers": {"want": format!("question@{since}"), "raised": 1,
                "choices": [{"value": "yes", "label": "Yes"}], "own": false},
            "also": [],
        })
    }

    const NOON: i64 = 1_797_336_000_000;
    const AT: &str = "2026-12-15T12:00:00.000Z";

    /// What is served of `made` once `kept` has heard it at `now_ms`
    /// with every other address standing as `heard` says.
    fn served(kept: &mut Kept, made: &[Value], heard: Heard, now_ms: i64) -> Vec<Value> {
        let _ = kept.heard(made, |_| heard, now_ms);
        kept.standing(made.to_vec())
    }

    /// SKIFF's ask of `sum` kept, its session gone unheard a millisecond
    /// past noon and his yes to it kept a millisecond after that.
    fn answered_unheard(sum: &str) -> Kept {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, sum)], Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        let answer = json!({"want": format!("question@{AT}"), "value": "yes"});
        assert!(
            kept.answered("SKIFF", &answer, NOON + 2),
            "the answer wasn't kept"
        );
        kept
    }

    #[test]
    fn an_ask_stands_while_its_session_is_unheard_and_says_so() {
        let mut kept = Kept::default();
        let mut asked = [asks("SKIFF", AT, "aa")];
        asked[0]["also"] = json!([{"wants": "look", "since": AT, "rings": true}]);
        let first = served(&mut kept, &asked, Heard::Unheard, NOON);
        assert_eq!(
            first,
            asked.to_vec(),
            "an ask its session says wasn't served as made"
        );

        let gone = served(&mut kept, &[], Heard::Unheard, NOON + 1_000);
        assert_eq!(
            gone.len(),
            1,
            "an ask left with its session's record: {gone:?}"
        );
        assert_eq!(
            gone[0]["unheard"], true,
            "it didn't say its session is unheard"
        );
        assert_eq!(
            (&gone[0]["rings"], &gone[0]["also"][0]["rings"]),
            (&json!(false), &json!(false)),
            "an ask kept, or what stood beside it, rang with no session to answer in"
        );
        assert_eq!(
            gone[0]["known"], asked[0]["known"],
            "it stood under another name"
        );

        let long = served(&mut kept, &[], Heard::Unheard, NOON + 86_400_000);
        assert_eq!(
            long.len(),
            1,
            "an ask left for the time its session was unheard"
        );

        let back = served(&mut kept, &asked, Heard::Unheard, NOON + 86_401_000);
        assert_eq!(
            back,
            asked.to_vec(),
            "heard again, it wasn't served as its session says it"
        );
    }

    #[test]
    fn an_ask_its_session_drops_while_heard_leaves_at_once() {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Without, NOON);
        let after = served(&mut kept, &[], Heard::Without, NOON + 1);
        assert!(
            after.is_empty(),
            "an ask its running session dropped stood on: {after:?}"
        );
        let unheard = served(&mut kept, &[], Heard::Unheard, NOON + 2);
        assert!(
            unheard.is_empty(),
            "an ask let go came back as its session went: {unheard:?}"
        );
    }

    #[test]
    fn an_ask_stands_a_while_once_its_session_is_back_without_it() {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1_000);
        let back = served(&mut kept, &[], Heard::Without, NOON + 2_000);
        assert_eq!(
            back.len(),
            1,
            "a session started again took its ask as it was heard"
        );
        assert_eq!(
            kept.wait(NOON + 2_000),
            Some(Duration::from_secs(30)),
            "nothing waits for the time it is let go at"
        );
        let within = served(&mut kept, &[], Heard::Without, NOON + 31_999);
        assert_eq!(
            within.len(),
            1,
            "it was let go before the thirty seconds ended"
        );
        let over = served(&mut kept, &[], Heard::Without, NOON + 32_000);
        assert!(
            over.is_empty(),
            "it stood past the thirty seconds: {over:?}"
        );
        assert_eq!(
            kept.wait(NOON + 32_000),
            None,
            "a wait stands with nothing kept"
        );
    }

    #[test]
    fn a_session_asking_something_else_ends_what_was_kept_of_it() {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        let next = [asks("SKIFF", "2026-12-15T12:05:00.000Z", "bb")];
        let now = served(&mut kept, &next, Heard::Unheard, NOON + 2);
        assert_eq!(
            now,
            next.to_vec(),
            "the ask its session says now wasn't the one served"
        );
        let gone = served(&mut kept, &[], Heard::Unheard, NOON + 3);
        assert_eq!(gone.len(), 1, "two asks stood for one session: {gone:?}");
        assert_eq!(
            gone[0]["sum"], "bb",
            "the ask let go was the one it asks now"
        );
    }

    #[test]
    fn his_answer_to_an_unheard_ask_is_kept_and_given_as_it_is_said_again() {
        let mut kept = Kept::default();
        let asked = [asks("SKIFF", AT, "aa")];
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        let answer = json!({"want": format!("question@{AT}"), "value": "yes"});
        assert!(
            kept.answered("skiff", &answer, NOON + 2),
            "an answer to an unheard ask wasn't kept"
        );
        assert!(
            !kept.answered("SKIFF", &answer, NOON + 3),
            "a second answer was kept over his first"
        );
        let after = served(&mut kept, &[], Heard::Unheard, NOON + 4);
        assert!(after.is_empty(), "an ask he answered stood on: {after:?}");
        assert!(
            kept.to_give(NOON + 4).is_empty(),
            "an answer was given to a session unheard"
        );

        let again = served(&mut kept, &asked, Heard::Unheard, NOON + 5);
        assert!(
            again.is_empty(),
            "an ask he answered was shown again: {again:?}"
        );
        let give = kept.to_give(NOON + 5);
        assert_eq!(
            give.len(),
            1,
            "his answer wasn't given as its session said the ask again"
        );
        assert_eq!(
            give[0].ask,
            json!({"ask": "answer", "address": "SKIFF", "want": format!("question@{AT}"),
                "value": "yes"}),
            "the answer given wasn't the one he pressed"
        );
        assert_eq!(
            give[0].record, asked[0],
            "it wasn't given against the ask as said now"
        );

        let _ = served(&mut kept, &asked, Heard::Unheard, NOON + 6);
        assert!(
            kept.to_give(NOON + 6).is_empty(),
            "an answer in the node's hands was given twice"
        );
        let missed = Gave::Missed("no node".to_owned());
        let line = kept.given("SKIFF", &missed);
        assert!(
            line.is_some_and(|line| line.contains("no node")),
            "a miss wasn't said with why"
        );
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON + 5_005);
        assert_eq!(
            kept.to_give(NOON + 5_005).len(),
            1,
            "one the node didn't take wasn't given again"
        );
        assert_eq!(
            kept.given("SKIFF", &missed),
            None,
            "a second miss was said again"
        );
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON + 10_010);
        assert_eq!(
            kept.to_give(NOON + 10_010).len(),
            1,
            "a second miss ended the giving"
        );
        assert_eq!(
            kept.given("SKIFF", &Gave::Took),
            None,
            "an answer taken was said as a fault"
        );
        let taken = served(&mut kept, &asked, Heard::Unheard, NOON + 10_011);
        assert!(
            taken.is_empty(),
            "an ask whose answer the node took was shown again: {taken:?}"
        );
        assert!(
            kept.to_give(NOON + 10_011).is_empty(),
            "an answer the node took was given again"
        );
        let _ = served(&mut kept, &[], Heard::Without, NOON + 10_012);
        let anew = served(&mut kept, &asked, Heard::Without, NOON + 10_013);
        assert_eq!(
            anew,
            asked.to_vec(),
            "the same ask, raised once its session had read his answer, wasn't shown as new"
        );
    }

    /// The node taking his answer is no word that its session read it:
    /// a session that goes before it says the ask no more is owed the
    /// answer again, and one that raises the ask again after is asking
    /// anew.
    #[test]
    fn an_answer_the_node_took_hides_one_raising_and_is_owed_again_if_its_session_goes() {
        let asked = [asks("SKIFF", AT, "aa")];
        let mut kept = answered_unheard("aa");
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON + 3);
        let _ = kept.given("SKIFF", &Gave::Took);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 4);
        let back = served(&mut kept, &asked, Heard::Unheard, NOON + 5);
        assert!(
            back.is_empty(),
            "an ask he answered was shown as its session came back: {back:?}"
        );
        assert_eq!(
            kept.to_give(NOON + 5).len(),
            1,
            "an answer taken for a session that went before reading it wasn't given again"
        );
        let _ = kept.given("SKIFF", &Gave::Took);
        let mut next = asked.clone();
        next[0]["answers"]["raised"] = json!(2);
        let shown = served(&mut kept, &next, Heard::Unheard, NOON + 6);
        assert_eq!(
            shown,
            next.to_vec(),
            "the ask raised again after his answer was taken was hidden"
        );
        assert!(
            kept.to_give(NOON + 6).is_empty(),
            "his answer went to a raising he never saw"
        );
    }

    #[test]
    fn an_answer_refused_as_it_is_given_is_owed_no_more_and_says_why() {
        let asked = [asks("SKIFF", AT, "aa")];
        let mut kept = answered_unheard("aa");
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON + 3);
        let line = kept.given(
            "SKIFF",
            &Gave::Refused("SKIFF asks something else now".to_owned()),
        );
        assert!(
            line.as_deref()
                .is_some_and(|line| line.ends_with("SKIFF asks something else now")),
            "a refusal wasn't said with why: {line:?}"
        );
        let after = served(&mut kept, &asked, Heard::Unheard, NOON + 6_000);
        assert_eq!(
            after,
            asked.to_vec(),
            "an ask whose answer was refused stayed hidden"
        );
        assert!(
            kept.to_give(NOON + 6_000).is_empty(),
            "an answer refused was given again"
        );
    }

    #[test]
    fn an_answer_is_never_given_to_an_ask_that_says_otherwise() {
        let mut reworded = answered_unheard("aa");
        let other = [asks("SKIFF", AT, "bb")];
        let lines = reworded.heard(&other, |_| Heard::Unheard, NOON + 3);
        assert_eq!(
            lines.len(),
            1,
            "an answer let go was said in {} lines",
            lines.len()
        );
        assert!(
            lines[0].contains("wasn't given"),
            "the line didn't say so: {}",
            lines[0]
        );
        assert!(
            reworded.to_give(NOON + 3).is_empty(),
            "his answer went to an ask worded anew"
        );
        assert_eq!(
            reworded.standing(other.to_vec()),
            other.to_vec(),
            "the ask worded anew was hidden"
        );
    }

    /// A session moved or started again raises its gate anew, under
    /// another id and count, so a yes owed goes to the gate that says
    /// the same; but only for half a day, a gate of the same words
    /// that long after being one he should be asked of again.
    #[test]
    fn a_yes_owed_goes_to_the_gate_raised_anew_and_not_one_half_a_day_on() {
        let answer = json!({"want": format!("approval@{AT}"), "value": "yes"});
        let mut soon = Kept::default();
        let mut yes = asks("SKIFF", AT, "aa");
        yes["wants"] = json!("approval");
        let _ = served(&mut soon, &[yes.clone()], Heard::Unheard, NOON);
        let _ = served(&mut soon, &[], Heard::Unheard, NOON + 1);
        assert!(
            soon.answered("SKIFF", &answer, NOON + 2),
            "the yes wasn't kept"
        );
        let mut late = soon.clone();
        yes["since"] = json!("2026-12-15T12:30:00.000Z");
        yes["answers"] = json!({"want": "approval@2026-12-15T12:30:00.000Z", "raised": 2,
            "choices": [{"value": "yes", "label": "Yes"}], "own": false});
        let _ = served(&mut soon, &[yes.clone()], Heard::Unheard, NOON + 3);
        let give = soon.to_give(NOON + 3);
        assert_eq!(
            give.first().map(|give| (&give.record, &give.ask["want"])),
            Some((&yes, &yes["answers"]["want"])),
            "a yes owed wasn't given to the gate that says the same, by the id and under \
             the raising its session says now"
        );
        let half_a_day_on = NOON + 2 + YES_STANDS_MS;
        let lines = late.heard(
            std::slice::from_ref(&yes),
            |_| Heard::Unheard,
            half_a_day_on,
        );
        assert!(
            lines.len() == 1 && lines[0].contains("twelve hours old"),
            "a yes let go for its age wasn't said so in one line: {lines:?}"
        );
        assert!(
            late.to_give(half_a_day_on).is_empty(),
            "a yes twelve hours old was given"
        );
        assert_eq!(
            late.standing(vec![yes.clone()]),
            vec![yes],
            "the gate his old yes was to wasn't shown to him again"
        );
    }

    /// Put off while its session was heard, it is kept as that making
    /// said it, so silence brings back to what needs him nothing he
    /// put off.
    #[test]
    fn an_ask_he_put_off_stays_put_off_once_its_session_is_unheard() {
        let mut kept = Kept::default();
        let mut asked = [asks("SKIFF", AT, "aa")];
        asked[0]["putOff"] = json!(true);
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON);
        let stood = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        assert_eq!(stood.len(), 1, "an ask put off wasn't kept: {stood:?}");
        assert_eq!(
            stood[0]["putOff"], true,
            "an ask he put off needed him again once its session went unheard"
        );
    }

    #[test]
    fn an_ask_he_puts_off_while_its_session_is_unheard_stands_kept_and_says_so() {
        let mut kept = Kept::default();
        let asked = [asks("SKIFF", AT, "aa")];
        let known = asked[0]["known"].as_str().unwrap_or("");
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON);
        assert!(
            !kept.put_off(known),
            "an ask its session says was marked here, where its record is made anew"
        );
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        assert!(
            kept.put_off(known),
            "an unheard ask he put off wasn't found"
        );
        let stood = kept.standing(Vec::new());
        assert_eq!(stood.len(), 1, "his put-off ended an ask kept: {stood:?}");
        assert_eq!(stood[0]["putOff"], true, "it didn't say it is put off");
        let back = served(&mut kept, &asked, Heard::Unheard, NOON + 2);
        assert_eq!(
            back,
            asked.to_vec(),
            "heard again, it wasn't served as its session's presence makes it"
        );
    }

    #[test]
    fn what_is_kept_is_read_back_as_it_was_written() {
        let folder = std::env::temp_dir().join(format!("wants-kept-{}", std::process::id()));
        let path = folder.join(FILE);
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        kept.write(&path)
            .unwrap_or_else(|why| panic!("the asks weren't written: {why}"));
        let (read, lines) = Kept::read(&path);
        assert!(
            lines.is_empty(),
            "a file this daemon wrote was read with lines: {lines:?}"
        );
        assert_eq!(read, kept, "what was read back isn't what was kept");
        let bytes = fs::read(&path).unwrap_or_else(|why| panic!("the file wasn't read: {why}"));
        let written: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        let entry = written["asks"][0].as_object().cloned().unwrap_or_default();
        let mut fields: Vec<&str> = entry.keys().map(String::as_str).collect();
        fields.sort_unstable();
        assert_eq!(
            (fields, &entry["record"]),
            (
                vec![
                    "address",
                    "answeredAt",
                    "backAt",
                    "lostAt",
                    "record",
                    "unheard"
                ],
                &asks("SKIFF", AT, "aa")
            ),
            "the file holds more of an ask than the record served of it and how it stands"
        );
        assert!(
            entry["answeredAt"].is_null() && entry["lostAt"].is_null(),
            "an ask he never answered was written as answered: {written}"
        );

        fs::write(&path, r#"{"v":1,"asks":[{"address":"SKIFF"},7]}"#)
            .unwrap_or_else(|why| panic!("the file wasn't written: {why}"));
        let (none, lines) = Kept::read(&path);
        assert_eq!(none, Kept::default(), "entries that are no ask were kept");
        assert_eq!(
            lines.len(),
            1,
            "entries left out were said in {} lines",
            lines.len()
        );
        assert!(
            lines[0].contains("left out 2 of the 2"),
            "the line counted otherwise: {}",
            lines[0]
        );

        fs::write(&path, "{").unwrap_or_else(|why| panic!("the file wasn't written: {why}"));
        let (none, lines) = Kept::read(&path);
        assert_eq!(
            none,
            Kept::default(),
            "a file that can't be read kept something"
        );
        assert!(
            lines[0].contains("can't read the asks kept"),
            "it wasn't said: {lines:?}"
        );
        let (none, lines) = Kept::read(&folder.join("none.json"));
        assert!(
            none == Kept::default() && lines.is_empty(),
            "no file was said as a fault"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    /// His answer lives in the daemon's memory alone. The file is one a
    /// program he runs may write, so an answer found in it is no press
    /// of his: none is written there and none is taken from there, and
    /// an ask read with one stands unanswered (HBZALA's read of
    /// 2026-12-15).
    #[test]
    fn his_answer_is_neither_written_to_the_file_nor_taken_from_it() {
        let folder = std::env::temp_dir().join(format!("wants-answers-{}", std::process::id()));
        let path = folder.join(FILE);
        let mut kept = answered_unheard("aa");
        kept.write(&path)
            .unwrap_or_else(|why| panic!("the asks weren't written: {why}"));
        let bytes = fs::read(&path).unwrap_or_else(|why| panic!("the file wasn't read: {why}"));
        let written: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        let entry = &written["asks"][0];
        assert!(
            entry.get("record").is_some()
                && entry.get("answer").is_none()
                && entry.get("taken").is_none(),
            "his answer was written to the file with its ask: {written}"
        );

        let asked = [asks("SKIFF", AT, "aa")];
        let laid = json!({"v": 1, "asks": [{"address": "SKIFF", "record": asked[0],
            "unheard": true, "backAt": null, "taken": false,
            "answer": {"want": format!("question@{AT}"), "value": "yes", "at": NOON}}]});
        fs::write(&path, laid.to_string())
            .unwrap_or_else(|why| panic!("the file wasn't written: {why}"));
        let (mut read, lines) = Kept::read(&path);
        assert!(
            lines.is_empty(),
            "an ask laid with an answer was read with lines: {lines:?}"
        );
        let stood = served(&mut read, &[], Heard::Unheard, NOON + 5);
        assert_eq!(
            stood.len(),
            1,
            "an ask read with an answer laid in its file wasn't his to answer: {stood:?}"
        );
        let again = served(&mut read, &asked, Heard::Unheard, NOON + 6);
        assert_eq!(
            again,
            asked.to_vec(),
            "said again by its session, it wasn't shown as asked"
        );
        assert!(
            read.to_give(NOON + 6).is_empty(),
            "an answer laid in the file was given the node as his"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    /// What `kept` writes to a file of its own under `name`, read back
    /// as a daemon started again reads it: what it holds, the journal's
    /// lines, and the first entry as written.
    fn started_again(kept: &mut Kept, name: &str) -> (Kept, Vec<String>, Value) {
        let folder = std::env::temp_dir().join(format!("{name}-{}", std::process::id()));
        let path = folder.join(FILE);
        kept.unwritten = true;
        kept.write(&path)
            .unwrap_or_else(|why| panic!("the asks weren't written: {why}"));
        let bytes = fs::read(&path).unwrap_or_else(|why| panic!("the file wasn't read: {why}"));
        let written: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        let (read, lines) = Kept::read(&path);
        let _ = fs::remove_dir_all(&folder);
        (read, lines, written["asks"][0].clone())
    }

    /// The file keeps that he answered an ask and when, never what,
    /// so an answer that went with the daemon holding it is no silent
    /// loss: the ask comes back saying when he answered, the journal
    /// says it once, by address and since, and nothing is given the
    /// node for it (VV0WMB's ruling of 2026-12-16).
    #[test]
    fn an_answer_lost_with_its_daemon_comes_back_saying_when_he_gave_it() {
        let mut kept = answered_unheard("aa");
        let (mut read, lines, entry) = started_again(&mut kept, "wants-lost");
        assert_eq!(
            (&entry["answeredAt"], &entry["lostAt"], entry.get("answer")),
            (&json!(NOON + 2), &Value::Null, None),
            "the file didn't say only that he answered and when: {entry}"
        );
        assert_eq!(
            lines.len(),
            1,
            "an answer lost wasn't said in one line: {lines:?}"
        );
        assert!(
            lines[0].contains("SKIFF") && lines[0].contains(AT) && lines[0].contains("was lost"),
            "the line names no loss, or neither its address nor its since: {}",
            lines[0]
        );
        let stood = served(&mut read, &[], Heard::Unheard, NOON + 5);
        let first = stood.first().cloned().unwrap_or_default();
        assert_eq!(
            (stood.len(), &first["answeredAt"], &first["unheard"]),
            (1, &json!(NOON + 2), &json!(true)),
            "the ask didn't come back saying when he answered it: {stood:?}"
        );

        // Started once more, it says so still, and the journal no more.
        let (mut twice, lines, entry) = started_again(&mut read, "wants-lost-twice");
        assert_eq!(
            (&entry["answeredAt"], &entry["lostAt"], lines.len()),
            (&Value::Null, &json!(NOON + 2), 0),
            "a loss said once was written or said as a new one: {entry} {lines:?}"
        );
        // Its session, moved, raises the same words anew: the mark
        // goes with them and no answer is handed the node.
        let mut anew = asks("SKIFF", "2026-12-15T12:05:00.000Z", "aa");
        let again = served(&mut twice, &[anew.clone()], Heard::Unheard, NOON + 9);
        anew["answeredAt"] = json!(NOON + 2);
        assert_eq!(
            again,
            vec![anew],
            "said again by its session, it didn't say he had answered"
        );
        assert!(
            twice.to_give(NOON + 9).is_empty(),
            "a mark that he answered was handed the node as an answer"
        );
        // Saying otherwise, it is another ask, which he never answered.
        let other = [asks("SKIFF", "2026-12-15T12:05:00.000Z", "bb")];
        assert_eq!(
            served(&mut twice, &other, Heard::Unheard, NOON + 10),
            other.to_vec(),
            "an ask that says otherwise was said answered before"
        );
    }

    /// His answer given again takes the mark away, and a mark that is
    /// no time is none: the file is one a program he runs may write,
    /// and what it says of an answer grants a row its words alone.
    #[test]
    fn a_mark_that_he_answered_ends_with_his_next_answer_and_is_a_time_or_nothing() {
        let mut kept = answered_unheard("aa");
        let (mut read, ..) = started_again(&mut kept, "wants-mark");
        let _ = served(&mut read, &[], Heard::Unheard, NOON + 5);
        let answer = json!({"want": format!("question@{AT}"), "value": "yes"});
        assert!(
            read.answered("SKIFF", &answer, NOON + 6),
            "an ask marked answered before wasn't his to answer again"
        );
        let (_, lines, entry) = started_again(&mut read, "wants-mark-again");
        assert_eq!(
            (&entry["answeredAt"], &entry["lostAt"], lines.len()),
            (&json!(NOON + 6), &Value::Null, 1),
            "his second answer wasn't the one the file tells of: {entry} {lines:?}"
        );

        let folder = std::env::temp_dir().join(format!("wants-forged-{}", std::process::id()));
        let path = folder.join(FILE);
        fs::create_dir_all(&folder).unwrap_or_else(|why| panic!("no folder was made: {why}"));
        let laid = json!({"v": 1, "asks": [{"address": "SKIFF", "record": asks("SKIFF", AT, "aa"),
            "unheard": true, "backAt": null, "answeredAt": "yes", "lostAt": {"value": "yes"}}]});
        fs::write(&path, laid.to_string())
            .unwrap_or_else(|why| panic!("the file wasn't written: {why}"));
        let (mut forged, lines) = Kept::read(&path);
        let stood = served(&mut forged, &[], Heard::Unheard, NOON + 5);
        let marked = stood.iter().any(|one| one.get("answeredAt").is_some());
        assert!(
            lines.is_empty() && stood.len() == 1 && !marked,
            "a mark that is no time was read as one: {lines:?} {stood:?}"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    /// As many asks as are kept at most, of S0 on, each a millisecond
    /// after the last.
    fn the_most() -> Vec<Value> {
        let since = |at: usize| format!("2026-12-15T12:00:00.{at:03}Z");
        (0..AT_MOST)
            .map(|at| asks(&format!("S{at}"), &since(at), "aa"))
            .collect()
    }

    /// An ask he answered is let go before one he never met: his
    /// answer costs him a press again, the ask would be off his list.
    #[test]
    fn past_the_most_kept_one_he_answered_goes_before_one_he_did_not() {
        let mut kept = Kept::default();
        let _ = kept.heard(&the_most(), |_| Heard::Unheard, NOON);
        let _ = kept.heard(&[], |_| Heard::Unheard, NOON + 1);
        let answer = json!({"want": "question@2026-12-15T12:00:00.005Z", "value": "yes"});
        assert!(
            kept.answered("S5", &answer, NOON + 2),
            "the answer wasn't kept"
        );
        let heard = [asks("SKIFF", "2026-12-15T11:00:00.000Z", "aa")];
        let lines = kept.heard(&heard, |_| Heard::Unheard, NOON + 3);
        assert!(
            lines.len() == 1
                && lines[0].contains("S5 asked")
                && lines[0].contains("his answer to it never given"),
            "the one let go wasn't the ask he answered, said so: {lines:?}"
        );
        let stood = kept.standing(heard.to_vec());
        assert!(
            stood.iter().any(|one| one["address"] == "S0"),
            "the oldest ask he never answered was let go ahead of one he answered"
        );
    }

    #[test]
    fn past_the_most_kept_the_oldest_of_an_unheard_session_is_let_go_and_said() {
        let mut kept = Kept::default();
        let many = the_most();
        let none = kept.heard(&many, |_| Heard::Unheard, NOON);
        let quiet = kept.heard(&[], |_| Heard::Unheard, NOON + 1);
        assert_eq!(
            (none, quiet),
            (Vec::new(), Vec::new()),
            "the most kept, and no more, was said to let one go"
        );
        let heard = [asks("SKIFF", "2026-12-15T11:00:00.000Z", "aa")];
        let lines = kept.heard(&heard, |_| Heard::Unheard, NOON + 2);
        assert_eq!(
            lines.len(),
            1,
            "one past the most was said in {} lines",
            lines.len()
        );
        assert!(
            lines[0].contains("S0 asked") && lines[0].contains("off his list"),
            "the line didn't say the oldest ask of an unheard session left his list: {}",
            lines[0]
        );
        let stood = kept.standing(heard.to_vec());
        assert_eq!(stood.len(), AT_MOST, "more stood than the most kept");
        assert_eq!(
            stood[0], heard[0],
            "the ask of a session that is heard, the oldest of all, was the one let go"
        );
    }
}
