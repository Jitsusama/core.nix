//! What a look says of a machine its own give failed at, where the
//! failure is one that may have landed all the same: of a stop, that
//! the machine may hold it from that ask; of its resume or its end,
//! that the ask may have landed, since either let the stop go. One
//! that can't have landed says nothing of it (`afresh.rs`), nor does
//! one its node refused (`node/refused.rs`).

use std::fs;

use pineapple::pause::carry::{AGAIN_MS, Looking};

use super::super::again::C1;
use super::super::carry::{heard, keep};
use super::super::{DROPPED, Machine, machine, resumed, scratch};
use super::look;

#[test]
fn a_give_that_fails_once_it_ran_says_its_machine_may_hold_it_from_that_ask() {
    let state = scratch("look-landed-ran");
    let mut here = Machine {
        dropped: Some("machine=mac"),
        ..machine()
    };
    let mut looking = Looking::default();
    keep(&state, C1, &heard("slack:C1:1.000000"));
    let stop = look(&mut looking, &state, 0, &mut here);
    resumed(&state, 1_000);
    let resume = look(&mut looking, &state, AGAIN_MS, &mut here);
    fs::remove_file(state.join("stops").join(format!("{C1}.json"))).expect("kept no longer");
    let end = look(&mut looking, &state, 2 * AGAIN_MS, &mut here);
    let failing = |what: &str, may: &str| {
        vec![format!(
            "<4>couldn't give mac {what} {C1}, {may}, tried again in a minute, told \
             again hourly while it fails the same way: {DROPPED}"
        )]
    };
    assert_eq!(
        [stop, resume, end],
        [
            failing("the stop", "which it may hold from this ask"),
            failing("the resume of", "though this ask may have landed"),
            failing("the end of", "though this ask may have landed"),
        ],
        "a run whose link dropped once it began on the Mac may have left there what \
         it was given. The stop's line says the Mac may hold it from that ask. Its \
         resume and its end, each owed since the one before may have landed, may \
         have let its agents go, so their lines say the ask may have landed and \
         not that the Mac may hold what is named"
    );
    let _ = fs::remove_dir_all(&state);
}
