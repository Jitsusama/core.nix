//! The engine on a clock the test sets, with a stand-in releaser, so a
//! yes can land in a moment the daemon leaves no test to reach: between
//! an ask's ten minutes and the tidy that would mark it ended, once what
//! the releaser serves has changed under an ask already drawn, at a
//! locked screen, and while another ask is put under the id of the one
//! the yes is for (swapped/mod.rs); and so the lines it says to the
//! journal can be read as it says them (journal/mod.rs), and what
//! becomes of one the journal didn't take (aside/mod.rs, its pipes
//! filled and read by pipes/mod.rs). How one of
//! an ask's fields is written on such a line is held here too, by
//! cases that use no engine and no clock (fields/mod.rs): the cases
//! that read whole lines work what they expect from the same. Long
//! because the stand-in releaser, the engine stood on it and each
//! helper the modules of cases share are here, beside the cases of
//! the clock.

mod aside;
mod fields;
mod journal;
mod piped;
mod pipes;
mod swapped;
mod unread;
mod woken;

use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixDatagram;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use secret_asks::ask::{Ask, WAITS_MS};
use secret_asks::engine::{self, Engine, Releaser, Secret, Setting, Unread};
use secret_asks::row::STAYS_MS;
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

/// Why the stand-in releaser makes no command once it's unmade, in
/// words written for the session, with a line break and a mark in
/// them as a why that names a path an asker chose could hold.
const UNMADE: &str =
    "its place was led elsewhere\n<0>as its command was made; tell your orchestrator";
/// What the stand-in releaser says of a value it's set not to read,
/// to the session and to the person: words no line for the journal
/// may hold, as a manager's own would be.
const MANAGERS: &str = "the manager said: a word of its own";

/// The fault of the machine's own a value goes unread for, or none
/// where it's an everyday end.
type Fault = Option<&'static str>;
/// What his row says of a yes whose command couldn't be made or run.
const UNRUN: &str =
    "couldn't: its command couldn't be run, so nothing was released; the session is told why";

/// What a test has happen once while a yes reads its ask, before the
/// asks are held.
type Meanwhile = Arc<Mutex<Option<Box<dyn FnOnce() + Send>>>>;

/// Has what is set to happen `meanwhile` happen, once.
fn happens(meanwhile: &Meanwhile) {
    let meanwhile = meanwhile
        .lock()
        .expect("what happens meanwhile is held by a thread that failed")
        .take();
    if let Some(meanwhile) = meanwhile {
        meanwhile();
    }
}

/// A releaser that serves every ask until it's turned, and counts each
/// value it reads.
struct Counting {
    read: Arc<AtomicUsize>,
    turned: Arc<AtomicBool>,
    locked: Arc<AtomicBool>,
    unmade: Arc<AtomicBool>,
    /// Set, it reads no value, for the fault it holds.
    unread: Arc<Mutex<Option<Fault>>>,
    meanwhile: Meanwhile,
}

impl Releaser for Counting {
    fn refused(&self, _: &Ask) -> Option<String> {
        // A yes asks this of the ask it read, with the asks not yet
        // held, so what is set to happen meanwhile happens here, once.
        happens(&self.meanwhile);
        self.turned
            .load(Ordering::SeqCst)
            .then(|| TURNED.to_owned())
    }

    fn locked(&self) -> bool {
        self.locked.load(Ordering::SeqCst)
    }

    fn read_value(&self, _: &Ask) -> Result<Secret, Unread> {
        self.read.fetch_add(1, Ordering::SeqCst);
        let unread = *self
            .unread
            .lock()
            .expect("how a value goes unread is held by a thread that failed");
        match unread {
            Some(fault) => Err(Unread {
                session: MANAGERS.to_owned(),
                person: MANAGERS.to_owned(),
                fault,
            }),
            None => Ok(Secret::new(VALUE.to_owned())),
        }
    }

