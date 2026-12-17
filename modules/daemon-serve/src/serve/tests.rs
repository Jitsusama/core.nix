//! The serving side's cases: watches by kind, place and pace, what a
//! daemon hears of them, its own asks and how its sources stand, each
//! asked over a socket as the shell asks.

mod hang_ups;
mod paces;
mod threads;
mod told_every;

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, channel};

use daemon_client::Client;

use super::*;

const ROWS: Domain = Domain {
    name: "agents",
    kinds: &["row", "summary"],
    sole: &[],
    named_only: &[],
};

/// A folder of the test's own, gone when it ends.
struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn served(name: &str, own: Own) -> (Arc<Shared>, Client, Folder) {
    let folder = std::env::temp_dir().join(format!("daemon-serve-{name}-{}", std::process::id()));
    let socket = folder.join("daemon.sock");
    let shared = Shared::new(ROWS, own);
    accept(
        Arc::clone(&shared),
        listen(&socket).expect("the socket is bound"),
    );
    (shared, Client::connect(&socket), Folder(folder))
}

/// What `told` hears within the client's own patience, so a heed that
/// never comes fails the case rather than hanging it: its sender lives in
/// the daemon for as long as the test runs, so a bare `recv` never ends.
fn in_time<T>(told: &Receiver<T>) -> Option<T> {
    told.recv_timeout(Duration::from_secs(10)).ok()
}

fn row(place: &str, id: &str, name: &str) -> Value {
    json!({"key": format!("row:{place}:{id}"), "kind": "row", "row": {"name": name}})
}

#[test]
fn a_watch_is_answered_whole_then_told_only_what_moved() {
    let (shared, mut client, _folder) = served("moved", Box::new(|_| None));
    shared.change(
        vec![row("agents", "O", "kelp"), row("agents", "P", "reef")],
        json!({}),
    );
    let answer = client.ask(&json!({"id": 1, "ask": "watch", "kind": "row"}));
    assert_eq!(
        answer["records"].as_array().map(Vec::len),
        Some(2),
        "both rows, whole"
    );
    shared.change(vec![row("agents", "O", "harbour")], json!({}));
    let told = client.heard();
    assert_eq!(
        told["changed"],
        json!([row("agents", "O", "harbour")]),
        "the row that moved"
    );
    assert_eq!(
        told["gone"],
        json!(["row:agents:P"]),
        "and the key that went"
    );
}

#[test]
fn a_mend_tells_only_what_moved_and_holds_the_rest_as_it_was() {
    let (shared, mut client, _folder) = served("mend", Box::new(|_| None));
    shared.mend(
        vec![row("agents", "P", "reef"), row("agents", "O", "kelp")],
        &[],
        json!({}),
    );
    client.ask(&json!({"id": 1, "ask": "watch", "kind": "row"}));
    shared.mend(
        vec![row("agents", "O", "kelp"), row("agents", "Q", "tide")],
        &["row:agents:P".to_owned(), "row:agents:Z".to_owned()],
        json!({}),
    );
    let told = client.heard();
    assert_eq!(
        told["changed"],
        json!([row("agents", "Q", "tide")]),
        "the new row alone, not the one given as it was"
    );
    assert_eq!(
        told["gone"],
        json!(["row:agents:P"]),
        "the key that went, not one never held"
    );
    let whole = client.ask(&json!({"id": 2, "ask": "list", "kind": "row"}));
    assert_eq!(
        whole["records"],
        json!([row("agents", "O", "kelp"), row("agents", "Q", "tide")]),
        "what's held after, in its keys' order"
    );
}

#[test]
fn a_watch_of_some_fields_hears_them_alone_and_only_as_they_move() {
    let (shared, mut client, _folder) = served("fields", Box::new(|_| None));
    let kelp = |name: &str, order: u64| json!({"key": "row:agents:O", "row": {"name": name}, "order": order});
    shared.change(vec![kelp("kelp", 100)], json!({}));
    let asked = json!({"id": 1, "ask": "watch", "kind": "row", "fields": ["order"]});
    assert_eq!(
        client.ask(&asked)["records"],
        json!([{"key": "row:agents:O", "order": 100}]),
        "its key and its field"
    );
    // Renamed, which the watch doesn't hear, then used, which it does.
    shared.change(vec![kelp("reef", 100)], json!({}));
    shared.change(vec![kelp("reef", 200)], json!({}));
    assert_eq!(
        client.heard()["changed"],
        json!([{"key": "row:agents:O", "order": 200}]),
        "only the use, and only its field"
    );
}

