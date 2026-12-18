//! The cases of the asking of the spend watch (`asked.rs`), each
//! against a stand-in for the watch's socket that answers the
//! contract's shape: the watch's own `serve` refuses this ask, since
//! it prices by a pass only its daemon makes.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};

use super::super::{Kept, Read, Unsaid};
use super::{Asker, Seen};

/// How long a case waits on the asking's thread before it fails.
const WAIT: Duration = Duration::from_secs(10);

/// The cell the cases show, and pi's id for its session.
const CELL: &str = "TIDE01";
const SESSION: &str = "s-tide01";

/// One turn as the watch answers it, at `at`.
pub(crate) fn turn(at: i64) -> Value {
    json!({"at": at, "model": "claude-opus-4-7", "kind": "agent", "budget": "proxy",
        "dollars": 0.25, "estimated": true,
        "tokens": {"input": 1, "output": 2, "cache_read": 3, "cache_write": 4}})
}

/// The watch's answer of the turns at `ats`, with older ones or none.
pub(crate) fn page(ats: &[i64], more: bool) -> Value {
    let turns: Vec<Value> = ats.iter().copied().map(turn).collect();
    json!({"id": 1, "turns": turns, "more": more, "over": {"since": 100, "count": 3}})
}

/// A stand-in for the spend watch at a socket of `case`'s own: each
/// connection's one line is kept as an ask, and answered with what
/// `answer` says of it, or with nothing where it says none. Gives the
/// socket and the asks as they come.
pub(crate) fn watch(
    case: &str,
    answer: impl Fn(&Value) -> Option<Value> + Send + 'static,
) -> (PathBuf, Receiver<Value>) {
    let name = format!("agents-turns-{case}-{}.sock", std::process::id());
    let socket = std::env::temp_dir().join(name);
    let _ = std::fs::remove_file(&socket);
    let listener = UnixListener::bind(&socket).expect("the stand-in watch listens");
    let (asked, asks) = mpsc::channel();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut line = String::new();
            let mut reader = BufReader::new(stream.try_clone().expect("a second hold"));
            if reader.read_line(&mut line).is_err() {
                continue;
            }
            let ask: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
            // Told before it is answered, so a case may hold an answer
            // back while it reads what the ask left.
            if asked.send(ask.clone()).is_err() {
                return;
            }
            if let Some(said) = answer(&ask) {
                let _ = writeln!(stream, "{said}");
            }
        }
    });
    (socket, asks)
}

/// An asking under a case's hand: what the launcher is said to show,
/// and what it kept.
struct Case {
    asker: Asker,
    kept: Arc<Kept>,
    seen: Arc<Mutex<Seen>>,
    /// The stand-in watch's socket, taken away with the case.
    socket: Option<PathBuf>,
    /// One for each time the asking read what is shown.
    looked: Receiver<()>,
    /// One for each time it woke the loop.
    woke: Receiver<()>,
}

impl Case {
    /// Starts the asking of the watch at `socket`, the launcher shut
    /// and the cell's place made of its session.
    fn of(socket: Option<PathBuf>) -> Self {
        let case = Self::unmade(socket);
        case.kept.wants(CELL, SESSION);
        case.settles();
        case
    }

    /// Starts the asking of the watch at `socket`, the launcher shut
    /// and no place made yet.
    fn unmade(socket: Option<PathBuf>) -> Self {
        let kept = Arc::new(Kept::default());
        let seen = Arc::new(Mutex::new(Seen::Nothing));
        let (looks, looked) = mpsc::channel();
        let (stirs, woke) = mpsc::channel();
        let shown = Arc::clone(&seen);
        let reads = move || {
            let _ = looks.send(());
            shown.lock().unwrap_or_else(PoisonError::into_inner).clone()
        };
        let stir = move || {
            let _ = stirs.send(());
        };
        Self {
            asker: Asker::start(socket.clone(), Arc::clone(&kept), reads, stir),
            kept,
            seen,
            socket,
            looked,
            woke,
        }
    }

