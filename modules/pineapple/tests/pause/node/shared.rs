//! A session two realms list under one id. Nothing in mycelium holds
//! an id to one realm, so the session is kept for each realm that
//! lists it: its machine is reached in both and counted once, and a
//! look in which one realm's list fails leaves the machine listed in
//! the other alone, waiting there as it did.

use std::fs;
use std::path::Path;

use pineapple::pause::carry::{AGAIN_MS, Carried, Carrier, Gift};
use pineapple::pause::{self, Plan};

use super::super::carry::{gave_in, heard, keep};
use super::super::{FORKS, Machine, asked_with, machine, scratch};
use super::every::ALL;
use super::later::pressed_alone;
use super::{NAME, look, naming};

/// What mycelium answers of who runs sessions, in whichever realm it
/// is asked, where the builder runs the one session there is.
const SHARED: &str = r#"{"Ok":{"Sessions":[{"id":"s","machine":"builder","state":"idle"}]}}"#;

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

#[test]
fn a_machine_whose_one_session_two_realms_list_is_given_a_stop_in_each_and_counted_once() {
    let state = scratch("node-shared");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let mut here = machine();
    here.says.insert("sessions", vec![SHARED.to_owned()]);
    let mut carrier = Carrier::default();

    let gives = look(&mut carrier, &joined(), &state, 0, &mut here);

    assert_eq!(
        (gives, pause::sessions(&joined(), &["builder"], &mut here)),
        (
            vec![
                gave_in(NAME, "builder", "work", Gift::Stop),
                gave_in(NAME, "builder", "personal", Gift::Stop)
            ],
            Some(1)
        ),
        "a session two realms list under one id has its machine given the \
         stop in each realm, a run refusing agents' starts realm by realm, \
         and is counted as the one session it is"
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
    let _ = fs::remove_dir_all(&state);
}
