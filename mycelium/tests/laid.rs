//! `mycelium run --lay` and `mycelium ran`, each run as its own process
//! against a stand-in node: what each asks, once, and what it says of
//! a node from before the word. And a run laid by the library as a
//! node lays one, held by the program itself as its holder: it goes
//! on with nothing of what laid it left open, and is read by its name
//! after, what it said and how it ended.
//!
//! No node the command starts is asked a run here: one judges a test
//! run below an agent's session, or in the queue a gate's commands
//! wait in, as a strictly fenced agent's, which a home of a test's
//! own declares no fence for.

use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::DirBuilderExt as _;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::Output;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use mycelium::hold::start::{Scope, Starter};
use mycelium::run::laid::{self, Kept, Laying};
use mycelium::wire::{By, LaidAs, Ran};
use process::{made, mycelium};
use serde_json::{Value, json};

mod process;

/// How long a laid run has to end once it is let on or asked to.
const PATIENCE: Duration = Duration::from_secs(60);

/// A home short enough for a socket three folders down, its runtime
/// folder made.
fn home() -> tempfile::TempDir {
    const SHORT: usize = 40;
    let within = Some(std::env::temp_dir())
        .filter(|within| within.as_os_str().len() <= SHORT)
        .unwrap_or_else(|| "/tmp".into());
    let home = tempfile::tempdir_in(&within)
        .unwrap_or_else(|error| panic!("no folder in {}: {error}", within.display()));
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.path().join("r").join("mycelium"))
        .expect("its runtime folder is made");
    home
}

/// What `mycelium` given `args` at `home` said and how it ended.
fn asked(home: &Path, args: &[&str]) -> Output {
    mycelium(home, args)
        .current_dir(home)
        .output()
        .expect("mycelium runs")
}

/// What a command printed, as text.
fn text(said: &[u8]) -> String {
    String::from_utf8_lossy(said).into_owned()
}

/// Lays `script`, a shell's words, on tern as the person's, kept in
/// `home`'s `laid`, under `word`, to run `life` seconds: held by
/// the program itself, started beside this test as a node with no
/// service manager starts it.
async fn lays(home: &Path, script: &str, life: u64, word: Option<&str>) -> LaidAs {
    let starter = Starter {
        program: env!("CARGO_BIN_EXE_mycelium").into(),
        scope: Scope::None,
        kit: None,
        worker_socket: None,
    };
    let words = ["/bin/sh", "-c", script].map(str::to_owned).to_vec();
    let record = Kept {
        name: String::new(),
        by: By::Person,
        quest: None,
        from: "tern".to_owned(),
        sessions: Vec::new(),
        word: word.map(str::to_owned),
        command: words.clone(),
        life,
        holder: 0,
        began_at: 0,
        cut_bytes: 0,
        ended: None,
    };
    let kept = home.join("laid");
    let laying = Laying {
        starter: &starter,
        realm: "work",
        machine: "tern",
        kept: &kept,
        record,
    };
    laid::lay(
        laying,
        words,
        home.to_owned(),
        (None, None),
        By::Person,
        &[],
    )
    .await
    .expect("it is laid")
}

/// What is kept of what the run `letters` name said, in `kept`.
async fn said_of(kept: &Path, letters: &str) -> String {
    let (ran, mut said) = tokio::sync::mpsc::channel(64);
    let told = async {
        laid::tell_said(kept, letters, &ran)
            .await
            .expect("it is told");
        drop(ran);
    };
    let heard = async {
        let mut all = Vec::new();
        while let Some(Ran::Out(piece)) = said.recv().await {
            all.extend(mycelium::run::bytes(&piece).expect("base64"));
        }
        all
    };
    text(&tokio::join!(told, heard).1)
}

