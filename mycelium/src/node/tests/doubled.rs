//! The tests of a quest that more than one living session works on at
//! once: the node flags the double on each of their cells and their
//! forages, never refusing either, and serves the quest's purpose on
//! one forage alone, the others saying whose they borrow. A lead's word
//! of 9 December 2026, on the person's that every cell has a purpose of
//! its own.

use super::*;

/// The quest each session here works on.
const QUEST: &str = "QEST-20261209-OARSMN";

/// What its README's Summary says first.
const PURPOSE: &str = "Oars row the harbour.";

/// Skiff holding `here`, each a session id, its address, more of its
/// presence and whether it lives, and `kestrel`'s living sessions as a
/// link carried them, each working on [`QUEST`], whose README is
/// written under `dir` and read onto the node's shelf.
fn skiff_rowing(
    dir: &Path,
    here: &[(&str, &str, Value, bool)],
    kestrel: &[(&str, &str)],
) -> (Shared<Memory>, Memory) {
    let store = Memory::default();
    let at = jiff::Timestamp::now().to_string();
    for (session, address, more, lives) in here {
        let mut said = json!({"session": session, "addresses": [address], "groups": [],
               "busy": true, "state": "working", "quest": QUEST, "at": at});
        for (field, value) in more.as_object().into_iter().flatten() {
            said[field] = value.clone();
        }
        store.start_here(session, said, *lives);
    }
    for (session, address) in kestrel {
        let said = json!({"session": session, "addresses": [address], "groups": [],
               "busy": true, "state": "working", "quest": QUEST, "at": at});
        store.start_elsewhere(session, "kestrel", said);
    }
    let quests = dir.join("quests");
    let folder = quests.join(QUEST);
    fs::create_dir_all(folder.join("plans")).expect("its folders");
    fs::write(
        folder.join("README.md"),
        format!(
            "---\nid: {QUEST}\nstatus: active\n---\n# Row\n\n## Summary\n\n{PURPOSE} Then back.\n"
        ),
    )
    .expect("its README");
    let processes = Processes::Folder("/nowhere/proc".into());
    let shared = holding_skiff(dir, store.clone(), None, processes);
    assert!(
        shared
            .forages
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .read(&quests, QUEST),
        "the quest is read onto the shelf"
    );
    shared.read_sessions();
    (shared, store)
}

/// The records of `kind` the node at `shared` holds, each as it says it.
fn said(shared: &Shared<Memory>, kind: &str) -> BTreeMap<String, Value> {
    daemon::Holds::records(shared, kind)
        .expect("its records")
        .into_iter()
        .map(|(key, record)| (key, record.value().clone()))
        .collect()
}

// Two living sessions of one quest: each says the other's id, and the
// one that declares a subject, the holder the hubs judge, is served
// the purpose; the other borrows it, though its id is the least.
#[tokio::test]
async fn two_living_sessions_of_one_quest_each_say_the_other_and_the_holder_keeps_the_purpose() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let here = [
        ("s-oar1", "OAR001", json!({}), true),
        (
            "s-oar2",
            "OAR002",
            json!({"subjects": ["harbour:tides"]}),
            true,
        ),
    ];
    let (shared, _store) = skiff_rowing(dir.path(), &here, &[]);
    let forages = said(&shared, forage::KIND);
    let (holder, borrower) = (&forages["forage:OAR002"], &forages["forage:OAR001"]);
    assert_eq!(
        (
            &holder["purpose"],
            holder.get("borrows"),
            &holder["doubles"]
        ),
        (&json!(PURPOSE), None, &json!(["s-oar1"])),
        "the holder keeps the purpose and says its double: {holder}"
    );
    assert_eq!(
        (
            borrower.get("purpose"),
            &borrower["borrows"],
            &borrower["doubles"]
        ),
        (None, &json!("OAR002"), &json!(["s-oar2"])),
        "the other borrows the holder's and says its double: {borrower}"
    );
    let cells = said(&shared, cell::KIND);
    assert_eq!(
        (
            &cells["cell:OAR001"]["doubles"],
            &cells["cell:OAR002"]["doubles"]
        ),
        (&json!(["s-oar2"]), &json!(["s-oar1"])),
        "each cell says its double too"
    );
}

