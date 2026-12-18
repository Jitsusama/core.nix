//! A watch cut to what its reader reads, as a list is: the `fields` of
//! each record it asks, and at most `limit` records, the first of its
//! kind's order, followed as they change; and a kind listed newest
//! first by a time its records say of themselves, as a landing's `at`
//! says when it landed, rather than by when the daemon heard it.

use tokio::io::{ReadHalf, WriteHalf};

use super::*;

/// The kind a [`Laid`] daemon lists newest first.
const LANDING: &str = "landing";

/// The kind a [`Laid`] daemon lists by key.
const CELL: &str = "cell";

/// A daemon of the records a test lays, of a kind listed newest first
/// and one listed by key, each told as it moves, sharing its builds
/// among its watches as a node's own socket does. Each record is heard
/// when it was laid, its first time.
struct Laid {
    records: Mutex<BTreeMap<(String, String), (i64, Value)>>,
    told: watch::Sender<u64>,
    built: Built,
}

impl Laid {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            records: Mutex::default(),
            told: watch::Sender::new(0),
            built: Built::default(),
        })
    }

    /// Has the record `id` of `kind` say `fields` from now, or go where
    /// they are null, and counts the change.
    fn lays(&self, kind: &str, id: &str, fields: Value) {
        let mut laid = self.records.lock().expect("its records");
        let at = (kind.to_owned(), id.to_owned());
        if fields.is_null() {
            laid.remove(&at);
        } else {
            let heard = laid.get(&at).map_or_else(
                || i64::try_from(laid.len()).expect("a few") + 1,
                |(heard, _)| *heard,
            );
            laid.insert(at, (heard, fields));
        }
        drop(laid);
        self.told.send_modify(|told| *told += 1);
    }
}

impl Holds for Laid {
    fn kinds(&self) -> BTreeMap<String, Vec<&'static str>> {
        [LANDING, CELL]
            .map(|kind| (kind.to_owned(), Vec::new()))
            .into()
    }

    fn records(&self, kind: &str) -> Option<BTreeMap<String, Record>> {
        if ![LANDING, CELL].contains(&kind) {
            return None;
        }
        let laid = self.records.lock().expect("its records");
        let of_kind = laid.iter().filter(|((of, _), _)| of == kind);
        let made = of_kind.map(|((_, id), (heard, fields))| {
            let made = record(kind, id, *heard, fields.clone());
            (key(kind, id), Record::from(made))
        });
        Some(made.collect())
    }

    fn told(&self, kind: &str) -> Option<watch::Receiver<u64>> {
        [LANDING, CELL]
            .contains(&kind)
            .then(|| self.told.subscribe())
    }

    fn health(&self) -> Map<String, Value> {
        Map::new()
    }

    fn built(&self) -> Option<&Built> {
        Some(&self.built)
    }

    fn deep(&self, kind: &str) -> Vec<&'static str> {
        if kind == CELL {
            vec!["presence"]
        } else {
            Vec::new()
        }
    }

    fn newest_first(&self, kind: &str) -> bool {
        kind == LANDING
    }
}

impl Shows for Laid {}

