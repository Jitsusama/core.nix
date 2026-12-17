//! Whose each name is where two sessions say it, as the node's ties
//! name cells: the fold follows the hubs, so a name goes to a holder
//! of this machine's, then to a holder elsewhere at its own address,
//! then to a session here that lists it, and only then to any other
//! session another machine says. And when the names are made: once,
//! and anew only when a session comes, goes or moves a word that
//! bears a name, or one arrives.

use super::*;

/// A presence of `session` listing `addresses`, at work, declaring
/// `subjects`.
fn says(session: &str, addresses: &[&str], subjects: &[&str]) -> Value {
    json!({"session": session, "addresses": addresses, "groups": [],
           "busy": true, "state": "working", "subjects": subjects,
           "at": jiff::Timestamp::now().to_string()})
}

/// Where the names `who` holds are kept in memory, by one of them.
/// Two askings held at once say one place only where the second was
/// handed the very names the first was: names made anew of the
/// sessions are others, kept elsewhere.
fn kept_at(who: &impl std::borrow::Borrow<woven::Who>) -> Option<*const u8> {
    who.borrow().values().next().map(|name| name.as_ptr())
}

/// `session` of `shared`'s machine arrived from kestrel as `cell`,
/// its cell's file read from a scratch folder that is handed back to
/// be kept.
fn arrived(shared: &mut Shared<Memory>, session: &str, cell: &str) -> tempfile::TempDir {
    const QUEST: &str = "QEST-20261115-HARBOUR";
    let scratch = tempfile::tempdir().expect("a scratch folder");
    let handover = scratch.path().join(QUEST).join("handover/kestrel");
    fs::create_dir_all(&handover).expect("a handover");
    let brought = json!({"session": session, "cell": cell, "ties": []});
    fs::write(
        handover.join(format!("{session}.cell.json")),
        brought.to_string(),
    )
    .expect("written");
    shared.scratch = Some(scratch.path().to_owned());
    let carried = arrival::Carried {
        quest: QUEST.to_owned(),
        from: "kestrel".to_owned(),
        at: jiff::Timestamp::now().as_millisecond(),
    };
    shared.arrivals.carried(session, carried);
    shared.read_arrivals();
    scratch
}

// A node that makes the names every cell goes by at each ask of a
// weaving, of the ties, of the hubs and of what the machine says of
// its talk makes them of every session, 452 of them, more than a
// hundred times in a minute in which no name moves, most of them to
// ask whether a weaving still stands: a fortieth of the node.
#[tokio::test]
async fn the_names_asked_again_while_none_moved_are_the_very_ones_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _store, _) = skiff_asked_of_both(dir.path());
    let first = shared.who();
    let again = shared.who();
    assert!(
        kept_at(&first).is_some(),
        "the node names its cells: {first:?}"
    );
    assert_eq!(
        kept_at(&again),
        kept_at(&first),
        "asked again with nothing moved, the names are the ones kept, made of no session anew"
    );
}

// Most of what a session says moves no name: it goes from work to
// rest and back, and says another title, many times an hour. WADE01
// holds a subject and lists SPARE5, then rests under another title.
#[tokio::test]
async fn a_session_that_moves_a_word_bearing_no_name_has_no_names_made_anew() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    let works = says("s-wade", &["WADE01", "SPARE5"], &["harbour:tides"]);
    store.start_here("s-wade", works, true);
    shared.read_sessions();
    let first = shared.who();
    let mut rests = says("s-wade", &["WADE01", "SPARE5"], &["harbour:tides"]);
    rests["busy"] = json!(false);
    rests["state"] = json!("listening");
    rests["title"] = json!("Counts the Tides");
    store.start_here("s-wade", rests, true);
    shared.read_sessions();
    let stands = (shared.lock().state.sessions().into_iter())
        .find(|one| one.id == "s-wade")
        .map(|one| (one.state, one.title));
    assert_eq!(
        stands,
        Some((record::State::Idle, Some("Counts the Tides".to_owned()))),
        "the node took the session as it rests"
    );
    let again = shared.who();
    assert_eq!(
        again.get("SPARE5").map(String::as_str),
        Some("WADE01"),
        "it goes by the names it did"
    );
    assert_eq!(
        kept_at(&again),
        kept_at(&first),
        "a session at rest under another title moved no name, so none is made anew"
    );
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
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut shared, store, _) = skiff_asked_of_both(dir.path());
    let _scratch = arrived(&mut shared, "s-kelp", "DRIFT1");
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

