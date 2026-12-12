//! A machine the press's later road asked whose stop's record, or
//! what its press paused, is there and can't be read once it has
//! answered: it is told once, aside from the look's gives, its waits
//! set as its ask fared, and the road asks no machine of that stop
//! while the record reads so.

use std::fs;

use pineapple::pause::carry::{AGAIN_MS, Gift};

use super::super::{Machine, resumed, scratch};
use super::every::ALL;
use super::later::pressed_alone;
use super::meanwhile::{Meanwhile, look_through, shut};
use super::{naming, runs_on};

/// How the line the journal is told once of `bare`, asked a stop
/// whose record here can't be read once it answers, opens where it
/// took the stop.
const HELD_THERE: &str = "<4>asked bare the stop stop-all-1, which it answered that it holds";

/// How that line opens where the ask failed.
const FAILED_THERE: &str = "<4>asked bare the stop stop-all-1, an ask that failed";

/// What that line says next, either way.
const UNREAD: &str = ", and couldn't note that: the stop's record here, or what its press \
                      paused, can't be read now, and the press's road asks no machine of it \
                      while that is so";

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
                format!("{FAILED_THERE}{UNREAD}{NEVER_RAN}"),
                (minute, minute),
            )
        } else {
            (format!("{HELD_THERE}{UNREAD}"), (minute, None))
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
             nothing of whether the stop was resumed, so it is told once, with the \
             lock had or not and with how the ask fared, and as no give, failed or \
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
        (vec![], vec![format!("{HELD_THERE}{UNREAD}")]),
        "the machine was named as asked in what the press paused, and a resume \
         undoes by that, so its going unread is told whatever the stop's own \
         record reads as"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_pause_gone_under_a_stop_that_stands_is_taken_as_no_stop_to_ask_of() {
    let state = scratch("node-unread-pause-gone");
    let pause = state.join(format!("paused/{ALL}.json"));
    let (fake, mut carrier) = pressed_alone(&state, 1);
    let mut here = doing(fake, || {
        fs::remove_file(&pause).expect("the pause taken away");
    });

    let gives = look_through(&mut carrier, &naming(&["bare"]), &state, 1_000, &mut here);

    assert_eq!(
        (gives, carrier.take_aside()),
        (vec![], Vec::<String>::new()),
        "what the press paused, gone once the machine answers, is read as no stop \
         to ask of and not as unread: no writer here removes one, and nothing is \
         noted or told of the machine"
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
