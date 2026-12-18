//! `mycelium timings --moves` run as its own process: only the command
//! reads the clock, finds its machine's timings and its quests' scratch
//! folders, and prints, so only this shows that the hour's carries it
//! keeps and those a machine it made laid for it are said as one line
//! and a line a move, that an hour with none prints nothing, and that
//! a carry a machine it made told its node of is said from the folder
//! that node keeps what it is told in, landing as the machine it went
//! to said where that node keeps such words; and that on a worker
//! machine it asks its node at the worker socket and prints what
//! that says.

use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::DirBuilderExt as _;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

/// The quest moved.
const QUEST: &str = "QEST-20261128-HARBOR";

/// The line of a carry of [`QUEST`] from `from` to tern that ended
/// `minutes` ago, ordered by `by` and carrying `session`.
fn line(from: &str, by: &str, session: &str, minutes: i64) -> Value {
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes);
    let asked = at - jiff::SignedDuration::from_millis(40_750);
    json!({
        "at": at.to_string(), "act": "carry", "subject": QUEST, "from": from, "to": "tern",
        "ms": 40_750, "by": by,
        "steps": [
            {"step": "find", "ms": 40}, {"step": "push", "ms": 5_200},
            {"step": "share", "ms": 900}, {"step": "start", "ms": 310},
            {"step": "close", "ms": 2_300}, {"step": "answer", "ms": 32_000},
        ],
        "sessions": [{"session": session, "asked": asked.to_string()}],
    })
}

/// Lays under `home` what the machine kestrel holds: `own` in today's
/// file of its timings, `laid` as the file skiff's outbox of
/// [`QUEST`] came home as, and a book that says it made tern.
fn held(home: &Path, own: &Value, laid: &Value) {
    let timings = home.join("state").join("timings");
    fs::create_dir_all(&timings).expect("its timings");
    let made = json!({"at": "2026-11-28T19:00:00Z", "realm": "work", "made": {
        "provider": "maker", "shape": "small", "place": "tern", "machine": "tern",
        "until": "2099-01-01T00:00:00Z", "costs": {"hourly": "0.10", "currency": "USD"},
    }});
    fs::write(home.join("state").join("made.jsonl"), format!("{made}\n")).expect("its book");
    let today = jiff::Zoned::now().date();
    fs::write(timings.join(format!("{today}.jsonl")), format!("{own}\n")).expect("its day's file");
    let taken = (home.join("cache").join("pi").join("agentic-harness.pi"))
        .join("quest-workspace")
        .join(QUEST)
        .join("outbox.from-skiff");
    fs::create_dir_all(&taken).expect("where skiff's outbox lands");
    fs::write(taken.join("carried.jsonl"), format!("{laid}\n")).expect("the file it laid");
}

/// Lays under `home`, where kestrel's node keeps what each machine
/// told it of its carries, what skiff's told of the carry of
/// `session` to tern, of a quest skiff began, asked `minutes` ago:
/// the carry's line with what [`line`] says it took. It answers that
/// line.
fn told(home: &Path, session: &str, minutes: i64) -> Value {
    let carried = line("skiff", "node@skiff", session, minutes);
    let asked = &carried["sessions"][0]["asked"];
    let said = json!([{
        "at": asked, "by": "node@skiff", "session": session, "address": "7WRKR1",
        "quest": "QEST-20261128-LAGOON", "from": "skiff", "to": "tern", "left": true,
        "timed": {
            "ms": carried["ms"], "steps": carried["steps"], "asked": asked,
        },
    }]);
    let claims = home.join("state").join("claims");
    fs::create_dir_all(&claims).expect("where what machines told is kept");
    fs::write(claims.join("skiff.carries"), said.to_string()).expect("what skiff told");
    said[0].clone()
}

/// What `mycelium timings --moves` prints of the last `hours` on the
/// machine kestrel, whose folders lie under `home`.
fn asked(home: &Path, hours: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args([
            "--realm",
            "work",
            "timings",
            "--moves",
            "--hours",
            hours,
            "--machine",
            "kestrel",
            "--state",
        ])
        .arg(home.join("state"))
        .env("XDG_CACHE_HOME", home.join("cache"))
        .output()
        .expect("mycelium runs")
}

