//! One connection answered as `speak` answers it, over an in-memory pipe.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Map, Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, DuplexStream};
use tokio::sync::watch;

use super::*;

mod cut;
pub(super) mod held_back;
mod paced;
pub(super) mod rested;

/// How long a test waits for what it needs before failing, far past
/// anything a machine under load takes.
const PATIENCE: Duration = Duration::from_secs(30);

/// A daemon holding one session, whose records, where it is `slow`, are
/// made only once the test lets them be, and whose woven, where it is
/// `weaving`, is made ready only once the test lets each be.
#[derive(Default)]
struct Held {
    slow: Option<Mutex<std::sync::mpsc::Receiver<()>>>,
    making: watch::Sender<bool>,
    waited_out: AtomicBool,
    weaving: Option<Mutex<std::sync::mpsc::Receiver<()>>>,
    readying: watch::Sender<usize>,
    readied: AtomicUsize,
    made: AtomicUsize,
}

impl Holds for Held {
    fn kinds(&self) -> BTreeMap<String, Vec<&'static str>> {
        BTreeMap::from([("session".to_owned(), vec!["step"])])
    }

    fn records(&self, kind: &str) -> Option<BTreeMap<String, Record>> {
        assert_ne!(kind, "broken", "a kind whose making fails");
        if kind == "woven" && self.weaving.is_some() {
            let made = self.made.fetch_add(1, Ordering::Relaxed) + 1;
            assert!(
                made <= self.readied.load(Ordering::Relaxed),
                "each woven list is made only once it is ready"
            );
        }
        if kind != "session" {
            return None;
        }
        self.making.send_replace(true);
        if let Some(slow) = &self.slow {
            let let_go = slow.lock().expect("its gate").recv_timeout(PATIENCE);
            self.waited_out.store(let_go.is_err(), Ordering::Relaxed);
        }
        Some(BTreeMap::from([(
            "session:a".to_owned(),
            Record::from(record("session", "a", 1, json!({"step": "one"}))),
        )]))
    }

    fn told(&self, _: &str) -> Option<watch::Receiver<u64>> {
        None
    }

    fn health(&self) -> Map<String, Value> {
        Map::from_iter([("state".to_owned(), json!("ready"))])
    }

    fn readies(&self, kind: &str) -> bool {
        kind == "unready" || (kind == "woven" && self.weaving.is_some())
    }

    fn ready(&self, kind: &str) {
        assert_ne!(kind, "unready", "a kind whose readying fails");
        if let ("woven", Some(weaving)) = (kind, &self.weaving) {
            self.readying.send_modify(|readying| *readying += 1);
            let let_go = weaving.lock().expect("its gate").recv_timeout(PATIENCE);
            assert!(let_go.is_ok(), "let go in time");
            self.readied.fetch_add(1, Ordering::Relaxed);
        }
    }

    // Held only as a get or a list reads it in its turn, as what was made
    // ready is, and never as a watch's records.
    fn read_records(&self, kind: &str) -> Option<BTreeMap<String, Record>> {
        if kind != "readied" {
            return self.records(kind);
        }
        Some(BTreeMap::from([(
            "readied:a".to_owned(),
            Record::from(record("readied", "a", 1, json!({}))),
        )]))
    }
}

impl Shows for Held {}

impl Steers for Held {
    fn steer(
        &self,
        _: &str,
        _: &Value,
        _: Option<&Value>,
    ) -> impl Future<Output = Result<Steered, Refusal>> + Send {
        std::future::ready(Err(Refusal::Refused("not here".to_owned())))
    }

    fn update(&self, _: &str) -> impl Future<Output = Result<Value, String>> + Send {
        std::future::ready(Err("not here".to_owned()))
    }

    fn carry(
        &self,
        _: &str,
        _: &str,
        _: Option<&str>,
        _: crate::carry::Standing,
    ) -> impl Future<Output = Result<Value, String>> + Send {
        std::future::ready(Err("not here".to_owned()))
    }
}

