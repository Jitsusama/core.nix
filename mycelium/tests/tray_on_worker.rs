//! `mycelium receptors wants`, `mycelium receptors found` and
//! `mycelium sensed`, each run as a process with no node's socket to
//! open and told a worker socket, as a worker's reader and lanes are:
//! what it asks that socket, what it prints, and how it ends.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use serde_json::{Value, json};

mod worker;

use worker::on_worker;

/// How many sayings a worker socket takes on one connection.
const SAYINGS: usize = 8;

/// A worker socket at `dir`'s `worker.sock` that answers each ask with
/// the next of `answers`, [`SAYINGS`] a connection as a node's does,
/// refusing one more and hanging up; and what it was asked, each with
/// which connection asked it, in order.
fn worker_answering(dir: &Path, answers: Vec<Value>) -> (PathBuf, Receiver<(usize, Value)>) {
    let socket = dir.join("worker.sock");
    let listening = UnixListener::bind(&socket).expect("it binds");
    let (asked, asks) = channel();
    std::thread::spawn(move || {
        let mut answers = answers.into_iter();
        for connection in 0.. {
            let (stream, _) = listening.accept().expect("a client comes");
            let mut reading = BufReader::new(&stream);
            for said in 0..=SAYINGS {
                let mut line = String::new();
                if reading.read_line(&mut line).expect("it asks") == 0 {
                    break;
                }
                let full = json!({"Err": "a connection says what was found in at most 8 sayings"});
                let answer = if said == SAYINGS {
                    full
                } else {
                    let ask = serde_json::from_str(&line).expect("an ask is JSON");
                    asked
                        .send((connection, ask))
                        .expect("the test still listens");
                    let Some(answer) = answers.next() else {
                        return;
                    };
                    answer
                };
                (&stream)
                    .write_all(format!("{answer}\n").as_bytes())
                    .expect("it is answered");
            }
        }
    });
    (socket, asks)
}

/// A worker socket at `dir`'s `worker.sock` that takes one connection
/// and says nothing on it for as long as what it returns is kept.
fn worker_silent(dir: &Path) -> (PathBuf, Sender<()>) {
    let socket = dir.join("worker.sock");
    let listening = UnixListener::bind(&socket).expect("it binds");
    let (kept, let_go) = channel::<()>();
    std::thread::spawn(move || {
        let (stream, _) = listening.accept().expect("a client comes");
        // Held open and unanswered until the test lets go of it.
        let _ = let_go.recv();
        drop(stream);
    });
    (socket, kept)
}

/// A worker socket at `dir`'s `worker.sock` that takes one connection
/// and is gone to any after it, answering that one's asks with the
/// next of `answers`.
fn worker_once(dir: &Path, answers: Vec<Value>) -> PathBuf {
    let socket = dir.join("worker.sock");
    let listening = UnixListener::bind(&socket).expect("it binds");
    let gone = socket.clone();
    std::thread::spawn(move || {
        let (stream, _) = listening.accept().expect("a client comes");
        // Gone before the first answer, so no later connection is made.
        drop(listening);
        std::fs::remove_file(gone).expect("its socket is taken away");
        let mut reading = BufReader::new(&stream);
        for answer in answers {
            let mut line = String::new();
            if reading.read_line(&mut line).expect("it asks") == 0 {
                return;
            }
            (&stream)
                .write_all(format!("{answer}\n").as_bytes())
                .expect("it is answered");
        }
    });
    socket
}

/// A worker socket at `dir`'s `worker.sock` that takes one ask, says
/// the start of an answer and no end of it, and hangs up.
fn worker_part_way(dir: &Path) -> PathBuf {
    let socket = dir.join("worker.sock");
    let listening = UnixListener::bind(&socket).expect("it binds");
    std::thread::spawn(move || {
        let (stream, _) = listening.accept().expect("a client comes");
        let mut line = String::new();
        let _ = BufReader::new(&stream).read_line(&mut line);
        let _ = (&stream).write_all(b"{\"Ok\":{\"Wanted\":{\"units\":[");
    });
    socket
}

