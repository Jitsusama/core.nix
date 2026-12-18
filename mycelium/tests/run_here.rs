//! `mycelium run` naming the machine its asker is on, as a session on
//! a worker machine asks one, run as its own process against a
//! stand-in worker socket: the command runs there as that process's
//! own child and no run is asked of the node; what it writes, how it
//! ends and how it is stopped are the command's own; which machine
//! that is comes from the socket alone; and what a child can't give
//! whole, or a socket that lists no machines, is asked as it was.

use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use process::mycelium;
use serde_json::{Value, json};

mod process;

/// How long a command here has to start, or to end once stopped.
const PATIENCE: Duration = Duration::from_secs(60);

/// What the stand-in worker socket answers a run asked of it, so the
/// command ends having started nothing.
const REFUSED: &str = r#"{"Err":"osprey takes no run now"}"#;

/// The realm's machines as a node on osprey lists them, itself first.
const ON_OSPREY: &str = r#"{"Ok":{"Machines":[{"name":"osprey"},{"name":"tern"}]}}"#;

/// The same machines as a node on tern lists them.
const ON_TERN: &str = r#"{"Ok":{"Machines":[{"name":"tern"},{"name":"osprey"}]}}"#;

/// The asks a stand-in worker socket was given, each kept before it
/// is answered, so every ask of a command that has ended is among
/// them.
type Asks = Arc<Mutex<Vec<String>>>;

/// A worker socket at `socket` that answers an ask for the realm's
/// machines with `machines`, or hangs up on it where that is empty,
/// and refuses anything else it is asked ([`REFUSED`]).
fn worker_listing(socket: &Path, machines: &'static str) -> Asks {
    let listener = UnixListener::bind(socket).expect("the worker socket");
    let asks: Asks = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&asks);
    std::thread::spawn(move || {
        while let Ok((session, _)) = listener.accept() {
            let mut ask = String::new();
            if BufReader::new(&session).read_line(&mut ask).is_err() {
                continue;
            }
            let ask = ask.trim_end().to_owned();
            let answer = if ask == r#""Machines""# {
                machines
            } else {
                REFUSED
            };
            kept.lock().expect("the asks kept").push(ask);
            if !answer.is_empty() {
                let _ = writeln!(&session, "{answer}");
            }
        }
    });
    asks
}

/// Each ask the stand-in worker socket kept, as the JSON it was.
fn asked(asks: &Asks) -> Vec<Value> {
    let asks = asks.lock().expect("the asks kept");
    asks.iter()
        .map(|ask| serde_json::from_str(ask).unwrap_or_else(|_| json!({"unread": ask})))
        .collect()
}

/// `mycelium run` with `words` after it, as a session held on a
/// worker machine asks it: told the worker socket at `worker` and
/// the realm it is held in, standing in `home`.
fn run(home: &Path, worker: &Path, words: &[&str]) -> Command {
    let mut command = mycelium(home, &[&["run"][..], words].concat());
    command
        .env("MYCELIUM_WORKER_SOCKET", worker)
        .env("MYCELIUM_REALM", "work")
        .current_dir(home);
    command
}

/// A home with a worker socket in it that lists `machines`, the
/// socket's path and the asks it keeps.
fn held(machines: &'static str) -> (tempfile::TempDir, std::path::PathBuf, Asks) {
    let home = tempfile::tempdir().expect("a home");
    let worker = home.path().join("worker.sock");
    let asks = worker_listing(&worker, machines);
    (home, worker, asks)
}

fn out(ran: &Output) -> String {
    String::from_utf8_lossy(&ran.stdout).into_owned()
}

fn err(ran: &Output) -> String {
    String::from_utf8_lossy(&ran.stderr).into_owned()
}

/// The ask of a run of `command` on osprey, as a worker socket takes
/// one that says nothing else.
fn a_run_of(command: &[&str]) -> Value {
    json!({"Run": {"on": "osprey", "command": command}})
}

