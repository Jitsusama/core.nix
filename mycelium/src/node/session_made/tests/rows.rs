//! The tests of the rows a node lists of the stubs it was told: a
//! session of a machine this node links through another's node, held
//! here as a stub, is listed where its stub says it asks its person
//! or shows them a look, as a session of the machine the stub names.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Value, json};

use crate::daemon;
use crate::node::tests::holding_skiff;
use crate::node::{Processes, Shared};
use crate::store::Store;
use crate::store::memory::Memory;

/// When heron's session began to ask its person.
const SINCE: &str = "2026-12-17T09:30:00.000Z";

/// When heron's session showed its person a look.
const LOOKED: &str = "2026-12-17T09:10:00.000Z";

/// What kestrel's node, which is nobody's worker and lends heron,
/// tells skiff of `session`, living on the machine `on` under
/// `address`: a stub, saying each word of `more` beside.
fn stub_on(on: &str, (session, address): (&str, &str), more: &Value) -> Value {
    let mut stub = json!({
        "session": session, "addresses": [address], "groups": [],
        "relayedFrom": on, "state": "idle", "title": "Sounding the bar",
        "fence": "none",
    });
    for (word, said) in more.as_object().into_iter().flatten() {
        stub[word] = said.clone();
    }
    stub
}

/// A stub of heron's `session`, as [`stub_on`] makes one.
fn stub(session: (&str, &str), more: &Value) -> Value {
    stub_on("heron", session, more)
}

/// What a stub says of a session that asks its person a question
/// since [`SINCE`], to be answered in their own words.
fn asking_in_words() -> Value {
    json!({"wants": {
        "id": format!("question@{SINCE}"), "kind": "question",
        "since": SINCE, "said": "Which tide?",
    }})
}

/// What a stub says of a session that asks its person a question
/// since [`SINCE`] and offers two answers to pick from.
fn asking() -> Value {
    let mut asking = asking_in_words();
    asking["wants"]["ask"] = json!({"choices": [{"value": "ebb"}, {"value": "flood"}]});
    asking
}

/// What a stub says of a session that shows its person a look and
/// asks nothing.
fn showing() -> Value {
    json!({"looks": [{
        "id": "L1", "title": "The chart", "kind": "file",
        "target": "/work/chart.md", "at": LOOKED,
    }]})
}

/// Skiff's node over `dir`, its sessions judged once of what
/// `store` holds.
fn skiff(dir: &Path, store: &Memory) -> Shared<Memory> {
    let processes = Processes::Folder("/nowhere/proc".into()).unattended();
    let mut skiff = holding_skiff(dir, store.clone(), None, processes);
    skiff.held = dir.join("held");
    skiff.read_sessions();
    skiff
}

/// The records of `kind` that `skiff` holds, each as it says it.
fn said(skiff: &Shared<Memory>, kind: &str) -> BTreeMap<String, Value> {
    daemon::Holds::records(skiff, kind)
        .expect("its records")
        .into_iter()
        .map(|(key, record)| (key, record.value().clone()))
        .collect()
}

// The Mac's node held 377 stubs of sessions on lent machines and
// listed none, so an ask raised there showed on no desk of the Mac.
#[tokio::test]
async fn a_stub_that_asks_is_listed_as_a_session_of_the_machine_it_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    store.start_elsewhere("h-1", "kestrel", stub(("h-1", "HERON1"), &asking()));
    store.start_elsewhere("h-2", "kestrel", stub(("h-2", "HERON2"), &json!({})));
    let skiff = skiff(dir.path(), &store);
    let sessions = said(&skiff, "session");
    let row = sessions
        .get("session:h-1")
        .expect("the stub that asks is listed");
    assert_eq!(
        (&row["machine"], &row["address"], &row["here"]),
        (&json!("heron"), &json!("HERON1"), &json!(false)),
        "as a session of the machine it names, never of the one that told it: {row}"
    );
    assert_eq!(
        (&row["wants"]["since"], &row["wants"]["said"]),
        (&json!(SINCE), &json!("Which tide?")),
        "saying what it asks, since when its session began to: {row}"
    );
    assert_eq!(
        (&row["state"], &row["standing"], &row["title"]),
        (
            &json!("idle"),
            &json!("running"),
            &json!("Sounding the bar")
        ),
        "and standing as its stub says it does: {row}"
    );
    assert_eq!(
        row["at"],
        json!(SINCE),
        "its time is when it began to ask, never when its stub came: {row}"
    );
    assert!(
        !sessions.contains_key("session:h-2"),
        "a stub that asks nothing and shows nothing is listed nowhere"
    );
    let judged = skiff.lock().state.sessions();
    assert!(
        judged.iter().all(|session| session.machine != "heron"),
        "and no stub is a session to what judges this machine's"
    );
}

