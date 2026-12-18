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
//! One ask is out at a time. What was shown is looked at again as each
//! answer comes, so a place he left while its ask was out is asked
//! nothing more, and one he came to meanwhile is asked then.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use serde_json::json;

use super::{Answer, Kept, PAGE, Unsaid};
use crate::sprout;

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

/// Finds pi's id for the session of the cell at an address.
pub type Finds = Box<dyn Fn(&str) -> Option<String> + Send>;

/// What the asking reads the launcher's view and the realm by, each
/// beside the daemon's loop.
pub struct Reads {
    /// What the launcher shows now.
    pub seen: Box<dyn Fn() -> Seen + Send>,
    /// Pi's id for the session of the cell at an address, as its page
    /// reads it; none where no cell goes by it.
    pub session: Finds,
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
    /// socket is named, keeping what it reads in `kept` and calling
    /// `wake` as that moves, so the loop makes the place again.
    pub fn start(
        socket: Option<PathBuf>,
        kept: Arc<Kept>,
        reads: Reads,
        wake: impl Fn() + Send + 'static,
    ) -> Self {
        // One waking kept is enough: it says only to look again.
        let (woken, wakings) = mpsc::sync_channel(1);
        let pressed = Pressed::default();
        let taken = Arc::clone(&pressed);
        thread::spawn(move || {
            let asking = Asking {
                socket: socket.as_deref(),
                kept: &kept,
                reads: &reads,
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
    reads: &'a Reads,
    wake: &'a dyn Fn(),
}

impl Asking<'_> {
    /// Asks until nothing can wake it any more: the newest page as a
    /// cell's turns come to be shown, the place of another cell or none
    /// having been shown between, and the page before as Earlier is
    /// pressed.
    fn run(&self, wakings: &Receiver<()>, pressed: &Pressed) {
        // The cell whose turns were shown when last looked.
        let mut shown: Option<String> = None;
        while wakings.recv().is_ok() {
            match (self.reads.seen)() {
                Seen::Nothing => {
                    if self.kept.lets_go() {
                        (self.wake)();
                    }
                    shown = None;
                }
                Seen::Other => shown = None,
                // One whose cell wasn't found is looked for again at
                // the next waking, as one not yet shown.
                Seen::Turns(address) => {
                    if shown.as_deref() == Some(address.as_str()) || self.opened(&address) {
                        shown = Some(address);
                    }
                }
            }
            let pressed = pressed
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take();
            if let Some((address, before)) = pressed {
                self.earlier(&address, before);
            }
        }
    }

    /// The place of the turns of the cell at `address` came to be
    /// shown: its newest page is asked for and kept, and this answers
    /// that it was. A cell nothing goes by has no place, and nothing to
    /// ask of.
    fn opened(&self, address: &str) -> bool {
        let Some(session) = (self.reads.session)(address) else {
            return false;
        };
        self.kept.opens(address, &session);
        (self.wake)();
        let answer = self.ask(&session, None);
        self.kept.took(address, &session, answer);
        (self.wake)();
        true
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
    /// those before `before`.
    fn ask(&self, session: &str, before: Option<i64>) -> Answer {
        let Some(socket) = self.socket else {
            return Answer::Unsaid(Unsaid::Unreached);
        };
        let mut ask = json!({"id": 1, "ask": "turns", "session": session, "limit": PAGE});
        if let Some(before) = before {
            ask["before"] = json!(before);
        }
        Answer::of(sprout::asked(socket, &ask, PATIENCE))
    }
}

#[cfg(test)]
#[path = "asked_tests.rs"]
pub(crate) mod tests;
