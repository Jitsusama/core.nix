//! The asks Joel answered whole whose answers are kept for their
//! sessions, watched at the agents daemon's socket (its
//! `wants/kept/answer_held.rs`). The node says a cell needs him from
//! its session's presence, and a presence asks on until its session
//! takes his answer: seconds for most, minutes for one compacting.
//! Only the daemon that keeps the answer knows the ask is answered,
//! and it says each such ask as a record of a kind of its own: its
//! session's address and since when it asked. The window reads them
//! to leave such a cell out of those that need him
//! (window/waiting.rs).
//!
//! One watch a window, of that kind alone: the daemon makes nothing
//! more for it and says only the records that moved. Nothing is
//! written to the daemon by it after the watch is asked.
//!
//! Where the daemon isn't there, hangs up or refuses the kind, as
//! one from before the kind does for as long as it runs, the window
//! is told it is away, once for each change of the words it is away
//! in, and holds none of them: every cell is then counted as the
//! node says it. The daemon is asked again every two seconds, as
//! the node is where it hangs up (node.rs).

use std::path::Path;
use std::thread;
use std::time::Duration;

use daemon_serve::watch::Watch;
use serde_json::Value;

/// The kind the daemon says each such ask as.
const KIND: &str = "answer-held";

/// The daemon's socket, under the login's runtime folder (the same
/// one a start is asked at, sprout/agents.rs).
const SOCKET: &str = "daemons/agents.sock";

/// How long to wait before asking a daemon that is away again.
const AGAIN: Duration = Duration::from_secs(2);

/// What the watch's thread hands the window.
#[derive(Debug, PartialEq, Eq)]
pub enum Kept {
    /// An answer to the watch, to mend those held with.
    Says(Value),
    /// The daemon is away, in the words that say how: none of what
    /// was held stands.
    Away(String),
}

/// Follows the daemon's watch of the asks he answered whole on a
/// thread of its own, under the `runtime` folder the login names,
/// handing `hear` each answer and each change in how it is away,
/// until `hear` says its holder has gone. With no such folder there
/// is no daemon to ask, and nothing is followed.
pub fn follow(runtime: Option<&Path>, hear: impl Fn(Kept) -> bool + Send + 'static) {
    let Some(socket) = runtime.map(|folder| folder.join(SOCKET)) else {
        return;
    };
    thread::spawn(move || followed(&socket, &hear, &|| thread::sleep(AGAIN)));
}

