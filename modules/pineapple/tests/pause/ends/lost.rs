//! A stop said here that stands with nothing kept of what it paused,
//! as a power loss can leave it: the look keeps that afresh and holds
//! by it, so work started since is paused and the stop's resume
//! undoes it, and the journal is told; and one a look can't keep, or
//! isn't to.

use std::fs;
use std::path::PathBuf;

use pineapple::pause::{self, Tending};

use super::super::standing::{tended, whys};
use super::super::{FROZEN, Machine, asked_with, json, machine, plan, resumed, scratch};
use super::told;
use super::unread::{Swapped, minded, stopped};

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
    read has to be, which undoes nothing here: whatever its press froze, stopped or \
    refused here stays so until each is let go by hand; once it is taken away, a machine \
    named for this stop in \
    the daemon's note of what it gave, kept under carried/ in pineapple's state folder, or \
    in mind where the journal said that took no write, is given its end from here, and what \
    the stop holds on any other machine holds on until its record there is resumed, or \
    dropped where the machine's own node keeps its stops, and any starts the stop itself \
    refused there are let go; nothing read here names those other machines; told again \
    hourly while it fails the same way, line 1 of at most 4 in the last hour";

/// What such a line says taking the record away undoes after all,
/// where a look didn't read whole what stops paused here.
const OWN: &str = ", which undoes nothing here but what a record left unread proves to \
    keep for this stop, which a look undoes once it reads unless another stop with \
    something read as kept of what it pauses here stands or is unread: whatever else its press \
    froze, ";

/// What a look says of a stop whose record it couldn't read while
/// something is kept of what it pauses, after why its record went
/// unread.
const SOME_KEPT: &str = "; whether it stands is not known, so what it paused is left as it is: ";

/// What a look that didn't read whole what stops paused here says
/// last of a stop it tells as unread with nothing kept.
const BESIDE: &str = "; what stops paused here wasn't read whole at this look either, and a \
    record left unread may be this stop's own, so nothing is kept afresh for it until those \
    read too; told again hourly while it fails the same way, line 1 of at most 4 in the last \
    hour";

/// What is said once no stop's own record is left unread.
const READ: &str = "no stop's own record is left unread";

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
    let (state, here) = stopped(name);
    fs::remove_file(state.join(PAUSED)).expect("what it paused is taken away");
    (state, here)
}

