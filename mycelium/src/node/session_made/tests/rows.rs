//! The tests of the rows a node lists of the stubs it was told: a
//! session of a machine this node links through another's node, held
//! here as a stub, is listed where its stub says it asks its person
//! or shows them a look, as a session of the machine the stub names.
//! A row that was listed stays listed, wanting nothing, while its
//! stub is told, and each row says whether a pick made here can
//! cross to its session.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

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

// The person answered a cloud session's ask in its own window, its
// stub was told again without the want, and its row left the list.
// A desk that keeps each ask it read can't tell a session that asks
// no more from one told of no more, so it kept the answered ask as
// one nobody heard. A row that was listed stays, wanting nothing,
// at the time it last said, and the watch is told it moved.
#[tokio::test]
async fn a_stub_whose_ask_was_answered_stays_listed_wanting_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    store.start_elsewhere("h-1", "kestrel", stub(("h-1", "HERON1"), &asking()));
    store.start_elsewhere("h-2", "kestrel", stub(("h-2", "HERON2"), &json!({})));
    let skiff = skiff(dir.path(), &store);
    assert!(
        said(&skiff, "session").contains_key("session:h-1"),
        "listed while it asks"
    );
    let told = daemon::Holds::told(&skiff, "session").expect("a watch of the sessions");
    let before = *told.borrow();
    let mut answered = stub(("h-1", "HERON1"), &json!({}));
    answered["state"] = json!("busy");
    store.start_elsewhere("h-1", "kestrel", answered);
    skiff.read_sessions();
    let sessions = said(&skiff, "session");
    let row = sessions
        .get("session:h-1")
        .expect("its stub told again without the want leaves the row listed");
    assert_eq!(
        (row.get("wants"), &row["at"], &row["machine"]),
        (None, &json!(SINCE), &json!("heron")),
        "wanting nothing, at the time its row last said: {row}"
    );
    assert_eq!(
        (&row["state"], &row["standing"]),
        (&json!("busy"), &json!("running")),
        "and standing as its stub says now: {row}"
    );
    assert!(*told.borrow() > before, "and the watch is told it moved");
    assert!(
        !sessions.contains_key("session:h-2"),
        "a stub no row was listed of is listed nowhere still"
    );
    let before = *told.borrow();
    skiff.read_sessions();
    assert_eq!(
        *told.borrow(),
        before,
        "a row that stays as it stood wakes no watch"
    );
}

// A row stays only while its stub is told: once the node that told
// it tells of its session no more, the row leaves and the watch is
// told, so a desk reads that its machine tells of it no more. And
// a stub that asks again is listed by the time it began to.
#[tokio::test]
async fn a_row_that_stayed_leaves_once_its_stub_is_told_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    store.start_elsewhere("h-1", "kestrel", stub(("h-1", "HERON1"), &asking()));
    store.start_elsewhere("h-3", "kestrel", stub(("h-3", "HERON3"), &showing()));
    let skiff = skiff(dir.path(), &store);
    store.start_elsewhere("h-1", "kestrel", stub(("h-1", "HERON1"), &json!({})));
    store.start_elsewhere("h-3", "kestrel", stub(("h-3", "HERON3"), &json!({})));
    skiff.read_sessions();
    let stayed = said(&skiff, "session");
    assert_eq!(
        (&stayed["session:h-1"]["at"], &stayed["session:h-3"]["at"]),
        (&json!(SINCE), &json!(LOOKED)),
        "each stays at the time its row last said"
    );
    let told = daemon::Holds::told(&skiff, "session").expect("a watch of the sessions");
    let before = *told.borrow();
    store
        .remove_presence("h-1", "kestrel")
        .expect("its stub is told no more");
    let again = "2026-12-17T11:45:00.000Z";
    let mut asks_again = asking();
    asks_again["wants"]["since"] = json!(again);
    store.start_elsewhere("h-3", "kestrel", stub(("h-3", "HERON3"), &asks_again));
    skiff.read_sessions();
    let sessions = said(&skiff, "session");
    assert!(
        !sessions.contains_key("session:h-1"),
        "a row whose stub is told no more leaves the list"
    );
    assert!(*told.borrow() > before, "and the watch is told it went");
    let row = &sessions["session:h-3"];
    assert_eq!(
        (&row["wants"]["since"], &row["at"]),
        (&json!(again), &json!(again)),
        "one that asks again is listed by when it began to: {row}"
    );
    store.start_elsewhere("h-1", "kestrel", stub(("h-1", "HERON1"), &json!({})));
    skiff.read_sessions();
    assert!(
        !said(&skiff, "session").contains_key("session:h-1"),
        "and one told again that asks nothing is listed by nothing kept of it"
    );
}

