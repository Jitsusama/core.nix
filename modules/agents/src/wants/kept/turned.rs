//! An answer of the person's that its session turned back: the mark
//! an ask bears of it.
//!
//! The node says an answer was put the moment its steer is written,
//! and its session may still take nothing of it: one to an ask it
//! raised again since, say. The session says so on the lines of the
//! talk the answer named (receipts.rs), and until this only the
//! launcher read that, into a memory it lost at a restart, so a row
//! the person had answered stood there as if they never had. The ask
//! bears it instead: when the first answer to it was turned back, why
//! the newest was and how many were, kept in the file and served on
//! its row as `turnedBack` (DM2UB0, 2026-12-17).
//!
//! An ask is tied to an answer by the talk that answer named
//! (`Tie`). One steered at once names the launcher's, which the
//! keep is told with the node's taking (`Kept::took`). One kept and
//! handed later named none, so its session wrote no receipt and a
//! turning back of it could not be known: each handing names a talk
//! of the daemon's own minting (`receipts::minted`). Handed twice,
//! the second refused because its session had the first, is no
//! turning back, so the talks of one answer's handings are kept
//! together and a refusal counts only where none before it was
//! taken.
//!
//! The mark is the ask's and not one raising's, since raised again
//! is the very reason an answer is turned back. It goes with the
//! ask, where the ask says otherwise or goes by another id
//! (`Stood::said_again`), and once a later answer to it is taken.
//! It rings nothing.
//!
//! An answer steered at once is kept by nobody, so its ask is
//! served all the while and the mark is all there is to say of a
//! turning back; until its session says how it went, and then
//! until a presence of its written after it took the answer is
//! heard, the ask is said held beside its want (`answer_held.rs`).
//! One
//! kept, which the node took, hides its ask while its session says
//! that raising: turned back, it reached nobody, and hidden the ask
//! would be a request of his standing unanswered that he cannot
//! know of. Its keep ends there as a let-go's does
//! (`Stood::let_go_turned`): the ask is served at that making
//! saying when he answered, why and with his words put back, and
//! the answer is not handed again, since its session would turn it
//! back again. What a session gives as
//! its why is that session's own text, so the journal says how many
//! letters it was, as the to-do daemon does of a far session's, and
//! never the letters.

use serde_json::{Value, json};

use super::{Kept, Out, Stood, address, id, left, quoted};
use crate::receipts::{self, Went};

mod again;
mod parted;

/// The most talks kept of one answer's handings, the newest.
const HANDED_AT_MOST: usize = 8;

/// The most letters kept and served of why a session turned an
/// answer back.
const WHY_AT_MOST: usize = 600;

/// Why an answer is let go where it was turned back and another
/// session had begun under its address, as its row says it to him
/// in place of `let_go::TURNED`: the session that asked may have
/// ended, so nothing says it turned anything back (`turned_why`;
/// VV0WMB, 2026-12-17).
pub(super) const BY_NEW: &str = "a new session took its place and turned the answer back";

/// What ties an ask kept to the answers handed for it, and the mark
/// of one turned back.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Tie {
    /// The talks his answer to it was handed under, the node taking
    /// each, oldest first: its session is read by the last.
    handed: Vec<String>,
    /// When he gave the answer those handings are of, where it was
    /// kept; none for one steered at once, which is handed once.
    of: Option<i64>,
    /// That an answer to it was turned back.
    mark: Option<Mark>,
    /// What he answered under the talk handed last, where that was
    /// steered at once and so kept by nobody: `{ value | other }`,
    /// in memory alone, for the record of one turned back after
    /// its ask left (`parted.rs`).
    gave: Option<Value>,
    /// How far its session is known to be with the answer handed
    /// last, in memory alone: the node's talks drop a receipt in
    /// time, and an answer read is read for good.
    reading: Reading,
}

/// How far a session is known to be with an answer handed it
/// (`answer_held.rs`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Reading {
    /// It has said nothing of the answer.
    #[default]
    Unread,
    /// It said it took the answer, at this moment by its own clock
    /// where its word bore one, and no presence of its written
    /// after that has been heard.
    Taken(Option<i64>),
    /// It took the answer, and what its presence asks is of after.
    Read,
}

/// That a session turned back an answer to an ask.
#[derive(Clone, Debug, PartialEq)]
struct Mark {
    /// When the first was read as turned back.
    at: i64,
    /// Why the newest was, as its session said, cut at `WHY_AT_MOST`.
    why: String,
    /// How many were.
    times: u64,
    /// The talk of the one counted last, so none is counted twice.
    last: String,
}

