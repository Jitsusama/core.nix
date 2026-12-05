//! `mycelium follow` run as the command a timer runs, against a socket
//! that answers as a node's does: only the command reads a node's
//! answers off the socket, names the folder it keeps in and chooses how
//! it ends, so only this shows that a refusal ends it badly, that a
//! machine's `taken` fact is read as its node writes it, that no node
//! is asked where no record names a build, which build its node is
//! started from, that a node which never answers holds no run, that
//! a run its node stops still prints what it did before, and that a
//! run which failed ends badly though nobody reads its lines. And
//! `mycelium records` run as the command its timer runs, against a
//! remote the test makes: only the command names the store it fetches
//! into and chooses how it ends, so only this shows that what it lays
//! is what `follow` asks its node to take, that a record off the
//! builds' line ends it badly with what is laid left, that a branch
//! it can't fetch ends it badly with nothing laid, that a tip no
//! signer it is given signed is laid from no more than one unfetched,
//! and that a run with no `ssh-keygen` to check by says so apart.
//!
//! Long because each test runs a command against a socket or a remote
//! it makes, over one set of helpers the two commands' tests share.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

const MYCELIUM: &str = "/nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-mycelium-0.1.0";
const HARNESS: &str = "/nix/store/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb-harness-0.1.0";

/// Serves `socket` as a node would, answering each client that comes
/// with the next of `answers`, and says what each asked. An answer of
/// null is none: the node goes once it has read the ask. A client that
/// hasn't come in half a minute ends it, so a command that asks less
/// than a test expects fails the test and doesn't hold it.
fn node(socket: &Path, answers: Vec<Value>) -> JoinHandle<Vec<Value>> {
    let listener = UnixListener::bind(socket).expect("the node listens");
    listener.set_nonblocking(true).expect("it waits by turns");
    std::thread::spawn(move || {
        let mut asked = Vec::new();
        for answer in answers {
            let waited = Instant::now();
            let client = loop {
                match listener.accept() {
                    Ok((client, _)) => break client,
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        assert!(
                            waited.elapsed() < Duration::from_secs(30),
                            "no client came for {answer}; asked so far: {asked:?}"
                        );
                        std::thread::sleep(Duration::from_millis(10));
                    }
                    Err(error) => panic!("a client comes: {error}"),
                }
            };
            client
                .set_nonblocking(false)
                .expect("it reads the ask whole");
            let mut line = String::new();
            let mut reading = BufReader::new(&client);
            reading.read_line(&mut line).expect("it asks");
            asked.push(serde_json::from_str(&line).expect("an ask is JSON"));
            if !answer.is_null() {
                writeln!(&client, "{answer}").expect("it is answered");
            }
        }
        asked
    })
}

/// What a node says this machine is, with `taken` as its fact.
fn machine(taken: &Value) -> Value {
    json!({"Ok": {"Machine": {
        "name": "kestrel", "measured_at": "2026-12-05T10:00:00Z", "state": "ready",
        "os": null, "arch": "x86_64", "model": null, "cpu": {"model": null, "cores": null},
        "memory": null, "disk": null, "accelerators": null, "power": null, "room": null,
        "declared": null, "declares_nothing": true, "reached": {}, "updated": null,
        "taken": taken, "health": null,
    }}})
}

/// Writes `kind`'s record under `home` as naming `path`.
fn names(home: &Path, kind: &str, path: &str) {
    let records = home.join("records");
    std::fs::create_dir_all(&records).expect("a folder of records");
    let record = json!({"v": 1, "kind": kind, "sha": "0123abcd", "path": path, "slot": 3});
    std::fs::write(records.join(format!("{kind}.json")), record.to_string()).expect("a record");
}

/// `mycelium follow` over `home`'s records, keeping where it keeps
/// when told nowhere.
fn follow(home: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command
        .args(["--realm", "work", "--socket"])
        .arg(home.join("node.sock"))
        .args(["follow", "--records"])
        .arg(home.join("records"))
        .env("XDG_RUNTIME_DIR", home)
        .env("XDG_STATE_HOME", home.join("state"));
    command
}

/// Runs `mycelium follow` over `home`'s records.
fn follows(home: &Path) -> Output {
    follow(home).output().expect("mycelium runs")
}

