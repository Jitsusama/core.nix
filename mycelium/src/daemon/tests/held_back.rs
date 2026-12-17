//! A watch asked `when`, which holds back a record's change that
//! moves none of the fields it sends for: that a record held back is
//! passed over at each ask while it stands as it did, and what such a
//! watch is sent once a change is let through.

use std::cell::Cell;

use tokio::sync::mpsc;

use super::*;
use crate::store::memory::Memory;

thread_local! {
    /// How many records this thread's watches passed over as standing
    /// the way they did when their change was held back, for the test
    /// that holds an ask to the records moved since the one before.
    pub(in crate::daemon) static PASSED_OVER: Cell<u64> = const { Cell::new(0) };
}

/// A daemon of the sessions a test has it hold, each told as it moves:
/// one that shares its builds among its watches, as a node's own socket
/// does, or one that makes each ask's records anew, as the worker's does.
struct Quay {
    sessions: Mutex<BTreeMap<String, Value>>,
    told: watch::Sender<u64>,
    built: Option<Built>,
}

impl Quay {
    /// One holding skiff and tern, each at its first step and told once,
    /// sharing its builds where `shares`.
    fn holding(shares: bool) -> Arc<Self> {
        let first = json!({"step": "read", "told": "1"});
        let sessions = ["skiff", "tern"].map(|id| (id.to_owned(), first.clone()));
        Arc::new(Self {
            sessions: Mutex::new(BTreeMap::from(sessions)),
            told: watch::Sender::new(0),
            built: shares.then(Built::default),
        })
    }

    /// Has the session `id` say `fields` from now, or go where they are
    /// null, and counts the change.
    fn says(&self, id: &str, fields: Value) {
        let mut sessions = self.sessions.lock().expect("its sessions");
        if fields.is_null() {
            sessions.remove(id);
        } else {
            sessions.insert(id.to_owned(), fields);
        }
        drop(sessions);
        self.told.send_modify(|told| *told += 1);
    }
}

impl Holds for Quay {
    fn kinds(&self) -> BTreeMap<String, Vec<&'static str>> {
        BTreeMap::from([("session".to_owned(), vec!["step", "told"])])
    }

    fn records(&self, kind: &str) -> Option<BTreeMap<String, Record>> {
        let sessions = self.sessions.lock().expect("its sessions");
        let made = |(id, fields): (&String, &Value)| {
            let made = Record::from(record("session", id, 1, fields.clone()));
            (key("session", id), made)
        };
        (kind == "session").then(|| sessions.iter().map(made).collect())
    }

    fn told(&self, kind: &str) -> Option<watch::Receiver<u64>> {
        (kind == "session").then(|| self.told.subscribe())
    }

    fn health(&self) -> Map<String, Value> {
        Map::new()
    }

    fn built(&self) -> Option<&Built> {
        self.built.as_ref()
    }
}

/// A watch running: the answers it sends, and what asks it `when`,
/// which keeps it open as its connection would.
type Running = (mpsc::Receiver<String>, watch::Sender<Option<Vec<String>>>);

/// The fields `named`, as a watch is asked of them.
fn fields(named: &[&str]) -> Vec<String> {
    named.iter().map(|field| (*field).to_owned()).collect()
}

/// Starts a watch of `holds`'s sessions asked `when`, saying inside
/// each field of `deep` only what moved there, once it has sent the
/// sessions whole.
async fn watching(holds: &Arc<Quay>, when: &[&str], deep: &[&str]) -> Running {
    let (answering, mut answers) = mpsc::channel(8);
    let (asks, asked) = watch::channel(Some(fields(when)));
    tokio::spawn(keep_watching(
        Arc::clone(holds),
        json!(1),
        ("session".to_owned(), None, fields(deep)),
        holds.told.subscribe(),
        asked,
        answering,
    ));
    let whole = tokio::time::timeout(PATIENCE, answers.recv()).await;
    let whole = whole.expect("its first answer in time");
    assert!(
        whole.is_some_and(|whole| whole.contains("\"records\"")),
        "the watch sends the sessions whole first"
    );
    (answers, asks)
}