// Where none declares a subject, the holder is the least by its machine
// and then its id, as the hubs keep one of a name.
#[tokio::test]
async fn where_none_holds_a_subject_the_least_by_machine_and_id_keeps_the_purpose() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let here = [
        ("s-oar2", "OAR002", json!({}), true),
        ("s-oar1", "OAR001", json!({}), true),
    ];
    let (shared, _store) = skiff_rowing(dir.path(), &here, &[]);
    let forages = said(&shared, forage::KIND);
    assert_eq!(
        (
            &forages["forage:OAR001"]["purpose"],
            &forages["forage:OAR002"]["borrows"],
        ),
        (&json!(PURPOSE), &json!("OAR001")),
        "the least id keeps it: {forages:?}"
    );
}

// A session that ended, or parked, is no double, nor the holder though
// it declares a subject and has the least id: of the two left living,
// each says the other alone, and the one that declares keeps the
// purpose.
#[tokio::test]
async fn a_session_ended_or_parked_makes_no_double() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let here = [
        ("s-oar1", "OAR001", json!({}), false),
        (
            "s-oar2",
            "OAR002",
            json!({"subjects": ["harbour:tides"]}),
            false,
        ),
        ("s-oar3", "OAR003", json!({"state": "parked"}), true),
        ("s-oar4", "OAR004", json!({}), true),
        (
            "s-oar5",
            "OAR005",
            json!({"subjects": ["harbour:oars"]}),
            true,
        ),
    ];
    let (shared, _store) = skiff_rowing(dir.path(), &here, &[]);
    let forages = said(&shared, forage::KIND);
    let living = &forages["forage:OAR004"];
    assert_eq!(
        (
            living.get("purpose"),
            &living["borrows"],
            &living["doubles"]
        ),
        (None, &json!("OAR005"), &json!(["s-oar5"])),
        "only the living are doubles, and only they hold: {living}"
    );
    let cells = said(&shared, cell::KIND);
    assert_eq!(
        &cells["cell:OAR004"]["doubles"],
        &json!(["s-oar5"]),
        "nor does its cell name one gone: {}",
        cells["cell:OAR004"]
    );
    let parked = &forages["forage:OAR003"];
    assert_eq!(
        (
            &parked["purpose"],
            parked.get("borrows"),
            parked.get("doubles")
        ),
        (&json!(PURPOSE), None, None),
        "one parked keeps its own purpose and names no double: {parked}"
    );
    // Where one gone is still served a forage or said as a cell, it
    // names no double there either.
    for gone in ["OAR001", "OAR002", "OAR003"] {
        if let Some(forage) = forages.get(&format!("forage:{gone}")) {
            assert!(
                forage.get("doubles").is_none() && forage.get("borrows").is_none(),
                "{gone} is no double: {forage}"
            );
        }
        if let Some(cell) = cells.get(&format!("cell:{gone}")) {
            assert!(
                cell.get("doubles").is_none(),
                "{gone}'s cell names no double: {cell}"
            );
        }
    }
}

// A double whose other half runs on another machine is said on both
// cells by the node that holds both, which is how home says every
// double of the realm; the forage here borrows from the cell there,
// the least by machine.
#[tokio::test]
async fn a_double_elsewhere_is_said_on_both_cells_and_borrowed_from_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let here = [("s-oar1", "OAR001", json!({}), true)];
    let (shared, _store) = skiff_rowing(dir.path(), &here, &[("s-oar2", "OAR002")]);
    let cells = said(&shared, cell::KIND);
    assert_eq!(
        (
            &cells["cell:OAR001"]["doubles"],
            &cells["cell:OAR002"]["doubles"]
        ),
        (&json!(["s-oar2"]), &json!(["s-oar1"])),
        "both cells say the double"
    );
    let forages = said(&shared, forage::KIND);
    let here = &forages["forage:OAR001"];
    assert_eq!(
        (here.get("purpose"), &here["borrows"], &here["doubles"]),
        (None, &json!("OAR002"), &json!(["s-oar2"])),
        "the forage here borrows kestrel's: {here}"
    );
}

