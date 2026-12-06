//! `mycelium sprout` as its own process: asked from a home folder, or
//! told to begin in one, it refuses before asking the node anything, so
//! no session is started where it would have none of its repository's
//! skills. Its home is a checkout here, as a home kept in git is, since
//! that is when a home could pass for a repository. Asked of a node
//! standing in, it says what its seed left out only where that node is
//! from before `"Sprout"`, and only once the session started.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex, mpsc};

/// A home kept in git, with a folder of notes in it that isn't a
/// repository of its own.
fn home_in_git() -> tempfile::TempDir {
    let home = tempfile::tempdir().expect("a home");
    std::fs::create_dir(home.path().join(".git")).expect("home in git");
    std::fs::create_dir(home.path().join("notes")).expect("a folder in home");
    home
}

/// `mycelium sprout` run from `cwd` with `args`, its home `home` and its
/// node's socket where no node listens.
fn sprout(home: &Path, cwd: &Path, args: &[&str]) -> (bool, String) {
    sprout_asking(home, &home.join("no-node.sock"), cwd, args)
}

/// `mycelium sprout` run from `cwd` with `args`, its home `home` and its
/// node's socket `socket`: whether it went well, and what it said of it.
fn sprout_asking(home: &Path, socket: &Path, cwd: &Path, args: &[&str]) -> (bool, String) {
    let ran = sprout_ran(home, socket, cwd, args);
    (
        ran.status.success(),
        String::from_utf8_lossy(&ran.stderr).into_owned(),
    )
}

/// As [`sprout_asking`], with all it printed.
fn sprout_ran(home: &Path, socket: &Path, cwd: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "--socket"])
        .arg(socket)
        .arg("sprout")
        .args(args)
        .current_dir(cwd)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        // Told no worker socket, though the tests' own shell may be, as
        // on a room: a socket named is the one asked whatever is told,
        // and these tests say nothing of that. Nor the agents' runtime
        // folder a session at home is told, which is read ahead of the
        // one set here.
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("AGENTS_RUNTIME_DIR")
        .output()
        .expect("mycelium runs")
}

#[test]
fn a_sprout_from_home_or_a_folder_in_it_asks_which_repository() {
    let home = home_in_git();
    for cwd in [home.path().to_owned(), home.path().join("notes")] {
        let (ran, said) = sprout(home.path(), &cwd, &["make", "tea"]);
        assert!(!ran, "it refused from {}: {said}", cwd.display());
        assert!(
            said.contains("--in <folder or place>"),
            "it says what to name, not that the node is away: {said}"
        );
    }
}

#[test]
fn a_home_folder_named_is_refused_however_it_is_spelled() {
    let home = home_in_git();
    let notes = home.path().join("notes");
    let whole = home.path().to_str().expect("a home said in words");
    for named in [whole, "..", "../notes/.."] {
        let (ran, said) = sprout(home.path(), &notes, &["--in", named, "make", "tea"]);
        assert!(!ran, "it refused {named}: {said}");
        assert!(
            said.contains("home folder"),
            "it says why for {named}: {said}"
        );
    }
}

/// A sprout `--on` another machine is that machine's node's to judge, so
/// this machine's name, which only a sprout here needs, can't stop it:
/// its node's record of the name unreadable, it goes on to ask the node.
#[test]
fn a_sprout_on_another_machine_needs_no_name_for_this_one() {
    let home = home_in_git();
    let rows = home.path().join("src/rows");
    std::fs::create_dir_all(rows.join(".git")).expect("a checkout");
    let record = home.path().join("s/mycelium/machine");
    std::fs::create_dir_all(&record).expect("a record that can't be read");
    let folder = rows.to_str().expect("a folder said in words");

    let (ran, said) = sprout(
        home.path(),
        &rows,
        &["--on", "tern", "--in", folder, "make", "tea"],
    );

    assert!(!ran, "no node listens: {said}");
    assert!(
        !said.contains("Is a directory"),
        "it asked the node rather than reading this machine's name: {said}"
    );
}

