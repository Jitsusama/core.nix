//! The lanes a worker sprouts on the machine that dialled it, as
//! they begin beside those that go there already.
//!
//! Each book here is its file laid before the node is made, and each
//! hold a record laid by hand whose holder is this process, so a
//! case says which lanes go and no lane is begun to make one.

use super::super::makers::{Keeps, MAKER, a_machine, relayed_as};
use super::*;

/// Another worker skiff dialled.
const OTHER: &str = "kestrel";

/// A line of skiff's book for a start that landed as the hold `held`
/// there, the person's, relayed from `from` where it names one, with
/// `more` of its keys.
fn line(held: &str, from: Option<&str>, more: &Value) -> Value {
    let mut line = json!({"by": "Person", "machine": "skiff", "held": held});
    line["at"] = json!(jiff::Timestamp::now().as_millisecond() - 60_000);
    line["relayed_from"] = json!(from);
    for (key, value) in more.as_object().into_iter().flatten() {
        line[key] = value.clone();
    }
    line
}

/// Skiff, where a person works, which dialled [`WORKER`] and
/// [`OTHER`] and keeps none as its maker: its book of starts holds
/// `lines` as its file kept them, and each hold of `running` runs
/// there. With it, the lane a worker sprouts on it.
fn skiff_holding(dir: &Path, lines: &[Value], running: &[&str]) -> (Shared<Memory>, Start) {
    let book: Vec<String> = lines.iter().map(Value::to_string).collect();
    fs::write(dir.join("starts.jsonl"), book.join("\n") + "\n").expect("the book's file is laid");
    let (mut skiff, fenced) = a_machine(dir, Keeps::None, true);
    for worker in [WORKER, OTHER] {
        skiff.store.mark_worker(worker, true);
    }
    skiff.held = dir.join("held");
    fs::create_dir_all(&skiff.held).expect("the holders' folder is made");
    for held in running {
        let record = json!({"id": held, "command": ["pi"], "folder": "/", "pid": 0,
                            "holder": std::process::id(),
                            "since": jiff::Timestamp::now().to_string()});
        let kept = skiff.held.join(format!("{held}.json"));
        fs::write(kept, record.to_string()).expect("the hold's record is laid");
        fs::write(hold::socket(&skiff.held, held), b"").expect("its socket stands");
    }
    let mut lane = fenced;
    lane.command = sprout::command("hello", None);
    lane.work.fence = Some(DeclaredFence {
        kind: FenceKind::Strict,
        from: FenceFrom::Spawn,
    });
    (skiff, lane)
}

/// What skiff answers `lane` relayed from `from` by an end that says
/// it proven: nothing where it began, or why it didn't.
async fn sprouted(skiff: &Shared<Memory>, dir: &Path, from: &str, lane: &Start) -> Option<String> {
    relayed_as(skiff, dir, (from, true, false), lane.clone())
        .await
        .err()
}

/// Says the hold `held` of `skiff` parked, as its holder's record
/// says of one whose program waits to be started again.
fn parks(skiff: &Shared<Memory>, held: &str) {
    let kept = skiff.held.join(format!("{held}.json"));
    let read = fs::read_to_string(&kept).expect("the hold's record is read");
    let mut record: Value = serde_json::from_str(&read).expect("the record parses");
    record["parked"] = json!(true);
    fs::write(kept, record.to_string()).expect("the hold's record is laid");
}

/// The lines of four lanes [`WORKER`] sprouted on skiff, as the holds
/// `aa000001` to `aa000004`.
fn four_lanes() -> Vec<Value> {
    (1..=4)
        .map(|nth| line(&format!("aa00000{nth}"), Some(WORKER), &json!({})))
        .collect()
}

// What goes is read of the holds that run, never of an end the book
// was told: with one of the four ended, whatever the book says of
// it, the worker's next lane begins.
#[tokio::test]
async fn a_worker_sprouts_again_once_one_of_its_four_lanes_runs_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let running = ["aa000001", "aa000002", "aa000004"];
    let (skiff, lane) = skiff_holding(dir.path(), &four_lanes(), &running);
    assert_eq!(
        sprouted(&skiff, dir.path(), WORKER, &lane).await,
        None,
        "wanted: a lane begun, three of the worker's running beside it"
    );
}

// The bound is each worker's own: another worker's lanes, the
// arrival of a carry the worker sent back and a hold begun on skiff
// itself fill nothing of it, however many run.
#[tokio::test]
async fn only_a_workers_own_lanes_count_toward_its_four() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut lines = four_lanes();
    lines.truncate(3);
    lines.push(line("bb000001", Some(OTHER), &json!({})));
    lines.push(line("bb000002", Some(OTHER), &json!({})));
    lines.push(line("cc000001", Some(WORKER), &json!({"arrives": true})));
    lines.push(line("dd000001", None, &json!({})));
    let running = [
        "aa000001", "aa000002", "aa000003", "bb000001", "bb000002", "cc000001", "dd000001",
    ];
    let (skiff, lane) = skiff_holding(dir.path(), &lines, &running);
    assert_eq!(
        sprouted(&skiff, dir.path(), WORKER, &lane).await,
        None,
        "wanted: a fourth lane begun, three of the worker's own running among seven holds"
    );
}

// Only a machine skiff keeps as a worker it dialled is held to the
// four: a relay from any other, with four it relayed running, begins
// as before.
#[tokio::test]
async fn a_machine_that_is_no_worker_is_held_to_no_number_of_lanes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let lines: Vec<Value> = (1..=4)
        .map(|nth| line(&format!("ee00000{nth}"), Some(MAKER), &json!({})))
        .collect();
    let running = ["ee000001", "ee000002", "ee000003", "ee000004"];
    let (skiff, lane) = skiff_holding(dir.path(), &lines, &running);
    assert_eq!(
        sprouted(&skiff, dir.path(), MAKER, &lane).await,
        None,
        "wanted: a fifth begun for a machine that is no worker"
    );
}

// A parked lane runs no program, so it is none of its worker's
// four: with four of its lanes held on skiff and one of them parked,
// the worker's next begins.
#[tokio::test]
async fn a_workers_parked_lane_counts_as_none_of_its_four() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let running = ["aa000001", "aa000002", "aa000003", "aa000004"];
    let (skiff, lane) = skiff_holding(dir.path(), &four_lanes(), &running);
    parks(&skiff, "aa000004");
    assert_eq!(
        sprouted(&skiff, dir.path(), WORKER, &lane).await,
        None,
        "wanted: a lane begun beside three that run and a fourth parked"
    );
}
