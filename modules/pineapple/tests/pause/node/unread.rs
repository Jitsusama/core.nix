//! A machine the press's later road asked whose stop's records leave
//! it unsure, once it has answered, that a resume undoes it: one that
//! is there and can't be read, or a pause that isn't there or names
//! the stop no longer. It is told once, aside from the look's gives,
//! its waits set as its ask fared, and the road asks no machine of
//! that stop while the records read so. A stop's own record that
//! can't be read beside a pause undone leaves nothing unsure, that
//! undo having had the machine, and is told of no more.

use std::cell::Cell;
use std::fs;
use std::path::Path;

use pineapple::pause;
use pineapple::pause::carry::{AGAIN_MS, Gift};
use serde_json::json;

use super::super::{Machine, asked_with, machine, resumed, scratch};
use super::every::{ALL, keeps_at};
use super::later::{holding, pressed, pressed_alone, record};
use super::meanwhile::{Meanwhile, look_through, shut};
use super::{look, naming, runs_on};

/// How the line the journal is told once of `bare`, asked a stop
/// whose records leave it unsure, once it answers, that a resume
/// undoes it, opens where it took the stop.
const HELD_THERE: &str = "<4>asked bare the stop stop-all-1, which it answered that it holds";

/// How that line opens where the ask failed.
const FAILED_THERE: &str = "<4>asked bare the stop stop-all-1, an ask that failed";

/// What that line closes with, however the records fail to say.
const ASKS_NONE: &str = ", and the press's road asks no machine of the stop while that is so";

/// Why a record that is torn can't be read, in the reader's words.
fn torn_why() -> String {
    let why = serde_json::from_str::<serde_json::Value>("{").expect_err("no JSON");
    format!("it holds no record: {why}")
}

/// Why a folder in a record's place can't, in the machine's.
const A_FOLDER: &str = "Is a directory (os error 21)";

/// Why one that is JSON and no object can't.
const NO_RECORD: &str = "it is JSON and no record";

/// How a resume's step opens of a machine named by a pause whose
/// stop has no record here.
const OWED: &str = "the stop's record here is gone or is none of its own, so nothing here can";

