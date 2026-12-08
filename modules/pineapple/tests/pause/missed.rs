//! What a look says of agents' work and timers a stop couldn't list.
//! Those ran at the stop or started since, and a look can't tell which,
//! so it names them apart from what did start since, until a look has
//! listed them whole and written that down.

use std::fs;
use std::path::{Path, PathBuf};

use pineapple::pause::{self, Runs, Tending};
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
fn stopped_refusing(name: &str, refusing: &'static str) -> (PathBuf, Machine) {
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

/// A machine that keeps what the stop's record held when the first
/// thing was asked of it.
struct Early {
    machine: Machine,
    record: PathBuf,
    held: Option<String>,
}

impl Runs for Early {
    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String> {
        if self.held.is_none() {
            self.held = fs::read_to_string(&self.record).ok();
        }
        self.machine.run(program, args)
    }
}

#[test]
fn a_stop_cut_off_before_it_lists_leaves_a_record_that_says_it_listed_neither() {
    let state = scratch("missed-cut-off");
    let record = state.join("paused/stop-all-1.json");
    let mut early = Early {
        machine: machine(),
        record: record.clone(),
        held: None,
    };
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut early).expect("stops");
    assert_eq!(
        unlisted(&state),
        Value::Null,
        "a stop that went on to list both says neither went unlisted"
    );
    let first = early.held.expect("the record as written before any ask");
    fs::write(&record, first).expect("the record as a stop cut off there leaves it");
    assert_eq!(
        unlisted(&state),
        value!(["timers", "work"]),
        "the record a stop writes before it lists anything says it listed neither"
    );
    let mut here = machine();
    let look = tended(&plan(), &state, 2, &mut here);
    let mut all = work();
    all.extend(["cadence.timer".to_owned(), "cadence-day.timer".to_owned()]);
    assert_eq!(
        (&look.missed, &look.froze, unlisted(&state)),
        (&all, &Vec::new(), Value::Null),
        "so the look after a stop cut off there names all it pauses as what the stop \
         couldn't list, and none as started since"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_failed_note_is_worded_by_whether_any_of_whats_new_may_have_run_at_the_stop() {
    let state = scratch("missed-note-worded");
    let mut here = machine();
    here.timers.clear();
    here.refusing = Some("--type=timer");
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.refusing = None;
    let way = state.join("paused/stop-all-1.new");
    fs::create_dir_all(&way).expect("a folder in the record's way");
    here.units.push(running("work-9-9.scope", "jobs.slice"));
    let look = tended(&plan(), &state, 2, &mut here);
    let told = whys(&look);
    assert!(
        told.len() == 1
            && told[0].starts_with(
                "couldn't note agents' work or timers started since the stop, so they run on"
            ),
        "work new to a stop that listed agents' work did start since, though the stop \
         couldn't list their timers: {told:?}"
    );
    here.timers.push("pain-hear.timer".to_owned());
    let look = tended(&plan(), &state, 3, &mut here);
    let told = whys(&look);
    assert!(
        told.len() == 1
            && told[0].starts_with(
                "couldn't note agents' work or timers the stop couldn't list, or started \
                 since it, so they run on"
            ),
        "with a timer among what is new, some of it may have run at the stop: {told:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_look_that_cant_list_work_says_what_the_stop_couldnt_list_runs_on_too() {
    for (name, refusal, and) in [
        ("refused", None, ""),
        (
            "unanswered",
            Some("no answer in 6 s"),
            ", and what the stop froze isn't frozen again while systemd doesn't answer",
        ),
    ] {
        let state = scratch(&format!("missed-unlisted-again-{name}"));
        let mut here = machine();
        here.refusing = Some("--user show");
        pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
        here.refusing = None;
        // A look shown only a part notes the work in it: the record
        // then names some, and says still that work went unlisted.
        let mut noted = json(&state.join("paused/stop-all-1.json"));
        noted["froze"] = value!(["jobs.service"]);
        fs::write(state.join("paused/stop-all-1.json"), noted.to_string()).expect("noted");
        here.refusal = refusal;
        here.refusing = Some("--type=service,scope");
        let look = tended(&plan(), &state, 2, &mut here);
        let told = whys(&look);
        let so = format!(
            ", so any the stop couldn't list, or started since it, runs on{and}; it is \
             listed again at each look"
        );
        assert!(
            told.len() == 1
                && told[0].starts_with("couldn't list agents' work: ")
                && told[0].ends_with(&so),
            "a look that can't list agents' work, under a record that names some and \
             says the stop couldn't list it whole, says that what the stop couldn't \
             list runs on, not only what started since: {told:?}"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn a_look_that_cant_list_timers_the_stop_listed_says_only_those_started_since_run_on() {
    let (state, mut here) = stopped_refusing("missed-timers-listed", "--user show");
    here.refusing = Some("--type=timer");
    let look = tended(&plan(), &state, 2, &mut here);
    assert_eq!(
        whys(&look),
        [
            "couldn't list agents' timers: refused here, so any started since the stop \
          runs on; they are listed again at each look"
        ],
        "the stop listed agents' timers, though not their work, so a look that can't \
         list them leaves running only those started since"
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
    assert_eq!(
        Tending::default().lines(&look, 3),
        [
            "paused agents' work started since: work-9-9.scope".to_owned(),
            format!(
                "paused agents' work a stop couldn't list, or started since: {}",
                work().join(", ")
            )
        ],
        "and with two stops standing the journal is told it as of one of them, not as \
         of the stop, which would read as either"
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
