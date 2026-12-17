//! What a program reads of `mycelium share QUEST`. The harness runs
//! it for a session (`lib/internal/quest/share-asked.ts` there) and
//! reads: the exit code, where 0 is a share; on 0, the first line of
//! its output that parses with a string at `Ok.Shared.said`, and
//! whether that string holds ` is shared here`; and on any other
//! code, whether what it said holds `was started before it took a
//! seat's share of a quest` or `isn't on this machine:`.
//!
//! Each piece but the path is held here by its letters, as the code
//! says it. The path is typed here, since the node's answer is a
//! type of its own that no test program can name: it is held to a
//! node's own answer by `src/node/tests/shares_quest.rs` and its
//! folder. Whoever changes a piece tells the keeper of that reader
//! first: these are the words programs already out read. That
//! reader tells a share from none by them, and no more of one.
//!
//! The two failure pieces are said where a node is from before a
//! session's share, and where a share asks no worker socket, as a
//! program from before it does. They don't prove either: a refusal
//! that says its asker's own word back can hold the same letters.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use mycelium::share::exchange::SessionShared;
use serde_json::{Value, json};

mod worker;

use worker::on_worker;

/// A quest a session made on its worker machine.
const QUEST: &str = "QEST-20261212-READ01";

/// The first lines asked of a stand-in node.
type Asked = Arc<Mutex<Vec<String>>>;

/// A worker socket in `dir` whose node answers the first line of
/// each connection with the one line `answer`, and those first
/// lines as they come. A connection that asks nothing, or hangs up,
/// is let go unanswered, and none waits on another.
fn answering(dir: &Path, answer: &Value) -> (PathBuf, Asked) {
    let (path, line) = (dir.join("worker.sock"), answer.to_string());
    let listener = UnixListener::bind(&path).expect("a worker socket");
    let asked = Asked::default();
    let heard = Arc::clone(&asked);
    std::thread::spawn(move || {
        for mut asking in listener.incoming().map_while(Result::ok) {
            let (line, heard) = (line.clone(), Arc::clone(&heard));
            std::thread::spawn(move || {
                let _ = asking.set_read_timeout(Some(Duration::from_secs(30)));
                let mut first = String::new();
                let read = BufReader::new(&asking).read_line(&mut first);
                if read.is_ok_and(|read| read > 0) {
                    let first = first.trim_end().to_owned();
                    heard.lock().expect("what was asked").push(first);
                    let _ = writeln!(asking, "{line}");
                }
            });
        }
    });
    (path, asked)
}

/// A session's `mycelium share` of [`QUEST`], asked of a node that
/// answers `answer`; the share is all it asks of that node.
fn shared_by(answer: &Value) -> Output {
    let dir = tempfile::tempdir().expect("a folder");
    let (socket, asked) = answering(dir.path(), answer);
    let ran = on_worker(dir.path(), &socket, "work", &["share", QUEST], "");
    let asked = asked.lock().expect("what was asked").clone();
    let share = json!({"ShareOwn": {"quest": QUEST}}).to_string();
    assert_eq!(asked, [share], "the share, asked once and alone: {ran:?}");
    ran
}

/// The first line of `ran`'s output that parses with a string at
/// `Ok.Shared.said`, and that string, as the harness takes them.
fn line_of(ran: &Output) -> Option<(Value, String)> {
    let printed = String::from_utf8_lossy(&ran.stdout);
    printed.lines().find_map(|line| {
        let line: Value = serde_json::from_str(line).ok()?;
        let said = line["Ok"]["Shared"]["said"].as_str()?.to_owned();
        Some((line, said))
    })
}

/// Which of the states a share stands in `stood` is, counted from
/// none. No arm takes whatever is left: a state the code gains
/// doesn't build here until its sentence is held below.
fn state_of(stood: &SessionShared) -> usize {
    match stood {
        SessionShared::Now(_) => 0,
        SessionShared::Already { above: false, .. } => 1,
        SessionShared::Already { above: true, .. } => 2,
    }
}

