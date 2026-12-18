//! Why a to-do rose, over the daemon's socket: a to-do that stood as
//! the daemon first kept its book bears no rising, one that comes after
//! rose new, a rising said noticed is spent, his put-off taken back is
//! a rising of its own, all of it stands through a start of the daemon,
//! one made ready by a check, which a start holds until that check
//! first ends, included, one such that stood as the book began rises
//! for nothing, and the journal is told of each as it is listed and as
//! it leaves; and a watch opened before the daemon's first telling is
//! answered only once the to-dos stand, so no surface takes a start
//! for every to-do rising; and a row back for a raising after his
//! done, where nobody could tell its session, says so.

use std::collections::BTreeMap;
use std::ffi::CString;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::process::Stdio;
use std::time::{Duration, Instant};

use daemon_client::{Client, Daemon};
use serde_json::{Value, json};

mod started;
mod watching;
use started::{begun, command, written};
use watching::{take, told};

/// The daemon over `dir` in its run `run`, serving a socket of that
/// run's with Joel's word and its book of risings kept in `dir`, and
/// what it says to its journal added to `dir/journal`.
fn served(dir: &Path, run: &str) -> Daemon {
    let folder = dir.join(run);
    fs::create_dir_all(&folder).unwrap();
    let socket = folder.join("to-do.sock");
    let journal = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("journal"))
        .unwrap();
    let mut command = command(dir, Path::new("none"));
    command
        .arg("--socket")
        .arg(&socket)
        .arg("--settled")
        .arg(dir.join("settled.json"))
        .arg("--rose")
        .arg(dir.join("state/rose.json"))
        .stderr(Stdio::from(journal));
    Daemon::served(begun(&mut command), socket, folder)
}

/// The quest's file of to-dos holding each of `ids`, every one ready
/// and the person's to say done, and beside them one that is ready
/// only once its check has passed, `held`, and a second such,
/// `checked`, wherever `came` is among them.
fn waiting(dir: &Path, ids: &[&str]) {
    let one = |id: &str, ready: bool| {
        json!({"id": id, "title": format!("Do {id}"), "ready": ready,
            "raisedAt": "2026-12-18T09:00:00Z",
            "owner": {"sandbox": "none", "address": "SKIFF1"},
            "doneWhen": {"by": "person"}})
    };
    let checked = |id: &str| {
        let mut checked = one(id, false);
        checked["readyWhen"] = json!({"check": "true"});
        checked
    };
    let mut items: Vec<Value> = ids.iter().map(|id| one(id, true)).collect();
    items.push(checked("held"));
    if ids.contains(&"came") {
        items.push(checked("checked"));
    }
    written(
        &dir.join("waiting/QEST-10.json"),
        &json!({"v": 2, "quest": "QEST-10", "items": items}).to_string(),
    );
}

/// What the journal was told of to-dos listed and leaving, a line
/// each, without the mark of how much it matters.
fn journal(dir: &Path) -> Vec<String> {
    let said = fs::read_to_string(dir.join("journal")).unwrap();
    said.lines()
        .filter(|line| line.contains("is listed") || line.contains("left the list"))
        .map(|line| {
            line.trim_start_matches(|mark| "<0123456789>".contains(mark))
                .to_owned()
        })
        .collect()
}

/// What the journal is told as the to-do `id` is listed.
fn listed(id: &str) -> String {
    format!("the to-do {id} of QEST-10, said by the session SKIFF1 on this machine, is listed")
}

/// What the journal is told as the to-do `id` leaves.
fn left(id: &str) -> String {
    format!(
        "the to-do {id} of QEST-10 left the list: the session SKIFF1, which said it, has \
         it in this machine's folder of to-dos no longer"
    )
}

/// A client watching the to-dos, and what it holds once `key` is told.
fn watching_for(daemon: &Daemon, key: &str) -> (Client, BTreeMap<String, Value>) {
    let mut client = daemon.client();
    let mut held = BTreeMap::new();
    take(
        &mut held,
        &client.ask(&json!({"id": 1, "ask": "watch", "kind": "to-do"})),
    );
    told(&mut client, &mut held, |held| held.contains_key(key));
    (client, held)
}

/// What the daemon answers `ask`, without the id it was asked under,
/// each line the watch is told before the answer taken into `held`.
fn asked(client: &mut Client, held: &mut BTreeMap<String, Value>, ask: &Value) -> Value {
    let mut asked = ask.clone();
    asked["id"] = json!(7);
    let mut answer = client.ask_hearing(&asked, |said| take(held, said));
    if let Some(answer) = answer.as_object_mut() {
        answer.remove("id");
    }
    answer
}

