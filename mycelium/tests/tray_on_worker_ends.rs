//! `mycelium receptors wants`, `mycelium receptors found` and
//! `mycelium sensed` run as a worker's process whose node goes, says
//! nothing, says more than it may or refuses unread: how each ends,
//! what it says was taken, and that none waits without end.

use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::os::unix::fs::DirBuilderExt as _;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

mod process;
mod worker;

use worker::on_worker;

/// What a connection to a stand-in is served.
type Served = Box<dyn FnOnce(UnixStream) + Send>;

/// How long a stand-in keeps a connection it says nothing on, past
/// every wait a command here has: a command that waits without end is
/// hung up on then, so its test fails rather than never ending.
const KEPT: Duration = Duration::from_secs(25);

const FOUND: [&str; 3] = ["receptors", "found", "changes"];

const TERN: &str = "changes/git.example/jsama/tern";

/// A worker socket at `dir`'s `worker.sock` that serves each
/// connection made to it the next of `connections`, and none after.
fn worker_serving(dir: &Path, connections: Vec<Served>) -> PathBuf {
    let socket = dir.join("worker.sock");
    let listening = UnixListener::bind(&socket).expect("it binds");
    std::thread::spawn(move || {
        for serve in connections {
            let (stream, _) = listening.accept().expect("a client comes");
            serve(stream);
        }
    });
    socket
}

/// The line `stream` is asked, read whole.
fn asked(stream: &UnixStream) -> Value {
    let mut line = String::new();
    BufReader::new(stream)
        .read_line(&mut line)
        .expect("it is asked");
    serde_json::from_str(&line).expect("an ask is JSON")
}

/// Keeps `stream` open and unanswered until its client hangs up, or
/// for [`KEPT`] where it never does.
fn kept(stream: &UnixStream) {
    stream
        .set_read_timeout(Some(KEPT))
        .expect("its wait is bounded");
    let mut rest = Vec::new();
    let _ = (&*stream).read_to_end(&mut rest);
}

/// Says a byte at a time to `stream` and never ends its line, until
/// its client hangs up, or for [`KEPT`] where it never does.
fn dripped(stream: &UnixStream) {
    stream
        .set_read_timeout(Some(Duration::from_millis(200)))
        .expect("its wait is bounded");
    let began = Instant::now();
    let mut heard = [0; 64];
    while began.elapsed() < KEPT {
        if (&*stream).write_all(b"a").is_err() {
            return;
        }
        // The wait between two bytes is a wait for the client to go.
        if matches!((&*stream).read(&mut heard), Ok(0)) {
            return;
        }
    }
}

/// `count` lines a reader found, each a kibibyte and more, so a saying
/// of a thousand is past what a socket holds unread.
fn lines(count: usize) -> String {
    let pad = "a".repeat(1024);
    let lines: Vec<String> = (1..=count)
        .map(|number| {
            json!({"unit": format!("{TERN}/{number}"), "fields": {"draft": "no"}, "pad": pad})
                .to_string()
        })
        .collect();
    lines.join("\n")
}

/// How a run told the worker socket `worker` in `dir` failed: its
/// words, of a failed run that printed nothing.
fn failed(dir: &Path, worker: &Path, words: &[&str], input: &str) -> String {
    let told = on_worker(dir, worker, "work", words, input);
    let why = String::from_utf8_lossy(&told.stderr).into_owned();
    assert_eq!(told.status.code(), Some(1), "a failed run: {why}");
    assert!(told.stdout.is_empty(), "something was printed of it");
    why
}

// A node that refuses a saying before it has read it whole, and hangs
// up, breaks the saying off: its refusal is still there to read, and
// is what the run says, as of a saying it took nothing of.
#[test]
fn a_refusal_left_behind_a_saying_that_broke_off_is_the_one_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let refusing: Served = Box::new(|stream| {
        (&stream)
            .write_all(b"{\"Err\":\"a saying is no longer than a node reads\"}\n")
            .expect("it refuses");
    });
    let worker = worker_serving(dir.path(), vec![refusing]);
    let why = failed(dir.path(), &worker, &FOUND, &lines(1024));
    assert!(
        why.contains("a saying is no longer than a node reads"),
        "the node's own reason: {why}"
    );
    assert!(!why.contains("may be taken"), "it took none of it: {why}");
}

