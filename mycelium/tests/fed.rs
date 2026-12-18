//! `mycelium run --input`: what it asks its node, once, what follows
//! the ask and when, and what it says where its input is past what a
//! run is fed or its node is from before the word. And `mycelium act
//! --input`, which feeds an act the same way, by its node or by a
//! worker socket.

use std::fs::File;
use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use mycelium::run::fed::INPUT_MOST;
use serde_json::{Value, json};

/// `mycelium` run with `args` as the person runs it, its folders
/// under `home` and no worker socket told.
fn mycelium(home: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command
        .args(["--realm", "work"])
        .args(args)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env("MYCELIUM_REALM", "work")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("AGENTS_RUNTIME_DIR");
    command
}

/// How long a stand-in node is given to read an ask to its end, once
/// the command that asked has ended.
const PATIENCE: Duration = Duration::from_secs(30);

/// What a stand-in node kept of one ask: its line, each line that
/// followed it, and whether the node has read that ask to its end.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Asked {
    ask: String,
    after: Vec<String>,
    heard: bool,
}

/// The asks a stand-in node keeps, and its word that one changed.
type Kept = Arc<(Mutex<Vec<Asked>>, Condvar)>;

/// What the last ask a stand-in node kept is changed by.
fn last_of(kept: &Kept, change: impl FnOnce(&mut Asked)) {
    let mut asks = kept.0.lock().expect("the asks kept");
    change(asks.last_mut().expect("an ask kept before it is changed"));
    kept.1.notify_all();
}

/// Each ask the stand-in node was given, once it has read each to its
/// end: an ask is kept before it is answered, so every ask a command
/// that has ended made is among them.
fn kept(asked: &Kept) -> Vec<Asked> {
    let asks = asked.0.lock().expect("the asks kept");
    let (asks, waited) = asked
        .1
        .wait_timeout_while(asks, PATIENCE, |asks| asks.iter().any(|ask| !ask.heard))
        .expect("the asks kept");
    assert!(
        !waited.timed_out(),
        "the node read each ask to its end within {PATIENCE:?}: {asks:?}"
    );
    asks.clone()
}