/// Waits out the windows a watch told of a change asks and sends
/// within, on the clock the test moves.
async fn asked() {
    tokio::time::sleep(BETWEEN_SENDS * 3).await;
}

/// What a watch sends after its first answer: each answer's records
/// changed and its keys gone, in order.
type Sends = Vec<(Vec<Value>, Vec<String>)>;

/// What the watch has sent since it was last read, once it has asked.
async fn sent(running: &mut Running) -> Sends {
    asked().await;
    let mut sent = Sends::new();
    while let Ok(answer) = running.0.try_recv() {
        let answer: Value = serde_json::from_str(&answer).expect("an answer is JSON");
        let changed = answer["changed"].as_array().cloned().unwrap_or_default();
        let gone = answer["gone"].as_array().into_iter().flatten();
        let gone = gone.filter_map(|key| key.as_str().map(str::to_owned));
        sent.push((changed, gone.collect()));
    }
    sent
}

// A node at rest holds every session of its realm, and each end of a
// link another machine dialled watches them for two fields. A session's
// step moves neither, so its change is held back and the record stands,
// for that watch, as it was last sent. Each ask after it found the
// record differing from what was sent still, split both again and
// wrote the change again, to hold it back again: on one such node, six
// tenths of its processor, at a thousand asks a minute.
#[tokio::test(start_paused = true)]
async fn a_record_held_back_is_passed_over_at_each_ask_while_it_stands_as_it_did() {
    for shares in [true, false] {
        let holds = Quay::holding(shares);
        let mut running = watching(&holds, &["told"], &[]).await;
        holds.says("skiff", json!({"step": "edit", "told": "1"}));
        let held_back = sent(&mut running).await;
        assert_eq!(held_back, Sends::new(), "a step alone is held back");
        let before = PASSED_OVER.get();
        for step in ["edit", "test", "land"] {
            holds.says("tern", json!({"step": step, "told": "1"}));
            let held_back = sent(&mut running).await;
            assert_eq!(held_back, Sends::new(), "as is another's");
        }
        assert_eq!(
            PASSED_OVER.get() - before,
            3,
            "sharing its builds: {shares}; skiff stood as it was held back through three \
             asks, each of which worked out tern's change alone"
        );
    }
}

// What the cut saves is read on a node that runs it: its count of
// itself says each minute how many changes its watches held back and
// how many records they passed over, beside what building took.
#[tokio::test(start_paused = true)]
async fn what_the_watches_held_back_and_passed_over_is_said_each_minute() {
    let nowhere = std::path::PathBuf::from("/nowhere/a-node-says-what-its-watches-held-back");
    tokio::spawn(crate::itself::keep(crate::itself::Given {
        store: Memory::default(),
        machine: "skiff".to_owned(),
        record: nowhere.join("work.node.json"),
        state: nowhere.join("state"),
        procs: nowhere,
        building: Arc::default(),
        unshared: Arc::default(),
    }));
    let holds = Quay::holding(true);
    let mut running = watching(&holds, &["told"], &[]).await;
    holds.says("skiff", json!({"step": "edit", "told": "1"}));
    let held_back = sent(&mut running).await;
    assert_eq!(held_back, Sends::new(), "a step alone is held back");
    holds.says("tern", json!({"step": "edit", "told": "1"}));
    let held_back = sent(&mut running).await;
    assert_eq!(held_back, Sends::new(), "as is another's");
    tokio::time::sleep(crate::itself::COUNT_EVERY).await;
    let said = crate::lines::said_holding("watches' changes held back in the last minute");
    // Every watch of the process is counted, so one of another test
    // running beside this may add to the two this one held back and
    // the one it passed over.
    let counted = |line: &String| -> Vec<u64> {
        let numbers = line.split(|letter: char| !letter.is_ascii_digit());
        numbers.filter_map(|number| number.parse().ok()).collect()
    };
    let counts = said.first().map(counted).unwrap_or_default();
    assert!(
        matches!(counts[..], [held, passed] if held >= 2 && passed >= 1),
        "a minute on, the node's count says what its watches held back and passed over: \
         {said:?}"
    );
}
