//! The press's later road beside whoever else takes the pause folder's
//! lock: the lock is let go while a machine is asked and taken again
//! once it has answered, the record is read afresh then, and a look
//! that finds the lock held is counted as one that left the stop alone.

use std::cell::{Cell, RefCell};
use std::fs::{self, File};
use std::os::unix::fs::symlink;
use std::path::Path;
use std::time::Duration;

use pineapple::pause::carry::{AGAIN_MS, Carried, Carrier, Gift, PassedOver};
use pineapple::pause::{self, Plan, Runs};
use serde_json::json;

use super::super::carry::gave;
use super::super::{FORKS, Machine, asked_with, machine, resumed, scratch};
use super::every::ALL;
use super::later::{holding, pressed, pressed_alone, record};
use super::{look, naming, runs_on};

/// The fake machine, which does `then` once as the first run on
/// `bare` is asked of it, before that run answers, and `rested` in
/// place of each wait for something another holds, handed how long
/// the wait was to be, which takes no time here.
struct Meanwhile<'a> {
    machine: Machine,
    then: Option<Box<dyn FnOnce() + 'a>>,
    rested: Option<Box<dyn FnMut(Duration) + 'a>>,
}

impl Runs for Meanwhile<'_> {
    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String> {
        let run_on_bare = args.first().is_some_and(|word| word == "run")
            && args.iter().any(|word| word == "machine=bare");
        if run_on_bare && let Some(then) = self.then.take() {
            then();
        }
        self.machine.run(program, args)
    }

    fn run_all(&mut self, runs: &[(&Path, &[String])]) -> Vec<Result<String, String>> {
        runs.iter()
            .map(|(program, args)| self.run(program, args))
            .collect()
    }

    fn now_ms(&self) -> Option<u64> {
        self.machine.now_ms()
    }

    fn rest(&mut self, long: Duration) {
        if let Some(rested) = &mut self.rested {
            rested(long);
        }
    }
}

/// Keeps the press's record under `state` as a press cut off leaves
/// it, naming none as held, and as undone at `undone` where given.
fn cut_off(state: &Path, undone: Option<u64>) {
    let mut cut_off = record(state);
    let fields = cut_off.as_object_mut().expect("the press's record");
    fields
        .remove("held")
        .expect("the machines it named as held");
    if let Some(at) = undone {
        fields.insert("undone".to_owned(), json!(at));
    }
    fs::write(
        state.join(format!("paused/{ALL}.json")),
        cut_off.to_string(),
    )
    .expect("the record as a press cut off leaves it");
}

/// Three looks of `carrier` spanning a minute from two seconds in,
/// through the fake machine alone.
fn a_minute_of_looks(
    carrier: &mut Carrier,
    named: &Plan,
    state: &Path,
    here: &mut Machine,
) -> Vec<Vec<Carried>> {
    [0, 30_000, 60_001]
        .iter()
        .map(|after| look(carrier, named, state, 2_000 + after, here))
        .collect()
}

/// One look of `carrier` at `at` through `here`, as `look` is one
/// through the fake machine alone.
fn look_through(
    carrier: &mut Carrier,
    named: &Plan,
    state: &Path,
    at: u64,
    here: &mut Meanwhile<'_>,
) -> Vec<Carried> {
    let _held = FORKS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let (gives, listing) = carrier.carry(named, state, "here", at, here);
    assert!(listing.is_empty(), "every machine was listed: {listing:?}");
    gives
}

/// The pause folder's lock under `state`, opened as another would.
fn lock_of(state: &Path) -> File {
    File::open(state.join("paused/.lock")).expect("the pause folder's lock")
}

/// Takes the pause folder's lock under `state`, free until then, as
/// another would, the daemon's own tending or a resume being typed,
/// and keeps it in `held`.
fn take(state: &Path, held: &RefCell<Option<File>>) {
    let lock = lock_of(state);
    lock.try_lock().expect("free for another to take");
    held.replace(Some(lock));
}

