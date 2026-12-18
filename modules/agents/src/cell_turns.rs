//! One cell's model calls one by one, as the spend watch keeps them:
//! what its ask `turns` answers of a session (spend-watch's README, A
//! Session's Turns), read into what the place `cell/<ADDRESS>/turns`
//! is made of (`place`), and kept for the one cell whose place the
//! launcher shows.
//!
//! The watch prices every kept turn of the session at each ask, so it
//! is asked only as that place comes to be shown and as its Earlier
//! row is pressed (`asked`), never by a clock and never for a place
//! only watched: the shell watches a place ahead of the step into it,
//! as the selection rests on its row. What was read stands until the
//! place is shown anew, and is asked for the session the place was
//! last made of, so what is asked and what is read are one session's.
//!
//! It is this machine's alone. The watch answers on its local socket
//! and nothing of a turn enters a file it writes, so nothing here is
//! written anywhere either: one cell's page of turns is held in
//! memory, and let go as the launcher shuts.
//!
//! A turn's dollars are an estimate from that turn alone (the watch's
//! `turns_asked.rs`): nothing here sums them, and no sum of them is
//! set beside what the session spent.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::SyncSender;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use serde_json::Value;

use crate::sprout::Unanswered;

pub mod asked;
pub mod place;

/// The last part of the place's name, after the cell's own.
pub const LIST: &str = "turns";

/// The places' own ask that Earlier's Return makes: the cell's
/// `address` and `before`, the `at` of the last turn its page holds.
pub const ASK: &str = "turns";

/// How many turns one page asks the watch for: with what they are over
/// above them and Earlier below, the fifty rows a list holds at the
/// most. The watch never splits the turns of one millisecond, so a
/// page may hold more by them.
pub const PAGE: usize = 48;

/// The most turns an answer may hold and be read: the most the watch
/// answers any ask with, and room for those of one millisecond past
/// it. The watch is this machine's own, but what it says is drawn, so
/// an answer past any it could give is no answer.
const MOST: usize = 256;

/// The longest a turn's model, kind or budget may be and be read, in
/// bytes: each is drawn on a row.
const LONGEST: usize = 256;

/// The tokens of one turn, as its log counts them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tokens {
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub cache_write: u64,
}

/// One turn as the watch answers it.
#[derive(Clone, Debug, PartialEq)]
pub struct Turn {
    /// When, in milliseconds since 1970.
    pub at: i64,
    pub model: String,
    /// As its log says it: `agent`, `compaction` or `side:<extension>`.
    pub kind: String,
    /// The plan or key it drew on, by the watch's name for it.
    pub budget: String,
    pub dollars: f64,
    pub estimated: bool,
    pub tokens: Tokens,
}

/// What every turn the watch keeps of the session is over.
#[derive(Clone, Debug, PartialEq)]
pub struct Over {
    /// Its oldest kept turn's moment, or where it keeps none, when the
    /// days it keeps began.
    pub since: i64,
    pub count: u64,
    /// Both left out under five turns.
    pub median: Option<f64>,
    pub p95: Option<f64>,
}

/// One page of a session's turns, newest first.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub turns: Vec<Turn>,
    /// Whether the watch keeps a turn older than these.
    pub more: bool,
    pub over: Over,
}

/// An amount of dollars as an answer holds one: a number, and never
/// less than nothing.
fn amount(said: &Value) -> Option<f64> {
    said.as_f64()
        .filter(|amount| amount.is_finite() && *amount >= 0.0)
}

impl Turn {
    /// The turn `said` holds, or none where any of it is missing or of
    /// another shape: a turn read in part would say a figure the watch
    /// never gave.
    fn read(said: &Value) -> Option<Self> {
        let text = |field: &str| {
            let text = said[field].as_str().filter(|text| text.len() <= LONGEST);
            text.map(str::to_owned)
        };
        let count = |field: &str| said["tokens"][field].as_u64();
        Some(Self {
            at: said["at"].as_i64()?,
            model: text("model")?,
            kind: text("kind")?,
            budget: text("budget")?,
            dollars: amount(&said["dollars"])?,
            estimated: said["estimated"].as_bool()?,
            tokens: Tokens {
                input: count("input")?,
                output: count("output")?,
                cache_read: count("cache_read")?,
                cache_write: count("cache_write")?,
            },
        })
    }

