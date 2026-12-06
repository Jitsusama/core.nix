//! What the receptors caught, over the daemon's socket: a watch is told
//! each item a receptor keeps as its file is renamed into place, and
//! told it gone once the receptor names it no longer; a file unsound
//! keeps what was told and says the source is failing; and a receptors'
//! folder made after the daemon started, or removed and made again, is
//! heard all the same.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use daemon_client::{Client, Daemon};
use serde_json::{Value, json};

#[expect(
    dead_code,
    reason = "these read the daemon's socket alone, and never its verdicts"
)]
mod common;
use common::{command, written};

/// The daemon over `dir`, serving its socket, told the receptors keep
/// their items in `dir`'s `receptors`.
fn served(dir: PathBuf) -> Daemon {
    fs::create_dir_all(dir.join("waiting")).unwrap();
    let socket = dir.join("daemons/to-do.sock");
    let mut command = command(&dir, Path::new("none"));
    command
        .arg("--socket")
        .arg(&socket)
        .arg("--caught")
        .arg(dir.join("receptors"));
    Daemon::start(&mut command, socket, dir)
}

/// Takes in one line a watch is told: its records, those that changed
/// and the keys gone.
fn take(held: &mut BTreeMap<String, Value>, said: &Value) {
    for record in said["records"]
        .as_array()
        .or_else(|| said["changed"].as_array())
        .into_iter()
        .flatten()
    {
        held.insert(record["key"].as_str().unwrap().to_owned(), record.clone());
    }
    for key in said["gone"].as_array().into_iter().flatten() {
        held.remove(key.as_str().unwrap());
    }
}

/// A watch on `daemon`, and what it was told as it began.
fn watching(daemon: &Daemon) -> (Client, BTreeMap<String, Value>) {
    let mut client = daemon.client();
    let mut held = BTreeMap::new();
    take(&mut held, &client.ask(&json!({"id": 1, "ask": "watch"})));
    (client, held)
}

/// Takes in what the watch is told until `wanted` holds of it.
fn told(
    client: &mut Client,
    held: &mut BTreeMap<String, Value>,
    wanted: impl Fn(&BTreeMap<String, Value>) -> bool,
) {
    while !wanted(held) {
        take(held, &client.heard());
    }
}

/// How the daemon's health says its reading of the receptors' folder
/// stands: its state, and the reason for one failing.
fn standing(daemon: &Daemon) -> (String, String) {
    let health = daemon.client().ask(&json!({"id": 0, "ask": "health"}));
    let said = &health["sources"]["caught"];
    let word = |name: &str| said[name].as_str().unwrap_or("unsaid").to_owned();
    (word("state"), word("reason"))
}

/// Waits until the daemon says its reading stands as `state`.
fn stands(daemon: &Daemon, state: &str) {
    daemon_client::until(
        &format!("the receptors' folder never stood {state}"),
        || standing(daemon).0 == state,
    );
}

/// A time `seconds` before now, as a receptor writes one.
fn ago(seconds: i64) -> String {
    let now = jiff::Timestamp::now().as_second();
    jiff::Timestamp::from_second(now - seconds)
        .unwrap()
        .to_string()
}

/// GitHub's items file naming `changes` of `jsama/tern`, each first read
/// a minute ago, as its receptor writes it.
fn github(since: &str, changes: &[u64]) -> String {
    let items: Vec<Value> = changes
        .iter()
        .map(|number| {
            json!({"repo": "jsama/tern", "number": number, "reason": "review-asked",
                "since": since, "by": "osprey-dev"})
        })
        .collect();
    json!({"source": "github", "realm": "home", "items": items}).to_string()
}

const TERN_12: &str = "caught:github:jsama/tern#12";

#[test]
fn a_watch_is_told_a_change_as_its_file_lands_and_told_it_gone_once_unnamed() {
    let dir = tempfile::tempdir().unwrap().keep();
    fs::create_dir_all(dir.join("receptors")).unwrap();
    let daemon = served(dir);
    let (mut client, mut held) = watching(&daemon);
    assert!(!held.contains_key(TERN_12), "nothing is kept yet: {held:?}");
    let since = ago(60);
    let file = daemon.folder().join("receptors/github.items.json");
    written(&file, &github(&since, &[12]));
    told(&mut client, &mut held, |held| held.contains_key(TERN_12));
    assert_eq!(
        held[TERN_12],
        json!({
            "key": TERN_12, "kind": "caught", "source": "github", "item": "review",
            "repo": "jsama/tern", "number": 12, "reason": "review-asked",
            "since": since, "order": 0, "cell": null,
        }),
        "a review asked is told by its change, and never by its author"
    );
    assert_eq!(standing(&daemon), ("answering".to_owned(), String::new()));
    written(&file, &github(&since, &[]));
    told(&mut client, &mut held, |held| !held.contains_key(TERN_12));
}

