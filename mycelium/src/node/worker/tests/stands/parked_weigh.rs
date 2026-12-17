//! What hangs on a session judged not presenting where the sessions
//! it started or leads are parked: each parked one whose hypha
//! stands open weighs in its record as a living one does and is
//! told nothing, a judgement they alone raise is said in the log,
//! and the weight goes once nothing hangs on the session any more.

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::super::presence;
use super::not_presenting::{passes, stuck, told};
use super::unsaid::hangs_up;
use super::{records, says};
use crate::node::worker::Holdings;
use crate::node::worker::stands::kept_for;
use crate::node::{Shared, hyphae};
use crate::store::memory::Memory;

/// What the log says of a judgement only parked sessions raise.
const ALONE: &str = "weighs by parked sessions alone";

/// What the log says as such a judgement's weight goes.
const GONE: &str = "hangs on it any more";

/// What a parked session answering to `address` last said of
/// itself: that it parked, now, on a quest of that address's own
/// whose hypha it read as active, and `more` beside, a word said
/// as null left out.
fn parked(address: &str, more: &Value) -> (String, Value) {
    let session = format!("9a12{}", address.to_ascii_lowercase());
    let quest = format!("QEST-20261216-{address}");
    let mut said = presence(&session, address);
    said["state"] = json!("parked");
    said["at"] = json!(jiff::Timestamp::now().to_string());
    said["questInfo"] = json!({"id": quest, "title": "Row the Skiff Home",
                               "short": address, "status": "active"});
    said["quest"] = json!(quest);
    let words = said.as_object_mut().expect("a presence");
    for (key, value) in more.as_object().expect("its words") {
        if value.is_null() {
            words.remove(key);
        } else {
            words.insert(key.clone(), value.clone());
        }
    }
    (session, said)
}

/// Has a session parked on tern answer to `address`, saying `more`
/// of itself beside ([`parked`]).
fn parks_far(shared: &Shared<Memory>, address: &str, more: &Value) {
    let (session, said) = parked(address, more);
    shared.store.start_elsewhere(&session, "tern", said);
}

/// Has a session parked here answer to `address`, in the hold
/// b0b0d1ce, which is parked and wakes it: its node keeps its
/// presence by the mark beside that hold, and wrote that presence
/// itself, as the process it is.
fn parks_here(shared: &Shared<Memory>, address: &str) {
    let wake = crate::hold::wake(&shared.held, "b0b0d1ce");
    let wake = wake.to_str().expect("a path in words");
    let kept = json!({"wake": wake, "owner": {"pid": std::process::id()}});
    let (session, said) = parked(address, &kept);
    let hold = shared.held.join("b0b0d1ce.json");
    records(&hold, "pid", json!(0));
    records(&hold, "parked", json!(true));
    fs::write(kept_for(wake), &session).expect("the node's mark is made");
    shared.store.start_here(&session, said, false);
}

/// Has the book of `shared` say `by` started what `machine` holds
/// as `held`.
fn started(shared: &Shared<Memory>, by: &str, (machine, held): (&str, &str)) {
    let at = jiff::Timestamp::now().as_millisecond();
    let line = json!({"at": at, "by": {"Agent": "fence"}, "started_by": by, "owner": by});
    let asked: crate::node::starts::Kept = serde_json::from_value(line).expect("a start");
    let admitted = shared.starts.admit(asked).expect("it may start");
    shared
        .starts
        .keep(admitted, Ok((machine.to_owned(), held.to_owned())), 0);
}

/// Has the quest store at `store` hold the quest of `address`
/// ([`parked`]), its README saying `status`.
fn hypha(store: &Path, address: &str, status: &str) {
    let folder = store.join(format!("QEST-20261216-{address}"));
    fs::create_dir_all(&folder).expect("its folder is made");
    let readme = format!("---\nstatus: {status}\n---\n# Row the Skiff Home\n");
    fs::write(folder.join("README.md"), readme).expect("its README is written");
}

