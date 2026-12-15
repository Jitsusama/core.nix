//! What a session on a worker reads of what is held, as its own process
//! with no node's socket to open and a folder of holds it may not
//! read: `mycelium holds` and `holds ID` ask the worker socket its node
//! named to it for the record of the hold it runs in, and list after
//! it what the session's own account holds. A hold of that account's
//! that has ended still says how it ended.

use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::{Arc, Mutex};

mod worker;

use worker::on_worker;

/// The record the stand-in's node keeps of the hold its asker runs in.
const OWN: &str = r#"{"id":"5e551011","command":["pi"],"folder":"/basin/trees/own","holder":4141,"pid":4242,"since":"2026-12-08T05:00:00Z"}"#;

/// What a node from before the ask answers it.
const OLDER: &str = r#"{"Err":"not an ask of the worker socket: unknown variant `HeldOwn`, expected one of `Presence`, `Cells`"}"#;

/// A worker socket in `dir` whose node answers every connection's
/// first line `answer`, with each line as it was asked.
fn worker(dir: &Path, answer: String) -> (PathBuf, Arc<Mutex<Vec<String>>>) {
    let path = dir.join("worker.sock");
    let listener = UnixListener::bind(&path).expect("a worker socket");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let heard = Arc::clone(&asked);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut line = String::new();
            let read = BufReader::new(&stream).read_line(&mut line);
            if read.is_ok_and(|read| read > 0) {
                heard.lock().expect("heard").push(line.trim().to_owned());
                let _ = stream.write_all(format!("{answer}\n").as_bytes());
            }
        }
    });
    (path, asked)
}

fn said(output: &[u8]) -> String {
    String::from_utf8_lossy(output).into_owned()
}

// KP0L6A 5b10b930, 8 December 2026, from Q6MSGA's seat proof: a seat's
// `mycelium holds` read no hold of its room's, its own included (rc 0
// and nothing printed; `holds ID` rc 1, "nothing is held as ID"),
// since the folder of holds there is the node's alone.
#[test]
fn a_worker_machines_session_lists_the_hold_it_runs_in() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, asked) = worker(home.path(), format!(r#"{{"Ok":{{"HeldOwn":{OWN}}}}}"#));

    let listed = on_worker(home.path(), &worker, "work", &["holds"], "");
    let why = said(&listed.stderr);
    assert!(listed.status.success(), "it lists: {why}");
    assert_eq!(
        said(&listed.stdout).trim(),
        OWN,
        "its own hold's record, as its node keeps it"
    );

    let one = on_worker(home.path(), &worker, "work", &["holds", "5e551011"], "");
    assert!(one.status.success(), "{}", said(&one.stderr));
    assert_eq!(said(&one.stdout).trim(), OWN, "and by its id");
    assert_eq!(
        *asked.lock().expect("heard"),
        [r#"{"HeldOwn":{}}"#, r#"{"HeldOwn":{}}"#],
        "each asks its node once, naming no hold"
    );

    // Another hold of the worker's is none it reads, and is told which
    // it runs in and where each session's hold is said.
    let other = on_worker(home.path(), &worker, "work", &["holds", "b0b0d1ce"], "");
    let why = said(&other.stderr);
    assert!(
        !other.status.success() && said(&other.stdout).is_empty(),
        "another's is not read: {why}"
    );
    assert!(
        why.contains("5e551011") && why.contains("mycelium sessions"),
        "it says its own, and what says the rest: {why}"
    );
}

// A node from before the ask refuses it. Its session still runs in a
// hold, a node naming its worker socket only to what it began in
// one, so a list of none that ended well would say nothing is held,
// falsely: it says why its own hold is missing and ends refused.
#[test]
fn a_machines_session_whose_node_answers_no_record_and_holds_none_ends_refused() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, _) = worker(home.path(), OLDER.to_owned());

    let listed = on_worker(home.path(), &worker, "work", &["holds"], "");
    let why = said(&listed.stderr);
    assert_eq!(
        (listed.status.code(), said(&listed.stdout)),
        (Some(77), String::new()),
        "with no record of its own and none of its account's it ends refused: {why}"
    );
    assert!(
        why.contains("wasn't read of its node") && why.contains("HeldOwn"),
        "and says why its own hold is missing: {why}"
    );

    let one = on_worker(home.path(), &worker, "work", &["holds", "5e551011"], "");
    let why = said(&one.stderr);
    assert!(!one.status.success(), "its id finds nothing: {why}");
    assert!(why.contains("nothing is held as 5e551011"), "{why}");
}

