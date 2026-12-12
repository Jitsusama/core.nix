//! A stop said here that stands with nothing kept of what it paused,
//! as a power loss can leave it: the look keeps that afresh and holds
//! by it, so work started since is paused and the stop's resume
//! undoes it, and the journal is told; and one a look can't keep, or
//! isn't to.

use std::fs;
use std::path::PathBuf;

use pineapple::pause::{self, Tending};

use super::super::{FROZEN, Machine, asked_with, json, machine, plan, resumed, running, scratch};
use super::told;
use super::unread::{Swapped, minded};

/// Where what the stop each case says paused is kept, under its state.
const PAUSED: &str = "paused/stop-all-1.json";

/// What a look says first of a pause it kept afresh, and last.
const AFRESH: &str = "<4>nothing was kept of what the stop stop-all-1 paused here (";
const BY_HAND: &str = " stay so past the resume until each is let go by hand";

/// What a look says first of a pause it couldn't keep afresh, and last.
const UNKEPT: &str = "<4>couldn't keep afresh what the stop stop-all-1 pauses here (";
const UNTIL_KEPT: &str = ": Is a directory (os error 21); until it is kept no look pauses \
    agents' work or timers here for the stop or asks their starts refused, and its resume \
    undoes nothing here; it is tried again at each look; told again hourly while it fails \
    the same way, line 1 of at most 4 in the last hour";

/// What a look says first of a stop's own record it couldn't read.
const UNREAD: &str = "<4>couldn't read the record of the stop stop-all-1, ";

/// What a look says of such a stop while nothing is kept of what it
/// pauses, after why its record went unread.
const NONE_KEPT: &str = "; whether it stands is not known, and the look that last read it \
    read nothing kept of what it pauses here, so no look holds anything for it, or keeps \
    that afresh, until a look reads it, or finds it taken away, as one that will never \
    read has to be; told again hourly while it fails the same way, line 1 of at most 4 in \
    the last hour";

/// What is said once a pause a look couldn't keep afresh is kept, or
/// its stop stands no longer.
const KEPT: &str = "no stop said here stands with nothing kept of what it pauses";

/// What a look says it paused once it holds by a pause kept afresh.
const MISSED: &str = "paused agents' work the stop couldn't list, or started since: \
    ox4wfv-gate.service, jobs.service, timed.service, work-1-2.scope, run-7-8.scope, \
    work-9-9.scope";

/// A stop on everything said at 1 under a fresh `name`, with what it
/// paused taken away since, on a machine where one more unit of
/// agents' work has started.
fn lost(name: &str) -> (PathBuf, Machine) {
    let state = scratch(name);
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    fs::remove_file(state.join(PAUSED)).expect("what it paused is taken away");
    here.units.push(running("work-9-9.scope", "jobs.slice"));
    (state, here)
}

