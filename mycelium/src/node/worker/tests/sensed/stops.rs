//! What a node that stops leaves at rest of what its cells sense:
//! the tray whole, as it was last said into, however lately it
//! rested before.

use serde_json::{Value, json};

use super::super::Client;
use super::said::on_a_node;
use super::{TERN, covered, lane, line};

// A node that starts again takes up what rested, so one that stopped
// with a saying yet to rest would tell its cells again what they were
// told, or hold a change as it stood before.
#[tokio::test]
async fn a_node_that_stops_leaves_at_rest_what_its_tray_was_last_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    on_a_node(dir.path(), true, move |worker| {
        let _present = lane(worker);
        covered(&socket, 1);
        // Two sayings, one straight after the other.
        for draft in ["yes", "no"] {
            let lines = [line(TERN, "draft", draft)];
            let said = json!({"Found": {"source": "changes", "lines": lines}});
            let found = Client::connect(worker).ask(&said);
            assert_eq!(found["Ok"]["Found"]["moved"], 1, "{found}");
        }
    })
    .await;
    let rested = std::fs::read(dir.path().join("receptors/sensed.json")).expect("it rested");
    let rested: Value = serde_json::from_slice(&rested).expect("an object");
    let units = rested["units"].as_array().expect("a list").iter();
    let held: Vec<&Value> = units.filter(|unit| unit["unit"] == TERN).collect();
    assert_eq!(
        held.iter().map(|unit| &unit["fields"]).collect::<Vec<_>>(),
        [&json!({"draft": "no"})],
        "the change rests as the second saying left it"
    );
}
