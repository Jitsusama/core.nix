//! Hands Joel's done on a to-do a session on another machine said to
//! that session, through the realm's node, and sends again what the
//! node couldn't hand over (owed.rs keeps what is owed and when).
//!
//! The node is asked to steer the session by the address it goes by:
//! an answer of `done` to the to-do, under the to-do's own key and the
//! count of the saying he answered, as the harness takes an answer to
//! what waits on its person. The node puts it in that session's inbox,
//! through the link to its machine, or refuses; it keeps none it
//! couldn't put. A thread of its own asks, since the node may take
//! [`PATIENCE`] to say a machine can't be reached and no act's answer
//! waits on that.
//!
//! The harness takes such an answer only for a to-do its own session
//! owns, of that saying: a session that says another's address has his
//! done put in that other's inbox, where it changes nothing unless that
//! other owns a to-do of the key at that count.

use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use daemon_serve::watch::spoken;
use serde_json::{Value, json};
use terminal_kit::layout::blanked;

use crate::acts::Wake;
use crate::looked::iso;
use crate::owed::{BACK, Book, Done, FIRST, MOST, SLOWEST};

/// How long the node is given to answer.
const PATIENCE: Duration = Duration::from_secs(5);

/// The most characters of the node's own words said on to the journal.
const WORDS: usize = 200;

/// What hands a done to its session, or says why it couldn't.
pub type Hand = Box<dyn Fn(&Done) -> Result<(), String> + Send + Sync>;

/// What reads the time.
pub type Clock = Box<dyn Fn() -> Instant + Send + Sync>;

/// What is owed; `late`, which of it stood unreached a turn ago, by key
/// and by who says the to-do; and whether something moved since the
/// thread last looked.
#[derive(Default)]
struct Held {
    book: Book,
    late: Vec<(String, String)>,
    stirred: bool,
}

/// What sends his done on to its session, and again while it is owed.
pub struct Sends {
    held: Mutex<Held>,
    stir: Condvar,
    hand: Hand,
    wake: Wake,
    clock: Clock,
}

/// The node's ask that hands `done` to its session: a steer by the
/// address the session goes by, bearing the answer. The count of the
/// saying is left out where the session gives none, as the harness
/// reads none as its first.
pub fn steer_of(done: &Done) -> Value {
    let mut answer = json!({"act": "answer", "want": format!("to-do:{}", done.key),
        "from": "joel", "value": "done"});
    let at = iso(i64::try_from(done.at).unwrap_or(i64::MAX));
    if !at.is_empty() {
        answer["at"] = json!(at);
    }
    if done.raised > 0 {
        answer["raised"] = json!(done.raised);
    }
    json!({"id": 2, "ask": "steer", "address": done.address, "steer": answer})
}

/// Asks the node at `node` what `ask` says, after the hello every
/// client of the interface opens with, and says whether it steered: its
/// own words why not, or why it gave no answer.
fn steered(node: &Path, ask: &Value) -> Result<(), String> {
    let failed = |why: io::Error| why.to_string();
    let mut stream = UnixStream::connect(node).map_err(failed)?;
    stream.set_read_timeout(Some(PATIENCE)).map_err(failed)?;
    writeln!(stream, "{}\n{ask}", json!({"id": 1, "ask": "hello"})).map_err(failed)?;
    let mut lines = BufReader::new(stream);
    loop {
        let mut line = String::new();
        if lines.read_line(&mut line).map_err(failed)? == 0 {
            return Err("it hung up before answering".to_owned());
        }
        let Some(answer) = spoken(&line).map_err(failed)? else {
            continue;
        };
        if answer["id"] != 2 {
            continue;
        }
        if answer.get("steered").is_some() {
            return Ok(());
        }
        let error = &answer["error"];
        let why = error["message"].as_str().or_else(|| error.as_str());
        return Err(why.unwrap_or("it gave no reason").to_owned());
    }
}

