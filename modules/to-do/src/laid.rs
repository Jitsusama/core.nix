//! Tells a session on another machine that its to-do is laid at the
//! person's side, once this machine's launcher has said that it drew
//! the to-do's row (acts.rs's `drawn`): never as the daemon reads or
//! serves one, since a row nothing draws is at nobody's side, and a
//! session told so would rest on a row the person can't see.
//!
//! The word goes as his done does (sends.rs): the realm's node is
//! asked to steer the session by the address it goes by, here with the
//! act `laid`, the to-do's own key as `want`, the count of the saying
//! drawn, and who says so: the machine, by its to-do program, which is
//! the one sayer a session's harness takes the word from. It is said
//! once for each saying of a to-do in a run of the daemon, however
//! often the launcher says that row drawn, as it does again at each
//! new connection. A saying its session gives no count of is told
//! nothing (acts.rs): a harness takes no `laid` that names none.
//!
//! One the node didn't hand over is sent again as a done is (owed.rs),
//! [`SENDS`] times in all, and then no more. One the node refuses for
//! what it says, which it marks by a code other than `refused`, is
//! sent no more at once: a node from before the act knows no `laid`,
//! and asking again mends nothing. A session never told asks the
//! person itself, so a word given up on costs a second row and never
//! a lost one. What is owed rests while its session has ended, and is
//! let go once its session says that saying no longer.

use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Instant;

use serde_json::{Value, json};
use terminal_kit::layout::blanked;

use crate::owed::{Book, Done};
use crate::sends::{Clock, PATIENCE, Say, Unsteered, asked};

/// The most sends of one word, the first among them: with the waits
/// between them (owed.rs) they span about five minutes, past which a
/// session has long asked the person itself.
pub const SENDS: u32 = 6;

/// What hands a word to its session, or says why it couldn't.
pub type Hand = Box<dyn Fn(&Done) -> Result<(), Unsteered> + Send + Sync>;

/// The node's ask that tells a session its to-do is laid: a steer by
/// the address the session goes by, naming the to-do and the count of
/// the saying drawn, as the machine's word by its to-do program.
#[must_use]
pub fn steer_of(laid: &Done) -> Value {
    let word = json!({"act": "laid", "want": format!("to-do:{}", laid.key),
        "raised": laid.raised, "from": "machine", "by": "to-do"});
    json!({"id": 2, "ask": "steer", "address": laid.address, "steer": word})
}

/// What the journal is told of a word handed over.
fn told(laid: &Done) -> String {
    format!(
        "<6>the session {} was told that its to-do {:?} is laid at the person's side",
        laid.address, laid.key
    )
}

/// What the journal is told of a word given up on after `sends` sends,
/// `why` as the last of them went, blanked whole, since part of it may
/// be an error's own words.
fn untold(laid: &Done, why: &str, sends: u32) -> String {
    let times = if sends == 1 {
        "once".to_owned()
    } else {
        format!("{sends} times")
    };
    format!(
        "<4>the session {} wasn't told that its to-do {:?} is laid at the person's side: \
         {}. It was sent {times} and is sent no more for this saying; a session never told \
         asks the person itself",
        laid.address,
        laid.key,
        blanked(why)
    )
}

/// Whether the node refused a word for what it says, so that sending
/// it again mends nothing: its answer bore a code, and not `refused`,
/// which it gives a steer it understood and couldn't hand over.
fn refused_whole(unsteered: &Unsteered) -> bool {
    (unsteered.code.as_deref()).is_some_and(|code| code != "refused")
}

/// What is owed; every saying said drawn while its session says it,
/// sent or given up on, so none is said laid twice; and whether
/// something moved since the thread last looked.
#[derive(Default)]
struct Held {
    book: Book,
    said: Vec<Done>,
    stirred: bool,
}

/// What tells sessions their to-dos are laid, and again while a word
/// is owed.
pub struct Lays {
    held: Mutex<Held>,
    stir: Condvar,
    hand: Hand,
    clock: Clock,
    say: Say,
}