/// The lines `ran` printed, each as JSON.
fn lines(ran: &Output) -> Vec<Value> {
    let said = String::from_utf8_lossy(&ran.stdout);
    let lines = said.lines();
    lines
        .map(|line| serde_json::from_str(line).expect("a line of JSON"))
        .collect()
}

#[test]
fn a_build_its_node_refuses_ends_the_command_badly_and_is_kept() {
    let home = tempfile::tempdir().expect("a temporary folder");
    names(home.path(), "mycelium", MYCELIUM);
    names(home.path(), "harness", HARNESS);
    let took = json!({"kind": "harness", "path": HARNESS, "ended": "took",
        "at": "2026-12-05T10:00:02Z"});
    let answers = vec![
        machine(&Value::Null),
        json!({"Err": "its cache holds no such path"}),
        json!({"Ok": {"Taken": took}}),
    ];
    let node = node(&home.path().join("node.sock"), answers);
    let ran = follows(home.path());
    assert_eq!(
        ran.status.code(),
        Some(1),
        "a refusal fails the run: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    let said = lines(&ran);
    let did = |line: &Value| {
        (
            line["kind"].clone(),
            line["did"].clone(),
            line["ended"].clone(),
        )
    };
    assert_eq!(
        said.iter().map(did).collect::<Vec<_>>(),
        [
            (json!("mycelium"), json!("asked"), json!("refused")),
            (json!("harness"), json!("asked"), json!("took")),
        ],
        "{said:?}"
    );
    assert_eq!(said[0]["why"], "its cache holds no such path");
    assert_eq!(
        node.join().expect("the node ends"),
        [
            json!("Machine"),
            json!({"Take": {"machine": "kestrel", "kind": "mycelium", "path": MYCELIUM}}),
            json!({"Take": {"machine": "kestrel", "kind": "harness", "path": HARNESS}}),
        ],
        "its own node is asked, by the name it says this machine has"
    );
    let kept = home.path().join("state/mycelium/followed");
    let kept = |kind: &str| -> Value {
        let held = std::fs::read(kept.join(format!("{kind}.json"))).expect("a kept file");
        serde_json::from_slice(&held).expect("kept as JSON")
    };
    assert_eq!(
        (
            kept("mycelium")["ended"].clone(),
            kept("mycelium")["asks"].clone()
        ),
        (json!("refused"), json!(1)),
        "kept in mycelium's own folder where none is named"
    );
    assert_eq!(kept("harness")["at"], "2026-12-05T10:00:02Z");
}

#[test]
fn what_its_node_says_it_took_is_followed_without_asking() {
    let home = tempfile::tempdir().expect("a temporary folder");
    names(home.path(), "harness", HARNESS);
    let took = json!({"kind": "harness", "path": HARNESS, "ended": "took",
        "at": "2026-12-05T09:00:00Z"});
    let node = node(&home.path().join("node.sock"), vec![machine(&took)]);
    let ran = follows(home.path());
    assert_eq!(
        ran.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&ran.stderr)
    );
    let said = lines(&ran);
    assert_eq!(
        (said[1]["did"].clone(), said[1]["ended"].clone()),
        (json!("settled"), json!("took")),
        "the fact is read as a node writes it: {said:?}"
    );
    assert_eq!(node.join().expect("the node ends"), [json!("Machine")]);
}

