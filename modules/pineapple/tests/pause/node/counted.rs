//! The looks on end that leave one of Joel's stops on everything
//! alone under a held lock, counted across looks that ask no lock
//! for the stop: one that can't read its record as it begins, and
//! one that reads it then as other than it reads at the stop's turn.
//! Each ends the looks on end and keeps when the stop was last told
//! of.

use std::fs::{self, File};
use std::path::PathBuf;

use pineapple::pause::carry::{AGAIN_MS, Carried, Carrier, Gift, PassedOver};
use pineapple::pause::{self, Plan};
use serde_json::{Value, json};

use super::super::carry::{gave_in, keep};
use super::super::{FORKS, Machine, asked_with, json, machine, scratch};
use super::each_realm::in_two_realms;
use super::every::ALL;
use super::later::pressed_alone;
use super::meanwhile::lock_of;
use super::pressing::{ONLY_HERE, WhenAsked};
use super::{look, naming, runs_on};

/// The words a look asks its listing of the machines by.
const LISTING: &str = "mycelium sessions";

/// One of Joel's stops on everything pressed alone, with where its
/// record is kept and what that says, and the pause folder's lock
/// held as by a holder that hangs.
struct Alone {
    state: PathBuf,
    named: Plan,
    here: Machine,
    carrier: Carrier,
    stop: PathBuf,
    whole: String,
    lock: File,
}

impl Alone {
    /// A stop pressed alone under the scratch folder `name`, its
    /// lock held.
    fn under(name: &str) -> Self {
        let state = scratch(name);
        let (here, carrier) = pressed_alone(&state, 1);
        let stop = state.join(format!("stops/{ALL}.json"));
        let whole = fs::read_to_string(&stop).expect("the stop's record");
        let lock = lock_of(&state);
        lock.lock().expect("held as by a holder that hangs");
        Self {
            state,
            named: naming(&["bare"]),
            here,
            carrier,
            stop,
            whole,
            lock,
        }
    }

    /// The stops left alone that each look at `ats` tells of.
    fn looks(&mut self, ats: &[u64]) -> Vec<Vec<PassedOver>> {
        ats.iter()
            .map(|at| {
                let (named, state) = (&self.named, &self.state);
                look(&mut self.carrier, named, state, *at, &mut self.here);
                self.carrier.take_passed_over()
            })
            .collect()
    }

    /// One look at `at` that asks no lock for the stop: its record
    /// is torn before the look begins or, `at_its_turn`, as the look
    /// asks its listing of the machines, which it asks once the
    /// stops are read and before any is given. Answers what the look
    /// gave, the record whole again after it.
    fn torn_look(&mut self, at: u64, at_its_turn: bool) -> Vec<Carried> {
        let stop = &self.stop;
        let tear = || fs::write(stop, "{").expect("the stop's record, torn");
        let listed = asked_with(&self.here, LISTING).len();
        let mut here = WhenAsked {
            machine: std::mem::replace(&mut self.here, machine()),
            at: LISTING,
            then: None,
        };
        if at_its_turn {
            here.then = Some(Box::new(|_| tear()));
        } else {
            tear();
        }
        let (gives, listing) = {
            let _held = FORKS
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            self.carrier
                .carry(&self.named, &self.state, "here", at, &mut here)
        };
        self.here = here.after();
        fs::write(&self.stop, &self.whole).expect("the stop's record, whole again");
        assert!(listing.is_empty(), "every machine was listed: {listing:?}");
        assert_eq!(
            asked_with(&self.here, LISTING).len() - listed,
            usize::from(at_its_turn),
            "a look that can't read the stop's record as it begins lists no \
             machine, and one that reads it lists them once, the record torn \
             as it does"
        );
        gives
    }

    /// Lets the lock go and clears the scratch folder.
    fn done(self) {
        drop(self.lock);
        let _ = fs::remove_dir_all(&self.state);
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
        let mut alone = Alone::under(folder);
        let before = alone.looks(&[1_000, 31_000]);
        let torn = alone.torn_look(45_000, at_its_turn);
        let minute = 1_001 + AGAIN_MS;
        let after = alone.looks(&[minute, minute + 30_000, minute + AGAIN_MS]);

        assert_eq!(
            (torn, before, after, runs_on(&alone.here, "bare")),
            (
                vec![],
                vec![vec![], vec![]],
                vec![
                    vec![],
                    vec![],
                    vec![PassedOver {
                        name: ALL.to_owned(),
                        gift: Gift::Stop,
                    }]
                ],
                0
            ),
            "a look that {case} asks no lock for it, so the two held looks \
             before it and the one after aren't three on end: the look a minute \
             in, which is told of where the record reads throughout, tells \
             nothing, and the looks after the record reads again count their \
             own three and minute"
        );
        alone.done();
    }
}

#[test]
fn a_stop_told_of_as_left_alone_is_told_no_second_time_after_a_look_that_asks_no_lock() {
    let rows = [
        ("node-counted-told-unread", false, "can't read as it begins"),
        (
            "node-counted-told-moved",
            true,
            "reads as it begins and can't at the stop's turn",
        ),
    ];

    for (folder, at_its_turn, case) in rows {
        let mut alone = Alone::under(folder);
        let mut told = alone.looks(&[1_000, 31_000, 61_000]);
        alone.torn_look(62_000, at_its_turn);
        told.push(alone.carrier.take_passed_over());
        told.extend(alone.looks(&[63_000, 93_000, 123_000]));

        // A stop kept here no longer and kept again is told of afresh:
        // `a_stop_kept_again_under_its_name_counts_its_minute_afresh`
        // (pressing.rs).
        assert_eq!(
            told.iter().map(Vec::len).collect::<Vec<_>>(),
            vec![0, 0, 1, 0, 0, 0, 0],
            "a stop told of as left alone, whose record a look then {case}, \
             keeps when it was told: the three looks on end after the record \
             reads again last their minute and tell nothing within the hour"
        );
        alone.done();
    }
}