#[test]
fn starts_refused_a_look_after_a_pause_was_kept_afresh_are_said_again_from_the_second() {
    let (state, mut here) = lost("lost-starts");
    let mut tending = Tending::default();
    let first = told(&mut tending, &plan(), &state, 2, &mut here);
    assert!(
        first.len() == 2 && first[0].starts_with(AFRESH) && first[1] == MISSED,
        "the look that keeps the pause afresh asks agents' starts, finds them \
         refused yet and refuses none: {first:#?}"
    );
    // Something lets them go before the next ask, and again before
    // the one after.
    here.held.clear();
    let later = told(&mut tending, &plan(), &state, 60_003, &mut here);
    here.held.clear();
    let again = told(&mut tending, &plan(), &state, 120_004, &mut here);
    here.held.clear();
    let long_after = told(&mut tending, &plan(), &state, 480_010, &mut here);
    assert_eq!(
        (
            later,
            again.len(),
            again
                .first()
                .map(|line| line.starts_with("<4>") && line.contains(" again, open")),
            long_after
        ),
        (
            vec!["refused agents' starts, open while a stop stands".to_owned()],
            1,
            Some(true),
            vec!["refused agents' starts again, open while a stop stands".to_owned()]
        ),
        "the first refusal a look makes under that pause comes a look after the \
         one that kept it, and is said as no more than that, the record of what \
         its press refused being gone; each after it is said refused again, a \
         minute on as a warning and minutes on plainly"
    );
    let _ = fs::remove_dir_all(&state);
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
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_minded_with_nothing_kept_whose_record_is_taken_away_has_each_end_said() {
    let (state, mut here) = lost("lost-taken-away");
    let mut tending = Tending::default();
    let mut look = |at: u64, here: &mut Machine| minded(&mut tending, &state, at, here);
    let way = state.join("paused/stop-all-1.new");
    fs::create_dir_all(&way).expect("a folder in the record's way");
    let unkept = look(2, &mut here);
    let record = state.join("stops/stop-all-1.json");
    fs::remove_file(&record).expect("the record taken away");
    fs::create_dir(&record).expect("a folder in its place");
    let unread = look(3, &mut here);
    // The way out its line names for a record that will never read,
    // with nothing in the way of keeping afresh any longer.
    fs::remove_dir(&record).expect("and the folder taken away");
    fs::remove_dir(&way).expect("the record's way is cleared");
    here.asked.clear();
    let gone = look(4, &mut here);
    let frozen = |unit: &str, here: &mut Machine| here.unit(unit).is_some_and(|unit| unit.frozen);
    let stays = [
        frozen("jobs.service", &mut here),
        frozen("work-9-9.scope", &mut here),
    ];
    assert!(
        unkept.len() == 1
            && unread.len() == 1
            && unread[0].ends_with(NONE_KEPT)
            && gone == [KEPT, READ]
            && here.asked.is_empty()
            && !state.join(PAUSED).exists()
            && stays == [true, false]
            && here.timers.is_empty(),
        "a stop told unread with nothing kept, whose record a hand then takes \
         away, stands no longer: the look that finds it gone says each end, of \
         what couldn't be kept and of the record unread; able to keep afresh \
         now, it keeps nothing and asks nothing of the machine, so, as the line \
         said, what the press froze is frozen still and the timers it stopped \
         are stopped, and work started since runs: {unkept:#?} {unread:#?} \
         {gone:#?} {stays:?} {:?} {:?}",
        here.asked,
        here.timers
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
            && unread[1].contains(SOME_KEPT),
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
            && unkept[0].starts_with(&format!(
                "<4>couldn't keep afresh what a stop said here pauses, nothing being kept \
                 of it: its record, {kept}, gives an empty id, "
            ))
            && unread.len() == 1
            && unread[0].starts_with(&format!(
                "<4>couldn't read the record of a stop with no id to go by, {kept}: "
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
    // The mend the line names: the record gives no id, so it goes by
    // its file's name.
    let mut mended = said;
    let nameless = mended
        .as_object_mut()
        .and_then(|fields| fields.remove("id"));
    fs::write(stops.join("unnamed.json"), mended.to_string()).expect("the record mended");
    let kept = look(5, &mut here);
    let first = "<4>nothing was kept of what the stop unnamed paused here (";
    assert!(
        nameless.is_some()
            && kept.first().is_some_and(|line| line.starts_with(first))
            && kept.iter().any(|line| line == KEPT)
            && kept.iter().any(|line| line == READ),
        "once the record gives no id the stop goes by its file's name, what it \
         pauses is kept afresh under that, and both ends are said: {kept:#?}"
    );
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

#[test]
fn a_stop_minded_with_nothing_kept_is_minded_no_longer_once_a_look_reads_it_resumed() {
    let (state, mut here) = lost("lost-minded-resumed");
    let mut tending = Tending::default();
    let mut look = |at: u64, here: &mut Machine| minded(&mut tending, &state, at, here);
    let way = state.join("paused/stop-all-1.new");
    fs::create_dir_all(&way).expect("a folder in the record's way");
    let unkept = look(2, &mut here);
    let swapped = Swapped::of(&state, "stops/stop-all-1.json");
    let unread = look(3, &mut here);
    drop(swapped);
    resumed(&state, 4);
    let over = look(4, &mut here);
    let swapped = Swapped::of(&state, "stops/stop-all-1.json");
    let after = look(5, &mut here);
    assert!(
        unkept.len() == 1
            && unread.len() == 1
            && unread[0].ends_with(NONE_KEPT)
            && over == [KEPT, READ]
            && after.is_empty(),
        "a stop minded with nothing kept, unread and then read as resumed, has both \
         ends said by the look that reads it, and is minded no longer: its record \
         unread after that is told to nobody: {unkept:#?} {unread:#?} {over:#?} \
         {after:#?}"
    );
    drop(swapped);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn what_couldnt_be_kept_afresh_has_no_end_said_while_a_stop_told_unread_is_unread_still() {
    let (state, mut here) = lost("lost-handed");
    let mut tending = Tending::default();
    let mut look = |at: u64, here: &mut Machine| minded(&mut tending, &state, at, here);
    let way = state.join("paused/stop-all-1.new");
    fs::create_dir_all(&way).expect("a folder in the record's way");
    let unkept = look(2, &mut here);
    let swapped = Swapped::of(&state, "stops/stop-all-1.json");
    let unread = look(3, &mut here);
    // What the stop paused turns up, by a hand's work, and is taken
    // away again, the stop's record unread all the while.
    let pause = r#"{"id": "stop-all-1", "undone": null}"#;
    fs::write(state.join(PAUSED), pause).expect("what the stop paused, by a hand");
    let handed = look(4, &mut here);
    fs::remove_file(state.join(PAUSED)).expect("what it paused is taken away again");
    let taken = look(5, &mut here);
    // An hour past its first telling, so the same words are told.
    let hour = 3_600_000;
    let later = look(hour + 5, &mut here);
    assert!(
        unkept.len() == 1
            && unread.len() == 1
            && unread[0].ends_with(NONE_KEPT)
            && handed.len() == 1
            && handed[0].starts_with(UNREAD)
            && handed[0].contains(SOME_KEPT)
            && taken.is_empty()
            && later == unread,
        "a stop told unread with nothing kept is told as any stop's once a look \
         reads something kept for it; with that taken away the stop is unread still \
         and may stand with nothing kept, so the look after says no end of what \
         couldn't be kept, nor of the record, and the stop is minded still: an \
         hour on it is told again with nothing kept, in the words told before: \
         {unkept:#?} {unread:#?} {handed:#?} {taken:#?} {later:#?}"
    );
    drop(swapped);
    let read = look(hour + 6, &mut here);
    fs::remove_dir(&way).expect("the record's way is cleared");
    let kept = look(hour + 7, &mut here);
    assert!(
        read.len() == 2
            && read[0] == READ
            && read[1].starts_with(UNKEPT)
            && kept.len() == 3
            && kept[0].starts_with(AFRESH)
            && kept[2] == KEPT,
        "the look that reads the stop says so and finds nothing kept still, which \
         it tells again, its hour past, and the one that can keep it says that \
         failing over: {read:#?} {kept:#?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_unread_beside_a_pause_unread_is_told_the_pause_may_be_its_own() {
    let (state, mut here) = stopped("lost-own-torn");
    let mut tending = Tending::default();
    let mut look = |at: u64, here: &mut Machine| minded(&mut tending, &state, at, here);
    let whole = fs::read(state.join(PAUSED)).expect("what the stop paused");
    fs::write(state.join(PAUSED), "{").expect("what the stop paused, torn");
    let untried = look(2, &mut here);
    let record = state.join("stops/stop-all-1.json");
    fs::remove_file(&record).expect("the record taken away");
    fs::create_dir(&record).expect("a folder in its place");
    let unread = look(3, &mut here);
    assert!(
        untried.len() == 1
            && untried[0].starts_with("<4>couldn't read what a stop paused here (")
            && unread.len() == 1
            && unread[0].starts_with(UNREAD)
            && unread[0].contains(OWN)
            && unread[0].ends_with(BESIDE),
        "a stop whose own pause is what went unread is minded as one with nothing \
         read as kept; its record unread after is told so, with that a record left \
         unread may be its own, what the wait rests on, and what taking the stop's \
         record away then undoes: {untried:#?} {unread:#?}"
    );
    // The way out that line names, and then the pause it couldn't read.
    fs::remove_dir(&record).expect("and the folder taken away");
    here.asked.clear();
    let gone = look(4, &mut here);
    let held = here.asked.clone();
    fs::write(state.join(PAUSED), whole).expect("what the stop paused, whole again");
    let read = look(5, &mut here);
    assert!(
        held.is_empty()
            && gone == [READ]
            && asked_with(&here, " thaw ").len() == 1
            && here.timers.len() == 2
            && asked_with(&here, "machine=mac").is_empty()
            && read.len() == 2
            && read[0] == "no record of what a stop paused here is left unread"
            && read[1].starts_with("<4>resuming every session on here; mac (for stop-all-1) ")
            && read[1].contains("nothing here can ask a resume there"),
        "the stop's record taken away, the look that still can't read the pause \
         undoes nothing and says only that no stop's record is left unread, and \
         the one that reads it as this stop's own undoes it, as the line said: \
         work is thawed and the timers started here, and the Mac its press \
         reached is asked nothing and said to hold on: {gone:#?} {held:?} \
         {read:#?} {:?} {:?}",
        here.asked,
        here.timers
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_held_through_another_file_is_told_of_no_longer_and_its_end_waits_for_that_file() {
    let (state, mut here) = lost("lost-copied");
    let mut tending = Tending::default();
    let mut look = |at: u64, here: &mut Machine| minded(&mut tending, &state, at, here);
    let stops = state.join("stops");
    fs::copy(stops.join("stop-all-1.json"), stops.join("copy.json")).expect("a hand's copy");
    let way = state.join("paused/stop-all-1.new");
    fs::create_dir_all(&way).expect("a folder in the record's way");
    let unkept = look(2, &mut here);
    let swapped = Swapped::of(&state, "stops/copy.json");
    let unread = look(3, &mut here);
    fs::remove_dir(&way).expect("the record's way is cleared");
    let kept = look(4, &mut here);
    drop(swapped);
    let read = look(5, &mut here);
    assert!(
        unkept.len() == 1
            && unkept[0].starts_with(UNKEPT)
            && unread.is_empty()
            && kept.len() == 2
            && kept[0].starts_with(AFRESH)
            && kept[1] == MISSED
            && read == [KEPT],
        "a stop two files give, minded by each with nothing kept, is told once; the \
         one file unread is not told as a stop no look holds anything for at a look \
         that read the stop through the other, whether that left it unkept again or \
         kept it afresh and held by it; and no end is said while that file is \
         unread, only once it reads: {unkept:#?} {unread:#?} {kept:#?} {read:#?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_record_taken_away_is_undone_past_a_stop_a_look_holds_nothing_for_and_no_other() {
    // What a look reads of what the second stop pauses here: it kept,
    // or what the look says of it where it reads nothing kept.
    let rows = [
        ("away-beside-kept", None),
        (
            "away-beside-unkept",
            Some("until it is kept no look pauses agents' work or timers here for the stop"),
        ),
        (
            "away-beside-torn",
            Some("no look holds for that stop or undoes what it paused"),
        ),
        ("away-beside-afresh", None),
    ];
    for (name, says) in rows {
        let (state, mut here) = stopped(name);
        pause::stop(&plan(), &state, "stop-all-2", "here", 2, &mut here).expect("stops again");
        let second = state.join("paused/stop-all-2.json");
        if name.ends_with("unkept") {
            // Nothing is kept of it, and a folder in the way keeps a
            // look from keeping it afresh.
            fs::remove_file(&second).expect("its pause is lost");
            fs::create_dir_all(state.join("paused/stop-all-2.new")).expect("a folder in the way");
        } else if name.ends_with("torn") {
            fs::write(&second, "{").expect("its pause is torn");
        } else if name.ends_with("afresh") {
            // Nothing is kept of it, and this look keeps it afresh.
            fs::remove_file(&second).expect("its pause is lost");
        }
        fs::remove_file(state.join("stops/stop-all-1.json")).expect("the first's record goes");
        let looked = tended(&plan(), &state, 3, &mut here);
        let undone: Vec<&str> = looked.took.iter().map(|one| one.0.as_str()).collect();
        let wanted = if says.is_none() {
            vec![]
        } else {
            vec!["stop-all-1"]
        };
        let said = says.is_none_or(|says| whys(&looked).iter().any(|why| why.contains(says)));
        let afresh = usize::from(name.ends_with("afresh"));
        let held: &[&str] = if says.is_none() { &["stop-all-2"] } else { &[] };
        assert_eq!(
            (undone, asked_with(&here, "thaw").is_empty(), said),
            (wanted, says.is_none(), true),
            "what a look undoes of a record taken away waits while another stop \
             stands with something read as kept of what it pauses here, as the line \
             of a record unread says, or kept afresh by this look, which the \
             look's own line of what it kept tells; past \
             one that stands with nothing kept, which no look could keep afresh, \
             and past one whose pause is there and doesn't read, it is undone at \
             once: no look holds anything here for such a stop, as the line told \
             of it at that look says, row {name}: {looked:?}"
        );
        let stood: Vec<&str> = looked.stood.iter().map(String::as_str).collect();
        let fresh = |line: &&String| {
            line.contains("what the stop stop-all-2 paused here (")
                && line.contains("), so it is kept afresh from this look, ")
        };
        let told = looked.afresh.iter().filter(fresh).count();
        assert_eq!(
            (looked.skipped, stood.as_slice(), looked.afresh.len(), told),
            (false, held, afresh, afresh),
            "and the look had its turn in each row, held by the second stop only \
             where it read something kept of what that pauses here, and kept that \
             afresh, telling it as kept afresh from this look, in the one row \
             that has it lost with nothing in the way, row {name}: {looked:?}"
        );
        let _ = fs::remove_dir_all(&state);
    }
}
