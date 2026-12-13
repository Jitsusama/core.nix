//! What a stop leaves, and says it leaves, where it fails once its own
//! record is kept: the stop stands, and a look holds for it once what
//! it pauses here is written down, by the press or by a look after.

use std::fs;

use pineapple::pause;

use super::ahead::Peeking;
use super::standing::tended;
use super::{FROZEN, asked_with, json, machine, plan, resumed, scratch};

#[test]
fn a_stop_that_cant_write_down_what_it_pauses_here_fails_with_none_of_it_done() {
    let state = scratch("stood-noted");
    let mut here = Peeking {
        machine: machine(),
        record: state.join("paused/stop-all-1.json"),
        held: Vec::new(),
        blocked_at: Some("list-units"),
        cleared_at: None,
    };
    assert_eq!(
        pause::unwritten(&state, "stop-all-1"),
        "couldn't write the stop",
        "a stop with no record of its own is told as one that couldn't be written"
    );
    let stop = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here);
    let done = |words: &str| asked_with(&here.machine, words);
    assert_eq!(
        (
            stop.is_err(),
            done("--user stop "),
            done(" freeze "),
            done("mycelium ")
        ),
        (true, Vec::new(), Vec::new(), Vec::new()),
        "a stop whose record can't name what it pauses here fails before it stops, \
         freezes or asks a thing: {stop:?}, {:?}",
        here.machine.asked
    );
    let why = stop.expect_err("the stop fails").to_string();
    assert!(
        why.contains(
            "the stop itself is written and stands with nothing stopped or frozen and \
             agents' starts not refused, so sessions park, and each look freezes agents' \
             work once it can write that down and, from a minute after the stop, asks to \
             refuse the starts mycelium lists open, but no other machine was asked to \
             stop: a later look asks each, one that takes the stop by a run only once \
             that can be written down, until pineapple resume all ends it, and a stop \
             said again before then is told only that this one stands"
        ),
        "the failure says what it leaves standing: {why}"
    );
    assert_eq!(
        (
            pause::stands(&state).as_deref(),
            pause::unwritten(&state, "stop-all-1"),
            pause::unwritten(&state, "stop-all-9")
        ),
        (
            Some("stop-all-1"),
            "the stop stands, but not all of it was written",
            "couldn't write the stop"
        ),
        "the stop it failed to write what it pauses for stands, as it said, so a stop \
         said again is answered as standing already, and its failure is told as one \
         that stands; another that kept no record of its own beside it is told as one \
         that couldn't be written"
    );
    fs::remove_dir(state.join("paused/stop-all-1.new")).expect("the record's way is cleared");
    let look = tended(&plan(), &state, 2, &mut here.machine);
    assert_eq!(
        (
            asked_with(&here.machine, " freeze ").len(),
            asked_with(&here.machine, "mycelium ")
        ),
        (1, Vec::new()),
        "a look that can write freezes agents' work, as it said, and inside the \
         stop's minute asks nothing of starts or of another machine: {look:?}"
    );
    let look = tended(&plan(), &state, 60_001, &mut here.machine);
    assert_eq!(
        asked_with(&here.machine, "mycelium "),
        ["mycelium starts list", "mycelium starts stop"],
        "a look a minute after the stop refuses agents' starts, as it said, and still \
         asks no other machine: {look:?}"
    );
    resumed(&state, 60_002);
    tended(&plan(), &state, 60_003, &mut here.machine);
    assert_eq!(
        (
            pause::stands(&state),
            asked_with(&here.machine, " thaw "),
            asked_with(&here.machine, "machine=mac")
        ),
        (
            None,
            vec![format!("systemctl --user thaw -- {FROZEN}")],
            Vec::new()
        ),
        "and a resume ends it: the work the look froze is let go, and its look asks \
         no other machine either, as none did before it"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_that_never_wrote_what_it_pauses_says_it_stands_and_the_look_that_can_holds_it() {
    let state = scratch("stood-unnoted");
    let way = state.join("paused/stop-all-1.new");
    fs::create_dir_all(&way).expect("a folder in the record's way");
    let mut here = machine();
    let stop = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here);
    let why = stop.expect_err("the stop fails").to_string();
    assert!(
        why.contains(
            "the stop itself is written and stands with nothing stopped or frozen and \
             agents' starts not refused, so sessions park, and each look tries to write \
             that down, and from the one that can freezes agents' work and asks to \
             refuse the starts mycelium lists open, but no other machine was asked to \
             stop: a later look asks each, one that takes the stop by a run only once \
             that is written down, until pineapple resume all ends it; a stop said \
             again before a look has written that down stands beside this one, and \
             after is told only that this one stands"
        ),
        "the failure says what it leaves standing: {why}"
    );
    let standing = || {
        let stops = pineapple::resume::standing(&state.join("stops"));
        stops.into_iter().map(|stop| stop.id).collect::<Vec<_>>()
    };
    assert_eq!(
        (
            standing(),
            pause::stands(&state),
            pause::unwritten(&state, "stop-all-1"),
            here.asked.len()
        ),
        (
            vec!["stop-all-1".to_owned()],
            None,
            "the stop stands, but not all of it was written",
            0
        ),
        "its own record stands and its failure is told so, nothing says a stop on \
         everything does, and nothing was asked: {:?}",
        here.asked
    );
    let look = tended(&plan(), &state, 2, &mut here);
    let whats: Vec<&str> = look.unheld.iter().map(|one| one.what.as_str()).collect();
    assert_eq!(
        (look.skipped, whats, &look.afresh, &here.asked),
        (false, vec!["pause kept afresh"], &Vec::new(), &Vec::new()),
        "a look that can't write it down either says so, and freezes or refuses \
         nothing for the stop: {look:?}"
    );
    pause::stop(&plan(), &state, "stop-all-2", "here", 3, &mut here).expect("it stops");
    assert_eq!(
        (
            asked_with(&here, " freeze ").len(),
            asked_with(&here, "mycelium starts stop").len(),
            !asked_with(&here, "machine=mac").is_empty(),
            standing().len()
        ),
        (1, 1, true, 2),
        "a stop said again before a look has written that down freezes, refuses \
         agents' starts and asks the other machine, and both stand: {:?}",
        here.asked
    );
    fs::remove_dir(&way).expect("the record's way is cleared");
    let look = tended(&plan(), &state, 4, &mut here);
    let kept = look.afresh.iter().map(|told| &told[..56]);
    assert_eq!(
        (
            kept.collect::<Vec<_>>(),
            look.unheld.len(),
            &look.stood,
            asked_with(&here, " freeze ").len(),
            asked_with(&here, "mycelium ")
        ),
        (
            vec!["nothing was kept of what the stop stop-all-1 paused here"],
            0,
            &standing(),
            2,
            vec!["mycelium starts list".to_owned()]
        ),
        "the look that can write it down keeps it afresh and says so, then holds for \
         each stop: agents' work is frozen again for both, and their starts are \
         asked at once for the first, which finds them refused: {look:?}"
    );
    resumed(&state, 60_003);
    tended(&plan(), &state, 60_004, &mut here);
    let thawed = format!("systemctl --user thaw -- {FROZEN}");
    assert_eq!(
        (standing(), asked_with(&here, " thaw ")),
        (Vec::<String>::new(), vec![thawed.clone(), thawed]),
        "a resume ends each, and each one's undo lets go the work its look froze"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_look_that_keeps_a_pause_afresh_stops_and_refuses_what_it_finds_for_the_resume_to_undo() {
    let state = scratch("stood-held");
    let way = state.join("paused/stop-all-1.new");
    fs::create_dir_all(&way).expect("a folder in the record's way");
    let mut here = machine();
    let stop = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here);
    fs::remove_dir(&way).expect("the record's way is cleared");
    let look = tended(&plan(), &state, 2, &mut here);
    let kept = json(&state.join("paused/stop-all-1.json"));
    assert_eq!(
        (
            stop.is_err(),
            look.afresh.len(),
            asked_with(&here, "--user stop "),
            asked_with(&here, " freeze "),
            asked_with(&here, "mycelium "),
            &kept["timers"],
            &kept["starts"]
        ),
        (
            true,
            1,
            vec!["systemctl --user stop -- cadence.timer cadence-day.timer".to_owned()],
            vec![format!("systemctl --user freeze -- {FROZEN}")],
            vec![
                "mycelium starts list".to_owned(),
                "mycelium starts stop".to_owned()
            ],
            &serde_json::json!(["cadence.timer", "cadence-day.timer"]),
            &serde_json::json!([""])
        ),
        "a press that failed before its first note stopped, froze and refused \
         nothing; the look that keeps what it pauses afresh stops agents' timers \
         it finds running, freezes their work and asks their starts refused, and \
         notes each: {look:?} {kept:#}"
    );
    resumed(&state, 3);
    tended(&plan(), &state, 4, &mut here);
    assert_eq!(
        (
            asked_with(&here, "--user start "),
            asked_with(&here, " thaw "),
            asked_with(&here, "mycelium starts resume")
        ),
        (
            vec!["systemctl --user start -- cadence.timer cadence-day.timer".to_owned()],
            vec![format!("systemctl --user thaw -- {FROZEN}")],
            vec!["mycelium starts resume".to_owned()]
        ),
        "and the stop's resume starts those timers, thaws that work and lets \
         those starts go: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}
