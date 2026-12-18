//! His not-now taken back, over the daemon's socket: the record of a
//! to-do he put off gives the ask that takes it back, the ask sent as it
//! was given drops his put-off from his file and the to-do waits on him
//! again, one with none to take back is refused with nothing changed,
//! and the journal is told one line of each taking and of each refusal.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use daemon_client::{Client, Daemon};
use serde_json::{Value, json};

mod started;
mod watching;
use started::{begun, command, written};
use watching::{take, told};

/// The daemon over `dir`, serving its socket with Joel's word kept
/// beside it, and what it says to its journal written to `dir/journal`,
/// each line there by the time the ask that made it is answered.
fn served(dir: PathBuf) -> Daemon {
    let socket = dir.join("daemons/to-do.sock");
    let journal = fs::File::create(dir.join("journal")).unwrap();
    let mut command = command(&dir, Path::new("none"));
    command
        .arg("--socket")
        .arg(&socket)
        .arg("--settled")
        .arg(dir.join("settled.json"))
        .stderr(Stdio::from(journal));
    Daemon::served(begun(&mut command), socket, dir)
}

/// What the journal was told of a not-now taken back or not, a line
/// each, without the mark of how much it matters.
fn journal(dir: &Path) -> Vec<String> {
    let said = fs::read_to_string(dir.join("journal")).unwrap();
    said.lines()
        .filter(|line| line.contains("todo: "))
        .map(|line| {
            line.trim_start_matches(|mark| "<0123456789>".contains(mark))
                .to_owned()
        })
        .collect()
}

/// The answer to `ask`, asked under `id` on a watching client, taking
/// in each line the watch is told before it.
fn answered(
    client: &mut Client,
    held: &mut BTreeMap<String, Value>,
    id: u64,
    ask: &Value,
) -> Value {
    let mut ask = ask.clone();
    ask["id"] = json!(id);
    client.ask_hearing(&ask, |said| take(held, said))
}

#[test]
fn his_not_now_is_taken_back_as_its_record_asks_and_the_journal_is_told_each() {
    let dir = tempfile::tempdir().unwrap().keep();
    fs::create_dir_all(dir.join("waiting")).unwrap();
    let later = json!({"id": "later", "title": "Later", "ready": true,
        "owner": {"sandbox": "none"}, "doneWhen": {"by": "person"}});
    written(
        &dir.join("waiting/QEST-10.json"),
        &json!({"v": 2, "quest": "QEST-10", "items": [later]}).to_string(),
    );
    let daemon = served(dir);
    let mut client = daemon.client();
    let mut held = BTreeMap::new();
    let key = "to-do:QEST-10:later";
    take(
        &mut held,
        &client.ask(&json!({"id": 1, "ask": "watch", "kind": "to-do"})),
    );
    told(&mut client, &mut held, |held| held.contains_key(key));
    assert_eq!(
        (&held[key]["state"], &held[key]["back"]),
        (&json!("now"), &Value::Null),
        "one he has not put off gives no ask to take a put-off back"
    );
    let put_off = json!({"ask": "act", "act": "notNow", "item": "QEST-10:later"});
    assert_eq!(
        answered(&mut client, &mut held, 2, &put_off)["done"],
        true,
        "his put-off"
    );
    told(&mut client, &mut held, |held| held[key]["state"] == "later");
    let back = held[key]["back"]["ask"].clone();
    assert_eq!(
        back,
        json!({"ask": "act", "act": "notNowBack", "item": "QEST-10:later"}),
        "put off, its record gives the ask that takes that back"
    );
    assert_eq!(
        answered(&mut client, &mut held, 3, &back),
        json!({"id": 3, "done": true}),
        "asked as the record gives it"
    );
    told(&mut client, &mut held, |held| held[key]["state"] == "now");
    let settled: Value =
        serde_json::from_str(&fs::read_to_string(daemon.folder().join("settled.json")).unwrap())
            .unwrap();
    assert_eq!(
        (&held[key]["joel"], &held[key]["back"], &settled["notNow"]),
        (&Value::Null, &Value::Null, &json!({})),
        "it waits on him as one he never answered, and his file holds no put-off"
    );
    let none = json!({"ask": "act", "act": "notNowBack", "item": "Q:none"});
    let again = answered(&mut client, &mut held, 4, &back);
    let gone = answered(&mut client, &mut held, 5, &none);
    assert_eq!(
        [&again["error"]["code"], &gone["error"]["code"]],
        [&json!("no-not-now"), &json!("unknown-item")],
        "with none to take back, and on no to-do held, it is refused"
    );
    assert_eq!(
        journal(daemon.folder()),
        [
            r#"todo: he took back his not-now on "QEST-10:later""#,
            r#"todo: his not-now on "QEST-10:later" was not taken back: none of his stands on it"#,
            r#"todo: his not-now on "Q:none" was not taken back: no such to-do is told now"#,
        ],
        "the journal is told one line of the taking and one of each refusal, with why"
    );
}