/// What its session said of the answer last handed for an ask.
enum Read {
    /// Nothing that moves its mark.
    Nothing,
    /// It took the answer, and when it said so where its word bore
    /// a time.
    Took(Option<i64>),
    /// It took nothing of it, and why.
    Back(String),
}

impl Tie {
    /// Takes that the node took an answer steered at once, which
    /// named `talk`: an answer of its own, whatever was handed
    /// before. One naming no talk is tied to nothing, its session
    /// writing no receipt.
    pub(super) fn answered(&mut self, talk: Option<&str>) {
        self.handed = talk.map(str::to_owned).into_iter().collect();
        self.of = None;
        self.gave = None;
        self.reading = Reading::Unread;
    }

    /// Whether the answer handed last named a talk, and its session
    /// is not yet known to ask what it asks having read that answer.
    pub(super) fn awaits_reading(&self) -> bool {
        !self.handed.is_empty() && self.reading != Reading::Read
    }

    /// Takes that its session said it took the answer handed last,
    /// at `at` by its own clock: the first such word stands, the
    /// node saying a receipt again at each making.
    fn took(&mut self, at: Option<i64>) {
        if self.reading == Reading::Unread {
            self.reading = Reading::Taken(at);
        }
    }

    /// Ends the wait on a presence written after its session took
    /// the answer, its presence last `written` then: where that is
    /// later than the taking, or where either bears no time, so
    /// that nothing tells the later and the taking ends the wait.
    /// Gives whether a time told it, and none where no wait ended.
    pub(super) fn reads_past(&mut self, written: Option<i64>) -> Option<bool> {
        let Reading::Taken(took) = self.reading else {
            return None;
        };
        let timed = took.zip(written);
        if timed.is_some_and(|(took, written)| written <= took) {
            return None;
        }
        self.reading = Reading::Read;
        Some(timed.is_some())
    }

    /// Takes that the node took the answer he gave at `gave_at`,
    /// kept and handed under `talk`: one more handing of that
    /// answer, or the first of another.
    fn handed(&mut self, talk: String, gave_at: Option<i64>) {
        if gave_at.is_none() || self.of != gave_at {
            self.handed.clear();
        }
        self.of = gave_at;
        self.gave = None;
        self.reading = Reading::Unread;
        self.handed.push(talk);
        let over = self.handed.len().saturating_sub(HANDED_AT_MOST);
        drop(self.handed.drain(..over));
    }

    /// Writes itself into an ask's `entry` of the file: the talk
    /// last handed, those before it of the same answer and when
    /// that answer was given, and the mark with the talk it last
    /// counted.
    pub(super) fn written(&self, entry: &mut Value) {
        if let Some((talk, earlier)) = self.handed.split_last() {
            entry["talk"] = json!(talk);
            if !earlier.is_empty() {
                entry["talkEarlier"] = json!(earlier);
            }
            if let Some(of) = self.of {
                entry["talkOf"] = json!(of);
            }
        }
        if let Some(mark) = &self.mark {
            entry["turned"] = json!({"at": mark.at, "why": mark.why, "times": mark.times,
                "last": mark.last});
        }
    }

    /// What an ask's entry of the file, `said`, keeps of it. Only a
    /// talk that is an answer's is one, and a mark is whole or none,
    /// the file being one another hand may write.
    pub(super) fn read(said: &Value) -> Self {
        let answers = |talk: &&str| receipts::is_answers(talk);
        let last = said["talk"].as_str().filter(answers);
        let earlier = said["talkEarlier"].as_array().filter(|_| last.is_some());
        let earlier = earlier.into_iter().flatten().filter_map(Value::as_str);
        let turned = &said["turned"];
        let mark = || {
            Some(Mark {
                at: turned["at"].as_i64()?,
                why: cut(turned["why"].as_str()?),
                times: turned["times"].as_u64().filter(|times| *times > 0)?,
                last: turned["last"].as_str().filter(answers)?.to_owned(),
            })
        };
        Self {
            handed: earlier
                .filter(answers)
                .chain(last)
                .map(str::to_owned)
                .collect(),
            of: said["talkOf"].as_i64(),
            mark: mark(),
            gave: None,
            reading: Reading::Unread,
        }
    }

    /// Says on a `record` served that an answer to it was turned
    /// back: when the first was, in milliseconds as `answeredAt` is,
    /// why the newest was and how many were.
    fn says(&self, record: &mut Value) {
        if let Some(mark) = &self.mark {
            record["turnedBack"] = json!({"at": mark.at, "why": mark.why, "times": mark.times});
        }
    }