impl Lays {
    /// What sends through `hand`, reads the time by `clock` and tells
    /// the journal by `say`.
    pub fn new(hand: Hand, say: Say, clock: Clock) -> Arc<Self> {
        Arc::new(Lays {
            held: Mutex::default(),
            stir: Condvar::new(),
            hand,
            clock,
            say,
        })
    }

    /// What sends through the node at `node`, on a thread of its own.
    pub fn through(node: PathBuf) -> Arc<Self> {
        let hand: Hand = Box::new(move |laid| asked(&node, &steer_of(laid), PATIENCE));
        let say: Say = Box::new(|line| eprintln!("{line}"));
        let lays = Self::new(hand, say, Box::new(Instant::now));
        let turning = Arc::clone(&lays);
        thread::spawn(move || turning.run());
        lays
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

    /// Takes that the launcher drew the row of the saying `laid` names:
    /// its session is owed the word from now, resting where it has
    /// `ended`, unless that saying was said drawn before.
    pub fn drawn(&self, laid: Done, ended: bool) {
        let mut held = self.held();
        if held.said.contains(&laid) {
            return;
        }
        held.said.push(laid.clone());
        let now = (self.clock)();
        // One let go to keep to the most owed is sent no more: its
        // session asks the person itself.
        let rests = ended.then(|| laid.clone());
        drop(held.book.owe(laid, now));
        if let Some(laid) = rests {
            held.book.rested(&laid);
        }
        self.stirred(held);
    }

    /// Takes that the node said the session going by `address` again:
    /// what is owed it is sent sooner.
    pub fn reached(&self, address: &str) {
        let mut held = self.held();
        if held.book.reached(address, (self.clock)()) {
            self.stirred(held);
        }
    }

    /// Keeps only the sayings `told` says are still said: one said no
    /// longer is owed nothing, and is said laid anew where its session
    /// says it again and the launcher draws it again.
    pub fn keep(&self, told: impl Fn(&Done) -> bool) {
        let mut held = self.held();
        held.said.retain(|laid| told(laid));
        if !held.book.keep(told).is_empty() {
            self.stirred(held);
        }
    }

    /// Takes which sessions have `ended` as they are told now: what is
    /// owed one that has rests, and what rested for one that runs
    /// again is sent as before (owed.rs).
    pub fn rest(&self, ended: impl Fn(&Done) -> bool) {
        let mut held = self.held();
        let now = (self.clock)();
        if held.book.rest(ended, now) {
            self.stirred(held);
        }
    }

    /// One turn: sends each that is due, one at a time and each once,
    /// telling the journal of each handed over and of each given up
    /// on. Gives when to turn next, none while nothing waits.
    pub fn turn(&self) -> Option<Instant> {
        let mut tried: Vec<Done> = Vec::new();
        while let Some(laid) = self.next_due(&tried) {
            let handed = (self.hand)(&laid);
            let now = (self.clock)();
            let mut held = self.held();
            let line = match &handed {
                Ok(()) => held.book.sent(&laid, now, true).map(|_| told(&laid)),
                Err(unsteered) => {
                    let sends = held.book.sent(&laid, now, false);
                    let last = |sends: &u32| refused_whole(unsteered) || *sends >= SENDS;
                    let sends = sends.filter(last);
                    if sends.is_some() {
                        drop(held.book.keep(|one| one != &laid));
                    }
                    sends.map(|sends| untold(&laid, &unsteered.why, sends))
                }
            };
            drop(held);
            if let Some(line) = line {
                (self.say)(&line);
            }
            tried.push(laid);
        }
        self.held().book.next((self.clock)())
    }

    /// The first due now, as the book stands, that this turn hasn't
    /// `tried`.
    fn next_due(&self, tried: &[Done]) -> Option<Done> {
        let due = self.held().book.due((self.clock)());
        due.into_iter().find(|laid| !tried.contains(laid))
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
