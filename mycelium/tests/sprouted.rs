//! `mycelium sprout` as its own process: told to begin in a home folder,
//! it refuses before asking the node anything, so no session is started
//! where it would have none of its repository's skills; asked from one
//! with no place named, it says it begins with no repository and goes on
//! to ask. Its home is a checkout here, as a home kept in git is, since
//! that is when a home could pass for a repository. Asked of a node
//! standing in, it says what its seed left out only where that node is
//! from before `"Sprout"`, and only once the session started.

use std::io::{BufRead, BufReader};
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::Command;
use std::sync::{Mutex, mpsc};

mod sprout;

use sprout::{
    Answer, always, checkout_on_tern, home_in_git, node_answering, worker_sprout, worker_sprouts,
};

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
        // on an agents' machine: a socket named is the one asked whatever
        // is told, and these tests say nothing of that. Nor the agents'
        // runtime folder a session at home is told, which is read ahead of
        // the one set here. Nor what the tests' own machine declares.
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("AGENTS_RUNTIME_DIR")
        .env_remove("XDG_CONFIG_HOME")
        .output()
        .expect("mycelium runs")
}

// Until 11 December 2026 such a sprout was refused before the node
// was asked, told to name a folder or a place. No node listens here,
// so that it went on to ask one is read in what it says of the node.
#[test]
fn a_sprout_from_home_or_a_folder_in_it_says_it_begins_with_none_and_asks_its_node() {
    let home = home_in_git();
    for cwd in [home.path().to_owned(), home.path().join("notes")] {
        let (ran, said) = sprout(home.path(), &cwd, &["make", "tea"]);
        let from = cwd.display();
        assert!(
            said.contains("asked from no repository, so it begins with none"),
            "from {from} it says where it begins, having named no place: {said}"
        );
        assert!(
            !said.contains("--in <folder or place>"),
            "from {from} it is told to name nothing: {said}"
        );
        assert!(
            !ran && said.contains("no node answers"),
            "from {from} it went on to ask its node, where none listens: {said}"
        );
    }
}

