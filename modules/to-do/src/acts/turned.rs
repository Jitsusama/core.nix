//! His done on a far to-do as its session answers it: taken, or turned
//! back, with why.
//!
//! The node says a done was put the moment its steer is written, before
//! its session reads it, and a session turns one back that it has
//! nothing waiting for, couldn't write down, or can't tell is his. Until
//! this, his row went at the node's word and nothing came back: he
//! thought it handled and its session went on waiting (DM2UB0,
//! 2026-12-17: "handed is not taken"). So each send names a talk
//! (sends.rs), the session writes how it went as lines of that talk's
//! record, `failed` with `why` where it took nothing, else `delivered`
//! and `replied`, and the node's watch of its talks brings them here,
//! read as modules/agents' receipts.rs reads an answer to an ask.
//!
//! Taken ends it. Turned back while that session still says the to-do
//! as he answered it, his done is his word no longer: its row stands
//! again, its record saying so (`turnedBack`: when it was first turned
//! back, when last, how often, and the session's own why, cut), until
//! the to-do leaves, is raised anew or asks something else of him. A
//! done there is sent anew under a new name. Nothing rings here: the
//! record's mark is the one thing a bell would read.
//!
//! A session that says nothing of a done it was handed is never read as
//! a no, by no clock: the done awaits, and once an hour the journal is
//! told how many do, each with its age, beside how many stand turned
//! back. Its record says that it awaits (`awaiting`, since when he gave
//! it), which the launcher's History reads beside his done (DM2UB0,
//! 2026-12-18). A session's why is its own words, served to the launcher and
//! never said to the journal, which is told only how long it is.

use std::sync::PoisonError;

use serde_json::{Value, json};

use super::{Acts, Afar, Answered, home, now_ms, passed};
use crate::looked::iso;
use crate::owed::Done;
use crate::stream::{asks_otherwise, done_word, said};

/// The most characters of a session's why kept and served.
const WHY_MOST: usize = 200;

/// The most turned-back dones one line of the count names.
const NAMED_MOST: usize = 6;

/// How a session answered a send of his done.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Receipt {
    Taken,
    TurnedBack(String),
}

/// That a session turned his done back: on which to-do of whose, raised
/// when, asking what (`asked`, as settled.json keeps what a put-off was
/// given on); when first and when last, in milliseconds of the epoch;
/// the session's why as last given, cut; and how often.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turned {
    pub key: String,
    pub of: String,
    pub raised: String,
    pub asked: Value,
    pub at: u64,
    pub last: u64,
    pub why: String,
    pub times: u32,
}

/// When `item` says its session raised it.
fn raised(item: &Value) -> &str {
    item["raisedAt"].as_str().unwrap_or_default()
}

impl Turned {
    /// Whether it is of `item` as that to-do reads now: raised when his
    /// done was turned back and asking the same of him, in whatever
    /// words it says the rest.
    fn stands(&self, item: &Value) -> bool {
        let same = asks_otherwise(&self.asked, item);
        self.raised == raised(item) && same.is_some_and(|changed| changed.is_empty())
    }

    /// What its to-do's record says of it.
    fn mark(&self) -> Value {
        let time = |at: u64| iso(i64::try_from(at).unwrap_or(i64::MAX));
        json!({"at": time(self.at), "last": time(self.last), "why": self.why,
            "times": self.times})
    }
}

/// One talk record of the node's as an answer to a send: the address of
/// its session, its id, and how its lines say it went, a refusal
/// wherever it sits before a taking. None where its session has said
/// neither.
fn receipt_of(record: &Value) -> Option<(String, String, Receipt)> {
    let lines = record["lines"].as_array()?;
    let stage = |line: &Value, name: &str| line["stage"] == name;
    let failed = lines.iter().rfind(|line| stage(line, "failed"));
    let receipt = match failed {
        Some(line) => Receipt::TurnedBack(line["why"].as_str().unwrap_or_default().to_owned()),
        None if (lines.iter()).any(|line| stage(line, "delivered") || stage(line, "replied")) => {
            Receipt::Taken
        }
        None => return None,
    };
    let word = |name: &str| record[name].as_str().map(str::to_owned);
    Some((word("address")?, word("id")?, receipt))
}

/// Every answer to a send that `answer`, one of the node's watch of its
/// talks, holds: of the records it says whole, and of those it says
/// changed.
pub fn receipts(answer: &Value) -> Vec<(String, String, Receipt)> {
    let lists = ["records", "changed"].map(|name| answer[name].as_array());
    let records = lists.into_iter().flatten().flatten();
    records.filter_map(receipt_of).collect()
}