// A check a session laid died with that session: a run was a child of
// its machine's node, tied to its asker's connection. One that is
// laid is held by a process of its own, which says one line and lets
// go of all that started it, so it goes on with nothing of its asker
// left open and whoever asks later, by its name, is told how it ended
// and what it said.
#[tokio::test]
async fn a_laid_run_goes_on_with_nothing_of_what_laid_it_and_is_read_by_its_name() {
    let home = home();
    let home = home.path();
    let gate = home.join("go");
    let script = format!(
        "echo before; while [ ! -e '{}' ]; do sleep 0.1; done; echo after; exit 3",
        gate.display()
    );

    let said = lays(home, &script, 600, None).await;
    let kept = home.join("laid");
    let (machine, letters) = laid::named(&said.laid).expect("a laid run's name");
    assert_eq!((machine, said.machine.as_str()), ("tern", "tern"));
    let stands = laid::stands(&kept, "tern", letters).expect("it is kept");
    assert_eq!(
        (stands.state.as_str(), laid::code(&stands), stands.began_at),
        ("runs", laid::STILL_RUNS, said.began_at),
        "it runs on once its laying was answered: {stands:?}"
    );
    assert!(laid::held(&kept, letters), "its holder holds its lock");
    let record = laid::record(&kept, letters).expect("its record");
    assert!(
        record.holder != 0 && record.holder != std::process::id(),
        "a process of its own holds it: {record:?}"
    );

    // Whatever laid it holds nothing of it by now: it is let on only
    // after, and says what it says to its files.
    fs::write(&gate, "").expect("the run is let on");
    let stands = laid::stands_once_ended(&kept, "tern", letters, PATIENCE).await;
    let stands = stands.expect("it is kept");
    assert_eq!(
        (stands.state.as_str(), stands.code, stands.how.as_deref()),
        ("ended", Some(3), Some("its own")),
        "{stands:?}"
    );
    assert_eq!((stands.said, stands.cut_bytes), (13, None), "{stands:?}");
    assert_eq!(laid::code(&stands), 3, "an ask of it ends as it ended");
    assert_eq!(said_of(&kept, letters).await, "before\nafter\n");
    assert!(!laid::held(&kept, letters), "its holder ended with it");
}

#[tokio::test]
async fn a_laid_run_is_ended_by_its_name_and_one_laid_again_under_its_word_is_the_same_run() {
    let home = home();
    let home = home.path();
    let runs = home.join("runs");
    let script = format!("echo held; : > '{}'; exec sleep 600", runs.display());

    let said = lays(home, &script, 600, Some("gate-1")).await;
    let again = lays(home, &script, 600, Some("gate-1")).await;
    assert_eq!(again, said, "laid again under its word, it is the first");
    let kept = home.join("laid");
    let (_, letters) = laid::named(&said.laid).expect("a laid run's name");
    // It is ended once it has said that it runs, which its holder
    // keeps whenever it reads it.
    made(home, &runs, PATIENCE);

    laid::end(&kept, letters);
    let stands = laid::stands_once_ended(&kept, "tern", letters, PATIENCE).await;
    let stands = stands.expect("it is kept");
    assert_eq!(
        (stands.state.as_str(), stands.how.as_deref(), stands.signal),
        ("ended", Some("asked"), Some(15)),
        "{stands:?}"
    );
    assert_eq!(
        laid::code(&stands),
        128 + 15,
        "a signal's end, as a shell says it"
    );
    assert_eq!(said_of(&kept, letters).await, "held\n");
}

// The holder is a word of the program's own that no listing shows: a
// record that is none a node laid holds nothing and says why.
#[test]
fn the_holder_holds_only_a_run_a_node_laid() {
    let home = home();
    let home = home.path();
    let record = home.join("laid").join("abcdefghijklmnop.json");
    let record = record.to_string_lossy();
    let held = asked(home, &["run-holder", "--record", &record, "--", "true"]);
    assert_ne!(held.status.code(), Some(0), "it holds nothing");
    assert!(
        text(&held.stderr).contains("is no laid run's record"),
        "{}",
        text(&held.stderr)
    );
    let listed = text(&asked(home, &["--help"]).stdout);
    assert!(
        !listed.contains("run-holder"),
        "no listing shows it: {listed}"
    );
    assert!(
        listed.contains("  ran "),
        "an ask of a laid run is listed: {listed}"
    );
}

/// The asks a stand-in node was given, each as it read it.
type Asked = Arc<Mutex<Vec<Value>>>;