// A session on a worker machine that named the machine it was on was
// refused at its own node's socket, told that its session runs a
// command there itself, where a session on a machine made for the
// person names its own machine and the command runs: a turn lost each
// time, twenty-two in a day across the worker machines of one realm.
// The command runs it, as its own child: in the folder it stands in,
// with its environment, nothing on its input, and what it writes on
// each stream and how it ends the command's own, nothing added. The
// node is asked which machine this is and no run.
#[test]
fn a_sessions_run_naming_the_machine_it_is_on_runs_there_as_the_commands_own_child() {
    let (home, worker, asks) = held(ON_OSPREY);
    let stood = home.path().join("stood");
    fs::create_dir(&stood).expect("a folder to stand in");
    let fed = home.path().join("fed");
    fs::write(&fed, "what its asker was fed").expect("an input");
    let script = "cat; printf '%s %s' \"$PI_SESSION_ID\" \"$TOLD\"; printf erred >&2; \
                  pwd -P > where; exit 7";

    let ran = run(
        home.path(),
        &worker,
        &["--need", "machine=osprey", "--", "sh", "-c", script],
    )
    .current_dir(&stood)
    .env("PI_SESSION_ID", "5e55")
    .env("TOLD", "kept")
    .stdin(Stdio::from(fs::File::open(&fed).expect("the input opened")))
    .output()
    .expect("mycelium runs");

    assert_eq!(
        (ran.status.code(), out(&ran), err(&ran)),
        (Some(7), "5e55 kept".to_owned(), "erred".to_owned()),
        "its end and each stream are the command's own, its asker's input unread"
    );
    let stood = fs::canonicalize(&stood).expect("the folder's real path");
    assert_eq!(
        fs::read_to_string(stood.join("where")).ok(),
        Some(format!("{}\n", stood.display())),
        "it ran in the folder its asker stood in"
    );
    assert_eq!(
        asked(&asks),
        [json!("Machines")],
        "the node is asked which machine this is, and no run"
    );
}

// Which machine a session is on is its node's word, the first of the
// machines its worker socket lists, and never what the ask names: a
// session that names osprey on tern asks osprey's run of its node as
// it did, and nothing runs where it stands.
#[test]
fn the_machine_a_session_is_on_is_the_first_its_worker_socket_lists_whatever_it_names() {
    let (home, worker, asks) = held(ON_TERN);
    let script = "printf ran > ran-here";

    let ran = run(
        home.path(),
        &worker,
        &["--need", "machine=osprey", "--", "sh", "-c", script],
    )
    .output()
    .expect("mycelium runs");

    assert_eq!(
        asked(&asks),
        [json!("Machines"), a_run_of(&["sh", "-c", script])],
        "it is asked which machine this is, and then the run of the machine beside it"
    );
    assert_eq!(
        (ran.status.code(), err(&ran)),
        (Some(255), "mycelium: osprey takes no run now\n".to_owned()),
        "what the node answers the run is said as it was"
    );
    assert!(
        !home.path().join("ran-here").exists(),
        "nothing ran where the session stands"
    );
}

// The new road adds no way to fail: a worker socket that refuses to
// list the machines, as one from before it listed them does, or lists
// none, or answers what is no list, or hangs up, is asked the run as
// it was, and the run is refused or run in the node's own words.
#[test]
fn a_worker_socket_that_lists_no_machines_is_asked_the_run_as_before() {
    let lists_none = [
        r#"{"Err":"no such ask: unknown variant `Machines`"}"#,
        r#"{"Ok":{"Machines":[]}}"#,
        r#"{"Ok":"Noted"}"#,
        "no line of JSON",
        "",
    ];
    for machines in lists_none {
        let (home, worker, asks) = held(machines);

        let ran = run(
            home.path(),
            &worker,
            &["--need", "machine=osprey", "--", "touch", "ran-here"],
        )
        .output()
        .expect("mycelium runs");

        assert_eq!(
            asked(&asks),
            [json!("Machines"), a_run_of(&["touch", "ran-here"])],
            "answered {machines:?}, the run is asked of the node as it was"
        );
        assert_eq!(
            (ran.status.code(), err(&ran)),
            (Some(255), "mycelium: osprey takes no run now\n".to_owned()),
            "answered {machines:?}, the node's answer to the run is said as it was"
        );
        assert!(
            !home.path().join("ran-here").exists(),
            "answered {machines:?}, nothing ran here"
        );
    }
}

