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
use super::{Asker, Reads, Seen};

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
            let said = answer(&ask);
            if asked.send(ask).is_err() {
                return;
            }
            if let Some(said) = said {
                let _ = writeln!(stream, "{said}");
            }
        }
    });
    (socket, asks)
}

/// An asking under a case's hand: what the launcher is said to show,
/// which session the cell is found by, and what it kept.
struct Case {
    asker: Asker,
    kept: Arc<Kept>,
    seen: Arc<Mutex<Seen>>,
    session: Arc<Mutex<Option<String>>>,
    /// One for each time the asking read what is shown.
    looked: Receiver<()>,
    /// One for each time it woke the loop.
    woke: Receiver<()>,
}

impl Case {
    /// Starts the asking of the watch at `socket`, the launcher shut
    /// and the cell found by its session.
    fn of(socket: Option<PathBuf>) -> Self {
        let kept = Arc::new(Kept::default());
        let seen = Arc::new(Mutex::new(Seen::Nothing));
        let session = Arc::new(Mutex::new(Some(SESSION.to_owned())));
        let (looks, looked) = mpsc::channel();
        let (stirs, woke) = mpsc::channel();
        let (shown, found) = (Arc::clone(&seen), Arc::clone(&session));
        let reads = Reads {
            seen: Box::new(move || {
                let _ = looks.send(());
                shown.lock().unwrap_or_else(PoisonError::into_inner).clone()
            }),
            session: Box::new(move |address| {
                let found = found.lock().unwrap_or_else(PoisonError::into_inner);
                found.clone().filter(|_| address == CELL)
            }),
        };
        let stir = move || {
            let _ = stirs.send(());
        };
        Self {
            asker: Asker::start(socket, Arc::clone(&kept), reads, stir),
            kept,
            seen,
            session,
            looked,
            woke,
        }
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
    let (socket, _asks) = watch("refusing", move |_| Some(refusal.clone()));
    let refused = Case::of(Some(socket));
    refused.shows_turns();
    assert_eq!(
        refused.read(),
        Some(Read::Unsaid(Unsaid::NotAnswering)),
        "and one that refuses is read by its code"
    );
    // Not asked again while still shown, though it gave no page: only
    // stepping in anew asks again.
    refused.shows_turns();
    refused.shows(Seen::Other);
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
fn a_cell_not_found_is_asked_nothing_and_looked_for_again() {
    let (socket, asks) = watch("unfound", |_| Some(page(&[300], false)));
    let case = Case::of(Some(socket));
    let found = |session: Option<&str>| {
        let mut held = case.session.lock().unwrap_or_else(PoisonError::into_inner);
        *held = session.map(str::to_owned);
    };
    found(None);
    case.shows_turns();
    assert_eq!(
        (asks.try_recv().ok(), case.read(), case.woken()),
        (None, None, 0),
        "a place whose cell the realm doesn't hold yet asks the watch nothing"
    );
    found(Some(SESSION));
    case.shows_turns();
    assert_eq!(
        (asks.try_iter().count(), ats(case.read())),
        (1, vec![300]),
        "and is asked as the cell is found, the place still shown"
    );
    case.shows(Seen::Turns("REEF01".to_owned()));
    assert_eq!(
        (asks.try_recv().ok(), ats(case.read())),
        (None, vec![300]),
        "another cell's place, which nothing here finds, asks nothing"
    );
}
