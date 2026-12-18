//! Tells a to-do's owner that he cleared it, not done, and that he
//! took a clear back (acts/owner.rs says which is owed whom).
//!
//! His clear takes a to-do off his list and settles nothing, so the
//! session that raised it would rest on a row he will never answer. It
//! is told by the road his done takes (sends.rs): the realm's node is
//! asked to steer the session by the address it goes by, with his
//! answer to the to-do, here of the value `cleared`, or `uncleared`
//! where he took the clear back. A harness takes neither as a done.
//!
//! His clear is his word and is never let go untold. One the node
//! didn't hand over is sent again as a done is (owed.rs), sooner when
//! the node says its session again; at the [`SENDS`]th send not handed
//! over the journal is told it is not yet told, once, and it is sent
//! on, each [`SLOWEST`] at the slowest, for as long as it is owed. It
//! never comes back to him for being untold. Past the most a book
//! holds none is taken, and what is owed still is owed again once
//! there is room (acts/owner.rs keeps what is owed). A clear taken
//! back is his view put right and no word owed for good: it is sent
//! [`SENDS`] times and then no more.
//!
//! Each clear handed over is given once to whoever asks ([`Tells::
//! handed`]), and the loop is woken to ask, so it is written as told.

use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Instant;

use serde_json::{Value, json};
use terminal_kit::layout::blanked;

use crate::acts::Wake;
use crate::looked::iso;
use crate::owed::{Book, Done, MOST, SLOWEST};
use crate::sends::{Clock, PATIENCE, Say, Unsteered, asked};

/// The sends of a clear after which the journal is told that it is not
/// yet told, and the most sends of a clear taken back.
pub const SENDS: u32 = 6;

/// What hands a word to a session, a clear taken back where the flag
/// is set, or says why it couldn't.
pub type Hand = Box<dyn Fn(&Done, bool) -> Result<(), Unsteered> + Send + Sync>;

/// The node's ask that tells a session of his clear on its to-do: a
/// steer by the address the session goes by, bearing his answer to the
/// to-do, `uncleared` where he took the clear `back`. The count of the
/// saying is left out where the session gives none.
#[must_use]
pub fn steer_of(word: &Done, back: bool) -> Value {
    let value = if back { "uncleared" } else { "cleared" };
    let mut answer = json!({"act": "answer", "want": format!("to-do:{}", word.key),
        "from": "joel", "value": value});
    let at = iso(i64::try_from(word.at).unwrap_or(i64::MAX));
    if !at.is_empty() {
        answer["at"] = json!(at);
    }
    if word.raised > 0 {
        answer["raised"] = json!(word.raised);
    }
    json!({"id": 2, "ask": "steer", "address": word.address, "steer": answer})
}

/// What the journal is told of `word` handed over after `misses` sends
/// the node refused.
fn told(word: &Done, back: bool, misses: u32) -> String {
    let (address, key) = (&word.address, &word.key);
    if back {
        return format!(
            "<6>todo: the session {address} was told he took back his clear on {key:?}"
        );
    }
    let send = match misses {
        0 => String::new(),
        misses => format!(", on send {}", misses.saturating_add(1)),
    };
    format!("<6>todo: the session {address} was told he cleared {key:?}, not done{send}")
}

/// What the journal is told of `word` not handed over by its
/// [`SENDS`]th send, `why` as that send went, blanked whole, since
/// part of it may be an error's own words: a clear stays owed, and one
/// taken back is given up on.
fn untold(word: &Done, back: bool, why: &str) -> String {
    let (address, key, why) = (&word.address, &word.key, blanked(why));
    if back {
        return format!(
            "<5>todo: the session {address} wasn't told he took back his clear on {key:?}: \
             {why}. It was sent {SENDS} times and is sent no more"
        );
    }
    format!(
        "<5>todo: his clear on {key:?} is not yet told its owner, the session {address}, \
         after {SENDS} sends: {why}. It stays owed, and is sent again when the node says \
         that session again and else every {} s",
        SLOWEST.as_secs()
    )
}

/// What is owed, which of it says a clear was taken back, what was
/// handed over since that was last asked, and whether something moved
/// since the thread last looked.
#[derive(Default)]
struct Held {
    book: Book,
    back: Vec<Done>,
    handed: Vec<Done>,
    stirred: bool,
}

impl Held {
    /// Owes nothing more on the to-do `key` that `of` says.
    fn drop_on(&mut self, key: &str, of: &str) -> bool {
        let other = |word: &Done| (word.key.as_str(), word.of.as_str()) != (key, of);
        self.back.retain(other);
        !self.book.keep(other).is_empty()
    }
}

/// What tells owners of his clears, and again while one is owed.
pub struct Tells {
    held: Mutex<Held>,
    stir: Condvar,
    hand: Hand,
    wake: Wake,
    clock: Clock,
    say: Say,
}

impl Tells {
    /// What sends through `hand`, reads the time by `clock`, calls
    /// `wake` as a clear is handed over and tells the journal by `say`.
    pub fn new(hand: Hand, (wake, say): (Wake, Say), clock: Clock) -> Arc<Self> {
        Arc::new(Tells {
            held: Mutex::default(),
            stir: Condvar::new(),
            hand,
            wake,
            clock,
            say,
        })
    }