#[tokio::test]
async fn a_stub_that_shows_a_look_is_listed_with_the_look_and_its_time() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    store.start_elsewhere("h-1", "kestrel", stub(("h-1", "HERON1"), &showing()));
    let skiff = skiff(dir.path(), &store);
    let sessions = said(&skiff, "session");
    let row = sessions
        .get("session:h-1")
        .expect("the stub that shows a look is listed");
    assert_eq!(
        row["presence"]["looks"],
        showing()["looks"],
        "with the look as its stub says it: {row}"
    );
    assert_eq!(
        (row.get("wants"), &row["at"]),
        (None, &json!(LOOKED)),
        "asking nothing, its time the look's own: {row}"
    );
}

#[tokio::test]
async fn a_stub_that_asks_stands_among_the_cells_as_needing_its_person() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    store.start_elsewhere("h-1", "kestrel", stub(("h-1", "HERON1"), &asking()));
    let skiff = skiff(dir.path(), &store);
    let cells = said(&skiff, "cell");
    let cell = cells.get("cell:HERON1").expect("the stub's cell is listed");
    assert_eq!(
        (&cell["standing"], &cell["asks"], &cell["asks_since"]),
        (&json!("needs-you"), &json!("Which tide?"), &json!(SINCE)),
        "as one that needs its person, saying what it asks and since when: {cell}"
    );
    assert_eq!(
        (&cell["machine"], &cell["id"]),
        (&json!("heron"), &json!("h-1")),
        "on the machine its stub names, by its session's id: {cell}"
    );
}

// A stub is no session to a judgement, so one that began to ask
// moved nothing a judgement tells of, and a desk drawn before it
// asked would have shown no ask until some session here moved.
#[tokio::test]
async fn a_stub_that_begins_to_ask_wakes_whoever_watches_the_sessions() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    store.start_elsewhere("h-1", "kestrel", stub(("h-1", "HERON1"), &json!({})));
    let skiff = skiff(dir.path(), &store);
    let told = daemon::Holds::told(&skiff, "session").expect("a watch of the sessions");
    let before = *told.borrow();
    store.start_elsewhere("h-1", "kestrel", stub(("h-1", "HERON1"), &asking()));
    skiff.read_sessions();
    assert!(
        *told.borrow() > before,
        "the watch is told that the sessions moved"
    );
}

#[tokio::test]
async fn a_stub_whose_ask_was_answered_is_listed_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    store.start_elsewhere("h-1", "kestrel", stub(("h-1", "HERON1"), &asking()));
    let skiff = skiff(dir.path(), &store);
    assert!(
        said(&skiff, "session").contains_key("session:h-1"),
        "listed while it asks"
    );
    let told = daemon::Holds::told(&skiff, "session").expect("a watch of the sessions");
    let before = *told.borrow();
    store.start_elsewhere("h-1", "kestrel", stub(("h-1", "HERON1"), &json!({})));
    skiff.read_sessions();
    assert!(
        !said(&skiff, "session").contains_key("session:h-1"),
        "its stub told again without the want takes the row away"
    );
    assert!(*told.borrow() > before, "and the watch is told it went");
}

#[tokio::test]
async fn a_stub_told_again_keeps_the_time_its_session_began_to_ask() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    store.start_elsewhere("h-1", "kestrel", stub(("h-1", "HERON1"), &asking()));
    let skiff = skiff(dir.path(), &store);
    let mut again = stub(("h-1", "HERON1"), &asking());
    again["title"] = json!("Sounding the channel");
    store.start_elsewhere("h-1", "kestrel", again);
    skiff.read_sessions();
    let sessions = said(&skiff, "session");
    let row = sessions.get("session:h-1").expect("listed still");
    assert_eq!(
        (&row["title"], &row["wants"]["since"], &row["at"]),
        (&json!("Sounding the channel"), &json!(SINCE), &json!(SINCE)),
        "it says what its stub says now, since when it asked first: {row}"
    );
}

