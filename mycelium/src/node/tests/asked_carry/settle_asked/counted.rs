//! What the machine a carried session left feeds its `pi-carry` of
//! what the landing's node counted laid there: skiff is the machine
//! left, tern the one that asks, and the `pi-carry` the test writes
//! keeps what it was fed. And what that program says became of each
//! part the scratch left packed there, as skiff answers it.

use super::landed::{TAKES_ONE, asked_to_take, one_taken, skiff_left_its_scratch};
use super::*;

/// What tern's node says it counted of the one part HARBOR's
/// scratch crossed in, its sum as `sum` says.
fn counted(sum: &str) -> Value {
    json!({"carry": "2026-11-28T20:00:12.004Z", "parts": [{
        "file": "s-harbour.scratch.0.tar", "entries": 3, "bytes": 4096, "sha256": sum,
    }]})
}

/// What a stand-in answers that takes one entry of a scratch and
/// only names the one part it left packed, as a machine's first
/// asking of parts does.
const LISTS_A_PART: &str = r#"echo '{"kind":"scratch","path":"runs","did":"let go","bytes":4096}'
echo '{"kind":"part","path":"bulk/skiff/s-harbour.scratch.0.tar","did":"listed","bytes":9}'"#;

// A machine's first asking of parts only names each part it would
// take, though it let every entry go. Answered with the entries
// alone, such an asking reads as a scratch taken and is asked no
// more, and the parts stay for good. So what became of each part is
// answered among the rows of the scratch left, in the words an
// entry's row is said in, and an answer that holds one only named
// says no scratch taken: its asker asks again.
#[tokio::test]
async fn what_became_of_each_part_left_packed_is_answered_among_the_rows_of_the_scratch() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_left_its_scratch(dir.path(), LISTS_A_PART);
    let arrival = json!({"whole": true, "session": "s-harbour", "from": "skiff"});
    let asked = json!({
        "session": "s-harbour", "arrival": arrival, "from": MAKER,
        "from_counted": counted(&"a".repeat(64)),
    });
    let answered = asked_to_take(&machine, asked).await;
    let part = "bulk/skiff/s-harbour.scratch.0.tar";
    assert_eq!(
        answered,
        Ok(json!({"Settled": {
            "trees": [],
            "scratch_left": [
                {"path": "runs", "did": "let go", "bytes": 4096},
                {"path": part, "did": "listed", "bytes": 9},
            ],
            "let": 0,
        }})),
        "the part's row is answered after the entry's, as the program said it"
    );
    let settled = answered.ok().map(|answered| answered["Settled"].clone());
    let settled: crate::wire::Settled =
        serde_json::from_value(settled.unwrap_or_default()).expect("an answer of rows");
    assert!(
        !settled.scratch_taken(),
        "an answer that holds a part only named says no scratch taken, so it is asked again"
    );
}

/// What skiff's `pi-carry` is fed where tern asks that HARBOR's
/// scratch be taken on `arrival`, handing `counted` beside it where
/// it hands any; the ask is answered as one that hands none is.
async fn fed_of(arrival: &Value, counted: Option<Value>) -> Value {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_left_its_scratch(dir.path(), TAKES_ONE);
    let mut asked = json!({"session": "s-harbour", "arrival": arrival, "from": MAKER});
    if let Some(counted) = counted {
        asked["from_counted"] = counted;
    }
    assert_eq!(
        asked_to_take(&machine, asked).await,
        Ok(one_taken()),
        "the ask is honoured as one that hands no count is, whatever count it hands"
    );
    let fed = fs::read(dir.path().join("fed")).expect("what it was fed is kept");
    serde_json::from_slice(&fed).expect("it is fed JSON")
}

// A fenced command of the session's hypha writes the arrival, so a
// count that lay in it would be the session's word. The count a
// landing's node hands lies beside the arrival and is fed beside
// it, under a key of the node's own, which is how the program
// tells the node's word from the session's: whatever an arrival
// says under that key stays inside the arrival. A count past its
// bounds is fed as none, and none proves nothing laid.
#[tokio::test]
async fn the_count_a_landings_node_hands_is_fed_beside_the_arrival_and_never_from_within_it() {
    let sum = "a".repeat(64);
    let arrival = json!({"whole": true, "session": "s-harbour", "from": "skiff"});
    assert_eq!(
        fed_of(&arrival, Some(counted(&sum))).await,
        json!({"on": MAKER, "arrival": arrival, "counted": counted(&sum)}),
        "a count within its bounds is fed beside the arrival, as it was handed"
    );
    let mut says_one = arrival.clone();
    says_one["counted"] = counted(&sum);
    says_one["from_counted"] = counted(&sum);
    assert_eq!(
        fed_of(&says_one, None).await,
        json!({"on": MAKER, "arrival": says_one}),
        "what an arrival says of a count stays in the arrival: the node handed none"
    );
    assert_eq!(
        fed_of(&says_one, Some(counted(&"b".repeat(64)))).await,
        json!({"on": MAKER, "arrival": says_one, "counted": counted(&"b".repeat(64))}),
        "and the node's count is fed whatever the arrival says of one"
    );
    assert_eq!(
        fed_of(&arrival, Some(counted("whole"))).await,
        json!({"on": MAKER, "arrival": arrival}),
        "a count whose sum is none is past its bounds, and is fed as no count"
    );
}