    /// Whether its cache had gone cold: it read nothing from the cache
    /// and wrote to it, which is where a session pays again for what
    /// it already held. `first` is whether it is the first turn on
    /// its model the watch keeps of the session, which had nothing to
    /// read.
    #[must_use]
    pub fn cold(&self, first: bool) -> bool {
        !first && self.tokens.cache_read == 0 && self.tokens.cache_write > 0
    }

    /// Whether the watch says it as nothing, and not estimated: a
    /// plan's turn, which costs nothing past the plan's price, or one
    /// on a key whose list price is nothing. Its budget tells the two
    /// apart (`place`).
    #[must_use]
    pub fn nought(&self) -> bool {
        self.dollars == 0.0 && !self.estimated
    }
}

impl Over {
    fn read(said: &Value) -> Option<Self> {
        // Left out is none said; there and of another shape is no
        // answer at all.
        let quantile = |field: &str| match said.get(field) {
            None | Some(Value::Null) => Some(None),
            Some(said) => amount(said).map(Some),
        };
        Some(Self {
            since: said["since"].as_i64()?,
            count: said["count"].as_u64()?,
            median: quantile("median")?,
            p95: quantile("p95")?,
        })
    }
}

impl Page {
    /// The page `said` holds, or none where it isn't the contract's
    /// shape whole.
    fn read(said: &Value) -> Option<Self> {
        let turns = said["turns"].as_array()?;
        let turns = turns.iter().take(MOST + 1).map(Turn::read);
        let turns = turns.collect::<Option<Vec<_>>>()?;
        Some(Self {
            turns: Some(turns).filter(|turns| turns.len() <= MOST)?,
            more: said["more"].as_bool()?,
            over: Over::read(&said["over"])?,
        })
    }

    /// The `at` Earlier asks the next page before: its last turn's, as
    /// the whole number the watch gave.
    #[must_use]
    pub fn before(&self) -> Option<i64> {
        self.turns.last().filter(|_| self.more).map(|turn| turn.at)
    }
}

/// Why turns that exist can't be said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unsaid {
    /// The watch is being asked, or is asked as the place is shown.
    Asking,
    /// The watch's socket can't be reached, or none is named.
    Unreached,
    /// The watch took the ask and said nothing in time.
    Silent,
    /// The watch has priced no pass yet, or serves only what was
    /// written (`not-answering`).
    NotAnswering,
    /// The watch couldn't read its history (`not-done`).
    NotDone,
    /// The watch knows no such ask, being from before it.
    Older,
    /// The watch refused by a code this doesn't know.
    Refused,
    /// The watch's answer isn't the contract's shape.
    Misshapen,
}

impl Unsaid {
    /// The word of `agents:spend:turns` that says it.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Asking => "asking",
            Self::Unreached => "unreached",
            Self::Silent => "silent",
            Self::NotAnswering => "notAnswering",
            Self::NotDone => "notDone",
            Self::Older => "older",
            Self::Refused => "refused",
            Self::Misshapen => "misshapen",
        }
    }
}

/// What one ask of the watch came to.
#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    Page(Page),
    /// The watch holds no log of the session (`no-session`): no figure
    /// exists, which is said in words and never as the unread mark.
    NoSession,
    Unsaid(Unsaid),
}

impl Answer {
    /// What the watch's `reply` to the ask says, or that it gave none.
    pub(crate) fn of(reply: Result<Value, Unanswered>) -> Self {
        match reply {
            Ok(reply) => Self::read(&reply),
            Err(Unanswered::Unreached(_)) => Self::Unsaid(Unsaid::Unreached),
            Err(Unanswered::Silent) => Self::Unsaid(Unsaid::Silent),
        }
    }