#[test]
fn with_no_record_no_node_is_asked_and_a_record_unread_ends_it_badly() {
    let home = tempfile::tempdir().expect("a temporary folder");
    std::fs::create_dir(home.path().join("records")).expect("a folder of records");
    let ran = follows(home.path());
    assert_eq!(
        ran.status.code(),
        Some(0),
        "no node answers at its socket, and none is needed: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    let said = lines(&ran);
    assert_eq!(said.len(), 2, "a line a kind: {said:?}");
    assert!(
        said.iter()
            .all(|line| line["did"] == "nothing" && line["why"] == "no record names one"),
        "{said:?}"
    );

    std::fs::write(home.path().join("records/harness.json"), "{").expect("half a record");
    let ran = follows(home.path());
    assert_eq!(ran.status.code(), Some(1), "half a record fails the run");
    assert_eq!(lines(&ran)[1]["did"], "unread");
}

// A run that stopped where its node didn't say which machine this is
// printed none of what it had done before: a record it couldn't read
// went unsaid in the timer's journal for as long as the node was down.
#[test]
fn what_a_run_did_before_its_node_went_unanswered_is_still_printed() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let home = home.path();
    names(home, "harness", HARNESS);
    std::fs::write(home.join("records/mycelium.json"), "{").expect("half a record");
    // No node listens at its socket.
    let ran = follows(home);
    assert_eq!(
        ran.status.code(),
        Some(1),
        "a node that doesn't answer ends the run badly"
    );
    let said = lines(&ran);
    assert_eq!(said.len(), 1, "the line of the kind before: {said:?}");
    assert_eq!(
        (&said[0]["kind"], &said[0]["did"]),
        (&json!("mycelium"), &json!("unread")),
        "{said:?}"
    );
    assert!(
        !ran.stderr.is_empty(),
        "and why it stopped is said after, as it was"
    );

    // Why it stopped ends the run badly by itself, where nothing
    // before it failed.
    std::fs::remove_file(home.join("records/mycelium.json")).expect("the half record goes");
    let ran = follows(home);
    assert_eq!(ran.status.code(), Some(1), "a stop alone ends it badly");
    let said = lines(&ran);
    assert_eq!(said.len(), 1, "the line of the kind before: {said:?}");
    assert_eq!(said[0]["did"], "nothing", "{said:?}");
    assert!(!ran.stderr.is_empty(), "and why it stopped is said");

    // And where nobody reads what it prints any more: a reader that
    // left has read all it wanted of the lines, not of why it stopped.
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let unread = follow(home)
        .stdout(writer)
        .stderr(std::process::Stdio::piped())
        .output()
        .expect("mycelium runs");
    assert_eq!(
        unread.status.code(),
        Some(1),
        "a stop ends it badly with its lines unread: {}",
        String::from_utf8_lossy(&unread.stderr)
    );
    assert!(!unread.stderr.is_empty(), "and why it stopped is said");
}

// A run that reached every kind but failed one ended well where the
// reader of its lines had left: the line it couldn't print was taken
// for an answer read as far as it was wanted.
#[test]
fn a_run_that_failed_a_kind_ends_badly_though_nobody_reads_its_lines() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let home = home.path();
    std::fs::create_dir_all(home.join("records")).expect("the records' folder");
    std::fs::write(home.join("records/mycelium.json"), "{").expect("half a record");
    let ran = follows(home);
    let said = lines(&ran);
    assert_eq!(
        (ran.status.code(), said.len(), ran.stderr.is_empty()),
        (Some(1), 2, true),
        "half a record fails a run that reaches every kind: {said:?}"
    );

    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let unread = follow(home)
        .stdout(writer)
        .stderr(std::process::Stdio::piped())
        .output()
        .expect("mycelium runs");
    assert_eq!(
        unread.status.code(),
        Some(1),
        "a run that failed ends badly with its lines unread: {}",
        String::from_utf8_lossy(&unread.stderr)
    );
}

// The follower asked which build its own program is. A timer started
// from another path than the node then asked the node to take the
// build it already runs, and a node restarts on any take.
#[test]
fn the_build_its_node_is_started_from_isnt_asked_and_kept_is_where_it_is_told() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let home = home.path();
    names(home, "mycelium", MYCELIUM);
    names(home, "harness", HARNESS);
    let links = home.join("state/mycelium/links");
    std::fs::create_dir_all(&links).expect("the node's links");
    std::os::unix::fs::symlink(MYCELIUM, links.join("mycelium")).expect("its link");
    let took = json!({"kind": "harness", "path": HARNESS, "ended": "took",
        "at": "2026-12-05T10:00:02Z"});
    let answers = vec![machine(&Value::Null), json!({"Ok": {"Taken": took}})];
    let node = node(&home.join("node.sock"), answers);
    let ran = follow(home)
        .arg("--kept")
        .arg(home.join("elsewhere"))
        .output()
        .expect("mycelium runs");
    let said = lines(&ran);
    assert_eq!(
        (
            ran.status.code(),
            said[0]["did"].clone(),
            said[0]["why"].clone()
        ),
        (
            Some(0),
            json!("nothing"),
            json!("this machine's node is started from it")
        ),
        "{said:?} {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    assert_eq!(
        node.join().expect("the node ends"),
        [
            json!("Machine"),
            json!({"Take": {"machine": "kestrel", "kind": "harness", "path": HARNESS}}),
        ]
    );
    assert!(
        home.join("elsewhere/harness.json").exists()
            && !home.join("state/mycelium/followed").exists(),
        "kept in the folder it is told, and nowhere else"
    );
}