// A session kept from the cell it brought left the cell's own name
// to whoever listed it (our round 000066 F7): a holder elsewhere at
// the session's address that lists the cell's name second took the
// address and the name, on its machine's word. KELP01's session
// arrives as DRIFT1, declaring nothing; kestrel's holder goes by
// KELP01 and lists DRIFT1.
#[tokio::test]
async fn a_cell_kept_from_its_sessions_address_still_names_itself() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut shared, store, _) = skiff_asked_of_both(dir.path());
    let _scratch = arrived(&mut shared, "s-kelp", "DRIFT1");
    let holds = says("s-gull", &["KELP01", "DRIFT1"], &["harbour:tides"]);
    store.start_elsewhere("s-gull", "kestrel", holds);
    shared.read_sessions();
    let who = shared.who();
    assert_eq!(
        who.get("KELP01").map(String::as_str),
        Some("KELP01"),
        "the holder elsewhere keeps the address"
    );
    assert_eq!(
        who.get("DRIFT1").map(String::as_str),
        Some("DRIFT1"),
        "the cell that stands is no name of a session that lists it"
    );
}

// The address was kept from a cell only for a holder elsewhere (the
// same round, F14): a holder of this machine's at the address a
// session that arrived runs under, the session holding nothing, lost
// it to the cell and read as never heard. WADE01's session arrives as
// DRIFT2 declaring nothing, and a holder here goes by WADE01 too.
#[tokio::test]
async fn a_holder_here_keeps_its_address_from_a_cell_one_that_holds_nothing_brought() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut shared, store, _) = skiff_asked_of_both(dir.path());
    store.start_here("a-wade", says("a-wade", &["WADE01"], &[]), true);
    store.start_here(
        "s-wade",
        says("s-wade", &["WADE01"], &["harbour:tides"]),
        true,
    );
    shared.read_sessions();
    let _scratch = arrived(&mut shared, "a-wade", "DRIFT2");
    assert_eq!(
        shared.who().get("WADE01").map(String::as_str),
        Some("WADE01"),
        "the holder here is counted under the address it is a fit by"
    );
}

// The address was kept only from a session that holds nothing (our
// round 000067 F10): one that arrived saying a subject still took
// the address of a holder here, and with it every name that holder
// lists, for the cell it brought, and a subject is free to say.
// WADE01's session arrives as DRIFT2 holding a subject; a holder
// that did not arrive goes by WADE01 and lists SPARE9.
#[tokio::test]
async fn a_holder_that_arrived_takes_no_address_of_a_holder_that_did_not() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut shared, store, _) = skiff_asked_of_both(dir.path());
    let came = says("a-wade", &["WADE01"], &["harbour:oars"]);
    store.start_here("a-wade", came, true);
    let stayed = says("s-wade", &["WADE01", "SPARE9"], &["harbour:tides"]);
    store.start_here("s-wade", stayed, true);
    shared.read_sessions();
    let _scratch = arrived(&mut shared, "a-wade", "DRIFT2");
    let who = shared.who();
    assert_eq!(
        who.get("DRIFT2").map(String::as_str),
        Some("DRIFT2"),
        "the cell arrived and names itself"
    );
    assert_eq!(
        who.get("WADE01").map(String::as_str),
        Some("WADE01"),
        "the holder that did not arrive keeps its address"
    );
    assert_eq!(
        who.get("SPARE9").map(String::as_str),
        Some("WADE01"),
        "and each name it lists"
    );
}

// A holder that arrived and is kept from its cell was still seated by
// the cell's name (our round on the change before, F1, F10, F13):
// the hubs named every session that arrived as its cell, so the seat
// read as never heard, its talk told under the address, and the
// machine said the cell's count at the address. WADE01's session
// arrives as DRIFT2 holding the subject a holder at WADE01 holds;
// WADE01 talked with REEF01. The address is one fit, not two (our
// round on this test's change, F3, F7, F12, F16, F18).
#[tokio::test]
async fn a_holder_kept_from_its_cell_stands_by_the_address_it_is_heard_under() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut shared, store, _) = skiff_asked_of_both(dir.path());
    let stayed = says("s-wade", &["WADE01"], &["harbour:tides"]);
    store.start_here("s-wade", stayed, true);
    // Sessions are walked by id, so the one that arrived is walked
    // last, and its count is the one said at the address (F1, F6).
    let came = says("z-wade", &["WADE01"], &["harbour:tides"]);
    store.start_here("z-wade", came, true);
    shared.read_sessions();
    let _scratch = arrived(&mut shared, "z-wade", "DRIFT2");
    talked(&store, "WADE01", "REEF01");
    shared.read_messages();
    let hubs = shared.hub_records();
    let tides: Value =
        serde_json::from_str(hubs["hub:harbour:tides"].as_str()).expect("the hub reads back");
    assert_eq!(
        tides["fits"],
        serde_json::json!(["WADE01"]),
        "a cell kept from its address is no seat of its own, and the address is one"
    );
    let said = shared.measure_said().talked.unwrap_or_default();
    assert!(
        said.get("WADE01").is_some_and(|count| *count > 0.0),
        "the address is said with the talk heard under it: {said:?}"
    );
}

