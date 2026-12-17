//! `mycelium balance --provider PROGRAM` run as its own process: only
//! the command asks a provider's program, reads the book on its disk
//! and asks its node what it lists, so only this shows that a machine
//! the provider rents and the book lacks is said, kept and said again
//! by each read after, with the provider asked once.

use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::PermissionsExt as _;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

/// `lines`, each as JSON on a line of its own that ends.
fn each_on_a_line(lines: &[Value]) -> String {
    let mut text = String::new();
    for line in lines {
        text.push_str(&line.to_string());
        text.push('\n');
    }
    text
}

/// A provider's program under `home` that lists `lines` when asked
/// `list`, keeps a line of `asked` each time it is, and fails any
/// other ask.
fn provider(home: &Path, lines: &[Value]) -> PathBuf {
    let program = home.join("cell");
    let listed = each_on_a_line(lines);
    let script = format!(
        "#!/bin/sh\n[ \"$*\" = list ] || exit 64\necho asked >> \"{}\"\ncat <<'LISTED'\n{listed}LISTED\n",
        home.join("asked").display()
    );
    fs::write(&program, script).expect("the program is written");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("it may run");
    program
}

/// How many times the program under `home` was asked its list.
fn asked(home: &Path) -> usize {
    fs::read_to_string(home.join("asked")).map_or(0, |asked| asked.lines().count())
}

/// A node's socket under `home` that answers each ask of its machines
/// with `machines`, each ready, and of its sessions with none.
fn node(home: &Path, machines: &[&str]) -> PathBuf {
    let path = home.join("node.sock");
    let listener = UnixListener::bind(&path).expect("a node's socket");
    let listed: Vec<Value> = machines
        .iter()
        .map(|name| {
            json!({
                "name": name, "measured_at": "2026-12-16T12:00:00Z", "state": "ready",
                "arch": "x86_64", "cpu": {},
            })
        })
        .collect();
    let machines = json!({ "Ok": { "Machines": listed } }).to_string();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let stream = stream.expect("a caller reaches the stand-in node's socket");
            let mut writing = stream.try_clone().expect("the socket clones");
            for line in BufReader::new(stream).lines() {
                let Ok(line) = line else { break };
                let answer = if line == r#""Machines""# {
                    machines.as_str()
                } else {
                    r#"{"Ok":{"Sessions":[]}}"#
                };
                if writeln!(writing, "{answer}").is_err() {
                    break;
                }
            }
        }
    });
    path
}

/// Keeps `lines` as the book of makes under `home`.
fn book(home: &Path, lines: &[Value]) {
    fs::write(home.join("made.jsonl"), each_on_a_line(lines)).expect("the book is written");
}

/// `mycelium balance` asked `words` of the node at `socket`, its state
/// under `home`.
fn balance(home: &Path, socket: &Path, words: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "home", "--socket"])
        .arg(socket)
        .arg("balance")
        .args(words)
        .arg("--state")
        .arg(home)
        .env("XDG_RUNTIME_DIR", home)
        .env("XDG_STATE_HOME", home)
        .output()
        .expect("mycelium runs")
}

/// What `ran` printed, as one JSON line.
fn line(ran: &Output) -> Value {
    assert!(
        ran.status.success(),
        "it ends well: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    serde_json::from_slice(&ran.stdout).expect("one JSON line")
}

// The provider lists a machine the book lacks and lacks a machine the
// book holds: the first runs on no list, the second is held as running
// and isn't, and what was found is kept, so the realm's balance and the
// hour's line say it after with the provider asked no more.
#[test]
fn a_machine_the_provider_rents_and_the_book_lacks_is_said_kept_and_said_by_each_read_after() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let program = provider(
        home,
        &[
            json!({"machine": "kestrel", "state": "running", "asker": "gec99m"}),
            json!({"machine": "osprey", "state": "running", "asker": "pur3w9", "cores": 96}),
        ],
    );
    book(
        home,
        &[
            json!({"at": "2026-12-16T09:00:00Z", "realm": "home",
                   "made": {"machine": "kestrel", "place": "kestrel"}}),
            json!({"at": "2026-12-16T09:01:00Z", "realm": "home",
                   "made": {"machine": "skiff", "place": "skiff"}}),
        ],
    );
    let socket = node(home, &["tern", "kestrel", "skiff"]);
    let program = program.to_str().expect("a path in words");

    let found = line(&balance(
        home,
        &socket,
        &["--provider", program, "-o", "json"],
    ));
    assert_eq!(
        (
            &found["provider_running"],
            &found["book_running"],
            &found["running_on_no_list"][0]["machine"],
            &found["running_on_no_list"][0]["asker"],
            &found["listed_not_running"],
        ),
        (
            &json!(2),
            &json!(2),
            &json!("osprey"),
            &json!("pur3w9"),
            &json!(["skiff"])
        ),
        "osprey runs on no list and skiff, held as running, isn't rented: {found}"
    );
    assert_eq!(
        (&found["differs"], &found["old"], &found["findings"]),
        (&json!(true), &json!(false), &json!([])),
        "it differs, is new, and an hour in is no finding yet: {found}"
    );
    let said = found["said"].as_str().expect("a sentence").to_owned();
    assert!(
        said.starts_with(
            "the provider reads 2 running, the book names 2; \
             running on no list: osprey (asked by pur3w9, since "
        ) && said.ends_with("; listed but not running: skiff"),
        "in the words the hour's line takes: {said}"
    );
    assert_eq!(asked(home), 1, "the provider was asked once");

    let kept: Value = serde_json::from_slice(
        &fs::read(home.join("balance/unlisted.json")).expect("what was found is kept"),
    )
    .expect("as JSON");
    assert_eq!(
        kept["running_on_no_list"][0]["machine"], "osprey",
        "kept in the balance folder: {kept}"
    );

    let reading = line(&balance(home, &socket, &["-o", "json"]));
    assert_eq!(
        (&reading["measures"], &reading["unlisted"]["said"]),
        (&json!("balance/2"), &json!(said)),
        "the realm's balance says it beside its own reading: {reading}"
    );
    let drawn = balance(home, &socket, &[]);
    assert!(
        String::from_utf8_lossy(&drawn.stdout)
            .trim_end()
            .ends_with(&said),
        "and a person reads it last: {drawn:?}"
    );

    // No reading of the hour says what paid machines carried, as in an
    // hour with none linked: what was found stands in the line's place.
    let hour = balance(home, &socket, &["--hours", "1"]);
    assert_eq!(
        String::from_utf8_lossy(&hour.stdout).trim_end(),
        format!("home · {said}"),
        "the hour's line is what was found, alone: {hour:?}"
    );
    let hour = line(&balance(home, &socket, &["--hours", "1", "-o", "json"]));
    assert_eq!(
        (&hour["hours"], &hour["unlisted"]["said"]),
        (&json!(1), &json!(said)),
        "and as JSON: {hour}"
    );
    assert_eq!(asked(home), 1, "and no read after asked the provider again");
}