/// Follows the watch at `socket` until `hear` says its holder has
/// gone, opening it again after each `pause` once it ends or can't
/// be opened. How it is away is handed on only as its words change,
/// so a daemon that refuses each opening alike is said once.
fn followed(socket: &Path, hear: &dyn Fn(Kept) -> bool, pause: &dyn Fn()) {
    let mut away: Option<String> = None;
    loop {
        let why = match Watch::open(socket, KIND) {
            Ok(mut watch) => loop {
                match watch.answer() {
                    Ok(answer) => {
                        away = None;
                        if !hear(Kept::Says(answer)) {
                            return;
                        }
                    }
                    Err(why) => break why.to_string(),
                }
            },
            Err(why) => why.to_string(),
        };
        if away.as_ref() != Some(&why) {
            if !hear(Kept::Away(why.clone())) {
                return;
            }
            away = Some(why);
        }
        pause();
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixListener;
    use std::path::PathBuf;

    use serde_json::json;

    use super::*;

    /// A folder of the test's own under the temporary one, emptied.
    fn folder(test: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("portal-kept-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(folder.join("daemons")).expect("a folder to listen in");
        folder
    }

    /// Takes one caller at `daemon`, reads its hello and its watch,
    /// answers the watch with each of `lines` and hangs up; what it
    /// was asked comes back.
    fn serves(daemon: &UnixListener, lines: &[Value]) -> Vec<Value> {
        let (mut caller, _) = daemon.accept().expect("a caller");
        let mut read = BufReader::new(caller.try_clone().expect("a second hand"));
        let mut asked = Vec::new();
        for _ in 0..2 {
            let mut line = String::new();
            read.read_line(&mut line).expect("a line asked");
            asked.push(serde_json::from_str(&line).expect("an ask"));
        }
        for line in lines {
            writeln!(caller, "{line}").expect("the caller listens");
        }
        asked
    }

    #[test]
    fn the_watch_asks_that_kind_alone_and_hands_on_each_answer_then_how_it_went_away() {
        let folder = folder("says");
        let socket = folder.join(SOCKET);
        let daemon = UnixListener::bind(&socket).expect("a socket to listen at");
        let held = json!({"key": "answer-held:agents:SKIFF:question@2026-12-08T09:30:00.000Z",
            "kind": "answer-held", "address": "SKIFF", "wants": "question",
            "since": "2026-12-08T09:30:00.000Z"});
        let whole = json!({"id": 2, "records": [held]});
        let gone = json!({"id": 2, "gone": [held["key"]]});
        let serving = thread::spawn(move || serves(&daemon, &[whole, gone]));
        let heard = RefCell::new(Vec::new());
        // Its holder goes once it has heard the daemon is away.
        let hear = |kept: Kept| {
            let away = matches!(kept, Kept::Away(_));
            heard.borrow_mut().push(kept);
            !away
        };
        followed(&socket, &hear, &|| panic!("it waited on a holder gone"));
        let asked = serving.join().expect("the daemon's thread");
        let watch = json!({"id": 2, "ask": "watch", "kind": "answer-held"});
        assert_eq!(asked[1], watch, "what it asked to watch");
        let heard = heard.into_inner();
        let whole = json!({"id": 2, "records": [held]});
        let gone = json!({"id": 2, "gone": [held["key"]]});
        let away = Kept::Away("the daemon hung up".to_owned());
        let told = [Kept::Says(whole), Kept::Says(gone), away];
        assert_eq!(heard, told, "what its holder was handed");
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_daemon_away_is_said_once_for_each_change_of_its_words_and_asked_again() {
        let folder = folder("away");
        let socket = folder.join(SOCKET);
        let daemon = UnixListener::bind(&socket).expect("a socket to listen at");
        // It refuses the kind twice alike, as one from before it
        // does, and is gone at the third asking.
        let refused = json!({"id": 2, "error": {"code": "unknown-kind",
            "message": "no kind answer-held here"}});
        let serving = thread::spawn(move || {
            for _ in 0..2 {
                serves(&daemon, std::slice::from_ref(&refused));
            }
        });
        let heard = RefCell::new(Vec::new());
        let paused = Cell::new(0);
        let hear = |kept: Kept| {
            heard.borrow_mut().push(kept);
            heard.borrow().len() < 2
        };
        let serving = RefCell::new(Some(serving));
        let pause = || {
            paused.set(paused.get() + 1);
            // The daemon has gone from its socket by the third.
            if paused.get() == 2 {
                let served = serving.borrow_mut().take().expect("its thread");
                served.join().expect("the daemon's thread");
                std::fs::remove_file(&socket).expect("its socket");
            }
        };
        followed(&socket, &hear, &pause);
        let refused = "the watch was refused: no kind answer-held here".to_owned();
        let heard = heard.into_inner();
        assert_eq!(
            heard.len(),
            2,
            "said more than as its words changed: {heard:?}"
        );
        assert_eq!(
            heard[0],
            Kept::Away(refused),
            "a daemon from before the kind"
        );
        let Kept::Away(gone) = &heard[1] else {
            panic!("a daemon gone was said to answer: {heard:?}");
        };
        assert!(gone.contains("No such file"), "why none answers: {gone}");
        assert_eq!(paused.get(), 2, "it paused once after each end");
        let _ = std::fs::remove_dir_all(&folder);
    }

    // What its holder took from an answer stands until it hears
    // the daemon away, so each going after an answer is said, in
    // whatever words the last one was.
    #[test]
    fn a_daemon_that_answers_and_goes_the_same_way_twice_is_said_away_each_time() {
        let folder = folder("again");
        let socket = folder.join(SOCKET);
        let daemon = UnixListener::bind(&socket).expect("a socket to listen at");
        let none = || json!({"id": 2, "records": []});
        let serving = thread::spawn(move || {
            for _ in 0..2 {
                serves(&daemon, &[none()]);
            }
        });
        let heard = RefCell::new(Vec::new());
        // Its holder goes once it has heard the daemon away twice.
        let hear = |kept: Kept| {
            heard.borrow_mut().push(kept);
            let away = |kept: &&Kept| matches!(kept, Kept::Away(_));
            heard.borrow().iter().filter(away).count() < 2
        };
        followed(&socket, &hear, &|| {});
        serving.join().expect("the daemon's thread");
        let hung = || Kept::Away("the daemon hung up".to_owned());
        let told = [Kept::Says(none()), hung(), Kept::Says(none()), hung()];
        assert_eq!(heard.into_inner(), told, "what its holder was handed");
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn with_no_runtime_folder_nothing_is_followed() {
        follow(None, |_| {
            panic!("something was heard with no daemon to ask")
        });
    }
}
