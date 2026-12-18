//! How many sessions a machine carried off that no settling says
//! whole elsewhere, as the machine's node counts them and says in
//! its record: skiff is the machine left, tern the one a session
//! went to, and a `pi-carry` the test writes stands in for the
//! harness's, saying of each session's record what a case needs.

use super::super::makers::MAKER;
use super::settle_asked::{
    HARBOUR, asked_to_settle, carried, of_harbour, seen_on, skiff_left_by_harbour, skiff_settling,
    stands_in,
};
use super::*;

/// What a stand-in says of a carry it settled whose session lacks
/// two things elsewhere.
const LACKS_TWO: &str = r#"echo '{"kind":"settled","session":"s-harbour","let":0}'
echo '{"kind":"record","session":"s-harbour","whole":false,"lacks":["a","b"]}'"#;

/// What a stand-in says of a carry it settled whose session is whole
/// elsewhere.
const WHOLE: &str = r#"echo '{"kind":"settled","session":"s-harbour","let":1}'
echo '{"kind":"record","session":"s-harbour","to":"tern","whole":true}'"#;

/// A minute.
const MINUTE: Duration = Duration::from_secs(60);

// A machine whose sessions were all carried off was stopped only
// once a hand had compared what each left with what landed, since
// its node kept nothing of whether a session was whole elsewhere.
// It counts each from the time it left, through a settling that
// says it isn't whole, until one says it whole.
#[tokio::test]
async fn a_machine_counts_a_session_it_carried_until_a_settling_says_it_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = skiff_left_by_harbour(dir.path(), LACKS_TWO);
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(1),
        "a session seen where it went, with no settling kept of its carry, is counted"
    );
    asked_to_settle(&machine, of_harbour())
        .await
        .expect("it settles");
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(1),
        "and still once a settling says it isn't whole"
    );
    stands_in(dir.path(), WHOLE);
    asked_to_settle(&machine, of_harbour())
        .await
        .expect("it settles again");
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(0),
        "and no more once a later settling says it whole"
    );
    let measured = serde_json::to_value(machine.measure()).expect("a record");
    assert_eq!(
        measured["carried_unwhole"],
        json!(0),
        "and its record says how many, for a node that would stop it to read"
    );
    machine.settles = None;
    assert_eq!(
        machine.counts_carried_unwhole(),
        None,
        "a node that settles no carries says none, which is no count of none"
    );
}

// Only a session that left is counted: one seen where its carry
// named, or one that wrote its done file here since and is seen
// nowhere. One still here, one gone that wrote no done file, and one
// another machine carried, left nothing here by a carry of this
// machine's.
#[tokio::test]
async fn only_a_session_that_left_a_machine_is_counted_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = skiff_settling(dir.path(), WHOLE);
    machine.scratch = Some(dir.path().join("scratch"));
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(0),
        "a machine that carried no session counts none"
    );
    carried(&machine, "s-harbour", ("skiff", MAKER), MINUTE);
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(0),
        "a session seen nowhere that wrote no done file here isn't known to have left"
    );
    seen_on(&machine, "s-harbour", "skiff");
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(0),
        "nor is one that still runs here"
    );
    carried(&machine, "s-wren", ("kestrel", MAKER), MINUTE);
    seen_on(&machine, "s-wren", MAKER);
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(0),
        "and a carry from another machine is no leaving of this one"
    );
    carried(&machine, "s-quay", ("skiff", MAKER), MINUTE);
    let handover = dir.path().join("scratch").join(HARBOUR).join("handover");
    fs::create_dir_all(handover.join("skiff")).expect("its handover");
    let done = json!({"session": "s-quay", "at": jiff::Timestamp::now().to_string()});
    fs::write(
        handover.join("skiff").join("s-quay.done.json"),
        done.to_string(),
    )
    .expect("its done file");
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(1),
        "a session that wrote its done file here since its carry, seen nowhere yet, has left"
    );
    seen_on(&machine, "s-harbour", MAKER);
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(2),
        "and so has one seen running where its carry named"
    );
    assert!(
        !dir.path().join("carried-whole.jsonl").exists(),
        "counting makes no file: one is written only as a carry settles"
    );
}
