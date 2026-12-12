//! A machine the press's later road asked whose stop's records don't
//! say, once it has answered, whether the stop was resumed: one that
//! is there and can't be read, or a pause that isn't there or names
//! the stop no longer. It is told once, aside from the look's gives,
//! its waits set as its ask fared, and the road asks no machine of
//! that stop while the records read so.

use std::fs;
use std::path::Path;

use pineapple::pause::carry::{AGAIN_MS, Gift};

use super::super::{Machine, resumed, scratch};
use super::every::{ALL, keeps_at};
use super::later::{holding, pressed_alone};
use super::meanwhile::{Meanwhile, look_through, shut};
use super::{look, naming, runs_on};

/// How the line the journal is told once of `bare`, asked a stop
/// whose record here can't be read once it answers, opens where it
/// took the stop.
const HELD_THERE: &str = "<4>asked bare the stop stop-all-1, which it answered that it holds";

/// How that line opens where the ask failed.
const FAILED_THERE: &str = "<4>asked bare the stop stop-all-1, an ask that failed";

/// What that line closes with, however the records fail to say.
const ASKS_NONE: &str = ", and the press's road asks no machine of the stop while that is so";

/// What that line says next of the `record` that can't be read.
fn unread(record: &Path) -> String {
    format!(
        ", and couldn't note that: {} can't be read now{ASKS_NONE}",
        record.display()
    )
}

/// What it says next of the `pause` that named the machine as asked
/// and, by `how`, does so no longer.
fn lost(pause: &Path, how: &str) -> String {
    format!(
        ", and couldn't note that: what its press paused, {}, {how}, so no resume of the \
         stop has the machine to undo by it{ASKS_NONE}",
        pause.display()
    )
}

/// What it closes with of a machine whose node answered and whose
/// run then never ran.
const NEVER_RAN: &str = "; it failed so: couldn't stop there: mycelium: mac's mycelium is too old \
                         to run commands (exit status: 255); its node, asked first, said \
                         mycelium: no-folder: bare's node keeps no stops folder (exit status: 78)";

/// The fake machine doing `then` once, as the first run on `bare` is
/// asked of it.
fn doing<'a>(fake: Machine, then: impl FnOnce() + 'a) -> Meanwhile<'a> {
    Meanwhile {
        machine: fake,
        then: Some(Box::new(then)),
        rested: None,
    }
}