// A second hour's read keeps when a machine was first read on no list,
// and two hours of it is a finding, which the read prints for whoever
// tells it.
#[test]
fn a_machine_still_on_no_list_two_hours_on_is_printed_as_a_finding() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let program = provider(home, &[json!({"machine": "osprey", "state": "running"})]);
    let socket = node(home, &["tern"]);
    let since = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(2);
    fs::create_dir_all(home.join("balance")).expect("the balance folder");
    let before = json!({
        "at": (jiff::Timestamp::now() - jiff::SignedDuration::from_hours(1)).to_string(),
        "provider_running": 1, "book_running": 0,
        "running_on_no_list": [{"machine": "osprey", "since": since.to_string()}],
        "running_unlinked": [], "stopped_on_no_list": [], "listed_not_running": [],
    });
    fs::write(home.join("balance/unlisted.json"), before.to_string()).expect("the last read");

    let program = program.to_str().expect("a path in words");
    let found = line(&balance(
        home,
        &socket,
        &["--provider", program, "-o", "json"],
    ));
    assert_eq!(
        (
            &found["running_on_no_list"][0]["since"],
            &found["findings"][0]["machine"],
        ),
        (&json!(since.to_string()), &json!("osprey")),
        "since the first read, and a finding by now: {found}"
    );
    let said = found["findings"][0]["said"].as_str().expect("a finding");
    assert!(
        said.starts_with(
            "osprey runs at its provider, which names no asker for it, and is on no list of \
             the home realm's node"
        ),
        "the finding says which machine, that no asker is named and whose list: {said}"
    );
}

// A provider's program that fails says no list, and a list cut short
// would read as machines gone: the read fails in the program's words
// and what was kept before stands as it was.
#[test]
fn a_provider_that_fails_ends_the_read_and_leaves_what_was_kept() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let program = home.join("cell");
    fs::write(
        &program,
        "#!/bin/sh\necho 'the cloud gave no list' >&2\nexit 1\n",
    )
    .expect("the program is written");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("it may run");
    let socket = node(home, &[]);
    fs::create_dir_all(home.join("balance")).expect("the balance folder");
    fs::write(home.join("balance/unlisted.json"), "kept before").expect("the last read");

    let ran = balance(
        home,
        &socket,
        &["--provider", program.to_str().expect("a path in words")],
    );
    let why = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !ran.status.success()
            && why.contains("list ended")
            && why.contains("the cloud gave no list"),
        "it fails saying what the program said: {ran:?}"
    );
    assert_eq!(
        fs::read_to_string(home.join("balance/unlisted.json")).expect("still there"),
        "kept before",
        "and writes nothing over what was kept"
    );
}

// What a program writes is held in the command's memory as it is
// read, and a program gone wrong writes without end: one that writes
// past the most a list may be is read no further and has failed, each
// of its lines a machine or not.
#[test]
fn a_provider_that_lists_past_the_most_a_list_may_be_ends_the_read() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let program = home.join("cell");
    fs::write(
        &program,
        "#!/bin/sh\nyes '{\"machine\":\"kestrel\",\"state\":\"running\"}' | head -n 120000\n",
    )
    .expect("the program is written");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("it may run");
    let socket = node(home, &[]);

    let ran = balance(
        home,
        &socket,
        &["--provider", program.to_str().expect("a path in words")],
    );
    let why = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !ran.status.success() && why.contains("list wrote more than 4194304 bytes"),
        "it fails saying how much a list may be: {ran:?}"
    );
    assert!(
        !home.join("balance/unlisted.json").exists(),
        "and keeps nothing of it"
    );
}