/// All `ran` said, what it wrote of its failing and its output.
fn all_of(ran: &Output) -> String {
    let failing = String::from_utf8_lossy(&ran.stderr);
    format!("{failing}{}", String::from_utf8_lossy(&ran.stdout))
}

// Each sentence a node says of a share it made or found made, as the
// code words it, comes out of the command with the letters the
// harness looks for. A node from before the word `how` answers the
// sentence alone, as here.
#[test]
fn each_sentence_of_a_share_its_node_made_ends_0_holding_the_letters_read() {
    let stands = [
        SessionShared::Now("its scratch's handover".to_owned()),
        SessionShared::Already {
            above: false,
            held: Some(2),
        },
        SessionShared::Already {
            above: true,
            held: None,
        },
    ];
    let states: Vec<usize> = stands.iter().map(state_of).collect();
    assert_eq!(states, [0, 1, 2], "each state the code has, once");
    for stood in stands {
        let sentence = stood.said(QUEST, "kestrel");
        let node = json!({"Ok": {"Shared": {"quest": QUEST, "said": sentence}}});
        let ran = shared_by(&node);
        assert_eq!(ran.status.code(), Some(0), "a share ends 0: {ran:?}");
        let (line, said) = line_of(&ran).expect("a line with a string at Ok.Shared.said");
        assert_eq!(line, node, "every field the node said");
        assert!(
            said.contains(" is shared here"),
            "the sentence holds ` is shared here`: {said}"
        );
    }
}

// The command reads no word beside the sentence: it prints every
// field the node said, so a reader of the word meets it through a
// command from before it, and a word the command doesn't know too.
#[test]
fn a_word_beside_the_sentence_is_printed_with_it() {
    for how in ["now", "already", "above", "a word no build says yet"] {
        let said = format!("{QUEST} is shared here already, so nothing changes");
        let node = json!({"Ok": {"Shared": {"quest": QUEST, "said": said, "how": how}}});
        let ran = shared_by(&node);
        assert_eq!(ran.status.code(), Some(0), "a share ends 0: {ran:?}");
        let line = line_of(&ran).map(|(line, _)| line);
        assert_eq!(line, Some(node), "every field the node said, its word too");
    }
}

#[test]
fn a_share_asked_of_a_node_from_before_it_took_one_fails_saying_so() {
    let older = json!({"Err": "not an ask of the worker socket: unknown variant `ShareOwn`"});
    let ran = shared_by(&older);
    let said = all_of(&ran);
    assert_ne!(ran.status.code(), Some(0), "nothing is shared: {ran:?}");
    assert!(
        said.contains("was started before it took a seat's share of a hypha"),
        "it says so in the letters its reader knows: {said}"
    );
    assert_eq!(line_of(&ran), None, "and no line reads as a share");
}

// A share that asks no worker socket, the road a program from before
// a session's share takes whatever it is told, looks for the quest's
// record under its own account's folders.
#[test]
fn a_share_of_a_quest_that_isnt_here_fails_saying_so() {
    let home = tempfile::tempdir().expect("a home");
    let under = |folder: &str| home.path().join(folder);
    let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "share", QUEST, "--machine", "kestrel"])
        .env("HOME", home.path())
        .env("XDG_RUNTIME_DIR", under("r"))
        .env("XDG_STATE_HOME", under("s"))
        .env("XDG_DATA_HOME", under("d"))
        .env("XDG_CACHE_HOME", under("k"))
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("MYCELIUM_REALM")
        .env_remove("AGENTS_RUNTIME_DIR")
        .stdin(Stdio::null())
        .output()
        .expect("mycelium runs");
    let said = all_of(&ran);
    assert_ne!(ran.status.code(), Some(0), "nothing is shared: {ran:?}");
    assert!(
        said.contains(&format!("{QUEST} isn't on this machine:")),
        "it says so in the letters its reader knows: {said}"
    );
    assert_eq!(line_of(&ran), None, "and no line reads as a share");
}