/// How a node standing in answers one ask, given the line it was asked.
type Answer = Box<dyn FnOnce(&str) -> serde_json::Value + Send>;

/// An answer that is `value`, whatever was asked.
fn always(value: serde_json::Value) -> Answer {
    Box::new(move |_| value)
}

/// A node at `socket` answering its asks in turn with `answers`, one ask
/// a connection as the client makes them, keeping each ask it was given.
fn node_answering(socket: &Path, answers: Vec<Answer>) -> Arc<Mutex<Vec<String>>> {
    let listener = UnixListener::bind(socket).expect("the node's socket");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&asked);
    std::thread::spawn(move || {
        for answer in answers {
            let Ok((client, _)) = listener.accept() else {
                return;
            };
            let mut ask = String::new();
            let _ = BufReader::new(&client).read_line(&mut ask);
            let answered = answer(&ask);
            kept.lock().expect("the asks kept").push(ask);
            let _ = writeln!(&client, "{answered}");
        }
    });
    asked
}

/// A checkout in a home whose node records this machine as tern, so a
/// sprout from it is judged here.
fn checkout_on_tern() -> (tempfile::TempDir, std::path::PathBuf) {
    let home = home_in_git();
    let rows = home.path().join("src/rows");
    std::fs::create_dir_all(rows.join(".git")).expect("a checkout");
    let state = home.path().join("s/mycelium");
    std::fs::create_dir_all(&state).expect("the node's state");
    std::fs::write(state.join("machine"), "tern").expect("this machine's name");
    (home, rows)
}

/// Makes the checkout at `rows` a repository that fetches from a remote,
/// as git reads one: its head, its objects and refs, and its origin.
fn fetches(rows: &Path) {
    let git = rows.join(".git");
    for folder in ["objects", "refs/heads"] {
        std::fs::create_dir_all(git.join(folder)).expect("a repository's folders");
    }
    std::fs::write(git.join("HEAD"), "ref: refs/heads/main\n").expect("its head");
    let config = "[core]\n\trepositoryformatversion = 0\n\tbare = false\n\
                  [remote \"origin\"]\n\turl = https://example.com/rows\n";
    std::fs::write(git.join("config"), config).expect("its origin");
}

/// What a node answers a start that started, in `folder`.
fn started_in(folder: &Path) -> Answer {
    always(serde_json::json!({"Ok": {"Started": {
        "machine": "tern",
        "held": "5e55",
        "folder": folder,
        "attach": ["mycelium", "--realm", "work", "attach", "5e55"],
    }}}))
}

/// What a node from before `"Sprout"` answers the line it was asked, made
/// as such a node makes it: serde's own refusal of a request it has no
/// variant for, wrapped as the node wraps any line it can't read
/// (`node::serve`), so a rename of the ask on the wire, or new wording
/// from serde, reaches the fallback here as it would there.
fn as_a_node_before_sprout() -> Answer {
    // The requests of a node from before `"Sprout"`, as far as matters:
    // serde refuses what isn't among them by name.
    #[derive(Debug, serde::Deserialize)]
    enum Old {
        Start,
        Sessions,
    }
    Box::new(|ask: &str| {
        let error = serde_json::from_str::<Old>(ask.trim_end()).expect_err("unknown to it");
        serde_json::json!({"Err": format!("not a request: {error}")})
    })
}

/// The lines of `said` saying what a seed left out, for any reason, as
/// each begins by naming the sprout.
fn left_out_lines(said: &str) -> Vec<&str> {
    said.lines()
        .filter(|line| line.starts_with("mycelium sprout: sprout "))
        .collect()
}