#[test]
fn a_call_and_a_change_slack_links_are_each_told_in_their_own_word() {
    let dir = tempfile::tempdir().unwrap().keep();
    fs::create_dir_all(dir.join("receptors")).unwrap();
    let daemon = served(dir);
    let (mut client, mut held) = watching(&daemon);
    let receptors = daemon.folder().join("receptors");
    let slack = json!({"source": "slack", "realm": "home", "items": [{"repo": "jsama/skiff",
        "number": 3, "reason": "review-asked", "since": ago(120)}]});
    written(&receptors.join("slack.items.json"), &slack.to_string());
    let calls = json!({"source": "calls", "realm": "home", "items": [{"event": "evt-7f3a",
        "reason": "summary-written", "since": ago(30)}]});
    written(&receptors.join("calls.items.json"), &calls.to_string());
    told(&mut client, &mut held, |held| {
        held.contains_key("caught:slack:jsama/skiff#3")
            && held.get("caught:calls:evt-7f3a").map(|call| &call["order"]) == Some(&json!(0))
    });
    let call = &held["caught:calls:evt-7f3a"];
    assert_eq!(
        (&call["item"], &call["event"], &call["reason"]),
        (
            &json!("call"),
            &json!("evt-7f3a"),
            &json!("summary-written")
        ),
        "a call is told by its event: {call}"
    );
    let link = &held["caught:slack:jsama/skiff#3"];
    assert_eq!(
        (&link["item"], &link["order"]),
        (&json!("slack-link"), &json!(1)),
        "the newest is first: {link}"
    );
}

#[test]
fn a_file_unsound_keeps_what_was_told_and_says_the_source_is_failing() {
    let dir = tempfile::tempdir().unwrap().keep();
    fs::create_dir_all(dir.join("receptors")).unwrap();
    let daemon = served(dir);
    let (mut client, mut held) = watching(&daemon);
    let file = daemon.folder().join("receptors/github.items.json");
    written(&file, &github(&ago(60), &[12]));
    told(&mut client, &mut held, |held| held.contains_key(TERN_12));
    written(
        &file,
        r#"{"source": "github", "realm": "home", "items": [{"loud": 1}]}"#,
    );
    stands(&daemon, "failing");
    assert_eq!(
        standing(&daemon).1,
        "github's items aren't read: it isn't shaped as an items file is",
        "an unsound file is said in words that say nothing it holds"
    );
    let (_, held) = watching(&daemon);
    assert!(
        held.contains_key(TERN_12),
        "what was last read is kept: {held:?}"
    );
}

#[test]
fn a_receptors_folder_made_later_or_made_again_is_heard() {
    let dir = tempfile::tempdir().unwrap().keep();
    let daemon = served(dir);
    let (mut client, mut held) = watching(&daemon);
    assert_eq!(standing(&daemon).0, "absent", "no folder is there yet");
    let receptors = daemon.folder().join("receptors");
    // Made under a folder of its own made with it, as mycelium's state
    // is on a machine whose receptors start after the daemon.
    fs::create_dir_all(&receptors).unwrap();
    stands(&daemon, "answering");
    let file = receptors.join("github.items.json");
    written(&file, &github(&ago(60), &[12]));
    told(&mut client, &mut held, |held| held.contains_key(TERN_12));
    fs::remove_file(&file).unwrap();
    fs::remove_dir(&receptors).unwrap();
    told(&mut client, &mut held, |held| !held.contains_key(TERN_12));
    stands(&daemon, "absent");
    fs::create_dir_all(&receptors).unwrap();
    stands(&daemon, "answering");
    written(&file, &github(&ago(60), &[12]));
    told(&mut client, &mut held, |held| held.contains_key(TERN_12));
}