#[test]
fn a_resume_each_machine_holds_in_its_realm_is_left_alone_untold_under_a_held_lock() {
    let state = scratch("node-counted-held-in-realm");
    let mut here = machine();
    here.says.insert("sessions", vec![ONLY_HERE.to_owned()]);
    pause::stop(&naming(&[]), &state, ALL, "here", 1, &mut here).expect("stops");
    let mut carrier = Carrier::default();
    let named = Plan {
        realms: vec!["work".to_owned()],
        ..naming(&["room"])
    };
    let mut given = look(&mut carrier, &named, &state, 1_000, &mut here);
    let said = state.join(format!("stops/{ALL}.json"));
    let mut ended = json(&said);
    ended["resumed"] = json!({"at": 1_500, "by": "joel"});
    fs::write(&said, ended.to_string()).expect("the stop kept as resumed");
    given.extend(look(&mut carrier, &named, &state, 2_000, &mut here));
    let lock = lock_of(&state);
    lock.lock().expect("held as by a holder that hangs");

    let minute = 3_000 + AGAIN_MS;
    let told: Vec<Vec<PassedOver>> = [3_000, 33_000, minute]
        .iter()
        .map(|at| {
            look(&mut carrier, &named, &state, *at, &mut here);
            carrier.take_passed_over()
        })
        .collect();

    assert_eq!(
        (given, told),
        (
            vec![
                gave_in(ALL, "room", "work", Gift::Stop),
                gave_in(ALL, "room", "work", Gift::Resume)
            ],
            vec![vec![], vec![], vec![]]
        ),
        "a machine noted as holding the stop's resume in the realm it is \
         listed in is owed nothing, so three looks on end under a held lock, \
         a minute through, leave the stop alone and tell of none"
    );
    drop(lock);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_name_owed_in_one_of_its_realms_alone_is_told_as_left_alone_under_a_held_lock() {
    for (gift, folder, pressed) in [
        (Gift::Resume, "node-counted-owed-resume", true),
        (Gift::Stop, "node-counted-owed-stop", true),
        (Gift::Stop, "node-counted-owed-elsewhere", false),
    ] {
        let state = scratch(folder);
        let mut here = machine();
        if pressed {
            here.says.insert("sessions", vec![ONLY_HERE.to_owned()]);
            pause::stop(&naming(&[]), &state, ALL, "here", 1, &mut here).expect("stops");
            here.says.remove("sessions");
        } else {
            // Pressed on another machine, so no press's road here
            // asks it, and the note alone says whom it is owed.
            keep(&state, ALL, &pause::record(ALL, "mac", 1));
            fs::create_dir_all(state.join("paused")).expect("a pause folder");
            File::create(state.join("paused/.lock")).expect("the folder's lock");
        }
        let said = state.join(format!("stops/{ALL}.json"));
        let mut record = json(&said);
        if gift == Gift::Resume {
            record["resumed"] = json!({"at": 1_500, "by": "joel"});
            fs::write(&said, record.to_string()).expect("the stop kept as resumed");
        }
        // The builder holds the record in one realm, and the Mac
        // beside it; in its other realm the builder is noted as
        // holding nothing of a resume, and not at all of a stop.
        let holds = |machine: &str, realm: &str, holds: &Value| {
            let asked = false;
            json!({"machine": machine, "realm": realm, "asked": asked, "holds": holds})
        };
        let mut machines = vec![
            holds("builder", "work", &record),
            holds("mac", "work", &record),
        ];
        if gift == Gift::Resume {
            machines.push(holds("builder", "personal", &Value::Null));
        }
        fs::create_dir_all(state.join("carried")).expect("a folder for the note");
        let note = json!({"machines": machines, "sent": 5});
        fs::write(state.join(format!("carried/{ALL}.json")), note.to_string())
            .expect("a note of the stop");
        let mut carrier = Carrier::default();
        let lock = lock_of(&state);
        lock.lock().expect("held as by a holder that hangs");

        let minute = 3_000 + AGAIN_MS;
        let told: Vec<Vec<PassedOver>> = [3_000, 33_000, minute]
            .iter()
            .map(|at| {
                look(&mut carrier, &in_two_realms(), &state, *at, &mut here);
                carrier.take_passed_over()
            })
            .collect();

        let passed = PassedOver {
            name: ALL.to_owned(),
            gift,
        };
        assert_eq!(
            told,
            vec![vec![], vec![], vec![passed]],
            "a name noted as holding the record in one realm is owed it all the \
             same in its other, which the note reads apart, so three looks on \
             end under a held lock, a minute through, tell of it passed over: \
             by the looks that leave it alone, or, of a stop pressed here, by \
             its press's road, which meets the lock ({folder})"
        );
        drop(lock);
        let _ = fs::remove_dir_all(&state);
    }
}