// An answer picked here is passed on to the session through the
// node that told its stub, and one in the person's own words is
// not: what they type stays on the machine they type it on. So an
// ask that offers nothing to pick is one nothing here answers.
#[tokio::test]
async fn a_stub_that_asks_with_nothing_to_pick_is_listed_only_for_its_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let in_words = asking_in_words();
    let mut none = asking_in_words();
    none["wants"]["ask"] = json!({"choices": []});
    let mut shown = showing();
    shown["wants"] = in_words["wants"].clone();
    store.start_elsewhere("h-1", "kestrel", stub(("h-1", "HERON1"), &in_words));
    store.start_elsewhere("h-2", "kestrel", stub(("h-2", "HERON2"), &none));
    store.start_elsewhere("h-3", "kestrel", stub(("h-3", "HERON3"), &shown));
    store.start_elsewhere("h-4", "kestrel", stub(("h-4", "HERON4"), &asking()));
    let skiff = skiff(dir.path(), &store);
    let sessions = said(&skiff, "session");
    let listed: Vec<&str> = sessions.keys().map(String::as_str).collect();
    assert_eq!(
        listed,
        ["session:h-3", "session:h-4"],
        "one that shows a look or offers answers to pick, and no other"
    );
    let row = &sessions["session:h-3"];
    assert_eq!(
        (row.get("wants"), &row["at"], &row["standing"]),
        (None, &json!(LOOKED), &json!("running")),
        "listed for its look alone, asking nothing here: {row}"
    );
}

// A stub names a machine this node links through another's node. One
// that names this machine itself would be listed as a session here,
// held by nothing, and one a session of this machine wrote of itself
// was told by no link.
#[tokio::test]
async fn only_a_stub_a_link_told_of_another_machine_is_listed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    store.start_elsewhere("h-1", "kestrel", stub(("h-1", "HERON1"), &asking()));
    let own = stub_on("skiff", ("s-9", "SKIFF9"), &asking());
    store.start_elsewhere("s-9", "kestrel", own);
    store.start_here("s-1", stub(("s-1", "SKIFF1"), &asking()), true);
    let skiff = skiff(dir.path(), &store);
    let sessions = said(&skiff, "session");
    let listed: Vec<&str> = sessions.keys().map(String::as_str).collect();
    assert_eq!(
        listed,
        ["session:h-1"],
        "the one a link told of another machine, and no other"
    );
}

/// The hold heron's holder keeps its session by.
const HOLD: &str = "5e551011";

/// A stub of heron's `session` that asks its person a question and
/// says `joins` as what joins it.
fn joined(session: (&str, &str), joins: &Value) -> Value {
    let mut more = asking();
    more["joins"] = joins.clone();
    stub(session, &more)
}

/// The words `row` says open its session, or none.
fn opening(row: &Value) -> Vec<&str> {
    let words = row["attach"].as_array().into_iter().flatten();
    words.filter_map(Value::as_str).collect()
}

// A row on the Mac's desks said a session on a lent machine needed
// its person, and nothing there opened it: no link of the Mac's
// reaches a machine home's node lends, so its node said no words.
#[tokio::test]
async fn a_stub_that_says_its_hold_is_opened_through_the_node_that_told_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let told = joined(("h-1", "HERON1"), &json!({"held": HOLD}));
    store.start_elsewhere("h-1", "kestrel", told);
    let skiff = skiff(dir.path(), &store);
    let row = said(&skiff, "session")["session:h-1"].clone();
    assert_eq!(
        (&row["held"], &row["attach"]),
        (&json!(HOLD), &Value::Null),
        "held as its stub says, and opened by nothing while no link reaches kestrel: {row}"
    );
    // Kestrel's link here runs a command there as it is said.
    let _kestrel = skiff.asks.taking_a_run("kestrel");
    let row = said(&skiff, "session")["session:h-1"].clone();
    let realm = skiff.realm.as_str();
    let join = [
        "mycelium", "--realm", realm, "attach", "--on", "heron", HOLD,
    ];
    let asked = join.into_iter().chain(["--through-here"]);
    let words: Vec<&str> = join.into_iter().chain(["--"]).chain(asked).collect();
    assert_eq!(
        opening(&row),
        words,
        "a join here of heron's hold, again each time its way drops, that asks kestrel \
         to join it by the words its own node says reach heron: {row}"
    );
}