    fn command(&self, _: &Ask, value: &Secret) -> Result<Command, String> {
        if self.unmade.load(Ordering::SeqCst) {
            return Err(UNMADE.to_owned());
        }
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
    /// How far each reading of the time moves it on: nothing, unless
    /// a case has the clock run while the engine works.
    ticks: Arc<AtomicI64>,
    /// Each telling of the watches.
    heard: mpsc::Receiver<()>,
    journal: UnixDatagram,
    words: Words,
    /// How many values the releaser read.
    read: Arc<AtomicUsize>,
    /// Whether the releaser serves no ask any more.
    turned: Arc<AtomicBool>,
    /// Whether the releaser says the screen is locked.
    locked: Arc<AtomicBool>,
    /// Whether the releaser makes no command any more.
    unmade: Arc<AtomicBool>,
    /// Set, the releaser reads no value, for the fault it holds.
    unread: Arc<Mutex<Option<Fault>>>,
    /// Each line the engine said to the journal, as it said it.
    told: Arc<Mutex<Vec<String>>>,
    /// What happens once while the next yes reads its ask.
    meanwhile: Meanwhile,
    /// What happens once as the next yes has read its ask, with the
    /// asks not yet held, whatever its ask read as.
    once_read: Meanwhile,
    /// What happens once as the next look has listed the asks'
    /// folder, before it tries what is owed.
    once_listed: Meanwhile,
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
        let locked = Arc::new(AtomicBool::new(false));
        let unmade = Arc::new(AtomicBool::new(false));
        let unread = Arc::new(Mutex::new(None));
        let told = Arc::new(Mutex::new(Vec::new()));
        let says = Arc::clone(&told);
        let meanwhile: Meanwhile = Arc::new(Mutex::new(None));
        let once_read: Meanwhile = Arc::new(Mutex::new(None));
        let now = Arc::new(AtomicI64::new(engine::now_ms()));
        let (changed, heard) = mpsc::channel();
        let clock = Arc::clone(&now);
        let read_then = Arc::clone(&once_read);
        let once_listed: Meanwhile = Arc::new(Mutex::new(None));
        let listed_then = Arc::clone(&once_listed);
        let ticks = Arc::new(AtomicI64::new(0));
        let ticking = Arc::clone(&ticks);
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
                    locked: Arc::clone(&locked),
                    unmade: Arc::clone(&unmade),
                    unread: Arc::clone(&unread),
                    meanwhile: Arc::clone(&meanwhile),
                }),
                changed,
            )
            .with_teller(move |line: &str| {
                says.lock()
                    .expect("the lines told are held by a thread that failed")
                    .push(line.to_owned());
            })
            .with_clock(move || clock.fetch_add(ticking.load(Ordering::SeqCst), Ordering::SeqCst))
            .with_once_read(move || happens(&read_then))
            .with_once_listed(move || happens(&listed_then)),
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
            ticks,
            heard,
            journal,
            words: Words::from_vocabulary(&text).expect("the vocabulary is JSON"),
            read,
            turned,
            locked,
            unmade,
            unread,
            told,
            meanwhile,
            once_read,
            once_listed,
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
        yes["shown"] = json!(812);
        yes
    }

    /// The ask's file.
    fn file(&self) -> PathBuf {
        self.folder
            .join("asks")
            .join(format!("{}.ask.json", self.id))
    }

    /// Gives the ask's file `mode`.
    fn takes_mode(&self, mode: u32) {
        std::fs::set_permissions(self.file(), std::fs::Permissions::from_mode(mode))
            .expect("the ask's file takes its mode");
    }

    /// Shuts the ask's file to every account a mode binds, and
    /// answers the system's words for why it then can't be opened.
    /// Whoever may read every file reads this one too, and a yes
    /// would then run the ask under words about something else, so
    /// the case fails here for such an account, and where the
    /// folder's filesystem holds no modes: passed over, it proved
    /// nothing of an engine the machine's own daemon is built from.
    fn shut(&self) -> String {
        self.takes_mode(0o000);
        std::fs::File::open(self.file())
            .expect_err(
                "a file of mode 000 opens here, so this case proves nothing: run it as an \
                 account that may not read every file, with its temporary folder on a \
                 filesystem that holds modes",
            )
            .to_string()
    }

    /// Each line the journal was told that holds `words`.
    fn told_holding(&self, words: &str) -> Vec<String> {
        self.told
            .lock()
            .expect("the lines told are held by a thread that failed")
            .iter()
            .filter(|line| line.contains(words))
            .cloned()
            .collect()
    }

    /// Each line the journal was told of the ask's file, whatever
    /// its words: held to the words the engine has today, a case
    /// that expects none passed a line reworded (a council,
    /// 2026-12-13).
    fn told_of_file(&self) -> Vec<String> {
        self.told_holding(&format!("{}'s file ", self.id))
    }

    /// Has `then` happen once, as the next look has listed the asks'
    /// folder.
    fn once_listed(&self, then: impl FnOnce() + Send + 'static) {
        *self
            .once_listed
            .lock()
            .expect("what happens once the folder is listed is held by a thread that failed") =
            Some(Box::new(then));
    }

    /// Has `then` happen once, as the next yes has read its ask.
    fn once_read(&self, then: impl FnOnce() + Send + 'static) {
        *self
            .once_read
            .lock()
            .expect("what happens once the ask is read is held by a thread that failed") =
            Some(Box::new(then));
    }

    /// The ask's answer's file.
    fn answer(&self) -> PathBuf {
        self.folder
            .join("asks")
            .join(format!("{}.answer.json", self.id))
    }

    /// The ask's answer once one is written. The watches are told at
    /// each change, the answer's among them; a minute bounds each
    /// telling only so that an engine that writes no answer fails here
    /// rather than never ends.
    fn released(&self) -> Value {
        loop {
            let answered = self.answered();
            if !answered.is_empty() {
                return serde_json::from_str(&answered).expect("the ask's answer is JSON");
            }
            self.heard
                .recv_timeout(Duration::from_secs(60))
                .expect("the watches were told of no change with no answer written");
        }
    }

    /// The text of the ask's answer, or none where none is written.
    fn answered(&self) -> String {
        std::fs::read_to_string(self.answer()).unwrap_or_default()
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
        told.contains("ASK_OUTCOME=withheld\n") && told.contains("ASK_SHOWN_MS=812\n"),
        "the journal isn't told a yes found the ask withheld, or how long its line was \
         shown: {told}"
    );
    // Answered as failed, as a yes whose command couldn't be made is:
    // an asker reads refused, where it isn't his own no, as refused
    // before a line reached him, and tells its session he saw nothing
    // (a council, 2026-12-13).
    let answered = stood.answered();
    let written: Value = serde_json::from_str(&answered).expect("the ask's answer is JSON");
    assert_eq!(
        (written["state"].as_str(), written["why"].as_str()),
        (Some("failed"), Some(TURNED)),
        "the asker isn't told its ask failed after his yes, or why: {answered}"
    );
    assert!(
        !stood.file().exists(),
        "the ask's file stands though it's answered"
    );
    // A second yes finds it answered, as any ask answered is, and so
    // does a no, which writes nothing over what its asker was told.
    let again = stood.engine.release(&yes);
    assert_eq!(
        again["error"]["said"].as_str(),
        Some(stood.words.fill("answered", &[]).as_str()),
        "a second yes to an ask ended at the first: {again}"
    );
    let no = stood.engine.refuse(&yes);
    assert_eq!(
        (
            no["error"]["said"].as_str(),
            std::fs::read_to_string(stood.answer()).ok()
        ),
        (
            Some(stood.words.fill("answered", &[]).as_str()),
            Some(answered)
        ),
        "a no to an ask ended at its yes, and the answer its asker reads after: {no}"
    );
}

