//! The engine on a clock the test sets, with a stand-in releaser, so a
//! yes can land in a moment the daemon leaves no test to reach: between
//! an ask's ten minutes and the tidy that would mark it ended, and once
//! what the releaser serves has changed under an ask already drawn.

use std::os::unix::net::UnixDatagram;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering};
use std::sync::{Arc, mpsc};

use secret_asks::ask::{Ask, WAITS_MS};
use secret_asks::engine::{self, Engine, Releaser, Secret, Setting, Unread};
use secret_asks::words::Words;
use serde_json::{Value, json};

/// The item each ask names.
const ITEM: &str = "op://Private/Release Test/password";
/// The launcher's vocabulary, which the engine says its rows in.
const VOCABULARY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../quickshell/launcher/words.json"
);
/// What the stand-in releaser would read, were it ever asked.
const VALUE: &str = "this-is-not-a-secret";
/// Why the stand-in releaser serves no ask once it's turned, in words
/// written for the session, which end on what a session does.
const TURNED: &str = "its place was led elsewhere, and no ask mends it; tell your orchestrator";
/// What his row says of a yes to an ask that may no longer be served.
const WITHHELD: &str =
    "couldn't: it may no longer be released, so nothing was released; the session is told why";

/// A releaser that serves every ask until it's turned, and counts each
/// value it reads.
struct Counting {
    read: Arc<AtomicUsize>,
    turned: Arc<AtomicBool>,
}

impl Releaser for Counting {
    fn refused(&self, _: &Ask) -> Option<String> {
        self.turned
            .load(Ordering::SeqCst)
            .then(|| TURNED.to_owned())
    }

    fn locked(&self) -> bool {
        false
    }

    fn read_value(&self, _: &Ask) -> Result<Secret, Unread> {
        self.read.fetch_add(1, Ordering::SeqCst);
        Ok(Secret::new(VALUE.to_owned()))
    }

    fn command(&self, _: &Ask, value: &Secret) -> Result<Command, String> {
        let mut command = Command::new("sh");
        command.args(["-c", "printf %s \"$1\"", "sh", value.reveal()]);
        Ok(command)
    }
}

/// A folder of the test's own, emptied first.
fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("secret-asks-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("tree")).expect("the folder is made");
    folder
}

/// Puts up an ask for the item, to run in the folder's tree, and answers
/// its id.
fn put_up(folder: &Path) -> String {
    let ran = Command::new(env!("CARGO_BIN_EXE_secret-asks"))
        .args(["ask", "--item", ITEM, "--why", "To try the line.", "--asks"])
        .arg(folder.join("asks"))
        .arg("--tree")
        .arg(folder.join("tree"))
        .output()
        .expect("the ask is put up");
    assert!(ran.status.success(), "the ask wasn't put up: {ran:?}");
    String::from_utf8_lossy(&ran.stdout).trim().to_owned()
}

/// An engine in a folder of its own with one ask drawn, and what a test
/// sets and reads of it.
struct Stood {
    folder: PathBuf,
    engine: Arc<Engine>,
    /// The ask put up and drawn.
    id: String,
    /// The time the engine goes by.
    now: Arc<AtomicI64>,
    /// Each telling of the watches.
    heard: mpsc::Receiver<()>,
    journal: UnixDatagram,
    words: Words,
    /// How many values the releaser read.
    read: Arc<AtomicUsize>,
    /// Whether the releaser serves no ask any more.
    turned: Arc<AtomicBool>,
}

impl Stood {
    /// The engine started in a folder named for the test, an ask put up
    /// and looked at, so its row is drawn.
    fn with_an_ask(name: &str) -> Stood {
        let folder = folder(name);
        let journal =
            UnixDatagram::bind(folder.join("journal.sock")).expect("the journal stand-in binds");
        journal
            .set_nonblocking(true)
            .expect("the journal stand-in reads without waiting");
        let text = std::fs::read_to_string(VOCABULARY).expect("the vocabulary reads");
        let read = Arc::new(AtomicUsize::new(0));
        let turned = Arc::new(AtomicBool::new(false));
        let now = Arc::new(AtomicI64::new(engine::now_ms()));
        let (changed, heard) = mpsc::channel();
        let clock = Arc::clone(&now);
        let engine = Arc::new(
            Engine::new(
                Setting {
                    asks: folder.join("asks"),
                    git: PathBuf::from("git"),
                    home: folder.display().to_string(),
                    words: Words::from_vocabulary(&text).expect("the vocabulary is JSON"),
                    journal: folder.join("journal.sock"),
                    least_shown_ms: None,
                    says_commits: false,
                    forges: Vec::new(),
                    gh: None,
                },
                Box::new(Counting {
                    read: Arc::clone(&read),
                    turned: Arc::clone(&turned),
                }),
                changed,
            )
            .with_clock(move || clock.load(Ordering::SeqCst)),
        );
        let id = put_up(&folder);
        // Now on the clock is after the ask was put up, as it is for a daemon.
        now.store(engine::now_ms(), Ordering::SeqCst);
        engine.look();
        Stood {
            folder,
            engine,
            id,
            now,
            heard,
            journal,
            words: Words::from_vocabulary(&text).expect("the vocabulary is JSON"),
            read,
            turned,
        }
    }