// The flag moves as presence moves: once one of the two ends, the
// other says no double and is served the purpose again, with nothing
// asked of anyone.
#[tokio::test]
async fn a_double_goes_once_one_of_its_two_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let here = [
        ("s-oar1", "OAR001", json!({}), true),
        (
            "s-oar2",
            "OAR002",
            json!({"subjects": ["harbour:tides"]}),
            true,
        ),
    ];
    let (shared, store) = skiff_rowing(dir.path(), &here, &[]);
    assert_eq!(
        said(&shared, forage::KIND)["forage:OAR001"]["borrows"],
        json!("OAR002"),
        "it borrows while both live"
    );
    let ended = json!({"session": "s-oar2", "addresses": ["OAR002"], "groups": [],
           "busy": false, "state": "working", "quest": QUEST,
           "at": jiff::Timestamp::now().to_string()});
    store.start_here("s-oar2", ended, false);
    shared.read_sessions();
    let forage = &said(&shared, forage::KIND)["forage:OAR001"];
    assert_eq!(
        (
            &forage["purpose"],
            forage.get("borrows"),
            forage.get("doubles")
        ),
        (&json!(PURPOSE), None, None),
        "the one left keeps its own: {forage}"
    );
    assert_eq!(
        said(&shared, cell::KIND)["cell:OAR001"].get("doubles"),
        None,
        "and its cell says no double"
    );
}

// A security read of 10 December 2026: a quest is a presence's own
// word, so a session that only says another's quest, and declares a
// subject or sorts first, was named the holder, and the cell this
// node's book started lost its purpose to it. The one the book names a
// starter for holds it; the order above holds only among those the
// book doesn't tell apart.
#[tokio::test]
async fn of_a_double_the_one_this_nodes_book_started_keeps_the_purpose() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let here = [(
        "s-oar1",
        "OAR001",
        json!({"subjects": ["harbour:tides"]}),
        true,
    )];
    let (shared, store) = skiff_rowing(dir.path(), &here, &[]);
    far_rowing(
        &store,
        ("s-oar2", "OAR002"),
        ("kestrel", "5e552022"),
        &json!({}),
    );
    booked(&shared, &json!({"Agent": "fence"}), ("kestrel", "5e552022"));
    shared.read_sessions();
    assert_eq!(
        oar1_says(&shared),
        (None, Some(json!("OAR002")), json!(["s-oar2"])),
        "the one that only says the quest borrows the booked one's"
    );
}

// A test lead's row of 10 December 2026: the one the book started may
// be held here, on skiff itself, where the hold's record says which
// session is its own. Skiff's OAR001 declares nothing and kestrel's
// says a subject, so by the order before the book kestrel's would
// hold; the book started skiff's hold, so OAR001 keeps the purpose.
// Kestrel's says the same hold's id, from its own machine, and the
// book names nothing of that.
#[tokio::test]
async fn of_a_double_the_one_this_nodes_book_started_here_keeps_the_purpose() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    said_held::holds(dir.path(), "w1", 7001, &["pi"]);
    let here = [("s-oar1", "OAR001", json!({"owner": {"pid": 7001}}), true)];
    let (mut shared, store) = skiff_rowing(dir.path(), &here, &[]);
    shared.held = dir.path().join("held");
    far_rowing(
        &store,
        ("s-oar2", "OAR002"),
        ("kestrel", "w1"),
        &json!({"subjects": ["harbour:oars"]}),
    );
    shared.read_sessions();
    assert_eq!(
        oar1_says(&shared),
        (None, Some(json!("OAR002")), json!(["s-oar2"])),
        "with nothing booked, kestrel's declarer holds"
    );
    booked(&shared, &json!({"Agent": "fence"}), ("skiff", "w1"));
    shared.read_sessions();
    assert_eq!(
        oar1_says(&shared),
        (Some(json!(PURPOSE)), None, json!(["s-oar2"])),
        "skiff's hold is the one the book started"
    );
}

/// `store` told of `session` at `address`, living on `machine` and
/// working on [`QUEST`], held there as `held`, with `more` of its
/// presence, as a link carries one.
fn far_rowing(store: &Memory, (session, address): (&str, &str), at: (&str, &str), more: &Value) {
    let (machine, held) = at;
    let mut said = json!({"session": session, "addresses": [address], "groups": [],
           "busy": true, "state": "working", "quest": QUEST, "heldAs": held,
           "at": jiff::Timestamp::now().to_string()});
    for (field, value) in more.as_object().into_iter().flatten() {
        said[field] = value.clone();
    }
    store.start_elsewhere(session, machine, said);
}

