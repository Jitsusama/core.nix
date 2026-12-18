//! google-senses asked for one sort of the mail: it asks the daemon to
//! hold the rest of the unread inbox each round, reads that rest once
//! the daemon says it holds it, and says no part before then. A
//! stand-in answers as the daemon on a socket made here, each ask by
//! what it asks.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use serde_json::{Value, json};

/// The account the machine declares.
const DECLARED: &str = "someone@work.example";

/// The address the machine names as sending a meeting's notes.
const NOTES: &str = "notes@planted.example";

/// Noon on Wed 16 Dec 2026, in milliseconds.
const NOON: i64 = 1_797_422_400_000;

/// A folder of this test's own, gone once it's dropped.
struct Folder(PathBuf);

impl Folder {
    fn new(test: &str) -> Self {
        let folder =
            std::env::temp_dir().join(format!("google-senses-rest-{}-{test}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder for the test");
        Self(folder)
    }

    fn socket(&self) -> PathBuf {
        self.0.join("google.sock")
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A stand-in for google's daemon at `socket`, which holds one piece
/// that wants Joel and, where `reached`, one meeting's notes among the
/// rest. It answers `asks` connections, an ask each, and hands on what
/// each asked.
fn daemon(socket: &Path, reached: bool, asks: usize) -> Receiver<Value> {
    let listener = UnixListener::bind(socket).expect("google's socket is made");
    let (heard, asked) = mpsc::channel();
    std::thread::spawn(move || {
        for _ in 0..asks {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            let mut line = String::new();
            let _ = BufReader::new(&stream).read_line(&mut line);
            let ask: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
            let page = "https://mail.google.com/mail/u/0/#inbox";
            let answer = if ask["ask"] == "act" {
                json!({"id": ask["id"], "taken": true})
            } else if ask["kind"] == json!(["rest"]) {
                json!({"id": ask["id"], "read": NOON, "records": [
                    {"key": "rest:r1", "kind": "rest", "rest": {
                        "id": "r1", "page": format!("{page}/39b2c3d4e5f60718"),
                        "at": NOON + 60_000, "address": "Notes@Planted.Example",
                        "sort": "notice",
                    }},
                ]})
            } else {
                json!({"id": ask["id"], "read": NOON, "records": [
                    {"key": "mail:m1", "kind": "mail", "mail": {
                        "id": "m1", "from": "planted sender",
                        "address": "sender@planted.example", "subject": "planted subject",
                        "at": NOON, "page": format!("{page}/19b2c3d4e5f60718"),
                        "body": "planted words", "sort": "direct",
                    }},
                    {"key": "account:google", "kind": "account", "account": {
                        "standing": "ready", "address": DECLARED, "rest": reached,
                    }},
                ]})
            };
            let _ = writeln!(stream, "{answer}");
            let _ = heard.send(ask);
        }
    });
    asked
}

/// google-senses reading `wanted` of the mail `work` from the daemon in
/// `folder`, as its unit runs it.
fn read_mail(folder: &Folder, wanted: &[&str]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_google-senses"))
        .args(["read-mail", "work"])
        .arg(folder.socket())
        .env("MYCELIUM_ACCOUNT", DECLARED)
        .env("MYCELIUM_SUMMARY_SENDERS", NOTES)
        .env_remove("XDG_RUNTIME_DIR")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("google-senses starts");
    let mut input = child.stdin.take().expect("its input");
    for unit in wanted {
        writeln!(input, "{}", json!({"unit": unit, "fields": {}})).expect("a unit is wanted");
    }
    drop(input);
    child.wait_with_output().expect("google-senses ends")
}

/// Each line `output` said, as JSON, having ended well and written no
/// word of a piece.
fn lines(output: &Output) -> Vec<Value> {
    let wrote = String::from_utf8_lossy(&output.stdout);
    let erred = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "it ended {:?}: {erred}",
        output.status
    );
    for written in [&wrote, &erred] {
        assert!(
            !written.to_lowercase().contains("planted"),
            "a word of a piece was written: {written}"
        );
    }
    wrote
        .lines()
        .map(|line| serde_json::from_str(line).expect("a line of JSON"))
        .collect()
}

/// Each ask the stand-in heard, `most` at most.
fn heard(asked: &Receiver<Value>, most: usize) -> Vec<Value> {
    (0..most)
        .map_while(|_| asked.recv_timeout(Duration::from_secs(10)).ok())
        .collect()
}

#[test]
fn a_part_is_read_from_the_rest_the_daemon_is_asked_to_hold() {
    let folder = Folder::new("held");
    let asked = daemon(&folder.socket(), true, 3);
    let said = lines(&read_mail(
        &folder,
        &["mail/work/sorted/summary", "mail/work/inbox"],
    ));
    assert_eq!(
        said,
        [
            json!({"unit": "mail/work/sorted/summary", "fields": {
                "waiting": 1, "latest": "2026-12-16T12:01:00Z", "thread": "39B2C3D4E5F60718",
            }}),
            json!({"unit": "mail/work/inbox", "fields": {
                "waiting": 1, "latest": "2026-12-16T12:00:00Z", "thread": "19B2C3D4E5F60718",
            }}),
        ],
        "the notes are told in their part alone"
    );
    let asks = heard(&asked, 3);
    assert_eq!(asks[0]["kind"], json!(["mail", "lately", "account"]));
    assert_eq!(
        (&asks[1]["ask"], &asks[1]["act"]),
        (&json!("act"), &json!({"rest": {}}))
    );
    assert_eq!(asks[2]["kind"], json!(["rest"]));
}

#[test]
fn no_part_is_said_until_the_daemon_holds_the_rest_it_was_asked_for() {
    let folder = Folder::new("unheld");
    let asked = daemon(&folder.socket(), false, 2);
    let said = lines(&read_mail(
        &folder,
        &["mail/work/sorted/summary", "mail/work/inbox"],
    ));
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!(said[0]["unit"], "mail/work/inbox");
    let asks = heard(&asked, 2);
    assert_eq!(asks.len(), 2, "the rest unheld was read all the same");
    assert_eq!(asks[1]["act"], json!({"rest": {}}), "it wasn't asked for");
}

#[test]
fn the_rest_is_asked_for_only_when_a_part_is_wanted() {
    let folder = Folder::new("unwanted");
    let asked = daemon(&folder.socket(), true, 1);
    let said = lines(&read_mail(&folder, &["mail/work/inbox"]));
    assert_eq!(said.len(), 1, "{said:?}");
    let asks = heard(&asked, 1);
    assert_eq!(asks[0]["ask"], "list");
    assert!(
        asked.recv_timeout(Duration::from_millis(200)).is_err(),
        "the daemon was asked more with no part wanted"
    );
}
