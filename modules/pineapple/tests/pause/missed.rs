//! What a look says of agents' work and timers a stop couldn't list.
//! Those ran at the stop or started since, and a look can't tell which,
//! so it names them apart from what did start since, until a look has
//! listed them whole and written that down.

use std::fs;
use std::path::Path;

use pineapple::pause::{self, Tending};
use serde_json::{Value, json as value};

use super::standing::{tended, whys};
use super::{FROZEN, Machine, json, machine, plan, running, scratch};

/// What the record of the one stop says it couldn't list whole.
fn unlisted(state: &Path) -> Value {
    let record = json(&state.join("paused/stop-all-1.json"));
    record.get("unlisted").cloned().unwrap_or(Value::Null)
}

/// A stop on [`machine`] while it refuses whatever `refusing` names,
/// which it takes again once the stop is done.
fn stopped_refusing(name: &str, refusing: &'static str) -> (std::path::PathBuf, Machine) {
    let state = scratch(name);
    let mut here = machine();
    here.refusing = Some(refusing);
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.refusing = None;
    (state, here)
}

/// Each of [`FROZEN`] by name.
fn work() -> Vec<String> {
    FROZEN.split(' ').map(str::to_owned).collect()
}

#[test]
fn work_a_stop_couldnt_list_isnt_told_as_started_since() {
    let (state, mut here) = stopped_refusing("missed-work", "--user show");
    assert_eq!(
        unlisted(&state),
        value!(["work"]),
        "the stop's record says it couldn't list agents' work"
    );
    let look = tended(&plan(), &state, 2, &mut here);
    assert_eq!(
        (&look.missed, &look.froze, whys(&look).len()),
        (&work(), &Vec::new(), 0),
        "the look that lists it freezes it all, and names none of it as started since \
         the stop, which it can't know"
    );
    assert_eq!(
        Tending::default().lines(&look, 2),
        [format!(
            "paused agents' work the stop couldn't list, or started since: {}",
            work().join(", ")
        )],
        "and the journal is told which it may be"
    );
    assert_eq!(
        unlisted(&state),
        Value::Null,
        "the record no longer says so, a look having listed it whole"
    );
    here.units.push(running("work-9-9.scope", "jobs.slice"));
    let look = tended(&plan(), &state, 3, &mut here);
    assert_eq!(
        (&look.missed, &look.froze),
        (&Vec::new(), &vec!["work-9-9.scope".to_owned()]),
        "so work a later look finds did start since"
    );
    assert_eq!(
        Tending::default().lines(&look, 3),
        ["paused agents' work started since: work-9-9.scope"],
        "and is told as that"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn timers_a_stop_couldnt_list_are_told_apart_from_work_started_since() {
    let (state, mut here) = stopped_refusing("missed-timers", "--type=timer");
    assert_eq!(
        unlisted(&state),
        value!(["timers"]),
        "the stop's record says it couldn't list agents' timers, and not their work, \
         which it listed"
    );
    here.units.push(running("work-9-9.scope", "jobs.slice"));
    let look = tended(&plan(), &state, 2, &mut here);
    let timers = vec!["cadence.timer".to_owned(), "cadence-day.timer".to_owned()];
    assert_eq!(
        (&look.missed, &look.froze),
        (&timers, &vec!["work-9-9.scope".to_owned()]),
        "the look stops the timers the stop couldn't list, apart from the work that \
         started since, which the stop did list"
    );
    assert_eq!(
        Tending::default().lines(&look, 2),
        [
            "paused agents' work started since: work-9-9.scope",
            "paused agents' work the stop couldn't list, or started since: cadence.timer, \
             cadence-day.timer"
        ],
        "and the journal is told each"
    );
    assert_eq!(
        unlisted(&state),
        Value::Null,
        "the record no longer says so"
    );
    here.timers.push("pain-hear.timer".to_owned());
    let look = tended(&plan(), &state, 3, &mut here);
    assert_eq!(
        (&look.missed, &look.froze),
        (&Vec::new(), &vec!["pain-hear.timer".to_owned()]),
        "so a timer a later look finds did start since"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn each_of_work_and_timers_stays_unlisted_until_a_look_lists_it() {
    let (state, mut here) = stopped_refusing("missed-both", "list-units");
    assert_eq!(
        unlisted(&state),
        value!(["timers", "work"]),
        "the stop's record says it could list neither"
    );
    here.refusing = Some("--type=timer");
    let look = tended(&plan(), &state, 2, &mut here);
    assert_eq!(
        (&look.missed, &look.froze, unlisted(&state)),
        (&work(), &Vec::new(), value!(["timers"])),
        "a look that lists the work alone freezes it, and the record still says the \
         timers went unlisted"
    );
    here.refusing = Some("--type=service,scope");
    here.units.push(running("work-9-9.scope", "jobs.slice"));
    let look = tended(&plan(), &state, 3, &mut here);
    let timers = vec!["cadence.timer".to_owned(), "cadence-day.timer".to_owned()];
    assert_eq!(
        (&look.missed, &look.froze, unlisted(&state)),
        (&timers, &Vec::new(), Value::Null),
        "a look that lists the timers alone stops them, and the record says neither"
    );
    here.refusing = None;
    let look = tended(&plan(), &state, 4, &mut here);
    assert_eq!(
        (&look.missed, &look.froze),
        (&Vec::new(), &vec!["work-9-9.scope".to_owned()]),
        "so the work found once its list answers again did start since"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_look_that_cant_write_the_record_leaves_it_saying_what_went_unlisted() {
    let (state, mut here) = stopped_refusing("missed-unwritten", "--user show");
    let way = state.join("paused/stop-all-1.new");
    fs::create_dir_all(&way).expect("a folder in the record's way");
    let look = tended(&plan(), &state, 2, &mut here);
    assert_eq!(
        (&look.missed, &look.froze, unlisted(&state)),
        (&Vec::new(), &Vec::new(), value!(["work"])),
        "a look that can't note the work it lists freezes none, and the record still \
         says the work went unlisted"
    );
    let told = whys(&look);
    assert!(
        told.len() == 1
            && told[0].starts_with(
                "couldn't note agents' work or timers the stop couldn't list, or started \
                 since it, so they run on, as a pause nothing wrote down is one no resume \
                 undoes: "
            ),
        "and it says so in words that don't say the work started since the stop, \
         which it can't know: {told:?}"
    );
    fs::remove_dir(&way).expect("the way cleared");
    let look = tended(&plan(), &state, 3, &mut here);
    assert_eq!(
        (&look.missed, &look.froze, unlisted(&state)),
        (&work(), &Vec::new(), Value::Null),
        "so the look that can names it as what the stop couldn't list"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_look_with_nothing_new_to_note_tells_nothing_where_it_cant_write_the_record() {
    let state = scratch("missed-nothing-new");
    let mut here = machine();
    here.timers.clear();
    here.refusing = Some("--type=timer");
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.refusing = None;
    let way = state.join("paused/stop-all-1.new");
    fs::create_dir_all(&way).expect("a folder in the record's way");
    let look = tended(&plan(), &state, 2, &mut here);
    assert_eq!(
        (whys(&look), unlisted(&state)),
        (Vec::new(), value!(["timers"])),
        "a look that lists the timers and finds none has nothing running on for want \
         of a note, so tells nothing, and the record says what it did"
    );
    fs::remove_dir(&way).expect("the way cleared");
    let look = tended(&plan(), &state, 3, &mut here);
    assert_eq!(
        (whys(&look), &look.missed, unlisted(&state)),
        (Vec::new(), &Vec::new(), Value::Null),
        "and the look that can write it strikes that out, though it found nothing"
    );
    here.timers.push("pain-hear.timer".to_owned());
    let look = tended(&plan(), &state, 4, &mut here);
    assert_eq!(
        (&look.missed, &look.froze),
        (&Vec::new(), &vec!["pain-hear.timer".to_owned()]),
        "so a timer found after did start since"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn work_new_to_two_stops_is_named_once_as_started_since_the_one_that_listed() {
    let state = scratch("missed-two-stops");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        unlisted(&state),
        Value::Null,
        "the record of a stop that listed both says nothing of either unlisted"
    );
    here.refusing = Some("--user show");
    pause::stop(&plan(), &state, "stop-all-2", "here", 2, &mut here).expect("stops again");
    here.refusing = None;
    here.units.push(running("work-9-9.scope", "jobs.slice"));
    let look = tended(&plan(), &state, 3, &mut here);
    assert_eq!(
        (&look.froze, &look.missed),
        (&vec!["work-9-9.scope".to_owned()], &work()),
        "work new to both stops started since the one that listed agents' work, and \
         is named as that alone; what the first froze is new to the second's record, \
         which couldn't list it"
    );
    let _ = fs::remove_dir_all(&state);
    let state = scratch("missed-by-two-stops");
    let mut here = machine();
    here.refusing = Some("--user show");
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    pause::stop(&plan(), &state, "stop-all-2", "here", 2, &mut here).expect("stops again");
    here.refusing = None;
    let look = tended(&plan(), &state, 3, &mut here);
    assert_eq!(
        (&look.missed, &look.froze),
        (&work(), &Vec::new()),
        "work neither of two stops could list is named once"
    );
    let _ = fs::remove_dir_all(&state);
}