// A node that goes before it answers a take of mycelium is one that
// restarts on it, which only the command reads off the socket.
#[test]
fn a_node_that_goes_as_it_takes_mycelium_ends_the_command_well() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let home = home.path();
    names(home, "mycelium", MYCELIUM);
    names(home, "harness", HARNESS);
    let node = node(
        &home.join("node.sock"),
        vec![machine(&Value::Null), Value::Null],
    );
    let ran = follows(home);
    let said = lines(&ran);
    assert_eq!(
        (ran.status.code(), said.len(), said[0]["ended"].clone()),
        (Some(0), 1, json!("restarting")),
        "{said:?} {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    assert_eq!(node.join().expect("the node ends").len(), 2);
}

// Neither ask had a bound, so a node that took a client and never
// answered held the run for good, and a timer starts no second run
// over one still running: the machine stopped following and said
// nothing.
#[test]
fn a_node_that_never_answers_holds_no_run() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let home = home.path();
    names(home, "harness", HARNESS);
    let listener = UnixListener::bind(home.join("node.sock")).expect("the node listens");
    let mut running = follow(home)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("mycelium runs");
    // Waited for by turns: a command that asks nothing fails the test
    // here, where a wait for it would hold the test for good.
    listener.set_nonblocking(true).expect("it waits by turns");
    let waited = Instant::now();
    let held = loop {
        match listener.accept() {
            Ok((client, _)) => break client,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                let ended = running.try_wait().expect("the system says");
                if ended.is_some() || waited.elapsed() > Duration::from_secs(20) {
                    let _ = running.kill();
                    let _ = running.wait();
                    panic!("no client came, so the node was asked nothing: {ended:?}");
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(error) => panic!("a client comes: {error}"),
        }
    };
    let began = Instant::now();
    let ended = loop {
        if let Some(status) = running.try_wait().expect("the system says") {
            break Some(status);
        }
        if began.elapsed() > Duration::from_secs(20) {
            break None;
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    if ended.is_none() {
        running.kill().expect("it is stopped");
        let _ = running.wait();
    }
    drop(held);
    assert_eq!(
        ended.and_then(|status| status.code()),
        Some(1),
        "it gives up on a node that says nothing, and says so by how it ends"
    );
}

/// Runs git in `folder` as a test's own author, and says what it
/// printed.
fn git(folder: &Path, words: &[&str]) -> String {
    let ran = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(["-c", "commit.gpgsign=false", "-C"])
        .arg(folder)
        .args(words)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("git runs");
    assert!(
        ran.status.success(),
        "git {words:?}: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    String::from_utf8_lossy(&ran.stdout).trim().to_owned()
}

/// Makes under `home` a remote whose line `main` holds one commit,
/// which it says, and whose branch `records` holds nothing yet.
fn remote(home: &Path) -> String {
    let at = home.join("remote");
    std::fs::create_dir_all(&at).expect("a folder for the remote");
    git(&at, &["init", "--quiet", "--initial-branch", "main"]);
    let empty = ["commit", "--quiet", "--allow-empty", "--message"];
    git(&at, &[&empty[..], &["built from"]].concat());
    let on_line = git(&at, &["rev-parse", "HEAD"]);
    git(&at, &["checkout", "--quiet", "--orphan", "records"]);
    git(&at, &[&empty[..], &["none yet"]].concat());
    on_line
}

/// Publishes at the tip of `home`'s remote's `records` a record of
/// `kind` naming `sha` and `path`, and says the tip's commit.
fn publishes(home: &Path, kind: &str, sha: &str, path: &str) -> String {
    let at = home.join("remote");
    let record = json!({"v": 1, "kind": kind, "sha": sha, "path": path});
    std::fs::write(at.join(format!("{kind}.json")), record.to_string()).expect("a record");
    git(&at, &["add", "--all"]);
    git(&at, &["commit", "--quiet", "--message", "published"]);
    git(&at, &["rev-parse", "HEAD"])
}

/// Runs `mycelium records` laying `branch` of `home`'s remote, held to
/// its line `main`, in the folder `follow` reads there.
fn records(home: &Path, branch: &str) -> Output {
    records_of(home, branch).output().expect("mycelium runs")
}

/// The command [`records`] runs.
fn records_of(home: &Path, branch: &str) -> Command {
    let mut records = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    records
        .args(["--realm", "work", "records", "--from"])
        .arg(home.join("remote"))
        .args(["--branch", branch, "--line", "main", "--into"])
        .arg(home.join("records"))
        .env("XDG_RUNTIME_DIR", home)
        .env("XDG_STATE_HOME", home.join("state"));
    records
}

/// What a run of `mycelium records` did, a kind, and how it ended.
fn laid(ran: &Output) -> (Option<i32>, Vec<(Value, Value, Value)>) {
    let line = |line: &Value| {
        (
            line["kind"].clone(),
            line["did"].clone(),
            line["sha"].clone(),
        )
    };
    (ran.status.code(), lines(ran).iter().map(line).collect())
}

#[test]
fn a_record_a_branch_holds_is_laid_and_follow_asks_its_node_to_take_it() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let home = home.path();
    remote(home);
    publishes(home, "harness", "0123abcd", HARNESS);
    let lacking = (json!("mycelium"), json!("nothing"), Value::Null);
    let harness = |did: &str| (json!("harness"), json!(did), json!("0123abcd"));
    let ran = records(home, "records");
    assert_eq!(
        laid(&ran),
        (Some(0), vec![lacking.clone(), harness("laid")]),
        "{}",
        String::from_utf8_lossy(&ran.stderr)
    );
    assert_eq!(
        laid(&records(home, "records")),
        (Some(0), vec![lacking, harness("same")]),
        "a second run lays nothing again"
    );
    for store in ["tip", "line"] {
        let head = format!("state/mycelium/records/{store}/HEAD");
        assert!(
            home.join(&head).exists(),
            "its store of the {store} is under mycelium's own folder"
        );
    }
    let took = json!({"kind": "harness", "path": HARNESS, "ended": "took",
        "at": "2026-12-05T10:00:02Z"});
    let answers = vec![machine(&Value::Null), json!({"Ok": {"Taken": took}})];
    let node = node(&home.join("node.sock"), answers);
    let ran = follows(home);
    assert_eq!(
        ran.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&ran.stderr)
    );
    let asked = node.join().expect("the node ends");
    assert!(
        asked[1]["Take"].to_string().contains(HARNESS),
        "the path laid is the one its node is asked to take: {asked:?}"
    );
}

#[test]
fn a_record_of_mycelium_off_its_line_ends_the_command_badly_and_leaves_what_is_laid() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let home = home.path();
    let on_line = remote(home);
    publishes(home, "mycelium", &on_line, MYCELIUM);
    let ran = records(home, "records");
    let none = (json!("harness"), json!("nothing"), Value::Null);
    assert_eq!(
        laid(&ran),
        (
            Some(0),
            vec![
                (json!("mycelium"), json!("laid"), json!(on_line)),
                none.clone()
            ]
        ),
        "{}",
        String::from_utf8_lossy(&ran.stderr)
    );
    let was = std::fs::read(home.join("records/mycelium.json")).expect("laid");
    // A commit of the records' own branch, which is on no line.
    let off = publishes(home, "harness", "0123abcd", HARNESS);
    publishes(
        home,
        "mycelium",
        &off,
        "/nix/store/cccccccccccccccccccccccccccccccc-mycelium-0",
    );
    let ran = records(home, "records");
    assert_eq!(
        laid(&ran),
        (
            Some(1),
            vec![
                (json!("mycelium"), json!("refused"), json!(off)),
                (json!("harness"), json!("laid"), json!("0123abcd")),
            ]
        ),
        "a refusal fails the run, and the harness's record is still laid: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    let why = lines(&ran)[0]["why"].to_string();
    assert!(why.contains(&off) && why.contains("line"), "{why}");
    assert_eq!(
        std::fs::read(home.join("records/mycelium.json")).expect("laid"),
        was,
        "the record laid before is the one left"
    );
    // Council 000054: a refusal ended the command well where the
    // reader of its lines had left, as `follow` once did.
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let unread = records_of(home, "records")
        .stdout(writer)
        .stderr(std::process::Stdio::piped())
        .output()
        .expect("mycelium runs");
    assert_eq!(
        unread.status.code(),
        Some(1),
        "a refusal ends it badly with its lines unread: {}",
        String::from_utf8_lossy(&unread.stderr)
    );
}

/// Makes an ssh key named `name` in `home`, and says where.
fn key(home: &Path, name: &str) -> PathBuf {
    let at = home.join(name);
    let made = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-f"])
        .arg(&at)
        .output()
        .expect("ssh-keygen runs");
    assert!(made.status.success(), "a key is made");
    at
}

/// Writes `home`'s file `signers`, naming `key` as a signer.
fn signers(home: &Path, key: &Path) {
    let public = std::fs::read_to_string(key.with_extension("pub")).expect("its public half");
    let named = public.split_whitespace().take(2).collect::<Vec<_>>();
    let signers = home.join("signers");
    std::fs::write(&signers, format!("builder {}\n", named.join(" "))).expect("written");
    let mine = std::os::unix::fs::PermissionsExt::from_mode(0o644);
    std::fs::set_permissions(&signers, mine).expect("set");
}

/// Signs with `key` the tip of `home`'s remote's `records`, in place.
fn signs(home: &Path, key: &Path) {
    let key = format!("user.signingkey={}", key.display());
    let ssh = ["-c", "gpg.format=ssh", "-c", "gpg.ssh.program=ssh-keygen"];
    let amend = ["commit", "--quiet", "--amend", "--gpg-sign", "--no-edit"];
    let at = home.join("remote");
    git(&at, &[&ssh[..], &["-c", &key], &amend[..]].concat());
}

// HBZALA 28e1a0f7: a run given its builder's signers lays nothing a
// hand that only pushes the branch published.
#[test]
fn a_tip_no_signer_signed_ends_the_command_badly_and_lays_nothing() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let home = home.path();
    let on_line = remote(home);
    let (builder, other) = (key(home, "builder"), key(home, "other"));
    signers(home, &builder);
    // Council 000058: the file is named from the folder the run is
    // in, and the account's own git is told to check by a program
    // that isn't there and to trust any key. Neither is gone by.
    let signed = || {
        let mut records = records_of(home, "records");
        records.args(["--signers", "signers"]).current_dir(home);
        let theirs = [
            ("GIT_CONFIG_COUNT", "2"),
            ("GIT_CONFIG_KEY_0", "gpg.ssh.program"),
            ("GIT_CONFIG_VALUE_0", "/nowhere/ssh-keygen"),
            ("GIT_CONFIG_KEY_1", "gpg.minTrustLevel"),
            ("GIT_CONFIG_VALUE_1", "never"),
        ];
        records.envs(theirs).output().expect("mycelium runs")
    };
    let refused = |ran: &Output, who: &str| {
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(
            ran.status.code() == Some(1) && said.contains("signed by no signer"),
            "a tip {who} signed ends it badly, saying so: {said}"
        );
        assert!(ran.stdout.is_empty(), "no line is printed of it");
    };
    publishes(home, "mycelium", &on_line, MYCELIUM);
    refused(&signed(), "nobody");
    assert!(!home.join("records").exists(), "and nothing is laid");
    // The same record, published by its builder, is laid.
    signs(home, &builder);
    let ran = signed();
    assert_eq!(
        laid(&ran),
        (
            Some(0),
            vec![
                (json!("mycelium"), json!("laid"), json!(on_line)),
                (json!("harness"), json!("nothing"), Value::Null),
            ]
        ),
        "{}",
        String::from_utf8_lossy(&ran.stderr)
    );
    // A hand that only pushes moves the tip of a machine in service:
    // what was laid stays, and nothing of the new tip is.
    let was = std::fs::read(home.join("records/mycelium.json")).expect("laid");
    publishes(home, "harness", &on_line, HARNESS);
    signs(home, &other);
    refused(&signed(), "another");
    assert!(!home.join("records/harness.json").exists(), "none is laid");
    assert_eq!(
        std::fs::read(home.join("records/mycelium.json")).expect("laid"),
        was,
        "the record laid before is the one left"
    );
}

