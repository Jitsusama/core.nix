//! What these tests write into a store and read back of a look at it.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

use serde_json::Value;
use tokio::sync::watch;

use super::super::{Hyphae, Indexed, MOST, Read, index};

pub(super) const KESTRL: &str = "QEST-20261116-KESTRL";

pub(super) const README: &str = "---\nid: QEST-20261116-KESTRL\nkind: subquest\nparent: QEST-20261101-OSPREY\nstatus: active\npriority: driving\nsessions:\n  - id: rower\n    status: ended\n---\n# Teach Kestrel to Hover\n\n## Summary\n\nKestrel learns to hover over one field.\n";

/// How long a test waits on the index before it says it never came.
pub(super) const PATIENCE: Duration = Duration::from_secs(30);

/// Writes `text` at `relative` in `store`, making its folders.
pub(super) fn write(store: &Path, relative: &str, text: &str) {
    let path = store.join(relative);
    fs::create_dir_all(path.parent().expect("a folder")).expect("its folder");
    fs::write(path, text).expect("written");
}

/// Says the file at `relative` in `store` last changed `seconds` after
/// the epoch.
pub(super) fn changed(store: &Path, relative: &str, seconds: u64) {
    fs::File::options()
        .write(true)
        .open(store.join(relative))
        .expect("opened")
        .set_modified(UNIX_EPOCH + Duration::from_secs(seconds))
        .expect("its time set");
}

/// What a look at `store` finds, held to what the node holds one to.
pub(super) fn looked(store: &Path, read: &mut Read) -> Indexed {
    index(store, read, &MOST).expect("the store is read")
}

/// The index of `store`, each record parsed, by its key.
pub(super) fn indexed(store: &Path) -> BTreeMap<String, Value> {
    parsed(looked(store, &mut Read::new()))
}

/// Each record `found` holds, parsed, by its key.
pub(super) fn parsed(found: Indexed) -> BTreeMap<String, Value> {
    found
        .records
        .into_iter()
        .map(|(key, record)| (key, record.value()))
        .collect()
}

/// The names of the documents `record` lists.
pub(super) fn names(record: &Value) -> Vec<&str> {
    record["documents"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|document| document["name"].as_str())
        .collect()
}

/// The ids of the quests `hyphae` holds.
pub(super) fn held(hyphae: &Hyphae) -> Vec<String> {
    hyphae
        .records()
        .into_values()
        .filter_map(|record| record.value()["id"].as_str().map(str::to_owned))
        .collect()
}

/// Waits until `hyphae`, which tells `told`, holds the quest `id`.
pub(super) async fn holds(hyphae: &Hyphae, told: &mut watch::Receiver<u64>, id: &str) {
    let found = async {
        while !held(hyphae).iter().any(|held| held == id) {
            told.changed().await.expect("the index stands");
        }
    };
    tokio::time::timeout(PATIENCE, found)
        .await
        .unwrap_or_else(|_| panic!("the index never held {id}"));
}