/// What a machine declares that names a program as proving its
/// surfaces, written under `dir`: the file's path.
fn declaring_a_prover(dir: &Path) -> std::path::PathBuf {
    let declared = json!({
        "reach": [], "outlives": [], "costs_money": false, "taints": [],
        "proves_surfaces": {"unit": "background.slice/agents.service",
                            "program": "/bin/agents"},
    });
    let file = dir.join("declared.json");
    std::fs::write(&file, declared.to_string()).expect("what it declares is written");
    file
}

// The node that passes a pick on takes it only by a surface the
// node of the machine it was made on proved. A desk that offered
// the choices where that node proves none, as on a Mac, would have
// each pick refused, and a desk can't tell which machine it is on.
// So each row says whether a pick made here can cross: only where
// the machine declares a program as proving its surfaces and its
// kernel names the unit a process runs in. No session judged says
// the word.
#[tokio::test]
async fn a_stubs_row_says_whether_a_pick_made_here_can_cross() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    store.start_elsewhere("h-1", "kestrel", stub(("h-1", "HERON1"), &asking()));
    let own = json!({"session": "s-1", "addresses": ["SKIFF1"], "groups": [],
                     "busy": false, "state": "listening",
                     "at": jiff::Timestamp::now().to_string()});
    store.start_here("s-1", own, true);
    let mut skiff = skiff(dir.path(), &store);
    let crosses = |skiff: &Shared<Memory>| {
        let sessions = said(skiff, "session");
        assert_eq!(
            sessions["session:s-1"].get("picks_cross"),
            None,
            "a session judged says nothing of a pick crossing"
        );
        sessions["session:h-1"]["picks_cross"].clone()
    };
    assert_eq!(
        crosses(&skiff),
        json!(false),
        "no pick crosses from a machine that declares nothing as proving its surfaces"
    );
    skiff.declared = declaring_a_prover(dir.path());
    assert_eq!(
        crosses(&skiff),
        json!(true),
        "a pick crosses from a machine whose node can prove a surface"
    );
    skiff.processes = Arc::new(Processes::Listed(dir.path().join("nowhere")));
    assert_eq!(
        crosses(&skiff),
        json!(false),
        "and none from one whose kernel names no unit of a process, as a Mac's"
    );
}

// A Mac's kernel names no unit of a process, yet it tells which
// process launchd itself started, and its node proves a surface by
// that. So a pick made on a Mac that declares a prover crosses as
// one made on a Linux machine does: a row that said it couldn't
// would keep the choices off every desk there for good.
#[tokio::test]
async fn a_stubs_row_on_a_mac_whose_kernel_tells_of_launchds_jobs_says_a_pick_crosses() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    store.start_elsewhere("h-1", "kestrel", stub(("h-1", "HERON1"), &asking()));
    let mut skiff = skiff(dir.path(), &store);
    skiff.declared = declaring_a_prover(dir.path());
    let mac = dir.path().join("mac");
    std::fs::create_dir_all(mac.join("kernel")).expect("what a Mac's kernel tells is laid");
    skiff.processes = Arc::new(Processes::Listed(mac));
    assert_eq!(
        said(&skiff, "session")["session:h-1"]["picks_cross"],
        json!(true),
        "a pick crosses from a Mac whose node can prove a surface by launchd's own start"
    );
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

// A Mac that dials home over SSH is let in there by a pinned key,
// which reads an attach in plain words and no `--through-here`: a
// row on the Mac of a session on a machine home lends said words
// home refused, so nothing opened it.
#[test]
fn a_stub_told_over_ssh_is_opened_in_the_words_a_link_key_reads() {
    const SSH: &[&str] = &["/run/current-system/sw/bin/ssh", "-t", "--"];
    const PROGRAM: &[&str] = &["lends", "run"];
    let join = [
        "mycelium", "--realm", "work", "attach", "--on", "heron", HOLD,
    ];
    let over = |way: &'static [&'static str]| {
        move |teller: &str, asks: &[String]| {
            let there = way.iter().copied().chain([teller]).map(str::to_owned);
            let there = there.chain(asks.iter().cloned()).collect();
            crate::rejoin::served(teller, asks, there)
        }
    };
    let opened = |way: &'static [&'static str]| {
        let there = over(way);
        super::super::opened::words("work", ("heron", HOLD), ("kestrel", &there))
            .expect("words that open heron's hold through kestrel")
    };
    let said = |way: &[&str], ends: &[&str]| -> Vec<String> {
        let here = join.iter().chain(&["--"]).chain(way).chain(&["kestrel"]);
        let all = here.chain(&join).chain(ends);
        all.map(|word| (*word).to_owned()).collect()
    };
    assert_eq!(
        opened(SSH),
        said(SSH, &[]),
        "over SSH kestrel is asked as its pinned key reads an attach on another machine"
    );
    assert_eq!(
        opened(PROGRAM),
        said(PROGRAM, &["--through-here"]),
        "and through a provider's program, as a plain command there"
    );
}