#[test]
fn a_record_that_cant_be_read_once_a_machine_answers_is_told_once_and_as_no_failed_give() {
    let rows = [
        ("paused", "pause", true, true, false),
        ("stops", "stop", true, true, false),
        ("paused", "pause-unopened", false, true, false),
        ("stops", "stop-unopened", false, false, false),
        ("stops", "stop-lock-had", true, false, false),
        ("paused", "pause-lock-had", true, false, false),
        ("stops", "stop-run-never-ran", true, false, true),
    ];
    for (folder, case, torn, shuts, fails) in rows {
        let state = scratch(&format!("node-unread-{case}"));
        let record = state.join(format!("{folder}/{ALL}.json"));
        let (mut fake, mut carrier) = pressed_alone(&state, 1);
        fake.unreached = fails.then_some("machine=bare");
        let mut here = doing(fake, || {
            if torn {
                fs::write(&record, "{").expect("the record torn");
            } else {
                // A folder in its place is there and can't be opened
                // as a record.
                fs::remove_file(&record).expect("the record gone");
                fs::create_dir(&record).expect("a folder in its place");
            }
            if shuts {
                shut(&state);
            }
        });
        let named = naming(&["bare"]);
        let minute = Some(1_000 + AGAIN_MS);
        let (line, waited) = if fails {
            (
                format!("{FAILED_THERE}{}{NEVER_RAN}", unread(&record)),
                (minute, minute),
            )
        } else {
            (format!("{HELD_THERE}{}", unread(&record)), (minute, None))
        };

        let gives = look_through(&mut carrier, &named, &state, 1_000, &mut here);
        let told = carrier.take_aside();
        let waits = (
            carrier.again_at("bare", Gift::Stop, ALL),
            carrier.again_at("bare", Gift::Stop, "another"),
        );
        let on = 1_000 + 2 * AGAIN_MS;
        let again = look_through(&mut carrier, &named, &state, on, &mut here);

        assert_eq!(
            (
                gives,
                told,
                waits,
                again,
                carrier.take_aside(),
                runs_on(&here.machine, "bare")
            ),
            (vec![], vec![line], waited, vec![], vec![], 1),
            "{case}: a record that is torn, or there and not to be opened, says \
             nothing of whether the stop was resumed, so it is told once by its path, \
             with the lock had or not and with how the ask fared, and as no give, failed or \
             not, at that look or the next: a failed one would say it is tried \
             again, and the machine is asked no run more while the record reads \
             so. Its waits are set as the ask fared, another stop's too where it \
             failed, and this stop alone waits the minute for a machine that took it"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn a_record_that_reads_again_within_the_minute_has_its_machine_asked_no_sooner() {
    for (case, seen_unread) in [("unseen", false), ("seen", true)] {
        let state = scratch(&format!("node-unread-reads-again-{case}"));
        let record = state.join(format!("stops/{ALL}.json"));
        let (fake, mut carrier) = pressed_alone(&state, 1);
        let whole = fs::read(&record).expect("the stop's record as pressed");
        let mut here = doing(fake, || {
            fs::write(&record, "{").expect("the record torn");
        });
        let named = naming(&["bare"]);
        look_through(&mut carrier, &named, &state, 1_000, &mut here);
        if seen_unread {
            look_through(&mut carrier, &named, &state, 6_000, &mut here);
        }
        fs::write(&record, &whole).expect("the record whole again");

        let soon = 1_000 + AGAIN_MS - 1;
        look_through(&mut carrier, &named, &state, soon, &mut here);
        let within = runs_on(&here.machine, "bare");
        look_through(&mut carrier, &named, &state, soon + 1, &mut here);

        assert_eq!(
            (within, runs_on(&here.machine, "bare")),
            (1, 2),
            "{case}: a record that reads again has its machine asked no sooner \
             than a minute on, as after a give that failed, and then at once, \
             whether or not a look saw the record unread in between"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn a_pause_that_cant_be_read_is_told_though_its_stop_was_resumed_meanwhile() {
    let state = scratch("node-unread-pause-resumed");
    let pause = state.join(format!("paused/{ALL}.json"));
    let (fake, mut carrier) = pressed_alone(&state, 1);
    let mut here = doing(fake, || {
        resumed(&state, 2_000);
        fs::write(&pause, "{").expect("the pause torn");
    });

    let gives = look_through(&mut carrier, &naming(&["bare"]), &state, 1_000, &mut here);

    assert_eq!(
        (gives, carrier.take_aside()),
        (vec![], vec![format!("{HELD_THERE}{}", unread(&pause))]),
        "the machine was named as asked in what the press paused, and a resume \
         undoes by that, so its going unread is told whatever the stop's own \
         record reads as"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_pause_that_names_the_machine_no_longer_once_it_answers_is_told_as_one_no_resume_undoes() {
    let gone = "is kept here no longer";
    let nameless = "names the stop no longer";
    let rows: [(&str, Option<&str>, &str); 4] = [
        ("gone", None, gone),
        ("no-id", Some(r#"{"at": 1, "machines": []}"#), nameless),
        (
            "anothers",
            Some(r#"{"id": "stop-all-2", "at": 1}"#),
            nameless,
        ),
        ("empty", Some("{}"), nameless),
    ];
    for (case, left, how) in rows {
        let state = scratch(&format!("node-unread-pause-{case}"));
        let pause = state.join(format!("paused/{ALL}.json"));
        let (fake, mut carrier) = pressed_alone(&state, 1);
        let mut here = doing(fake, || match left {
            Some(text) => fs::write(&pause, text).expect("the pause written over"),
            None => fs::remove_file(&pause).expect("the pause taken away"),
        });
        let named = naming(&["bare"]);

        let gives = look_through(&mut carrier, &named, &state, 1_000, &mut here);
        let told = carrier.take_aside();
        let on = 1_000 + 2 * AGAIN_MS;
        let again = look_through(&mut carrier, &named, &state, on, &mut here);

        assert_eq!(
            (
                gives,
                told,
                again,
                carrier.take_aside(),
                runs_on(&here.machine, "bare")
            ),
            (
                vec![],
                vec![format!("{HELD_THERE}{}", lost(&pause, how))],
                vec![],
                vec![],
                1
            ),
            "{case}: the press named the machine as asked in what it paused before \
             it asked, and a resume undoes by that, so a pause that isn't there or \
             names the stop no longer once the machine answers is told once by its \
             path, as no give, and the machine is asked no run more while it is so"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn a_record_that_is_no_object_once_a_machine_answers_is_told_as_one_that_cant_be_read() {
    for folder in ["stops", "paused"] {
        let state = scratch(&format!("node-unread-no-object-{folder}"));
        let record = state.join(format!("{folder}/{ALL}.json"));
        let (fake, mut carrier) = pressed_alone(&state, 1);
        let mut here = doing(fake, || {
            fs::write(&record, "[]").expect("the record written over");
        });

        let gives = look_through(&mut carrier, &naming(&["bare"]), &state, 1_000, &mut here);

        assert_eq!(
            (
                gives,
                carrier.take_aside(),
                holding(&state).contains(&"bare".to_owned())
            ),
            (
                vec![],
                vec![format!("{HELD_THERE}{}", unread(&record))],
                false
            ),
            "{folder}: a record that is JSON and no object is read as none wherever \
             stops are acted on, so here too: nothing is noted of the machine by \
             it, and it is told by its path as one that can't be read"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn a_pause_gone_under_a_stop_resumed_meanwhile_is_its_resumes_and_told_of_no_more() {
    let state = scratch("node-unread-pause-gone-resumed");
    let pause = state.join(format!("paused/{ALL}.json"));
    let (fake, mut carrier) = pressed_alone(&state, 1);
    let mut here = doing(fake, || {
        resumed(&state, 2_000);
        fs::remove_file(&pause).expect("the pause taken away");
    });

    let gives = look_through(&mut carrier, &naming(&["bare"]), &state, 1_000, &mut here);

    assert_eq!(
        (gives, carrier.take_aside()),
        (vec![], Vec::<String>::new()),
        "a stop resumed while the machine was asked is its resume's, which read \
         the pause as it undid by it: what became of the pause after is told of \
         no more, where nothing there can't be read"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_that_failed_before_and_takes_a_stop_gone_unread_waits_for_that_stop_alone() {
    let state = scratch("node-unread-after-a-failure");
    let record = state.join(format!("stops/{ALL}.json"));
    let (mut fake, mut carrier) = pressed_alone(&state, 1);
    fake.unreached = Some("machine=bare");
    let mut here = Meanwhile {
        machine: fake,
        then: None,
        rested: None,
    };
    let named = naming(&["bare"]);
    look_through(&mut carrier, &named, &state, 1_000, &mut here);
    let failed = carrier.again_at("bare", Gift::Stop, "another");
    here.machine.unreached = None;
    here.then = Some(Box::new(|| {
        fs::write(&record, "{").expect("the record torn");
    }));

    let on = 1_000 + AGAIN_MS;
    look_through(&mut carrier, &named, &state, on, &mut here);

    assert_eq!(
        (
            failed,
            carrier.again_at("bare", Gift::Stop, ALL),
            carrier.again_at("bare", Gift::Stop, "another")
        ),
        (Some(on), Some(on + AGAIN_MS), None),
        "a machine whose run failed waits as a machine; once it takes the stop it \
         waits as one no more, though the record went unread as it answered, and \
         that stop alone waits the minute for it"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_look_that_finds_the_stops_record_unread_keeps_what_the_road_holds_of_its_machines() {
    let state = scratch("node-unread-road-kept");
    let record = state.join(format!("stops/{ALL}.json"));
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    here.refusing = Some("run --need machine=odd");
    let named = naming(&["odd"]);
    let minute = |minute: u64| 1_000 + minute * AGAIN_MS;
    look(&mut carrier, &named, &state, minute(0), &mut here);
    look(&mut carrier, &named, &state, minute(1), &mut here);
    let before = (
        carrier.again_in("odd", Gift::Stop, ALL),
        carrier.take_left_out().len(),
    );
    let whole = fs::read(&record).expect("the stop's record as pressed");
    fs::write(&record, "{").expect("the record torn");

    look(&mut carrier, &named, &state, minute(1) + 5_000, &mut here);
    fs::write(&record, &whole).expect("the record whole again");
    look(&mut carrier, &named, &state, minute(2), &mut here);
    let within = (
        carrier.again_in("odd", Gift::Stop, ALL),
        runs_on(&here, "odd"),
    );
    look(&mut carrier, &named, &state, minute(3), &mut here);

    // The road asks the machine's node ahead of each run, so its
    // keeps are one for each run and the one that left it out.
    let runs = runs_on(&here, "odd");
    assert_eq!(
        (
            before,
            within,
            runs,
            keeps_at(&here, "odd") - runs,
            carrier.take_left_out().len()
        ),
        ((Some(2 * AGAIN_MS), 1), (Some(2 * AGAIN_MS), 2), 3, 1, 0),
        "a record that is there and can't be read says nothing of the stop being \
         taken away, so a look that finds it so keeps the machine as left out \
         and its run's longer wait: once it reads again the road asks the \
         machine when that wait is out, its node is asked the stop no second \
         time and it is told as left out no second time"
    );
    let _ = fs::remove_dir_all(&state);
}