/// `holds` run under `home` at `worker`, the account's own folder of
/// holds there shut to `mode` for the run and opened again before
/// anything is judged, so the home can be cleared away whatever is
/// found. None where the mode shut it to nobody here, as under root,
/// which reads any folder: the run then judges nothing, and says so
/// aloud, past what a test's run holds back.
fn listed_shut(home: &Path, worker: &Path, mode: u32) -> Option<Output> {
    let held = home.join("mycelium").join("work.held");
    fs::set_permissions(&held, fs::Permissions::from_mode(mode)).expect("its mode");
    let shut = fs::symlink_metadata(held.join(".")).is_err();
    let listed = on_worker(home, worker, "work", &["holds"], "");
    fs::set_permissions(&held, fs::Permissions::from_mode(0o700)).expect("its mode back");
    if !shut {
        let aloud = format!(
            "a_worker_machines_session_whose_own_folder_is_shut_keeps_its_hold_and_ends_refused \
             judged nothing: mode {mode:o} shut the folder to nobody here, as under root\n"
        );
        let said = std::io::stderr().write_all(aloud.as_bytes());
        said.expect("said aloud");
    }
    shut.then_some(listed)
}

// On a worker the hold its node answers is printed before the
// account's own folder of holds is read, so a folder that can't be
// read ends the listing as refused behind a line already said. The
// refusal has to own that line: it says the one hold is all it
// lists, never that it lists nothing, and the record stays printed.
// The folder is the asker's own account's there, record or none, so
// neither refusal names another account to ask as: each is held
// whole, to its end.
#[test]
fn a_worker_machines_session_whose_own_folder_is_shut_keeps_its_hold_and_ends_refused() {
    let home = tempfile::tempdir().expect("a home");
    let held = home.path().join("mycelium").join("work.held");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&held)
        .expect("the held folder");
    let unread = format!(
        "mycelium: what is held in work can't be read ({}: {}), so this lists",
        held.display(),
        std::io::Error::from(rustix::io::Errno::ACCESS)
    );
    let (answers, _) = worker(home.path(), format!(r#"{{"Ok":{{"HeldOwn":{OWN}}}}}"#));
    // One that doesn't list, and one that lists and can't be searched.
    for mode in [0o000, 0o400] {
        let Some(listed) = listed_shut(home.path(), &answers, mode) else {
            return;
        };
        let why = said(&listed.stderr);
        assert_eq!(
            listed.status.code(),
            Some(77),
            "a folder of mode {mode:o} ends the listing as refused: {why}"
        );
        assert_eq!(
            said(&listed.stdout).trim(),
            OWN,
            "under mode {mode:o} its own hold's record stands, and no other line"
        );
        assert_eq!(
            why,
            format!(
                "{unread} the hold it runs in alone and says nothing of whether its account \
                 holds another\n"
            ),
            "under mode {mode:o} its one line names the folder and says the record is all it lists"
        );
    }

    // A node that gave no record leaves nothing printed, and then the
    // refusal says so, as it does off a worker.
    let older = tempfile::tempdir().expect("a socket's folder");
    let (refuses, _) = worker(older.path(), OLDER.to_owned());
    let Some(listed) = listed_shut(home.path(), &refuses, 0o000) else {
        return;
    };
    let why = said(&listed.stderr);
    assert_eq!(
        (listed.status.code(), said(&listed.stdout)),
        (Some(77), String::new()),
        "with no record of its own it lists nothing and ends refused: {why}"
    );
    let (unlisted, refusal) = why.split_once('\n').unwrap_or_default();
    assert!(
        unlisted.contains("wasn't read of its node"),
        "with no record it says first that its own hold wasn't read of its node: {why}"
    );
    assert_eq!(
        refusal,
        format!("{unread} nothing and says nothing of whether anything is held\n"),
        "with no record its one line more names the folder and says it lists nothing"
    );
}

// KP0L6A 4b25c200, 8 December 2026, found by EBA482F1 on a room whose
// node answered the ask: `holds ID` of a hold the seat's own account
// held that had ended said "isn't read from here" and no longer how it
// ended or its last words, so a lane that died as it started said
// nothing. Only an id of which nothing is kept is one it can't read.
#[test]
fn a_machines_session_asked_of_its_own_hold_that_ended_is_told_how_it_ended() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, _) = worker(home.path(), format!(r#"{{"Ok":{{"HeldOwn":{OWN}}}}}"#));
    let held = home.path().join("mycelium").join("work.held");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&held)
        .expect("the held folder");
    let outcome = serde_json::json!({
        "id": "gone1",
        "command": ["pi"],
        "since": "2026-12-01T19:00:00Z",
        "at": "2026-12-01T19:00:01Z",
        "code": 127,
        "tail": ["starting", "sh: pi: command not found"],
    });
    fs::write(held.join("gone1.ended"), outcome.to_string()).expect("its outcome");
    fs::write(held.join("torn1.ended"), b"{\"id\": \"to").expect("a torn one");

    let ended = on_worker(home.path(), &worker, "work", &["holds", "gone1"], "");
    let why = said(&ended.stderr);
    assert_eq!(ended.status.code(), Some(1), "it fails: {why}");
    assert!(
        why.contains("nothing is held as gone1: it exited 127 at 2026-12-01T19:00:01Z")
            && why.contains(r#"its last words: "starting", "sh: pi: command not found""#),
        "it says how it ended and its last words: {why}"
    );

    let torn = on_worker(home.path(), &worker, "work", &["holds", "torn1"], "");
    let why = said(&torn.stderr);
    assert!(
        why.contains("nothing is held as torn1: it ended, but how can't be read"),
        "rather than as one it can't read from here: {why}"
    );

    // One of which nothing is kept is another's, or never was.
    let never = on_worker(home.path(), &worker, "work", &["holds", "never1"], "");
    let why = said(&never.stderr);
    assert!(
        why.contains("never1 isn't read from here: this runs in 5e551011"),
        "as before: {why}"
    );
}

/// Has the account whose home is `home` hold `id` in the realm work
/// since `since`: a record whose holder is this process, which runs,
/// and a file where its socket would stand.
fn holds(home: &Path, id: &str, since: &str) {
    let held = home.join("mycelium").join("work.held");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&held)
        .expect("the held folder");
    let record = serde_json::json!({
        "id": id,
        "command": ["pi"],
        "folder": "/basin/trees/other",
        "holder": std::process::id(),
        "pid": 4343,
        "since": since,
    });
    fs::write(held.join(format!("{id}.json")), record.to_string()).expect("its record");
    fs::write(held.join(format!("{id}.sock")), b"").expect("its socket's place");
}