// A saying the node hung up on before reading it whole reached it as
// no line, so it took nothing of it: the run says so, where a saying
// that went whole and got no answer may be taken.
#[test]
fn a_saying_the_node_never_read_whole_is_told_as_not_taken() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let once: Served = Box::new(|stream| {
        let first = asked(&stream);
        assert_eq!(first["Found"]["lines"].as_array().map(Vec::len), Some(1024));
        let took = json!({"Ok": {"Found": {
            "moved": 1024, "same": 0, "unwanted": 0, "refused": 0, "why": [],
        }}});
        (&stream)
            .write_all(format!("{took}\n").as_bytes())
            .expect("it is answered");
        // Gone with the second saying unread.
    });
    let worker = worker_serving(dir.path(), vec![once]);
    let why = failed(dir.path(), &worker, &FOUND, &lines(2048));
    assert!(
        why.contains("hung up before it read a saying whole")
            && why.contains("before that the node took 1024 lines")
            && why.contains("not taken: 1024"),
        "{why}"
    );
    assert!(!why.contains("may be taken"), "it took none of it: {why}");
}

// A node that goes part way through its answer said no count, and is
// told as that and never as an answer that can't be read; one whose
// refusal may follow some of the lines taken is told as one that may
// have taken them.
#[test]
fn an_answer_cut_off_or_a_taking_that_failed_part_way_may_be_taken() {
    let said = |answer: &'static str| {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let answering: Served = Box::new(move |stream| {
            asked(&stream);
            (&stream)
                .write_all(answer.as_bytes())
                .expect("it is answered");
        });
        let worker = worker_serving(dir.path(), vec![answering]);
        // A line nested too deep is never said, and is counted apart.
        let found = format!("{}\n{}", lines(3), nested("[", "]", 16));
        failed(dir.path(), &worker, &FOUND, &found)
    };
    let maybe = "the last saying, of 3, may be taken too";
    let why = said("{\"Ok\":{\"Found\":{\"moved\":");
    assert!(
        why.contains("hung up part way through its answer")
            && why.contains(maybe)
            && why.contains("nested too deep: 1"),
        "{why}"
    );
    let why = said("{\"Err\":\"what was found couldn't be taken: its task ended\"}\n");
    assert!(
        why.contains("its task ended") && why.contains(maybe),
        "{why}"
    );
}

// A node that takes a saying and says nothing is waited on so long
// and no longer, and the saying may be taken.
#[test]
fn a_node_that_says_nothing_of_what_was_found_is_given_up_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let silent: Served = Box::new(|stream| {
        asked(&stream);
        kept(&stream);
    });
    let worker = worker_serving(dir.path(), vec![silent]);
    let began = Instant::now();
    let why = failed(dir.path(), &worker, &FOUND, &lines(2));
    assert!(began.elapsed() < KEPT, "it waited until hung up on");
    assert!(
        why.contains("didn't answer within")
            && why.contains("the last saying, of 2, may be taken too"),
        "{why}"
    );
}

// A node that holds the connection and reads no saying is given up on
// once the time to read one is over, and took nothing of it.
#[test]
fn a_node_that_reads_no_saying_is_given_up_on_as_not_taken() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (ended, ending) = std::sync::mpsc::channel::<()>();
    let deaf: Served = Box::new(move |stream| {
        // Held unread until the command has ended, which lets go of
        // the other end, or for as long as any stand-in keeps one.
        let _ = ending.recv_timeout(KEPT);
        drop(stream);
    });
    let worker = worker_serving(dir.path(), vec![deaf]);
    let began = Instant::now();
    let why = failed(dir.path(), &worker, &FOUND, &lines(1024));
    assert!(began.elapsed() < KEPT, "it waited until hung up on");
    drop(ended);
    assert!(
        why.contains("didn't read a saying within 10s") && why.contains("not taken: 1024"),
        "{why}"
    );
    assert!(!why.contains("may be taken"), "it took none of it: {why}");
}