/// What that line says next of the `record` that can't be read, and
/// `why`.
fn unread(record: &Path, why: &str) -> String {
    format!(
        ", and couldn't note that: {} can't be read now ({why}){ASKS_NONE}",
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
        let why = if torn {
            torn_why()
        } else {
            A_FOLDER.to_owned()
        };
        let unread = unread(&record, &why);
        let (line, waited) = if fails {
            (
                format!("{FAILED_THERE}{unread}{NEVER_RAN}"),
                (minute, minute),
            )
        } else {
            (format!("{HELD_THERE}{unread}"), (minute, None))
        };

        let gives = look_through(&mut carrier, &named, &state, 1_000, &mut here);
        let told = carrier.take_aside();
        let waits = (
            carrier.again_at(("bare", None), Gift::Stop, ALL),
            carrier.again_at(("bare", None), Gift::Stop, "another"),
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
             nothing of whether the stop was resumed, so it is told once by its path \
             and with why, \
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
        (
            vec![],
            vec![format!("{HELD_THERE}{}", unread(&pause, &torn_why()))]
        ),
        "the machine was named as asked in what the press paused, and a resume \
         undoes by that, so its going unread is told whatever the stop's own \
         record reads as"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_pause_undone_while_a_machine_is_asked_is_told_of_no_more_though_its_stop_is_torn_since() {
    let state = scratch("node-unread-undone");
    let (fake, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["bare"]);
    let mut other = machine();
    let mut here = doing(fake, || {
        resumed(&state, 2_000);
        pause::settle(&named, &state, "here", 2_000, &mut other)
            .expect("a resume typed while the machine is asked settles");
        fs::write(state.join(format!("stops/{ALL}.json")), "{").expect("the stop's record, torn");
    });

    let gives = look_through(&mut carrier, &named, &state, 1_000, &mut here);
    let told = carrier.take_aside();
    drop(here);

    let resumes = asked_with(&other, "mycelium run --need machine=bare --");
    assert_eq!(
        (
            gives,
            told,
            resumes.len(),
            record(&state)["undone"].as_u64()
        ),
        (vec![], vec![], 1, Some(2_000)),
        "a pause undone since the machine was named in it as asked had the \
         machine to undo, and its undo asked it a resume, so a stop's record \
         torn after that leaves nothing unsure of the machine and nothing is \
         told of it: {resumes:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_pause_that_names_the_machine_no_longer_once_it_answers_is_told_as_one_no_resume_undoes() {
    let gone = "is kept here no longer";
    let nameless = "names the stop no longer";
    let rows: [(&str, &str, Option<&str>, &str); 9] = [
        ("gone", "stands", None, gone),
        (
            "no-id",
            "stands",
            Some(r#"{"at": 1, "machines": []}"#),
            nameless,
        ),
        (
            "anothers",
            "stands",
            Some(r#"{"id": "stop-all-2", "at": 1}"#),
            nameless,
        ),
        ("empty", "stands", Some("{}"), nameless),
        ("gone-resumed", "resumed", None, gone),
        ("empty-resumed", "resumed", Some("{}"), nameless),
        ("gone-with-the-stop", "gone", None, gone),
        ("gone-under-a-torn-stop", "torn", None, gone),
        ("empty-under-a-torn-stop", "torn", Some("{}"), nameless),
    ];
    for (case, stop, left, how) in rows {
        let state = scratch(&format!("node-unread-pause-{case}"));
        let pause = state.join(format!("paused/{ALL}.json"));
        let (fake, mut carrier) = pressed_alone(&state, 1);
        let mut here = doing(fake, || {
            match stop {
                "resumed" => resumed(&state, 2_000),
                "gone" => {
                    fs::remove_file(state.join(format!("stops/{ALL}.json")))
                        .expect("the stop taken away");
                }
                "torn" => {
                    fs::write(state.join(format!("stops/{ALL}.json")), "{")
                        .expect("the stop's record, torn");
                }
                _ => {}
            }
            match left {
                Some(text) => fs::write(&pause, text).expect("the pause written over"),
                None => fs::remove_file(&pause).expect("the pause taken away"),
            }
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
                runs_on(&here.machine, "bare"),
                fs::read_to_string(&pause).ok()
            ),
            (
                vec![],
                vec![format!("{HELD_THERE}{}", lost(&pause, how))],
                vec![],
                vec![],
                1,
                left.map(str::to_owned)
            ),
            "{case}: the press named the machine as asked in what it paused before \
             it asked, and a resume undoes by that, marking the stop as resumed \
             first, so a pause that isn't there or names the stop no longer once \
             the machine answers is told once by its path, as no give, whatever \
             the stop's own record reads as by then, resumed, gone or torn, and \
             nothing writes the pause anew; the look two minutes on speaks for \
             the rows whose stop stands, where the machine is asked no run more \
             while the pause is so: a stop resumed, gone or unread is asked of \
             none whatever its pause"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn a_pause_lost_that_named_the_machine_as_asked_has_a_resume_typed_after_ask_it_nothing() {
    let gone = "is kept here no longer";
    let nameless = "names the stop no longer";
    for (case, how) in [("gone", gone), ("no-id", nameless), ("anothers", nameless)] {
        let state = scratch(&format!("node-unread-settled-{case}"));
        let pause = state.join(format!("paused/{ALL}.json"));
        let (fake, mut carrier) = pressed_alone(&state, 1);
        let named = naming(&["bare"]);
        let asked = Cell::new(None);
        let mut here = doing(fake, || {
            asked.set(pressed(&state, "bare"));
            let mut kept = record(&state);
            match case {
                "gone" => return fs::remove_file(&pause).expect("the pause taken away"),
                "no-id" => {
                    let fields = kept.as_object_mut().expect("the press's record");
                    fields.remove("id").expect("the id it gave");
                }
                _ => kept["id"] = json!("stop-all-2"),
            }
            fs::write(&pause, kept.to_string()).expect("the pause written over");
        });

        let gives = look_through(&mut carrier, &named, &state, 1_000, &mut here);
        let told = carrier.take_aside();
        resumed(&state, 2_000);
        let mut other = machine();
        let took = pause::settle(&named, &state, "here", 2_000, &mut other)
            .expect("a resume typed after settles");
        let owed: Vec<&str> = took
            .iter()
            .filter(|one| one.failed.iter().any(|step| step.starts_with(OWED)))
            .map(|one| one.machine.as_str())
            .collect();

        let resumes = asked_with(&other, "mycelium run --need machine=bare --");
        assert_eq!(
            (gives, told, asked.get(), resumes.len(), owed),
            (
                vec![],
                vec![format!("{HELD_THERE}{}", lost(&pause, how))],
                Some(true),
                0,
                if case == "anothers" {
                    vec!["mac", "bare"]
                } else {
                    vec![]
                }
            ),
            "{case}: a pause that names the machine as asked still, and is gone or \
             gives the stop's id no longer once the machine answers, is one no \
             resume of the stop asks the machine by, as the line told says: a \
             resume typed after runs nothing on the machine, where one that finds \
             the pause whole asks it a resume, and where the pause gives another \
             stop's id the resume says of each machine it names that nothing here \
             can ask a resume there: {resumes:?}"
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
                holding(&state).contains(&"bare".to_owned()),
                fs::read_to_string(&record).ok()
            ),
            (
                vec![],
                vec![format!("{HELD_THERE}{}", unread(&record, NO_RECORD))],
                false,
                Some("[]".to_owned())
            ),
            "{folder}: a record that is JSON and no object is read as none by the \
             carrier's own list of stops, so by the road too: nothing is noted of \
             the machine by \
             it, in what the press paused or over the record itself, and it is \
             told by its path as one that can't be read"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn records_that_turn_unsure_while_one_machine_is_asked_have_the_next_asked_nothing() {
    let rows: [(&str, &str, Option<&str>); 3] = [
        ("no-object", "stops", Some("[]")),
        ("torn", "stops", Some("{")),
        ("pause-gone", "paused", None),
    ];
    for (case, folder, left) in rows {
        let state = scratch(&format!("node-unread-next-{case}"));
        let record = state.join(format!("{folder}/{ALL}.json"));
        let (fake, mut carrier) = pressed_alone(&state, 1);
        let mut here = doing(fake, || match left {
            Some(text) => fs::write(&record, text).expect("the record written over"),
            None => fs::remove_file(&record).expect("the record taken away"),
        });

        let named = naming(&["bare", "odd"]);
        let gives = look_through(&mut carrier, &named, &state, 1_000, &mut here);

        assert_eq!(
            (
                gives,
                carrier.take_aside().len(),
                runs_on(&here.machine, "bare"),
                runs_on(&here.machine, "odd")
            ),
            (vec![], 1, 1, 0),
            "{case}: the machine asked as the records turned is told once, and the \
             one after it in the same look is asked no run under records that \
             name no stop to send it"
        );
        let _ = fs::remove_dir_all(&state);
    }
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
    let failed = carrier.again_at(("bare", None), Gift::Stop, "another");
    here.machine.unreached = None;
    here.then = Some(Box::new(|| {
        fs::write(&record, "{").expect("the record torn");
    }));

    let on = 1_000 + AGAIN_MS;
    look_through(&mut carrier, &named, &state, on, &mut here);

    assert_eq!(
        (
            failed,
            carrier.again_at(("bare", None), Gift::Stop, ALL),
            carrier.again_at(("bare", None), Gift::Stop, "another")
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
        carrier.again_in(("odd", None), Gift::Stop, ALL),
        carrier.take_left_out().len(),
    );
    let whole = fs::read(&record).expect("the stop's record as pressed");
    fs::write(&record, "{").expect("the record torn");

    look(&mut carrier, &named, &state, minute(1) + 5_000, &mut here);
    fs::write(&record, &whole).expect("the record whole again");
    look(&mut carrier, &named, &state, minute(2), &mut here);
    let within = (
        carrier.again_in(("odd", None), Gift::Stop, ALL),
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