#[test]
fn a_stop_said_here_with_nothing_kept_of_what_it_paused_is_held_afresh_for_its_resume() {
    let (state, mut here) = lost("lost-afresh");
    let mut tending = Tending::default();
    let first = told(&mut tending, &plan(), &state, 2, &mut here);
    assert!(
        first.len() == 2
            && first[0].starts_with(AFRESH)
            && first[0].ends_with(BY_HAND)
            && first[1] == MISSED,
        "the look that finds nothing kept says it keeps it afresh, as a warning and \
         once, and what it paused by it: {first:#?}"
    );
    assert_eq!(
        (
            asked_with(&here, " freeze "),
            asked_with(&here, "mycelium ")
        ),
        (
            vec![format!(
                "systemctl --user freeze -- {FROZEN} work-9-9.scope"
            )],
            vec!["mycelium starts list".to_owned()]
        ),
        "it freezes all of agents' work, what started since among it, and asks \
         their starts at once, inside the stop's minute: {:?}",
        here.asked
    );
    let kept = json(&state.join(PAUSED));
    let all: Vec<&str> = FROZEN.split(' ').chain(["work-9-9.scope"]).collect();
    assert_eq!(
        (
            &kept["froze"],
            &kept["at"],
            &kept["starts_asked"],
            kept.get("unlisted")
        ),
        (
            &serde_json::json!(all),
            &serde_json::json!(1),
            &serde_json::json!(2),
            None
        ),
        "what is kept is of the stop's own moment and names what the look froze, \
         listed whole, with agents' starts asked at this look: {kept:#}"
    );
    let second = told(&mut tending, &plan(), &state, 3, &mut here);
    assert_eq!(
        (second, asked_with(&here, " freeze ").len()),
        (Vec::new(), 1),
        "the look after holds by it as by any record, and says nothing more of it"
    );
    resumed(&state, 4);
    let undone = told(&mut tending, &plan(), &state, 4, &mut here);
    assert_eq!(
        (
            undone,
            asked_with(&here, " thaw "),
            asked_with(&here, "--user start "),
            asked_with(&here, "mycelium ")
        ),
        (
            vec!["resuming every session on here".to_owned()],
            vec![format!("systemctl --user thaw -- {FROZEN} work-9-9.scope")],
            Vec::new(),
            Vec::new()
        ),
        "the stop's resume lets go all the look froze, and, as the look said, \
         none of what the record lost had noted: neither the timers its press \
         stopped, nor the starts it refused, nor the Mac it stopped, which no \
         look of the carrier's listed before the resume and so is asked none: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_pause_a_look_couldnt_keep_afresh_has_no_end_said_by_a_look_that_cant_read_its_stop() {
    // Looks as the daemon does, minding from each to the next.
    let (state, mut here) = lost("lost-unread");
    let mut tending = Tending::default();
    let mut look = |at: u64, here: &mut Machine| minded(&mut tending, &state, at, here);
    let way = state.join("paused/stop-all-1.new");
    fs::create_dir_all(&way).expect("a folder in the record's way");
    let unkept = look(2, &mut here);
    // A folder in the place of the stop's own record: no look reads it.
    let record = state.join("stops/stop-all-1.json");
    let said = fs::read(&record).expect("the stop's record");
    let swap = |folder: bool| {
        if folder {
            fs::remove_file(&record).expect("the record taken away");
            fs::create_dir(&record).expect("a folder in its place");
        } else {
            fs::remove_dir(&record).expect("the folder taken away");
            fs::write(&record, &said).expect("the record back");
        }
    };
    swap(true);
    let unread = look(3, &mut here);
    assert!(
        unkept.len() == 1
            && unkept[0].starts_with(UNKEPT)
            && unread.len() == 1
            && unread[0].starts_with(UNREAD)
            && unread[0].ends_with(NONE_KEPT),
        "a look that can't read the stop whose pause couldn't be kept afresh didn't \
         see whether it stands with nothing kept still: it says the record went \
         unread with nothing kept, in words that promise no undo held back, and no \
         end of what couldn't be kept: {unkept:#?} {unread:#?}"
    );
    swap(false);
    let read = look(4, &mut here);
    assert_eq!(
        read,
        vec!["no stop's own record is left unread".to_owned()],
        "the look that reads it finds it standing with nothing kept still, so it \
         says the record reads, holds back the same words of what it can't keep, \
         and says no end of that"
    );
    fs::remove_dir(&way).expect("the record's way is cleared");
    let kept = look(5, &mut here);
    assert!(
        kept.len() == 3 && kept[0].starts_with(AFRESH) && kept[2] == KEPT,
        "and the look that can keep it says that failing over: {kept:#?}"
    );
    swap(true);
    let once = look(6, &mut here);
    assert!(
        once.len() == 1 && once[0].starts_with(UNREAD) && !once[0].ends_with(NONE_KEPT),
        "a stop whose pause is kept has its record unread after told once, as any \
         stop's with something kept is: {once:#?}"
    );
    swap(false);
    resumed(&state, 7);
    let undone = look(7, &mut here);
    fs::remove_file(&record).expect("the record resumed is taken away");
    fs::create_dir(&record).expect("a folder in its place");
    let after = look(8, &mut here);
    assert_eq!(
        (undone.len(), after),
        (2, Vec::new()),
        "nor is it minded once it is resumed and what it paused undone: its record \
         unread after that holds nothing here, and nothing is told of it: {undone:#?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_look_that_waits_on_a_record_unread_minds_the_stop_it_tried_nothing_for() {
    let (state, mut here) = lost("lost-untried");
    let mut tending = Tending::default();
    let mut look = |at: u64, here: &mut Machine| minded(&mut tending, &state, at, here);
    let way = state.join("paused/stop-all-1.new");
    fs::create_dir_all(&way).expect("a folder in the record's way");
    let unkept = look(2, &mut here);
    let torn = state.join("paused/torn.json");
    fs::write(&torn, "{").expect("a torn record beside it");
    let untried = look(3, &mut here);
    fs::remove_file(&torn).expect("the torn record is taken away");
    let swapped = Swapped::of(&state, "stops/stop-all-1.json");
    let unread = look(4, &mut here);
    assert!(
        unkept.len() == 1
            && unkept[0].starts_with(UNKEPT)
            && untried.len() == 1
            && untried[0].starts_with("<4>couldn't read what a stop paused")
            && unread.len() == 2
            && unread[0] == "no record of what a stop paused here is left unread"
            && unread[1].starts_with(UNREAD)
            && unread[1].ends_with(NONE_KEPT),
        "a look that tried nothing beside a record unread read the stop standing with \
         nothing kept, and minds it as the look that failed did: the look after, \
         which can't read the stop, says its record went unread and no end of what \
         couldn't be kept: {unkept:#?} {untried:#?} {unread:#?}"
    );
    drop(swapped);
    let read = look(5, &mut here);
    fs::remove_dir(&way).expect("the record's way is cleared");
    let kept = look(6, &mut here);
    assert!(
        read == ["no stop's own record is left unread"]
            && kept.len() == 3
            && kept[0].starts_with(AFRESH)
            && kept[2] == KEPT,
        "that end is said by the look that keeps it, after one that read the stop \
         and couldn't: {read:#?} {kept:#?}"
    );
    let _ = fs::remove_dir_all(&state);

    // A stop no look failed for, waited on from the first.
    let (state, mut here) = lost("lost-untried-first");
    let mut tending = Tending::default();
    let mut look = |at: u64, here: &mut Machine| minded(&mut tending, &state, at, here);
    let torn = state.join("paused/torn.json");
    fs::write(&torn, "{").expect("a torn record beside it");
    let untried = look(2, &mut here);
    // What is kept of what it paused turns up, by a hand's work.
    fs::rename(&torn, state.join(PAUSED)).expect("the torn record in the stop's place");
    fs::write(
        state.join(PAUSED),
        r#"{"id": "stop-all-1", "undone": null}"#,
    )
    .expect("what the stop paused, written whole");
    let swapped = Swapped::of(&state, "stops/stop-all-1.json");
    let unread = look(3, &mut here);
    assert!(
        untried.len() == 1
            && unread.len() == 2
            && unread[0] == "no record of what a stop paused here is left unread"
            && unread[1].starts_with(UNREAD)
            && !unread[1].ends_with(NONE_KEPT),
        "a stop minded with nothing kept, whose record goes unread at a look that \
         reads something kept of what it paused, is told unread once, as any stop's \
         with something kept is: {untried:#?} {unread:#?}"
    );
    drop(swapped);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_that_gives_no_id_is_minded_by_the_file_its_record_is_kept_in() {
    let state = scratch("lost-no-id");
    let mut here = machine();
    let stops = state.join("stops");
    fs::create_dir_all(&stops).expect("a folder of stops");
    let said = pause::record("", "here", 1);
    fs::write(stops.join("unnamed.json"), said.to_string()).expect("a stop that gives no id");
    let mut tending = Tending::default();
    let mut look = |at: u64, here: &mut Machine| minded(&mut tending, &state, at, here);
    let unkept = look(2, &mut here);
    let swapped = Swapped::of(&state, "stops/unnamed.json");
    let unread = look(3, &mut here);
    let again = look(4, &mut here);
    let kept = "stops/unnamed.json in pineapple's state folder";
    assert!(
        unkept.len() == 1
            && unkept[0].starts_with("<4>couldn't keep afresh what the stop  pauses here (")
            && unkept[0].contains(&format!(": the stop's record, {kept}, gives no id "))
            && unread.len() == 1
            && unread[0].starts_with(&format!(
                "<4>couldn't read the record of the stop , {kept}: "
            ))
            && unread[0].ends_with(NONE_KEPT)
            && again.is_empty(),
        "a stop that gives no id is told as unkept with the record to mend named, \
         and minded by that record's file: a look that can't read the file says so \
         by its name, and no end of what couldn't be kept; nor does the look after, \
         which can't either and holds the same words back: {unkept:#?} {unread:#?} \
         {again:#?}"
    );
    drop(swapped);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_lost_pause_waits_for_each_record_there_to_read_and_none_is_kept_for_a_stop_said_elsewhere() {
    let (state, mut here) = lost("lost-beside");
    let mut tending = Tending::default();
    let torn = state.join("paused/torn.json");
    fs::write(&torn, "{").expect("a torn record beside it");
    let beside = told(&mut tending, &plan(), &state, 2, &mut here);
    assert!(
        beside.len() == 1
            && beside[0].starts_with("<4>couldn't read what a stop paused here (")
            && asked_with(&here, " freeze ").is_empty()
            && !state.join(PAUSED).exists(),
        "beside a record that gave none, which may be the stop's, nothing is kept \
         afresh or held, and the record unread is what is told: {beside:#?}"
    );
    fs::remove_file(&torn).expect("the torn record is taken away");
    let read = told(&mut tending, &plan(), &state, 3, &mut here);
    assert!(
        read.len() == 3
            && read[0].starts_with(AFRESH)
            && read[1] == MISSED
            && read[2] == "no record of what a stop paused here is left unread",
        "the look that reads each record there keeps the stop's afresh and holds \
         by it: {read:#?}"
    );
    let _ = fs::remove_dir_all(&state);

    let state = scratch("lost-elsewhere");
    let mut here = machine();
    let stops = state.join("stops");
    fs::create_dir_all(&stops).expect("a folder of stops");
    let said = pause::record("stop-all-5", "mac", 1);
    fs::write(stops.join("stop-all-5.json"), said.to_string()).expect("a stop said elsewhere");
    let look = told(&mut tending, &plan(), &state, 4, &mut here);
    assert_eq!(
        (
            look,
            &here.asked,
            state.join("paused/stop-all-5.json").exists()
        ),
        (Vec::new(), &Vec::new(), false),
        "a stop said on another machine, kept here by its node or a run, pauses \
         nothing here for a look to keep afresh"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_pause_a_look_cant_keep_afresh_is_told_while_it_cant_and_kept_by_the_look_that_can() {
    let (state, mut here) = lost("lost-unkept");
    let mut tending = Tending::default();
    let way = state.join("paused/stop-all-1.new");
    fs::create_dir_all(&way).expect("a folder in the record's way");
    let unkept = told(&mut tending, &plan(), &state, 2, &mut here);
    assert!(
        unkept.len() == 1
            && unkept[0].starts_with(UNKEPT)
            && unkept[0].ends_with(UNTIL_KEPT)
            && here.asked.is_empty(),
        "a look that can't write down what the stop pauses says why and what that \
         leaves, as a warning rationed by the hour, and holds nothing: {unkept:#?}"
    );
    let again = told(&mut tending, &plan(), &state, 3, &mut here);
    assert_eq!(
        (again, &here.asked),
        (Vec::new(), &Vec::new()),
        "the look after, which can't either, holds the same words back and holds \
         nothing"
    );
    fs::remove_dir(&way).expect("the record's way is cleared");
    let torn = state.join("paused/torn.json");
    fs::write(&torn, "{").expect("a torn record beside it");
    let untried = told(&mut tending, &plan(), &state, 4, &mut here);
    assert!(
        untried.len() == 1 && untried[0].starts_with("<4>couldn't read what a stop paused"),
        "a look that keeps nothing afresh beside a record unread says no end of \
         what couldn't be kept, which it didn't try: {untried:#?}"
    );
    fs::remove_file(&torn).expect("the torn record is taken away");
    let kept = told(&mut tending, &plan(), &state, 5, &mut here);
    assert!(
        kept.len() == 4
            && kept[0].starts_with(AFRESH)
            && kept[1] == MISSED
            && kept[2..].contains(&KEPT.to_owned()),
        "the look that can keeps it afresh, holds by it and says that failing over: \
         {kept:#?}"
    );
    let _ = fs::remove_dir_all(&state);

    let (state, mut here) = lost("lost-resumed");
    let mut tending = Tending::default();
    let way = state.join("paused/stop-all-1.new");
    fs::create_dir_all(&way).expect("a folder in the record's way");
    let unkept = told(&mut tending, &plan(), &state, 2, &mut here);
    resumed(&state, 3);
    let over = told(&mut tending, &plan(), &state, 4, &mut here);
    assert_eq!(
        (unkept.len(), over, &here.asked, state.join(PAUSED).exists()),
        (1, vec![KEPT.to_owned()], &Vec::new(), false),
        "a stop resumed while nothing could be kept of what it pauses has that \
         failing said over too, with nothing kept for it or undone"
    );
    let _ = fs::remove_dir_all(&state);
}