/// The lines `output` printed, having ended well.
fn lines(output: &Output) -> Vec<String> {
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "it ended {}: {said}",
        output.status
    );
    let printed = String::from_utf8(output.stdout.clone()).expect("it prints text");
    printed.lines().map(str::to_owned).collect()
}

#[test]
fn the_hours_moves_are_said_in_one_line_and_a_line_a_move() {
    let home = tempfile::tempdir().expect("a folder");
    held(
        home.path(),
        &line("kestrel", "7KX2QD", "01b2", 20),
        &line("elsewhere", "node@skiff", "01b3", 5),
    );

    let lines = lines(&asked(home.path(), "1"));

    assert_eq!(
        lines.len(),
        3,
        "one line of the hour, then a line a move: {lines:?}"
    );
    assert_eq!(
        lines[0],
        "2 moves in the last hour, 1 begun by software and 1 asked: median 40.8 s, slowest \
         40.8 s (QEST-20261128-HARBOR skiff to tern, its answer 32.0 s); 0 whole, 0 not, 2 not \
         known"
    );
    assert!(
        lines[1].starts_with("clock kind=move of=01b2 at=")
            && lines[1].ends_with(" end=ok by=asked landed=unknown"),
        "the move this machine carried, the older, first: {}",
        lines[1]
    );
    assert!(
        lines[2].starts_with("clock kind=move of=01b3 at=")
            && lines[2].ends_with(" end=ok by=software landed=unknown"),
        "the move the machine it made laid: {}",
        lines[2]
    );
}

// A quest a made machine began sends no outbox home, so its carry
// to the machine beside it is said only by what its node told.
#[test]
fn a_move_a_made_machines_node_told_of_is_said() {
    let home = tempfile::tempdir().expect("a folder");
    held(
        home.path(),
        &line("kestrel", "7KX2QD", "01b2", 150),
        &line("skiff", "node@skiff", "01b3", 90),
    );
    told(home.path(), "01b4", 10);

    let lines = lines(&asked(home.path(), "1"));

    assert_eq!(
        lines.len(),
        2,
        "one line of the hour, then the move skiff's node told of: {lines:?}"
    );
    assert_eq!(
        lines[0],
        "1 move in the last hour, 1 begun by software and 0 asked: median 40.8 s, slowest \
         40.8 s (QEST-20261128-LAGOON skiff to tern, its answer 32.0 s); 0 whole, 0 not, 1 not \
         known",
        "the hour's line counts it"
    );
    assert!(
        lines[1].starts_with("clock kind=move of=01b4 at=")
            && lines[1].ends_with(" end=ok by=software landed=unknown"),
        "and its own line says it ran where it went: {}",
        lines[1]
    );
}

// The file of that carry's arrival stays on tern, which says how it
// landed beside the sworn line it tells kestrel's node of the carry.
// That node keeps the word in its own folder, and the move lands by
// it.
#[test]
fn a_move_a_made_machines_node_told_of_lands_as_the_machine_it_went_to_said() {
    let home = tempfile::tempdir().expect("a folder");
    held(
        home.path(),
        &line("kestrel", "7KX2QD", "01b2", 150),
        &line("skiff", "node@skiff", "01b3", 90),
    );
    let carry = told(home.path(), "01b4", 10);
    let ordered = carry["at"].as_str().expect("when it was ordered");
    let ordered: jiff::Timestamp = ordered.parse().expect("a time");
    let came = ordered + jiff::SignedDuration::from_secs(30);
    let word = json!([{
        "from": "skiff", "to": "tern", "quest": carry["quest"], "session": "01b4",
        "at": carry["at"], "landed": {"at": came.to_string(), "whole": true},
    }]);
    let kept = home.path().join("state").join("landed-told");
    fs::create_dir_all(&kept).expect("where what machines said of landings is kept");
    fs::write(kept.join("tern"), word.to_string()).expect("what tern said");

    let lines = lines(&asked(home.path(), "1"));

    assert_eq!(
        lines.len(),
        2,
        "one line of the hour, then the move skiff's node told of: {lines:?}"
    );
    assert!(
        lines[0].ends_with("; 1 whole, 0 not, 0 not known"),
        "the hour's line counts it as landed whole: {}",
        lines[0]
    );
    assert!(
        lines[1].starts_with("clock kind=move of=01b4 at=")
            && lines[1].ends_with(" end=ok by=software landed=whole"),
        "and its own line says it landed as tern said: {}",
        lines[1]
    );
}

