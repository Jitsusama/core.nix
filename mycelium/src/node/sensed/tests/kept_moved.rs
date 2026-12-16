//! What the node says to its tray of a machine as the store tells
//! of its move, from the loop that runs for as long as the node does.

use std::time::Duration;

use super::*;
use crate::facts;
use crate::store::Change;

/// Each unit AAAAAA was told of at the node of `shared`.
fn told_of(shared: &Shared<Memory>) -> Vec<Value> {
    let records = read(&shared.sensing.tray, 0);
    let told = |record: &Value| record["told"].as_array().cloned().unwrap_or_default();
    let units = records.iter().flat_map(told);
    units.map(|told| told["unit"].clone()).collect()
}

/// Waits until AAAAAA was told of `unit` at the node of `shared`,
/// looking again as the tray tells of each move.
async fn told_in_time(shared: &Shared<Memory>, unit: &str) {
    let mut moves = shared.sensing.tray.moves();
    let looking = async {
        while !told_of(shared).contains(&json!(unit)) {
            moves.changed().await.expect("the tray tells of its moves");
        }
    };
    let waited = tokio::time::timeout(Duration::from_secs(30), looking).await;
    assert!(
        waited.is_ok(),
        "wanted {unit} told in time, of {:?}",
        told_of(shared)
    );
}

// A cell that senses the machines is told of one as the store says
// it moved, with no minute passing: the node says it to the tray
// from the loop that runs for as long as the node does.
#[tokio::test]
async fn a_machine_the_store_says_moved_is_said_to_the_tray_with_no_minute_passing() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = node(dir.path());
    let mark = jiff::Timestamp::now().as_millisecond();
    shared.sensing.tray.stand(&one(&["machines/skiff"]), mark);
    let saying = tokio::spawn(shared.clone().say_unread());
    told_in_time(&shared, "machines/skiff/skiff").await;
    let tern = facts::measure("tern", &facts::Sources::nowhere());
    shared.store.put_machine(&tern).expect("tern's record");
    shared.changed(Change::Machine("tern".to_owned()));
    told_in_time(&shared, "machines/skiff/tern").await;
    saying.abort();
}