/// A stand-in node at `socket` that answers each ask `answer` and
/// keeps it.
fn stood(socket: &Path, answer: String) -> Asked {
    let node = UnixListener::bind(socket).expect("the stand-in's socket");
    let asked: Asked = Arc::default();
    let kept = Arc::clone(&asked);
    std::thread::spawn(move || {
        for asker in node.incoming().map_while(Result::ok) {
            let mut line = String::new();
            let read = BufReader::new(&asker).read_line(&mut line);
            if read.is_ok_and(|bytes| bytes > 0) {
                let ask = serde_json::from_str(&line).unwrap_or(Value::Null);
                kept.lock().expect("the asks kept").push(ask);
                let _ = writeln!(&asker, "{answer}");
            }
        }
    });
    asked
}

/// The socket a node at `home` answers at.
fn socket_of(home: &Path) -> PathBuf {
    home.join("r").join("mycelium").join("work.sock")
}

// A node from before the word reads past `laid` and `ran`, is left a
// run that names no command and refuses it before anything runs. The
// command names its command nowhere else, so none runs it tied to its
// asker, and says the refusal as what it is.
#[test]
fn a_node_from_before_the_word_lays_nothing_and_is_said_as_that() {
    let home = home();
    let home = home.path();
    let refusal = r#"{"Err":"nothing to run: name a command"}"#;
    let asks = stood(&socket_of(home), refusal.to_owned());

    let args = ["run", "--lay", "--life", "90", "--", "nix", "build"];
    let lay = asked(home, &args);
    assert_eq!(lay.status.code(), Some(255), "nothing was laid");
    assert!(
        text(&lay.stderr).contains("is from before a run could be laid")
            && text(&lay.stderr).contains("nothing was laid"),
        "{}",
        text(&lay.stderr)
    );
    let of = asked(home, &["ran", "tern:abcdefghijklmnop", "--wait"]);
    assert_eq!(of.status.code(), Some(255), "nothing was asked");
    assert!(
        text(&of.stderr).contains("nothing was asked"),
        "{}",
        text(&of.stderr)
    );

    let asks = asks.lock().expect("the asks kept");
    let [lay, of] = asks.as_slice() else {
        panic!("each is asked once: {asks:?}");
    };
    assert_eq!(
        (&lay["Run"]["command"], &lay["Run"]["laid"]),
        (
            &json!([]),
            &json!({"command": ["nix", "build"], "life": 90})
        ),
        "its command is inside its laying alone: {lay}"
    );
    assert_eq!(
        (&of["Run"]["command"], &of["Run"]["ran"]),
        (
            &json!([]),
            &json!({"name": "tern:abcdefghijklmnop", "within": 600})
        ),
        "an ask of one names it and nothing to run: {of}"
    );
    assert_eq!(
        of["Run"]["work"]["needs"],
        json!([{"machine": "tern"}]),
        "asked of the machine its name says: {of}"
    );
}

/// What tern's node answers a run that said `line` and ended `code`:
/// where it runs, the line as its output, and its end.
fn ran_saying(line: &Value, code: u8) -> String {
    use base64::Engine as _;
    let said = base64::engine::general_purpose::STANDARD.encode(format!("{line}\n"));
    format!(
        "{}\n{}\n{}",
        json!({"Ok": {"Running": {"machine": "tern"}}}),
        json!({"Out": said}),
        json!({"Exited": code})
    )
}