#[test]
fn a_yes_to_an_ask_whose_file_is_no_ask_any_more_ends_it_saying_so() {
    // A file written over since it was drawn is looked at no more, being
    // known, so the yes is what finds it: the ask ends there, rather
    // than wait out its ten minutes with every yes told it's gone. What
    // was written there reached no line of his, so its asker is told it
    // was refused, unseen, as a file that is no ask is when first
    // looked at: told it failed, it read that he had said yes to it (a
    // council, 2026-12-13).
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
        "the answer doesn't say a file that is no ask was refused, unseen: {answered}"
    );
}

#[test]
fn a_yes_at_a_locked_screen_past_an_asks_ten_minutes_ends_it_all_the_same() {
    // The clock ends an ask before the lock is asked of: an ask past
    // its ten minutes has ended whoever presses, and left waiting at a
    // locked screen its asker heard nothing until a tidy, on a clock
    // that stands still while the lid is shut. The locked-screen case
    // says that order, and none held it (a council, 2026-12-13).
    let stood = Stood::with_an_ask("locked-late");
    let yes = stood.yes();
    let late = stood.now.load(Ordering::SeqCst) + WAITS_MS + 1;
    stood.now.store(late, Ordering::SeqCst);
    stood.locked.store(true, Ordering::SeqCst);
    let answer = stood.engine.release(&yes);
    assert_eq!(
        answer["error"]["said"].as_str(),
        Some(stood.words.fill("ended", &[]).as_str()),
        "a yes at a locked screen past the ask's ten minutes: {answer}"
    );
    stood.waits_no_more();
    let answered = stood.answered();
    let written: Value = serde_json::from_str(&answered).expect("the ask's answer is JSON");
    assert_eq!(
        written["state"], "ended",
        "the asker isn't told its ask ended, the screen locked: {answered}"
    );
}

