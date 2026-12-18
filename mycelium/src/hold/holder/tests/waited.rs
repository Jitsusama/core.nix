//! A holder's wait for its parked program's wake, run by itself: no
//! program and no window, only the wait, its terminal and its
//! record, so a case can say how often the wait looks.
//!
//! A mark laid on a parked hold is answered as it lands, not at the
//! wait's next look: a node packs a session only once the mark is
//! answered, and a move is held to seconds, of which a look is one.
//! The case here sets the looks an hour apart, so only the watch of
//! the mark can have had the wait answer it.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::AtomicU32;
use std::time::Duration;

use tokio::sync::{broadcast, watch};

use super::super::super::watch as watched;
use super::super::claimed::{self, Answer, Claim};
use super::super::record::Record;
use super::super::waking::{Wait, Woke};
use super::super::{OUTPUT_BACKLOG, Shown, Terminal, WAKE_LOOK};
use super::{Held, PATIENCE, WINDOW, shown};

/// The id the hold of these cases is held as.
const ID: &str = "waited1";

/// A terminal no program runs on, with its child end, kept while the
/// terminal is.
fn terminal() -> (Terminal, pty_process::Pts) {
    let (pty, pts) = pty_process::open().expect("a terminal");
    let (_, writing) = pty.into_split();
    let (drawn, _) = broadcast::channel(OUTPUT_BACKLOG);
    let terminal = Terminal {
        writing: tokio::sync::Mutex::new(writing),
        size: Mutex::new(WINDOW),
        drawn,
        parked: watch::Sender::new(false),
        running: AtomicU32::new(0),
    };
    (terminal, pts)
}

/// The record of a parked hold in `dir`, as its holder writes it.
fn parked_record(dir: &Path) -> Record {
    let held = Held {
        id: ID.to_owned(),
        command: vec!["sh".to_owned()],
        folder: dir.to_owned(),
        holder: std::process::id(),
        pid: 0,
        parked: true,
        since: jiff::Timestamp::now().to_string(),
        joined: Some(0),
        unjoined_since: None,
        windows: Vec::new(),
    };
    Record::write(dir, &held).expect("the record is written")
}

/// What the wait of a parked hold waits over, kept for as long as a
/// case waits: its record, what its windows are shown, its terminal
/// with the child end, and where its wake and its steers are said.
struct Parked {
    record: Record,
    shown: Shown,
    terminal: Terminal,
    _pts: pty_process::Pts,
    waking: PathBuf,
    steering: PathBuf,
}

impl Parked {
    /// A parked hold whose record is in `dir`.
    fn held_in(dir: &Path) -> Self {
        let (terminal, pts) = terminal();
        Self {
            record: parked_record(dir),
            shown: shown(),
            terminal,
            _pts: pts,
            waking: dir.join("waking"),
            steering: dir.join("steering"),
        }
    }

    /// Its wait, which looks each `look`.
    fn wait(&self, look: Duration) -> Wait<'_> {
        Wait {
            record: &self.record,
            shown: &self.shown,
            terminal: &self.terminal,
            waking: &self.waking,
            steering: &self.steering,
            look,
        }
    }
}

#[tokio::test]
async fn a_key_typed_as_soon_as_its_window_is_told_it_parked_wakes_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let held = Parked::held_in(dir.path());
    let (wait, terminal) = (held.wait(WAKE_LOOK), &held.terminal);
    // Parked before a window is told, the key it types once told, before
    // anything waits for one, is still the wake rather than the program's.
    let parked = terminal.parks();
    assert!(
        terminal.wakes(),
        "the key is a wake, never typed to no program"
    );

    let woke = tokio::time::timeout(PATIENCE, wait.woken(parked, None))
        .await
        .expect("the key typed before the wait still wakes it");

    assert!(
        matches!(woke, Some(Woke::Key)),
        "wanted: the key said as what woke it"
    );
    assert!(!terminal.is_parked(), "woken, it is no longer parked");
}

#[tokio::test]
async fn a_mark_is_answered_as_it_lands_and_its_answer_goes_as_it_does_between_two_looks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_watching, mut changes) = watched(dir.path()).expect("the folder is watched");
    let held = Parked::held_in(dir.path());
    let wait = held.wait(Duration::from_secs(3600));
    let waiting = wait.woken(held.terminal.parks(), None);
    tokio::pin!(waiting);
    // Its first look is made as the wait begins, and the next is an
    // hour on: polled once, the wait has looked and found no mark.
    tokio::select! {
        biased;
        _ = &mut waiting => panic!("nothing came to wake it"),
        () = std::future::ready(()) => {}
    }
    assert_eq!(
        claimed::answered(dir.path(), ID),
        Answer::Waits,
        "wanted: no claim answered where none is laid"
    );

    for (lays, wanted) in [
        (true, Answer::Run("run-1".to_owned())),
        (false, Answer::Waits),
    ] {
        if lays {
            let claim = Claim::of_this_process("c-1", "run-1").expect("a claim of this process");
            claimed::lay(dir.path(), ID, &claim).expect("the mark is laid");
        } else {
            claimed::lift(dir.path(), ID).expect("the mark is taken away");
        }
        let answering = tokio::time::timeout(PATIENCE, async {
            while claimed::answered(dir.path(), ID) != wanted {
                changes.recv().await;
            }
        });
        tokio::select! {
            _ = &mut waiting => panic!("nothing came to wake it"),
            answered = answering => assert!(
                answered.is_ok(),
                "wanted: the record to say {wanted:?} with no look made, the mark {}; it says {:?}",
                if lays { "laid" } else { "taken away" },
                claimed::answered(dir.path(), ID)
            ),
        }
    }
}