    /// The cell's place is made of the session pi calls `session`,
    /// another than it was last made of, as a making of it says, and
    /// the asking that woke has looked.
    fn made_of(&self, session: &str) {
        self.kept.wants(CELL, session);
        self.settles();
    }

    /// Waits until the asking has taken up the look it was last given
    /// whole: it reads what is shown once a look, one look at a time,
    /// so a second read begun says the first one's asks are answered.
    fn settles(&self) {
        self.looked.recv_timeout(WAIT).expect("the asking looked");
        self.asker.look();
        self.looked
            .recv_timeout(WAIT)
            .expect("the asking looked again");
    }

    /// The launcher comes to show `seen`, and the asking is told so.
    fn shows(&self, seen: Seen) {
        *self.seen.lock().unwrap_or_else(PoisonError::into_inner) = seen;
        self.asker.look();
        self.settles();
    }

    /// The launcher comes to show the cell's turns.
    fn shows_turns(&self) {
        self.shows(Seen::Turns(CELL.to_owned()));
    }

    /// Earlier is pressed for the turns before `before`.
    fn presses(&self, before: i64) {
        self.asker.earlier(CELL, before);
        self.settles();
    }

    /// What is held of the cell's turns.
    fn read(&self) -> Option<Read> {
        self.kept.read(CELL, SESSION)
    }

    /// How many times the loop was woken since this was last asked.
    fn woken(&self) -> usize {
        self.woke.try_iter().count()
    }
}

impl Drop for Case {
    fn drop(&mut self) {
        if let Some(socket) = &self.socket {
            let _ = std::fs::remove_file(socket);
        }
    }
}

/// The turns of a page held, by their moments.
fn ats(read: Option<Read>) -> Vec<i64> {
    match read {
        Some(Read::Page(page, None)) => page.turns.iter().map(|turn| turn.at).collect(),
        other => panic!("no page held: {other:?}"),
    }
}

#[test]
fn the_watch_is_asked_once_as_the_place_comes_to_be_shown() {
    let (socket, asks) = watch("shown", |_| Some(page(&[300, 200], true)));
    let case = Case::of(Some(socket));
    case.shows(Seen::Nothing);
    case.shows(Seen::Other);
    assert_eq!(
        (asks.try_recv().ok(), case.read(), case.woken()),
        (None, None, 0),
        "a launcher shut, or showing another place, asks the watch nothing"
    );
    case.shows_turns();
    assert_eq!(
        asks.try_recv().ok(),
        Some(json!({"id": 1, "ask": "turns", "session": SESSION, "limit": 48})),
        "shown, the newest page of the cell's session is asked for"
    );
    assert_eq!(
        (ats(case.read()), case.woken()),
        (vec![300, 200], 2),
        "and kept, the loop woken as its ask goes out and as its answer comes"
    );
    case.shows_turns();
    case.shows_turns();
    assert_eq!(
        (asks.try_recv().ok(), case.woken()),
        (None, 0),
        "still shown, however often the view is told again, it is asked no more: no \
         clock asks, and no making"
    );
    case.shows(Seen::Other);
    assert_eq!(
        (asks.try_recv().ok(), ats(case.read())),
        (None, vec![300, 200]),
        "stepped out of, nothing is asked and the page stays in hand"
    );
    case.shows_turns();
    assert!(
        asks.try_recv().is_ok() && asks.try_recv().is_err(),
        "stepped in to again, the newest page is asked once more"
    );
    case.shows(Seen::Nothing);
    assert_eq!(
        (case.read(), asks.try_recv().ok()),
        (None, None),
        "and as the launcher shuts what was held is let go"
    );
}