/// A client's end of a connection `holds` answers, opened with `hello`.
fn connected(holds: &Arc<Held>) -> DuplexStream {
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(far);
    let hello = read(r#"{"id":0,"ask":"hello"}"#).expect("a hello");
    tokio::spawn(speak(
        Arc::clone(holds),
        hello,
        BufReader::new(reading).lines(),
        writing,
    ));
    near
}

/// The next answer on `lines`, failing past [`PATIENCE`].
async fn next(lines: &mut Lines<impl AsyncBufRead + Unpin>) -> Value {
    let line = tokio::time::timeout(PATIENCE, lines.next_line())
        .await
        .expect("an answer in time")
        .expect("a readable line")
        .expect("an answer before the hang-up");
    serde_json::from_str(&line).expect("an answer is JSON")
}

/// The id `answer` answers, and the key of each record it holds, if it
/// holds records.
fn keys(answer: &Value) -> (Value, Option<Vec<&str>>) {
    let keys = answer["records"].as_array().map(|records| {
        records
            .iter()
            .filter_map(|one| one["key"].as_str())
            .collect()
    });
    (answer["id"].clone(), keys)
}

#[tokio::test]
async fn a_get_and_a_list_read_their_kind_as_read_in_their_turn_not_as_a_watchs_records() {
    let (reading, mut writing) = tokio::io::split(connected(&Arc::default()));
    writing
        .write_all(
            concat!(
                r#"{"id":1,"ask":"list","kind":"readied"}"#,
                "\n",
                r#"{"id":2,"ask":"get","keys":["readied:a"]}"#,
                "\n",
            )
            .as_bytes(),
        )
        .await
        .expect("asked");
    let mut lines = BufReader::new(reading).lines();
    assert_eq!(next(&mut lines).await["id"], json!(0), "the hello first");
    let listed = next(&mut lines).await;
    assert_eq!(
        keys(&listed),
        (json!(1), Some(vec!["readied:a"])),
        "a list reads its kind as read in its turn: {listed}"
    );
    let got = next(&mut lines).await;
    assert_eq!(
        keys(&got),
        (json!(2), Some(vec!["readied:a"])),
        "and so does a get: {got}"
    );
}

#[tokio::test]
async fn reads_asked_before_the_client_hangs_up_are_each_answered_in_turn() {
    let (reading, mut writing) = tokio::io::split(connected(&Arc::default()));
    writing
        .write_all(
            concat!(
                r#"{"id":1,"ask":"list","kind":"session"}"#,
                "\n",
                r#"{"id":2,"ask":"get","keys":["session:a"]}"#,
                "\n",
                r#"{"id":3,"ask":"list","kind":"juggler"}"#,
                "\n",
            )
            .as_bytes(),
        )
        .await
        .expect("asked");
    writing.shutdown().await.expect("hung up");
    let mut lines = BufReader::new(reading).lines();
    assert_eq!(next(&mut lines).await["id"], json!(0), "the hello first");
    let answers = [
        next(&mut lines).await,
        next(&mut lines).await,
        next(&mut lines).await,
    ];
    assert_eq!(
        answers.each_ref().map(|answer| answer["id"].clone()),
        [json!(1), json!(2), json!(3)],
        "each read, answered in the order asked though made off the thread"
    );
    assert_eq!(
        answers[1]["records"][0]["key"],
        json!("session:a"),
        "the get, with its record"
    );
    assert!(
        answers[2]["error"].is_object() && answers[2]["took"].is_number(),
        "a kind not held is refused, saying how long it took: {}",
        answers[2]
    );
}

#[tokio::test]
async fn a_read_whose_making_or_readying_fails_hangs_up_rather_than_leave_it_unanswered() {
    for kind in ["broken", "unready"] {
        let (reading, mut writing) = tokio::io::split(connected(&Arc::default()));
        let mut lines = BufReader::new(reading).lines();
        next(&mut lines).await;
        writing
            .write_all(format!("{{\"id\":1,\"ask\":\"list\",\"kind\":\"{kind}\"}}\n").as_bytes())
            .await
            .expect("asked");
        let after = tokio::time::timeout(PATIENCE, lines.next_line())
            .await
            .expect("the connection ends in time");
        assert!(
            matches!(after, Ok(None)),
            "{kind}: hung up, as an inline making's failure did: {after:?}"
        );
    }
}

#[test]
fn a_get_is_made_ready_for_each_kind_its_keys_begin_with_once() {
    let keys = ["woven:a", "session:b", "woven:c", "no-kind"].map(str::to_owned);
    assert_eq!(
        read_kinds(&What::Get(keys.to_vec())),
        ["session", "woven"],
        "each kind once, and none for a key that names none"
    );
}

/// The test of [`READYING`]: the only one to make ready, so no other
/// takes its turns meanwhile.
#[tokio::test]
async fn reads_waiting_to_be_made_ready_hold_no_turn_from_another_read() {
    let (let_go, gate) = std::sync::mpsc::channel();
    let holds = Arc::new(Held {
        weaving: Some(Mutex::new(gate)),
        ..Held::default()
    });
    let mut made_ready = holds.readying.subscribe();
    let mut held_back = Vec::new();
    for id in 1..=READYING_AT_ONCE + 1 {
        let (reading, mut writing) = tokio::io::split(connected(&holds));
        let mut lines = BufReader::new(reading).lines();
        next(&mut lines).await;
        writing
            .write_all(format!("{{\"id\":{id},\"ask\":\"list\",\"kind\":\"woven\"}}\n").as_bytes())
            .await
            .expect("asked");
        held_back.push((lines, writing));
    }
    tokio::time::timeout(
        PATIENCE,
        made_ready.wait_for(|asked| *asked == READYING_AT_ONCE),
    )
    .await
    .expect("as many as are made ready at once wait to be, holding no turn")
    .expect("still held");
    assert_eq!(
        READYING.available_permits(),
        0,
        "and the one more waits for them, holding no thread"
    );
    let (reading, mut writing) = tokio::io::split(connected(&holds));
    let mut lines = BufReader::new(reading).lines();
    next(&mut lines).await;
    writing
        .write_all(b"{\"id\":9,\"ask\":\"list\",\"kind\":\"session\"}\n")
        .await
        .expect("asked");
    let listed = next(&mut lines).await;
    assert_eq!(
        listed["records"][0]["key"],
        json!("session:a"),
        "another kind is listed while more wait to be made ready than are at once"
    );
    for _ in 0..=READYING_AT_ONCE {
        let_go.send(()).expect("let go");
    }
    for (id, (lines, _)) in (1..).zip(&mut held_back) {
        let answer = next(lines).await;
        assert!(
            answer["id"] == json!(id) && answer["error"].is_object(),
            "each, once ready, answered as its kind says: {answer}"
        );
    }
    assert_eq!(
        holds.made.load(Ordering::Relaxed),
        READYING_AT_ONCE + 1,
        "each made once it was ready"
    );
}

#[tokio::test]
async fn a_slow_read_holds_up_no_other_connection() {
    let (let_go, gate) = std::sync::mpsc::channel();
    let holds = Arc::new(Held {
        slow: Some(Mutex::new(gate)),
        ..Held::default()
    });
    let mut making = holds.making.subscribe();
    let (slow_reading, mut slow) = tokio::io::split(connected(&holds));
    let mut slow_lines = BufReader::new(slow_reading).lines();
    next(&mut slow_lines).await;
    slow.write_all(b"{\"id\":1,\"ask\":\"list\",\"kind\":\"session\"}\n")
        .await
        .expect("asked");
    making.wait_for(|making| *making).await.expect("made");
    let (other_reading, mut other) = tokio::io::split(connected(&holds));
    let mut other_lines = BufReader::new(other_reading).lines();
    next(&mut other_lines).await;
    other
        .write_all(b"{\"id\":2,\"ask\":\"health\"}\n")
        .await
        .expect("asked");
    let health = next(&mut other_lines).await;
    let_go.send(()).expect("let go");
    let listed = next(&mut slow_lines).await;
    assert_eq!(
        (health["state"].clone(), listed["records"][0]["key"].clone()),
        (json!("ready"), json!("session:a")),
        "the other connection answered, then the slow read"
    );
    assert!(
        !holds.waited_out.load(Ordering::Relaxed),
        "the other was answered while the read was still being made"
    );
}

// A lead's term for the word (9 December 2026): a daemon that knows
// `recall` and answers none refuses it in words a caller can tell
// from one that never heard of the word, and from a search that
// found nothing. Beside it an ask no daemon knows, so each code is
// read where the other could have been said.
#[tokio::test]
async fn a_daemon_that_recalls_nothing_refuses_a_recall_as_an_ask_it_knows() {
    let (reading, mut writing) = tokio::io::split(connected(&Arc::default()));
    writing
        .write_all(
            concat!(
                r#"{"id":1,"ask":"recall","sessions":[{"id":"s-a","all":["tide"]}]}"#,
                "\n",
                r#"{"id":2,"ask":"remember"}"#,
                "\n",
            )
            .as_bytes(),
        )
        .await
        .expect("asked");
    let mut lines = BufReader::new(reading).lines();
    assert_eq!(next(&mut lines).await["id"], json!(0), "the hello first");
    // A recall is answered once its search ends, so the two answers
    // come in either order.
    let (first, second) = (next(&mut lines).await, next(&mut lines).await);
    let of = |id: u64| {
        let answer = [&first, &second].into_iter().find(|one| one["id"] == id);
        answer.map(|answer| answer["error"].clone())
    };
    assert_eq!(
        of(1),
        Some(json!({
            "code": "refused",
            "message": "a recall is asked of a machine's node, and this daemon answers none",
        })),
        "the recall is an ask it knows and doesn't do: {first} {second}"
    );
    assert_eq!(
        of(2).map(|error| error["code"].clone()),
        Some(json!("unknown-ask")),
        "and a word no daemon knows is still unknown: {first} {second}"
    );
}

// What a viewer's program shows is a machine's node's to take: a
// daemon that is none says it doesn't know the word, which a client
// reads as not taken and says no more. One that names no keys is
// no ask at all, whichever daemon is asked.
#[tokio::test]
async fn a_shows_is_read_as_an_ask_and_one_naming_no_keys_is_none() {
    let (reading, mut writing) = tokio::io::split(connected(&Arc::default()));
    writing
        .write_all(
            concat!(
                r#"{"id":1,"ask":"shows","keys":["session:s-a"]}"#,
                "\n",
                r#"{"id":2,"ask":"shows"}"#,
                "\n",
            )
            .as_bytes(),
        )
        .await
        .expect("asked");
    let mut lines = BufReader::new(reading).lines();
    assert_eq!(next(&mut lines).await["id"], json!(0), "the hello first");
    let (first, second) = (next(&mut lines).await, next(&mut lines).await);
    assert_eq!(
        (&first["id"], &first["error"]["code"]),
        (&json!(1), &json!("unknown-ask")),
        "a daemon that is no machine's node knows no `shows`: {first}"
    );
    let message = second["error"]["message"].as_str().unwrap_or_default();
    assert_eq!(
        (
            &second["id"],
            &second["error"]["code"],
            message.contains("`keys`")
        ),
        (&json!(2), &json!("not-an-ask"), true),
        "one naming no keys is no ask, and its answer says what it lacks: {second}"
    );
}