// A holder that arrived going by no address is seated as its cell
// (our round on the change before, F2, F8, F11): the hubs left it at
// its id, which is no address, so it held no seat at all.
#[tokio::test]
async fn a_holder_that_arrived_going_by_no_address_stands_as_its_cell() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut shared, store, _) = skiff_asked_of_both(dir.path());
    let came = says("a-wade", &["wade-01"], &["harbour:tides"]);
    store.start_here("a-wade", came, true);
    shared.read_sessions();
    let _scratch = arrived(&mut shared, "a-wade", "DRIFT2");
    let hubs = shared.hub_records();
    let tides: Value =
        serde_json::from_str(hubs["hub:harbour:tides"].as_str()).expect("the hub reads back");
    assert_eq!(tides["fits"], serde_json::json!(["DRIFT2"]), "{tides}");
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

// A session that arrived and holds a subject is the cell it brought
// though a holder elsewhere goes by its address (our round 000066
// F4, F8; no holder here does, which keeps it from its cell): nothing
// failed where the node kept every session at a holder's address
// elsewhere from its cell. KELP01's session arrives as DRIFT1 holding
// a subject, and kestrel's holder goes by KELP01.
#[tokio::test]
async fn a_holder_that_arrived_is_its_cell_though_a_holder_elsewhere_goes_by_its_address() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut shared, store, _) = skiff_asked_of_both(dir.path());
    store.start_here(
        "s-kelp",
        says("s-kelp", &["KELP01"], &["harbour:tides"]),
        true,
    );
    let holds = says("s-gull", &["KELP01"], &["harbour:tides"]);
    store.start_elsewhere("s-gull", "kestrel", holds);
    shared.read_sessions();
    let _scratch = arrived(&mut shared, "s-kelp", "DRIFT1");
    assert_eq!(
        shared.who().get("KELP01").map(String::as_str),
        Some("DRIFT1"),
        "a holder here that arrived is told by the cell it brought"
    );
}

// What the fold trusts of another machine is that it says a subject
// (the same round, F16): a session elsewhere that declares one keeps
// its own address from a session here that lists it and holds
// nothing. REEF01 lists SPARE4, which kestrel's holder goes by.
#[tokio::test]
async fn a_holder_elsewhere_keeps_its_address_from_one_here_that_lists_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    store.start_here("s-reef", says("s-reef", &["REEF01", "SPARE4"], &[]), true);
    let holds = says("s-gull", &["SPARE4"], &["harbour:tides"]);
    store.start_elsewhere("s-gull", "kestrel", holds);
    shared.read_sessions();
    assert_eq!(
        shared.who().get("SPARE4").map(String::as_str),
        Some("SPARE4"),
        "one subject said elsewhere keeps the address from a lister here"
    );
}

// What names kept must never do is say a name as it was. Each case
// from here asks the names first, so a node that keeps them holds
// them, then moves one word that bears a name and asks again.

/// What `name` is in the names `shared` says now, read whole.
fn named(shared: &Shared<Memory>, name: &str) -> Option<String> {
    shared.read_sessions();
    shared.who().get(name).cloned()
}

// A session come is named and one gone is named no longer. Kestrel's
// GULL07 comes, then its presence is taken away.
#[tokio::test]
async fn a_session_come_or_gone_since_the_names_were_asked_is_named_as_it_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    assert_eq!(named(&shared, "GULL07"), None, "no session goes by it yet");
    store.start_elsewhere("s-gull", "kestrel", says("s-gull", &["GULL07"], &[]));
    assert_eq!(
        named(&shared, "GULL07").as_deref(),
        Some("GULL07"),
        "a session come since is named"
    );
    store
        .remove_presence("s-gull", "kestrel")
        .expect("its presence goes");
    assert_eq!(
        named(&shared, "GULL07"),
        None,
        "and one gone since is named no longer"
    );
}

// A session's own address is the first it lists, and each other it
// lists is a name of its. WADE01 comes to go by WADE02 and to list
// SPARE6.
#[tokio::test]
async fn a_session_that_moved_its_address_or_lists_another_is_named_as_it_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    store.start_here("s-wade", says("s-wade", &["WADE01"], &[]), true);
    assert_eq!(
        named(&shared, "WADE01").as_deref(),
        Some("WADE01"),
        "it goes by its address"
    );
    store.start_here("s-wade", says("s-wade", &["WADE01", "SPARE6"], &[]), true);
    assert_eq!(
        named(&shared, "SPARE6").as_deref(),
        Some("WADE01"),
        "a name it lists since is its own"
    );
    store.start_here("s-wade", says("s-wade", &["WADE02", "SPARE6"], &[]), true);
    assert_eq!(
        named(&shared, "SPARE6").as_deref(),
        Some("WADE02"),
        "an address it took since is what its names are"
    );
    assert_eq!(
        named(&shared, "WADE01"),
        None,
        "and the one it left is nobody's"
    );
}