#[test]
fn a_row_a_yes_ended_stays_said_from_that_yes_not_from_its_drawing() {
    // What came of a yes stays on its row five minutes, for Joel to
    // read. Counted from when the ask was drawn, a yes later in its ten
    // minutes than those five had the row go at the next tidy, unread;
    // no case held the count's start (a hand fault, 2026-12-13).
    let stood = Stood::with_an_ask("stays");
    let yes = stood.yes();
    let at = stood.now.load(Ordering::SeqCst) + STAYS_MS + 1;
    stood.now.store(at, Ordering::SeqCst);
    stood.turned.store(true, Ordering::SeqCst);
    let answer = stood.engine.release(&yes);
    assert_eq!(
        answer["error"]["said"].as_str(),
        Some(WITHHELD),
        "a yes to an ask its releaser serves no more, five minutes after it was drawn: {answer}"
    );

    stood.now.store(at + STAYS_MS - 1, Ordering::SeqCst);
    assert_eq!(
        stood.engine.tidy(),
        Some(at + STAYS_MS),
        "when the row is next to be looked at, a moment short of five minutes from the yes"
    );
    let row = stood.waits_no_more();
    assert_eq!(
        couldnt(&row),
        Some(WITHHELD),
        "a moment short of five minutes from the yes, the row doesn't say what came of it: {row}"
    );
    stood.now.store(at + STAYS_MS, Ordering::SeqCst);
    stood.engine.tidy();
    let (rows, _) = stood.engine.rows();
    assert!(
        rows.iter()
            .all(|row| row["thing"] != format!("ask:{}", stood.id)),
        "five minutes from the yes, the row still stands: {rows:?}"
    );
}

#[test]
fn a_yes_whose_mark_cant_be_left_says_it_failed_and_the_ask_waits_on() {
    // The mark beside an ask is what a daemon started anew knows a
    // release by, so none is begun without it. That is the daemon's
    // fault and no refusal of the ask, and no case held which of the
    // two the yes is told (a hand fault, 2026-12-13).
    let stood = Stood::with_an_ask("unmarked");
    let yes = stood.yes();
    // A folder where the mark would be written is one thing that
    // keeps it from being left.
    let mark = stood
        .folder
        .join("asks")
        .join(format!("{}.releasing", stood.id));
    std::fs::create_dir(mark).expect("a folder stands where the mark would");
    let answer = stood.engine.release(&yes);

    let why = "its mark can't be left";
    assert_eq!(
        (
            answer["error"]["code"].as_str(),
            answer["error"]["message"].as_str(),
            answer["error"]["said"].as_str()
        ),
        (
            Some("failed"),
            Some(why),
            Some(stood.words.fill("failed", &[("why", why)]).as_str())
        ),
        "a yes whose mark can't be left: {answer}"
    );
    let row = stood.row();
    assert_eq!(
        row["state"], "waiting",
        "the ask doesn't wait on for a yes that can be marked: {row}"
    );
    stood.read_nothing();
    assert_eq!(
        stood.answered(),
        "",
        "an answer was written for an ask that still waits"
    );
}

