//! What a far session's machine last said of it that its file does
//! not hold yet, and when the file is brought up to it.
//!
//! A link hears a far session's presence again each time anything in
//! it moves. A session at work moves its step, its usage and its
//! footer every few seconds and its state at each turn, and each such
//! word was written whole: of 716 files one home node wrote whole in
//! under five minutes, 26 in a hundred moved those ticking words
//! alone, 75 in a hundred those and the words of a run begun or
//! ended, and under 3 in a hundred a word a peer acts on.
//!
//! So a word with a later `at` that moves only what [`LAGS`] names is
//! held here whole and its file touched, as a word that moved its
//! `at` alone is. Whatever reads this store while it runs reads the
//! held word in the file's place ([`Folders::said_over`]): the
//! node's records and looks, the links and the share. The file,
//! which this machine's sessions and the node's next run read, is
//! written whole:
//!
//! - at once where any other word moved, one no list names among
//!   them, so a word a presence comes to say is written at once
//!   until it is ruled to lag;
//! - at once where its `state` moved to parked or from it
//!   ([`PARKED`]), the one thing a session acts on among the words
//!   that may lag;
//! - once what it lacks has stood [`TICKS_FOR`], at the first word
//!   its machine says of the session after that or at the keep its
//!   link makes each minute ([`Folders::owed`]), whichever comes
//!   first, so up to that minute more;
//! - where its `at` is [`TICKS_FOR`] on from the file's, goes back
//!   or reads as no time;
//! - as a mark of out of reach is made over it, which a link's end
//!   and a node's stop make.
//!
//! A node that ends writes none of what it holds: its next run reads
//! each such file up to that bound behind until the session's
//! machine says it again, as its link begins. Only a store whose
//! process is the folder's reader holds a word back, over a folder
//! no other account writes in: the node's own, never a dialled
//! link's or a command's ([`Folders::writing_each`]).

use std::collections::BTreeMap;
use std::sync::{Arc, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde_json::Value;

use super::super::folder::{Folder, Stamp};
use super::{
    Folders, Kept, MACHINE, PRESENCE_MOST, UNREACHABLE, UNREACHABLE_SEEN, UNREACHABLE_SEEN_FOR,
    asked_for,
};

/// How long a far session's file may stand behind what its machine
/// last said of it, in the words [`LAGS`] names and in its `at`. The
/// file is read by the node's next run, until each machine says its
/// sessions again, and by this machine's sessions, whose harness
/// takes a starting session's last presence as its own restart, and
/// keeps its address, within ten minutes of that presence's `at`:
/// five leaves that reading half its span where the file is one kept
/// here of the session elsewhere.
pub(super) const TICKS_FOR: Duration = Duration::from_secs(5 * 60);

/// The words of a presence that may stand behind in a far session's
/// file ([`TICKS_FOR`]), beside its `at`: what a session says of the
/// run it is in, which ticks as it works, and of the work it shows,
/// its hypha's and its trees' words among them, none of which a
/// program acts on as read from the file but whether its `state`
/// says it is parked ([`PARKED`]). Every other word
/// is written as it moves, a word none here knows among them: what a
/// message is routed by, what wakes or fences a session, the hypha
/// it is on, what it asks of its person, its end, where a stub says
/// it lives, and the hold and starter a link lays in it. A word is
/// added here only by the lead's ruling.
pub(super) const LAGS: [&str; 23] = [
    "began",
    "busy",
    "carryLeaves",
    "changed",
    "code",
    "doing",
    "events",
    "footer",
    "landings",
    "load",
    "mission",
    "questInfo",
    "shares",
    "since",
    "state",
    "step",
    "stepDetail",
    "strip",
    "title",
    "trees",
    "usage",
    "waits",
    "worksOn",
];

/// What a `state` says of a session that is parked: the one thing a
/// session acts on among the words [`LAGS`] names, as read from the
/// file. By it a far session counts as present, answers to its
/// address and is live on its hypha, so a `state` that moves to it
/// or from it is written as it moves, as a word outside the list is.
const PARKED: &str = "parked";

/// Whether `body`, a presence, says its session is parked.
fn parked(body: &serde_json::Map<String, Value>) -> bool {
    body.get("state").and_then(Value::as_str) == Some(PARKED)
}

/// The marks this store lays in a far session's file itself, which no
/// machine says: they stay the file's under a word read over it.
const MARKS: [&str; 3] = [UNREACHABLE, UNREACHABLE_SEEN, UNREACHABLE_SEEN_FOR];

/// The time `at`, a presence's stamp, says, where it reads as one.
fn time_of(at: Option<&Value>) -> Option<jiff::Timestamp> {
    at.and_then(Value::as_str)?.parse().ok()
}

/// Now, as the store counts how long a word has stood unwritten.
#[cfg(not(test))]
fn clock() -> Instant {
    Instant::now()
}

/// Now, as the store counts how long a word has stood unwritten:
/// ahead of the clock by what a test asked of its own thread.
#[cfg(test)]
fn clock() -> Instant {
    Instant::now() + super::tests::lagged::ahead()
}

/// What a far session's machine last said of it to this store.
#[derive(Debug, Clone)]
pub(super) struct Said {
    /// The machine that said it.
    machine: String,
    /// What it said, as its file would hold it.
    body: Arc<Value>,
    /// Since when its file has lacked more of it than its `at`.
    lacked: Option<Instant>,
}

impl Said {
    /// `body` as `machine` said it and as its file would hold it,
    /// which `lacks` that or is written: none where it says no `at`,
    /// by which a held word is told from an older one.
    pub(super) fn of(machine: &str, body: &Value, lacks: Option<Lacks>) -> Option<Self> {
        body.get("at")?;
        let lacked = match lacks {
            Some(Lacks::Words(since)) => Some(since),
            Some(Lacks::Stamp) | None => None,
        };
        Some(Self {
            machine: machine.to_owned(),
            body: Arc::new(body.clone()),
            lacked,
        })
    }

    /// The time this word's `at` says.
    fn at(&self) -> Option<jiff::Timestamp> {
        time_of(self.body.get("at"))
    }

    /// This word as it is read in the place of `written`, what its
    /// file holds: itself, under the marks the store laid in the file.
    fn over(&self, written: &Value) -> Arc<Value> {
        let marks = |mark: &&str| Some(((*mark).to_owned(), written.get(*mark)?.clone()));
        let marks: Vec<(String, Value)> = MARKS.iter().filter_map(marks).collect();
        if marks.is_empty() {
            return Arc::clone(&self.body);
        }
        let mut body = (*self.body).clone();
        if let Some(fields) = body.as_object_mut() {
            fields.extend(marks);
        }
        Arc::new(body)
    }
}

/// What a far session's file lacks of a word that goes unwritten.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Lacks {
    /// Its `at` alone, which the file's time vouches for.
    Stamp,
    /// Words of it too, since then.
    Words(Instant),
}