const STOOD: &str = "to-do:QEST-10:stood";
const CAME: &str = "to-do:QEST-10:came";
const CHECKED: &str = "to-do:QEST-10:checked";
const HELD: &str = "to-do:QEST-10:held";

/// The rising the to-do `key`, which a check makes ready, bears once
/// it is under now, as `held` comes to be told it; none where it
/// bears none.
fn checked(client: &mut Client, held: &mut BTreeMap<String, Value>, key: &str) -> Value {
    let ready = |held: &BTreeMap<String, Value>| {
        held.get(key).is_some_and(|record| record["state"] == "now")
    };
    told(client, held, ready);
    held[key].get("rose").cloned().unwrap_or(Value::Null)
}

/// The rising the to-do `came` bears once he put it off and took
/// that back.
fn put_off_and_back(client: &mut Client, held: &mut BTreeMap<String, Value>) -> Value {
    let put_off = json!({"ask": "act", "act": "notNow", "item": "QEST-10:came"});
    asked(client, held, &put_off);
    told(client, held, |held| held[CAME]["state"] == "later");
    assert_eq!(held[CAME].get("rose"), None, "put off, it says no rising");
    let back = held[CAME]["back"]["ask"].clone();
    asked(client, held, &back);
    told(client, held, |held| held[CAME]["state"] == "now");
    held[CAME]["rose"].clone()
}

#[test]
fn a_to_dos_record_says_why_it_rose_through_a_notice_a_put_off_and_a_start() {
    let dir = tempfile::tempdir().unwrap().keep();
    fs::create_dir_all(dir.join("waiting")).unwrap();
    waiting(&dir, &["stood"]);
    let daemon = served(&dir, "first");
    let (mut client, mut held) = watching_for(&daemon, STOOD);
    assert_eq!(
        (&held[STOOD]["state"], held[STOOD].get("rose")),
        (&json!("now"), None),
        "one that stood as the daemon first kept its book is said to have risen"
    );
    waiting(&dir, &["stood", "came"]);
    told(&mut client, &mut held, |held| held.contains_key(CAME));
    let rose = held[CAME]["rose"].clone();
    assert_eq!(
        (
            &rose["why"],
            rose["at"].is_string(),
            rose.get("spent"),
            held[STOOD].get("rose")
        ),
        (&json!("new"), true, None, None),
        "one that comes after rose new, unspent, and the row beside it rose for \
         nothing: {rose}"
    );
    let noticed = json!({"ask": "noticed", "item": "QEST-10:came", "at": rose["at"]});
    assert_eq!(
        asked(&mut client, &mut held, &noticed),
        json!({"noticed": true}),
        "a surface's word that it noticed that rising"
    );
    told(&mut client, &mut held, |held| {
        held[CAME]["rose"]["spent"] == true
    });
    assert_eq!(
        held[CAME]["rose"]["at"], rose["at"],
        "spent, it is the same rising"
    );
    let again = put_off_and_back(&mut client, &mut held);
    assert_eq!(
        (&again["why"], again.get("spent"), again["at"] == rose["at"]),
        (&json!("back"), None, false),
        "his put-off taken back is a rising of its own, unspent: {again}"
    );
    assert_eq!(
        asked(&mut client, &mut held, &noticed)["error"]["code"],
        "changed",
        "the first rising's token is refused of the second"
    );
    let stood = checked(&mut client, &mut held, HELD);
    let passed = checked(&mut client, &mut held, CHECKED);
    assert_eq!(
        (stood, &passed["why"]),
        (Value::Null, &json!("new")),
        "held by a check as the daemon first kept its book, a row rose as that \
         check first passed, or one that came after the book began didn't"
    );
    let seen = json!({"ask": "noticed", "item": "QEST-10:checked", "at": passed["at"]});
    asked(&mut client, &mut held, &seen);
    told(&mut client, &mut held, |held| {
        held[CHECKED]["rose"]["spent"] == true
    });
    let passed = held[CHECKED]["rose"].clone();
    drop((client, daemon));
    let daemon = served(&dir, "second");
    let (mut client, mut held) = watching_for(&daemon, CAME);
    assert_eq!(
        (&held[CAME]["rose"], held[STOOD].get("rose")),
        (&again, None),
        "a start of the daemon is no rising: each row says what it said before it"
    );
    assert_eq!(
        (
            checked(&mut client, &mut held, CHECKED),
            checked(&mut client, &mut held, HELD)
        ),
        (passed, Value::Null),
        "held by a start until its check first ended, a row that check makes \
         ready rose anew, or its notice was unspent"
    );
    waiting(&dir, &["stood"]);
    told(&mut client, &mut held, |held| !held.contains_key(CAME));
    assert_eq!(
        journal(&dir),
        [
            listed("held"),
            listed("stood"),
            listed("came"),
            listed("checked"),
            left("came"),
            left("checked"),
        ],
        "the journal is told of each as it is listed and as it leaves, once, through \
         the start"
    );
}