    /// What `went` says of the answer last handed, for a session at
    /// `address`: taken, or turned back where that talk was not
    /// counted already and no handing of the same answer before it
    /// was taken.
    fn read_of(&self, address: &str, went: &[Went]) -> Read {
        let Some((talk, earlier)) = self.handed.split_last() else {
            return Read::Nothing;
        };
        let said = |talk: &String| {
            went.iter()
                .find(|one| one.address == address && one.id == *talk)
        };
        let how = |talk: &String| said(talk).map(|one| one.why.as_ref());
        match how(talk) {
            None => Read::Nothing,
            Some(None) => Read::Took(said(talk).and_then(|one| one.at)),
            Some(Some(why)) => {
                let counted = |mark: &Mark| mark.last == *talk;
                let before = earlier.iter().any(|talk| how(talk) == Some(None));
                if before || self.mark.as_ref().is_some_and(counted) {
                    Read::Nothing
                } else {
                    Read::Back(why.clone())
                }
            }
        }
    }

    /// Whether the session at `address` says among `went` that it
    /// took a handing of the answer he gave at `gave_at`: any of
    /// the handings kept, which are that answer's, so one taken is
    /// known though a later one is all that is owed a word
    /// (passed.rs).
    pub(super) fn read_taken(&self, address: &str, went: &[Went], gave_at: Option<i64>) -> bool {
        let took = |talk: &String| {
            let its = |one: &Went| one.address == address && one.id == *talk;
            went.iter().any(|one| its(one) && one.why.is_none())
        };
        gave_at.is_some() && self.of == gave_at && self.handed.iter().any(took)
    }

    /// Counts one more answer turned back at `now_ms` for `why`,
    /// the one handed last, and gives how many that makes.
    fn counted(&mut self, why: &str, now_ms: i64) -> u64 {
        let last = self.handed.last().cloned().unwrap_or_default();
        let mark = self.mark.get_or_insert(Mark {
            at: now_ms,
            why: String::new(),
            times: 0,
            last: String::new(),
        });
        mark.why = cut(why);
        mark.times += 1;
        mark.last = last;
        mark.times
    }
}

/// `why` as it is kept and served: without the space around it, and
/// `WHY_AT_MOST` letters of it at the most.
fn cut(why: &str) -> String {
    why.trim().chars().take(WHY_AT_MOST).collect()
}

/// What the journal says of a session's `why`: how many letters it
/// was as it came, never the letters, which are that session's own.
fn letters(why: &str) -> String {
    if why.trim().is_empty() {
        return "no why given".to_owned();
    }
    format!("{} letters of why", why.chars().count())
}

impl Stood {
    /// The ask as the journal's lines open on it: whose it is, its
    /// kind and when it was asked.
    pub(super) fn named(&self) -> String {
        format!(
            "agents: {}'s {} at {}",
            self.address,
            quoted(left::kind(&self.record)),
            quoted(self.record["since"].as_str().unwrap_or(""))
        )
    }

    /// Takes that the node took his answer, handed at `tried_ms` as
    /// `out` says: handed as an answer, it went under the talk
    /// minted for that moment (`Kept::to_give`), which is tied to
    /// the ask. His words alone and words under the header are
    /// talks, which answer no ask and say nothing back, but for
    /// his words alone that name a raising, which go as an answer
    /// under that talk too (`Kept::to_give`).
    pub(super) fn tied(&mut self, out: Out, tried_ms: i64) {
        let kept = self.answer.as_ref();
        let named = out == Out::Said && kept.is_some_and(|answer| answer["raised"].is_number());
        if out == Out::Answer || named {
            let gave = self
                .answer
                .as_ref()
                .and_then(|answer| answer["at"].as_i64());
            self.turned.handed(receipts::minted(tried_ms), gave);
        }
    }
}

/// One answer read as turned back and not said yet: whose ask it
/// was to and which, and the line for each way it is said.
#[derive(Clone, Debug)]
struct Turn {
    address: String,
    want: String,
    /// The line where the ask stands, which names it.
    stands: String,
    /// The line where it stands no more, which names its session
    /// alone.
    lowered: String,
    /// The line of its keep's end, said after `stands`, where the
    /// answer was kept.
    let_go: Option<String>,
    /// The ask as it was kept when this was read, and when that
    /// was: what a record is made of where it stands no more.
    was: (Stood, i64),
}

/// The answers read as turned back at this making and not said yet,
/// and the lines of what else the reading found, said after them
/// (`again.rs`), each held for one making; and the ties of asks
/// that left with a talk unread, which wait on (`parted.rs`). All in
/// memory alone.
#[derive(Clone, Debug, Default)]
pub(super) struct Unsaid(Vec<Turn>, Vec<String>, parted::Parted);