#[test]
fn a_node_from_before_sprout_is_asked_to_start_and_what_the_seed_left_out_is_said() {
    let (home, rows) = checkout_on_tern();
    // Fetching from a remote, so the sprout would be placed, and only its
    // asking of a node from before Sprout pins it here.
    fetches(&rows);
    let socket = home.path().join("old.sock");
    let asked = node_answering(&socket, vec![as_a_node_before_sprout(), started_in(&rows)]);

    let (ran, said) = sprout_asking(
        home.path(),
        &socket,
        &rows,
        &["--from", "QEST-20261116-42P0R4", "make", "tea"],
    );

    assert!(ran, "it started: {said}");
    let lines = left_out_lines(&said);
    assert_eq!(lines.len(), 1, "said once: {said}");
    let line = lines[0];
    assert!(
        line.starts_with("mycelium sprout: sprout sprout-"),
        "as the command, naming the sprout: {line}"
    );
    assert!(
        line.contains(" on tern, held as 5e55: its seed leaves out the cell it came from"),
        "naming its machine, its session and why: {line}"
    );
    let asked = asked.lock().expect("the asks kept");
    assert_eq!(asked.len(), 2, "a sprout, then the start it judged");
    assert!(asked[0].starts_with(r#"{"Sprout":"#), "{}", asked[0]);
    assert!(asked[1].starts_with(r#"{"Start":"#), "{}", asked[1]);
    assert!(
        !asked[0].contains(r#""on":"#),
        "the sprout itself names no machine: {}",
        asked[0]
    );
    assert!(
        asked[1].contains(r#""needs":[{"machine":"tern"}]"#),
        "on this machine, as sprouts were then: {}",
        asked[1]
    );
    let id = line
        .strip_prefix("mycelium sprout: sprout ")
        .and_then(|rest| rest.split_once(' '))
        .map(|(id, _)| id)
        .expect("the sprout's id");
    assert!(
        asked[1].contains(id),
        "the id named is the one its seed was sent with: {id} in {}",
        asked[1]
    );
}

#[test]
fn a_start_an_old_node_refuses_says_nothing_of_what_was_left_out() {
    let (home, rows) = checkout_on_tern();
    let socket = home.path().join("old.sock");
    let refused = always(serde_json::json!({"Err": "no room on tern"}));
    let _asked = node_answering(&socket, vec![as_a_node_before_sprout(), refused]);

    let (ran, said) = sprout_asking(
        home.path(),
        &socket,
        &rows,
        &["--from", "QEST-20261116-42P0R4", "make", "tea"],
    );

    assert!(!ran, "it was refused: {said}");
    assert!(said.contains("no room on tern"), "saying why: {said}");
    assert_eq!(left_out_lines(&said), Vec::<&str>::new(), "{said}");
}

/// A node of now makes the seed and its own id, so what the seed left
/// out is the node's to log (tested with the node's own sprout), and the
/// command, whose id was never sent, says none of it.
#[test]
fn the_command_says_nothing_left_out_where_a_node_of_now_answers() {
    let (home, rows) = checkout_on_tern();
    let socket = home.path().join("now.sock");
    let asked = node_answering(&socket, vec![started_in(&rows)]);

    let (ran, said) = sprout_asking(
        home.path(),
        &socket,
        &rows,
        &["--from", "QEST-20261116-42P0R4", "make", "tea"],
    );

    assert!(ran, "it started: {said}");
    assert_eq!(left_out_lines(&said), Vec::<&str>::new(), "{said}");
    assert_eq!(asked.lock().expect("the asks kept").len(), 1, "one ask");
}

#[test]
fn a_cell_it_came_from_that_isnt_one_is_refused() {
    let home = home_in_git();
    let (ran, said) = sprout(
        home.path(),
        home.path(),
        &["--from", "X; rm -rf ~", "make", "tea"],
    );
    assert!(!ran, "it refused: {said}");
    assert!(said.contains("isn't a cell"), "it says why: {said}");
}

/// A socket named is the node a sprout asks, whatever worker socket its
/// shell was told: only a sprout that names none, where no node's own
/// socket is there, goes below the hold it is asked from.
#[test]
fn a_sprout_asks_the_socket_it_names_not_the_worker_socket_it_was_told() {
    // Proves a sprout naming no socket, where no node's own is there,
    // asks the worker socket its shell was told, once, and one naming a
    // socket where no node listens fails there and asks the worker
    // socket nothing more. These tests, run from a room's lane on
    // 4 December 2026, named such a socket and asked the room's live
    // node to start sessions (LHUSRO 2003e452).
    let (home, rows) = checkout_on_tern();
    let worker = home.path().join("worker.sock");
    let refusing = || always(serde_json::json!({"Err": "asked of the worker socket"}));
    let asked = node_answering(&worker, vec![refusing(), refusing()]);
    let sprout = |named: Option<&Path>| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
        command.args(["--realm", "work"]);
        if let Some(socket) = named {
            command.arg("--socket").arg(socket);
        }
        let ran = command
            .args(["sprout", "make", "tea"])
            .current_dir(&rows)
            .env("HOME", home.path())
            .env("XDG_RUNTIME_DIR", home.path().join("r"))
            .env("XDG_STATE_HOME", home.path().join("s"))
            .env("MYCELIUM_WORKER_SOCKET", &worker)
            .env("MYCELIUM_REALM", "work")
            .env_remove("AGENTS_RUNTIME_DIR")
            .output()
            .expect("mycelium runs");
        let said = String::from_utf8_lossy(&ran.stderr).into_owned();
        (ran.status.success(), said)
    };
    let asks = || asked.lock().expect("the asks kept").clone();

    let (ran, said) = sprout(None);
    assert!(!ran, "the worker socket refused it: {said}");
    assert!(
        said.contains("asked of the worker socket"),
        "naming no socket, it asked the worker socket: {said}"
    );
    let below = asks();
    assert_eq!(below.len(), 1, "asked once: {below:?}");
    assert!(below[0].contains("\"Sprout\""), "a sprout: {below:?}");

    let nowhere = home.path().join("no-node.sock");
    let (ran, said) = sprout(Some(&nowhere));
    assert!(!ran, "no node listens where it named: {said}");
    assert!(
        said.contains("no-node.sock"),
        "it asked the socket it named: {said}"
    );
    assert_eq!(
        asks(),
        below,
        "the worker socket was asked nothing more: {said}"
    );
}

/// On a room a seat names a room beside its own with `--on` and the
/// zone that room cuts a tree for with `--in`: both go to the worker
/// socket its shell was told, which judges them, and no folder of
/// this machine's goes with them. A need, a cell, a model or a join
/// named is still refused here and asks nothing.
#[test]
fn a_sprout_below_names_a_room_beside_and_its_zone_to_the_worker_socket() {
    let (home, rows) = checkout_on_tern();
    let worker = home.path().join("worker.sock");
    let refusing = || always(serde_json::json!({"Err": "asked of the worker socket"}));
    let asked = node_answering(&worker, vec![refusing(), refusing(), refusing()]);
    let sprout = |named: &[&str]| {
        let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
            .args(["--realm", "work", "sprout"])
            .args(named)
            .args(["make", "tea"])
            .current_dir(&rows)
            .env("HOME", home.path())
            .env("XDG_RUNTIME_DIR", home.path().join("r"))
            .env("XDG_STATE_HOME", home.path().join("s"))
            .env("MYCELIUM_WORKER_SOCKET", &worker)
            .env("MYCELIUM_REALM", "work")
            .env_remove("AGENTS_RUNTIME_DIR")
            .output()
            .expect("mycelium runs");
        let said = String::from_utf8_lossy(&ran.stderr).into_owned();
        (ran.status.success(), said)
    };
    let asks = || -> Vec<serde_json::Value> {
        let lines = asked.lock().expect("the asks kept").clone();
        lines
            .iter()
            .map(|line| {
                let mut ask: serde_json::Value =
                    serde_json::from_str(line).expect("an ask is JSON");
                // Each goes under a fresh name, which the test after
                // this one holds.
                if let Some(sprout) = ask["Sprout"].as_object_mut() {
                    sprout.remove("once");
                }
                ask
            })
            .collect()
    };
    let beside = |zone: serde_json::Value| serde_json::json!({"Sprout": {"words": ["make", "tea"], "on": "wren", "zone": zone}});

    for zone in ["//areas/rows", "areas/rows"] {
        let (ran, said) = sprout(&["--on", "wren", "--in", zone]);
        assert!(
            !ran && said.contains("asked of the worker socket"),
            "{zone}: the worker socket is asked, and judges the room: {said}"
        );
    }
    let (ran, said) = sprout(&["--on", "wren"]);
    assert!(
        !ran && said.contains("asked of the worker socket"),
        "naming no zone, it is the node's to refuse: {said}"
    );
    assert_eq!(
        asks(),
        [
            beside("areas/rows".into()),
            beside("areas/rows".into()),
            beside(serde_json::Value::Null)
        ],
        "the room and its zone as named, a zone's `//` taken off, and no folder"
    );

    for more in [
        &["--need", "cloud"][..],
        &["--from", "4UHC5Q"],
        &["--model", "anthropic/claude-fable-5-2"],
        &["--join"],
    ] {
        let named = [&["--on", "wren", "--in", "areas/rows"], more].concat();
        let (ran, said) = sprout(&named);
        assert!(
            !ran && said.contains("--on alone"),
            "{more:?} is refused here: {said}"
        );
    }
    // A zone is plain words, so one that isn't text is refused here
    // rather than sent as a name the room would cut nothing for.
    let no_text = std::ffi::OsStr::from_bytes(b"areas/\xffrows");
    let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "sprout", "--on", "wren", "--in"])
        .arg(no_text)
        .args(["make", "tea"])
        .current_dir(&rows)
        .env("HOME", home.path())
        .env("XDG_RUNTIME_DIR", home.path().join("r"))
        .env("XDG_STATE_HOME", home.path().join("s"))
        .env("MYCELIUM_WORKER_SOCKET", &worker)
        .env("MYCELIUM_REALM", "work")
        .env_remove("AGENTS_RUNTIME_DIR")
        .output()
        .expect("mycelium runs");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !ran.status.success() && said.contains("isn't text"),
        "a zone that isn't text is refused here: {said}"
    );
    assert_eq!(asks().len(), 3, "and the worker socket is asked no more");
}

/// `mycelium sprout` with `named` then its words, to ask from `cwd` as
/// a worker's session told the worker socket `worker` and reaching no
/// node's own; or, told none, as the person, whose node's own socket
/// isn't there.
fn worker_sprout(home: &Path, cwd: &Path, worker: Option<&Path>, named: &[&str]) -> Command {
    let mut sprout = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    match worker {
        Some(worker) => sprout.env("MYCELIUM_WORKER_SOCKET", worker),
        None => sprout.env_remove("MYCELIUM_WORKER_SOCKET"),
    };
    sprout
        .args(["--realm", "work", "sprout"])
        .args(named)
        .args(["make", "tea"])
        .current_dir(cwd)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env("MYCELIUM_REALM", "work")
        .env_remove("AGENTS_RUNTIME_DIR");
    sprout
}

/// What [`worker_sprout`] said and whether it ran well.
fn worker_sprouts(
    home: &Path,
    cwd: &Path,
    worker: Option<&Path>,
    named: &[&str],
) -> (bool, String) {
    let ran = worker_sprout(home, cwd, worker, named)
        .output()
        .expect("mycelium runs");
    let said = String::from_utf8_lossy(&ran.stderr).into_owned();
    (ran.status.success(), said)
}

/// A node at `socket` that answers nothing: it takes each ask in turn,
/// gives it on the first channel, and keeps its connection open until
/// a word comes on the second, then hangs up.
fn node_answering_nothing(socket: &Path) -> (mpsc::Receiver<String>, mpsc::Sender<()>) {
    let listener = UnixListener::bind(socket).expect("the node's socket");
    let (asks, asked) = mpsc::channel();
    let (hangs_up, hung_up) = mpsc::channel();
    std::thread::spawn(move || {
        while let Ok((client, _)) = listener.accept() {
            let mut ask = String::new();
            let _ = BufReader::new(&client).read_line(&mut ask);
            if asks.send(ask).is_err() || hung_up.recv().is_err() {
                return;
            }
        }
    });
    (asked, hangs_up)
}

/// The name the ask on `line` goes under.
fn name_of(line: &str) -> String {
    let ask: serde_json::Value = serde_json::from_str(line).expect("an ask is JSON");
    let name = ask["Sprout"]["once"].as_str().expect("a name");
    name.to_owned()
}

// Council, 6 December 2026 (F1, F11, F16, F23 on #1192): the fresh name
// a sprout beside goes under was said only where the command heard a
// refusal, so a seat whose harness gave up on the command first never
// learned it, and asking again began a second lane. So the command
// says a name of its own making before it asks.
#[test]
fn a_sprout_beside_cut_short_has_said_the_name_it_asks_under() {
    let (home, rows) = checkout_on_tern();
    let worker = home.path().join("worker.sock");
    let (asked, hangs_up) = node_answering_nothing(&worker);
    let beside = ["--on", "wren", "--in", "areas/rows"];
    let mut asking = worker_sprout(home.path(), &rows, Some(&worker), &beside)
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("mycelium runs");
    let waits = std::time::Duration::from_secs(120);
    let ask = asked.recv_timeout(waits).expect("it asks the node");
    // Its caller gives up on it, the ask unanswered.
    asking.kill().expect("it is cut short");
    let cut_short = asking.wait_with_output().expect("it ends");
    let said = String::from_utf8_lossy(&cut_short.stderr);
    let name = name_of(&ask);
    assert!(
        said.contains(&format!("--once {name}")),
        "the name was said before the ask, so one cut short knows it: {said}"
    );
    // Pinned by hand, not red before the name: a node that hangs up
    // with no answer is said so, with the name; and a name the caller
    // gave is its own to know, so nothing is said of it before the ask.
    hangs_up.send(()).expect("the node hangs up on the first");
    hangs_up.send(()).expect("and on the next");
    let (ran, said) = worker_sprouts(home.path(), &rows, Some(&worker), &beside);
    let name = name_of(&asked.recv_timeout(waits).expect("it asks the node"));
    let last = said.lines().next_back().unwrap_or_default();
    assert!(
        !ran && last.contains("no answer") && last.contains(&format!("--once {name}")),
        "a node that hangs up is said so, with the name to ask again under: {said}"
    );
    hangs_up.send(()).expect("and on the last");
    let mine = [&beside[..], &["--once", "01J-mine"]].concat();
    let (_, said) = worker_sprouts(home.path(), &rows, Some(&worker), &mine);
    assert_eq!(
        said.matches("01J-mine").count(),
        1,
        "a name it was given is said where the ask failed, and only there: {said}"
    );
}

// Council, 6 December 2026 (F23, F49 on #1165): a seat that heard no
// answer to a sprout on a room beside asked again, and the second ask
// began a second lane. So it goes under a name, the one `--once`
// says or a fresh one of this command's own, and where it fails the
// name is said, so asking again under it joins the lane that began.
#[test]
fn a_sprout_beside_goes_under_a_name_said_where_it_fails() {
    let (home, rows) = checkout_on_tern();
    let worker = home.path().join("worker.sock");
    let refusing = || always(serde_json::json!({"Err": "asked of the worker socket"}));
    let answers = vec![refusing(), refusing(), refusing(), refusing()];
    let asked = node_answering(&worker, answers);
    let worker = Some(worker.as_path());
    let beside = ["--on", "wren", "--in", "areas/rows"];
    let mine = [&beside[..], &["--once", "01J-mine"]].concat();
    let (ran, said) = worker_sprouts(home.path(), &rows, worker, &mine);
    assert!(
        !ran && said.contains("asked of the worker socket") && said.contains("--once 01J-mine"),
        "the node's refusal, and the name to ask again under: {said}"
    );
    let (_, first) = worker_sprouts(home.path(), &rows, worker, &beside);
    let (_, second) = worker_sprouts(home.path(), &rows, worker, &beside);
    let asks: Vec<serde_json::Value> = asked
        .lock()
        .expect("the asks kept")
        .iter()
        .map(|line| serde_json::from_str(line).expect("an ask is JSON"))
        .collect();
    let names: Vec<&str> = asks
        .iter()
        .map(|ask| ask["Sprout"]["once"].as_str().expect("a name"))
        .collect();
    let [given, one, another] = names.as_slice() else {
        panic!("three asks, each under a name: {asks:?}");
    };
    assert_eq!(*given, "01J-mine", "the name it was given");
    assert!(
        one != another
            && [one, another]
                .iter()
                .all(|name| (1..=64).contains(&name.len())),
        "a fresh name each ask where none is given, one a start takes: {names:?}"
    );
    let where_refused = |said: &str, name: &str| {
        said.lines().any(|line| {
            line.contains("asked of the worker socket") && line.contains(&format!("--once {name}"))
        })
    };
    assert!(
        where_refused(&first, one) && where_refused(&second, another),
        "each said where its ask failed: {first} {second}"
    );
    // A lane below its own hold begins here at once, under no name.
    let (ran, said) = worker_sprouts(home.path(), &rows, worker, &["--once", "01J-mine"]);
    assert!(
        !ran && said.contains("--on <"),
        "a name with no room beside is refused here: {said}"
    );
    assert_eq!(
        asked.lock().expect("the asks kept").len(),
        3,
        "and asks nothing"
    );
    // Pinned by hand, not red before the name: a refusal printed as
    // JSON says the name beside it all the same, and the person's own
    // sprout, asked of the node's own socket, takes none.
    let as_json = [&mine[..], &["-o", "json"]].concat();
    let (_, said) = worker_sprouts(home.path(), &rows, worker, &as_json);
    assert!(
        said.contains("asked under the name 01J-mine"),
        "the name beside a refusal printed as JSON: {said}"
    );
    let (ran, said) = worker_sprouts(home.path(), &rows, None, &mine);
    assert!(
        !ran && said.contains("--once names a sprout a worker's session asks"),
        "the person's sprout takes no name: {said}"
    );
}

// KP0L6A 1997422e, read on a proof room on 6 December 2026: a sprout
// `--on` a room, said from within a zone of a tree with `--in` that
// zone's path, as a seat names a zone, was told to work in the zone's
// path twice over, and the room, asked to cut a tree with that, cut
// none, so its lane ran in its sessions' home. The folder was made
// whole from where the command stood, which ended in it already, so
// it named it twice over, where no folder is. That is refused now
// before the node is asked anything, as a folder that isn't here is
// for a sprout judged here. A folder said from elsewhere that this
// machine lacks is left to the machine the sprout goes to, as it was
// (our council, F1).
#[test]
fn a_folder_said_from_where_it_stands_that_isnt_there_is_refused_and_nothing_asked() {
    let (home, rows) = checkout_on_tern();
    let zone = rows.join("areas/rows");
    std::fs::create_dir_all(&zone).expect("a zone of the checkout");
    let socket = home.path().join("now.sock");
    let asked = node_answering(&socket, vec![started_in(&zone), started_in(&zone)]);
    let named = ["--on", "wren", "--in", "areas/rows", "make", "tea"];

    let (ran, said) = sprout_asking(home.path(), &socket, &zone, &named);

    assert!(!ran, "said from the zone it names, it is refused: {said}");
    // By its end alone: a temporary folder may lie behind a link.
    let twice = "areas/rows/areas/rows isn't a folder here: --in areas/rows was said from";
    assert!(
        said.contains(twice),
        "it says the folder it made of it: {said}"
    );
    // Printed as the node answers a refusal, where that is asked for.
    let as_json = [&named[..], &["-o", "json"]].concat();
    let printed = sprout_ran(home.path(), &socket, &zone, &as_json);
    let printed = String::from_utf8_lossy(&printed.stdout).into_owned();
    assert!(
        printed.contains("\"Refused\"") && printed.contains("\"not_here\""),
        "as JSON it is the refusal of a folder that isn't here: {printed}"
    );
    assert_eq!(
        asked.lock().expect("the asks kept").len(),
        0,
        "and the node is asked nothing"
    );

    // A folder this machine lacks, said from where it isn't said twice
    // over, is the other machine's to know.
    let elsewhere = ["--on", "wren", "--in", "areas/cells", "make", "tea"];
    let (ran, said) = sprout_asking(home.path(), &socket, &rows, &elsewhere);
    assert!(
        ran,
        "one only the other machine may have is asked of it: {said}"
    );
    // Said from the tree's top it names the zone, and the node is asked.
    let (ran, said) = sprout_asking(home.path(), &socket, &rows, &named);
    assert!(ran, "said from the top, it starts: {said}");
    let asks = asked.lock().expect("the asks kept");
    assert_eq!(asks.len(), 2, "an ask each");
    assert!(
        asks[0].contains("areas/cells"),
        "of the folder this machine lacks: {}",
        asks[0]
    );
    assert!(
        asks[1].contains("areas/rows") && !asks[1].contains("areas/rows/areas/rows"),
        "of the zone once: {}",
        asks[1]
    );
}

/// On a room a seat ends the lane its cell sprouted beside by the id
/// its sprout was answered: no node's own socket is there, so the end
/// goes to the worker socket its shell was told, which judges whose
/// lane it is. What a tree holds is said only of a hold an ended
/// starter left, which that socket ends none of, so it is refused here
/// and nothing is asked.
#[test]
fn a_seats_end_of_a_hold_asks_the_worker_socket_to_end_what_its_cell_sprouted_beside() {
    let (home, rows) = checkout_on_tern();
    let worker = home.path().join("worker.sock");
    let ended = serde_json::json!({"Ok": {"Ended": {"machine": "wren", "held": "3e3e3e3e",
                                                    "ending": "gently"}}});
    let refusing = always(serde_json::json!({"Err": "asked of the worker socket"}));
    let asked = node_answering(&worker, vec![always(ended.clone()), refusing]);
    let end = |named: &[&str]| {
        let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
            .args(["--realm", "work", "holds"])
            .args(named)
            .current_dir(&rows)
            .env("HOME", home.path())
            .env("XDG_RUNTIME_DIR", home.path().join("r"))
            .env("XDG_STATE_HOME", home.path().join("s"))
            .env("MYCELIUM_WORKER_SOCKET", &worker)
            .env("MYCELIUM_REALM", "work")
            .env_remove("AGENTS_RUNTIME_DIR")
            .output()
            .expect("mycelium runs");
        let said = String::from_utf8_lossy(&ran.stderr).into_owned();
        let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
        (ran.status.success(), printed, said)
    };

    let (ran, printed, said) = end(&["3e3e3e3e", "end"]);
    assert!(ran, "the worker socket's answer ends it well: {said}");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&printed).expect("its answer is JSON"),
        ended,
        "printed as the node answered"
    );
    let (ran, _, said) = end(&["0a0a0a0a", "end"]);
    assert!(
        !ran && said.contains("asked of the worker socket"),
        "a refusal is the node's, and fails: {said}"
    );
    let (ran, _, said) = end(&["3e3e3e3e", "end", "--tree", "clean"]);
    assert!(
        !ran && said.contains("with no --tree"),
        "what a tree holds is refused here: {said}"
    );
    let asks: Vec<serde_json::Value> = asked
        .lock()
        .expect("the asks kept")
        .iter()
        .map(|line| serde_json::from_str(line).expect("an ask is JSON"))
        .collect();
    assert_eq!(
        asks,
        [
            serde_json::json!({"EndStarted": {"held": "3e3e3e3e"}}),
            serde_json::json!({"EndStarted": {"held": "0a0a0a0a"}}),
        ],
        "each names its hold and nothing else, and the third asks nothing"
    );
}