// Council 000058: a machine that couldn't check was told only after
// it had fetched, and one whose `ssh-keygen` couldn't be run was told
// its builder's tip was signed by no signer.
#[test]
fn a_run_that_cant_check_says_so_apart_before_it_fetches() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let home = home.path();
    let on_line = remote(home);
    let builder = key(home, "builder");
    signers(home, &builder);
    publishes(home, "mycelium", &on_line, MYCELIUM);
    signs(home, &builder);
    let folders = std::env::var_os("PATH").expect("a PATH");
    let mut folders = std::env::split_paths(&folders);
    let git = folders.find_map(|folder| Some(folder.join("git")).filter(|at| at.is_file()));
    let (bin, plain, fake) = (home.join("bin"), home.join("plain"), home.join("fake"));
    for folder in [&bin, &plain, &fake] {
        std::fs::create_dir(folder).expect("made");
    }
    std::os::unix::fs::symlink(git.expect("git is on PATH"), bin.join("git")).expect("linked");
    // One no account may run, and one in the folder the run is in.
    std::fs::write(plain.join("ssh-keygen"), "#!/bin/sh\nexit 0\n").expect("written");
    let runs = std::os::unix::fs::PermissionsExt::from_mode(0o755);
    std::fs::write(fake.join("ssh-keygen"), "#!/bin/sh\nexit 0\n").expect("written");
    std::fs::set_permissions(fake.join("ssh-keygen"), runs).expect("set");
    let unheld = |path: &[&Path], what: &str| {
        let path = std::env::join_paths(path).expect("a PATH");
        let mut records = records_of(home, "records");
        records.arg("--signers").arg(home.join("signers"));
        let ran = records.env("PATH", path).current_dir(&fake).output();
        let ran = ran.expect("mycelium runs");
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(
            ran.status.code() == Some(1) && said.contains("isn't held to the signers"),
            "{what}: {said}"
        );
        assert!(said.contains("PATH") && ran.stdout.is_empty(), "{said}");
        assert!(!home.join("records").exists(), "{what}: nothing is laid");
    };
    unheld(&[&bin], "no folder of PATH holds it");
    unheld(&[&plain, &bin], "the one PATH holds can't be run");
    let here = [Path::new(""), Path::new("."), &bin];
    unheld(&here, "a folder PATH doesn't name whole isn't looked in");
    // With its remote gone, a fetch would be what failed.
    std::fs::rename(home.join("remote"), home.join("gone")).expect("moved");
    unheld(&[&bin], "said before anything is fetched");
}