/// `mycelium --realm work holds` run as [`on_worker`] runs it, named the
/// worker socket `worker` and told it is held in `told`, and told its
/// hold is `held`, or told none where that is empty.
fn listing(home: &Path, worker: &Path, told: &str, held: &str) -> Output {
    let held = Some(held).filter(|held| !held.is_empty());
    asking(home, worker, told, held, &["holds"])
}

/// `mycelium --realm work` and then `args`, run as [`listing`] runs
/// `holds`: named the worker socket `worker`, told it is held in
/// `told`, and left `held` as its hold, or left none.
fn asking(home: &Path, worker: &Path, told: &str, held: Option<&str>, args: &[&str]) -> Output {
    unnamed(home, told, held, args)
        .env("MYCELIUM_WORKER_SOCKET", worker)
        .output()
        .expect("mycelium runs")
}

/// `mycelium --realm work` and then `args`, to be run by an account
/// whose home is `home`: named no worker socket, told it is held in
/// `told`, and left `held` as its hold, or left none.
fn unnamed(home: &Path, told: &str, held: Option<&str>, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command
        .args(["--realm", "work"])
        .args(args)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home)
        .env("XDG_STATE_HOME", home)
        .env_remove("AGENTS_RUNTIME_DIR")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env("MYCELIUM_REALM", told);
    match held {
        Some(held) => command.env("MYCELIUM_HELD", held),
        None => command.env_remove("MYCELIUM_HELD"),
    };
    command
}