/// The book at `shared` keeping a start asked `by`, an agent's
/// counted toward KESTRL where it is one, landed as `held` on
/// `machine`.
fn booked(shared: &Shared<Memory>, by: &Value, (machine, held): (&str, &str)) {
    let at = jiff::Timestamp::now().as_millisecond();
    let line = json!({"at": at, "by": by, "started_by": "KESTRL"});
    let asked: starts::Kept = serde_json::from_value(line).expect("a start");
    let admitted = shared.starts.admit(asked).expect("it may start");
    shared
        .starts
        .keep(admitted, Ok((machine.to_owned(), held.to_owned())), 0);
}

/// What OAR001's forage says of the purpose: its own, whose it
/// borrows, and its doubles.
fn oar1_says(shared: &Shared<Memory>) -> (Option<Value>, Option<Value>, Value) {
    let forage = said(shared, forage::KIND)["forage:OAR001"].clone();
    (
        forage.get("purpose").cloned(),
        forage.get("borrows").cloned(),
        forage["doubles"].clone(),
    )
}

/// Skiff holding OAR001, which declares a subject and so would hold
/// by the order before the book.
fn skiff_declaring(dir: &Path) -> (Shared<Memory>, Memory) {
    let here = [(
        "s-oar1",
        "OAR001",
        json!({"subjects": ["harbour:tides"]}),
        true,
    )];
    skiff_rowing(dir, &here, &[])
}

// A test lead's row of 10 December 2026: the book's start is matched
// by its machine and its hold, so a session that says that hold's id
// from another machine is not the one it started, and holds nothing
// by it.
#[tokio::test]
async fn a_booked_holds_id_said_from_another_machine_books_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store) = skiff_declaring(dir.path());
    far_rowing(
        &store,
        ("s-oar2", "OAR002"),
        ("kestrel", "5e552022"),
        &json!({}),
    );
    booked(&shared, &json!({"Agent": "fence"}), ("wren", "5e552022"));
    shared.read_sessions();
    assert_eq!(
        oar1_says(&shared),
        (Some(json!(PURPOSE)), None, json!(["s-oar2"])),
        "wren's hold is not kestrel's, so the one declaring holds"
    );
}

// The same row: where the book started both of a double, it doesn't
// tell them apart, and the order before it does: the one that
// declares a subject, though the other's id is the less.
#[tokio::test]
async fn of_two_both_booked_the_order_before_the_book_holds() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store) = skiff_declaring(dir.path());
    far_rowing(
        &store,
        ("s-oar2", "OAR002"),
        ("kestrel", "5e552022"),
        &json!({}),
    );
    let subjects = json!({"subjects": ["harbour:oars"]});
    far_rowing(
        &store,
        ("s-oar3", "OAR003"),
        ("kestrel", "5e553033"),
        &subjects,
    );
    let agent = json!({"Agent": "fence"});
    booked(&shared, &agent, ("kestrel", "5e552022"));
    booked(&shared, &agent, ("kestrel", "5e553033"));
    shared.read_sessions();
    assert_eq!(
        oar1_says(&shared),
        (None, Some(json!("OAR003")), json!(["s-oar2", "s-oar3"])),
        "of the two booked, the one declaring holds"
    );
}

// The same row: where two sessions say the booked hold's id, one from
// the machine the book landed it on and one from another, the first
// is the one it started, and holds; the second holds nothing by it.
#[tokio::test]
async fn of_two_saying_a_booked_holds_id_the_one_on_its_machine_holds() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store) = skiff_declaring(dir.path());
    far_rowing(
        &store,
        ("s-oar2", "OAR002"),
        ("kestrel", "5e552022"),
        &json!({}),
    );
    far_rowing(
        &store,
        ("s-oar3", "OAR003"),
        ("wren", "5e552022"),
        &json!({}),
    );
    booked(&shared, &json!({"Agent": "fence"}), ("wren", "5e552022"));
    shared.read_sessions();
    assert_eq!(
        oar1_says(&shared),
        (None, Some(json!("OAR003")), json!(["s-oar2", "s-oar3"])),
        "wren's session is the one the book started, kestrel's is not"
    );
}

