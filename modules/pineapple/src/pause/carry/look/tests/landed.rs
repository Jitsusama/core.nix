//! The line of a machine that took the stop by the press's road,
//! where only how it took it couldn't be noted: said as given the
//! stop and asked again, apart from one that couldn't be given it.

use super::super::carried_line;
use super::one;
use crate::pause::carry::{AGAIN_MS, Carried, Gift};

#[test]
fn a_machine_that_took_the_stop_unnoted_is_said_as_given_it_and_asked_again() {
    let why = "couldn't note how it took the stop: the pause's folder is held by another";
    let untaken = one(Gift::Stop, Some(why));
    let taken = Carried {
        landed: true,
        ..untaken.clone()
    };
    assert_eq!(
        [&taken, &untaken].map(|one| carried_line(one, AGAIN_MS)),
        [
            format!(
                "<4>gave gone the stop joel-1, yet it is asked again in a minute, told \
                 again hourly while it fails the same way: {why}"
            ),
            format!(
                "<4>couldn't give gone the stop joel-1, tried again in a minute, told \
                 again hourly while it fails the same way: {why}"
            )
        ],
        "a machine that holds the stop, the note of how it took it failing, is \
         said as given it and asked again, and one that failed as not given it"
    );
}