#[test]
fn earlier_asks_the_turns_before_the_pages_last() {
    // A moment past what a float holds whole, so a `before` that went
    // through one would come back another number.
    let last = 9_007_199_254_740_993_i64;
    let (socket, asks) = watch("earlier", move |ask| {
        Some(match ask.get("before") {
            Some(_) => page(&[100, 50], false),
            None => page(&[last + 7, last], true),
        })
    });
    let case = Case::of(Some(socket));
    case.shows_turns();
    let _ = (asks.try_recv(), case.woken());
    case.presses(300);
    assert_eq!(
        (asks.try_recv().ok(), case.woken()),
        (None, 0),
        "a press that names another turn than the page's last asks nothing"
    );
    case.presses(last);
    let asked = asks.try_recv().expect("Earlier asks the watch");
    assert_eq!(
        asked,
        json!({"id": 1, "ask": "turns", "session": SESSION, "limit": 48, "before": last}),
        "the page before the last turn's moment, as the whole number the watch gave"
    );
    assert!(asked["before"].is_i64(), "{asked}");
    assert_eq!(
        (ats(case.read()), case.woken()),
        (vec![100, 50], 2),
        "and the page before takes the place of the one shown"
    );
    case.presses(last);
    assert_eq!(
        asks.try_recv().ok(),
        None,
        "pressed again for a page since replaced, nothing is asked"
    );
}

#[test]
fn a_watch_that_cant_be_asked_or_doesnt_answer_says_which() {
    let unnamed = Case::of(None);
    unnamed.shows_turns();
    assert_eq!(
        unnamed.read(),
        Some(Read::Unsaid(Unsaid::Unreached)),
        "with no socket named the watch is unreached"
    );
    let gone = std::env::temp_dir().join("agents-turns-no-watch.sock");
    let _ = std::fs::remove_file(&gone);
    let absent = Case::of(Some(gone));
    absent.shows_turns();
    assert_eq!(
        absent.read(),
        Some(Read::Unsaid(Unsaid::Unreached)),
        "and so it is where nothing listens at its socket"
    );
    let (socket, asks) = watch("silent", |_| None);
    let silent = Case::of(Some(socket));
    silent.shows_turns();
    assert_eq!(
        (asks.try_recv().is_ok(), silent.read()),
        (true, Some(Read::Unsaid(Unsaid::Silent))),
        "a watch that takes the ask and says nothing is silent"
    );
    let refusal = json!({"id": 1, "error": {"code": "not-answering", "message": "no pass"}});
    let (socket, refusals) = watch("refusing", move |_| Some(refusal.clone()));
    let refused = Case::of(Some(socket));
    refused.shows_turns();
    assert_eq!(
        refused.read(),
        Some(Read::Unsaid(Unsaid::NotAnswering)),
        "and one that refuses is read by its code"
    );
    let _ = refusals.try_iter().count();
    refused.shows_turns();
    refused.shows_turns();
    assert_eq!(
        (refusals.try_recv().ok(), refused.read()),
        (None, Some(Read::Unsaid(Unsaid::NotAnswering))),
        "a place that got no page is not asked again while it stays shown, however \
         often it is looked at"
    );
    let (socket, asks) = watch("recovered", |_| Some(page(&[300], false)));
    let recovered = Case::of(Some(socket));
    recovered.shows_turns();
    recovered.shows(Seen::Other);
    recovered.shows_turns();
    assert_eq!(
        (asks.try_iter().count(), ats(recovered.read())),
        (2, vec![300]),
        "each step in asks once"
    );
}

#[test]
fn a_newest_page_the_watch_wont_give_takes_the_place_of_the_one_in_hand() {
    let refusal = json!({"id": 1, "error": {"code": "not-done", "message": "unread"}});
    let asked = std::sync::atomic::AtomicUsize::new(0);
    let (socket, _asks) = watch("stale", move |_| {
        let nth = asked.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Some(if nth == 0 {
            page(&[300, 200], true)
        } else {
            refusal.clone()
        })
    });
    let case = Case::of(Some(socket));
    case.shows_turns();
    assert_eq!(
        ats(case.read()),
        [300, 200],
        "the first step in reads a page"
    );
    case.shows(Seen::Other);
    case.shows_turns();
    assert_eq!(
        case.read(),
        Some(Read::Unsaid(Unsaid::NotDone)),
        "stepped in to again, a newest page refused says why, and the page from before \
         is not left reading as the newest"
    );
}