    /// The ask's row as it stands.
    fn row(&self) -> Value {
        let (rows, _) = self.engine.rows();
        rows.iter()
            .find(|row| row["thing"] == format!("ask:{}", self.id))
            .unwrap_or_else(|| panic!("the ask isn't drawn, among {rows:?}"))
            .clone()
    }

    /// The yes the launcher sends for the ask's row, which waits.
    fn yes(&self) -> Value {
        let drawn = self.row();
        assert_eq!(drawn["state"], "waiting", "the ask doesn't wait: {drawn}");
        let mut yes = drawn["acts"][0]["ask"].clone();
        assert_eq!(
            yes["ask"], "release",
            "the row's first act isn't a yes: {drawn}"
        );
        yes["id"] = json!(7);
        yes
    }

    /// The ask's file.
    fn file(&self) -> PathBuf {
        self.folder
            .join("asks")
            .join(format!("{}.ask.json", self.id))
    }

    /// The text of the ask's answer, or none where none is written.
    fn answered(&self) -> String {
        let answer = self
            .folder
            .join("asks")
            .join(format!("{}.answer.json", self.id));
        std::fs::read_to_string(answer).unwrap_or_default()
    }

    /// Says the ask's row reads as answered: only a waiting ask's row
    /// says its state, as only it can be answered.
    fn waits_no_more(&self) -> Value {
        let row = self.row();
        assert!(
            row["state"].is_null() && row["acts"].as_array().is_some_and(Vec::is_empty),
            "the ask still reads waiting: {row}"
        );
        row
    }

    /// Says the value went nowhere: it wasn't read, and neither the
    /// answer nor the journal holds it; answers what the journal was
    /// told.
    fn read_nothing(&self) -> String {
        assert_eq!(self.read.load(Ordering::SeqCst), 0, "the value was read");
        let answered = self.answered();
        assert!(
            !answered.contains(VALUE),
            "the value reached the answer: {answered}"
        );
        let mut told = String::new();
        let mut line = [0_u8; 4096];
        while let Ok(length) = self.journal.recv(&mut line) {
            told.push_str(&String::from_utf8_lossy(&line[..length]));
        }
        assert!(
            !told.contains(VALUE),
            "the journal was told the value: {told}"
        );
        told
    }
}

/// What a row's drawer says came of its ask, where it says it couldn't.
fn couldnt(row: &Value) -> Option<&str> {
    row["drawer"]["facts"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|fact| fact["said"].as_str())
        .find(|said| said.starts_with("couldn't: "))
}

#[test]
fn a_yes_a_moment_past_an_ask_s_ten_minutes_ends_it_before_any_tidy() {
    let stood = Stood::with_an_ask("clock");
    let yes = stood.yes();
    let said: Value =
        serde_json::from_str(&std::fs::read_to_string(stood.file()).expect("the ask reads"))
            .expect("the ask is JSON");
    let asked = said["asked_ms"].as_i64().expect("the ask says when");
    stood.now.store(asked + WAITS_MS + 1, Ordering::SeqCst);
    while stood.heard.try_recv().is_ok() {}
    let answer = stood.engine.release(&yes);

    assert_eq!(
        answer["error"]["code"], "refused",
        "a yes a moment past ten minutes: {answer}"
    );
    // Joel is told the ask ended unanswered, as it did, and its row says so at once, since
    // the daemon's own wait to tidy runs on a clock that stands still while the lid is shut.
    assert_eq!(
        answer["error"]["said"].as_str(),
        Some(stood.words.fill("ended", &[]).as_str()),
        "the refusal doesn't say the ask ended: {answer}"
    );
    assert!(
        stood.heard.try_recv().is_ok(),
        "the ask's ending wasn't told to the watches"
    );
    stood.waits_no_more();
    stood.read_nothing();
    // The agent that asked reads its answer file, which says the ask ended.
    let answered = stood.answered();
    let answer: Value = serde_json::from_str(&answered).expect("the ask's answer is JSON");
    assert_eq!(
        answer["state"], "ended",
        "the answer doesn't say the ask ended: {answered}"
    );
}