impl Steers for Laid {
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

/// What a client reads of a connection.
type Reading = Lines<BufReader<ReadHalf<DuplexStream>>>;

/// A client's connection to `holds`, its hello read.
async fn opened(holds: &Arc<Laid>) -> (Reading, WriteHalf<DuplexStream>) {
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(far);
    let hello = read(r#"{"id":0,"ask":"hello"}"#).expect("a hello");
    tokio::spawn(speak(
        Arc::clone(holds),
        hello,
        BufReader::new(reading).lines(),
        writing,
    ));
    let (reading, writing) = tokio::io::split(near);
    let mut lines = BufReader::new(reading).lines();
    assert_eq!(next(&mut lines).await["id"], json!(0), "the hello first");
    (lines, writing)
}

/// Asks `asked` of the connection `writing` writes.
async fn ask(writing: &mut WriteHalf<DuplexStream>, asked: &Value) {
    let line = format!("{asked}\n");
    writing.write_all(line.as_bytes()).await.expect("asked");
}

/// The answer `asked` is given first on a connection of its own to
/// `holds`, and the connection, kept open for what follows it.
async fn first(holds: &Arc<Laid>, asked: &Value) -> (Value, Reading, WriteHalf<DuplexStream>) {
    let (mut lines, mut writing) = opened(holds).await;
    ask(&mut writing, asked).await;
    (next(&mut lines).await, lines, writing)
}

/// What a watch sends after its first answer: each answer's records
/// changed and its keys gone, in order.
type Sends = Vec<(Vec<Value>, Vec<Value>)>;

/// What a watch sent since it was last read, once the windows it asks
/// and sends within have passed on the clock the test moves.
async fn sent(lines: &mut Reading) -> Sends {
    tokio::time::sleep(BETWEEN_SENDS * 3).await;
    let mut sent = Sends::new();
    while let Ok(Ok(Some(line))) =
        tokio::time::timeout(Duration::from_millis(1), lines.next_line()).await
    {
        let answer: Value = serde_json::from_str(&line).expect("an answer is JSON");
        let changed = answer["changed"].as_array().cloned().unwrap_or_default();
        let gone = answer["gone"].as_array().cloned().unwrap_or_default();
        sent.push((changed, gone));
    }
    sent
}

/// The keys of the records `answer` holds, in its order.
fn keyed(answer: &Value) -> Vec<&str> {
    let records = answer["records"].as_array().into_iter().flatten();
    records.filter_map(|one| one["key"].as_str()).collect()
}

/// Lays three landings, each heard as it is laid, in an order neither
/// their times' nor their times' letters: when they landed reads tern,
/// osprey, skiff, newest first, the letters of those times read tern,
/// skiff, osprey, and when each was heard skiff, osprey, tern.
fn landed(holds: &Laid) {
    holds.lays(
        LANDING,
        "tern",
        json!({"at": "2026-12-17T10:02:00Z", "ref": "core#3"}),
    );
    holds.lays(
        LANDING,
        "osprey",
        json!({"at": "2026-12-17T10:01:00.500Z", "ref": "core#2"}),
    );
    holds.lays(
        LANDING,
        "skiff",
        json!({"at": "2026-12-17T10:01:00Z", "ref": "core#1"}),
    );
}

// A landing is heard when the harness last wrote its file, which holds
// them all, so when one was heard says nothing of when it landed.
#[tokio::test(start_paused = true)]
async fn a_landing_is_listed_newest_first_by_when_it_landed_not_when_it_was_heard() {
    let holds = Laid::new();
    landed(&holds);
    let newest = ["landing:tern", "landing:osprey", "landing:skiff"];
    let (listed, ..) = first(&holds, &json!({"id": 1, "ask": "list", "kind": LANDING})).await;
    assert_eq!(keyed(&listed), newest, "a list, by its own times: {listed}");
    let (cut, ..) = first(
        &holds,
        &json!({"id": 2, "ask": "list", "kind": LANDING, "limit": 2}),
    )
    .await;
    assert_eq!(
        keyed(&cut),
        newest[..2],
        "a list's limit keeps the newest: {cut}"
    );
    let (whole, ..) = first(&holds, &json!({"id": 3, "ask": "watch", "kind": LANDING})).await;
    assert_eq!(keyed(&whole), newest, "and a watch's first answer: {whole}");
}

#[tokio::test(start_paused = true)]
async fn a_watch_asked_fields_is_sent_them_alone_and_no_change_that_moves_none() {
    let holds = Laid::new();
    let at = |at: u32, repo: &str| json!({"at": at, "repo": repo});
    let cell = |title: &str, step: &str, presence: Value| json!({"title": title, "step": step, "presence": presence});
    holds.lays(CELL, "skiff", cell("one", "read", at(1, "reef")));
    let asked = json!({"id": 1, "ask": "watch", "kind": CELL,
                       "fields": ["title", "presence.repo"], "deep": ["presence"]});
    let (whole, mut lines, _writing) = first(&holds, &asked).await;
    assert_eq!(
        whole["records"],
        json!([{"key": "cell:skiff", "kind": "cell", "title": "one",
                "presence": {"repo": "reef"}}]),
        "the first answer holds the fields asked, and each record's key and kind"
    );
    holds.lays(CELL, "skiff", cell("one", "edit", at(2, "reef")));
    assert_eq!(
        sent(&mut lines).await,
        Sends::new(),
        "a step and a time inside a field asked deep move nothing asked"
    );
    holds.lays(CELL, "skiff", cell("two", "test", at(3, "reef")));
    assert_eq!(
        sent(&mut lines).await,
        vec![(
            vec![json!({"key": "cell:skiff", "title": "two"})],
            Vec::new()
        )],
        "a title moving is sent alone, and nothing of the step it moved beside"
    );
}

// Cut to its fields, a change says what moved of the record as the
// reader holds it: one of its fields gone is said as null, though the
// field it lay in is still there, and nothing held back by `when` is
// lost to the cut.
#[tokio::test(start_paused = true)]
async fn no_watch_cut_to_fields_misses_a_change_of_one() {
    let holds = Laid::new();
    holds.lays(
        CELL,
        "skiff",
        json!({"title": "one", "step": "read", "presence": {"repo": "reef"}}),
    );
    let asked = json!({"id": 1, "ask": "watch", "kind": CELL,
                       "fields": ["step", "presence.repo"], "when": ["title"]});
    let (_whole, mut lines, _writing) = first(&holds, &asked).await;
    holds.lays(
        CELL,
        "skiff",
        json!({"title": "one", "step": "edit", "presence": {"at": 1}}),
    );
    assert_eq!(
        sent(&mut lines).await,
        Sends::new(),
        "held back: no title moved"
    );
    holds.lays(
        CELL,
        "skiff",
        json!({"title": "two", "step": "edit", "presence": {"at": 2}}),
    );
    assert_eq!(
        sent(&mut lines).await,
        vec![(
            vec![json!({"key": "cell:skiff", "step": "edit", "presence": null})],
            Vec::new()
        )],
        "let through, it says the step held back and the repo gone, its presence with it, \
         and nothing of the title it doesn't read"
    );
    holds.lays(CELL, "tern", json!({"title": "new", "step": "read"}));
    holds.lays(CELL, "skiff", Value::Null);
    assert_eq!(
        sent(&mut lines).await,
        vec![(
            vec![json!({"key": "cell:tern", "kind": "cell", "step": "read"})],
            vec![json!("cell:skiff")]
        )],
        "a record come is sent cut, and one gone is said gone"
    );
}

// A limited watch holds what a list of the same limit answers now:
// a record come into the first so many is sent whole, one pushed out
// of them is said gone, and a change to one outside them, which the
// watch never sent, is not sent.
#[tokio::test(start_paused = true)]
async fn a_limited_watch_follows_the_newest_so_many_and_no_record_past_them() {
    let holds = Laid::new();
    landed(&holds);
    let asked = json!({"id": 1, "ask": "watch", "kind": LANDING, "limit": 2, "fields": ["at"]});
    let (whole, mut lines, _writing) = first(&holds, &asked).await;
    assert_eq!(
        whole["records"],
        json!([
            {"key": "landing:tern", "kind": "landing", "at": "2026-12-17T10:02:00Z"},
            {"key": "landing:osprey", "kind": "landing", "at": "2026-12-17T10:01:00.500Z"},
        ]),
        "the newest two, cut to when they landed"
    );
    holds.lays(
        LANDING,
        "skiff",
        json!({"at": "2026-12-17T10:01:00Z", "ref": "core#9"}),
    );
    assert_eq!(
        sent(&mut lines).await,
        Sends::new(),
        "a change to a landing past the newest two, never sent, is not sent"
    );
    holds.lays(
        LANDING,
        "wren",
        json!({"at": "2026-12-17T10:03:00Z", "ref": "core#4"}),
    );
    assert_eq!(
        sent(&mut lines).await,
        vec![(
            vec![json!({"key": "landing:wren", "kind": "landing", "at": "2026-12-17T10:03:00Z"})],
            vec![json!("landing:osprey")]
        )],
        "a newer one comes in whole and pushes the oldest sent out"
    );
    holds.lays(
        LANDING,
        "skiff",
        json!({"at": "2026-12-17T10:04:00Z", "ref": "core#9"}),
    );
    assert_eq!(
        sent(&mut lines).await,
        vec![(
            vec![json!({"key": "landing:skiff", "kind": "landing", "at": "2026-12-17T10:04:00Z"})],
            vec![json!("landing:tern")]
        )],
        "one never sent that moves into the newest two is sent whole, as come"
    );
}

#[tokio::test(start_paused = true)]
async fn a_limited_watch_of_a_kind_listed_by_key_keeps_its_first_so_many() {
    let holds = Laid::new();
    for id in ["tern", "kestrel", "skiff"] {
        holds.lays(CELL, id, json!({"title": id}));
    }
    let asked = json!({"id": 1, "ask": "watch", "kind": CELL, "limit": 2});
    let (whole, mut lines, _writing) = first(&holds, &asked).await;
    assert_eq!(
        keyed(&whole),
        ["cell:kestrel", "cell:skiff"],
        "the first two by key"
    );
    holds.lays(CELL, "tern", json!({"title": "moved"}));
    assert_eq!(
        sent(&mut lines).await,
        Sends::new(),
        "the third is not sent"
    );
    holds.lays(CELL, "kestrel", Value::Null);
    assert_eq!(
        sent(&mut lines).await,
        vec![(
            vec![json!({"key": "cell:tern", "kind": "cell", "heard": 1, "title": "moved"})],
            vec![json!("cell:kestrel")]
        )],
        "one gone is said gone, and the next by key comes in whole"
    );
}