    /// What sends through the node at `node`, on a thread of its own.
    pub fn through(node: PathBuf, wake: Wake) -> Arc<Self> {
        let hand: Hand = Box::new(move |word, back| asked(&node, &steer_of(word, back), PATIENCE));
        let say: Say = Box::new(|line| eprintln!("{line}"));
        let tells = Self::new(hand, (wake, say), Box::new(Instant::now));
        let turning = Arc::clone(&tells);
        thread::spawn(move || turning.run());
        tells
    }

    fn held(&self) -> MutexGuard<'_, Held> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Stirs the thread, which sleeps until the next is due.
    fn stirred(&self, mut held: MutexGuard<'_, Held>) {
        held.stirred = true;
        drop(held);
        self.stir.notify_all();
    }

    /// Owes `word` its session from now, a clear taken back where
    /// `back`, in place of any owed on that to-do of that sayer's.
    /// Says whether it is owed: none is taken past the most a book
    /// holds, so none owed before is let go for it.
    pub fn owe(&self, word: Done, back: bool) -> bool {
        let mut held = self.held();
        held.drop_on(&word.key, &word.of);
        if held.book.owed().len() >= MOST {
            return false;
        }
        if back {
            held.back.push(word.clone());
        }
        drop(held.book.owe(word, (self.clock)()));
        self.stirred(held);
        true
    }

    /// Each word owed, the longest owed first, and whether it says a
    /// clear was taken back.
    pub fn owed(&self) -> Vec<(Done, bool)> {
        let held = self.held();
        let owed = held.book.owed().into_iter();
        owed.map(|(word, _)| {
            let back = held.back.contains(&word);
            (word, back)
        })
        .collect()
    }

    /// Owes nothing more on the to-do `key` that `of` says.
    pub fn drop_on(&self, key: &str, of: &str) {
        let mut held = self.held();
        if held.drop_on(key, of) {
            self.stirred(held);
        }
    }

    /// The words handed over since this was last asked, each given
    /// once, and whether it said a clear taken back.
    pub fn handed(&self) -> Vec<(Done, bool)> {
        let handed = std::mem::take(&mut self.held().handed);
        handed.into_iter().map(|word| (word, false)).collect()
    }

    /// Takes that the node said the session going by `address` again:
    /// what is owed it is sent sooner.
    pub fn reached(&self, address: &str) {
        let mut held = self.held();
        if held.book.reached(address, (self.clock)()) {
            self.stirred(held);
        }
    }

    /// Tells the journal `line`, as the lines of a send are told.
    pub fn say(&self, line: &str) {
        (self.say)(line);
    }

    /// One turn: sends each that is due, one at a time and each once,
    /// telling the journal of each handed over, of a clear at its
    /// [`SENDS`]th send not handed over, and of a clear taken back
    /// given up on. Gives when to turn next, none while nothing waits.
    pub fn turn(&self) -> Option<Instant> {
        let mut tried: Vec<Done> = Vec::new();
        while let Some((word, back)) = self.next_due(&tried) {
            let handed = (self.hand)(&word, back);
            let now = (self.clock)();
            let mut held = self.held();
            let sends = held.book.sent(&word, now, handed.is_ok());
            let line = match (&handed, sends) {
                (Ok(()), Some(misses)) => {
                    held.back.retain(|one| one != &word);
                    if !back {
                        held.handed.push(word.clone());
                    }
                    Some(told(&word, back, misses))
                }
                (Err(unsteered), Some(SENDS)) => {
                    if back {
                        held.drop_on(&word.key, &word.of);
                    }
                    Some(untold(&word, back, &unsteered.why))
                }
                _ => None,
            };
            drop(held);
            if let Some(line) = line {
                (self.say)(&line);
            }
            if handed.is_ok() && !back {
                (self.wake)();
            }
            tried.push(word);
        }
        self.held().book.next((self.clock)())
    }

    /// The first due now, as the book stands, that this turn hasn't
    /// `tried`, and whether it says a clear was taken back.
    fn next_due(&self, tried: &[Done]) -> Option<(Done, bool)> {
        let held = self.held();
        let due = held.book.due((self.clock)());
        let word = due.into_iter().find(|word| !tried.contains(word))?;
        let back = held.back.contains(&word);
        Some((word, back))
    }

    /// Turns for as long as the daemon runs, sleeping until the next is
    /// due or something stirs.
    fn run(&self) {
        loop {
            let next = self.turn();
            let mut held = self.held();
            while !held.stirred {
                let Some(next) = next else {
                    held = (self.stir.wait(held)).unwrap_or_else(PoisonError::into_inner);
                    continue;
                };
                let wait = next.saturating_duration_since((self.clock)());
                if wait.is_zero() {
                    break;
                }
                let waited = self.stir.wait_timeout(held, wait);
                held = waited.unwrap_or_else(PoisonError::into_inner).0;
            }
            held.stirred = false;
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
