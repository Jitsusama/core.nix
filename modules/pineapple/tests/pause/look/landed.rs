//! What a look says of a machine its own give failed at: that it may
//! hold what was given from that ask, where the failure is one that
//! may have landed all the same, whether a stop, its resume or its
//! end. One that can't have landed says nothing of it (`afresh.rs`),
//! nor does one its node refused (`node/refused.rs`).

use std::fs;

use pineapple::pause::carry::{AGAIN_MS, Looking};

use super::super::again::C1;
use super::super::carry::{heard, keep};
use super::super::{Machine, machine, resumed, scratch};
use super::look;

#[test]
fn a_give_that_fails_once_it_ran_says_its_machine_may_hold_it_from_that_ask() {
    let state = scratch("look-landed-ran");
    let mut here = Machine {
        refusing: Some("machine=mac"),
        ..machine()
    };
    let mut looking = Looking::default();
    keep(&state, C1, &heard("slack:C1:1.000000"));
    let stop = look(&mut looking, &state, 0, &mut here);
    resumed(&state, 1_000);
    let resume = look(&mut looking, &state, AGAIN_MS, &mut here);
    fs::remove_file(state.join("stops").join(format!("{C1}.json"))).expect("kept no longer");
    let end = look(&mut looking, &state, 2 * AGAIN_MS, &mut here);
    let failing = |what: &str| {
        vec![format!(
            "<4>couldn't give mac {what} {C1}, which it may hold from this ask, tried \
             again in a minute, told again hourly while it fails the same way: refused \
             here"
        )]
    };
    assert_eq!(
        [stop, resume, end],
        [
            failing("the stop"),
            failing("the resume of"),
            failing("the end of")
        ],
        "a run that ran on the Mac and failed may have left there what it was given, \
         so the line of each give says the Mac may hold it from that ask: the stop, \
         which may hold its agents, and then its resume and its end, each owed since \
         the one before may have landed, and each of which may have let them go"
    );
    let _ = fs::remove_dir_all(&state);
}