#[test]
fn a_mend_tells_a_watch_of_some_fields_only_as_they_move() {
    let (shared, mut client, _folder) = served("mend-fields", Box::new(|_| None));
    let kelp = |name: &str, order: u64| json!({"key": "row:agents:O", "row": {"name": name}, "order": order});
    shared.mend(vec![kelp("kelp", 100)], &[], json!({}));
    client.ask(&json!({"id": 1, "ask": "watch", "kind": "row", "fields": ["order"]}));
    // Each read against how it was before the mend, not as it's held now.
    shared.mend(vec![kelp("reef", 100)], &[], json!({}));
    shared.mend(vec![kelp("reef", 200)], &[], json!({}));
    assert_eq!(
        client.heard()["changed"],
        json!([{"key": "row:agents:O", "order": 200}]),
        "only the use, and only its field"
    );
}

#[test]
fn a_mend_tells_a_paced_watch_a_record_new_to_it_at_once() {
    let (shared, mut client, _folder) = served("mend-paced", Box::new(|_| None));
    shared.mend(vec![row("agents", "O", "kelp")], &[], json!({}));
    client.ask(&json!({"id": "all", "ask": "watch", "kind": "row", "every": 60_000}));
    shared.mend(vec![row("agents", "O", "harbour")], &[], json!({}));
    // Only the new row is given: it's new to the watch by how it was
    // before the mend, which held none under its key.
    shared.mend(vec![row("agents", "Q", "tide")], &[], json!({}));
    client.send(&json!({"id": "health", "ask": "health"}));
    let told = client.heard();
    assert_eq!(
        (&told["id"], &told["changed"]),
        (
            &json!("all"),
            &json!([row("agents", "O", "harbour"), row("agents", "Q", "tide")])
        ),
        "the new row at once, with the move held back before it: {told}"
    );
}