// What joins a session is its machine's word, and two words of the
// command run here and on the node that told it.
#[tokio::test]
async fn a_stub_that_says_no_hold_alone_is_listed_with_no_words_to_open_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let wrong = [
        json!(HOLD),
        json!({}),
        json!({"held": 7}),
        json!({"held": "--help"}),
        json!({"held": "self"}),
        json!({"held": HOLD, "host": "work-attended"}),
    ];
    for (at, joins) in wrong.iter().enumerate() {
        let id = format!("h-{at}");
        let told = joined((&id, &format!("HERON{at}")), joins);
        store.start_elsewhere(&id, "kestrel", told);
    }
    let named = stub_on("-heron", ("h-9", "HERON9"), &asking());
    let named = json!({"joins": {"held": HOLD}, "wants": named["wants"], "relayedFrom": "-heron",
        "session": "h-9", "addresses": ["HERON9"], "groups": []});
    store.start_elsewhere("h-9", "kestrel", named);
    let skiff = skiff(dir.path(), &store);
    let _kestrel = skiff.asks.taking_a_run("kestrel");
    let sessions = said(&skiff, "session");
    for (at, joins) in wrong.iter().enumerate() {
        let row = &sessions[&format!("session:h-{at}")];
        assert_eq!(
            (&row["wants"]["since"], &row["held"], &row["attach"]),
            (&json!(SINCE), &Value::Null, &Value::Null),
            "one that says {joins} joins it asks as it did, held as nothing: {row}"
        );
    }
    let row = &sessions["session:h-9"];
    assert_eq!(
        (&row["machine"], &row["held"], &row["attach"]),
        (&json!("-heron"), &json!(HOLD), &Value::Null),
        "and one on what is shaped as no machine's name is opened by no words: {row}"
    );
}

// A hold's id is its own machine's: one a stub says may be an id a
// holder here gave too.
#[tokio::test]
async fn a_stub_whose_hold_is_held_here_too_opens_the_session_its_stub_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let told = joined(("h-1", "HERON1"), &json!({"held": HOLD}));
    store.start_elsewhere("h-1", "kestrel", told);
    let skiff = skiff(dir.path(), &store);
    std::fs::create_dir_all(&skiff.held).expect("the folder of skiff's holds");
    std::fs::write(crate::hold::socket(&skiff.held, HOLD), "").expect("a hold of skiff's own");
    let _kestrel = skiff.asks.taking_a_run("kestrel");
    let row = said(&skiff, "session")["session:h-1"].clone();
    let words = opening(&row);
    assert_eq!(
        (&row["here"], words.get(3..7)),
        (&json!(false), Some(&["attach", "--on", "heron", HOLD][..])),
        "its words name heron beside the hold, so they join none of skiff's: {row}"
    );
    assert_eq!(
        words.last(),
        Some(&"--through-here"),
        "and ask kestrel for that hold on heron: {row}"
    );
}

// The id a stub says joins its session is the one its teller's link
// wrote of the hold: the word the teller's own node joins it by.
#[tokio::test]
async fn the_hold_kestrels_link_wrote_of_herons_session_is_the_word_kestrel_is_asked_by() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // Heron's session as kestrel keeps it: its link wrote the hold.
    let kestrels = Memory::default();
    let mut kept = json!({
        "session": "h-1", "addresses": ["HERON1"], "groups": [],
        "state": "idle", "title": "Sounding the bar", "fence": "none",
        crate::mesh::HELD_AS: HOLD,
    });
    kept["wants"] = asking()["wants"].clone();
    kestrels.start_elsewhere("h-1", "heron", kept);
    let lanes = kestrels.reading();
    let lent = |machine: &str| machine == "heron";
    let told = crate::link::stubs::told(&lanes.presences, "skiff", false, lent, |_| false);
    let stub = Value::clone(&told.stubs["h-1"]);
    // And as skiff hears it of kestrel.
    let store = Memory::default();
    store.start_elsewhere("h-1", "kestrel", stub.clone());
    let skiff = skiff(dir.path(), &store);
    let _kestrel = skiff.asks.taking_a_run("kestrel");
    let row = said(&skiff, "session")["session:h-1"].clone();
    let words = opening(&row);
    let asked = words
        .iter()
        .position(|word| *word == "--")
        .map_or(&[][..], |at| &words[at..]);
    assert_eq!(
        (&row["held"], asked.get(4..8)),
        (&json!(HOLD), Some(&["attach", "--on", "heron", HOLD][..])),
        "kestrel is asked to join heron's session by the hold its own link wrote: \
         {stub} listed as {row}"
    );
}