/// A worker socket at `dir`'s `worker.sock` that takes one connection
/// and hangs up on it at once, reading nothing.
fn worker_gone(dir: &Path) -> PathBuf {
    let socket = dir.join("worker.sock");
    let listening = UnixListener::bind(&socket).expect("it binds");
    std::thread::spawn(move || {
        let _ = listening.accept().expect("a client comes");
    });
    socket
}

/// A node's own socket for the realm `work` where a run in `dir`
/// looks for one, which takes one connection, hands on the line it is
/// asked and hangs up.
fn node_standing(dir: &Path) -> Receiver<String> {
    let folder = dir.join("mycelium");
    std::fs::create_dir_all(&folder).expect("its folder is made");
    let listening = UnixListener::bind(folder.join("work.sock")).expect("it binds");
    let (asked, asks) = channel();
    std::thread::spawn(move || {
        let (stream, _) = listening.accept().expect("a client comes");
        let mut line = String::new();
        let _ = BufReader::new(&stream).read_line(&mut line);
        let _ = asked.send(line);
    });
    asks
}

/// The next thing the stand-in was asked, soon, and by which
/// connection.
fn next(asks: &Receiver<(usize, Value)>) -> (usize, Value) {
    asks.recv_timeout(Duration::from_secs(10))
        .expect("the worker socket is asked")
}

/// A node's answer that `moved` lines moved and `same` held what they
/// held.
fn found(moved: usize, same: usize) -> Value {
    json!({"Ok": {"Found": {
        "moved": moved, "same": same, "unwanted": 0, "refused": 0, "why": [],
    }}})
}

const TERN: &str = "changes/git.example/jsama/tern";

/// What a node not started to open its worker socket to senses says.
const SHUT: &str = "this node wasn't started to take or say what its cells sense through its \
                    worker socket";

/// What a node not started to say the cover through its worker socket
/// says of it.
const COVER_SHUT: &str =
    "this node wasn't started to say what its cells want through its worker socket";

/// What a node from before its worker socket took `ask` says of it.
fn older(ask: &str) -> Value {
    json!({"Err": format!(
        "not an ask of the worker socket: unknown variant `{ask}`, expected one of `Presence`, \
         `Send`"
    )})
}

/// Runs `words` with `input` where they must not ask a worker socket
/// told to them, and sees that none was asked. A worker socket's
/// answers name no realm, so one is asked only by a process told it is
/// held in the realm it asks of; a socket named is the one asked,
/// whatever else is told; and where a node's own socket stands, as on
/// a home machine whose node tells its sessions a worker socket too,
/// that is the one asked, by a line that opens with `opens`, as that
/// socket is asked it.
fn asks_no_worker_socket(words: &[&str], input: &str, opens: &str) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (worker, asks) = worker_answering(dir.path(), vec![json!({"Err": "unasked"})]);
    let told = on_worker(dir.path(), &worker, "home", words, input);
    assert!(!told.status.success(), "{words:?} ended well");
    assert!(told.stdout.is_empty(), "{words:?} printed something");
    let nowhere = dir.path().join("none.sock");
    let named = ["--socket", nowhere.to_str().expect("a path in words")];
    let told = on_worker(
        dir.path(),
        &worker,
        "work",
        &[&named, words].concat(),
        input,
    );
    let why = String::from_utf8_lossy(&told.stderr);
    assert!(!told.status.success(), "{words:?} ended well");
    assert!(why.contains("none.sock"), "{words:?}: {why}");
    let node = node_standing(dir.path());
    let told = on_worker(dir.path(), &worker, "work", words, input);
    let asked = node
        .recv_timeout(Duration::from_secs(10))
        .expect("the node's own socket is asked");
    assert!(asked.starts_with(opens), "{words:?} asked it {asked:?}");
    assert!(!told.status.success(), "{words:?} ended well, unanswered");
    // Every run is over, so this is the first to come only where
    // none came.
    let mut own = UnixStream::connect(&worker).expect("it listens");
    own.write_all(b"{\"Own\":{}}\n").expect("it is asked");
    assert_eq!(
        next(&asks),
        (0, json!({"Own": {}})),
        "{words:?} asked the worker socket"
    );
}