#[test]
fn a_list_and_a_whole_answer_keep_the_order_the_daemon_gave() {
    let (shared, mut client, _folder) = served("order", Box::new(|_| None));
    // Given against the order of their keys, as windows are given the
    // one used last first.
    shared.change(
        vec![row("agents", "P", "reef"), row("agents", "O", "kelp")],
        json!({}),
    );
    let keys = |answer: &Value| -> Vec<String> {
        let records = answer["records"].as_array().cloned().unwrap_or_default();
        records
            .iter()
            .map(|record| record["key"].to_string())
            .collect()
    };
    let given = [r#""row:agents:P""#, r#""row:agents:O""#];
    assert_eq!(
        keys(&client.ask(&json!({"id": 1, "ask": "list", "kind": "row"}))),
        given,
        "listed"
    );
    assert_eq!(
        keys(&client.ask(&json!({"id": 2, "ask": "watch", "kind": "row"}))),
        given,
        "watched"
    );
}

#[test]
fn a_list_keeps_the_order_given_last_though_no_record_changed() {
    let (shared, mut client, _folder) = served("reorder", Box::new(|_| None));
    shared.change(
        vec![row("agents", "P", "reef"), row("agents", "O", "kelp")],
        json!({}),
    );
    client.ask(&json!({"id": "open", "ask": "watch", "kind": "row"}));
    // The same records in another order, each unchanged: no daemon here
    // gives one yet, since windows' order rides a field of their own.
    shared.change(
        vec![row("agents", "O", "kelp"), row("agents", "P", "reef")],
        json!({}),
    );
    client.send(&json!({"id": "health", "ask": "health"}));
    let next = client.heard();
    assert_eq!(next["id"], "health", "the open watch heard nothing: {next}");
    let given_last = json!([row("agents", "O", "kelp"), row("agents", "P", "reef")]);
    let listed = client.ask(&json!({"id": 1, "ask": "list", "kind": "row"}));
    assert_eq!(
        listed["records"], given_last,
        "listed in the order given last"
    );
    let watched = client.ask(&json!({"id": 2, "ask": "watch", "kind": "row"}));
    assert_eq!(
        watched["records"], given_last,
        "watched in the order given last"
    );
}

#[test]
fn a_list_of_a_place_has_only_its_rows() {
    let (shared, mut client, _folder) = served("listed", Box::new(|_| None));
    shared.change(
        vec![row("agents", "O", "kelp"), row("mail", "m", "hi")],
        json!({}),
    );
    let asked = json!({"id": 1, "ask": "list", "kind": "row", "place": "mail"});
    assert_eq!(
        client.ask(&asked)["records"],
        json!([row("mail", "m", "hi")]),
        "only Mail's row"
    );
}

#[test]
fn a_daemon_reads_the_keys_its_watches_name() {
    let (shared, mut client, _folder) = served("keyed", Box::new(|_| None));
    shared.change(vec![row("agents", "O", "kelp")], json!({}));
    client.ask(&json!({"id": 1, "ask": "watch", "kind": "row"}));
    client.ask(&json!({"id": 2, "ask": "watch", "keys": ["row:agents:O"]}));
    assert_eq!(
        shared.keys_watched().into_iter().collect::<Vec<_>>(),
        vec!["row:agents:O".to_owned()],
        "the one key named"
    );
    client.ask(&json!({"id": 2, "ask": "unwatch"}));
    assert!(shared.keys_watched().is_empty(), "none once it's unwatched");
}

#[test]
fn a_watch_of_a_place_hears_only_its_rows() {
    let (shared, mut client, _folder) = served("place", Box::new(|_| None));
    shared.change(
        vec![row("agents", "O", "kelp"), row("mail", "m", "hi")],
        json!({}),
    );
    let asked = json!({"id": 1, "ask": "watch", "kind": "row", "place": "agents"});
    let answer = client.ask(&asked);
    assert_eq!(
        answer["records"],
        json!([row("agents", "O", "kelp")]),
        "only Agents' row"
    );
    shared.change(vec![row("agents", "O", "reef")], json!({}));
    let told = client.heard();
    assert_eq!(
        told["changed"],
        json!([row("agents", "O", "reef")]),
        "only Agents' row"
    );
    assert!(
        told.get("gone").is_none(),
        "Mail's row going is another place's: {told}"
    );
}

#[test]
fn a_paced_watch_is_told_all_that_moved_in_one_line_once_its_pace_is_up() {
    let (shared, mut client, _folder) = served("paced", Box::new(|_| None));
    shared.change(
        vec![row("agents", "O", "kelp"), row("agents", "P", "reef")],
        json!({}),
    );
    let pace = Duration::from_millis(300);
    client.ask(&json!({"id": 1, "ask": "watch", "kind": "row", "every": 300}));
    let began = Instant::now();
    shared.change(
        vec![row("agents", "O", "harbour"), row("agents", "P", "reef")],
        json!({}),
    );
    shared.change(vec![row("agents", "O", "buoy")], json!({}));
    let told = client.heard();
    assert!(
        began.elapsed() >= pace,
        "told before its pace was up: {told}"
    );
    assert_eq!(
        told["changed"],
        json!([row("agents", "O", "buoy")]),
        "the row as it last read, once"
    );
    assert_eq!(
        told["gone"],
        json!(["row:agents:P"]),
        "and the key that went"
    );
}

#[test]
fn a_watch_asked_again_keeps_on_at_its_new_pace_and_tells_what_it_held_back() {
    let (shared, mut client, _folder) = served("kept", Box::new(|_| None));
    shared.change(
        vec![row("agents", "O", "kelp"), row("agents", "P", "reef")],
        json!({}),
    );
    let watch = json!({"id": "all", "ask": "watch", "kind": "row", "place": "agents"});
    client.ask(&watch);
    let mut shut = watch.clone();
    shut["every"] = json!(60_000);
    client.send(&shut);
    // Asks are answered in turn, so once this is, the watch is paced.
    client.ask(&json!({"id": "paced", "ask": "health"}));
    shared.change(vec![row("agents", "O", "harbour")], json!({}));
    shared.change(vec![row("agents", "O", "buoy")], json!({}));
    client.send(&json!({"id": "health", "ask": "health"}));
    let next = client.heard();
    assert_eq!(
        next["id"], "health",
        "paced, it was told nothing yet, and asked again nothing whole: {next}"
    );
    client.send(&watch);
    let told = client.heard();
    assert_eq!(
        (&told["id"], &told["changed"], &told["gone"]),
        (
            &json!("all"),
            &json!([row("agents", "O", "buoy")]),
            &json!(["row:agents:P"])
        ),
        "at once again, it's told at once all it held back, in one line"
    );
}

#[test]
fn a_paced_watch_is_told_a_record_new_to_it_at_once_with_all_it_held_back() {
    let (shared, mut client, _folder) = served("arrived", Box::new(|_| None));
    shared.change(vec![row("agents", "O", "kelp")], json!({}));
    client.ask(&json!({"id": "all", "ask": "watch", "kind": "row", "every": 60_000}));
    shared.change(vec![row("agents", "O", "harbour")], json!({}));
    // A session started while the launcher is shut: its row is told at
    // once, so the launcher opened a moment later holds it in its place
    // rather than hearing of it after its first frame, when it goes last.
    shared.change(
        vec![row("agents", "Q", "lantern"), row("agents", "O", "harbour")],
        json!({}),
    );
    client.send(&json!({"id": "health", "ask": "health"}));
    let told = client.heard();
    assert_eq!(
        (&told["id"], &told["changed"]),
        (
            &json!("all"),
            &json!([row("agents", "O", "harbour"), row("agents", "Q", "lantern")])
        ),
        "the new row at once, with the move held back before it: {told}"
    );
    assert_eq!(client.heard()["id"], "health", "then health, asked after");
    shared.change(
        vec![row("agents", "Q", "lantern"), row("agents", "O", "buoy")],
        json!({}),
    );
    client.send(&json!({"id": "again", "ask": "health"}));
    assert_eq!(
        client.heard()["id"],
        "again",
        "a row that only moved waits for its pace again"
    );
}

#[test]
fn a_daemon_hears_each_watch_begin_and_end() {
    let (shared, mut client, folder) = served("heeded", Box::new(|_| None));
    let (telling, told) = channel();
    shared.on_watches(Box::new(move || {
        let _ = telling.send(());
    }));
    assert!(!shared.watches("row", "agents"), "nothing watches yet");
    let watch = json!({"id": 1, "ask": "watch", "kind": "row", "place": "agents"});
    client.ask(&watch);
    assert!(in_time(&told).is_some(), "told as it begins");
    assert!(shared.watches("row", "agents"), "its place is watched");
    assert!(!shared.watches("row", "mail"), "another isn't");
    client.ask(&json!({"id": 1, "ask": "unwatch"}));
    assert!(in_time(&told).is_some(), "told as it's unwatched");
    assert!(!shared.watches("row", "agents"), "unwatched, it isn't");
    let mut another = Client::connect(&folder.0.join("daemon.sock"));
    another.ask(&watch);
    assert!(in_time(&told).is_some(), "told as the other begins");
    drop(another);
    assert!(in_time(&told).is_some(), "told as its connection ends");
    assert!(!shared.watches("row", "agents"), "its watch went with it");
}

#[test]
fn a_daemon_hears_a_paced_watch_drop_its_pace_and_nothing_else_of_it() {
    let (shared, mut client, _folder) = served("unpaced", Box::new(|_| None));
    let (telling, told) = channel();
    shared.on_unpaced(Box::new(move || {
        let _ = telling.send(());
    }));
    let watch = json!({"id": "all", "ask": "watch", "kind": "row", "place": "agents"});
    // Asks are answered in turn, so once health is, what came before it
    // was heeded or wasn't.
    client.ask(&watch);
    let mut kept_on = |asked: &Value| {
        client.send(asked);
        client.ask(&json!({"id": "after", "ask": "health"}));
    };
    kept_on(&watch);
    assert!(
        told.try_recv().is_err(),
        "begun with no pace and kept on so, it dropped none"
    );
    let mut shut = watch.clone();
    shut["every"] = json!(60_000);
    kept_on(&shut);
    shut["every"] = json!(30_000);
    kept_on(&shut);
    assert!(
        told.try_recv().is_err(),
        "paced, and at another pace, nothing looks at it yet"
    );
    kept_on(&watch);
    assert!(told.try_recv().is_ok(), "told as it drops its pace");
    assert!(told.try_recv().is_err(), "and once");
}

#[test]
fn the_daemons_own_asks_are_its_to_answer() {
    let (telling, told) = channel();
    let own: Own = Box::new(move |said| {
        (said["ask"] == "sharing").then(|| {
            let _ = telling.send(said["sharing"].clone());
            json!({"sharing": said["sharing"]})
        })
    });
    let (_shared, mut client, _folder) = served("own", own);
    let answer = client.ask(&json!({"id": 1, "ask": "sharing", "sharing": true}));
    assert_eq!(
        answer,
        json!({"id": 1, "sharing": true}),
        "answered by the daemon"
    );
    assert_eq!(in_time(&told), Some(json!(true)), "which heard it");
    let refused = client.ask(&json!({"id": 2, "ask": "dance"}));
    assert_eq!(
        refused["error"]["code"], "unknown-ask",
        "one it doesn't know is refused"
    );
    let hello = client.ask(&json!({"id": 3, "ask": "hello"}));
    assert_eq!(
        (hello["domain"].as_str(), hello["version"].as_u64()),
        (Some("agents"), Some(1))
    );
}

#[test]
fn a_record_read_on_get_is_read_as_asked_and_never_held() {
    let (shared, mut client, _folder) = served("read", Box::new(|_| None));
    let reads = Arc::new(Mutex::new(0));
    let counted = Arc::clone(&reads);
    shared.read_on_get(
        &["summary"],
        Box::new(move |key| {
            let mut read = counted.lock().expect("the count is held");
            *read += 1;
            Some(json!({"key": key, "kind": "summary", "read": *read}))
        }),
    );
    shared.change(vec![row("agents", "O", "kelp")], json!({}));
    let got = client.ask(&json!({"id": 1, "ask": "get",
        "keys": ["summary:agents", "row:agents:O"]}));
    assert_eq!(
        got["records"],
        json!([
            {"key": "summary:agents", "kind": "summary", "read": 1},
            row("agents", "O", "kelp"),
        ]),
        "read as asked beside what's held, in the order asked"
    );
    let again = client.ask(&json!({"id": 2, "ask": "get", "keys": ["summary:agents"]}));
    assert_eq!(again["records"][0]["read"], 2, "read afresh each get");
    let listed = client.ask(&json!({"id": 3, "ask": "list"}));
    assert_eq!(
        listed["records"],
        json!([row("agents", "O", "kelp")]),
        "and never held, so never listed"
    );
    assert_eq!(
        *reads.lock().expect("the count is held"),
        2,
        "read only on a get"
    );
}

#[test]
fn a_peered_ask_is_answered_knowing_who_asked() {
    let own: Own = Box::new(|said| (said["ask"] == "who").then(|| json!({"who": "unknown"})));
    let (shared, mut client, _folder) = served("peered", own);
    // The peer's credentials, as the kernel gives them for the socket, are
    // this test's process, which is what asked.
    shared.peered(
        &["who"],
        Box::new(|_, stream| hang_up::pid_of(stream).map(|pid| json!({"who": pid}))),
    );
    let answer = client.ask(&json!({"id": 1, "ask": "who"}));
    assert_eq!(
        answer,
        json!({"id": 1, "who": std::process::id()}),
        "answered by what knows its connection, not by the plain own asks"
    );
}

#[test]
fn a_slow_ask_holds_up_no_ask_after_it() {
    let (letting, waiting) = channel::<()>();
    let waiting = Mutex::new(waiting);
    let own: Own = Box::new(move |said| {
        (said["ask"] == "share").then(|| {
            // As a share waits on the desktop's portal for Joel to pick.
            let _ = waiting.lock().map(|waiting| waiting.recv());
            json!({"done": true})
        })
    });
    let (shared, mut client, _folder) = served("slow", own);
    shared.slow(&["share"]);
    client.send(&json!({"id": 1, "ask": "share"}));
    let hello = client.ask(&json!({"id": 2, "ask": "hello"}));
    assert_eq!(
        hello["state"], "answering",
        "answered while the share waits: {hello}"
    );
    letting.send(()).expect("the share is let go");
    assert_eq!(
        client.heard(),
        json!({"id": 1, "done": true}),
        "the share answered once it's done"
    );
}

#[test]
fn health_says_why_a_source_stands_as_it_does_and_every_other_line_its_word() {
    let (shared, mut client, _folder) = served("reason", Box::new(|_| None));
    let why = "Tuple's stream ended";
    shared.change(
        Vec::new(),
        json!({"tuple": {"state": "refused", "reason": why}}),
    );
    let hello = client.ask(&json!({"id": 1, "ask": "hello"}));
    assert_eq!(
        hello["sources"],
        json!({"tuple": "refused"}),
        "hello says the word"
    );
    let health = client.ask(&json!({"id": 2, "ask": "health"}));
    assert_eq!(
        health["sources"],
        json!({"tuple": {"state": "refused", "reason": why}}),
        "health says why"
    );
    client.ask(&json!({"id": 3, "ask": "watch", "kind": "row"}));
    shared.change(Vec::new(), json!({"tuple": "answering"}));
    assert_eq!(
        client.heard(),
        json!({"id": 3, "sources": {"tuple": "answering"}}),
        "a watch is told the word, nothing moved since hello having said nothing more"
    );
    let health = client.ask(&json!({"id": 4, "ask": "health"}));
    assert_eq!(
        health["sources"],
        json!({"tuple": {"state": "answering", "reason": ""}}),
        "a source given by its word has no reason"
    );
}

/// What a daemon reading on demand was asked to read, one line each:
/// the kinds, keys and places named, and whether a watch began.
fn asked(wanted: &Wanted<'_>) -> String {
    format!(
        "{:?} {:?} {:?} {}",
        wanted.kinds, wanted.keys, wanted.places, wanted.watching
    )
}

#[test]
fn a_daemon_reading_on_demand_reads_before_a_get_a_list_or_a_watch_is_answered() {
    let (shared, mut client, folder) = served("fresh", Box::new(|_| None));
    shared.change(vec![row("agents", "a", "Ada")], json!({}));
    let mut watching = Client::connect(&folder.0.join("daemon.sock"));
    watching.ask(&json!({"id": "all", "ask": "watch", "kind": "row"}));
    let asks = Arc::new(Mutex::new(Vec::new()));
    let (reads, this) = (Arc::clone(&asks), Arc::downgrade(&shared));
    shared.fresh(Box::new(move |wanted| {
        let mut reads = reads.lock().unwrap();
        reads.push(asked(wanted));
        let name = format!("Ada, read {}", reads.len());
        if let Some(shared) = this.upgrade() {
            shared.change(vec![row("agents", "a", &name)], json!({}));
        }
    }));

    let got = client.ask(&json!({"id": 1, "ask": "get", "keys": ["row:agents:a"]}));
    assert_eq!(
        got["records"][0]["row"]["name"], "Ada, read 1",
        "a get answers what was read for it: {got}"
    );
    assert_eq!(
        watching.heard()["changed"][0]["row"]["name"],
        "Ada, read 1",
        "what a get read is told to a watch, so no get says what a watch wasn't told"
    );
    let listed = client.ask(&json!({"id": 2, "ask": "list", "kind": "row", "place": "agents"}));
    assert_eq!(
        listed["records"][0]["row"]["name"], "Ada, read 2",
        "{listed}"
    );
    let watched = client.ask(&json!({"id": 3, "ask": "watch", "keys": ["row:agents:a"]}));
    assert_eq!(
        watched["records"][0]["row"]["name"], "Ada, read 3",
        "{watched}"
    );
    client.ask(&json!({"id": 4, "ask": "hello"}));
    assert_eq!(
        *asks.lock().unwrap(),
        [
            r#"[] Some(["row:agents:a"]) None false"#,
            r#"["row"] None Some(["agents"]) false"#,
            r#"["row", "summary"] Some(["row:agents:a"]) None true"#,
        ],
        "each is read for what it names, a watch saying so, and hello reads nothing"
    );
}

#[test]
fn a_daemon_hears_a_watch_begun_once_it_is_held() {
    let (shared, mut client, _folder) = served("begun", Box::new(|_| None));
    let (telling, told) = channel();
    let this = Arc::downgrade(&shared);
    shared.begun(Box::new(move |wanted| {
        let place = wanted.places.and_then(<[String]>::first);
        let held = this
            .upgrade()
            .zip(place)
            .is_some_and(|(shared, place)| shared.watches("row", place));
        let _ = telling.send((asked(wanted), held));
    }));
    client.ask(&json!({"id": 1, "ask": "get", "keys": ["row:agents:a"]}));
    client.ask(&json!({"id": 2, "ask": "list", "kind": "row"}));
    let watched = client.ask(&json!({"id": 3, "ask": "watch", "kind": "row", "place": "agents"}));
    assert_eq!(watched["id"], 3, "the watch is answered: {watched}");
    assert_eq!(
        told.recv_timeout(Duration::from_secs(10)),
        Ok((r#"["row"] None Some(["agents"]) true"#.to_string(), true)),
        "a watch begun is said once it's held, and only a watch is"
    );
    let again = client.ask(&json!({"id": 3, "ask": "watch", "kind": "row", "place": "people"}));
    assert_eq!(again["id"], 3, "the watch asked again is answered: {again}");
    assert_eq!(
        told.recv_timeout(Duration::from_secs(10)),
        Ok((r#"["row"] None Some(["people"]) true"#.to_string(), true)),
        "a watch asked again under its id is said begun again"
    );
    // Kept on, a watch asked again for the same records is answered with
    // nothing, so health, answered after it, says it was heard.
    client.send(&json!({"id": 3, "ask": "watch", "kind": "row", "place": "people"}));
    client.ask(&json!({"id": 4, "ask": "health"}));
    assert_eq!(
        told.try_recv(),
        Ok((r#"["row"] None Some(["people"]) true"#.to_string(), true)),
        "a watch kept on is said begun again"
    );
    client.ask(&json!({"id": 5, "ask": "health"}));
    assert!(told.try_recv().is_err(), "each watch begun is said once");
}

#[test]
fn health_says_what_else_a_daemon_counts_but_never_in_place_of_its_own() {
    let (shared, mut client, _folder) = served("health-too", Box::new(|_| None));
    shared.health_too(Box::new(|| json!({"took_us": [12, 30], "watches": 99})));
    let health = client.ask(&json!({"id": 1, "ask": "health"}));
    assert_eq!(
        health["took_us"],
        json!([12, 30]),
        "the daemon's own count joins health: {health}"
    );
    assert_eq!(
        health["watches"], 0,
        "daemon-serve's own field keeps its value: {health}"
    );
    let hello = client.ask(&json!({"id": 2, "ask": "hello"}));
    assert!(
        hello.get("took_us").is_none(),
        "only health says it: {hello}"
    );
}

#[test]
fn a_paced_watch_is_told_what_it_held_back_before_how_the_sources_stand() {
    let (shared, mut client, _folder) = served("standing", Box::new(|_| None));
    shared.change(
        vec![row("agents", "O", "kelp")],
        json!({"niri": "answering"}),
    );
    client.ask(&json!({"id": "all", "ask": "watch", "kind": "row", "every": 60_000}));
    shared.change(
        vec![row("agents", "O", "harbour")],
        json!({"niri": "answering"}),
    );
    // niri hanging up: a watcher told how its sources stand takes what it
    // holds as current for them, so what was held back for the pace comes
    // first, or a record that moved meanwhile stays stale for a whole pace
    // (ISXEG8, 2026-11-18). Answering again goes the same path.
    shared.change(
        vec![row("agents", "O", "harbour")],
        json!({"niri": "starting"}),
    );
    let told = client.heard();
    assert_eq!(
        (&told["id"], &told["changed"]),
        (&json!("all"), &json!([row("agents", "O", "harbour")])),
        "what moved was held back past the sources' change: {told}"
    );
    assert_eq!(
        client.heard(),
        json!({"id": "all", "sources": {"niri": "starting"}}),
        "then how the sources stand"
    );
    // What was told isn't held back again: the next move waits its pace,
    // so the sources standing anew tell it alone, once.
    shared.change(
        vec![row("agents", "O", "tide")],
        json!({"niri": "starting"}),
    );
    shared.change(
        vec![row("agents", "O", "tide")],
        json!({"niri": "answering"}),
    );
    let again = client.heard();
    assert_eq!(
        &again["changed"],
        &json!([row("agents", "O", "tide")]),
        "the flush told something twice or lost the next move: {again}"
    );
    assert_eq!(
        client.heard(),
        json!({"id": "all", "sources": {"niri": "answering"}}),
        "niri answering again tells its line after what moved"
    );
}

#[test]
fn a_watch_hears_how_the_sources_stand_when_they_moved_since_its_hello() {
    let (shared, mut client, _folder) = served("since-hello", Box::new(|_| None));
    shared.change(Vec::new(), json!({"tuple": "starting"}));
    client.ask(&json!({"id": "hello", "ask": "hello"}));
    // Tuple answering after hello said it was starting, with no watch yet
    // to tell.
    shared.change(Vec::new(), json!({"tuple": "answering"}));
    client.ask(&json!({"id": "all", "ask": "watch", "kind": "row"}));
    assert_eq!(
        client.heard(),
        json!({"id": "all", "sources": {"tuple": "answering"}}),
        "the watch hears what hello no longer says"
    );
}