#[test]
fn a_place_left_while_its_ask_is_out_keeps_nothing_of_the_answer() {
    let (release, held) = mpsc::channel::<()>();
    let held = Mutex::new(held);
    let (socket, asks) = watch("left", move |_| {
        let held = held.lock().unwrap_or_else(PoisonError::into_inner);
        held.recv_timeout(WAIT)
            .expect("the case lets the answer go");
        Some(page(&[300], false))
    });
    let case = Case::of(Some(socket));
    *case.seen.lock().unwrap_or_else(PoisonError::into_inner) = Seen::Turns(CELL.to_owned());
    case.asker.look();
    asks.recv_timeout(WAIT).expect("the watch is asked");
    assert_eq!(
        case.read(),
        Some(Read::Unsaid(Unsaid::Asking)),
        "while its ask is out the place says so"
    );
    // He shuts the launcher and opens another cell's turns meanwhile:
    // the asking, held by its one ask, has looked at neither yet.
    case.kept.opens("REEF01", "s-reef01");
    release.send(()).expect("the watch answers");
    case.shows(Seen::Other);
    assert_eq!(
        (
            case.read(),
            case.kept.read("REEF01", "s-reef01"),
            asks.try_recv().ok()
        ),
        (None, Some(Read::Unsaid(Unsaid::Asking)), None),
        "an answer that comes for a cell no longer the one held is dropped, and asks \
         nothing more"
    );
}

#[test]
fn the_watch_is_asked_for_the_session_the_place_is_made_of() {
    let (socket, asks) = watch("made-of", |_| Some(page(&[300], false)));
    let case = Case::unmade(Some(socket));
    case.shows_turns();
    assert_eq!(
        (asks.try_recv().ok(), case.read(), case.woken()),
        (None, None, 0),
        "a place shown that no making has made yet asks the watch nothing"
    );
    case.made_of(SESSION);
    assert_eq!(
        (
            asks.try_recv().map(|ask| ask["session"].clone()).ok(),
            ats(case.read())
        ),
        (Some(json!(SESSION)), vec![300]),
        "and is asked as it is made, the place still shown, with no look from the shell"
    );
    case.made_of("s-newer");
    assert_eq!(
        (
            asks.try_recv().map(|ask| ask["session"].clone()).ok(),
            case.read(),
            ats(case.kept.read(CELL, "s-newer"))
        ),
        (Some(json!("s-newer")), None, vec![300]),
        "a session that takes the address while its turns are shown is asked for, and \
         nothing is left saying the watch is being asked"
    );
    case.shows(Seen::Turns("REEF01".to_owned()));
    assert_eq!(
        asks.try_recv().ok(),
        None,
        "another cell's place, which no making has made, asks nothing"
    );
    case.shows_turns();
    assert_eq!(
        asks.try_iter().count(),
        1,
        "and stepping back from it to the first cell's asks that one's newest again"
    );
}

#[test]
fn earlier_pressed_while_its_place_isnt_shown_asks_nothing() {
    let (socket, asks) = watch("unshown", |_| Some(page(&[300, 200], true)));
    let case = Case::of(Some(socket));
    case.shows_turns();
    let _ = asks.try_iter().count();
    case.shows(Seen::Other);
    case.presses(200);
    assert_eq!(
        (asks.try_recv().ok(), ats(case.read())),
        (None, vec![300, 200]),
        "Earlier is a row of the place shown: pressed from elsewhere it asks nothing"
    );
}