// A worker's reader runs as the worker account, which has no node socket:
// it asks the cover of the worker socket it is told, in one line naming
// nothing, and what it prints is held to the bar a node's own answer
// is.
#[test]
fn a_reader_with_no_node_socket_asks_the_worker_socket_for_the_cover() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let cover = json!({"Ok": {"Wanted": {"units": [
        format!("{TERN}-2/4"),
        "refs/git.example/jsama/tern",
        format!("{TERN}/4"),
        "changes/git.example/jsama/skiff/9",
        format!("{TERN}/4"),
        "changes/git.example/jsama/skiff",
    ]}}});
    let (worker, asks) = worker_answering(dir.path(), vec![cover]);
    let told = on_worker(
        dir.path(),
        &worker,
        "work",
        &["receptors", "wants", "changes"],
        "",
    );
    assert!(
        told.status.success(),
        "{}",
        String::from_utf8_lossy(&told.stderr)
    );
    assert_eq!(
        next(&asks).1,
        json!({"Wanted": {}}),
        "one ask, naming no source: what is answered names no cell"
    );
    assert_eq!(
        String::from_utf8_lossy(&told.stdout),
        "changes/git.example/jsama/skiff\nchanges/git.example/jsama/skiff/9\n\
         changes/git.example/jsama/tern/4\nchanges/git.example/jsama/tern-2/4\n",
        "its source's units alone, each once, a line each, in their order"
    );
    // A node's own socket is greeted before it is asked a list.
    asks_no_worker_socket(&["receptors", "wants", "changes"], "", "{\"ask\":\"hello\"");
}

// A refusal, and an answer that holds no list of units, say nothing of
// what is wanted, and are never read as none wanted.
#[test]
fn a_worker_socket_that_says_no_cover_fails_the_run_and_prints_nothing() {
    let wants = ["receptors", "wants", "changes"];
    let said = |answer: Value| {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (worker, asks) = worker_answering(dir.path(), vec![answer]);
        let told = on_worker(dir.path(), &worker, "work", &wants, "");
        assert_eq!(next(&asks).1, json!({"Wanted": {}}), "it was asked");
        assert!(told.stdout.is_empty(), "something was printed of it");
        let why = String::from_utf8_lossy(&told.stderr).into_owned();
        assert_eq!(told.status.code(), Some(1), "a failed run: {why}");
        why
    };
    let why = said(json!({"Err": COVER_SHUT}));
    assert!(why.contains(COVER_SHUT), "the node's own reason: {why}");
    let why = said(older("Wanted"));
    assert!(
        why.contains("restart it on this build") && why.contains("unknown variant `Wanted`"),
        "what to do, and then the node's own words: {why}"
    );
    for unsound in [
        json!({"Ok": "Present"}),
        json!({"Ok": {"Wanted": {}}}),
        json!({"Ok": {"Wanted": {"units": "none"}}}),
        json!({"Ok": {"Wanted": {"units": [4]}}}),
        json!({"Ok": {"Wanted": {"units": [format!("{TERN}/4"), format!("{TERN} --force")]}}}),
        json!({"Ok": {"Wanted": {"units": ["refs/git.example/../tern"]}}}),
    ] {
        let why = said(unsound.clone());
        assert!(
            why.contains("may need updating"),
            "{unsound} says nothing of what is wanted: {why}"
        );
    }
    // None wanted is said by a list that holds none.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let none = json!({"Ok": {"Wanted": {"units": []}}});
    let (worker, _asks) = worker_answering(dir.path(), vec![none]);
    let told = on_worker(dir.path(), &worker, "work", &wants, "");
    assert!(told.status.success() && told.stdout.is_empty());
}