/// How long `why` is, as the journal is told it, which is told none of
/// its letters.
fn why_told(why: &str) -> String {
    match why.trim().chars().count() {
        0 => "no why given".to_owned(),
        1 => "1 letter of why".to_owned(),
        count => format!("{count} letters of why"),
    }
}

/// What the journal is told of `done` turned back for the `times`-th
/// time, with `why`.
fn turned_back(done: &Done, times: u32, why: &str) -> String {
    let again = match times {
        0 | 1 => " by that session".to_owned(),
        times => format!(" again, {times} times"),
    };
    format!(
        "<4>the done given on {:?} for the session {} was turned back{again}: {}",
        done.key,
        done.address,
        why_told(why)
    )
}

/// What the journal is told of `done` taken by its session.
fn taken(done: &Done) -> String {
    format!(
        "<6>the done given on {:?} was taken by the session {}",
        done.key, done.address
    )
}

impl Acts {
    /// Takes that the session going by `address` answered the send
    /// named `id`. One that awaited no such word says nothing. Taken,
    /// the journal is told. Turned back, it is told too, and where his
    /// done still stands on that to-do as its session says it now, it
    /// is his word no longer and the to-do is marked ([`Turned`]), so
    /// its row stands again saying so. Whichever it is, the loop is
    /// woken to tell the to-do again, which awaits no longer.
    pub fn receipt(&self, address: &str, id: &str, receipt: &Receipt) {
        let Some(sends) = self.sends.get() else {
            return;
        };
        let Some(done) = sends.answered(address, id) else {
            return;
        };
        let Receipt::TurnedBack(why) = receipt else {
            sends.say(&taken(&done));
            (self.wake)();
            return;
        };
        let item = {
            let told = self.told.lock().unwrap_or_else(PoisonError::into_inner);
            let record = told.to_dos.get(&format!("to-do:{}", done.key));
            let its = record.filter(|record| home::of(record).as_ref() == Some(&done.of));
            its.map(|record| record["item"].clone())
        };
        let at = (done.key.clone(), done.of.clone());
        let mut far = self.far.lock().unwrap_or_else(PoisonError::into_inner);
        let his = far.get(&at).filter(|word| word.field == "done");
        let stands = his.is_some_and(|word| word.at == done.at && word.raised == done.raised);
        // The folder's is his word in the file, which must let it go
        // for its row to stand again (acts/home.rs).
        let home = his.is_some_and(|word| word.home);
        // A session that has the to-do's hypha loaded no longer turns
        // back every done on it, which is no word on his: the file
        // keeps it, and it is owed anew once a session can be told.
        let holds = self.holds.lock().unwrap_or_else(PoisonError::into_inner);
        let lost = stands && home && !home::held_still(&holds, &done);
        drop(holds);
        if lost {
            far.remove(&at);
            drop(far);
            sends.say(&home::lost(&done));
            (self.wake)();
            return;
        }
        let Some(item) = item.filter(|_| stands && (!home || self.unhomed(&done))) else {
            drop(far);
            sends.say(&turned_back(&done, 1, why));
            (self.wake)();
            return;
        };
        far.remove(&at);
        let times = self.mark(&done, &item, why);
        drop(far);
        sends.say(&turned_back(&done, times, why));
        (self.wake)();
    }

    /// Marks the to-do `item` that `done` was given on as turned back
    /// now with `why`, and gives how often it has been: once more than
    /// before where it was already and still asks the same, the first
    /// kept; once, anew, where it wasn't.
    fn mark(&self, done: &Done, item: &Value, why: &str) -> u32 {
        let now = now_ms();
        let why: String = why.trim().chars().take(WHY_MOST).collect();
        let mut turned = self.turned.lock().unwrap_or_else(PoisonError::into_inner);
        let its = |one: &Turned| one.key == done.key && one.of == done.of;
        if let Some(one) = turned.iter_mut().find(|one| its(one) && one.stands(item)) {
            one.last = now;
            one.why = why;
            one.times = one.times.saturating_add(1);
            return one.times;
        }
        turned.retain(|one| !its(one));
        turned.push(Turned {
            key: done.key.clone(),
            of: done.of.clone(),
            raised: raised(item).to_owned(),
            asked: json!({"said": said(item), "done": done_word(item)}),
            at: now,
            last: now,
            why,
            times: 1,
        });
        1
    }