// A link on a repository checked out nowhere here gave no place, and
// the sprout said only that it named none. It says what its link leads
// to, so its asker reads why the link gave it no place. The link spells
// its owner with a capital, so what is read is never the link's words.
#[test]
fn a_sprout_by_a_link_no_checkout_here_is_of_says_what_its_link_leads_to() {
    let home = home_in_git();
    let link = "https://example.com/Harbour/skiff/pull/7";
    for words in [&[link][..], &["review", link][..]] {
        let (ran, said) = sprout(home.path(), home.path(), words);
        assert!(
            said.contains(
                "no checkout here is of example.com/harbour/skiff, where its link leads, \
                 so it begins with none"
            ),
            "asked {words:?} it says why its link gave it no place: {said}"
        );
        assert!(
            !said.contains("it names no place"),
            "asked {words:?} it says so once, in one line: {said}"
        );
        assert!(
            !ran && said.contains("no node answers"),
            "asked {words:?} it went on to ask its node, where none listens: {said}"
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
    // One that opens with a dash would read as a flag in the command
    // its lane is told to run, so it is no cell either.
    let (ran, said) = sprout(home.path(), home.path(), &["--from=--how", "make", "tea"]);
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

/// On an agents' machine a session names a machine beside its own with
/// `--on` and the zone that machine cuts a tree for with `--in`: both go to
/// the worker socket its shell was told, which judges them, and no folder
/// of this machine's goes with them.
#[test]
fn a_sprout_below_names_a_machine_beside_and_its_zone_to_the_worker_socket() {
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

    for zone in ["//banks/rows", "banks/rows"] {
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
            beside("banks/rows".into()),
            beside("banks/rows".into()),
            beside(serde_json::Value::Null)
        ],
        "the room and its zone as named, a zone's `//` taken off, and no folder"
    );

    // A zone is plain words, so one that isn't text is refused here
    // rather than sent as a name the machine would cut nothing for.
    let no_text = std::ffi::OsStr::from_bytes(b"banks/\xffrows");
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
    let beside = ["--on", "wren", "--in", "banks/rows"];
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
    // gave is said before the ask as one of the command's own is.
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
    let (first, last) = (said.lines().next(), said.lines().next_back());
    assert!(
        first.is_some_and(|line| line.contains("under the name 01J-mine"))
            && last.is_some_and(|line| line.contains("no answer; if it began all the same"))
            && last.is_some_and(|line| line.ends_with("--once 01J-mine joins it")),
        "a name it was given is not said before the ask and again where the ask failed: {said}"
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
    let beside = ["--on", "wren", "--in", "banks/rows"];
    // A lane below its own hold goes under a name only where one is
    // given, which `sprouted_named.rs` holds.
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
    // Pinned by hand, not red before the name: a refusal printed as
    // JSON fails as it does in words, the name said where it fails.
    let as_json = [&mine[..], &["-o", "json"]].concat();
    let (ran, said) = worker_sprouts(home.path(), &rows, worker, &as_json);
    assert!(
        !ran && said
            .trim_end()
            .ends_with("asking again with --once 01J-mine joins it"),
        "a refusal printed as JSON fails, the name to ask again under said last: {said}"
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
    let zone = rows.join("banks/rows");
    std::fs::create_dir_all(&zone).expect("a zone of the checkout");
    let socket = home.path().join("now.sock");
    let asked = node_answering(&socket, vec![started_in(&zone), started_in(&zone)]);
    let named = ["--on", "wren", "--in", "banks/rows", "make", "tea"];

    let (ran, said) = sprout_asking(home.path(), &socket, &zone, &named);

    assert!(!ran, "said from the zone it names, it is refused: {said}");
    // By its end alone: a temporary folder may lie behind a link.
    let twice = "banks/rows/banks/rows isn't a folder here: --in banks/rows was said from";
    assert!(
        said.contains(twice),
        "it says the folder it made of it: {said}"
    );
    // Printed as the node answers a refusal, where that is asked for.
    let as_json = [&named[..], &["-o", "json"]].concat();
    let ran = sprout_ran(home.path(), &socket, &zone, &as_json);
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    assert!(
        printed.contains("\"Refused\"") && printed.contains("\"not_here\""),
        "as JSON it is the refusal of a folder that isn't here: {printed}"
    );
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !ran.status.success() && said.contains(twice),
        "and it fails as it does in words, saying the folder it made of it: {said}"
    );
    assert_eq!(
        asked.lock().expect("the asks kept").len(),
        0,
        "and the node is asked nothing"
    );

    // A folder this machine lacks, said from where it isn't said twice
    // over, is the other machine's to know.
    let elsewhere = ["--on", "wren", "--in", "banks/cells", "make", "tea"];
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
        asks[0].contains("banks/cells"),
        "of the folder this machine lacks: {}",
        asks[0]
    );
    assert!(
        asks[1].contains("banks/rows") && !asks[1].contains("banks/rows/banks/rows"),
        "of the zone once: {}",
        asks[1]
    );
}

/// On an agents' machine a session ends the lane its cell sprouted beside
/// by the id its sprout was answered: no node's own socket is there, so the
/// end goes to the worker socket its shell was told, which judges whose
/// lane it is. What a tree holds is said only of a hold an ended
/// starter left, which that socket ends none of, so it is refused here
/// and nothing is asked.
#[test]
fn a_sessions_end_of_a_hold_asks_the_worker_socket_to_end_what_its_cell_sprouted_beside() {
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
        !ran && said.contains("--tree is a word of a node's own socket alone"),
        "what a tree holds is refused here, and no ended starter is named: {said}"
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

// The person's sprout of 11 December 2026, typed at a prompt that
// runs no shell, said `--in=~/...` as one word, so its `~` reached
// the command as typed. The command made the folder whole from where
// it stood and so named a folder called `~` there: no rule of that
// machine's named it, it went as it was, and each room asked said it
// had no folder `~/...`. A folder said from `~` is the one in home,
// from wherever it is said, as the node reads a place a launcher says
// so; a worker's session asking below its hold says it the same.
#[test]
fn a_folder_said_from_a_tilde_is_asked_as_the_one_in_home() {
    let (home, rows) = checkout_on_tern();
    let socket = home.path().join("now.sock");
    let asked = node_answering(&socket, vec![started_in(&rows), started_in(&rows)]);
    let worker = home.path().join("worker.sock");
    let refusing = always(serde_json::json!({"Err": "asked of the worker socket"}));
    let below = node_answering(&worker, vec![refusing]);
    let named = ["--need=cloud", "--in=~/src/rows", "make", "tea"];

    for cwd in [home.path().join("notes"), rows.clone()] {
        let (ran, said) = sprout_asking(home.path(), &socket, &cwd, &named);
        assert!(ran, "said from {}, it started: {said}", cwd.display());
    }
    let notes = home.path().join("notes");
    let _ = worker_sprouts(home.path(), &notes, Some(&worker), &["--in=~/src/rows"]);

    let folders = |asks: &Mutex<Vec<String>>| -> Vec<serde_json::Value> {
        asks.lock()
            .expect("the asks kept")
            .iter()
            .map(|line| {
                let ask: serde_json::Value = serde_json::from_str(line).expect("an ask is JSON");
                ask["Sprout"]["folder"].clone()
            })
            .collect()
    };
    let whole = serde_json::json!(rows);
    assert_eq!(
        folders(&asked),
        [whole.clone(), whole.clone()],
        "the node is asked for the folder in home, wherever it was said from"
    );
    assert_eq!(
        folders(&below),
        [whole],
        "and so is the worker socket a session asks below its hold"
    );
}