/// `machine`, its node's index of quests read from `store`.
fn indexing(mut machine: Shared<Memory>, store: &Path) -> Shared<Memory> {
    machine.hyphae = Arc::new(hyphae::Hyphae::at(Some(store.to_owned())));
    machine
}

/// Has the index of `shared` look at its store, as a reader's ask
/// has it look: the look `nth` of a case, each asked two seconds
/// after the one before so none shares another's.
fn looks(shared: &Shared<Memory>, nth: u64) {
    shared
        .hyphae
        .ready(Instant::now() + Duration::from_secs(2 * nth));
}

/// The addresses the node of `shared` told its finding to.
fn told_to(shared: &Shared<Memory>) -> Vec<String> {
    told(shared).into_iter().map(|(to, _)| to).collect()
}

// A lead's two started sessions had been parked by the idle clock
// when its program stood still, and its record weighed nothing, so
// no row said the lead wasn't answering though both waited on it.
// A parked session it started or leads, here or on another
// machine, weighs as a living one does where its hypha stands
// open, in the same counts and among the first named.
#[tokio::test(start_paused = true)]
async fn a_lead_whose_helpers_are_all_parked_weighs_those_whose_hyphae_stand_open() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, None);
    parks_far(&shared, "PARK01", &json!({"orchestratedBy": "3WRKR5"}));
    parks_far(&shared, "PARK02", &json!({"heldAs": "7e570001"}));
    started(&shared, "3WRKR5", ("tern", "7e570001"));
    parks_here(&shared, "PARK03");
    started(&shared, "3WRKR5", ("skiff", "b0b0d1ce"));
    passes(46).await;
    holdings.let_go_ended(&shared);

    let said = stuck(&shared);
    assert_eq!(said["why"], "not-presenting", "it is judged: {said}");
    assert_eq!(said["weight"]["orchestrates"], 1, "one it leads: {said}");
    assert_eq!(said["weight"]["started"], 2, "two it started: {said}");
    assert_eq!(
        said["weight"]["first"],
        json!(["PARK01", "PARK02"]),
        "named as living ones are: {said}"
    );
}

// The bound on that count is the hypha: a parked session of a
// sealed hypha waits on nothing, and one that names no quest, or
// whose hypha nothing says the status of, says nothing that it
// waits. Nor does one that said it ended. A hypha paused or
// blocked is open still.
#[tokio::test(start_paused = true)]
async fn a_parked_helper_weighs_only_where_its_hypha_stands_open() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, None);
    let led = |more: Value| {
        let mut said = json!({"orchestratedBy": "3WRKR5"});
        for (key, value) in more.as_object().expect("its words") {
            said[key.as_str()] = value.clone();
        }
        said
    };
    let status = |status: &str, address: &str| {
        let quest = format!("QEST-20261216-{address}");
        led(json!({"questInfo": {"id": quest, "status": status}}))
    };
    parks_far(&shared, "OPEN01", &led(json!({})));
    parks_far(&shared, "PAUS01", &status("paused", "PAUS01"));
    parks_far(&shared, "DONE01", &status("concluded", "DONE01"));
    parks_far(&shared, "GONE01", &status("retired", "GONE01"));
    parks_far(&shared, "BARE01", &led(json!({"quest": null})));
    parks_far(&shared, "MUTE01", &led(json!({"questInfo": null})));
    let another = json!({"id": "QEST-20261216-OTHER1", "status": "active"});
    parks_far(&shared, "AWRY01", &led(json!({"questInfo": another})));
    parks_far(
        &shared,
        "ENDS01",
        &led(json!({"ended": "2026-12-16T20:00:00Z"})),
    );
    passes(46).await;
    holdings.let_go_ended(&shared);

    let said = stuck(&shared);
    assert_eq!(
        said["weight"]["orchestrates"], 2,
        "those of open hyphae alone: {said}"
    );
    assert_eq!(
        said["weight"]["first"],
        json!(["OPEN01", "PAUS01"]),
        "and none of a sealed one, of none, or ended: {said}"
    );
}

