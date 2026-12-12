//! A resume typed where the stops' folder won't list and what reads
//! under the stop's name is no record of it: the stop stands by
//! nothing, so what it paused here is undone whole, and each machine
//! it reached is said to hold on until it is resumed there.

use std::fs;

use pineapple::pause::{self, Plan, Took};

use super::super::super::{asked_with, json, machine, plan, scratch};
use super::{HOLDS_ON, RECORD, Shut, stopped};

/// What reads under a stop's name and is no record of it: JSON that
/// is no object, and a record torn.
const NO_RECORD: [(&str, &str); 2] = [
    ("no-object", "[]"),
    ("torn", "{\"id\": \"stop-all-1\", \"resu"),
];

#[test]
fn what_reads_unlisted_as_no_record_of_its_stop_leaves_the_pause_undone_whole_here() {
    // A stop that reached no other machine: nothing but its own record
    // could fail its undo.
    let alone = Plan {
        machines: Vec::new(),
        mycelium: None,
        ..plan()
    };
    for (way, kept) in NO_RECORD {
        let name = format!("unlisted-{way}-alone");
        let (state, mut here) = (scratch(&name), machine());
        pause::stop(&alone, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
        fs::write(state.join(RECORD), kept).expect("what is no record");
        let Some(shut) = Shut::of(&state, "stops") else {
            let _ = fs::remove_dir_all(&state);
            return;
        };
        let took = pause::settle(&alone, &state, "here", 2, &mut here).expect("settles");
        let paused = json(&state.join("paused/stop-all-1.json"));
        assert!(
            took.len() == 1 && took[0].failed.is_empty() && paused["undone"] == 2,
            "{name}: what reads by name as no record of the stop is none, listed or \
             not, so a resume typed where the folder won't list undoes what the stop \
             paused here and marks it undone: {took:?} {paused}"
        );
        drop(shut);
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn what_reads_unlisted_as_no_record_of_its_stop_asks_no_machine_the_stop_reached() {
    for (way, kept) in NO_RECORD {
        let name = format!("unlisted-{way}");
        let (state, mut here) = stopped(&name);
        fs::write(state.join(RECORD), kept).expect("what is no record");
        let Some(shut) = Shut::of(&state, "stops") else {
            let _ = fs::remove_dir_all(&state);
            return;
        };
        here.asked.clear();
        let took = pause::settle(&plan(), &state, "here", 2, &mut here).expect("settles");
        let paused = json(&state.join("paused/stop-all-1.json"));
        let mac: Vec<&Took> = took.iter().filter(|one| one.machine == "mac").collect();
        assert!(
            took[0].failed.is_empty()
                && mac.len() == 1
                && mac[0].failed == [HOLDS_ON]
                && asked_with(&here, "machine=mac").is_empty()
                && paused["undone"].is_null(),
            "{name}: and the Mac the stop reached is asked nothing and said to hold on \
             until it is resumed there, not that the stop stands here unlisted, the \
             pause kept for it: {took:?} {paused} {:?}",
            here.asked
        );
        drop(shut);
        let _ = fs::remove_dir_all(&state);
    }
}
