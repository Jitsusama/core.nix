//! What the receptors caught, over the daemon's socket: a watch is told
//! each item a receptor keeps as its file is renamed into place, and
//! told it gone once the receptor names it no longer; a file unsound
//! keeps what was told and says the source is failing; and a receptors'
//! folder made after the daemon started, or removed and made again, is
//! heard all the same; and a change the reviews receptor keeps is told
//! apart from GitHub's of the same name, with where it opens only where
//! the daemon was told a place, which it takes only as https and a
//! host's name.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use daemon_client::{Client, Daemon};
use serde_json::{Value, json};

mod started;
mod watching;
use started::{alone, begun, command, written};
use watching::{take, told};

/// The daemon over `dir`, serving its socket, told the receptors keep
/// their items in `dir`'s `receptors`.
fn served(dir: PathBuf) -> Daemon {
    served_told(dir, &[])
}

/// The same, told `more` as well.
fn served_told(dir: PathBuf, more: &[&str]) -> Daemon {
    fs::create_dir_all(dir.join("waiting")).unwrap();
    let socket = dir.join("daemons/to-do.sock");
    let mut command = command(&dir, Path::new("none"));
    command
        .arg("--socket")
        .arg(&socket)
        .arg("--caught")
        .arg(dir.join("receptors"))
        .args(more);
    alone(|| Daemon::start(&mut command, socket, dir))
}

/// A watch on `daemon`, and what it was told as it began.
fn watching(daemon: &Daemon) -> (Client, BTreeMap<String, Value>) {
    let mut client = daemon.client();
    let mut held = BTreeMap::new();
    take(&mut held, &client.ask(&json!({"id": 1, "ask": "watch"})));
    (client, held)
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

/// The reviews receptor's items file naming `jsama/tern#12`, as it
/// writes one where its host said no author.
fn reviews(since: &str) -> String {
    json!({"source": "reviews", "realm": "home", "items": [{"repo": "jsama/tern",
        "number": 12, "reason": "review-asked", "since": since}]})
    .to_string()
}

const TERN_12: &str = "caught:github:jsama/tern#12";
const ELSEWHERE_12: &str = "caught:reviews:jsama/tern#12";
const ELSEWHERE_13: &str = "caught:reviews:jsama/tern#13";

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
    // Waited on, since the socket answers before the daemon's first
    // telling has said any source.
    stands(&daemon, "absent");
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

#[test]
fn a_review_asked_elsewhere_is_told_apart_with_where_it_opens_and_never_an_author() {
    let dir = tempfile::tempdir().unwrap().keep();
    fs::create_dir_all(dir.join("receptors")).unwrap();
    let daemon = served_told(dir, &["--reviews-at", "https://changes.example"]);
    let (mut client, mut held) = watching(&daemon);
    let receptors = daemon.folder().join("receptors");
    let since = ago(60);
    written(&receptors.join("github.items.json"), &github(&since, &[12]));
    written(&receptors.join("reviews.items.json"), &reviews(&since));
    told(&mut client, &mut held, |held| {
        held.contains_key(TERN_12) && held.contains_key(ELSEWHERE_12)
    });
    let order = held[ELSEWHERE_12]["order"].clone();
    assert_eq!(
        held[ELSEWHERE_12],
        json!({
            "key": ELSEWHERE_12, "kind": "caught", "source": "reviews",
            "item": "review-elsewhere",
            "repo": "jsama/tern", "number": 12, "reason": "review-asked",
            "since": since, "order": order, "cell": null, "at": "https://changes.example",
        }),
        "a review asked elsewhere is told by its change and where this machine says it opens"
    );
    assert_eq!(
        held[TERN_12]["item"], "review",
        "and in another word than GitHub's, which a reader from before it takes for nothing"
    );
    assert_eq!(
        held[TERN_12].get("at"),
        None,
        "GitHub's change of the same name is another, and says no place"
    );
    let mut orders = [TERN_12, ELSEWHERE_12].map(|key| held[key]["order"].as_u64());
    orders.sort_unstable();
    assert_eq!(
        orders,
        [Some(0), Some(1)],
        "and each of the two has a place of its own in the order"
    );
    assert_eq!(standing(&daemon), ("answering".to_owned(), String::new()));
    // The reviews receptor may say who wrote a change, as the address
    // its host gives one: the file is read, and the author never told.
    let authored = json!({"source": "reviews", "realm": "home", "items": [{"repo": "jsama/tern",
        "number": 13, "reason": "review-asked", "since": since,
        "by": "heron@harbour.example"}]});
    written(&receptors.join("reviews.items.json"), &authored.to_string());
    told(&mut client, &mut held, |held| {
        held.contains_key(ELSEWHERE_13) && !held.contains_key(ELSEWHERE_12)
    });
    assert_eq!(
        held[ELSEWHERE_13].get("by"),
        None,
        "a change whose author the receptor said is told without one: {held:?}"
    );
    assert_eq!(
        held[ELSEWHERE_13]["at"], "https://changes.example",
        "and opens where any of its receptor's does"
    );
    assert_eq!(standing(&daemon), ("answering".to_owned(), String::new()));
}

#[test]
fn a_review_asked_elsewhere_says_no_place_where_the_daemon_was_told_none() {
    let dir = tempfile::tempdir().unwrap().keep();
    fs::create_dir_all(dir.join("receptors")).unwrap();
    let daemon = served(dir);
    let (mut client, mut held) = watching(&daemon);
    let file = daemon.folder().join("receptors/reviews.items.json");
    written(&file, &reviews(&ago(60)));
    told(&mut client, &mut held, |held| {
        held.contains_key(ELSEWHERE_12)
    });
    assert_eq!(
        held[ELSEWHERE_12].get("at"),
        None,
        "with no place told, a change says none rather than one guessed"
    );
}

/// How `command` ended, and what it said, within five seconds. One
/// still running then took `place` and serves, so it is killed and the
/// case fails saying so, rather than waiting on it for good.
fn ended(mut command: Command, place: &str) -> (Option<i32>, String) {
    let mut child = begun(command.stderr(Stdio::piped()));
    let deadline = Instant::now() + Duration::from_secs(5);
    while child.try_wait().unwrap().is_none() {
        if Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("{place} was taken as a place: the daemon runs on");
        }
        thread::sleep(Duration::from_millis(10));
    }
    let ended = child.wait_with_output().unwrap();
    let said = String::from_utf8_lossy(&ended.stderr).into_owned();
    (ended.status.code(), said)
}

#[test]
fn a_place_that_is_more_than_https_and_a_host_is_refused_as_the_daemon_starts() {
    for place in [
        "http://changes.example",
        "https://changes.example/",
        "https://changes.example/pull",
        "https://someone@changes.example",
        "https://changes.example:8443",
        "https://changes.example?x=1",
        "https://Changes.example",
        "https://-changes.example",
        "https://changes.example.",
        "https://",
        "changes.example",
        "javascript:alert(1)",
    ] {
        let dir = tempfile::tempdir().unwrap();
        let mut command = command(dir.path(), Path::new("none"));
        command
            .arg("--socket")
            .arg(dir.path().join("daemons/to-do.sock"))
            .arg("--caught")
            .arg(dir.path().join("receptors"))
            .args(["--reviews-at", place]);
        let (code, said) = ended(command, place);
        assert_eq!(code, Some(64), "{place} was taken as a place: {said}");
        assert!(
            said.contains("--reviews-at wants https:// and a host's name"),
            "{place} was refused without saying what a place is: {said}"
        );
    }
}