// What a full machine and a name that is none answer end on are
// calls: `mycelium run --lay` and `mycelium ran NAME --end`. Each is
// run here as it is said, of a node that answers as a node does: the
// laying prints its one line and ends 0, and the end by name prints
// how the run stands and ends as the run ended.
#[test]
fn a_laying_prints_its_one_line_and_an_end_by_name_ends_as_the_run_ended() {
    let name = "tern:abcdefghijklmnop";
    let laid = json!({"laid": name, "machine": "tern", "began_at": 1_796_000_000});
    let lays = home();
    let asks = stood(&socket_of(lays.path()), ran_saying(&laid, 0));
    let lay = asked(lays.path(), &["run", "--lay", "--", "nix", "build"]);
    assert_eq!(lay.status.code(), Some(0), "{}", text(&lay.stderr));
    assert_eq!(text(&lay.stdout), format!("{laid}\n"), "its one line");
    let asks = asks.lock().expect("the asks kept");
    assert_eq!(
        asks.iter()
            .map(|ask| &ask["Run"]["laid"])
            .collect::<Vec<_>>(),
        [&json!({"command": ["nix", "build"]})],
        "it is laid once, its life and word left out where none is said"
    );

    let stands = json!({
        "name": name, "machine": "tern", "state": "ended", "began_at": 1_796_000_000,
        "ended_at": 1_796_000_060, "signal": 15, "how": "asked", "said": 5
    });
    let ends = home();
    let asks = stood(&socket_of(ends.path()), ran_saying(&stands, 143));
    let end = asked(ends.path(), &["ran", name, "--end"]);
    assert_eq!(end.status.code(), Some(143), "{}", text(&end.stderr));
    assert_eq!(text(&end.stdout), format!("{stands}\n"), "how it stands");
    // A name that is none is asked of no node, and the command says
    // which call answers one.
    let none = asked(ends.path(), &["ran", "tern", "--end"]);
    assert_eq!(none.status.code(), Some(255), "nothing was asked");
    assert!(
        text(&none.stderr).contains("as `mycelium run --lay` answered it"),
        "{}",
        text(&none.stderr)
    );
    let asks = asks.lock().expect("the asks kept");
    assert_eq!(
        asks.iter()
            .map(|ask| &ask["Run"]["ran"])
            .collect::<Vec<_>>(),
        [&json!({"name": name, "end": true})],
        "its end alone is asked, once, by its name, with no wait"
    );
}

#[test]
fn a_laying_takes_no_input_and_a_life_only_where_it_is_laid() {
    let home = home();
    let home = home.path();
    let with_input = &["run", "--lay", "--input", "--", "true"][..];
    let at = "nest@0123456789abcdef0123456789abcdef01234567";
    for (args, why) in [
        (with_input, "'--lay' cannot be used with '--input'"),
        (
            &["run", "--lay", "--commit", at, "--", "true"],
            "'--lay' cannot be used with '--commit",
        ),
        (
            &["run", "--lay", "--stranger", "--", "true"],
            "'--lay' cannot be used with '--stranger'",
        ),
        (
            &["run", "--life", "90", "--", "true"],
            "not provided: --lay",
        ),
        (
            &["run", "--word", "gate-1", "--", "true"],
            "not provided: --lay",
        ),
        (
            &["ran", "tern:abcdefghijklmnop", "--within", "90"],
            "not provided: --wait",
        ),
    ] {
        let said = asked(home, args);
        assert!(
            text(&said.stderr).contains(why),
            "{args:?} is refused for what it lacks or can't go with: {}",
            text(&said.stderr)
        );
        assert_ne!(
            said.status.code(),
            Some(0),
            "{args:?} is refused as it is read"
        );
        assert!(said.stdout.is_empty(), "{args:?}: {}", text(&said.stdout));
    }
}

// A stranger's run a worker's session asked was a child of the
// session's own node's ask, cut each time that node started again,
// and the command refused to lay one. It lays one through the
// session's worker socket, under the key a stranger's laying rides
// under, which a node from before the key refuses unread.
#[test]
fn a_session_lays_a_strangers_run_through_its_worker_socket_under_a_key_of_its_own() {
    let name = "tern:abcdefghijklmnop";
    let laid = json!({"laid": name, "machine": "tern", "began_at": 1_796_000_000});
    let home = home();
    let worker = home.path().join("worker.sock");
    let asks = stood(&worker, ran_saying(&laid, 0));
    let need = ["--need", "machine=tern"];
    let lays = [
        "run",
        "--lay",
        "--stranger",
        "--life",
        "90",
        need[0],
        need[1],
    ];
    let args = [&lays[..], &["--", "nix", "build"]].concat();
    let lay = mycelium(home.path(), &args)
        .env("MYCELIUM_WORKER_SOCKET", &worker)
        .env("MYCELIUM_REALM", "work")
        .current_dir(home.path())
        .output()
        .expect("mycelium runs");
    assert_eq!(lay.status.code(), Some(0), "{}", text(&lay.stderr));
    assert_eq!(text(&lay.stdout), format!("{laid}\n"), "its one line");
    let asks = asks.lock().expect("the asks kept");
    let strangers = json!({"command": ["nix", "build"], "life": 90});
    assert_eq!(
        asks.as_slice(),
        [json!({"Run": {"on": "tern", "laid_stranger": strangers}})],
        "asked once of the worker socket: the machine, and its laying under its own key"
    );
}