/// A node at `socket` that answers each ask with `first`, reads what
/// follows to the line that says the input ended, or to its asker
/// hanging up, and then says `then`; it keeps each ask it was given
/// before it answers it, and each line that followed as it reads it.
fn node_answering(socket: &Path, first: &'static str, then: &'static [&'static str]) -> Kept {
    let listener = UnixListener::bind(socket).expect("the node's socket");
    let asked: Kept = Arc::new((Mutex::new(Vec::new()), Condvar::new()));
    let kept = Arc::clone(&asked);
    std::thread::spawn(move || {
        while let Ok((client, _)) = listener.accept() {
            let mut lines = BufReader::new(&client).lines();
            let ask = lines.next().and_then(Result::ok).unwrap_or_default();
            kept.0.lock().expect("the asks kept").push(Asked {
                ask,
                after: Vec::new(),
                heard: false,
            });
            let _ = writeln!(&client, "{first}");
            for line in lines.by_ref().map_while(Result::ok) {
                let ended = line == r#""End""#;
                last_of(&kept, |asked| asked.after.push(line));
                if ended {
                    break;
                }
            }
            for line in then {
                let _ = writeln!(&client, "{line}");
            }
            last_of(&kept, |asked| asked.heard = true);
        }
    });
    asked
}

/// A file under `home` holding `bytes` bytes that are no two pieces
/// alike, opened to be read as a command's standard input.
fn input_of(home: &Path, bytes: usize) -> (Vec<u8>, File) {
    let all: Vec<u8> = (0..bytes)
        .map(|at| u8::try_from(at % 251).expect("under 251"))
        .collect();
    let path = home.join("input");
    std::fs::write(&path, &all).expect("the input is written");
    (all, File::open(path).expect("the input is opened"))
}

/// `mycelium run --input --need machine=tern -- cat`, asked of the node at
/// `socket` with `input` as its standard input.
fn fed_run(home: &Path, socket: &Path, input: File) -> Output {
    let socket = socket.to_str().expect("a socket's path in UTF-8");
    mycelium(
        home,
        &[
            "--socket",
            socket,
            "run",
            "--input",
            "--need",
            "machine=tern",
            "--",
            "cat",
        ],
    )
    .current_dir(home)
    .stdin(Stdio::from(input))
    .output()
    .expect("mycelium runs")
}

/// What the command said on its standard error.
fn said(ran: &Output) -> String {
    String::from_utf8_lossy(&ran.stderr).into_owned()
}

/// The bytes the pieces among `lines` carry, in their order, and the
/// most one of them carries.
fn carried(lines: &[String]) -> (Vec<u8>, usize) {
    let mut all = Vec::new();
    let mut most = 0;
    for line in lines {
        let Ok(Value::Object(said)) = serde_json::from_str(line) else {
            continue;
        };
        let piece = said.get("Piece").and_then(Value::as_str).unwrap_or("");
        let bytes = STANDARD.decode(piece).expect("a piece in base64");
        most = most.max(bytes.len());
        all.extend(bytes);
    }
    (all, most)
}

// The person, 12 December 2026: "i'm noticing on some cells in the
// portal that I cannot paste in screenshots, ctrl-v does nothing. we
// need this to work regardless of where the cell is." A paste is a
// command's standard input, so a run carries its asker's: the ask
// names the command beside how many bytes follow and no command of
// its own, which a node from before the word refuses unrun, and the
// bytes follow in pieces with their end said.
#[test]
fn a_run_with_input_names_its_command_beside_the_bytes_and_feeds_them_whole() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("node.sock");
    let asked = node_answering(
        &socket,
        r#"{"Ok":{"Running":{"machine":"tern"}}}"#,
        &[r#"{"Exited":7}"#],
    );
    let (all, input) = input_of(home.path(), 150_000);
    let ran = fed_run(home.path(), &socket, input);
    assert_eq!(
        ran.status.code(),
        Some(7),
        "the command ends as the run ended on its machine; it said: {}",
        said(&ran)
    );
    let asked = kept(&asked);
    assert_eq!(asked.len(), 1, "the node is asked once: {asked:?}");
    let ask: Value = serde_json::from_str(&asked[0].ask).expect("an ask in JSON");
    assert_eq!(
        ask["Run"]["fed"],
        json!({"command": ["cat"], "bytes": 150_000}),
        "the ask names its command beside the bytes that follow"
    );
    assert_eq!(
        ask["Run"]["command"],
        json!([]),
        "and no command of its own, so a node from before the word runs nothing"
    );
    let (carried, most) = carried(&asked[0].after);
    assert_eq!(carried.len(), all.len(), "every byte followed the ask");
    assert!(
        carried == all,
        "the bytes that followed are the input's, in order"
    );
    assert_eq!(
        most,
        64 * 1024,
        "no piece carries more than a run's piece does"
    );
    assert_eq!(
        asked[0].after.last().map(String::as_str),
        Some(r#""End""#),
        "and their end is said last"
    );
    assert_eq!(
        asked[0].after.len(),
        4,
        "three pieces and their end follow, and no other line"
    );
}

// An input of nothing is still an input: its end is said, so the
// command reads end of file and not a hang-up.
#[test]
fn a_run_fed_nothing_is_told_its_input_ended() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("node.sock");
    let asked = node_answering(
        &socket,
        r#"{"Ok":{"Running":{"machine":"tern"}}}"#,
        &[r#"{"Exited":0}"#],
    );
    let (_all, input) = input_of(home.path(), 0);
    let ran = fed_run(home.path(), &socket, input);
    assert_eq!(
        ran.status.code(),
        Some(0),
        "the command ends as the run ended; it said: {}",
        said(&ran)
    );
    let asked = kept(&asked);
    let ask: Value = serde_json::from_str(&asked[0].ask).expect("an ask in JSON");
    assert_eq!(
        ask["Run"]["fed"]["bytes"],
        json!(0),
        "the ask says that no byte follows"
    );
    assert_eq!(
        asked[0].after,
        [r#""End""#],
        "only the end of its input follows the ask"
    );
}

// The lead's ruling of 12 December 2026: the asker reads its whole
// input first and refuses at one byte past what a run is fed, with
// nothing asked, so no command starts on part of an input.
#[test]
fn input_past_what_a_run_is_fed_is_refused_with_nothing_asked() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("node.sock");
    let asked = node_answering(&socket, r#"{"Ok":{"Running":{"machine":"tern"}}}"#, &[]);
    let path = home.path().join("long");
    let long = File::create(&path).expect("a file");
    long.set_len(INPUT_MOST + 1).expect("a file one byte past");
    let ran = fed_run(
        home.path(),
        &socket,
        File::open(path).expect("the input is opened"),
    );
    assert_eq!(
        ran.status.code(),
        Some(255),
        "a run that couldn't run ends so; it said: {}",
        said(&ran)
    );
    assert_eq!(
        said(&ran),
        "mycelium: its input is past 16777216 bytes, and a run is fed 16777216 at most, so \
         nothing was asked and nothing started: feed it in runs of 16777216 bytes or fewer\n",
        "the refusal says the most in bytes and what works"
    );
    assert_eq!(kept(&asked).len(), 0, "the node was asked nothing");
}

// A node from before the word reads past it, finds a run that names
// no command and refuses it before anything runs. The command says
// what that means, sends none of its input and asks once.
#[test]
fn a_node_from_before_the_word_is_said_so_and_sent_none_of_the_input() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("node.sock");
    let asked = node_answering(&socket, r#"{"Err":"nothing to run: name a command"}"#, &[]);
    let (_all, input) = input_of(home.path(), 150_000);
    let ran = fed_run(home.path(), &socket, input);
    assert_eq!(
        ran.status.code(),
        Some(255),
        "a run that couldn't run ends so; it said: {}",
        said(&ran)
    );
    assert_eq!(
        said(&ran),
        format!(
            "mycelium: this machine's node is older than --input, so nothing was started \
             and none of its input was sent: no call of mycelium's feeds a run there until \
             that node runs a newer build: {}\n",
            mycelium::acts::TELLS
        ),
        "an older node's answer is said as what it means, with who is told"
    );
    let asked = kept(&asked);
    assert_eq!(asked.len(), 1, "an older node is asked once: {asked:?}");
    assert_eq!(
        asked[0].after, [""; 0],
        "and nothing of the input followed the ask"
    );
}

// A worker's session asks a run of a worker beside its own through its
// node's worker socket, which takes no input. The command says so,
// with who is told, and asks nothing: no socket stands here to ask.
#[test]
fn a_sessions_fed_run_of_a_machine_beside_its_own_is_refused_with_nothing_asked() {
    let home = tempfile::tempdir().expect("a home");
    let (_all, input) = input_of(home.path(), 10);
    let ran = mycelium(
        home.path(),
        &["run", "--input", "--need", "machine=tern", "--", "cat"],
    )
    .env("MYCELIUM_WORKER_SOCKET", home.path().join("worker.sock"))
    .current_dir(home.path())
    .stdin(Stdio::from(input))
    .output()
    .expect("mycelium runs");
    assert_eq!(
        ran.status.code(),
        Some(255),
        "a run that couldn't run ends so; it said: {}",
        said(&ran)
    );
    assert_eq!(
        said(&ran),
        format!(
            "mycelium: this run would be asked through a worker socket, which carries no \
             run's input, so nothing was asked and nothing started: no call of mycelium's \
             feeds a run asked through one: {}\n",
            mycelium::acts::TELLS
        ),
        "the session is told nothing was asked or started, why, and who is told"
    );
}

// A run a machine's queue turned away is asked again of another
// machine where it isn't fed. A fed run is asked once: it ends turned
// away, for its asker to ask again with its input.
#[test]
fn a_fed_run_a_machine_turned_away_is_asked_once_and_ends_turned_away() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("node.sock");
    let asked = node_answering(
        &socket,
        r#"{"Ok":{"Running":{"machine":"tern"}}}"#,
        &[r#"{"Exited":75}"#],
    );
    let (_all, input) = input_of(home.path(), 10);
    let socket_said = socket.to_str().expect("a socket's path in UTF-8");
    let ran = mycelium(
        home.path(),
        &[
            "--socket",
            socket_said,
            "run",
            "--input",
            "--need",
            "cores=2",
            "--",
            "cat",
        ],
    )
    .current_dir(home.path())
    .stdin(Stdio::from(input))
    .output()
    .expect("mycelium runs");
    assert_eq!(
        ran.status.code(),
        Some(75),
        "it ends as the machine's queue ended it; it said: {}",
        said(&ran)
    );
    assert_eq!(
        kept(&asked).len(),
        1,
        "a fed run is asked once, turned away or not"
    );
}

// The help says the most a run is fed, by the constant that holds it.
#[test]
fn the_help_says_the_most_a_run_is_fed_in_bytes() {
    let home = tempfile::tempdir().expect("a home");
    let ran = mycelium(home.path(), &["run", "--help"])
        .output()
        .expect("mycelium runs");
    let help = String::from_utf8_lossy(&ran.stdout).into_owned();
    assert!(
        help.contains(&format!("{INPUT_MOST} bytes")),
        "`run --help` names the most in bytes: {help}"
    );
}

/// `mycelium act posts-a-review --on tern --input` and then `more`,
/// with `input` as its standard input: asked of the node at `socket`
/// where `worker` is none, else of that worker socket, as a session
/// a worker machine's node holds asks.
fn fed_act(
    home: &Path,
    (socket, worker): (&Path, Option<&Path>),
    more: &[&str],
    input: File,
) -> Output {
    let socket = socket.to_str().expect("a socket's path in UTF-8");
    let mut words = vec!["act", "posts-a-review", "--on", "tern", "--input"];
    words.extend(more);
    let mut command = match worker {
        Some(worker) => {
            let mut command = mycelium(home, &words);
            command.env("MYCELIUM_WORKER_SOCKET", worker);
            command
        }
        None => mycelium(home, &[&["--socket", socket], words.as_slice()].concat()),
    };
    command
        .current_dir(home)
        .stdin(Stdio::from(input))
        .output()
        .expect("mycelium runs")
}

// Cloud machines are to have the same access as the person's own. A
// session on one posts a review through the machine that holds the
// sign-in, and a review is no one word: `--input` feeds the act this
// command's standard input. The ask says how many bytes follow, by
// the name a fed run's ask gives them, and they follow in a run's
// pieces with their end said: to the node, or to the worker socket
// of a session that has no node's socket.
#[test]
fn an_act_asked_with_input_says_how_many_bytes_follow_and_feeds_them_whole() {
    const WORD: &str = "https://pages.example/a";
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("node.sock");
    let worker = home.path().join("worker.sock");
    let running = r#"{"Ok":{"Running":{"machine":"tern"}}}"#;
    let of_node = node_answering(&socket, running, &[r#"{"Exited":7}"#]);
    let of_worker = node_answering(&worker, running, &[r#"{"Exited":7}"#]);
    let asks = [
        (
            (&of_node, None),
            &[][..],
            json!({"Act": {"name": "posts-a-review", "on": "tern", "fed": 150_000}}),
        ),
        (
            (&of_node, None),
            &["--", WORD][..],
            json!({"Act": {
                "name": "posts-a-review", "on": "tern", "with": WORD, "fed": 150_000,
            }}),
        ),
        (
            (&of_worker, Some(worker.as_path())),
            &[][..],
            json!({"Run": {"on": "tern", "act": "posts-a-review", "fed": 150_000}}),
        ),
        (
            (&of_worker, Some(worker.as_path())),
            &["--", WORD][..],
            json!({"Run": {
                "on": "tern", "act": "posts-a-review", "with": WORD, "fed": 150_000,
            }}),
        ),
    ];
    for ((node, worker), more, asked_as) in asks {
        let (all, input) = input_of(home.path(), 150_000);
        let ran = fed_act(home.path(), (&socket, worker), more, input);
        assert_eq!(
            ran.status.code(),
            Some(7),
            "the command ends as the act ended on its machine; it said: {}",
            said(&ran)
        );
        let asked = kept(node);
        let last = asked.last().expect("it was asked");
        assert_eq!(
            serde_json::from_str::<Value>(&last.ask).expect("an ask in JSON"),
            asked_as,
            "the ask names the act, its word where one was said, and the bytes that follow"
        );
        let (carried, most) = carried(&last.after);
        assert!(
            carried == all,
            "the bytes that followed are the input's, in order: {} of {}",
            carried.len(),
            all.len()
        );
        assert_eq!(
            (
                most,
                last.after.last().map(String::as_str),
                last.after.len()
            ),
            (64 * 1024, Some(r#""End""#), 4),
            "in three of a run's pieces with their end said last, and no other line"
        );
    }
    assert_eq!(
        (kept(&of_node).len(), kept(&of_worker).len()),
        (2, 2),
        "each was asked once"
    );
}

// A node from before an act's input reads no request in an ask that
// says one, and a worker's node no ask of its socket, each in its
// parser's words. The command says what that means, what mends it
// and who is told, sends none of its input and asks once.
#[test]
fn an_acts_input_asked_of_a_node_from_before_it_says_nothing_ran_and_why() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("node.sock");
    let asked = node_answering(
        &socket,
        r#"{"Err":"not a request: unknown field `fed`, expected one of `name`, `on`, `with`"}"#,
        &[],
    );
    let (_all, input) = input_of(home.path(), 150_000);
    let ran = fed_act(home.path(), (&socket, None), &[], input);
    assert_eq!(ran.status.code(), Some(255), "it said: {}", said(&ran));
    assert_eq!(
        said(&ran),
        format!(
            "mycelium act: this machine's node is from before an act's input, so nothing \
             ran. What mends it is a build of mycelium here that feeds an act its input, \
             this command's build or a later, which is for whoever keeps this machine to \
             bring about. No ask from here feeds an act until then: {}\n",
            mycelium::acts::TELLS
        ),
        "an older node's answer is said as what it means, and the wire's words left out"
    );
    let asked = kept(&asked);
    assert_eq!(asked.len(), 1, "an older node is asked once: {asked:?}");
    assert_eq!(
        asked[0].after, [""; 0],
        "and nothing of the input followed the ask"
    );
    let worker = home.path().join("worker.sock");
    let asked = node_answering(
        &worker,
        r#"{"Err":"not an ask of the worker socket: unknown field `fed`, expected `on`"}"#,
        &[],
    );
    let (_all, input) = input_of(home.path(), 150_000);
    let ran = fed_act(home.path(), (&socket, Some(&worker)), &[], input);
    assert_eq!(ran.status.code(), Some(255), "it said: {}", said(&ran));
    assert_eq!(
        said(&ran),
        "mycelium act: the node here was started before it took an act's input through \
         its worker socket, and a session starts no node: tell your orchestrator, as a \
         finding, that this machine's node runs a build from before it\n",
        "a worker's older node is said as what it means too"
    );
    let asked = kept(&asked);
    assert_eq!(
        (asked.len(), asked[0].after.len()),
        (1, 0),
        "asked once, and sent none of the input"
    );
}
