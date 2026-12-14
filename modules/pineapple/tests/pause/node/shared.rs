//! A session two realms list under one id. Nothing in mycelium holds
//! an id to one realm, so the session is kept for each realm that
//! lists it: its machine is reached in both and counted once, and a
//! look in which one realm's list fails leaves the machine listed in
//! the other alone, waiting there as it did. An id is one session
//! wherever it is listed, so one listed on two machines is a session
//! moving between them: both are reached and it counts once.

use std::fs;
use std::path::Path;

use pineapple::pause::carry::{AGAIN_MS, Carried, Carrier, Gift, unreached};
use pineapple::pause::{self, Plan};

use super::super::carry::{gave_in, heard, keep};
use super::super::{FORKS, Machine, asked_with, machine, scratch};
use super::each_realm::runs_in;
use super::every::ALL;
use super::later::pressed_alone;
use super::until::entry;
use super::{NAME, look, naming};

/// What mycelium answers of who runs sessions, in whichever realm it
/// is asked, where the builder runs the one session there is.
const SHARED: &str = r#"{"Ok":{"Sessions":[{"id":"s","machine":"builder","state":"idle"}]}}"#;

/// What a realm answers whose node holds that one session as the
/// Mac's, as it may while the session moves between the two: one
/// node lists one of an id, keeping its sessions by id (mycelium's
/// `src/state.rs` at 556fcbc1), so only two realms' lists name one
/// on two machines.
const ON_MAC: &str = r#"{"Ok":{"Sessions":[{"id":"s","machine":"mac","state":"idle"}]}}"#;

/// What no node answers while it keeps its sessions by id: one list
/// naming that session on both machines.
const ON_BOTH: &str = concat!(
    r#"{"Ok":{"Sessions":[{"id":"s","machine":"builder","state":"idle"},"#,
    r#"{"id":"s","machine":"mac","state":"idle"}]}}"#
);

/// What a realm answers that lists no session.
const NONE: &str = r#"{"Ok":{"Sessions":[]}}"#;

/// A plan that joins two realms and names no machine, so the builder
/// is found by its session.
fn joined() -> Plan {
    Plan {
        realms: vec!["work".to_owned(), "personal".to_owned()],
        ..naming(&[])
    }
}

/// One look of `carrier` at `at`: what it gave, and why it couldn't
/// list a realm's sessions where it couldn't.
fn carried(
    carrier: &mut Carrier,
    state: &Path,
    at: u64,
    here: &mut Machine,
) -> (Vec<Carried>, Vec<String>) {
    let _held = FORKS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    carrier.carry(&joined(), state, "here", at, here)
}

/// The realm of each of `gives`, and whether it failed.
fn each_failed(gives: &[Carried]) -> Vec<(Option<&str>, bool)> {
    gives
        .iter()
        .map(|one| (one.realm.as_deref(), one.failed.is_some()))
        .collect()
}