// The same row: where the booked hold's id is said only from machines
// the book didn't land it on, neither is the one it started, and the
// order before the book holds: of the two declaring a subject, the
// least by machine. Tern's sayer declares none, so a book that counted
// for it would hand it the purpose; kestrel's declares one and sorts
// before skiff, so the order, not OAR001, picks it.
#[tokio::test]
async fn of_two_saying_a_booked_holds_id_from_other_machines_the_order_holds() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store) = skiff_declaring(dir.path());
    far_rowing(
        &store,
        ("s-oar2", "OAR002"),
        ("tern", "5e552022"),
        &json!({}),
    );
    far_rowing(
        &store,
        ("s-oar3", "OAR003"),
        ("kestrel", "5e552022"),
        &json!({"subjects": ["harbour:oars"]}),
    );
    booked(&shared, &json!({"Agent": "fence"}), ("wren", "5e552022"));
    shared.read_sessions();
    assert_eq!(
        oar1_says(&shared),
        (None, Some(json!("OAR003")), json!(["s-oar2", "s-oar3"])),
        "neither tern's nor kestrel's is wren's, so the order picks kestrel's"
    );
}

// Its twin, a test lead's row of 10 December 2026: the sayer that
// declares is on tern, after skiff, and the one that declares none is
// on kestrel. Neither is the one the book started, so skiff's OAR001
// keeps the purpose. A book that counted for tern's would hand it to
// OAR003, and one that counted for kestrel's to OAR002.
#[tokio::test]
async fn of_two_saying_a_booked_holds_id_from_other_machines_this_one_keeps_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store) = skiff_declaring(dir.path());
    far_rowing(
        &store,
        ("s-oar2", "OAR002"),
        ("kestrel", "5e552022"),
        &json!({}),
    );
    far_rowing(
        &store,
        ("s-oar3", "OAR003"),
        ("tern", "5e552022"),
        &json!({"subjects": ["harbour:oars"]}),
    );
    booked(&shared, &json!({"Agent": "fence"}), ("wren", "5e552022"));
    shared.read_sessions();
    assert_eq!(
        oar1_says(&shared),
        (Some(json!(PURPOSE)), None, json!(["s-oar2", "s-oar3"])),
        "neither kestrel's nor tern's is wren's, so skiff's declarer keeps it"
    );
}

// The same row: a start the book keeps as the person's names no
// starter, so it books nothing, and the order before the book holds.
// The point is that it is counted toward KESTRL all the same
// ([`booked`] says so of every start): a start by the person is
// matched to no starter whoever it is counted toward.
#[tokio::test]
async fn a_start_the_book_keeps_as_the_persons_books_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store) = skiff_declaring(dir.path());
    far_rowing(
        &store,
        ("s-oar2", "OAR002"),
        ("kestrel", "5e552022"),
        &json!({}),
    );
    booked(&shared, &json!("Person"), ("kestrel", "5e552022"));
    shared.read_sessions();
    assert_eq!(
        oar1_says(&shared),
        (Some(json!(PURPOSE)), None, json!(["s-oar2"])),
        "the person's start names no starter"
    );
}

// A test lead's row of 10 December 2026: a session here is held as a
// hold only where the hold's record says its program is the process
// the session says owns it. Here the hold w1's program is another
// process, so skiff's OAR001 is held as no hold, and the book's start
// of skiff's w1 names no session of the quest: kestrel's declarer
// holds by the order before the book. Alone, this would pass on a
// node that reads no hold's record at all; it is
// [`of_a_double_the_one_this_nodes_book_started_here_keeps_the_purpose`]
// that fails such a node, so the two stand or go together.
#[tokio::test]
async fn a_booked_hold_whose_program_is_another_process_books_nothing_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    said_held::holds(dir.path(), "w1", 7002, &["pi"]);
    let here = [("s-oar1", "OAR001", json!({"owner": {"pid": 7001}}), true)];
    let (mut shared, store) = skiff_rowing(dir.path(), &here, &[]);
    shared.held = dir.path().join("held");
    far_rowing(
        &store,
        ("s-oar2", "OAR002"),
        ("kestrel", "w1"),
        &json!({"subjects": ["harbour:oars"]}),
    );
    booked(&shared, &json!({"Agent": "fence"}), ("skiff", "w1"));
    shared.read_sessions();
    assert_eq!(
        oar1_says(&shared),
        (None, Some(json!("OAR002")), json!(["s-oar2"])),
        "w1's program is not OAR001's process, so the book started neither"
    );
}
