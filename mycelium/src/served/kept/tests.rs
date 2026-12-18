use std::collections::BTreeMap;
use std::time::{Duration, UNIX_EPOCH};

use serde_json::{Value, json};

use crate::daemon::Record;
use crate::served::Served;
use crate::served::tests::{quests, until, write_at};

/// Whether `one` and `other` are the same bytes, held once.
fn held_once(one: &Record, other: &Record) -> bool {
    std::ptr::eq(one.as_str(), other.as_str())
}

/// Whether the quest `key` of `records` is titled `title`.
fn titled(records: &BTreeMap<String, Value>, key: &str, title: &str) -> bool {
    records.get(key).map(|record| &record["title"]) == Some(&json!(title))
}

// A kind's records are asked for at every build of it, and by the
// node's own judgements: each asker is handed the bytes the node
// keeps, and none a copy of its own.
#[tokio::test]
async fn every_asker_of_a_kind_is_handed_the_very_bytes_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = dir.path().join("quests.json");
    let written = json!({"quests": [{"id": "A", "title": "a"}]});
    write_at(&file, &written, UNIX_EPOCH + Duration::from_secs(1));
    let served = Served::start(BTreeMap::from([("quest".to_owned(), quests(&file))]));
    let mut told = served.told("quest").expect("quest is served");
    let read = |records: &BTreeMap<String, Value>| titled(records, "quest:A", "a");
    until(&served, &mut told, "quest", read, "it is read").await;

    let all = served.records("quest").expect("served");
    let again = served.records("quest").expect("served");
    let shown = served.shown("quest").expect("served");
    let whole = served
        .records_whole("quest")
        .expect("served")
        .expect("whole");
    for (asked, handed) in [("again", &again), ("shown", &shown), ("whole", &whole)] {
        assert!(
            held_once(&handed["quest:A"], &all["quest:A"]),
            "asked {asked}, it is the bytes kept, and no copy of them"
        );
    }
}

// A file is written whole, so each read of it reads every record. One
// that didn't change stays the very bytes kept, which every build
// holds, and only one that changed is held anew.
#[tokio::test]
async fn a_record_read_again_unchanged_stays_the_very_bytes_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = dir.path().join("quests.json");
    let first = UNIX_EPOCH + Duration::from_secs(1_800_000_000);
    let written = |b: &str| json!({"quests": [{"id": "A", "title": "a"}, {"id": "B", "title": b}]});
    write_at(&file, &written("one"), first);
    let served = Served::start(BTreeMap::from([("quest".to_owned(), quests(&file))]));
    let mut told = served.told("quest").expect("quest is served");
    let one = |records: &BTreeMap<String, Value>| titled(records, "quest:B", "one");
    until(&served, &mut told, "quest", one, "it is read").await;
    let before = served.records("quest").expect("served");

    write_at(&file, &written("two"), first + Duration::from_secs(60));
    let two = |records: &BTreeMap<String, Value>| titled(records, "quest:B", "two");
    until(&served, &mut told, "quest", two, "read again").await;
    let after = served.records("quest").expect("served");
    assert!(
        held_once(&after["quest:A"], &before["quest:A"]),
        "the one that didn't change is the bytes kept before"
    );
    assert_eq!(
        (after["quest:A"].heard(), after["quest:B"].heard()),
        (1_800_000_000_000, 1_800_000_060_000),
        "heard when it was, and the one that changed as the file was written"
    );
}