#[test]
fn an_hour_with_no_move_prints_nothing() {
    let home = tempfile::tempdir().expect("a folder");
    held(
        home.path(),
        &line("kestrel", "7KX2QD", "01b2", 150),
        &line("skiff", "node@skiff", "01b3", 90),
    );

    assert_eq!(
        lines(&asked(home.path(), "1")),
        [""; 0],
        "both ended before the hour"
    );
    let two = lines(&asked(home.path(), "2"));
    assert_eq!(two.len(), 2, "the one that ended inside two hours: {two:?}");
    assert!(
        two[0].starts_with("1 move in the last 2 hours, 1 begun by software and 0 asked: "),
        "and its one line counts it over the two hours: {}",
        two[0]
    );
}

/// A stand-in worker socket under `home`, whose node answers each
/// connection's one line with `answer`, and every line it was asked.
fn worker_answering(home: &Path, answer: &Value) -> (PathBuf, Arc<Mutex<Vec<String>>>) {
    let path = home.join("worker.sock");
    let listener = UnixListener::bind(&path).expect("a worker socket");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let (heard, answer) = (asked.clone(), answer.to_string());
    std::thread::spawn(move || {
        for stream in listener.incoming().map_while(Result::ok) {
            let mut writing = stream.try_clone().expect("the socket clones");
            let mut line = String::new();
            if BufReader::new(stream).read_line(&mut line).is_ok() {
                (heard.lock().expect("what was asked")).push(line.trim_end().to_owned());
                let _ = writeln!(writing, "{answer}");
            }
        }
    });
    (path, asked)
}

/// What `mycelium timings --moves`, with `more` said after it,
/// prints as a session held in the realm `work` on a worker machine
/// asks it: under `home`, where no node's socket is and its runtime
/// folder is made its own alone, told the worker socket at `worker`.
fn asked_on_a_worker(home: &Path, worker: &Path, more: &[&str]) -> Output {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "timings", "--moves"])
        .args(more)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env("XDG_CACHE_HOME", home.join("cache"))
        .env_remove("AGENTS_RUNTIME_DIR")
        .env("MYCELIUM_WORKER_SOCKET", worker)
        .env("MYCELIUM_REALM", "work")
        .stdin(Stdio::null())
        .output()
        .expect("mycelium runs")
}

/// The two moves a node answers, as the machine that made the
/// workers holds them.
fn two_moves() -> Value {
    json!({"by": "kestrel",
           "line": "2 moves in the last 24 hours, 1 begun by software and 1 asked",
           "moves": ["clock kind=move of=01b2 at=2026-11-28T20:00:00Z end=ok by=asked landed=whole",
                     "clock kind=move of=01b3 at=2026-11-28T21:00:00Z end=unsaid by=software"]})
}