// A node that takes the ask and hangs up, before it answers or part
// way through, or says nothing, has said nothing of what is wanted:
// each fails the run saying which, and none is told as a node that
// needs updating.
#[test]
fn a_worker_socket_that_hangs_up_or_says_nothing_fails_the_cover_saying_which() {
    let wants = ["receptors", "wants", "changes"];
    let dir = tempfile::tempdir().expect("a temporary folder");
    // With no answer left to give, the stand-in hangs up on the ask.
    let (worker, asks) = worker_answering(dir.path(), Vec::new());
    let told = on_worker(dir.path(), &worker, "work", &wants, "");
    assert_eq!(next(&asks).1, json!({"Wanted": {}}), "it was asked");
    let why = String::from_utf8_lossy(&told.stderr);
    assert_eq!(told.status.code(), Some(1), "a failed run: {why}");
    assert!(told.stdout.is_empty(), "something was printed of it");
    assert!(
        why.contains("hung up before it answered") && !why.contains("updating"),
        "{why}"
    );
    let dir = tempfile::tempdir().expect("a temporary folder");
    let worker = worker_part_way(dir.path());
    let told = on_worker(dir.path(), &worker, "work", &wants, "");
    let why = String::from_utf8_lossy(&told.stderr);
    assert_eq!(told.status.code(), Some(1), "a failed run: {why}");
    assert!(told.stdout.is_empty(), "something was printed of it");
    assert!(
        why.contains("hung up part way through its answer") && !why.contains("updating"),
        "{why}"
    );
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (worker, _kept) = worker_silent(dir.path());
    let told = on_worker(dir.path(), &worker, "work", &wants, "");
    let why = String::from_utf8_lossy(&told.stderr);
    assert_eq!(told.status.code(), Some(1), "a failed run: {why}");
    assert!(told.stdout.is_empty(), "something was printed of it");
    assert!(
        why.contains("didn't answer within") && !why.contains("updating"),
        "{why}"
    );
    // One that hangs up with the ask unread fails it as it is written
    // or as its answer is read, whichever the hang-up beats, or ends
    // the answer before it began where the system says no more of an
    // ask left unread than that.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let worker = worker_gone(dir.path());
    let told = on_worker(dir.path(), &worker, "work", &wants, "");
    let why = String::from_utf8_lossy(&told.stderr);
    assert_eq!(told.status.code(), Some(1), "a failed run: {why}");
    assert!(told.stdout.is_empty(), "something was printed of it");
    assert!(
        (why.contains("wasn't asked or didn't answer") || why.contains("hung up before"))
            && !why.contains("updating"),
        "{why}"
    );
}

// What a worker's reader found goes to the worker socket as it goes to a
// node's own, as many lines at once as a node takes; and no more
// sayings on one connection than that socket takes, so a reading too
// long for one is said over as many as it needs.
#[test]
fn a_reader_says_what_it_found_to_the_worker_socket_over_as_many_connections_as_it_needs() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut answers = vec![found(1024, 0); 2 * SAYINGS];
    answers.push(found(0, 3));
    let (worker, asks) = worker_answering(dir.path(), answers);
    let lines: Vec<String> = (1..=2 * SAYINGS * 1024 + 3)
        .map(|number| {
            json!({"unit": format!("{TERN}/{number}"), "fields": {"draft": "no"}}).to_string()
        })
        .collect();
    let told = on_worker(
        dir.path(),
        &worker,
        "work",
        &["receptors", "found", "changes"],
        &lines.join("\n"),
    );
    let said: Vec<(usize, Option<usize>)> = (0..=2 * SAYINGS)
        .map(|_| {
            let (connection, ask) = next(&asks);
            assert_eq!(ask["Found"]["source"], "changes");
            (connection, ask["Found"]["lines"].as_array().map(Vec::len))
        })
        .collect();
    let mut wanted = vec![(0, Some(1024)); SAYINGS];
    wanted.extend(vec![(1, Some(1024)); SAYINGS]);
    wanted.push((2, Some(3)));
    assert_eq!(
        said, wanted,
        "eight sayings a connection, each next eight on a fresh one"
    );
    assert_eq!(
        String::from_utf8_lossy(&told.stdout),
        format!(
            "moved {}, same 3, unwanted 0, refused 0\n",
            2 * SAYINGS * 1024
        ),
        "what became of them is summed over every saying"
    );
    assert!(
        told.status.success(),
        "{}",
        String::from_utf8_lossy(&told.stderr)
    );
    let opens = "{\"Found\":{\"source\":\"changes\",\"lines\":[{";
    asks_no_worker_socket(&["receptors", "found", "changes"], &lines[0], opens);
}