#[test]
fn a_machine_whose_one_session_two_realms_list_is_given_a_stop_in_each_and_counted_once() {
    let state = scratch("node-shared");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let mut here = machine();
    here.says.insert("sessions", vec![SHARED.to_owned()]);
    let mut carrier = Carrier::default();

    let gives = look(&mut carrier, &joined(), &state, 0, &mut here);

    assert_eq!(
        (
            gives,
            pause::session_ids(&joined(), &["builder"], &mut here)
        ),
        (
            vec![
                gave_in(NAME, "builder", "work", Gift::Stop),
                gave_in(NAME, "builder", "personal", Gift::Stop)
            ],
            Some(vec!["s".to_owned()])
        ),
        "a session two realms list under one id has its machine given the \
         stop in each realm, since nothing tells its two listings to be \
         one machine's, and is listed by its id once, as the one session \
         it is"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_press_asks_a_machine_whose_one_session_two_realms_list_in_each_and_notes_it_in_each() {
    let state = scratch("node-shared-pressed");
    let mut here = machine();
    here.says.insert("sessions", vec![SHARED.to_owned()]);

    let took = pause::stop(&joined(), &state, ALL, "here", 1, &mut here).expect("stops");

    let sessions = pause::sessions(&joined(), &pause::recorded(&took), &mut here);
    assert_eq!(
        (
            (runs_in(&here, "work"), runs_in(&here, "personal")),
            (
                entry(&state, "builder", "work"),
                entry(&state, "builder", "personal")
            ),
            pause::said("stopping", &took, sessions),
        ),
        (
            (1, 1),
            (Some((true, true)), Some((true, true))),
            "stopping 1 session on here and builder".to_owned()
        ),
        "Joel's stop on everything refuses agents' starts realm by realm, \
         so a machine whose one session two realms list is run it once in \
         each, its record names it as holding it in each, and he is told \
         of the one session it is: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_session_two_realms_list_on_two_machines_has_both_given_the_stop_and_is_counted_once() {
    let state = scratch("node-shared-moving");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let mut here = machine();
    here.says
        .insert("sessions in work", vec![SHARED.to_owned()]);
    here.says
        .insert("sessions in personal", vec![ON_MAC.to_owned()]);
    let mut carrier = Carrier::default();

    let gives = look(&mut carrier, &joined(), &state, 0, &mut here);

    assert_eq!(
        (
            gives,
            pause::session_ids(&joined(), &["builder", "mac"], &mut here)
        ),
        (
            vec![
                gave_in(NAME, "builder", "work", Gift::Stop),
                gave_in(NAME, "mac", "personal", Gift::Stop)
            ],
            Some(vec!["s".to_owned()])
        ),
        "an id is one session wherever it is listed, so one that two realms \
         list on two machines, as each realm's node may while it moves \
         between them, has each machine given the stop in the realm that \
         lists it there, neither hidden by the other, and counts once"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn one_list_naming_an_id_on_two_machines_hides_neither_from_the_stop() {
    let state = scratch("node-shared-one-list");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let mut here = machine();
    here.says
        .insert("sessions in work", vec![ON_BOTH.to_owned()]);
    here.says
        .insert("sessions in personal", vec![NONE.to_owned()]);
    let mut carrier = Carrier::default();

    let gives = look(&mut carrier, &joined(), &state, 0, &mut here);

    assert_eq!(
        (
            gives,
            pause::session_ids(&joined(), &["builder", "mac"], &mut here)
        ),
        (
            vec![
                gave_in(NAME, "builder", "work", Gift::Stop),
                gave_in(NAME, "mac", "work", Gift::Stop)
            ],
            Some(vec!["s".to_owned()])
        ),
        "a list that names one id on two machines, which a node keeping its \
         sessions by id doesn't answer, still has each machine given the \
         stop, and counts the session once: whom a stop reaches doesn't \
         rest on what a node keeps its sessions by"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_realm_whose_list_fails_for_a_look_moves_no_machine_it_shares_into_the_other() {
    let state = scratch("node-shared-unlisted");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    here.says.insert("sessions", vec![SHARED.to_owned()]);
    here.unreached = Some("--need machine=builder");
    let (first, _) = carried(&mut carrier, &state, 1_000, &mut here);
    let failed: Vec<Option<&str>> = first
        .iter()
        .filter(|one| one.failed.is_some())
        .map(|one| one.realm.as_deref())
        .collect();
    let asked = asked_with(&here, "builder").len();
    here.refusing = Some("sessions --realm work");

    let (gives, unlisted) = carried(&mut carrier, &state, 2_000, &mut here);

    let waits = ["work", "personal"]
        .map(|realm| carrier.again_in(("builder", Some(realm)), Gift::Stop, ALL));
    assert_eq!(
        (failed, gives, asked_with(&here, "builder").len() - asked),
        (vec![Some("work"), Some("personal")], Vec::new(), 0),
        "a machine whose one session two realms list is asked in each, and \
         where one realm's list fails for a look it stays listed in the \
         other alone: nothing is asked of it there within the minute it \
         waits there: {unlisted:?}"
    );
    assert!(
        unlisted.len() == 1
            && unlisted[0].contains("list the sessions in work")
            && waits == [Some(AGAIN_MS), Some(AGAIN_MS)],
        "the realm that couldn't be listed is told, and the machine waits \
         in each realm as it did: {unlisted:?} {waits:?}"
    );
    let before = (runs_in(&here, "work"), runs_in(&here, "personal"));

    let (due, _) = carried(&mut carrier, &state, 1_000 + AGAIN_MS, &mut here);

    assert_eq!(
        (
            each_failed(&due),
            runs_in(&here, "work") - before.0,
            runs_in(&here, "personal") - before.1
        ),
        (vec![(Some("personal"), true)], 0, 1),
        "and once its minute there is up it is asked in the realm that \
         lists it still, and not in the one whose list fails: it was \
         listed there all along, not dropped with the other's list"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_realm_whose_list_fails_for_a_look_leaves_joels_row_naming_the_realm_that_lacks_the_stop() {
    let state = scratch("node-shared-row");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    here.says.insert("sessions", vec![SHARED.to_owned()]);
    here.unreached = Some("run --realm work --need machine=builder");
    let (first, _) = carried(&mut carrier, &state, 1_000, &mut here);
    let row = unreached(&state, ALL);
    here.refusing = Some("sessions --realm work");
    let before = asked_with(&here, "builder").len();

    // Its minute in work is up, so only the list's failing keeps it
    // from being asked there, as the look after, at the same moment
    // with the list answering, shows.
    let (gives, unlisted) = carried(&mut carrier, &state, 1_000 + AGAIN_MS, &mut here);
    let asked = asked_with(&here, "builder").len() - before;
    let left = unreached(&state, ALL);
    here.refusing = None;
    let runs = runs_in(&here, "work");
    let (listed, _) = carried(&mut carrier, &state, 1_000 + AGAIN_MS, &mut here);

    assert_eq!(
        (each_failed(&first), row, gives, left),
        (
            vec![(Some("work"), true), (Some("personal"), false)],
            vec!["builder (in work)".to_owned()],
            Vec::new(),
            vec!["builder (in work)".to_owned()]
        ),
        "a machine that took the stop in one realm and not in the other is \
         named in Joel's row with the realm it lacks it in, and a look once \
         its minute there is up, in which that realm's list fails, gives \
         nothing and leaves the row as it read, before any look after \
         writes it again: {unlisted:?}"
    );
    assert!(
        unlisted.len() == 1 && unlisted[0].contains("list the sessions in work") && asked == 0,
        "that look says the realm it couldn't list and asks nothing of the \
         machine, by a run or of its node, so it is asked in no realm for \
         the one that lacks the stop: {unlisted:?}, asked {asked} more"
    );
    assert_eq!(
        (each_failed(&listed), runs_in(&here, "work") - runs),
        (vec![(Some("work"), true)], 1),
        "and a look at that moment with the list answering does ask it in \
         work, so the look before was held back by the list alone and not \
         by the machine's wait"
    );
    let _ = fs::remove_dir_all(&state);
}