// A wait is for an answer whole: a node that says a little at a time
// and never ends its line is given up on as one that says nothing is.
#[test]
fn a_node_that_never_ends_its_answer_is_given_up_on() {
    let ran = |words: &[&str], input: &str| {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let dripping: Served = Box::new(|stream| {
            asked(&stream);
            dripped(&stream);
        });
        let worker = worker_serving(dir.path(), vec![dripping]);
        let began = Instant::now();
        let told = on_worker(dir.path(), &worker, "work", words, input);
        assert!(began.elapsed() < KEPT, "{words:?} waited until hung up on");
        let why = String::from_utf8_lossy(&told.stderr).into_owned();
        (told.status.code(), why)
    };
    std::thread::scope(|scope| {
        let found = scope.spawn(|| ran(&FOUND, &lines(2)));
        let sensed = scope.spawn(|| ran(&["sensed", "--cell", "7WRKR1"], ""));
        let wants = scope.spawn(|| ran(&["receptors", "wants", "changes"], ""));
        let (code, why) = found.join().expect("it ends");
        assert_eq!(code, Some(1), "{why}");
        assert!(
            why.contains("didn't answer within 10s") && why.contains("may be taken"),
            "{why}"
        );
        let (code, why) = sensed.join().expect("it ends");
        assert_eq!(code, Some(69), "{why}");
        assert!(why.contains("didn't answer within 4s"), "{why}");
        let (code, why) = wants.join().expect("it ends");
        assert_eq!(code, Some(1), "{why}");
        assert!(why.contains("didn't answer within 4s"), "{why}");
    });
}

// What a node says of what was found, or of what a cell senses, is
// read no further than either could run: one that says more in one
// line is told as that, and nothing it said is read as an answer.
#[test]
fn an_answer_longer_than_any_is_read_no_further() {
    let ran = |words: &[&str], input: &str, most: usize| {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let endless: Served = Box::new(move |stream| {
            asked(&stream);
            // A reader that left part way through fails the write.
            let _ = (&stream).write_all(&vec![b'a'; most + 1]);
            kept(&stream);
        });
        let worker = worker_serving(dir.path(), vec![endless]);
        let began = Instant::now();
        let why = failed(dir.path(), &worker, words, input);
        assert!(began.elapsed() < KEPT, "{words:?} waited until hung up on");
        why
    };
    let why = ran(&FOUND, &lines(2), 1 << 20);
    assert!(
        why.contains("said more than 1048576 bytes in one line") && why.contains("may be taken"),
        "{why}"
    );
    let why = ran(&["sensed", "--cell", "7WRKR1"], "", 16 << 20);
    assert!(
        why.contains("said more than 16777216 bytes in one line"),
        "{why}"
    );
}

/// A line a reader found whose `pad` field nests `deep` of what
/// `open` and `close` hold a value in, so the line nests one deeper.
fn nested(open: &str, close: &str, deep: usize) -> String {
    format!(
        "{{\"unit\":\"{TERN}/1\",\"fields\":{{\"draft\":\"no\"}},\"pad\":{}0{}}}",
        open.repeat(deep),
        close.repeat(deep)
    )
}

// A line that nests its lists and objects sixteen deep is said, and
// one a level deeper is refused here and never said, whichever of
// the two it nests.
#[test]
fn a_line_nests_sixteen_deep_and_no_deeper() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let counting: Served = Box::new(|stream| {
        let said = asked(&stream);
        let lines = said["Found"]["lines"].as_array().map_or(0, Vec::len);
        let took = json!({"Ok": {"Found": {
            "moved": lines, "same": 0, "unwanted": 0, "refused": 0, "why": [],
        }}});
        (&stream)
            .write_all(format!("{took}\n").as_bytes())
            .expect("it is answered");
    });
    let worker = worker_serving(dir.path(), vec![counting]);
    let found = [
        nested("[", "]", 15),
        nested("{\"a\":", "}", 15),
        nested("[", "]", 16),
        nested("{\"a\":", "}", 16),
    ]
    .join("\n");
    let told = on_worker(dir.path(), &worker, "work", &FOUND, &found);
    let why = String::from_utf8_lossy(&told.stderr).into_owned();
    assert_eq!(
        String::from_utf8_lossy(&told.stdout),
        "moved 2, same 0, unwanted 0, refused 2\n",
        "{why}"
    );
    assert_eq!(told.status.code(), Some(1), "{why}");
    assert!(why.contains("a line nests no deeper than 16"), "{why}");
}