/// The id of each record `output` lists, in the order printed.
fn ids(output: &[u8]) -> Vec<String> {
    said(output)
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter_map(|record| record["id"].as_str().map(str::to_owned))
        .collect()
}

// Our council on the notice that sends a room's reader here for its
// own hold (000082 and 000085, F4, F9 and F23): that reader takes
// the first record printed for its own, and no test listed a second
// record, so nothing held which comes first. The hold its node
// answers is printed ahead of each its account holds, an older one
// too; and where its node answers none, what is printed first is
// another hold, under the words that say its own wasn't read.
#[test]
fn a_machines_session_lists_its_own_hold_ahead_of_an_older_one_its_account_holds() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, _) = worker(home.path(), format!(r#"{{"Ok":{{"HeldOwn":{OWN}}}}}"#));
    holds(home.path(), "b0b0d1ce", "2026-12-01T05:00:00Z");

    let listed = on_worker(home.path(), &worker, "work", &["holds"], "");
    assert!(listed.status.success(), "{}", said(&listed.stderr));
    assert_eq!(
        ids(&listed.stdout),
        ["5e551011", "b0b0d1ce"],
        "its own first, though the other is a week older"
    );
    assert!(said(&listed.stderr).is_empty(), "and nothing is said");
}

#[test]
fn a_machines_session_whose_node_answers_none_lists_first_a_hold_that_is_not_its_own() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, _) = worker(home.path(), OLDER.to_owned());
    holds(home.path(), "b0b0d1ce", "2026-12-01T05:00:00Z");

    let listed = on_worker(home.path(), &worker, "work", &["holds"], "");
    let why = said(&listed.stderr);
    assert!(listed.status.success(), "the list ends well: {why}");
    assert_eq!(ids(&listed.stdout), ["b0b0d1ce"], "another hold alone");
    assert!(
        why.contains("mycelium: the hold this runs in wasn't read of its node: "),
        "under the words a notice names: {why}"
    );
}

