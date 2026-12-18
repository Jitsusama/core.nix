//! The asking of the spend watch for a cell's turns, on a thread of
//! its own: once as the launcher comes to show the place of a cell's
//! turns, and once for each Earlier pressed there. Nothing else asks.
//! The watch prices every turn it keeps of the session for each
//! answer, so no clock asks, and a place only watched asks nothing:
//! the shell watches the place a row steps to as the selection rests
//! on that row, which he may only be passing.
//!
//! The ask goes to the watch's local socket on the machine this daemon
//! runs on, one line, answered in one (spend-watch's README, A
//! Session's Turns). A cell on another machine is asked of the same
//! watch, by its session's id: the watch answers of every log it is
//! brought, and refuses a session it holds none of, which the place
//! says in words.
//!
//! It asks for the session the place was last made of (`Kept::wants`),
//! so what it asks and what the place reads are one session's: the
//! place's making finds the cell, and this finds nothing itself. A
//! session that takes the address while its turns are shown is asked
//! for as the place is made of it.
//!
//! One ask is out at a time, and each that the watch didn't answer
//! with a page or with `no-session` says why in the journal: the place
//! says it in words the watch's own message is no part of.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};

use super::{Answer, Kept, PAGE};
use crate::sprout::{self, Unanswered};

/// How long the watch may take over one ask: it opens its history and
/// prices each kept turn of the session, thousands for a long one.
const PATIENCE: Duration = Duration::from_secs(10);

/// What the launcher shows, as far as turns are asked by it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Seen {
    /// Nothing: it is shut.
    Nothing,
    /// A place that is no cell's turns.
    Other,
    /// The turns of the cell at this address.
    Turns(String),
}

/// The Earlier pressed and not yet taken up: a cell's address and the
/// `at` its page asks before. One is kept, the newest: a page has one
/// Earlier, and a press on a page since replaced asks nothing.
type Pressed = Arc<Mutex<Option<(String, i64)>>>;

/// What wakes the asking and hands it Earlier's presses.
pub struct Asker {
    woken: SyncSender<()>,
    pressed: Pressed,
}

impl Asker {
    /// Starts the asking of the watch at `socket`, or of none where no
    /// socket is named: `seen` says what the launcher shows now, what
    /// is read is kept in `kept`, and `wake` is called as that moves,
    /// so the loop makes the place again. It lasts as long as `kept`,
    /// which wakes it.
    pub fn start(
        socket: Option<PathBuf>,
        kept: Arc<Kept>,
        seen: impl Fn() -> Seen + Send + 'static,
        wake: impl Fn() + Send + 'static,
    ) -> Self {
        // One waking kept is enough: it says only to look again.
        let (woken, wakings) = mpsc::sync_channel(1);
        kept.stirred_by(woken.clone());
        let pressed = Pressed::default();
        let taken = Arc::clone(&pressed);
        thread::spawn(move || {
            let asking = Asking {
                socket: socket.as_deref(),
                kept: &kept,
                seen: &seen,
                wake: &wake,
            };
            asking.run(&wakings, &taken);
        });
        Self { woken, pressed }
    }

    /// What the launcher shows may have moved.
    pub fn look(&self) {
        // Full means it is woken already, and gone that it ended.
        let _ = self.woken.try_send(());
    }

    /// Earlier was pressed on the page of the cell at `address`, asking
    /// the turns before `before`.
    pub fn earlier(&self, address: &str, before: i64) {
        let mut pressed = self.pressed.lock().unwrap_or_else(PoisonError::into_inner);
        *pressed = Some((address.to_owned(), before));
        drop(pressed);
        self.look();
    }
}

/// The asking, as its thread holds it.
struct Asking<'a> {
    socket: Option<&'a Path>,
    kept: &'a Kept,
    seen: &'a dyn Fn() -> Seen,
    wake: &'a dyn Fn(),
}