/// A word of a far presence under way: what was held of it `before`,
/// what it says `now`, and whether its `at` is the `later`
/// ([`Folders::saying`]).
pub(super) struct Saying {
    before: Option<Said>,
    now: Option<Said>,
    later: bool,
}

/// What `written`, a far session's file, lacks of `said`, its
/// presence as it would be written, where that goes unwritten at
/// `now`, the file having `lacked` words since then; none where it is
/// written whole. Its `at` is the same or no earlier than the file's
/// and under [`TICKS_FOR`] after it: where they differ and either
/// reads as no time, it is written. With that it moves nothing else,
/// or it moves only what [`LAGS`] names, under an `at` that is the
/// later, with its session parked in both or in neither
/// ([`PARKED`]), and the file has lacked words for less than
/// [`TICKS_FOR`].
/// Of 992 presences one machine's node wrote in a minute, 464 were
/// the size they had been, as one whose stamp alone moved is.
fn lacks(written: &Value, said: &Value, lacked: Option<Instant>, now: Instant) -> Option<Lacks> {
    let (kept, says) = (written.as_object()?, said.as_object()?);
    let (was, at) = (kept.get("at"), says.get("at"));
    let on = match (time_of(was), time_of(at)) {
        (Some(was), Some(at)) if at >= was => {
            u128::try_from(at.as_millisecond().saturating_sub(was.as_millisecond()))
                .ok()
                .filter(|on| *on < TICKS_FOR.as_millis())
        }
        _ => None,
    };
    let moved = |word: &&String| word.as_str() != "at" && kept.get(*word) != says.get(*word);
    let mut moved = kept.keys().chain(says.keys()).filter(moved).peekable();
    if moved.peek().is_none() {
        return (was == at || on.is_some()).then_some(Lacks::Stamp);
    }
    let later = on.is_some_and(|on| on > 0);
    let parks = parked(kept) != parked(says);
    if !later || parks || moved.any(|word| !LAGS.contains(&word.as_str())) {
        return None;
    }
    let since = lacked.unwrap_or(now);
    (now.saturating_duration_since(since) < TICKS_FOR).then_some(Lacks::Words(since))
}

/// Whether `said` is no more than a presence's file may hold: one
/// past it is never held unwritten, so the write refuses it.
fn fits(said: &Value) -> bool {
    serde_json::to_vec(said).is_ok_and(|bytes| bytes.len() <= PRESENCE_MOST)
}

impl Folders {
    /// What each far session's machine last said of it to this store.
    pub(super) fn said(&self) -> MutexGuard<'_, BTreeMap<String, Said>> {
        // Each change to the map is whole whether or not its thread
        // went on: an insert, a remove, a clear, or a keeping of names
        // by a look in two maps, which can't stop part-way.
        self.said.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Holds `said` of the presence `file`, or none where `said` is
    /// none.
    fn holds(&self, file: &str, said: Option<Said>) {
        let mut held = self.said();
        match said {
            Some(said) => held.insert(file.to_owned(), said),
            None => held.remove(file),
        };
    }

