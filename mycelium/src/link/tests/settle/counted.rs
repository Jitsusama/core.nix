//! What a landing's node counted of the scratch laid there, over a
//! link, beside its ask that the scratch left be taken.
//!
//! The arrival file an ask hands is the session's word, and the
//! machine left lets go of a scratch that crossed in parts only on
//! the word of the landing's node, which counted what stands laid
//! outside every fence. These tests hold both ends to it. The end
//! that asks says the count only to an end whose hello says it
//! reads one, and sends any other the frame an ask with no count
//! makes. The end asked hands its node a count that reads within
//! its bounds and none where it doesn't, refusing no ask for it,
//! and hands a node from before the count the ask again without.

use super::super::stands::stands_asked_of_skiff as counted_asked_of_skiff;
use super::super::*;
use crate::wire::FromCounted;

/// What tern's node counted of the one part HARBOR's scratch
/// crossed in.
fn counted() -> Value {
    json!({"carry": "2026-11-28T20:00:12.004Z", "parts": [{
        "file": "s-harbour.scratch.0.tar", "entries": 3, "bytes": 4096,
        "sha256": "a".repeat(64),
    }]})
}

/// The line that asks, as the ask numbered 1, that the scratch
/// HARBOR's carry left be taken, handing `counted` beside an
/// arrival.
fn asks_with(counted: &Value) -> String {
    let asked = json!({
        "ask": 1, "session": "s-harbour", "arrival": {"whole": true}, "from_counted": counted,
    });
    format!("{}\n", json!({"SettleLanded": asked}))
}

/// What skiff's node is handed of that ask where kestrel asks:
/// `counted` beside the arrival, or no key for one.
fn handed(counted: Option<Value>) -> Value {
    let mut handed = json!({
        "session": "s-harbour", "arrival": {"whole": true}, "from": "kestrel",
    });
    if let Some(counted) = counted {
        handed["from_counted"] = counted;
    }
    json!({"SettleLanded": handed})
}

// The other end chooses what it says. A count that reads within
// its bounds is handed to the node as it was said; one that says a
// key from later, a sum that is none, or is no object at all is
// handed on as no count, and its ask is refused for none of it: an
// ask with no count takes what it took before there was one.
#[tokio::test]
async fn a_count_that_reads_is_handed_to_the_node_and_one_that_doesnt_costs_its_ask_nothing() {
    let answered = json!({"Ok": {"Stays": {"machine": "skiff", "stands": "as skiff read it"}}});
    let mut later = counted();
    later["parts"][0]["upto"] = json!(2);
    let mut unsummed = counted();
    unsummed["parts"][0]["sha256"] = json!("whole");
    for (what, said, reads) in [
        ("a count within its bounds", counted(), Some(counted())),
        ("a count that says a key from later", later, None),
        ("a count whose part's sum is none", unsummed, None),
        ("a text for a count", json!("counted"), None),
        ("a list for a count", json!([counted()]), None),
        ("nothing for a count", Value::Null, None),
    ] {
        let (answers, node_asked) =
            counted_asked_of_skiff(Carrier::Maker, &asks_with(&said), &[1]).await;
        assert_eq!(
            answers,
            std::slice::from_ref(&answered),
            "{what}: the ask is handed on, and what its node answered goes back"
        );
        assert_eq!(
            node_asked,
            [handed(reads)],
            "{what}: its node is handed the count only where it reads as one"
        );
    }
}

/// A node at `socket` from before the count: it tells of each line
/// it is asked, as JSON, refuses one that holds the count as a
/// node refuses a key it can't read, and answers any other that
/// its mark stands.
fn node_before_the_count(socket: &std::path::Path) -> mpsc::UnboundedReceiver<Value> {
    let listener = tokio::net::UnixListener::bind(socket).expect("the node listens");
    let (heard, asks) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        let unread = json!({"Err": "not a request: unknown field `from_counted`, expected one \
                                    of `session`, `arrival`, `from` at line 1 column 96"});
        while let Ok((stream, _)) = listener.accept().await {
            let (reading, mut writing) = stream.into_split();
            let Ok(Some(line)) = BufReader::new(reading).lines().next_line().await else {
                continue;
            };
            let asked: Value = serde_json::from_str(&line).expect("a request is JSON");
            let answer = match asked["SettleLanded"].get("from_counted") {
                Some(_) => format!("{unread}\n"),
                None => BRAKED.to_owned(),
            };
            let _ = heard.send(asked);
            let _ = writing.write_all(answer.as_bytes()).await;
        }
    });
    asks
}

