//! What a resume leaves owed where its stop's own record can't be
//! read, or reads as standing where it wasn't listed, and how that is
//! finished: no machine the stop reached is asked to resume a record
//! that stands, and the undo is whole once the record reads as resumed.

use std::fs;

use pineapple::pause::{self, Took};

use super::super::super::standing::tended;
use super::super::super::{asked_with, json, plan, resumed};
use super::{RECORD, Shut, Swapped, UNREAD_HERE, stopped};

/// Whether each machine in `took` took its step whole, the Mac among them.
fn whole(took: &[Took]) -> bool {
    took.iter().all(|one| one.failed.is_empty()) && took.iter().any(|one| one.machine == "mac")
}

#[test]
fn a_resume_asks_no_machine_to_resume_a_stop_that_stands_and_each_once_it_is_resumed() {
    let (state, mut here) = stopped("owed-standing");
    let Some(shut) = Shut::of(&state, "stops") else {
        let _ = fs::remove_dir_all(&state);
        return;
    };
    here.asked.clear();
    let took = pause::settle(&plan(), &state, "here", 2, &mut here).expect("settles");
    let unasked = |one: &Took| one.failed == ["its stop's record here reads as standing"];
    assert!(
        took.len() > 1
            && took[0].failed.len() == 1
            && took[0].failed[0].starts_with("its stop's record wasn't listed and reads as")
            && took[1..].iter().all(unasked)
            && asked_with(&here, "machine=mac").is_empty(),
        "a resume that couldn't list the stop, whose record read by its name stands, \
         asks no machine the stop reached to resume it: the Mac would keep the record \
         as it stands and let agents' starts go: {took:?} {:?}",
        here.asked
    );
    drop(shut);
    let looked = tended(&plan(), &state, 2 + 60_000, &mut here);
    assert!(
        looked.stood == ["stop-all-1"] && looked.took.is_empty(),
        "the look that lists the record finds the stop standing and holds it again: \
         {looked:?}"
    );
    resumed(&state, 3 + 60_000);
    here.asked.clear();
    let took = pause::settle(&plan(), &state, "here", 3 + 60_000, &mut here).expect("settles");
    let paused = json(&state.join("paused/stop-all-1.json"));
    assert!(
        whole(&took)
            && !asked_with(&here, "machine=mac").is_empty()
            && paused["undone"] == 3 + 60_000,
        "and its resume, once the record reads as resumed, finishes the undo: the Mac \
         was kept to be asked, is asked then, and the pause is marked undone: {took:?} \
         {paused} {:?}",
        here.asked
    );
    let after = tended(&plan(), &state, 5 + 60_000, &mut here);
    assert!(
        after.took.is_empty() && after.stood.is_empty() && after.unheld.is_empty(),
        "so a look after has nothing of it left to take: {after:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_record_standing_under_the_stops_name_that_gives_no_id_is_given_to_no_machine() {
    let (state, mut here) = stopped("owed-no-id");
    let mut record = json(&state.join(RECORD));
    record
        .as_object_mut()
        .expect("a record's fields")
        .remove("id");
    fs::write(state.join(RECORD), record.to_string()).expect("the record with no id");
    let Some(shut) = Shut::of(&state, "stops") else {
        let _ = fs::remove_dir_all(&state);
        return;
    };
    here.asked.clear();
    let took = pause::settle(&plan(), &state, "here", 2, &mut here).expect("settles");
    let paused = json(&state.join("paused/stop-all-1.json"));
    let unasked = |one: &Took| one.failed == ["its stop's record here reads as standing"];
    assert!(
        took.len() > 1
            && took[1..].iter().all(unasked)
            && asked_with(&here, "machine=mac").is_empty()
            && paused["undone"].is_null(),
        "a record that gives no id is its file's stop, as a listing takes it, so one \
         standing unlisted is given to no machine and its pause isn't marked undone: \
         {took:?} {paused} {:?}",
        here.asked
    );
    drop(shut);
    let looked = tended(&plan(), &state, 2 + 60_000, &mut here);
    assert!(
        looked.stood == ["stop-all-1"] && looked.took.is_empty(),
        "and the look that lists it finds the stop standing: {looked:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_resume_that_couldnt_read_its_stops_record_is_finished_by_the_look_that_reads_it_resumed() {
    let (state, mut here) = stopped("owed-resumed");
    resumed(&state, 2);
    let swapped = Swapped::of(&state, RECORD);
    here.asked.clear();
    let took = pause::settle(&plan(), &state, "here", 2, &mut here).expect("settles");
    let paused = json(&state.join("paused/stop-all-1.json"));
    assert!(
        took[0].failed.len() == 1
            && took[0].failed[0].starts_with(UNREAD_HERE)
            && asked_with(&here, "machine=mac").is_empty()
            && paused["undone"].is_null(),
        "a stop resumed whose record can't be read at the resume's undo is undone on \
         this machine and not marked so, the Mac not asked without the record: \
         {took:?} {paused} {:?}",
        here.asked
    );
    drop(swapped);
    here.asked.clear();
    let looked = tended(&plan(), &state, 2 + 60_000, &mut here);
    let paused = json(&state.join("paused/stop-all-1.json"));
    assert!(
        looked.took.len() == 1
            && whole(&looked.took[0].1)
            && !asked_with(&here, "machine=mac").is_empty()
            && looked.stood.is_empty()
            && paused["undone"] == 2 + 60_000,
        "the look that reads the record, resumed, finishes the undo: the Mac is asked \
         then and the pause marked undone: {looked:?} {paused} {:?}",
        here.asked
    );
    let after = tended(&plan(), &state, 4 + 60_000, &mut here);
    assert!(
        after.took.is_empty() && after.unheld.is_empty(),
        "so a look after has nothing of it left to take: {after:?}"
    );
    let _ = fs::remove_dir_all(&state);
}