// A parked session's presence is as it last said it, so its hypha
// may have been sealed, or opened again, since. Where the node's
// index of quests holds that hypha, its word of the status stands
// over the presence's.
#[tokio::test(start_paused = true)]
async fn the_index_of_quests_speaks_over_what_a_parked_helper_last_said_of_its_hypha() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path().join("quests");
    hypha(&store, "SHUT01", "concluded");
    hypha(&store, "OPEN02", "active");
    let machine = super::super::reads::worker_machine(dir.path(), None);
    let shared = indexing(machine, &store);
    looks(&shared, 0);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, None);
    let status = |status: &str, address: &str| {
        let quest = format!("QEST-20261216-{address}");
        json!({"orchestratedBy": "3WRKR5", "questInfo": {"id": quest, "status": status}})
    };
    parks_far(&shared, "SHUT01", &status("active", "SHUT01"));
    parks_far(&shared, "OPEN02", &status("concluded", "OPEN02"));
    // And one a link told with no word of its hypha's status, as a
    // worker machine is told another machine's session.
    hypha(&store, "OPEN03", "blocked");
    parks_far(
        &shared,
        "OPEN03",
        &json!({"orchestratedBy": "3WRKR5", "questInfo": null}),
    );
    looks(&shared, 1);
    passes(46).await;
    holdings.let_go_ended(&shared);

    let said = stuck(&shared);
    assert_eq!(
        said["weight"]["first"],
        json!(["OPEN02", "OPEN03"]),
        "the index's word stands: {said}"
    );
    assert_eq!(said["weight"]["orchestrates"], 2, "two are open: {said}");
}

// A notice told to a parked session would wake it, and a lead that
// stands still would then wake every helper it has. So the parked
// ones are weighed and told nothing; the living ones are told as
// they were. A cell that answers by a living session and a parked
// one is counted once.
#[tokio::test(start_paused = true)]
async fn parked_helpers_weigh_beside_living_ones_each_cell_once_and_are_told_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, None);
    let led = json!({"orchestratedBy": "3WRKR5"});
    let mut living = presence("fa12child1", "CHILD1");
    living["orchestratedBy"] = json!("3WRKR5");
    living["quest"] = json!("QEST-20261216-CHILD1");
    shared.store.start_elsewhere("fa12child1", "tern", living);
    parks_far(&shared, "CHILD1", &led);
    parks_far(&shared, "PARK01", &led);
    let logged = says(ALONE);
    passes(46).await;
    holdings.let_go_ended(&shared);
    super::unsaid::later(5).await;
    holdings.let_go_ended(&shared);

    let said = stuck(&shared);
    assert_eq!(said["weight"]["orchestrates"], 2, "each cell once: {said}");
    assert_eq!(said["weight"]["first"], json!(["CHILD1", "PARK01"]));
    let to = told_to(&shared);
    assert!(
        to.contains(&"peer.child1".to_owned()),
        "the living one is told: {to:?}"
    );
    assert!(
        !to.contains(&"peer.park01".to_owned()),
        "a parked one is told nothing, so nothing wakes it: {to:?}"
    );
    assert_eq!(
        says(ALONE),
        logged,
        "and the log counts no judgement a living one raised too"
    );
}

// How often the parked count errs is read from the log after a
// day: each judgement that weighs above nothing by parked sessions
// alone is said there once, with how many they were, and one that
// weighs nothing is not.
#[tokio::test(start_paused = true)]
async fn a_judgement_only_parked_helpers_raise_is_said_in_the_log_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let logged = says(ALONE);
    hangs_up(&shared, &holdings, None);
    parks_far(&shared, "PARK01", &json!({"orchestratedBy": "3WRKR5"}));
    parks_far(&shared, "PARK02", &json!({"orchestratedBy": "3WRKR5"}));
    passes(46).await;
    holdings.let_go_ended(&shared);
    passes(600).await;
    holdings.let_go_ended(&shared);

    assert_eq!(says(ALONE) - logged, 1, "said once a judgement");
    let said = crate::lines::said();
    let line = (said.iter().rev())
        .find(|line| line.contains(ALONE))
        .expect("the line");
    for part in ["05f6", "2 whose hypha stands open", "PARK01"] {
        assert!(line.contains(part), "it says {part:?}: {line}");
    }
}