#[test]
fn a_branch_that_isnt_fetched_ends_the_command_badly_and_lays_nothing() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let home = home.path();
    let on_line = remote(home);
    publishes(home, "mycelium", &on_line, MYCELIUM);
    let remote = home.join("remote");
    let remote = remote.to_str().expect("a utf-8 path");
    // A name git would read as a word of its own is refused by the
    // rule that names it, in the remote's place as in the branch's.
    for (from, branch, why) in [
        (remote, "nowhere", "nowhere of"),
        (remote, "--upload-pack=true", "is no name for"),
        ("--upload-pack=true", "records", "is no remote"),
    ] {
        let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
            .args(["--realm", "work", "records"])
            .arg(format!("--from={from}"))
            .arg(format!("--branch={branch}"))
            .args(["--line", "main", "--into"])
            .arg(home.join("records"))
            .env("XDG_RUNTIME_DIR", home)
            .env("XDG_STATE_HOME", home.join("state"))
            .output()
            .expect("mycelium runs");
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(
            !ran.status.success() && said.contains(why),
            "{from} {branch} ends it badly, said with why: {:?} {said}",
            ran.status.code()
        );
        assert!(
            ran.stdout.is_empty(),
            "it says of no kind what it didn't read"
        );
        assert!(!home.join("records").exists(), "and nothing is laid");
    }
    // Council 000054: a folder it can't lay in was printed as the
    // record being unread; it is the machine's fault, said as one
    // after the lines, by the folder's name.
    std::fs::write(home.join("records"), b"").expect("a file where the folder would be");
    let ran = records(home, "records");
    let said = String::from_utf8_lossy(&ran.stderr);
    let folder = home.join("records").display().to_string();
    assert!(
        ran.status.code() == Some(1) && said.contains(&folder) && said.contains(&on_line),
        "a folder that can't be laid in ends it badly, named: {:?} {said}",
        ran.status.code()
    );
    assert_eq!(
        laid(&ran).1,
        [(json!("harness"), json!("nothing"), Value::Null)],
        "and the kind it could tell of is still told"
    );
}