/// The eight answers a node gives a reading before it is cut on the
/// ninth saying: 8,192 lines taken, two of them refused with a reason.
fn eight_taken() -> Vec<Value> {
    let mut answers = vec![found(1000, 24); SAYINGS - 1];
    answers.push(json!({"Ok": {"Found": {
        "moved": 998, "same": 24, "unwanted": 0, "refused": 2,
        "why": ["a unit names a change by its number"],
    }}}));
    answers
}

/// What a run told the worker socket `worker` in `dir` says as it
/// fails, handed `lines` of which a node took the first 8,192 as
/// [`eight_taken`] answers them: a failed run that prints no sum and
/// says what the node took, its refusals with their reason and apart
/// from a line this command never said for being no JSON.
fn cut_after_eight(dir: &Path, worker: &Path, lines: &[String]) -> String {
    let words = ["receptors", "found", "changes"];
    let told = on_worker(dir, worker, "work", &words, &lines.join("\n"));
    let why = String::from_utf8_lossy(&told.stderr).into_owned();
    assert_eq!(told.status.code(), Some(1), "a failed run: {why}");
    assert!(told.stdout.is_empty(), "a reading cut short prints no sum");
    assert!(
        why.contains("8192 lines")
            && why.contains(
                "moved 7998, same 192, unwanted 0, refused 2: a unit names a change by its \
                 number)"
            )
            && why.contains("no JSON: 1"),
        "what the node took before it, its refusals apart from this command's: {why}"
    );
    why
}

// A reading that is cut short after a node took some of it fails the
// run saying what the node took before that and how much was not:
// those lines are told to cells already, so a caller mustn't read the
// failure as none taken. A saying the node went on, or answered with
// no count, was said and may be taken too, the first as any; one it
// refused, or that no connection was made for, wasn't. The cut falls
// a saying before the reading's last, so what is left is counted too.
#[test]
fn a_reading_cut_short_says_what_the_node_took_before_it() {
    let mut lines: Vec<String> = (1..=(SAYINGS + 1) * 1024 + 3)
        .map(|number| {
            json!({"unit": format!("{TERN}/{number}"), "fields": {"draft": "no"}}).to_string()
        })
        .collect();
    lines.push("no line of JSON".to_owned());
    let cut = |ninth: Option<Value>| {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut answers = eight_taken();
        answers.extend(ninth);
        let (worker, asks) = worker_answering(dir.path(), answers);
        let why = cut_after_eight(dir.path(), &worker, &lines);
        let mut last = 0;
        for _ in 0..=SAYINGS {
            last = next(&asks).0;
        }
        assert_eq!(last, 1, "the ninth is said on a fresh connection");
        why
    };
    let untaken = |why: &str| why.contains("not taken: 1027") && !why.contains("may be taken");
    let maybe = |why: &str| {
        why.contains("the last saying, of 1024, may be taken too") && why.contains("not taken: 3")
    };
    let why = cut(Some(json!({"Err": SHUT})));
    assert!(why.contains(SHUT) && untaken(&why), "one refused: {why}");
    let why = cut(Some(older("Found")));
    assert!(
        why.contains("restart it on this build") && untaken(&why),
        "one a node from before can't read: {why}"
    );
    // With no ninth answer to give, the stand-in hangs up on the ask.
    let why = cut(None);
    assert!(
        why.contains("hung up") && maybe(&why),
        "one it went on: {why}"
    );
    let why = cut(Some(json!({"Ok": {"Sensed": []}})));
    assert!(
        why.contains("answered what was found with") && maybe(&why),
        "one answered with no count: {why}"
    );
    // A node gone before the ninth saying's connection was said none.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let worker = worker_once(dir.path(), eight_taken());
    let why = cut_after_eight(dir.path(), &worker, &lines);
    assert!(
        why.contains("no node answers") && untaken(&why),
        "one no connection was made for: {why}"
    );
    // A node that goes on the first saying may have taken that too.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (worker, asks) = worker_answering(dir.path(), Vec::new());
    let words = ["receptors", "found", "changes"];
    let told = on_worker(dir.path(), &worker, "work", &words, &lines[0]);
    next(&asks);
    let why = String::from_utf8_lossy(&told.stderr);
    assert_eq!(told.status.code(), Some(1), "a failed run: {why}");
    assert!(
        why.contains("hung up")
            && why.contains("the last saying, of 1, may be taken too")
            && why.contains("not taken: 0"),
        "{why}"
    );
}

