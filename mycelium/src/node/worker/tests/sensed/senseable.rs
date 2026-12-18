//! What may be sensed on the machine, as a lane asks it through the
//! worker socket: answered whatever the node's start line opens, with
//! the units of the table open to the fence the node says its hold
//! was started in, and to every session where it says none.

use super::*;
use crate::declared::Kind;

/// The repositories a [`worker_machine`]'s table opens to every cell,
/// and the one more it opens to a cell in no fence.
const TO_EVERY: [&str; 2] = [
    "changes/git.example/jsama/tern",
    "changes/git.example/jsama/skiff",
];
const TO_UNFENCED: &str = "changes/git.example/jsama/osprey";

/// What the node behind `worker` answers this process, asking what
/// may be sensed as the cell at `address` where one is given: the
/// fence it was judged by and the units of `changes` open to it.
fn told(worker: &Path, address: Option<&str>) -> (Value, Vec<String>) {
    let answer = Client::connect(worker).ask(&json!({"Senseable": {"address": address}}));
    let said = &answer["Ok"]["Senseable"];
    assert!(
        said.is_object(),
        "what may be sensed is refused to nobody: {answer}"
    );
    let open = said["sources"]["changes"]["open"].as_array();
    let open = open.map(|open| open.iter().filter_map(Value::as_str).map(str::to_owned));
    (
        said["fence"].clone(),
        open.map(Iterator::collect).unwrap_or_default(),
    )
}

// A lane is a session too, and learnt what its machine opened only by
// being refused. Its hold is the node's to name and its fence the
// node's to say, so it is told the units of that fence and no more.
#[tokio::test]
async fn a_lane_is_told_the_units_open_to_the_fence_its_hold_was_started_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    // Not started to take or say what its cells sense, which this ask
    // doesn't wait on: it says sources and units, never what one holds.
    let given = worker_machine(dir.path(), Some(P4242), false);
    let held = given.held.clone();
    let (stop, node) = alone_with(&store, &socket, given);
    tokio::task::spawn_blocking(move || {
        let _present = lane(&worker);
        covered(&socket, 1);
        let every = (json!("strict"), TO_EVERY.map(str::to_owned).to_vec());
        assert_eq!(
            told(&worker, Some("7WRKR1")),
            every,
            "a hold whose fence the node doesn't say is told what every session is"
        );
        crate::hold::say_fenced(&held, "5e551011", Kind::None).expect("no fence is said");
        let mut unfenced = every.1.clone();
        unfenced.push(TO_UNFENCED.to_owned());
        assert_eq!(
            told(&worker, Some("7WRKR1")),
            (json!("none"), unfenced),
            "one the node started in no fence, naming the cell it runs, every unit"
        );
        assert_eq!(
            told(&worker, Some("4UHC5Q")),
            every,
            "naming a cell its hold doesn't run, what every session is"
        );
        assert_eq!(told(&worker, None), every, "as is one naming none");
        crate::hold::say_fenced(&held, "5e551011", Kind::Fence).expect("a fence is said");
        assert_eq!(
            told(&worker, Some("7WRKR1")),
            (json!("fence"), every.1.clone()),
            "and one that has run fenced since is judged by that fence"
        );
    })
    .await
    .expect("the worker's side ran");
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}
