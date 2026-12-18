//! A parked cell on an agents' machine, a case of `super`: one whose
//! changes the lanes read here, and whose maker reads them too, so a
//! lane's move wakes the cell once its maker says the same.

use std::sync::Arc;

use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader, DuplexStream};
use tokio::io::{Lines, ReadHalf, WriteHalf};

use super::*;
use crate::link::carried::{Carries, Newer, to_link};
use crate::receptor::{Counts, Record, Source, State as Standing};
use crate::share::exchange::Places;

/// How long a case under a paused clock waits on the node's next ask
/// of its maker: past the minute the link keeps between two asks of a
/// source, and no time of the wall's, since a paused clock steps as
/// the node waits.
const PACED: Duration = Duration::from_secs(5 * 60);

/// What the end of a link carried to a node reads of what the node
/// asks through it.
type Hears = Lines<BufReader<ReadHalf<DuplexStream>>>;

/// Has `shared` read wren as the machine that made it: its record of
/// its maker kept under `dir`, and a worker's declaration.
fn made_by_wren(shared: &mut Shared<Memory>, dir: &Path) {
    let state = dir.join("state");
    fs::create_dir_all(&state).expect("its state is made");
    fs::write(state.join("made-by"), "wren").expect("its maker is kept");
    shared.shares = Some(Arc::new(Places {
        quests: dir.join("quests"),
        scratch: dir.join("scratch"),
        home: dir.join("home"),
        state,
    }));
    let a_workers = crate::declared::Declared {
        costs_money: true,
        ..crate::declared::Declared::default()
    };
    let declared = dir.join("declared.json");
    fs::write(&declared, serde_json::to_vec(&a_workers).expect("JSON"))
        .expect("this machine's declaration is written");
    shared.declared = declared;
    assert_eq!(
        shared.reads_its_maker().as_deref(),
        Ok("wren"),
        "it reads wren as its maker"
    );
}

/// Has the receptor of changes of `shared` stand as reading, its last
/// say made now, as the lanes' reader of a worker machine says.
fn reading_changes(shared: &Shared<Memory>) {
    let now = jiff::Timestamp::now();
    let source = Source::of("changes").expect("a source");
    let record = Record {
        source,
        realm: shared.realm.clone(),
        state: Standing::Reading,
        since: now,
        read_at: now,
        every: 60,
        pid: std::process::id(),
        started: None,
        counts: Counts::default(),
    };
    let mut held = shared.receptors.lock().expect("the receptors");
    held.insert(source, record);
}

/// What the end of a link reaching wren reads of `shared`'s asks, and
/// where it answers them, once the node carries it.
async fn carried_to_wren(shared: &Shared<Memory>) -> (Hears, WriteHalf<DuplexStream>) {
    let (node_end, link_end) = tokio::io::duplex(4096);
    let (reading, writing) = tokio::io::split(node_end);
    let asks = shared.asks.clone();
    tokio::spawn(async move {
        let taking = |_| Err("this node takes nothing handed".to_owned());
        let carries = Carries::of([(Newer::Senses, true)]);
        let lines = BufReader::new(reading).lines();
        to_link(&asks, ("wren", carries), lines, writing, taking).await;
    });
    let (hearing, answering) = tokio::io::split(link_end);
    let mut hears = BufReader::new(hearing).lines();
    let said = tokio::time::timeout(PACED, hears.next_line()).await;
    let said = said.expect("the node says it in time");
    let said = said.expect("its line is read").expect("a line");
    let said: Value = serde_json::from_str(&said).expect("it reads");
    assert_eq!(said, json!({"Ok": "Carrying"}), "the node carries it");
    (hears, answering)
}

// On a worker machine the lanes read changes, and a lane's move wakes
// no parked cell until the node's own word, or its maker's, says the
// same. But a unit a line said here told was asked of the maker no
// more, so that word never came: a cell parked by its pi host's clock
// slept through the close of the change it sensed. So the maker is
// asked of what a lane alone moved that a parked cell senses, and its
// word of the same wakes the cell.
#[tokio::test(start_paused = true)]
async fn a_parked_cell_is_woken_once_its_maker_says_what_a_lane_moved() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its real path");
    let dir = dir.as_path();
    let mut shared = sensing_node(dir);
    made_by_wren(&mut shared, dir);
    reading_changes(&shared);
    let (_gathering, wake) = gathering_for_a_parked_cell(dir, &shared, &["CCCCCC"]).await;
    let mine = format!("{TERN}/12");
    let merged = json!({"unit": mine, "fields": {"state": "merged"}});

    let said = shared
        .lanes_found("changes".to_owned(), vec![merged.clone()])
        .await;
    assert!(said.is_ok(), "the lane's word is taken: {said:?}");
    tokio::time::sleep(PAST_A_DRAW).await;
    assert!(!wake.exists(), "a lane's word alone wakes nothing");

    let (mut hears, mut answering) = carried_to_wren(&shared).await;
    let _reading = Gathering(tokio::spawn(shared.clone().read_through_maker()));
    let said = tokio::time::timeout(PACED, hears.next_line()).await;
    let said = said.expect("wren is asked of what the lane moved");
    let said = said.expect("its line is read").expect("a line");
    let asked: Value = serde_json::from_str(&said).expect("it reads");
    let senses = &asked["asked"]["Senses"];
    assert_eq!(
        [&senses["source"], &senses["units"]],
        [&json!("changes"), &json!([mine])],
        "wren is asked of the change a lane alone moved, which the parked cell senses"
    );

    let ask = asked["ask"].as_u64().expect("the ask's number");
    let told = json!({"MachineSensed": {"lines": [merged], "count": 1, "shut": []}});
    let line = format!("{}\n", json!({"ask": ask, "reply": {"Ok": told}}));
    let wrote = answering.write_all(line.as_bytes()).await;
    wrote.expect("the link answers");
    tokio::time::sleep(PAST_A_DRAW).await;
    assert_eq!(
        questions_to(&shared, "@CCCCCC").len(),
        1,
        "wren's word of what the lane moved asks it once"
    );
    assert!(wake.exists(), "and wakes it");
}