#[test]
fn a_yes_to_an_ask_no_longer_served_ends_it_and_tells_its_asker_why() {
    // What a releaser serves can change while an ask waits, as a place
    // led elsewhere does for the passwords daemon. Said only as gone, the
    // ask waited on, each yes was told the same, and its asker heard
    // nothing until its ten minutes ended (a council, 2026-12-13).
    let stood = Stood::with_an_ask("turned");
    let yes = stood.yes();
    stood.turned.store(true, Ordering::SeqCst);
    while stood.heard.try_recv().is_ok() {}
    let answer = stood.engine.release(&yes);

    // Whoever reads the refusal is told why in the releaser's words, and
    // Joel what came of his yes, never what is a session's to do.
    assert_eq!(
        (
            answer["error"]["code"].as_str(),
            answer["error"]["message"].as_str(),
            answer["error"]["said"].as_str()
        ),
        (Some("refused"), Some(TURNED), Some(WITHHELD)),
        "a yes to an ask its releaser serves no more: {answer}"
    );
    assert!(
        stood.heard.try_recv().is_ok(),
        "the ask's ending wasn't told to the watches"
    );
    let row = stood.waits_no_more();
    assert_eq!(
        couldnt(&row),
        Some(WITHHELD),
        "the row doesn't say what came of the yes: {row}"
    );
    let told = stood.read_nothing();
    assert!(
        told.contains("ASK_OUTCOME=withheld\n"),
        "the journal isn't told a yes found the ask withheld: {told}"
    );
    let answered = stood.answered();
    let written: Value = serde_json::from_str(&answered).expect("the ask's answer is JSON");
    assert_eq!(
        (written["state"].as_str(), written["why"].as_str()),
        (Some("refused"), Some(TURNED)),
        "the asker isn't told its ask was refused, or why: {answered}"
    );
    assert!(
        !stood.file().exists(),
        "the ask's file stands though it's answered"
    );
    // A second yes finds it answered, as any ask answered is.
    let again = stood.engine.release(&yes);
    assert_eq!(
        again["error"]["said"].as_str(),
        Some(stood.words.fill("answered", &[]).as_str()),
        "a second yes to an ask ended at the first: {again}"
    );
}

#[test]
fn a_yes_to_an_ask_whose_file_is_no_ask_any_more_ends_it_saying_so() {
    // A file written over since it was drawn is looked at no more, being
    // known, so the yes is what finds it: the ask ends there, rather
    // than wait out its ten minutes with every yes told it's gone.
    let stood = Stood::with_an_ask("rewritten");
    let yes = stood.yes();
    std::fs::write(stood.file(), "no ask").expect("the ask is written over");
    let answer = stood.engine.release(&yes);

    assert_eq!(
        (
            answer["error"]["code"].as_str(),
            answer["error"]["said"].as_str()
        ),
        (Some("refused"), Some(WITHHELD)),
        "a yes to an ask whose file is no ask any more: {answer}"
    );
    stood.waits_no_more();
    stood.read_nothing();
    let answered = stood.answered();
    let written: Value = serde_json::from_str(&answered).expect("the ask's answer is JSON");
    assert!(
        written["state"] == "refused"
            && written["why"]
                .as_str()
                .is_some_and(|why| why.starts_with("not an ask: ")),
        "the answer doesn't say the file is no ask: {answered}"
    );
}

#[test]
fn a_yes_to_an_ask_whose_file_was_taken_away_answers_nothing() {
    // An asker that takes its ask away wants no answer: the yes is told
    // the ask is gone, and nothing is written where the ask was.
    let stood = Stood::with_an_ask("taken");
    let yes = stood.yes();
    std::fs::remove_file(stood.file()).expect("the ask is taken away");
    let answer = stood.engine.release(&yes);

    assert_eq!(
        answer["error"]["said"].as_str(),
        Some(stood.words.fill("gone", &[]).as_str()),
        "a yes to an ask taken away: {answer}"
    );
    stood.read_nothing();
    assert_eq!(
        stood.answered(),
        "",
        "an answer was written for an ask its asker took away"
    );
}