// The row such a weight raises goes the moment the lead answers,
// as any does, and once the last hypha that held it open closes:
// at the next look the record is said again weighing nothing. And
// nothing is put back after, whatever opens again, until the
// session is judged anew.
#[tokio::test(start_paused = true)]
async fn the_weight_goes_as_the_last_parked_helpers_hypha_closes_and_is_not_put_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path().join("quests");
    hypha(&store, "PARK01", "active");
    let machine = super::super::reads::worker_machine(dir.path(), None);
    let shared = indexing(machine, &store);
    looks(&shared, 0);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, None);
    parks_far(&shared, "PARK01", &json!({"orchestratedBy": "3WRKR5"}));
    passes(46).await;
    holdings.let_go_ended(&shared);
    let said = stuck(&shared);
    assert_eq!(said["weight"]["orchestrates"], 1, "it weighs: {said}");

    let logged = says(GONE);
    hypha(&store, "PARK01", "concluded");
    looks(&shared, 1);
    holdings.let_go_ended(&shared);
    let said = stuck(&shared);
    assert_eq!(said["why"], "not-presenting", "it stands so still: {said}");
    assert_eq!(
        said["weight"]["orchestrates"], 0,
        "nothing hangs on it: {said}"
    );
    assert_eq!(said["weight"]["first"], Value::Null, "nor is named: {said}");
    assert_eq!(says(GONE) - logged, 1, "and the log says it went");

    hypha(&store, "PARK01", "active");
    looks(&shared, 2);
    passes(60).await;
    holdings.let_go_ended(&shared);
    let said = stuck(&shared);
    assert_eq!(
        said["weight"]["orchestrates"], 0,
        "nothing is put back: {said}"
    );
    assert_eq!(says(GONE) - logged, 1, "nor said again");
}

// A parked helper that wakes hangs on its lead as a living one, so
// the weight it raised stands as it was read; it goes only once
// nothing hangs on the session, parked or living.
#[tokio::test(start_paused = true)]
async fn the_weight_stands_while_a_helper_that_woke_hangs_on_the_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, None);
    let led = json!({"orchestratedBy": "3WRKR5"});
    parks_far(&shared, "PARK01", &led);
    passes(46).await;
    holdings.let_go_ended(&shared);
    let judged = stuck(&shared);
    assert_eq!(judged["weight"]["orchestrates"], 1, "it weighs: {judged}");

    let (session, mut woken) = parked("PARK01", &led);
    woken["state"] = json!("idle");
    shared
        .store
        .start_elsewhere(&session, "tern", woken.clone());
    holdings.let_go_ended(&shared);
    assert_eq!(stuck(&shared), judged, "it stands as it was read");

    woken["ended"] = json!("2026-12-16T20:40:00Z");
    shared.store.start_elsewhere(&session, "tern", woken);
    holdings.let_go_ended(&shared);
    let said = stuck(&shared);
    assert_eq!(
        said["weight"]["orchestrates"], 0,
        "and goes once it has ended: {said}"
    );
}

// A lead the idle clock parked is not stalled: its hold runs no
// program to present, so the judge counts nothing of it, whatever
// parked sessions it started or leads, and none of them is told.
#[tokio::test(start_paused = true)]
async fn a_lead_that_is_itself_parked_is_judged_nothing_whatever_parked_helpers_it_has() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    super::kept::parks(&shared, &holdings, &hold);
    parks_far(&shared, "PARK01", &json!({"orchestratedBy": "3WRKR5"}));
    parks_far(&shared, "PARK02", &json!({"orchestratedBy": "3WRKR5"}));
    passes(600).await;
    holdings.let_go_ended(&shared);

    assert_eq!(stuck(&shared), Value::Null, "its record says nothing");
    assert!(told(&shared).is_empty(), "and nobody is told");
}
