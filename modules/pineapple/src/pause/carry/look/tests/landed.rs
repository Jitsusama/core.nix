//! The line of a machine that took the stop by the press's road,
//! where only how it took it couldn't be noted: said as given the
//! stop and asked again, apart from one that couldn't be given it,
//! and from one that couldn't be and may hold it from that ask,
//! one before or either. Each is rationed as the failure it tells
//! of.

use super::super::{Told, carried_line};
use super::one;
use crate::pause::carry::{AGAIN_MS, Carried, Gift, Landed};
use crate::pause::later::UNNOTED;

/// A give of the stop [`one`] names that failed for `why`, with
/// what is known of its machine holding it all the same.
fn failing(why: &str, landed: Landed) -> Carried {
    Carried {
        landed,
        ..one(Gift::Stop, Some(why))
    }
}

#[test]
fn a_machine_that_took_the_stop_unnoted_is_said_as_given_it_and_asked_again() {
    let why = format!("{UNNOTED}: the pause's folder is held by another");
    let known = [
        Landed::Now,
        Landed::MayThis,
        Landed::MayBefore,
        Landed::MayEither,
        Landed::No,
    ];
    let lines = known.map(|landed| carried_line(&failing(&why, landed), AGAIN_MS));
    assert_eq!(
        lines,
        [
            "<4>gave gone the stop joel-1, yet it is asked again in a minute, told again \
             hourly while its note fails the same way: couldn't note how it took the \
             stop, so it stays named as asked, which a resume undoes: the pause's \
             folder is held by another"
                .to_owned(),
            format!(
                "<4>couldn't give gone the stop joel-1, which it may hold from this \
                 ask, tried again in a minute, told again hourly while it fails the \
                 same way: {why}"
            ),
            format!(
                "<4>couldn't give gone the stop joel-1, which it may hold from an ask \
                 before, tried again in a minute, told again hourly while it fails the \
                 same way: {why}"
            ),
            format!(
                "<4>couldn't give gone the stop joel-1, which it may hold from this ask \
                 or one before, tried again in a minute, told again hourly while it \
                 fails the same way: {why}"
            ),
            format!(
                "<4>couldn't give gone the stop joel-1, tried again in a minute, told \
                 again hourly while it fails the same way: {why}"
            ),
        ],
        "a machine that holds the stop, the note of how it took it failing, is said \
         as given it and asked again, in the words the press's road gives; one that \
         failed where that ask, one before or either may have landed, as one that \
         may hold it from that; and one that failed, as not given it"
    );
}

#[test]
fn a_give_that_landed_unnoted_is_rationed_as_the_failure_it_tells_of() {
    let mut told = Told::default();
    let failures: Vec<bool> = (0..4)
        .map(|nth| told.tells(&failing(&format!("down {nth}"), Landed::No), nth))
        .collect();
    let landed = failing(UNNOTED, Landed::Now);
    let held_back = told.tells(&landed, 4);
    let given = told.tells(&one(Gift::Stop, None), 5);
    let afresh = told.tells(&landed, 6);
    assert_eq!(
        (failures, held_back, given, afresh),
        (vec![true; 4], false, true, true),
        "four lines told of a machine within the hour are its ration, a give that \
         landed unnoted counted among them, so the fifth goes untold; the give once \
         noted is told as any that worked, and frees the ration"
    );
}