// A holder elsewhere keeps its own address from a session here that
// lists it, and one that holds nothing doesn't. REEF01 lists SPARE7,
// which kestrel's session goes by: it takes a subject, then leaves it.
#[tokio::test]
async fn a_session_that_took_or_left_a_subject_is_named_as_it_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    store.start_here("s-reef", says("s-reef", &["REEF01", "SPARE7"], &[]), true);
    store.start_elsewhere("s-gull", "kestrel", says("s-gull", &["SPARE7"], &[]));
    assert_eq!(
        named(&shared, "SPARE7").as_deref(),
        Some("REEF01"),
        "one that holds nothing elsewhere takes no name a session here lists"
    );
    let holds = says("s-gull", &["SPARE7"], &["harbour:tides"]);
    store.start_elsewhere("s-gull", "kestrel", holds);
    assert_eq!(
        named(&shared, "SPARE7").as_deref(),
        Some("SPARE7"),
        "a subject taken since keeps its address"
    );
    store.start_elsewhere("s-gull", "kestrel", says("s-gull", &["SPARE7"], &[]));
    assert_eq!(
        named(&shared, "SPARE7").as_deref(),
        Some("REEF01"),
        "and one left since keeps it no longer"
    );
}

// Only a session that runs holds a subject. Kestrel's holder goes by
// SPARE8, which REEF01 lists, and then parks.
#[tokio::test]
async fn a_holder_that_ran_no_longer_since_the_names_were_asked_is_named_as_it_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    store.start_here("s-reef", says("s-reef", &["REEF01", "SPARE8"], &[]), true);
    let holds = says("s-gull", &["SPARE8"], &["harbour:tides"]);
    store.start_elsewhere("s-gull", "kestrel", holds.clone());
    assert_eq!(
        named(&shared, "SPARE8").as_deref(),
        Some("SPARE8"),
        "a holder elsewhere keeps its address while it runs"
    );
    let mut parked = holds;
    parked["state"] = json!("parked");
    store.start_elsewhere("s-gull", "kestrel", parked);
    assert_eq!(
        named(&shared, "SPARE8").as_deref(),
        Some("REEF01"),
        "parked since, it holds nothing, and the name is the session's here that lists it"
    );
}

// Of two that hold nothing and list one name, this machine's is read
// first, and of two elsewhere the first by its id. GULL03 and REEF02
// both list SPARE9 on kestrel, then REEF02's session runs here.
#[tokio::test]
async fn a_session_said_by_another_machine_since_the_names_were_asked_is_named_as_it_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    let gull = says("a-gull", &["GULL03", "SPARE9"], &[]);
    store.start_elsewhere("a-gull", "kestrel", gull);
    let reef = says("s-reef2", &["REEF02", "SPARE9"], &[]);
    store.start_elsewhere("s-reef2", "kestrel", reef.clone());
    assert_eq!(
        named(&shared, "SPARE9").as_deref(),
        Some("GULL03"),
        "of two elsewhere the first by its id has the name"
    );
    store
        .remove_presence("s-reef2", "kestrel")
        .expect("kestrel's word of it goes");
    store.start_here("s-reef2", reef, true);
    assert_eq!(
        named(&shared, "SPARE9").as_deref(),
        Some("REEF02"),
        "run here since, it is read before another machine's"
    );
}

// A session that arrives is told by the cell it brought, and one
// carried in again by its own address until its cell is read anew.
#[tokio::test]
async fn a_session_arrived_since_the_names_were_asked_is_named_as_it_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut shared, _store, _) = skiff_asked_of_both(dir.path());
    assert_eq!(
        named(&shared, "KELP01").as_deref(),
        Some("KELP01"),
        "it goes by its address"
    );
    let _scratch = arrived(&mut shared, "s-kelp", "DRIFT1");
    assert_eq!(
        shared.who().get("KELP01").map(String::as_str),
        Some("DRIFT1"),
        "arrived since, it is the cell it brought"
    );
    let again = arrival::Carried {
        quest: "QEST-20261115-ELSEWHERE".to_owned(),
        from: "kestrel".to_owned(),
        at: jiff::Timestamp::now().as_millisecond(),
    };
    shared.arrivals.carried("s-kelp", again);
    assert_eq!(
        shared.who().get("KELP01").map(String::as_str),
        Some("KELP01"),
        "carried in again since, the cell it came with before is let go"
    );
}
