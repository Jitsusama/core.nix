//! A worker's ask read as it was written: a word of it that is a map
//! of the one name the JSON library keeps to itself is that map,
//! never the text under the name read again, and one that can't be
//! read at all costs the ask its whole reading.

use std::io::Write;

use super::*;

/// The one name the library's own reader of a word keeps to itself.
const ITS_OWN: &str = "$serde_json::private::RawValue";

/// A node in `dir` with a worker socket that answers this account:
/// its store, that socket, and what stops it and waits for its end.
fn node(
    dir: &Path,
) -> (
    Memory,
    std::path::PathBuf,
    tokio::sync::oneshot::Sender<()>,
    tokio::task::JoinHandle<std::io::Result<()>>,
) {
    let socket = dir.join("mycelium").join("work.sock");
    let store = Memory::default();
    let (stop, node) = alone_with(&store, &socket, worker_beside(dir, own_uid()));
    (store, dir.join("worker").join("socket"), stop, node)
}

/// The session `01b2` present through a connection of its own to the
/// worker socket at `worker`.
fn present_at(worker: &Path) -> Client {
    let mut present = Client::connect(worker);
    let held = present.ask(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
    assert_eq!(held, json!({"Ok": "Present"}), "01b2 is present");
    present
}

/// What the node answers `frame`, sent in the frame's own words: no
/// value this crate builds says a number past any counted.
fn asked(client: &mut Client, frame: &str) -> Value {
    let line = format!("{frame}\n");
    let sent = client.writing.write_all(line.as_bytes());
    sent.expect("the frame is sent");
    client.next()
}

/// The sessions `store` holds a presence of.
fn sessions(store: &Memory) -> Vec<String> {
    let kept = store.presences().into_iter();
    kept.map(|kept| kept.session).collect()
}

// The library's own reader of a word takes a map of that name as the
// text under it, read again: a presence would be held for the
// session that text names, a message kept with the words it spells
// and a session's leases let go as the empty list it writes. Each is
// a map, refused as any other map there, under that name as under
// any other.
#[tokio::test]
async fn an_asks_word_put_as_text_under_the_librarys_own_name_is_the_map_it_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, worker, stop, node) = node(dir.path());
    let asking = tokio::task::spawn_blocking(move || {
        let mut present = present_at(&worker);
        let now = jiff::Timestamp::now().as_millisecond();
        for name in ["any other name", ITS_OWN] {
            let mut another = presence("01c3", "7WRKR2");
            another["session"] = json!({ name: "\"01c3\"" });
            let mut message = message(now, &["@P9R1KI"], "fyi");
            message["text"] = json!({ name: "\"hello\"" });
            let answered = [
                Client::connect(&worker).ask(&json!({"Presence": {"presence": another}})),
                present.ask(&json!({"Send": {"message": message}})),
                present.ask(&json!({"Leases": {"leases": { name: "[]" }}})),
            ];
            assert_eq!(
                answered,
                [
                    json!({"Err": "a presence names its session"}),
                    json!({"Err": "its text isn't words"}),
                    json!({"Err": "leases are a list of the leases a session holds"}),
                ],
                "wanted a session, a message's words and a list of leases that are each a \
                 map of {name} refused as the map it is"
            );
        }
        assert_eq!(sessions(&store), ["01b2"], "no other session is held");
    });
    asking.await.expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// A word written that can't be read at all, a number past any
// counted, is no word an ask could be judged by as saying nothing:
// the line is read as no ask and refused in those words, whichever
// ask it is of, and nothing of it is held or kept.
#[tokio::test]
async fn a_word_past_reading_costs_its_ask_its_whole_reading() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, worker, stop, node) = node(dir.path());
    let asking = tokio::task::spawn_blocking(move || {
        let no_ask = NO_SUCH_ASK;
        let refused = |at: &str| {
            let why = format!("{no_ask}: a word of a worker's ask can't be read{at}");
            json!({"Err": why})
        };
        let opening =
            r#"{"Presence":{"presence":{"session":"01c3","addresses":["7WRKR2"],"fenced":1e999}}}"#;
        assert_eq!(
            asked(&mut Client::connect(&worker), opening),
            refused(" at line 1 column 81"),
            "wanted a presence with a word past reading read as no ask: {opening}"
        );
        let mut present = present_at(&worker);
        for (frame, at) in [
            (
                r#"{"Send":{"message":{"text":"hello","omni":1e999}}}"#,
                " at line 1 column 49",
            ),
            (
                r#"{"Leases":{"leases":[{"lease":1e999}]}}"#,
                " at line 1 column 38",
            ),
            (r#"{"Tidies":{"kinds":1e999}}"#, ""),
        ] {
            assert_eq!(
                asked(&mut present, frame),
                refused(at),
                "wanted an ask with a word past reading read as no ask: {frame}"
            );
        }
        for frame in [
            r#"{"Cells":{"realm":1e999}}"#,
            r#"{"Wanted":{"units":1e999}}"#,
            r#"{"SproutedOwn":{"lanes":1e999}}"#,
        ] {
            assert_eq!(
                asked(&mut Client::connect(&worker), frame),
                refused(""),
                "wanted a read with a word past reading read as no ask: {frame}"
            );
        }
        assert_eq!(
            sessions(&store),
            ["01b2"],
            "the presence past reading is not held"
        );
    });
    asking.await.expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// An ask that may name nothing and names what is no map is refused
// by the kind of what it named. What was written is never said
// back: a refusal is written wherever its asker logs an answer, and
// a long word sent by mistake would go there whole.
#[tokio::test]
async fn an_ask_that_names_no_map_is_refused_by_its_kind_and_not_its_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, worker, stop, node) = node(dir.path());
    let asking = tokio::task::spawn_blocking(move || {
        let no_ask = NO_SUCH_ASK;
        let refused = |kind: &str| {
            let why = format!("{no_ask}: what an ask names is a map, which {kind} isn't");
            json!({"Err": why})
        };
        let long = "x".repeat(4096);
        let mut present = present_at(&worker);
        assert_eq!(
            asked(&mut present, &format!(r#"{{"Tidies":"{long}"}}"#)),
            refused("text"),
            "wanted a tidy naming 4096 letters of text refused by its kind"
        );
        for (named, kind) in [
            (format!(r#""{long}""#), "text"),
            ("[1,2]".to_owned(), "a list"),
            ("7".to_owned(), "a number"),
            ("true".to_owned(), "a yes or no"),
            ("null".to_owned(), "a word that says nothing"),
        ] {
            for ask in ["Cells", "Wanted", "SproutedOwn"] {
                let frame = format!(r#"{{"{ask}":{named}}}"#);
                assert_eq!(
                    asked(&mut Client::connect(&worker), &frame),
                    refused(kind),
                    "wanted the read {ask} naming {kind} refused by its kind"
                );
            }
        }
        assert_eq!(sessions(&store), ["01b2"], "no other session is held");
    });
    asking.await.expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