#[test]
fn the_pause_folder_is_free_while_a_machine_is_asked_later() {
    let state = scratch("node-meanwhile-free");
    let (fake, mut carrier) = pressed_alone(&state, 1);
    let free = Cell::new(None);
    let mut here = Meanwhile {
        machine: fake,
        then: Some(Box::new(|| {
            free.set(Some(lock_of(&state).try_lock().is_ok()));
        })),
        rested: None,
    };

    let gives = look_through(&mut carrier, &naming(&["bare"]), &state, 1_000, &mut here);

    assert_eq!(
        (gives, free.get(), pressed(&state, "bare"), holding(&state)),
        (
            vec![gave(ALL, "bare", Gift::Stop)],
            Some(true),
            Some(true),
            vec!["mac".to_owned(), "bare".to_owned()]
        ),
        "another may take the pause folder's lock while the machine's run is \
         waited on, as the daemon's own tending and a stop pressed do, and how \
         the machine took the stop is noted once it has answered"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_resumed_while_a_machine_is_asked_later_has_nothing_more_noted_of_it() {
    let state = scratch("node-meanwhile-resumed");
    let (fake, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["bare"]);
    let other = RefCell::new(machine());
    let mut here = Meanwhile {
        machine: fake,
        then: Some(Box::new(|| {
            assert!(
                lock_of(&state).try_lock().is_ok(),
                "the pause folder's lock is free for a resume typed meanwhile"
            );
            resumed(&state, 2_000);
            pause::settle(&named, &state, "here", 2_000, &mut *other.borrow_mut())
                .expect("a resume typed while the machine is asked settles");
        })),
        rested: None,
    };

    let gives = look_through(&mut carrier, &named, &state, 1_000, &mut here);

    let resumes = asked_with(&other.borrow(), "mycelium run --need machine=bare --");
    assert_eq!(
        (
            gives,
            runs_on(&here.machine, "bare"),
            resumes.len(),
            resumes.first().map(|run| run.contains("act='resume'\n")),
            record(&state)["undone"].as_u64(),
            holding(&state),
        ),
        (
            vec![],
            1,
            1,
            Some(true),
            Some(2_000),
            vec!["mac".to_owned()]
        ),
        "the resume finds the machine named as asked, though its run hasn't \
         answered, and resumes it; the look, its run done, finds the stop \
         resumed and notes nothing more in a record the resume has undone, \
         nor tells of a give: {resumes:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_pause_folder_held_once_a_machine_has_answered_leaves_it_asked_again() {
    let state = scratch("node-meanwhile-held-after");
    let (fake, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["bare"]);
    let held = RefCell::new(None);
    let waited = Cell::new(Duration::ZERO);
    let mut here = Meanwhile {
        machine: fake,
        then: Some(Box::new(|| take(&state, &held))),
        rested: Some(Box::new(|long| waited.set(waited.get() + long))),
    };

    let gives = look_through(&mut carrier, &named, &state, 1_000, &mut here);

    assert_eq!(
        (
            gives.len(),
            gives[0].failed.as_deref(),
            runs_on(&here.machine, "bare"),
            pressed(&state, "bare"),
            holding(&state),
            waited.get(),
        ),
        (
            1,
            Some(
                "couldn't note how it took the stop, so it stays named as asked, which \
                 a resume undoes, and is asked again: the pause's folder is held by another"
            ),
            1,
            Some(true),
            vec!["mac".to_owned()],
            Duration::from_millis(450)
        ),
        "a lock another holds for longer than the half second it is waited for, \
         nine waits of fifty milliseconds, leaves the machine named as asked, as \
         it was before its run, and not as holding the stop, and that is told"
    );
    drop(held.take());

    let soon = look_through(&mut carrier, &named, &state, 2_000, &mut here);
    let gives = look_through(&mut carrier, &named, &state, 1_000 + AGAIN_MS, &mut here);

    assert_eq!(
        (soon, gives, runs_on(&here.machine, "bare"), holding(&state)),
        (
            vec![],
            vec![gave(ALL, "bare", Gift::Stop)],
            2,
            vec!["mac".to_owned(), "bare".to_owned()]
        ),
        "the machine answered, so only this stop waits the minute, and it is \
         then asked again, answers as before and is noted"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_pause_folder_let_go_while_it_is_waited_for_has_the_machine_noted_with_nothing_told() {
    let state = scratch("node-meanwhile-let-go");
    let (fake, mut carrier) = pressed_alone(&state, 1);
    let held = RefCell::new(None);
    let waits = Cell::new(0);
    let mut here = Meanwhile {
        machine: fake,
        then: Some(Box::new(|| take(&state, &held))),
        rested: Some(Box::new(|_| {
            waits.set(waits.get() + 1);
            if waits.get() == 3 {
                drop(held.take());
            }
        })),
    };

    let gives = look_through(&mut carrier, &naming(&["bare"]), &state, 1_000, &mut here);

    assert_eq!(
        (gives, waits.get(), holding(&state)),
        (
            vec![gave(ALL, "bare", Gift::Stop)],
            3,
            vec!["mac".to_owned(), "bare".to_owned()]
        ),
        "a lock another holds as the machine answers, and lets go during the \
         third wait for it, is had at the ask after that: the machine is noted \
         as holding the stop, and nothing is told of a failure"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn what_another_wrote_in_the_presss_record_while_a_machine_was_asked_later_is_kept() {
    let state = scratch("node-meanwhile-written");
    let (fake, mut carrier) = pressed_alone(&state, 1);
    let kept = state.join(format!("paused/{ALL}.json"));
    let mut here = Meanwhile {
        machine: fake,
        then: Some(Box::new(|| {
            let mut paused = record(&state);
            paused["froze"] = json!(["late.scope"]);
            fs::write(&kept, paused.to_string()).expect("the record as another wrote it");
        })),
        rested: None,
    };

    let gives = look_through(&mut carrier, &naming(&["bare"]), &state, 1_000, &mut here);

    let after = record(&state);
    assert_eq!(
        (gives, &after["froze"], holding(&state)),
        (
            vec![gave(ALL, "bare", Gift::Stop)],
            &json!(["late.scope"]),
            vec!["mac".to_owned(), "bare".to_owned()]
        ),
        "the daemon's own tending writes this record while the stop stands, as \
         of work it froze since: how the machine took the stop is noted in the \
         record as it reads once the machine has answered, so what was written \
         meanwhile isn't written over: {after}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_resumed_under_a_lock_still_held_once_a_machine_answered_is_told_of_no_more() {
    let state = scratch("node-meanwhile-resuming");
    let (fake, mut carrier) = pressed_alone(&state, 1);
    let held = RefCell::new(None);
    let mut here = Meanwhile {
        machine: fake,
        then: Some(Box::new(|| {
            take(&state, &held);
            resumed(&state, 2_000);
        })),
        rested: None,
    };

    let gives = look_through(&mut carrier, &naming(&["bare"]), &state, 1_000, &mut here);

    assert_eq!(
        (
            gives,
            runs_on(&here.machine, "bare"),
            pressed(&state, "bare"),
            holding(&state)
        ),
        (vec![], 1, Some(true), vec!["mac".to_owned()]),
        "a resume holds the lock through each machine it asks, for longer than \
         the lock is waited for: the look, finding the stop resumed, tells of no \
         give that failed, and leaves the machine named as asked for the resume \
         to take"
    );
    drop(held.take());
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_resumed_between_two_machines_asks_in_a_look_is_left_alone_by_no_look() {
    let state = scratch("node-meanwhile-resumed-between");
    let (fake, mut carrier) = pressed_alone(&state, 1);
    let held = RefCell::new(None);
    let mut here = Meanwhile {
        machine: fake,
        then: Some(Box::new(|| {
            take(&state, &held);
            resumed(&state, 62_000);
        })),
        rested: None,
    };
    let named = naming(&["bare", "odd"]);
    let holder = lock_of(&state);
    holder.lock().expect("held as by a holder that hangs");
    look_through(&mut carrier, &named, &state, 1_000, &mut here);
    look_through(&mut carrier, &named, &state, 31_000, &mut here);
    holder.unlock().expect("let go");

    let gives = look_through(&mut carrier, &named, &state, 61_001, &mut here);

    assert_eq!(
        (
            gives,
            (
                runs_on(&here.machine, "bare"),
                runs_on(&here.machine, "odd")
            ),
            carrier.take_passed_over()
        ),
        (vec![], (1, 0), vec![]),
        "a resume typed while the first machine is asked holds the lock through \
         each machine it asks: the machine after it finds the stop resumed, is \
         asked nothing, and the look is none that left the stop alone, though two \
         held looks over the minute before it had"
    );
    drop(held.take());
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_owed_the_stop_by_the_presss_road_under_a_lock_held_for_a_minute_is_told_of() {
    let state = scratch("node-meanwhile-passed-over");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["bare"]);
    let lock = lock_of(&state);
    lock.lock().expect("held as by a holder that hangs");

    let first = look(&mut carrier, &named, &state, 1_000, &mut here);
    let second = look(&mut carrier, &named, &state, 31_000, &mut here);

    assert_eq!(
        (first, second, carrier.take_passed_over()),
        (vec![], vec![], vec![]),
        "two looks that found the folder held ask nothing and tell nothing yet"
    );

    let third = look(&mut carrier, &named, &state, 1_001 + AGAIN_MS, &mut here);

    assert_eq!(
        (third, runs_on(&here, "bare"), carrier.take_passed_over()),
        (
            vec![],
            0,
            vec![PassedOver {
                name: ALL.to_owned(),
                gift: Gift::Stop,
            }]
        ),
        "three looks on end over a minute that each left a machine the press's \
         road owes the stop, the folder being held, are told of as a stop left \
         alone, since nothing else says the machine runs on"
    );
    drop(lock);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_the_road_owes_under_a_lock_held_over_a_press_cut_off_is_told_of() {
    let state = scratch("node-meanwhile-cut-off-held");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["bare"]);
    cut_off(&state, None);
    here.refusing = Some("--need machine=bare");
    look(&mut carrier, &named, &state, 1_000, &mut here);
    here.refusing = None;
    let before = runs_on(&here, "bare");
    let lock = lock_of(&state);
    lock.lock().expect("held as by a holder that hangs");

    let looks = a_minute_of_looks(&mut carrier, &named, &state, &mut here);

    assert_eq!(
        (
            looks,
            runs_on(&here, "bare") - before,
            carrier.take_passed_over()
        ),
        (
            vec![vec![], vec![], vec![]],
            0,
            vec![PassedOver {
                name: ALL.to_owned(),
                gift: Gift::Stop,
            }]
        ),
        "a record that doesn't say whom its press reached is left alone while \
         the folder is held, and a machine whose run failed a look before, \
         which only the press's road would ask and nothing notes as lacking \
         the stop, is one such a look leaves without it, though it waits out \
         its minute through the first two, so a minute of them is told"
    );
    drop(lock);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_press_cut_off_whose_pause_is_undone_is_owed_to_none_by_its_road_under_a_held_lock() {
    let state = scratch("node-meanwhile-cut-off-undone");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["bare"]);
    cut_off(&state, Some(5));
    look(&mut carrier, &named, &state, 1_000, &mut here);
    let lock = lock_of(&state);
    lock.lock().expect("held as by a holder that hangs");

    let looks = a_minute_of_looks(&mut carrier, &named, &state, &mut here);

    assert_eq!(
        (looks, runs_on(&here, "bare"), carrier.take_passed_over()),
        (vec![vec![], vec![], vec![]], 0, vec![]),
        "a record that doesn't say whom its press reached is left alone while \
         the folder is held, but one whose pause is undone is a road that asks \
         nothing: a machine whose node said the act isn't for it is owed the \
         stop by nothing here, so a minute of such looks leaves none without it"
    );
    drop(lock);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_whose_pause_is_undone_is_none_a_held_lock_keeps_its_road_from() {
    let state = scratch("node-meanwhile-undone-held");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["bare"]);
    let mut undone = record(&state);
    undone["undone"] = json!(5);
    fs::write(state.join(format!("paused/{ALL}.json")), undone.to_string())
        .expect("a pause kept as undone");
    let lock = lock_of(&state);
    lock.lock().expect("held as by a resume that hangs");

    let looks: Vec<Vec<Carried>> = [1_000, 31_000, 1_001 + AGAIN_MS]
        .iter()
        .map(|at| look(&mut carrier, &named, &state, *at, &mut here))
        .collect();

    assert_eq!(
        (looks, runs_on(&here, "bare"), carrier.take_passed_over()),
        (vec![vec![], vec![], vec![]], 0, vec![]),
        "a pause already undone is one the press's road asks nothing under, \
         whoever holds the folder, so the holder keeps no machine from the stop \
         and a minute of looks under it tells of none left without it"
    );
    drop(lock);
    let _ = fs::remove_dir_all(&state);
}

/// What a machine's line opens with where how it took the stop
/// couldn't be noted.
const UNNOTED: &str = "couldn't note how it took the stop, so it stays named as asked";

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

/// One look at a stop on everything the press's road asks of `bare`,
/// the pause folder's lock swapped while `bare` is asked for one that
/// names itself, which nothing opens, after `first` is done then.
/// Answers what the look gave, and each line told aside from it.
fn asked_under_a_lock_that_then_shuts(
    state: &Path,
    first: &dyn Fn(),
) -> (Vec<Carried>, Vec<String>) {
    asked_while(state, &|| {
        first();
        shut(state);
    })
}

/// Swaps the pause folder's lock under `state` for one that names
/// itself, which nothing opens.
fn shut(state: &Path) {
    let lock = state.join("paused/.lock");
    fs::remove_file(&lock).expect("the lock the press made");
    symlink(".lock", &lock).expect("a lock that names itself, which nothing opens");
}

/// One look at a stop on everything the press's road asks of `bare`,
/// `then` done while `bare` is asked. Answers what the look gave, and
/// each line told aside from it.
fn asked_while(state: &Path, then: &dyn Fn()) -> (Vec<Carried>, Vec<String>) {
    let (fake, mut carrier) = pressed_alone(state, 1);
    let mut here = Meanwhile {
        machine: fake,
        then: Some(Box::new(then)),
        rested: None,
    };
    let gives = look_through(&mut carrier, &naming(&["bare"]), state, 1_000, &mut here);
    assert_eq!(runs_on(&here.machine, "bare"), 1, "asked once");
    (gives, carrier.take_aside())
}

#[test]
fn a_stop_resumed_while_a_machine_is_asked_is_told_of_no_more_though_its_lock_then_shuts() {
    let state = scratch("node-meanwhile-resumed-shut");

    let (gives, aside) = asked_under_a_lock_that_then_shuts(&state, &|| resumed(&state, 2_000));

    assert_eq!(
        (gives, aside, pressed(&state, "bare")),
        (vec![], Vec::<String>::new(), Some(true)),
        "a stop resumed while the machine is asked has nothing more noted of it, \
         so a lock that can't be asked for once it answers is told of no more \
         than one still held is, in what the look gave or aside from it: \
         nothing asks the machine again"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_lock_that_shuts_while_a_machine_is_asked_a_standing_stop_is_told_of() {
    let state = scratch("node-meanwhile-shut-after");

    let (gives, _) = asked_under_a_lock_that_then_shuts(&state, &|| {});

    let told = gives[0]
        .failed
        .as_deref()
        .map(|why| why.starts_with(UNNOTED));
    assert_eq!(
        (gives.len(), told, holding(&state), pressed(&state, "bare")),
        (1, Some(true), vec!["mac".to_owned()], Some(true)),
        "of a stop that still stands the same lock is told, the machine staying \
         named as asked and not as holding the stop: {gives:?}"
    );
    let _ = fs::remove_dir_all(&state);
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
        let state = scratch(&format!("node-meanwhile-unread-{case}"));
        let record = state.join(format!("{folder}/{ALL}.json"));
        let (mut fake, mut carrier) = pressed_alone(&state, 1);
        fake.unreached = fails.then_some("machine=bare");
        let mut here = Meanwhile {
            machine: fake,
            then: Some(Box::new(|| {
                if torn {
                    fs::write(&record, "{").expect("the record torn");
                } else {
                    // A folder in its place is there and can't be
                    // opened as a record.
                    fs::remove_file(&record).expect("the record gone");
                    fs::create_dir(&record).expect("a folder in its place");
                }
                if shuts {
                    shut(&state);
                }
            })),
            rested: None,
        };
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
        look_through(&mut carrier, &named, &state, on, &mut here);

        assert_eq!(
            (
                gives,
                told,
                waits,
                carrier.take_aside(),
                runs_on(&here.machine, "bare")
            ),
            (vec![], vec![line], waited, vec![], 1),
            "{case}: a record that is torn, or there and not to be opened, says \
             nothing of whether the stop was resumed, so it is told once, with the \
             lock had or not and with how the ask fared, and as no give, failed or \
             not: a failed one would say it is tried again, and the press's road \
             asks the machine no more while the record reads so. Its waits are set \
             as the ask fared, another stop's too where it failed, and this stop \
             alone waits the minute for a machine that took it"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn a_record_that_reads_again_within_the_minute_has_its_machine_asked_no_sooner() {
    let state = scratch("node-meanwhile-unread-reads-again");
    let record = state.join(format!("stops/{ALL}.json"));
    let (fake, mut carrier) = pressed_alone(&state, 1);
    let whole = fs::read(&record).expect("the stop's record as pressed");
    let mut here = Meanwhile {
        machine: fake,
        then: Some(Box::new(|| {
            fs::write(&record, "{").expect("the record torn");
        })),
        rested: None,
    };
    let named = naming(&["bare"]);
    look_through(&mut carrier, &named, &state, 1_000, &mut here);
    fs::write(&record, &whole).expect("the record whole again");

    let soon = 1_000 + AGAIN_MS - 1;
    look_through(&mut carrier, &named, &state, soon, &mut here);
    let within = runs_on(&here.machine, "bare");
    look_through(&mut carrier, &named, &state, soon + 1, &mut here);

    assert_eq!(
        (within, runs_on(&here.machine, "bare")),
        (1, 2),
        "a record that reads again has its machine asked no sooner than a minute \
         after it answered, as after a give that failed, and then at once"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_lock_that_shuts_over_a_stop_taken_away_while_a_machine_is_asked_is_told_of_no_more() {
    let state = scratch("node-meanwhile-shut-gone");
    let gone = state.join(format!("stops/{ALL}.json"));

    let (gives, aside) = asked_under_a_lock_that_then_shuts(&state, &|| {
        fs::remove_file(&gone).expect("the stop's record taken away");
    });

    assert_eq!(
        (
            gives.iter().filter(|one| one.machine == "bare").count(),
            aside
        ),
        (0, Vec::<String>::new()),
        "a stop kept here no longer is one the machine itself says is gone, so \
         nothing more is noted of it, the lock is told of no more and no record \
         is told as unread: {gives:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_lock_that_cant_be_opened_is_told_once_a_look_however_many_machines_are_owed() {
    let state = scratch("node-meanwhile-shut");
    let (mut here, mut carrier) = pressed_alone(&state, 1);
    let named = naming(&["bare", "odd"]);
    let lock = state.join("paused/.lock");
    fs::remove_file(&lock).expect("the lock the press made");
    symlink(".lock", &lock).expect("a lock that names itself, which nothing opens");

    let gives = look(&mut carrier, &named, &state, 1_000, &mut here);
    let soon = look(&mut carrier, &named, &state, 2_000, &mut here);

    assert_eq!(
        (
            gives.len(),
            gives[0].machine.as_str(),
            soon,
            (runs_on(&here, "bare"), runs_on(&here, "odd")),
        ),
        (1, "bare", vec![], (0, 0)),
        "a lock no machine's ask can open is told once, of the first machine \
         owed, and each waits the minute: {gives:?}"
    );
    fs::remove_file(&lock).expect("the lock that names itself");

    let gives = look(&mut carrier, &named, &state, 1_000 + AGAIN_MS, &mut here);

    assert_eq!(
        gives,
        vec![gave(ALL, "bare", Gift::Stop), gave(ALL, "odd", Gift::Stop)],
        "and each is asked once the lock opens"
    );
    let _ = fs::remove_dir_all(&state);
}