// A reader told its hold needs no record to tell it, so a list that
// asked no worker socket says nothing of a hold it did not read.
#[test]
fn a_process_told_its_hold_is_told_nothing_where_its_node_is_not_asked() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, asked) = worker(home.path(), format!(r#"{{"Ok":{{"HeldOwn":{OWN}}}}}"#));
    holds(home.path(), "b0b0d1ce", "2026-12-01T05:00:00Z");

    let listed = listing(home.path(), &worker, "play", "5e551011");
    let why = said(&listed.stderr);
    assert!(listed.status.success(), "the list ends well: {why}");
    assert_eq!(ids(&listed.stdout), ["b0b0d1ce"], "what its account holds");
    assert!(why.is_empty(), "and nothing is said: {why}");
    assert!(asked.lock().expect("heard").is_empty(), "its node unasked");
}

// Our council on the notice that sends a reader here for its own
// hold (000085, F1, F7, F12 and F19): one named a worker socket and
// told no hold takes the first record printed for its own, and the
// command asks its node only where it is told the realm asked and
// no node's socket stands in its reach. Off that path it listed
// what its account holds, oldest first, and said nothing, so the
// first record read as that reader's own. It says there too that
// its own hold wasn't read, in the words the notice names.
#[test]
fn a_process_told_no_hold_whose_node_is_not_asked_is_told_its_hold_was_not_read() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, asked) = worker(home.path(), format!(r#"{{"Ok":{{"HeldOwn":{OWN}}}}}"#));
    holds(home.path(), "b0b0d1ce", "2026-12-01T05:00:00Z");
    let unread = |told: &str, shape: &str| {
        let listed = listing(home.path(), &worker, told, "");
        let why = said(&listed.stderr);
        assert!(listed.status.success(), "{shape}: it ends well: {why}");
        assert_eq!(ids(&listed.stdout), ["b0b0d1ce"], "{shape}: as before");
        assert!(
            why.contains("mycelium: the hold this runs in wasn't read of its node: "),
            "{shape}: it says its own hold wasn't read: {why}"
        );
    };
    unread(
        "play",
        "told it is held in another realm than the one asked",
    );
    fs::write(home.path().join("mycelium").join("work.sock"), b"").expect("a socket's place");
    unread(
        "work",
        "with a socket standing where its realm's node serves",
    );
    assert!(
        asked.lock().expect("heard").is_empty(),
        "its node was asked neither time"
    );
}

/// The one line a command says on its error output where the hold it
/// runs in wasn't read of its node for `why`.
fn unread_for(why: &str) -> String {
    format!(
        "mycelium: the hold this runs in wasn't read of its node: {why}, so the worker \
         socket named to this process wasn't asked\n"
    )
}

// Our council on that line (000088, F2, F6, F14 and F19): its test
// read its opening words alone, so the wrong cause could be said, and
// a socket named with `--socket` was run by no test. Each of the
// three causes is said in its own words, alone on the error output,
// and one record alone is printed under it.
#[test]
fn a_hold_unread_off_its_node_is_said_with_which_of_three_causes_left_it_unasked() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, asked) = worker(home.path(), format!(r#"{{"Ok":{{"HeldOwn":{OWN}}}}}"#));
    holds(home.path(), "b0b0d1ce", "2026-12-01T05:00:00Z");
    let elsewhere = home.path().join("elsewhere.sock");
    let named = ["--socket", elsewhere.to_str().expect("a path"), "holds"];
    let stands = home.path().join("mycelium").join("work.sock");

    let unread = |told: &str, args: &[&str], why: &str| {
        let listed = asking(home.path(), &worker, told, None, args);
        let told_of = said(&listed.stderr);
        assert!(listed.status.success(), "{why}: it ends well: {told_of}");
        assert_eq!(said(&listed.stderr), unread_for(why), "said alone");
        assert_eq!(said(&listed.stdout).lines().count(), 1, "{why}: one line");
        assert_eq!(ids(&listed.stdout), ["b0b0d1ce"], "{why}: as before");
    };
    unread(
        "play",
        &["holds"],
        "MYCELIUM_REALM doesn't name the realm asked",
    );
    unread("work", &named, "a socket was named with --socket");
    fs::write(stands, b"").expect("a socket's place");
    unread(
        "work",
        &["holds"],
        "a socket stands where this realm's node serves",
    );
    assert!(
        asked.lock().expect("heard").is_empty(),
        "its node was asked at none of the three"
    );
}

// The same council: `mycelium holds ID` says the line too, and no
// test ran it off the worker socket. A hold left as an empty word
// is no hold told, which the helper here folded into none left
// (F10), so the line is said of it as of none.
#[test]
fn one_hold_asked_by_its_id_and_a_hold_left_empty_are_told_the_hold_was_not_read() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, asked) = worker(home.path(), format!(r#"{{"Ok":{{"HeldOwn":{OWN}}}}}"#));
    holds(home.path(), "b0b0d1ce", "2026-12-01T05:00:00Z");
    let why = "MYCELIUM_REALM doesn't name the realm asked";

    let one = asking(home.path(), &worker, "play", None, &["holds", "b0b0d1ce"]);
    assert!(one.status.success(), "it ends well: {}", said(&one.stderr));
    assert_eq!(said(&one.stderr), unread_for(why), "asked by its id");
    assert_eq!(ids(&one.stdout), ["b0b0d1ce"], "and the one is printed");

    let empty = asking(home.path(), &worker, "play", Some(""), &["holds"]);
    assert!(
        empty.status.success(),
        "it ends well: {}",
        said(&empty.stderr)
    );
    assert_eq!(said(&empty.stderr), unread_for(why), "left an empty hold");
    assert_eq!(ids(&empty.stdout), ["b0b0d1ce"], "and the list as before");

    let told = asking(
        home.path(),
        &worker,
        "play",
        Some("5e551011"),
        &["holds", "b0b0d1ce"],
    );
    assert!(
        told.status.success(),
        "it ends well: {}",
        said(&told.stderr)
    );
    assert!(
        said(&told.stderr).is_empty(),
        "one told its hold hears none"
    );
    assert!(asked.lock().expect("heard").is_empty(), "its node unasked");
}

// Our council on the change after that one (000090, F9): the line
// is said to a process named a worker socket and told no hold, and
// each test of it named the socket, so nothing held that a process
// named none hears nothing. That reader is the one a notice tells
// it was told of no hold; the command saying its hold wasn't read
// of a socket nobody named would gainsay it.
#[test]
fn a_process_named_no_worker_socket_and_told_no_hold_is_told_nothing() {
    let home = tempfile::tempdir().expect("a home");
    holds(home.path(), "b0b0d1ce", "2026-12-01T05:00:00Z");
    let elsewhere = home.path().join("elsewhere.sock");
    let named = ["--socket", elsewhere.to_str().expect("a path"), "holds"];

    for (told, args) in [
        ("play", &["holds"][..]),
        ("work", &["holds"]),
        ("work", &named),
    ] {
        let listed = unnamed(home.path(), told, None, args)
            .output()
            .expect("mycelium runs");
        let why = said(&listed.stderr);
        assert!(
            listed.status.success(),
            "{told} {args:?}: it ends well: {why}"
        );
        assert_eq!(
            ids(&listed.stdout),
            ["b0b0d1ce"],
            "{told} {args:?}: the list"
        );
        assert!(
            why.is_empty(),
            "{told} {args:?}: and nothing is said: {why}"
        );
    }
}

// The same council (F10): a socket named with `--socket` is the
// cause said whatever realm the process is told, and each of the
// three causes was run where one alone holds, so the order they are
// judged in was held by nothing.
#[test]
fn a_socket_named_is_the_cause_said_where_the_realm_told_is_another_too() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, asked) = worker(home.path(), format!(r#"{{"Ok":{{"HeldOwn":{OWN}}}}}"#));
    holds(home.path(), "b0b0d1ce", "2026-12-01T05:00:00Z");
    let elsewhere = home.path().join("elsewhere.sock");
    let named = ["--socket", elsewhere.to_str().expect("a path"), "holds"];

    let listed = asking(home.path(), &worker, "play", None, &named);
    assert!(
        listed.status.success(),
        "it ends well: {}",
        said(&listed.stderr)
    );
    assert_eq!(
        said(&listed.stderr),
        unread_for("a socket was named with --socket"),
        "the socket named, not the realm told"
    );
    assert_eq!(ids(&listed.stdout), ["b0b0d1ce"], "and the list as before");
    assert!(asked.lock().expect("heard").is_empty(), "its node unasked");
}

// Our council on the two pins above (000092, F2, F3, F9, F13 and
// F18): the first ran a list alone, each time told a realm, and the
// second one pair of causes of the two a socket named can meet. A
// process named no worker socket hears nothing where it asks one
// hold by its id, or is told no realm at all.
#[test]
fn a_process_named_no_worker_socket_is_told_nothing_of_one_hold_or_with_no_realm_told() {
    let home = tempfile::tempdir().expect("a home");
    holds(home.path(), "b0b0d1ce", "2026-12-01T05:00:00Z");

    let one = unnamed(home.path(), "play", None, &["holds", "b0b0d1ce"])
        .output()
        .expect("mycelium runs");
    let unrealmed = unnamed(home.path(), "play", None, &["holds"])
        .env_remove("MYCELIUM_REALM")
        .output()
        .expect("mycelium runs");
    for (which, listed) in [("one asked by its id", one), ("told no realm", unrealmed)] {
        let why = said(&listed.stderr);
        assert!(listed.status.success(), "{which}: it ends well: {why}");
        assert_eq!(
            ids(&listed.stdout),
            ["b0b0d1ce"],
            "{which}: what is printed"
        );
        assert!(why.is_empty(), "{which}: and nothing is said: {why}");
    }
}

// The same rows: a socket named with `--socket` is the cause said
// in the realm the process is told too. Our council on this pin
// (000094, F1, F6, F12 and F18): it ran what the test of the three
// causes runs, input for input, and the pair it was written for was
// run by nothing: a socket named where one stands at the node's
// place as well, so two causes hold and the first judged is said.
#[test]
fn a_socket_named_is_the_cause_said_where_one_stands_at_the_nodes_place_too() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, asked) = worker(home.path(), format!(r#"{{"Ok":{{"HeldOwn":{OWN}}}}}"#));
    holds(home.path(), "b0b0d1ce", "2026-12-01T05:00:00Z");
    let elsewhere = home.path().join("elsewhere.sock");
    let named = ["--socket", elsewhere.to_str().expect("a path"), "holds"];
    let stands = home.path().join("mycelium").join("work.sock");
    fs::write(stands, b"").expect("a socket's place");

    let listed = asking(home.path(), &worker, "work", None, &named);
    assert!(
        listed.status.success(),
        "it ends well: {}",
        said(&listed.stderr)
    );
    assert_eq!(
        said(&listed.stderr),
        unread_for("a socket was named with --socket"),
        "the socket named, and nothing of a socket that stands"
    );
    assert_eq!(ids(&listed.stdout), ["b0b0d1ce"], "and the list as before");
    assert!(asked.lock().expect("heard").is_empty(), "its node unasked");
}

// The same rows: a worker socket named as nothing is one named, as
// it is wherever the command reads that variable, so such a process
// is told its hold wasn't read. Pinned as it is: no holder names a
// program an empty socket.
#[test]
fn a_worker_socket_named_as_nothing_is_one_named_all_the_same() {
    let home = tempfile::tempdir().expect("a home");
    holds(home.path(), "b0b0d1ce", "2026-12-01T05:00:00Z");

    let listed = unnamed(home.path(), "play", None, &["holds"])
        .env("MYCELIUM_WORKER_SOCKET", "")
        .output()
        .expect("mycelium runs");
    assert!(
        listed.status.success(),
        "it ends well: {}",
        said(&listed.stderr)
    );
    assert_eq!(
        said(&listed.stderr),
        unread_for("MYCELIUM_REALM doesn't name the realm asked"),
        "told as one named a socket is"
    );
    assert_eq!(ids(&listed.stdout), ["b0b0d1ce"], "and the list as before");
}

// Our council on the three pins above (000094, F2, F14 and F19): a
// process told no realm was run only where no worker socket is
// named, the one place the realm told changes nothing said. Named
// one, it is told its hold wasn't read, for the realm: no realm
// told names the realm asked no more than another's does.
#[test]
fn a_process_named_a_worker_socket_and_told_no_realm_is_told_its_hold_was_not_read() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, asked) = worker(home.path(), format!(r#"{{"Ok":{{"HeldOwn":{OWN}}}}}"#));
    holds(home.path(), "b0b0d1ce", "2026-12-01T05:00:00Z");

    let listed = unnamed(home.path(), "play", None, &["holds"])
        .env("MYCELIUM_WORKER_SOCKET", &worker)
        .env_remove("MYCELIUM_REALM")
        .output()
        .expect("mycelium runs");
    assert!(
        listed.status.success(),
        "it ends well: {}",
        said(&listed.stderr)
    );
    assert_eq!(
        said(&listed.stderr),
        unread_for("MYCELIUM_REALM doesn't name the realm asked"),
        "told for the realm, as one told another realm is"
    );
    assert_eq!(ids(&listed.stdout), ["b0b0d1ce"], "and the list as before");
    assert!(asked.lock().expect("heard").is_empty(), "its node unasked");
}

// The same council (F8, F15 and F20): a worker socket named as
// nothing was run only in a realm the process is not told, where
// that socket is never opened. In the realm told it is asked, as
// any named is, and answers nothing: the line is said with why the
// ask failed, in the system's own words, and the folder is listed
// as before. Pinned as it is.
#[test]
fn a_worker_socket_named_as_nothing_is_asked_in_the_realm_told_and_said_unread() {
    let home = tempfile::tempdir().expect("a home");
    holds(home.path(), "b0b0d1ce", "2026-12-01T05:00:00Z");

    let listed = unnamed(home.path(), "work", None, &["holds"])
        .env("MYCELIUM_WORKER_SOCKET", "")
        .output()
        .expect("mycelium runs");
    let why = said(&listed.stderr);
    assert!(listed.status.success(), "it ends well: {why}");
    assert!(
        why.starts_with("mycelium: the hold this runs in wasn't read of its node: ")
            && why.lines().count() == 1
            && !why.contains("wasn't asked"),
        "the line alone, with why the ask of that socket failed: {why}"
    );
    assert_eq!(ids(&listed.stdout), ["b0b0d1ce"], "and the list as before");
}

// Council 000090 again (F1, F7, F15 and F17): where the account that
// asks is its node's own, as at home, the folder listed is the one
// the reader's own hold is recorded in, so the list under the line
// can hold it, and first where it is the oldest. Each test before
// this one left that hold out of the folder, so a notice could say
// every record then printed is another hold's. Our council on this
// pin (000090, F4, F6, F14 and F18): nothing here makes the older
// hold the asker's own but the id its node would have answered,
// which is never asked, and no holder leaves a program without its
// hold. What is held is that the list under the line is the folder
// whole, oldest first by what each record says, so a reader's own
// is among what it prints and first where it is the oldest. Our
// council on the pin so named (000092, F1, F6 and F11): its two
// records were oldest first by their ids and by when each was
// written too. A third, written first and the newest, has the id
// that sorts first.
#[test]
fn a_list_under_the_line_is_its_accounts_folder_whole_and_oldest_first() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, asked) = worker(home.path(), format!(r#"{{"Ok":{{"HeldOwn":{OWN}}}}}"#));
    holds(home.path(), "0a0a0a0a", "2026-12-02T05:00:00Z");
    holds(home.path(), "5e551011", "2026-11-30T05:00:00Z");
    holds(home.path(), "b0b0d1ce", "2026-12-01T05:00:00Z");
    fs::write(home.path().join("mycelium").join("work.sock"), b"").expect("a socket's place");

    let listed = asking(home.path(), &worker, "work", None, &["holds"]);
    assert!(
        listed.status.success(),
        "it ends well: {}",
        said(&listed.stderr)
    );
    assert_eq!(
        said(&listed.stderr),
        unread_for("a socket stands where this realm's node serves"),
        "its own hold wasn't read of its node"
    );
    assert_eq!(
        ids(&listed.stdout),
        ["5e551011", "b0b0d1ce", "0a0a0a0a"],
        "and the hold its node would have answered is listed all the same, first as the oldest"
    );
    assert!(asked.lock().expect("heard").is_empty(), "its node unasked");
}