// A shell that opens its watch as the daemon starts was answered as
// heard whole with nothing held, before the daemon had read a to-do,
// and took each one told after as new. The daemon reads the file of
// what it found before its first telling, so a pipe there holds it at
// that point until the pipe is written.
#[test]
fn a_watch_opened_before_the_first_telling_is_answered_once_the_to_dos_stand() {
    let dir = tempfile::tempdir().unwrap().keep();
    fs::create_dir_all(dir.join("waiting")).unwrap();
    waiting(&dir, &["stood"]);
    let found = dir.join("verdicts.json");
    let pipe = CString::new(found.as_os_str().as_bytes()).expect("a path");
    // SAFETY: pipe is a C string that outlives the call, which keeps
    // nothing of it.
    let made = unsafe { libc::mkfifo(pipe.as_ptr(), 0o600) };
    assert_eq!(made, 0, "a pipe is made");
    let daemon = served(&dir, "held");
    let mut client = daemon.client();
    client.send(&json!({"id": 1, "ask": "watch", "kind": "to-do"}));
    // Opened to write, the pipe lets the daemon read it and go on to
    // its first telling.
    fs::write(&found, "{}").expect("the pipe is written");
    let mut held = BTreeMap::new();
    let first = client.heard();
    take(&mut held, &first);
    assert_eq!(
        (
            first["id"].clone(),
            held.get(STOOD).map(|record| &record["state"])
        ),
        (json!(1), Some(&json!("now"))),
        "a watch opened before the first telling was answered before the to-dos \
         stood, so it held none of them: {first}"
    );
}

// The daemon here follows no node, so nobody can tell a session his
// done: the to-do raised anew is back as it always was, and its
// record and the journal say why.
#[test]
fn a_done_row_back_for_a_raising_says_nobody_could_tell_its_session() {
    let dir = tempfile::tempdir().unwrap().keep();
    fs::create_dir_all(dir.join("waiting")).unwrap();
    waiting(&dir, &["stood"]);
    let daemon = served(&dir, "untold");
    let (mut client, mut held) = watching_for(&daemon, STOOD);
    let done = json!({"ask": "act", "act": "done", "item": "QEST-10:stood"});
    assert_eq!(
        asked(&mut client, &mut held, &done),
        json!({"done": true}),
        "his done on it"
    );
    told(&mut client, &mut held, |held| {
        held[STOOD]["state"] == "done"
    });
    let anew = json!({"id": "stood", "title": "Do stood", "ready": true,
        "raisedAt": "2026-12-18T10:00:00Z",
        "owner": {"sandbox": "none", "address": "SKIFF1"}, "doneWhen": {"by": "person"}});
    written(
        &dir.join("waiting/QEST-10.json"),
        &json!({"v": 2, "quest": "QEST-10", "items": [anew]}).to_string(),
    );
    told(&mut client, &mut held, |held| held[STOOD]["state"] == "now");
    let (rose, his) = (&held[STOOD]["rose"], &held[STOOD]["joel"]);
    assert_eq!(
        (&rose["why"], &rose["untold"], &his["untold"]),
        (&json!("again"), &json!(true), &json!(true)),
        "back for a raising after his done, with nobody to tell its session, the row \
         says so on his word and on its rising: {}",
        held[STOOD]
    );
    let line = "the to-do stood of QEST-10 waits on the person again though the person \
                marked it done";
    let said = || fs::read_to_string(dir.join("journal")).unwrap_or_default();
    let deadline = Instant::now() + Duration::from_secs(10);
    while !said().contains(line) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(
        said().matches(line).count(),
        1,
        "the journal is told of that return, once: {}",
        said()
    );
}
