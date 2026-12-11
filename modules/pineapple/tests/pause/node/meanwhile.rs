//! The press's later road beside whoever else takes the pause folder's
//! lock: the lock is let go while a machine is asked and taken again
//! once it has answered, the record is read afresh then, and a look
//! that finds the lock held is counted as one that left the stop alone.

use std::cell::{Cell, RefCell};
use std::fs::{self, File};
use std::os::unix::fs::symlink;
use std::path::Path;

use pineapple::pause::carry::{AGAIN_MS, Carried, Carrier, Gift, PassedOver};
use pineapple::pause::{self, Plan, Runs};

use super::super::carry::gave;
use super::super::{FORKS, Machine, asked_with, machine, resumed, scratch};
use super::every::ALL;
use super::later::{holding, pressed, pressed_alone, record};
use super::{look, naming, runs_on};

/// The fake machine, which does `then` once as the first run on
/// `bare` is asked of it, before that run answers.
struct Meanwhile<'a> {
    machine: Machine,
    then: Option<Box<dyn FnOnce() + 'a>>,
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
    let mut here = Meanwhile {
        machine: fake,
        then: Some(Box::new(|| {
            let lock = lock_of(&state);
            lock.try_lock()
                .expect("free to take, as by a resume being typed");
            held.replace(Some(lock));
        })),
    };

    let gives = look_through(&mut carrier, &named, &state, 1_000, &mut here);

    assert_eq!(
        (
            gives.len(),
            gives[0].failed.as_deref(),
            runs_on(&here.machine, "bare"),
            pressed(&state, "bare"),
            holding(&state),
        ),
        (
            1,
            Some(
                "couldn't note how it took the stop, so it is resumed until it can be, \
                 and asked again a minute on: the pause's folder is held by another"
            ),
            1,
            Some(true),
            vec!["mac".to_owned()]
        ),
        "a lock another holds for longer than the half second it is waited for \
         leaves the machine named as asked, as it was before its run, and not as \
         holding the stop, and that is told"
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

    let free = look(&mut carrier, &named, &state, 2_000 + AGAIN_MS, &mut here);
    let lock = lock_of(&state);
    lock.lock().expect("held again");
    let after = look(&mut carrier, &named, &state, 3_000 + AGAIN_MS, &mut here);

    assert_eq!(
        (free, after, carrier.take_passed_over()),
        (vec![gave(ALL, "bare", Gift::Stop)], vec![], vec![]),
        "a look that finds the folder free asks the machine, and a holder after \
         that keeps no machine from the stop, so nothing more is told"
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