impl Asking<'_> {
    /// Asks at each waking: the newest page as a cell's turns come to
    /// be shown, the place of another cell or none having been shown
    /// between, or as the place shown comes to be made of another
    /// session; and the page before as Earlier is pressed there.
    fn run(&self, wakings: &Receiver<()>, pressed: &Pressed) {
        // The cell whose turns were shown, and asked for, when last
        // looked.
        let mut shown: Option<String> = None;
        while wakings.recv().is_ok() {
            shown = match (self.seen)() {
                Seen::Nothing => {
                    if self.kept.lets_go() {
                        (self.wake)();
                    }
                    None
                }
                Seen::Other => None,
                Seen::Turns(address) => self.looked(shown, address),
            };
            let pressed = pressed
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take();
            // Earlier is a row of the place shown: pressed from
            // anywhere else it asks the watch nothing.
            if let Some((address, before)) = pressed
                && shown.as_deref() == Some(address.as_str())
            {
                self.earlier(&address, before);
            }
        }
    }

    /// The turns of the cell at `address` are shown, those of `shown`
    /// having been when last looked: asks its newest page where it
    /// came to be shown since, or its place came to be made of a
    /// session nothing is held of, and answers the cell now shown and
    /// asked for. A place not made yet names no session to ask for, and
    /// wakes this as it is made.
    fn looked(&self, shown: Option<String>, address: String) -> Option<String> {
        let was = shown.as_deref() == Some(address.as_str());
        let Some(session) = self.kept.wanted(&address) else {
            return shown.filter(|_| was);
        };
        if !was || !self.kept.holds(&address, &session) {
            self.opened(&address, &session);
        }
        Some(address)
    }

    /// The place of the turns of the cell at `address`, made of the
    /// session pi calls `session`, came to be shown: its newest page is
    /// asked for and kept.
    fn opened(&self, address: &str, session: &str) {
        self.kept.opens(address, session);
        (self.wake)();
        let answer = self.ask(session, None);
        self.kept.took(address, session, answer);
        (self.wake)();
    }

    /// Earlier was pressed for the turns of the cell at `address`
    /// before `before`: asked and kept where that is the page held and
    /// no such ask is out.
    fn earlier(&self, address: &str, before: i64) {
        let Some(session) = self.kept.earlier(address, before) else {
            return;
        };
        (self.wake)();
        let answer = self.ask(&session, Some(before));
        self.kept.took_earlier(address, before, answer);
        (self.wake)();
    }

    /// Asks the watch for a page of `session`'s turns, the newest or
    /// those before `before`, and says in the journal why it gave
    /// none, where it didn't.
    fn ask(&self, session: &str, before: Option<i64>) -> Answer {
        let Some(socket) = self.socket else {
            return Answer::Unsaid(super::Unsaid::Unreached);
        };
        let mut ask = json!({"id": 1, "ask": "turns", "session": session, "limit": PAGE});
        if let Some(before) = before {
            ask["before"] = json!(before);
        }
        let reply = sprout::asked(socket, &ask, PATIENCE);
        let why = unsaid(&reply);
        let answer = Answer::of(reply);
        if let Answer::Unsaid(unsaid) = &answer {
            let why = why.unwrap_or_else(|| "its answer couldn't be read".to_owned());
            eprintln!(
                "agents: spend-watch's turns unread ({}): {why}",
                unsaid.word()
            );
        }
        answer
    }
}

/// The most of the watch's own message that goes to the journal, in
/// characters.
const SAID: usize = 200;

/// Why `reply` gave no page, as the journal says it: the error that
/// kept the ask from the watch, or the watch's refusal by its code
/// and message. None where it refused nothing.
fn unsaid(reply: &Result<Value, Unanswered>) -> Option<String> {
    match reply {
        Err(Unanswered::Unreached(error)) => Some(error.to_string()),
        Err(Unanswered::Silent) => Some(format!("nothing said in {PATIENCE:?}")),
        Ok(reply) => {
            let error = reply.get("error").filter(|error| !error.is_null())?;
            let said: String = error.to_string().chars().take(SAID).collect();
            Some(said)
        }
    }
}

#[cfg(test)]
#[path = "asked_tests.rs"]
pub(crate) mod tests;
