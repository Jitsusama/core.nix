//! Whose each name is where two sessions say it, as the node's ties
//! name cells: the fold follows the hubs, so a name goes to a holder
//! of this machine's, then to a holder elsewhere at its own address,
//! then to a session here that lists it, and only then to any other
//! session another machine says.

use super::*;

/// A presence of `session` listing `addresses`, at work, declaring
/// `subjects`.
fn says(session: &str, addresses: &[&str], subjects: &[&str]) -> Value {
    json!({"session": session, "addresses": addresses, "groups": [],
           "busy": true, "state": "working", "subjects": subjects,
           "at": jiff::Timestamp::now().to_string()})
}

// Every own address elsewhere was laid before a name a session here
// lists (our round 000063 F2, F8, F15), a session's that holds no
// subject or has ended too: so a machine's bare word took a name a
// cell here lists, where the hubs seat neither. REEF01 lists SPARE2,
// which kestrel's session goes by, declaring nothing.
#[tokio::test]
async fn a_session_elsewhere_that_holds_no_subject_takes_no_name_one_here_lists() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    store.start_here("s-reef", says("s-reef", &["REEF01", "SPARE2"], &[]), true);
    store.start_elsewhere("s-gull", "kestrel", says("s-gull", &["SPARE2"], &[]));
    shared.read_sessions();
    assert_eq!(
        shared.who().get("SPARE2").map(String::as_str),
        Some("REEF01"),
        "a name a session here lists is its own before one that holds nothing elsewhere"
    );
}

// The address a session that arrived runs under was given to the cell
// it brought whoever else went by it (our round 000063 F1, F10, F16,
// F20). Where that session holds no subject and a holder elsewhere
// goes by the address, the hubs keep the holder among a subject's
// fits, and by the fold it read as never heard. KELP01's session
// arrives as DRIFT1, declaring nothing, and kestrel's holder goes by
// KELP01.
#[tokio::test]
async fn a_holder_elsewhere_keeps_its_address_from_a_cell_one_that_holds_nothing_brought() {
    const QUEST: &str = "QEST-20261115-HARBOUR";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let scratch = tempfile::tempdir().expect("a scratch folder");
    let (mut shared, store, _) = skiff_asked_of_both(dir.path());
    let handover = scratch.path().join(QUEST).join("handover/kestrel");
    fs::create_dir_all(&handover).expect("a handover");
    let brought = json!({"session": "s-kelp", "cell": "DRIFT1", "ties": []});
    fs::write(handover.join("s-kelp.cell.json"), brought.to_string()).expect("written");
    shared.scratch = Some(scratch.path().to_owned());
    let carried = arrival::Carried {
        quest: QUEST.to_owned(),
        from: "kestrel".to_owned(),
        at: jiff::Timestamp::now().as_millisecond(),
    };
    shared.arrivals.carried("s-kelp", carried);
    shared.read_arrivals();
    assert_eq!(
        shared.who().get("KELP01").map(String::as_str),
        Some("DRIFT1"),
        "the session that arrived is the cell it brought while no holder goes by its address"
    );
    let holds = says("s-gull", &["KELP01"], &["harbour:tides"]);
    store.start_elsewhere("s-gull", "kestrel", holds);
    shared.read_sessions();
    assert_eq!(
        shared.who().get("KELP01").map(String::as_str),
        Some("KELP01"),
        "the holder elsewhere is counted under the address it is a fit by"
    );
}

// Of two sessions that hold no subject and list one name, this
// machine's is read first (our round 000063 F5, F9): nothing failed
// where the sessions another machine says were read before it.
// REEF01 and kestrel's GULL03 both list SPARE3.
#[tokio::test]
async fn a_name_two_list_is_this_machines_session_before_another_machines() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    store.start_elsewhere(
        "a-gull",
        "kestrel",
        says("a-gull", &["GULL03", "SPARE3"], &[]),
    );
    store.start_here("s-reef", says("s-reef", &["REEF01", "SPARE3"], &[]), true);
    shared.read_sessions();
    assert_eq!(
        shared.who().get("SPARE3").map(String::as_str),
        Some("REEF01"),
        "this machine's session is read before another machine's"
    );
}

// What the fold is for (the same round, F5, F13): a holder elsewhere
// whose own address a session here lists, holding nothing, is ordered
// among a subject's fits by its own talk. WADE01 holds the subject
// and said nothing; kestrel's GULL01 holds it and talked; REEF01
// lists GULL01.
#[tokio::test]
async fn a_holder_elsewhere_one_here_lists_is_ordered_by_its_own_talk() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    store.start_here(
        "s-wade",
        says("s-wade", &["WADE01"], &["harbour:tides"]),
        true,
    );
    store.start_here("s-reef", says("s-reef", &["REEF01", "GULL01"], &[]), true);
    let gull = says("s-gull", &["GULL01"], &["harbour:tides"]);
    store.start_elsewhere("s-gull", "kestrel", gull);
    shared.read_sessions();
    talked(&store, "GULL01", "KELP01");
    shared.read_messages();
    let hubs = serde_json::to_string(&shared.hub_records()).expect("the hubs");
    assert!(
        hubs.contains(r#""fits":["WADE01","GULL01"]"#),
        "GULL01 talked, so WADE01, heard less, comes first: {hubs}"
    );
}
