//! What the tests of the daemon's socket share: what a watch is told,
//! taken in a line at a time, until it holds what a test waits for.

use std::collections::BTreeMap;

use daemon_client::Client;
use serde_json::Value;

/// What a watch holds once `wanted` holds of it, taking in each line the
/// daemon says: its records, those that changed and the keys gone.
pub fn told(
    client: &mut Client,
    held: &mut BTreeMap<String, Value>,
    wanted: impl Fn(&BTreeMap<String, Value>) -> bool,
) {
    while !wanted(held) {
        take(held, &client.heard());
    }
}

/// Takes in one line a watch is told: its records, those that changed and
/// the keys gone.
pub fn take(held: &mut BTreeMap<String, Value>, said: &Value) {
    for record in said["records"]
        .as_array()
        .or_else(|| said["changed"].as_array())
        .into_iter()
        .flatten()
    {
        held.insert(record["key"].as_str().unwrap().to_owned(), record.clone());
    }
    for key in said["gone"].as_array().into_iter().flatten() {
        held.remove(key.as_str().unwrap());
    }
}