    /// What the line `reply` says: its refusal by `error.code`, else
    /// its page.
    #[must_use]
    pub fn read(reply: &Value) -> Self {
        let Some(error) = reply.get("error").filter(|error| !error.is_null()) else {
            return Page::read(reply).map_or(Self::Unsaid(Unsaid::Misshapen), Self::Page);
        };
        match error["code"].as_str() {
            Some("no-session") => Self::NoSession,
            Some("not-answering") => Self::Unsaid(Unsaid::NotAnswering),
            Some("not-done") => Self::Unsaid(Unsaid::NotDone),
            Some("unknown-ask") => Self::Unsaid(Unsaid::Older),
            Some(_) => Self::Unsaid(Unsaid::Refused),
            None => Self::Unsaid(Unsaid::Misshapen),
        }
    }
}

/// What is held of one cell's turns.
#[derive(Clone, Debug, PartialEq)]
pub enum Read {
    Unsaid(Unsaid),
    NoSession,
    /// The page shown, and how the ask for the one before it stands:
    /// none while none is out, being asked, or why it wasn't answered.
    Page(Page, Option<Unsaid>),
}

/// The one cell whose turns are held, by its address and pi's id for
/// its session, which the watch was asked by.
#[derive(Debug)]
struct Held {
    address: String,
    session: String,
    read: Read,
}

impl Held {
    fn is(&self, address: &str, session: &str) -> bool {
        self.address == address && self.session == session
    }
}

/// One cell's turns as last read, shared between the thread that asks
/// the watch and the makings that read them.
#[derive(Debug, Default)]
pub struct Kept {
    held: Mutex<Option<Held>>,
    /// Whether what is held moved since the loop last made the places.
    moved: AtomicBool,
    /// The cell whose place was last made, by its address and pi's id
    /// for its session: whose turns the asking asks for as that place
    /// is shown, so it asks for the session the place reads.
    wanted: Mutex<Option<(String, String)>>,
    /// Wakes the asking, once there is one.
    stirs: OnceLock<SyncSender<()>>,
}