// A lane whose node hangs up on its ask, or says nothing to it, has
// no node to read: it ends 69, as where no node answers at all, and a
// wait is given up on a little after the time it asked for.
#[test]
fn a_lane_whose_node_goes_or_says_nothing_ends_69() {
    let ended = |serve: Served, words: &[&str]| {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let worker = worker_serving(dir.path(), vec![serve]);
        let began = Instant::now();
        let told = on_worker(dir.path(), &worker, "work", words, "");
        assert!(began.elapsed() < KEPT, "it waited until hung up on");
        assert!(told.stdout.is_empty(), "nothing is printed of it");
        let why = String::from_utf8_lossy(&told.stderr).into_owned();
        assert_eq!(told.status.code(), Some(69), "{why}");
        why
    };
    let gone: Served = Box::new(|stream| {
        asked(&stream);
    });
    let why = ended(gone, &["sensed", "--cell", "7WRKR1"]);
    assert!(why.contains("hung up"), "{why}");
    let silent = || -> Served {
        Box::new(|stream| {
            asked(&stream);
            kept(&stream);
        })
    };
    let waits = ["sensed", "--cell", "7WRKR1", "--wait", "1"];
    std::thread::scope(|scope| {
        let plain = scope.spawn(|| ended(silent(), &["sensed", "--cell", "7WRKR1"]));
        let waited = scope.spawn(|| ended(silent(), &waits));
        let why = plain.join().expect("it ends");
        assert!(why.contains("didn't answer within 4s"), "{why}");
        let why = waited.join().expect("it ends");
        assert!(why.contains("didn't answer within 5s"), "{why}");
    });
    // A refusal the node left before it hung up, its ask unread, is
    // the one told, whichever of the two the command's write met.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let refusing: Served = Box::new(|stream| {
        (&stream)
            .write_all(b"{\"Err\":\"this account isn't the one it answers\"}\n")
            .expect("it refuses");
    });
    let worker = worker_serving(dir.path(), vec![refusing]);
    let told = on_worker(dir.path(), &worker, "work", &waits, "");
    let why = String::from_utf8_lossy(&told.stderr).into_owned();
    assert!(
        why.contains("this account isn't the one it answers") && !why.contains("Broken pipe"),
        "{why}"
    );
}

// A cover is read no further than a worker's could run: a node, or
// whatever answers where one should, that says more in one line is
// given up on by name, with nothing read as wanted.
#[test]
fn a_cover_longer_than_a_machine_holds_is_given_up_on_by_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let endless: Served = Box::new(|stream| {
        asked(&stream);
        // One byte past the most a cover is read to, and no end of line.
        // A reader that left part way through fails the write.
        let _ = (&stream).write_all(&vec![b'a'; (4 << 20) + 1]);
        kept(&stream);
    });
    // A cover as long as the bound, before its line's end, is one.
    let longest: Served = Box::new(|stream| {
        asked(&stream);
        let mut cover = b"{\"Ok\":{\"Wanted\":{\"units\":[]}}}".to_vec();
        cover.resize(4 << 20, b' ');
        cover.push(b'\n');
        (&stream).write_all(&cover).expect("it is answered");
    });
    let worker = worker_serving(dir.path(), vec![longest, endless]);
    let told = on_worker(
        dir.path(),
        &worker,
        "work",
        &["receptors", "wants", "changes"],
        "",
    );
    let why = String::from_utf8_lossy(&told.stderr).into_owned();
    assert!(told.status.success() && told.stdout.is_empty(), "{why}");
    let why = failed(dir.path(), &worker, &["receptors", "wants", "changes"], "");
    assert!(
        why.contains("said more than 4194304 bytes in one line") && !why.contains("updating"),
        "{why}"
    );
}