    /// Says on each of `records` whose to-do stands turned back that it
    /// does (`turnedBack`), and forgets each mark whose to-do is told
    /// no longer, is another's, was raised anew or asks something else.
    pub(super) fn turning(&self, records: &mut [Value]) {
        let mut turned = self.turned.lock().unwrap_or_else(PoisonError::into_inner);
        turned.retain(|one| {
            let key = format!("to-do:{}", one.key);
            let its = |record: &&mut Value| record["key"] == key.as_str();
            let record = records.iter_mut().find(its);
            let record = record.filter(|record| home::of(record).as_ref() == Some(&one.of));
            let Some(record) = record.filter(|record| one.stands(&record["item"])) else {
                return false;
            };
            record["turnedBack"] = one.mark();
            true
        });
    }

    /// Says on each of `records` whose done was handed to its session,
    /// which has said nothing of it, that it awaits that word
    /// (`awaiting`), since when he gave it: his row stays away
    /// meanwhile, so this is all a reader can show him of it. One still
    /// owed, its hand under way or refused, awaits no word of a session
    /// it hasn't reached, and one given on a saying its session (`afar`)
    /// has since raised anew is no done on this to-do. The folder's
    /// to-do says it as a far one does, for a done on the folder's
    /// alone (acts/home.rs).
    pub(super) fn awaited(&self, records: &mut [Value], afar: &Afar) {
        let Some(sends) = self.sends.get() else {
            return;
        };
        let awaited = sends.awaited();
        if awaited.is_empty() {
            return;
        }
        let owed = sends.owed();
        let far = self.far.lock().unwrap_or_else(PoisonError::into_inner);
        for record in records {
            let Some((key, of)) = home::place(record) else {
                continue;
            };
            let word = far.get(&(key.to_owned(), of.clone()));
            let says = afar.get(key).filter(|says| says.of == of);
            let says = says.filter(|says| word.is_some_and(|word| word.home == says.home));
            let raised = says.map(|says| says.raised);
            let its = |done: &Done| done.key == key && done.of == of && Some(done.raised) == raised;
            let handed = awaited.iter().map(|(done, _)| done).rfind(|done| its(done));
            let Some(done) = handed.filter(|_| !owed.iter().any(|(done, _)| its(done))) else {
                continue;
            };
            let since = iso(i64::try_from(done.at).unwrap_or(0));
            record["awaiting"] = json!({"since": since});
        }
    }

    /// Each to-do that stands turned back, for far/kept.rs to keep
    /// beside it.
    pub fn turned(&self) -> Vec<Turned> {
        let turned = self.turned.lock();
        turned.unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Takes what was kept from before the daemon started: his `dones`,
    /// each his word again ([`Acts::restore`]), and `marks`, each to
    /// stand again once its to-do is told as it was.
    pub fn restored(&self, dones: &[Answered], marks: Vec<Turned>) {
        self.restore(dones);
        *self.turned.lock().unwrap_or_else(PoisonError::into_inner) = marks;
    }

    /// What the journal is told once an hour, at `now` in milliseconds
    /// of the epoch, of his dones handed to a session that has said
    /// nothing of them, the longest awaited first, as a warning where
    /// there are any, and of those that stand turned back. Nothing
    /// where the daemon follows no node.
    pub fn awaiting(&self, now: u64) -> Vec<String> {
        let Some(sends) = self.sends.get() else {
            return Vec::new();
        };
        let awaited = sends.awaited();
        let awaited: Vec<&Done> = awaited.iter().map(|(done, _)| done).collect();
        let level = if awaited.is_empty() { 6 } else { 4 };
        let turned = self.turned();
        let name = |one: &Turned| {
            let of = one.of.split('/').next().unwrap_or_default();
            match one.times {
                0 | 1 => format!("{:?} for {of}, once", one.key),
                times => format!("{:?} for {of}, {times} times", one.key),
            }
        };
        let names: Vec<String> = turned.iter().take(NAMED_MOST).map(name).collect();
        let more = match turned.len().saturating_sub(NAMED_MOST) {
            0 => String::new(),
            more => format!("; and {more} more"),
        };
        let back = match turned.len() {
            0 => "0".to_owned(),
            count => format!("{count} ({}{more})", names.join("; ")),
        };
        vec![
            format!(
                "<{level}>a done of the person's handed to a session that has said nothing \
                 of it: {}",
                passed::named(&awaited, now)
            ),
            format!(
                "<6>a done of the person's turned back by its session, whose row waits on \
                 the person again: {back}"
            ),
        ]
    }
}