// A session on a worker machine runs as an account whose folders
// hold no timings, so the command read nothing there, printed
// nothing and ended well: an hour in which nothing moved, by every
// sign. It asks its node at the worker socket, hours and nothing
// else, and prints the lines that node answers, which are the lines
// the machine that made the workers prints.
#[test]
fn on_a_worker_the_hours_moves_are_asked_of_its_node_and_printed_as_home_prints_them() {
    let home = tempfile::tempdir().expect("a folder");
    let said = two_moves();
    let (worker, asked) = worker_answering(home.path(), &json!({"Ok": {"Moves": said}}));

    let ran = asked_on_a_worker(home.path(), &worker, &["--hours", "48"]);

    let printed = lines(&ran);
    let moves = said["moves"].as_array().expect("its moves");
    assert_eq!(
        printed,
        [&said["line"], &moves[0], &moves[1]].map(|line| line.as_str().expect("a line")),
        "the one line, then a line a move, as the node said them"
    );
    assert_eq!(
        *asked.lock().expect("what was asked"),
        [r#"{"Moves":{"hours":48}}"#],
        "its node is asked once, for the hours and nothing else"
    );
    assert_eq!(
        String::from_utf8_lossy(&ran.stderr),
        "",
        "and nothing is said beside lines that are the whole realm's"
    );
}

// With the machine that made this one out of reach the node answers
// its own lines, and what it left out for length. The command
// prints the lines as ever and says each of those in a line of its
// own on the other stream, so a reader of the lines alone is never
// told a worker's own moves are the realm's.
#[test]
fn on_a_worker_a_nodes_own_lines_are_printed_and_said_to_be_its_own() {
    let home = tempfile::tempdir().expect("a folder");
    let why = "kestrel, which made skiff, wasn't reached, so these are the moves skiff's own \
               node holds and no other machine's: no link reaches kestrel now";
    let mut said = two_moves();
    said["by"] = json!("skiff");
    said["alone"] = json!(true);
    said["why"] = json!(why);
    said["left_out"] = json!(7);
    let (worker, _asked) = worker_answering(home.path(), &json!({"Ok": {"Moves": said}}));

    let ran = asked_on_a_worker(home.path(), &worker, &[]);

    assert_eq!(
        lines(&ran).len(),
        3,
        "its own lines are printed all the same"
    );
    let beside = String::from_utf8_lossy(&ran.stderr).into_owned();
    let beside: Vec<&str> = beside.lines().collect();
    assert_eq!(
        beside,
        [
            "mycelium: skiff left the 7 oldest moves of these hours out of the lines above, \
             which its one line counts; ask for fewer hours to read each",
            &format!("mycelium: {why}"),
        ],
        "what was left out, then why they are one machine's alone, why last"
    );
}

// A refusal is the node's to word, and the command fails with it
// and prints no line, so nothing reads it as an hour without moves.
// A node from before the ask refuses in words that name an ask no
// session typed: the command says what that means and what to do.
// And a state folder named is read as ever, no node asked.
#[test]
fn on_a_worker_a_refusal_fails_the_command_and_a_folder_named_is_read_with_no_node_asked() {
    let home = tempfile::tempdir().expect("a folder");
    let refused = "5e551011 runs in the strict fence, so it reads its own machine's cells alone";
    let (worker, _asked) = worker_answering(home.path(), &json!({ "Err": refused }));
    let ran = asked_on_a_worker(home.path(), &worker, &[]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !ran.status.success() && ran.stdout.is_empty() && said.contains(refused),
        "the node's refusal fails the command, in its words: {ran:?}"
    );

    let older = tempfile::tempdir().expect("a folder");
    let unknown = "not an ask of the worker socket: unknown variant `Moves`, expected one of \
                   `Presence`, `Cells`";
    let (worker, _asked) = worker_answering(older.path(), &json!({ "Err": unknown }));
    let ran = asked_on_a_worker(older.path(), &worker, &[]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !ran.status.success()
            && ran.stdout.is_empty()
            && said.contains(
                "this machine's node is from before this ask of the hour's moves, so none \
                 are printed; ask again once it runs a build that takes the ask"
            ),
        "a node from before the ask is said so, with what to do: {ran:?}"
    );

    let kept = tempfile::tempdir().expect("a folder");
    held(
        kept.path(),
        &line("kestrel", "7KX2QD", "01b2", 20),
        &line("elsewhere", "node@skiff", "01b3", 5),
    );
    let (worker, asked) = worker_answering(kept.path(), &json!({ "Err": refused }));
    let state = kept.path().join("state");
    let state = state.to_str().expect("a path of text");
    let named = ["--hours", "1", "--machine", "kestrel", "--state", state];
    let read = lines(&asked_on_a_worker(kept.path(), &worker, &named));
    assert_eq!(read.len(), 3, "a state folder named is read: {read:?}");
    assert_eq!(
        *asked.lock().expect("what was asked"),
        [""; 0],
        "and no node is asked"
    );
}