impl Kept {
    fn held(&self) -> MutexGuard<'_, Option<Held>> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn moves(&self) {
        self.moved.store(true, Ordering::Release);
    }

    /// Whether what is held moved since this was last asked, which the
    /// loop makes the places for though nothing else moved.
    pub fn moved(&self) -> bool {
        self.moved.swap(false, Ordering::AcqRel)
    }

    /// What is held of the cell at `address` whose session pi calls
    /// `session`; none of any other, and of a session that took the
    /// address since.
    pub fn read(&self, address: &str, session: &str) -> Option<Read> {
        let held = self.held();
        let held = held.as_ref().filter(|held| held.is(address, session));
        held.map(|held| held.read.clone())
    }

    /// The place of the cell at `address` is being made, of the session
    /// pi calls `session`. The asking is woken where that is another
    /// cell or session than the place last made was of: a session that
    /// took the address while its turns are shown is asked for then,
    /// its place otherwise saying for good that the watch is being
    /// asked.
    pub fn wants(&self, address: &str, session: &str) {
        let mut wanted = self.wanted.lock().unwrap_or_else(PoisonError::into_inner);
        let same = wanted.as_ref();
        if same.is_some_and(|(cell, id)| cell == address && id == session) {
            return;
        }
        *wanted = Some((address.to_owned(), session.to_owned()));
        drop(wanted);
        if let Some(stirs) = self.stirs.get() {
            // Full means it is woken already, and gone that it ended.
            let _ = stirs.try_send(());
        }
    }

    /// Pi's id for the session the place of the cell at `address` was
    /// made of; none where the place last made was another cell's, or
    /// none was made yet.
    fn wanted(&self, address: &str) -> Option<String> {
        let wanted = self.wanted.lock().unwrap_or_else(PoisonError::into_inner);
        let wanted = wanted.as_ref().filter(|(cell, _)| cell == address);
        wanted.map(|(_, session)| session.clone())
    }

    /// Has `stirs` wake the asking as the place comes to want another
    /// cell or session. Said once; said again it changes nothing.
    fn stirred_by(&self, stirs: SyncSender<()>) {
        let _ = self.stirs.set(stirs);
    }

    /// Whether anything is held of the cell at `address` whose session
    /// pi calls `session`: a page, why there is none, or an ask out.
    fn holds(&self, address: &str, session: &str) -> bool {
        self.held()
            .as_ref()
            .is_some_and(|held| held.is(address, session))
    }

    /// The place of the cell at `address` came to be shown, so its
    /// session's newest page is asked for. A page already held of it
    /// stands until the answer comes, with no ask for an earlier one
    /// out; anything else gives way to the mark of an ask out.
    fn opens(&self, address: &str, session: &str) {
        let mut held = self.held();
        let page = held.take().filter(|held| held.is(address, session));
        let read = match page.map(|held| held.read) {
            Some(Read::Page(page, _)) => Read::Page(page, None),
            _ => Read::Unsaid(Unsaid::Asking),
        };
        *held = Some(Held {
            address: address.to_owned(),
            session: session.to_owned(),
            read,
        });
        drop(held);
        self.moves();
    }

    /// Keeps `answer`, the newest page of the cell at `address` as the
    /// watch said it, where that cell's is still the one held. A
    /// refusal takes the place of a page held from before: that page,
    /// which may be an earlier one, would read as the newest with
    /// nothing to say it isn't.
    fn took(&self, address: &str, session: &str, answer: Answer) {
        let mut held = self.held();
        let Some(held) = held.as_mut().filter(|held| held.is(address, session)) else {
            return;
        };
        held.read = match answer {
            Answer::Page(page) => Read::Page(page, None),
            Answer::NoSession => Read::NoSession,
            Answer::Unsaid(why) => Read::Unsaid(why),
        };
        self.moves();
    }

    /// Takes Earlier pressed on the page of the cell at `address`,
    /// asking the page before `before`, and answers the session to
    /// ask the watch of. None where that isn't the page held, as a
    /// second press of a row already answered, or its ask is out
    /// already: nothing is asked twice.
    fn earlier(&self, address: &str, before: i64) -> Option<String> {
        let mut held = self.held();
        let held = held.as_mut().filter(|held| held.address == address)?;
        let Read::Page(page, asked) = &mut held.read else {
            return None;
        };
        if page.before() != Some(before) || *asked == Some(Unsaid::Asking) {
            return None;
        }
        *asked = Some(Unsaid::Asking);
        self.moves();
        Some(held.session.clone())
    }

    /// Keeps `answer`, the page before `before` of the cell at
    /// `address`, in place of the page it was asked from, where that
    /// is still the one held. A refusal leaves that page standing and
    /// says why on its Earlier row.
    fn took_earlier(&self, address: &str, before: i64, answer: Answer) {
        let mut held = self.held();
        let Some(held) = held.as_mut().filter(|held| held.address == address) else {
            return;
        };
        let Read::Page(page, asked) = &mut held.read else {
            return;
        };
        if page.before() != Some(before) {
            return;
        }
        match answer {
            Answer::Page(earlier) => held.read = Read::Page(earlier, None),
            Answer::NoSession => held.read = Read::NoSession,
            Answer::Unsaid(why) => *asked = Some(why),
        }
        self.moves();
    }

    /// Lets go of what is held, as the launcher shuts; whether anything
    /// was.
    fn lets_go(&self) -> bool {
        let was = self.held().take().is_some();
        if was {
            self.moves();
        }
        was
    }

    /// The same turns, holding what the watch's line `reply` says of
    /// the cell at `address` whose session is `session`: for a case.
    #[cfg(test)]
    pub fn holding(&self, address: &str, session: &str, reply: &Value) {
        self.answered(address, session, Answer::read(reply));
    }

    /// The same turns, holding `answer` of the cell at `address` whose
    /// session is `session`, and owing no making for it: for a case.
    #[cfg(test)]
    pub(crate) fn answered(&self, address: &str, session: &str, answer: Answer) {
        self.opens(address, session);
        self.took(address, session, answer);
        let _ = self.moved();
    }
}

#[cfg(test)]
mod tests;