// A node that refuses what was found fails the run in its own words,
// and one from before its worker socket took a saying is said to need
// starting again, its own words for the ask it doesn't know after.
#[test]
fn a_worker_socket_that_takes_no_saying_fails_the_run_saying_why() {
    let line = json!({"unit": format!("{TERN}/4"), "fields": {"draft": "no"}}).to_string();
    let said = |answer: Value| {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (worker, asks) = worker_answering(dir.path(), vec![answer]);
        let words = ["receptors", "found", "changes"];
        let told = on_worker(dir.path(), &worker, "work", &words, &line);
        next(&asks);
        assert_eq!(told.status.code(), Some(1));
        assert!(told.stdout.is_empty(), "a refusal prints no counts");
        String::from_utf8_lossy(&told.stderr).into_owned()
    };
    let why = said(json!({"Err": SHUT}));
    assert!(why.contains(SHUT), "{why}");
    let why = said(older("Found"));
    assert!(
        why.contains("restart it on this build") && why.contains("unknown variant `Found`"),
        "{why}"
    );
}

// A lane reads what its cell senses through the worker socket, asked
// as a node's own socket is and printed the same; a wait is an ask of
// its own there too.
#[test]
fn a_lane_is_printed_what_its_cell_senses_by_the_worker_socket() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let records = [
        json!({"cell": "7WRKR1", "want": "sense@0", "state": "taken", "seq": 3, "by": "worker"}),
        json!({"cell": "7WRKR1", "want": "sense@1", "state": "ended", "seq": 4, "by": "worker"}),
    ];
    let answers = vec![
        json!({"Ok": {"Sensed": records}}),
        json!({"Ok": {"Sensed": []}}),
    ];
    let (worker, asks) = worker_answering(dir.path(), answers);
    let words = ["sensed", "--cell", "7WRKR1", "--after", "2"];
    let told = on_worker(dir.path(), &worker, "work", &words, "");
    assert_eq!(
        next(&asks).1,
        json!({"Sensed": {"cell": "7WRKR1", "after": 2}})
    );
    assert_eq!(
        String::from_utf8_lossy(&told.stdout),
        format!("{}\n{}\n", records[0], records[1]),
        "a record a line, as the node said each"
    );
    assert!(told.status.success());
    let waits = ["sensed", "--cell", "7WRKR1", "--wait", "30"];
    let told = on_worker(dir.path(), &worker, "work", &waits, "");
    assert_eq!(
        next(&asks).1,
        json!({"SensedWithin": {"cell": "7WRKR1", "after": 0, "within": 30}})
    );
    assert!(told.status.success() && told.stdout.is_empty());
    asks_no_worker_socket(&words, "", "{\"Sensed\":{\"cell\":\"7WRKR1\",\"after\":2}}");
}

// A lane that isn't the cell ends 77, as on a node's own socket; a
// node that opens its worker socket to no senses, or is from before it
// could, ends 69, so a caller tells either from a run that failed.
#[test]
fn a_lane_refused_ends_77_and_a_node_that_says_no_senses_there_ends_69() {
    let words = ["sensed", "--cell", "7WRKR1"];
    let ended = |answer: Value| {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (worker, asks) = worker_answering(dir.path(), vec![answer]);
        let told = on_worker(dir.path(), &worker, "work", &words, "");
        next(&asks);
        assert!(told.stdout.is_empty(), "nothing is printed of it");
        let why = String::from_utf8_lossy(&told.stderr).into_owned();
        (told.status.code(), why)
    };
    let unheld = "the hold that asks runs no cell that senses by that address";
    let (code, why) = ended(json!({"Ok": {"Unheld": unheld}}));
    assert_eq!(code, Some(77), "{why}");
    assert!(why.contains(unheld), "{why}");
    let (code, why) = ended(json!({"Err": SHUT}));
    assert_eq!(code, Some(69), "{why}");
    assert!(why.contains(SHUT), "{why}");
    let (code, why) = ended(older("Sensed"));
    assert_eq!(code, Some(69), "{why}");
    assert!(
        why.contains("a session starts no node") && why.contains("unknown variant `Sensed`"),
        "{why}"
    );
}
