//! A finding of a lane ended with no end asked says what to read
//! before anything brings its session back, and no words that start
//! one; and it is held back while this node reads that the session is
//! in another's hand: a living hold here that names it, or a carry
//! its own machine's node told of within the hour.

use super::told_lost::{booked, lane_on, looks_in, runs_here, started, told_lost};
use super::*;

/// A lane of tern's, held there as `held`, its presence last written
/// eleven minutes ago, that tern's link said ended.
fn gone_from_tern(store: &Memory, (id, address): (&str, &str), held: &str) {
    lane_on(store, (id, address), ("tern", held), 11);
    store.remove_presence(id, "tern").expect("let go");
}

// On 10 December 2026 a room's node carried a session itself, the
// carry failed and that node brought the session back to a prompt
// that wrote no presence. The node of the machine its starter ran on
// read none of that, told it as ended and said the words that start
// it, and a second of it was started beside the first.
#[tokio::test]
async fn a_finding_says_what_to_read_of_a_lane_and_no_words_that_start_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "a1", &json!({"title": "the oars"}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0a01", "LANE01"), "a1");

    let _skiff = started(dir.path(), &store);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "its starter is told of it: {told:?}");
    let text = &told[0];
    assert!(
        text.contains("`mycelium stands SESSION` asked there")
            && text.contains("on the machine it was held on and on any it was carried to")
            && text.contains("Only `ended` there is a loss"),
        "it says what to read first, where, and which word is a loss: {text}"
    );
    assert!(
        !text.contains("mycelium start") && !text.contains("pi --session"),
        "and no words that start a session: {text}"
    );
}

// A session brought back, or started again by hand, runs in a hold
// before it writes a presence, and may write none for as long as it
// waits at a prompt. The hold's command names it all the while.
#[tokio::test]
async fn a_lane_a_living_hold_here_names_is_told_only_once_that_hold_is_over() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "b1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0b01", "LANE01"), "b1");
    // A hold here resumes it, and no presence of it is written.
    let held = dir.path().join("held");
    let (holder, program) = holds_for_real(&held, "b9");
    let _let_go = LetGo(vec![holder, program]);
    let record = held.join("b9.json");
    let mut kept: Value =
        serde_json::from_slice(&fs::read(&record).expect("its record")).expect("a record");
    kept["command"] = json!(["pi", "--session", "0b01"]);
    fs::write(&record, kept.to_string()).expect("its record names the session");

    let skiff = started(dir.path(), &store);
    assert_eq!(
        told_lost(&store),
        Vec::<String>::new(),
        "a session a living hold here names is not told as ended"
    );

    // The hold is over, and still no presence of it stands anywhere.
    fs::remove_file(&record).expect("its record goes");
    looks_in(&skiff, 1);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "then it is told as any is: {told:?}");
    assert!(
        told[0].contains("LANE01 on tern, held b1,"),
        "by where it was held: {told:?}"
    );
}

// A carry is its own machine's node's to end: it lands the session
// or brings it back. What that node tells of the carry says no more
// of how it stands, so it holds the finding back for the hour a
// carry is taken as on its way, and no longer: a lane carried and
// lost is told late, never left untold.
#[tokio::test]
async fn a_lane_its_own_machine_told_a_carry_of_is_told_only_past_the_carrys_hour() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    for held in ["c1", "c2", "c3"] {
        booked(dir.path(), "tern", held, &json!({}));
    }
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0c01", "LANE01"), "c1");
    gone_from_tern(&store, ("0c02", "LANE02"), "c2");
    gone_from_tern(&store, ("0c03", "LANE03"), "c3");
    // Tern's node told of a carry of the first from tern, twelve
    // minutes ago, and of one the third refused. Heron's told of a
    // carry of the second from heron, which says nothing of tern's.
    let ordered = (jiff::Timestamp::now() - jiff::SignedDuration::from_mins(12)).to_string();
    let carry = |session: &str, from: &str, to: &str| json!({"at": ordered, "session": session, "from": from, "to": to, "left": true});
    let mut refused = carry("0c03", "tern", "heron");
    refused["refused"] = json!("it is busy");
    refused["left"] = json!(false);
    store
        .put_told_carries("tern", &[carry("0c01", "tern", "heron"), refused])
        .expect("tern's carries are kept");
    store
        .put_told_carries("heron", &[carry("0c02", "heron", "tern")])
        .expect("heron's carries are kept");

    let skiff = started(dir.path(), &store);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "one finding tells of two: {told:?}");
    assert!(
        told[0].contains("LANE02 on tern, held c2,")
            && told[0].contains("LANE03 on tern, held c3,")
            && !told[0].contains("LANE01"),
        "the one its machine carries is held back, and no other: {told:?}"
    );

    // Past the carry's hour its machine's word holds nothing back.
    looks_in(&skiff, 49);
    let told = told_lost(&store);
    assert_eq!(told.len(), 2, "it is told late, not left untold: {told:?}");
    assert!(
        told.iter()
            .any(|text| text.contains("LANE01 on tern, held c1,")),
        "by where it was held: {told:?}"
    );
}