// A process told a worker socket and held in another realm than the
// one it asks of, or told none, looks for a node's socket and finds
// none: it is told the worker socket wasn't asked and why, before the
// failure that names no socket it knows of.
#[test]
fn a_worker_socket_left_unasked_for_its_realm_is_said_to_be() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let worker = worker_serving(dir.path(), Vec::new());
    let at = worker.display().to_string();
    let asks: [&[&str]; 3] = [
        &["receptors", "wants", "changes"],
        &FOUND,
        &["sensed", "--cell", "7WRKR1"],
    ];
    for words in asks {
        let told = on_worker(dir.path(), &worker, "play", words, &lines(1));
        let why = String::from_utf8_lossy(&told.stderr).into_owned();
        assert!(!told.status.success(), "{words:?} ended well: {why}");
        assert!(
            why.contains(&format!("the worker socket at {at} wasn't asked"))
                && why.contains("MYCELIUM_REALM names play")
                && why.contains("no node answers at"),
            "{words:?}: {why}"
        );
    }
    // One told no realm at all is told that.
    let told = on_worker(dir.path(), &worker, "", &FOUND, &lines(1));
    let why = String::from_utf8_lossy(&told.stderr).into_owned();
    assert!(why.contains("MYCELIUM_REALM names no realm"), "{why}");
    // A run that ends before any socket is asked, or asks none, has
    // no failure for it to explain.
    let unasked: [&[&str]; 2] = [
        &["receptors", "wants", "NOT-A-SOURCE"],
        &["balance", "--hours", "24"],
    ];
    for words in unasked {
        let told = on_worker(dir.path(), &worker, "play", words, "");
        let why = String::from_utf8_lossy(&told.stderr).into_owned();
        assert!(!why.contains("wasn't asked"), "{words:?}: {why}");
    }
    // One that names the node's socket itself asked for no worker
    // socket, and is told nothing of one.
    let named = dir.path().join("named.sock");
    let named = named.to_str().expect("a path");
    let words = ["--socket", named, "sensed", "--cell", "7WRKR1"];
    let told = on_worker(dir.path(), &worker, "play", &words, "");
    let why = String::from_utf8_lossy(&told.stderr).into_owned();
    assert!(!why.contains("wasn't asked"), "{why}");
}

/// A node that is stopped when the test is done with it, pass or fail.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        // One that ended already has nothing to stop.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

// A real node's worker socket, started to take and say what its cells
// sense there, answers a worker's reader and lane as the stand-ins do:
// the cover of no cells is none, a lane in no hold of it is refused,
// and what was found of a unit no cell senses is dropped. A line
// nested deeper than any source's is refused here and the rest still
// go: said with them, it would make the whole saying one the node
// can't read, which reads as a node from before it took sayings.
#[test]
fn a_real_nodes_worker_socket_takes_a_reading_but_for_a_line_nested_too_deep() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let worker = home.join("r").join("worker.sock");
    let own = rustix::process::getuid().as_raw().to_string();
    let worker_said = worker.display().to_string();
    let node = ["node", "--machine", "tern", "--worker-socket"];
    let opened = [&worker_said, "--worker-uid", &own, "--worker-senses"];
    let _node = Running(
        process::mycelium(home, &[&node[..], &opened[..]].concat())
            .stderr(Stdio::null())
            .spawn()
            .expect("the node starts"),
    );
    process::made(&home.join("r"), &worker, Duration::from_secs(30));
    let asker = tempfile::tempdir().expect("a temporary folder");
    let asker = asker.path();
    let told = on_worker(
        asker,
        &worker,
        "work",
        &["receptors", "wants", "changes"],
        "",
    );
    let why = String::from_utf8_lossy(&told.stderr);
    assert!(told.status.success() && told.stdout.is_empty(), "{why}");
    let told = on_worker(asker, &worker, "work", &["sensed", "--cell", "7WRKR1"], "");
    let why = String::from_utf8_lossy(&told.stderr);
    assert_eq!(told.status.code(), Some(77), "{why}");
    let deep = format!("{}{}", "[".repeat(126), "]".repeat(126));
    let line = json!({"unit": format!("{TERN}/4"), "fields": {"draft": "no"}});
    let told = on_worker(asker, &worker, "work", &FOUND, &format!("{deep}\n{line}\n"));
    let why = String::from_utf8_lossy(&told.stderr);
    assert_eq!(
        String::from_utf8_lossy(&told.stdout),
        "moved 0, same 0, unwanted 1, refused 1\n",
        "{why}"
    );
    assert_eq!(told.status.code(), Some(1), "{why}");
    assert!(why.contains("a line nests no deeper than 16"), "{why}");
}
