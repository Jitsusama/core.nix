//! The looks on end that leave one of Joel's stops on everything
//! alone under a held lock, counted across looks that ask no lock
//! for the stop: one that can't read its record as it begins, and
//! one that reads it then as other than it reads at the stop's turn.
//! Each ends the looks on end and keeps when the stop was last told
//! of.

use std::fs::{self, File};
use std::path::{Path, PathBuf};

use pineapple::pause::Runs;
use pineapple::pause::carry::{AGAIN_MS, Carrier, Gift, PassedOver};

use super::super::{FORKS, Machine, scratch};
use super::every::ALL;
use super::later::pressed_alone;
use super::meanwhile::lock_of;
use super::{look, naming, runs_on};

/// The fake machine, which does `then` once as the first thing is
/// asked of it: in a look, the listing of the machines, asked after
/// the stops were read and before any is given.
struct Listing<'a> {
    machine: Machine,
    then: Option<Box<dyn FnOnce() + 'a>>,
}

impl Runs for Listing<'_> {
    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String> {
        if let Some(then) = self.then.take() {
            then();
        }
        self.machine.run(program, args)
    }

    fn now_ms(&self) -> Option<u64> {
        self.machine.now_ms()
    }
}

/// One of Joel's stops on everything pressed alone, with where its
/// record is kept and what that says, and the pause folder's lock
/// held as by a holder that hangs.
struct Alone {
    state: PathBuf,
    here: Machine,
    carrier: Carrier,
    stop: PathBuf,
    whole: String,
    lock: File,
}

/// A stop pressed alone under the scratch folder `name`, its lock
/// held.
fn alone_under(name: &str) -> Alone {
    let state = scratch(name);
    let (here, carrier) = pressed_alone(&state, 1);
    let stop = state.join(format!("stops/{ALL}.json"));
    let whole = fs::read_to_string(&stop).expect("the stop's record");
    let lock = lock_of(&state);
    lock.lock().expect("held as by a holder that hangs");
    Alone {
        state,
        here,
        carrier,
        stop,
        whole,
        lock,
    }
}

#[test]
fn a_look_that_asks_no_lock_for_the_stop_ends_the_looks_on_end_that_left_it_alone() {
    let rows = [
        ("node-counted-unread", false, "can't read the stop's record"),
        (
            "node-counted-moved",
            true,
            "read the stop's record as it began and can't at the stop's turn",
        ),
    ];

    for (folder, at_its_turn, case) in rows {
        let Alone {
            state,
            mut here,
            mut carrier,
            stop,
            whole,
            lock,
        } = alone_under(folder);
        let named = naming(&["bare"]);
        look(&mut carrier, &named, &state, 1_000, &mut here);
        look(&mut carrier, &named, &state, 31_000, &mut here);
        let tear = || fs::write(&stop, "{").expect("the stop's record, torn");
        let mut listing = Listing {
            machine: here,
            then: None,
        };
        if at_its_turn {
            listing.then = Some(Box::new(tear));
        } else {
            tear();
        }
        let torn = {
            let _held = FORKS
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            carrier
                .carry(&named, &state, "here", 45_000, &mut listing)
                .0
        };
        let unasked = listing.then.is_some();
        let mut here = listing.machine;
        fs::write(&stop, whole).expect("the stop's record, whole again");
        let third = look(&mut carrier, &named, &state, 1_001 + AGAIN_MS, &mut here);
        let untold = carrier.take_passed_over();
        look(&mut carrier, &named, &state, 31_001 + AGAIN_MS, &mut here);
        let early = carrier.take_passed_over();
        let last = 1_001 + 2 * AGAIN_MS;
        look(&mut carrier, &named, &state, last, &mut here);

        assert_eq!(
            (
                (torn, third, unasked),
                (untold, early),
                runs_on(&here, "bare"),
                carrier.take_passed_over()
            ),
            (
                (vec![], vec![], false),
                (vec![], vec![]),
                0,
                vec![PassedOver {
                    name: ALL.to_owned(),
                    gift: Gift::Stop,
                }]
            ),
            "a look that {case} asks no lock for it, so the two held looks \
             before it and the one after aren't three on end: the look a minute \
             in, which is told of where the record reads throughout, tells \
             nothing, and the looks after the record reads again count their \
             own three and minute"
        );
        drop(lock);
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn a_stop_told_of_as_left_alone_is_told_no_second_time_after_a_look_that_cant_read_it() {
    let Alone {
        state,
        mut here,
        mut carrier,
        stop,
        whole,
        lock,
    } = alone_under("node-counted-told");
    let named = naming(&["bare"]);
    let mut told = Vec::new();
    let mut looks = |carrier: &mut Carrier, ats: &[u64]| {
        for at in ats {
            look(carrier, &named, &state, *at, &mut here);
            told.push(carrier.take_passed_over().len());
        }
    };

    looks(&mut carrier, &[1_000, 31_000, 61_000]);
    fs::write(&stop, "{").expect("the stop's record, torn");
    looks(&mut carrier, &[62_000]);
    fs::write(&stop, whole).expect("the stop's record, whole again");
    looks(&mut carrier, &[63_000, 93_000, 123_000]);

    assert_eq!(
        told,
        vec![0, 0, 1, 0, 0, 0, 0],
        "a stop told of as left alone, whose record a look then can't read, \
         keeps when it was told: the three looks on end after the record reads \
         again last their minute and tell nothing within the hour, where a \
         stop kept here no longer and kept again is told of afresh"
    );
    drop(lock);
    let _ = fs::remove_dir_all(&state);
}