    /// What the presence `file`, which holds `written`, lacks of
    /// `said`, `machine`'s word of it, where that goes unwritten
    /// ([`lacks`]); none where it is written whole.
    pub(super) fn lacks(
        &self,
        file: &str,
        machine: &str,
        written: &Value,
        said: &Value,
    ) -> Option<Lacks> {
        let held = self.said().get(file).cloned();
        let lacked = held
            .filter(|held| held.machine == machine)
            .and_then(|held| held.lacked);
        let lacks = lacks(written, said, lacked, clock())?;
        (lacks == Lacks::Stamp || fits(said)).then_some(lacks)
    }

    /// Begins a word of the presence `file` that says `now`, or none
    /// where none is to be held. One whose `at` is later than the one
    /// held is held only once the file has moved ([`Self::says`]), so
    /// no reading made meanwhile takes a word that then isn't kept.
    /// Any other, and none, is held from before the file moves, since
    /// a reading only ever puts a held word over an earlier one.
    pub(super) fn saying(&self, file: &str, now: Option<Said>) -> Saying {
        let before = self.said().get(file).cloned();
        let later = match (&before, &now) {
            (_, None) => false,
            (None, Some(_)) => true,
            (Some(was), Some(now)) => matches!(
                (was.at(), now.at()),
                (Some(was), Some(at)) if at > was
            ),
        };
        if !later {
            self.holds(file, now.clone());
        }
        Saying { before, now, later }
    }

    /// Ends the word `saying` began of the presence `file`, whose file
    /// `moved`, touched or written, or didn't: a later word is held
    /// once it has, and what was held before goes back where it
    /// hasn't, since the file then stands as it was.
    pub(super) fn says(&self, file: &str, saying: Saying, moved: bool) {
        match (saying.later, moved) {
            (true, true) => self.holds(file, saying.now),
            (false, false) => self.holds(file, saying.before),
            _ => {}
        }
    }

    /// Notes that the presence `file` was written whole with the word
    /// held of it, so it lacks nothing of that word.
    pub(super) fn written(&self, file: &str) {
        if let Some(held) = self.said().get_mut(file) {
            held.lacked = None;
        }
    }

    /// The word to read in the place of `body`, read from the presence
    /// file `name`: the one its machine last said to this store, where
    /// one is held and its `at` is later than the file's, under the
    /// marks the file bears. One held of a machine whose word the file
    /// no longer is is let go.
    fn said_over(&self, name: &str, body: &Value) -> Option<Arc<Value>> {
        let mut said = self.said();
        let held = said.get(name)?;
        if body.get(MACHINE).and_then(Value::as_str) != Some(held.machine.as_str()) {
            said.remove(name);
            return None;
        }
        let later = matches!(
            (time_of(body.get("at")), held.at()),
            (Some(written), Some(said)) if said > written
        );
        later.then(|| held.over(body))
    }

    /// What the last scan `kept` of the presence file `name`, where its
    /// `stamp` stands, as its machine last said it: a stamp may stand
    /// through a word that goes unwritten, where the file's time is
    /// told coarsely.
    pub(super) fn kept_same(
        &self,
        kept: &BTreeMap<String, Kept>,
        name: &str,
        stamp: Stamp,
    ) -> Option<Kept> {
        let same = kept.get(name).filter(|one| one.stamp == stamp)?;
        Some(self.as_said(name, same.clone()))
    }

    /// `kept`, read from the presence file `name`, as its machine last
    /// said it ([`Self::said_over`]). What the store reads of a far
    /// session beside its body, its machine and its mark, is the
    /// file's all the same: no word held moves either.
    pub(super) fn as_said(&self, name: &str, mut kept: Kept) -> Kept {
        if let Some(said) = (kept.body.as_deref()).and_then(|body| self.said_over(name, body)) {
            kept.body = Some(said);
        }
        kept
    }

    /// The presence `file` as its machine last said it: what the file
    /// holds, or the word said since ([`Self::said_over`]).
    pub(super) fn said_in(&self, presence: &Folder, file: &str) -> Option<Value> {
        let body = asked_for(presence, file)?;
        Some(match self.said_over(file, &body) {
            Some(said) => Arc::unwrap_or_clone(said),
            None => body,
        })
    }

    /// The word to write whole as the presence `file`, as its link
    /// says again that its session stands: the one held of it, where
    /// the file has lacked words of it for [`TICKS_FOR`] and it is
    /// still the later ([`Self::said_over`]). A file another hand
    /// brought past the held word lacks nothing of it, and is owed
    /// none.
    pub(super) fn owed(&self, presence: &Folder, file: &str) -> Option<Arc<Value>> {
        let since = self.said().get(file)?.lacked?;
        if clock().saturating_duration_since(since) < TICKS_FOR {
            return None;
        }
        let owed = asked_for(presence, file).and_then(|written| self.said_over(file, &written));
        if owed.is_none() {
            self.written(file);
        }
        owed
    }
}