impl PartialEq for Unsaid {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Kept {
    /// Reads among the node's talk `records`, whole, how its session
    /// took the answer last handed for each ask, at `now_ms`. One
    /// turned back marks its ask, or counts once more on its mark,
    /// and is held to be said (`turned_said`); the ask is no longer
    /// one he answered and the node took (`Steered`), so it leaves
    /// as one its session asks no more. Where the answer was kept,
    /// the keep ends and the ask stands again
    /// (`Stood::let_go_turned`); one whose next handing is with the
    /// node ends as that handing does (`again.rs`). One taken ends
    /// the mark, and is said where its answer was let go as turned
    /// back (`Stood::taken_after`).
    ///
    /// Read before the asks are heard at a making (`heard`), so a
    /// leaving said there is said knowing it. A receipt that comes
    /// after its ask left is read by the tie kept apart as it left
    /// (`parted.rs`).
    pub fn turned_back<'a>(&mut self, records: impl Iterator<Item = &'a Value>, now_ms: i64) {
        let tied = |one: &Stood| !one.turned.handed.is_empty();
        if !self.asks.iter().any(tied) && self.unsaid.2.is_empty() {
            return;
        }
        let went = receipts::each(records);
        let apart = self.unsaid.2.read(&went, &self.ungiven, now_ms);
        self.unsaid.1.extend(apart);
        for at in 0..self.asks.len() {
            let one = &mut self.asks[at];
            // A handing its session says it took marks the answer
            // read, and spends a yes to a gate (passed.rs).
            self.unwritten |= self.passed.read(one, &went, now_ms);
            if let Some(line) = one.silent_let_go(now_ms) {
                self.unsaid.1.push(line);
                self.unwritten = true;
            }
            let why = match one.turned.read_of(&one.address, &went) {
                Read::Nothing => continue,
                Read::Took(at) => {
                    self.unsaid.2.took(one);
                    one.turned.took(at);
                    if one.turned.mark.take().is_some() {
                        self.unsaid.1.extend(one.taken_after());
                        self.unwritten = true;
                    }
                    continue;
                }
                Read::Back(why) => why,
            };
            let times = one.turned.counted(&why, now_ms);
            let whose = one.named();
            let again = if times > 1 {
                format!(" again, {times} times")
            } else {
                String::new()
            };
            let said = letters(&why);
            let was = (one.clone(), now_ms);
            let let_go = one.turned_ends(now_ms).then(|| one.let_go_turned(now_ms));
            self.unsaid.0.push(Turn {
                address: one.address.clone(),
                want: id(&one.record),
                stands: format!("{whose} had the person's answer turned back{again}: {said}"),
                lowered: parted::lowered(&one.address, &why),
                let_go,
                was,
            });
            self.steered.forget(&self.asks[at]);
            self.unwritten = true;
        }
    }

    /// The journal's line of each answer `turned_back` read as
    /// turned back, once the asks were heard: by its ask where that
    /// stands marked still, the end of its keep after it, and else
    /// by its session alone, the ask being one it asks no more,
    /// which has no row to bear a mark or to stand again: that one
    /// stands as a record that asks nothing (`ungiven/turned.rs`).
    /// The lines of what else the reading found come after them.
    #[must_use = "its lines are the journal's"]
    pub fn turned_said(&mut self) -> Vec<String> {
        let unsaid = std::mem::take(&mut self.unsaid.0);
        let after = std::mem::take(&mut self.unsaid.1);
        let stands = |turn: &Turn| {
            let marked = |one: &Stood| {
                one.address == turn.address
                    && id(&one.record) == turn.want
                    && one.turned.mark.is_some()
            };
            self.asks.iter().any(marked)
        };
        let lines = |turn: Turn| {
            if stands(&turn) {
                std::iter::once(turn.stands).chain(turn.let_go)
            } else {
                let (was, at) = &turn.was;
                self.ungiven.made_turned(was, was.turned.gave(), *at);
                std::iter::once(turn.lowered).chain(None)
            }
        };
        unsaid.into_iter().flat_map(lines).chain(after).collect()
    }

    /// Says on a `record` served that an answer to the ask it is of
    /// was turned back (`Tie::says`), where the ask kept under its
    /// session and its id bears the mark.
    pub(super) fn says_turned(&self, record: &mut Value) {
        let at = address(record);
        let stood =
            |one: &&Stood| one.address == at && !one.beside() && id(&one.record) == id(record);
        if let Some(one) = self.asks.iter().find(stood) {
            one.turned.says(record);
        }
    }
}

// Open to the keep's other cases, so that those of a yes that passes a
// gate make the rows by the one making here and not by a copy of it.
#[cfg(test)]
pub(super) mod tests;