// A child gives a command and nothing else. A run that says the
// cores it needs, a commit to run at, that its code is a stranger's,
// or that it is laid to outlive its asker is the node's to give or
// refuse, which counts it, lays it, fences it and keeps its record;
// so each is asked of the node as it was, the machine never asked
// after, though it names the machine its session is on. One fed its
// asker's input asks nothing, as before.
#[test]
fn a_run_of_its_own_machine_that_a_child_cant_give_whole_is_asked_of_the_node_as_before() {
    let (home, worker, asks) = held(ON_OSPREY);
    let plain = run(
        home.path(),
        &worker,
        &["--need", "machine=osprey", "--", "touch", "ran-here"],
    )
    .output()
    .expect("mycelium runs");
    assert!(
        plain.status.success() && home.path().join("ran-here").exists(),
        "a command alone runs here: {}",
        err(&plain)
    );

    let commit = "nest@0123456789abcdef0123456789abcdef01234567";
    let more: [(&[&str], &str); 5] = [
        (&["--need", "cores=4"], "cores"),
        (&["--commit", commit], "commit"),
        (&["--stranger"], "stranger"),
        (&["--lay"], "laid"),
        (&["--lay", "--life", "60", "--word", "once"], "laid"),
    ];
    for (said, key) in more {
        let (home, worker, asks) = held(ON_OSPREY);
        let words = [
            &["--need", "machine=osprey"][..],
            said,
            &["--", "touch", "ran-here"],
        ];

        let ran = run(home.path(), &worker, &words.concat())
            .output()
            .expect("mycelium runs");

        let asked = asked(&asks);
        assert_eq!(
            asked.len(),
            1,
            "{said:?} is asked once, of the node: {asked:?}"
        );
        assert_eq!(
            (
                asked[0]["Run"]["on"].clone(),
                asked[0]["Run"][key].is_null()
            ),
            (json!("osprey"), false),
            "{said:?} is asked as a run of osprey that says its {key}: {asked:?}"
        );
        assert_eq!(ran.status.code(), Some(255), "{said:?}: {}", err(&ran));
        assert!(
            !home.path().join("ran-here").exists(),
            "{said:?}: nothing ran here"
        );
    }

    let fed = run(
        home.path(),
        &worker,
        &[
            "--input",
            "--need",
            "machine=osprey",
            "--",
            "touch",
            "fed-here",
        ],
    )
    .output()
    .expect("mycelium runs");
    assert_eq!(
        (fed.status.code(), asked(&asks).len()),
        (Some(255), 1),
        "a fed run asks nothing more of the socket, and didn't run: {}",
        err(&fed)
    );
    assert!(
        !home.path().join("fed-here").exists(),
        "a fed run ran nothing here"
    );
}

// A run here ends as a run on another machine does: one a signal
// ended ends as 128 and the signal, and one that couldn't start says
// so in the words a node says it in and ends 255, with no run asked.
#[test]
fn a_run_here_ends_as_its_command_ended_and_one_that_cant_start_says_so() {
    let (home, worker, asks) = held(ON_OSPREY);

    let killed = run(
        home.path(),
        &worker,
        &[
            "--need",
            "machine=osprey",
            "--",
            "sh",
            "-c",
            "kill -TERM $$",
        ],
    )
    .output()
    .expect("mycelium runs");
    let missing = run(
        home.path(),
        &worker,
        &["--need", "machine=osprey", "--", "/no/such/program"],
    )
    .output()
    .expect("mycelium runs");

    assert_eq!(
        (killed.status.code(), err(&killed)),
        (Some(143), String::new()),
        "a command a signal ended ends as 128 and that signal, nothing said"
    );
    assert_eq!(
        (missing.status.code(), out(&missing)),
        (Some(255), String::new()),
        "a command that couldn't start ends as a run that didn't run"
    );
    assert!(
        err(&missing).starts_with("mycelium: it didn't start: "),
        "and says so as a node does: {}",
        err(&missing)
    );
    assert_eq!(
        asked(&asks),
        [json!("Machines"), json!("Machines")],
        "neither asked the node a run"
    );
}

/// Whether the process `pid` is there still, as `kill -0` says.
fn lives(pid: &str) -> bool {
    Command::new("kill")
        .args(["-0", pid])
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

// Stopping the command stops the run, as it stops a run on another
// machine: asked to end, it ends what it started and all that
// started, and then ends itself as one that signal ended.
#[test]
fn a_run_here_is_stopped_with_all_it_started_when_the_command_is_stopped() {
    let (home, worker, _asks) = held(ON_OSPREY);
    // What it started is named last and all at once, so once that
    // name is there both files are whole.
    let script = "echo $$ > leader; sleep 600 & echo $! > naming; mv naming started; wait";
    let mut running = run(
        home.path(),
        &worker,
        &["--need", "machine=osprey", "--", "sh", "-c", script],
    )
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()
    .expect("mycelium starts");
    process::made(home.path(), &home.path().join("started"), PATIENCE);
    let pid = |name: &str| {
        let said = fs::read_to_string(home.path().join(name)).expect("the command wrote it");
        said.trim().to_owned()
    };
    let (leader, started) = (pid("leader"), pid("started"));
    assert!(
        lives(&leader) && lives(&started),
        "the command runs here, with what it started"
    );

    let stopped = Command::new("kill")
        .args(["-TERM", &running.id().to_string()])
        .status();
    assert!(
        stopped.is_ok_and(|status| status.success()),
        "it is asked to stop"
    );
    let ended = running.wait().expect("the command ends");

    assert_eq!(ended.code(), Some(143), "it ends as one the signal ended");
    assert!(
        !lives(&leader) && !lives(&started),
        "what it ran, and what that started, ended with it"
    );
}