// A link's end runs apart from its node and may be newer than it:
// a node from before the count refuses a request that holds one
// whole, and did nothing of it. Its end hands it the ask again
// with no count, so the ask takes what it took before there was
// one, and the asker hears that answer and never the refusal.
#[tokio::test]
async fn a_node_from_before_the_count_is_handed_the_ask_again_without_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("worker");
    std::fs::create_dir_all(&kept).expect("its folder");
    let starting = steering(&kept);
    let mut node = node_before_the_count(&starting.node);
    let (mut lines, mut far) = skiff_opened_by(Carrier::Maker, &kept, starting).await;
    let asked = asks_with(&counted());
    far.write_all(asked.as_bytes()).await.expect("it asks");
    let mut answers = started_for(&mut lines, &[1]).await;
    let answer = answers.remove(&1).expect("answered");
    assert_eq!(
        serde_json::to_value(answer).expect("a reply is JSON"),
        json!({"Ok": {"Stays": {"machine": "skiff", "stands": "as skiff read it"}}}),
        "the asker hears what the node answered the ask without the count"
    );
    let node_asked: Vec<Value> = std::iter::from_fn(|| node.try_recv().ok()).collect();
    assert_eq!(
        node_asked,
        [handed(Some(counted())), handed(None)],
        "the node is handed the count first, and the ask again without it once it refuses"
    );
}

/// The line by which skiff asks tern, an end that opened with
/// `hello`, to take the scratch HARBOR's carry left there, its
/// node having counted `counted`.
async fn asked_of_tern(hello: Hello, counted: Option<FromCounted>) -> String {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, _far, asks) = skiff_asking_tern(dir.path(), hello).await;
    let mut arrival = serde_json::Map::new();
    arrival.insert("whole".to_owned(), json!(true));
    let asking = asks.settle_landed("tern", "s-harbour", arrival, counted);
    let mut asking = std::pin::pin!(asking);
    let heard = tokio::time::timeout(PATIENCE, async {
        loop {
            let line = tokio::select! {
                biased;
                line = lines.next_line() => line,
                reply = &mut asking => panic!("it was answered before it asked: {reply:?}"),
            };
            let line = line
                .ok()
                .flatten()
                .expect("the link stands and says a line");
            if line.starts_with("{\"SettleLanded\"") {
                return line;
            }
        }
    });
    heard.await.expect("skiff asks tern in time")
}

// An end from before the count reads its frame and passes the key
// by, and what it does with a key it never read is nothing this
// end can hold it to. So the count goes only to an end whose hello
// says it reads one; any other is sent, byte for byte, the frame
// an ask with no count makes.
#[tokio::test]
async fn the_count_is_said_only_to_an_end_whose_hello_says_it_reads_one() {
    let read: FromCounted = serde_json::from_value(counted()).expect("a count reads");
    let this = realm("tern").hello();
    assert!(
        this.settles_landed_counted,
        "an end of this build says in its hello that it reads a count"
    );
    let mut before = serde_json::to_value(&this).expect("a hello is said");
    let fields = before.as_object_mut().expect("a hello is an object");
    fields.remove("settles_landed_counted");
    let before: Hello = serde_json::from_value(before).expect("a hello without the word reads");
    let says_none = Hello {
        settles_landed_counted: false,
        ..this.clone()
    };
    let bare = asked_of_tern(this.clone(), None).await;
    let said: Value = serde_json::from_str(&bare).expect("a frame is JSON");
    let keys = said["SettleLanded"]
        .as_object()
        .map(|said| said.keys().collect::<Vec<_>>());
    assert_eq!(
        keys.unwrap_or_default(),
        ["arrival", "ask", "session"],
        "an ask with no count says no key for one: {bare}"
    );
    let with = asked_of_tern(this, Some(read.clone())).await;
    let said: Value = serde_json::from_str(&with).expect("a frame is JSON");
    assert_eq!(
        said["SettleLanded"]["from_counted"],
        counted(),
        "an end that says the word is said the count beside the arrival: {with}"
    );
    for (which, older) in [("nothing", before), ("false", says_none)] {
        assert_eq!(
            asked_of_tern(older, Some(read.clone())).await,
            bare,
            "an end whose hello says {which} of the word is sent the frame of an ask with \
             no count, byte for byte"
        );
    }
}