/// What the journal is told of the first send of `done` the node
/// refused, `why` in the node's own words, cut and then blanked.
fn missed(done: &Done, why: &str) -> String {
    let cut: String = why.chars().take(WORDS).collect();
    format!(
        "<4>a done given on {:?} hasn't reached the session {}, which says that to-do on \
         another machine: the node said {:?}. It is sent again by itself, at once when the \
         node says that session again and else after {} s, then twice as long each time up \
         to {} s; its row is back after {} s while it stays unsent",
        done.key,
        done.address,
        blanked(&cut),
        FIRST.as_secs(),
        SLOWEST.as_secs(),
        BACK.as_secs()
    )
}

/// What the journal is told of `done` handed over after `misses` sends
/// the node refused.
fn reached(done: &Done, misses: u32) -> String {
    format!(
        "<6>the done given on {:?} reached the inbox of the session {} on send {}",
        done.key,
        done.address,
        misses.saturating_add(1)
    )
}

/// What the journal is told of `done` let go to keep to [`MOST`].
pub fn let_go(done: &Done) -> String {
    format!(
        "<4>more than {MOST} dones wait to reach their sessions, so the one given longest \
         ago, on {:?} for the session {}, was let go and its to-do waits again: its row is \
         back, and a done there sends it anew",
        done.key, done.address
    )
}

impl Sends {
    /// What sends through `hand`, reads the time by `clock`, and calls
    /// `wake` as a done turns late or stops being so.
    pub fn new(hand: Hand, wake: Wake, clock: Clock) -> Arc<Self> {
        Arc::new(Sends {
            held: Mutex::default(),
            stir: Condvar::new(),
            hand,
            wake,
            clock,
        })
    }

    /// What sends through the node at `node`, on a thread of its own.
    pub fn through(node: PathBuf, wake: Wake) -> Arc<Self> {
        let hand: Hand = Box::new(move |done| steered(&node, &steer_of(done)));
        let sends = Self::new(hand, wake, Box::new(Instant::now));
        let turning = Arc::clone(&sends);
        thread::spawn(move || turning.run());
        sends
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

    /// Owes `done` from now, sent at once; gives back one let go to keep
    /// to the most owed.
    pub fn owe(&self, done: Done) -> Option<Done> {
        let mut held = self.held();
        let let_go = held.book.owe(done, (self.clock)());
        self.stirred(held);
        let_go
    }

    /// Takes that the node said the session going by `address` again:
    /// what is owed it is sent sooner.
    pub fn reached(&self, address: &str) {
        let mut held = self.held();
        if held.book.reached(address, (self.clock)()) {
            self.stirred(held);
        }
    }

    /// Keeps only what `told` says is still owed.
    pub fn keep(&self, told: impl Fn(&Done) -> bool) {
        let mut held = self.held();
        held.book.keep(told);
        // One late that is owed no longer is late no longer.
        if !held.late.is_empty() {
            self.stirred(held);
        }
    }

    /// Those owed so long that their rows are back, as of the last
    /// turn, by key and by who says the to-do.
    pub fn late(&self) -> Vec<(String, String)> {
        self.held().late.clone()
    }

    /// One turn: sends each that is due, and wakes the loop where one
    /// turned late or stopped being so. Gives when to turn next, none
    /// while nothing waits, and what to tell the journal.
    pub fn turn(&self) -> (Option<Instant>, Vec<String>) {
        let mut lines = Vec::new();
        let due = self.held().book.due((self.clock)());
        for done in due {
            let handed = (self.hand)(&done);
            let misses = (self.held().book).sent(&done, (self.clock)(), handed.is_ok());
            match (misses, handed) {
                (Some(1), Err(why)) => lines.push(missed(&done, &why)),
                (Some(misses @ 1..), Ok(())) => lines.push(reached(&done, misses)),
                _ => {}
            }
        }
        let now = (self.clock)();
        let mut held = self.held();
        let late = held.book.unreached(now).into_iter();
        let late: Vec<_> = late.map(|(done, _)| (done.key, done.of)).collect();
        let moved = late != held.late;
        held.late = late;
        let next = held.book.next(now);
        drop(held);
        if moved {
            (self.wake)();
        }
        (next, lines)
    }

    /// Turns for as long as the daemon runs, sleeping until the next is
    /// due or something stirs.
    fn run(&self) {
        loop {
            let (next, lines) = self.turn();
            for line in lines {
                eprintln!("{line}");
            }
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