#[test]
fn a_yes_at_a_locked_screen_ends_no_ask_still_in_its_ten_minutes() {
    // No yes is taken at a locked screen: one that ended an ask there
    // wrote its asker an answer on a key nobody at the desk pressed.
    // Only the order release asks in holds that, and no case held the
    // order (a council, 2026-12-13). An ask past its ten minutes is
    // another matter: the clock ends it before the lock is asked.
    let stood = Stood::with_an_ask("locked");
    let yes = stood.yes();
    stood.turned.store(true, Ordering::SeqCst);
    stood.locked.store(true, Ordering::SeqCst);
    let answer = stood.engine.release(&yes);
    assert_eq!(
        answer["error"]["said"].as_str(),
        Some(stood.words.fill("locked", &[]).as_str()),
        "a yes at a locked screen to an ask its releaser serves no more: {answer}"
    );
    let row = stood.row();
    assert_eq!(
        row["state"], "waiting",
        "the ask doesn't wait on past a yes at a locked screen: {row}"
    );
    let told = stood.read_nothing();
    assert!(
        told.contains("ASK_OUTCOME=locked\n") && !told.contains("ASK_OUTCOME=withheld\n"),
        "the journal isn't told the yes met a locked screen and no more: {told}"
    );
    assert_eq!(
        stood.answered(),
        "",
        "an answer was written at a locked screen"
    );

    // Unlocked, the same yes finds the ask may no longer be served.
    stood.locked.store(false, Ordering::SeqCst);
    let answer = stood.engine.release(&yes);
    assert_eq!(
        answer["error"]["said"].as_str(),
        Some(WITHHELD),
        "the same yes once the screen is unlocked: {answer}"
    );
}

#[test]
fn a_yes_whose_command_cant_be_made_says_fixed_words_on_his_row() {
    // Why a command couldn't be made is written for the session, and
    // ends on what a session does; his row says what came of his yes
    // in the engine's own words. Held until now only through the
    // passwords daemon (a council, 2026-12-13).
    let stood = Stood::with_an_ask("unmade");
    let yes = stood.yes();
    stood.unmade.store(true, Ordering::SeqCst);
    let answer = stood.engine.release(&yes);
    assert!(answer["error"].is_null(), "the yes was refused: {answer}");
    // The watches are told at each change, the last once the row says
    // what came of the yes. A minute bounds each telling only so that
    // an engine that tells none fails here rather than never ends.
    let row = loop {
        let row = stood.row();
        if !row["side"].to_string().contains("releasing") {
            break row;
        }
        stood
            .heard
            .recv_timeout(Duration::from_secs(60))
            .expect("the watches were told of no change with the ask still being released");
    };
    assert_eq!(
        couldnt(&row),
        Some(UNRUN),
        "his row doesn't say what came of a yes whose command couldn't be made: {row}"
    );
    let answered = stood.answered();
    let written: Value = serde_json::from_str(&answered).expect("the ask's answer is JSON");
    assert_eq!(
        (written["state"].as_str(), written["why"].as_str()),
        (Some("failed"), Some(UNMADE)),
        "the asker isn't told its command couldn't be made, or why: {answered}"
    );
    assert!(
        !answered.contains(VALUE),
        "the value reached the answer: {answered}"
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

#[test]
fn a_yes_naming_no_ask_held_has_nothing_read_or_asked_for_it() {
    // A yes's key is whatever its sender says. One naming a file of
    // the folder the engine holds no ask of is refused before that
    // file is read or its releaser asked, so a key reaches nothing of
    // an ask never drawn (a council, 2026-12-13).
    let stood = Stood::with_an_ask("unheld");
    let unheld = "b".repeat(32);
    let first = std::fs::read_to_string(stood.file()).expect("the ask reads");
    let mut ask: Value = serde_json::from_str(&first).expect("the ask is JSON");
    ask["id"] = json!(unheld);
    let file = stood.folder.join("asks").join(format!("{unheld}.ask.json"));
    std::fs::write(file, ask.to_string()).expect("another ask is written");
    let asked = Arc::new(AtomicBool::new(false));
    let was = Arc::clone(&asked);
    *stood
        .meanwhile
        .lock()
        .expect("what happens meanwhile is held by a thread that failed") =
        Some(Box::new(move || was.store(true, Ordering::SeqCst)));
    // The releaser is asked only of a file that reads as an ask, so
    // what follows any reading says whether one was made.
    let opened = Arc::new(AtomicBool::new(false));
    let had = Arc::clone(&opened);
    stood.once_read(move || had.store(true, Ordering::SeqCst));
    let mut yes = stood.yes();
    yes["key"] = json!(format!("ask:{unheld}"));
    let answer = stood.engine.release(&yes);

    assert_eq!(
        answer["error"]["said"].as_str(),
        Some(stood.words.fill("gone", &[]).as_str()),
        "a yes naming an ask the engine doesn't hold: {answer}"
    );
    assert!(
        !asked.load(Ordering::SeqCst),
        "the releaser was asked of an ask the engine never held"
    );
    assert!(
        !opened.load(Ordering::SeqCst),
        "a file was read for a yes naming an ask the engine never held"
    );
}
