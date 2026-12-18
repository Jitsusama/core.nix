//! What a pass waits for: the landing to hold the file that names
//! it before any part is sent, and its parts to lie there as that
//! file names them.

use super::super::{Outcome, pass, refusals};
use super::{HERE, Told, asked, fared, laid, named, packed};

// The landing takes a part only under an ahead file it holds, and
// gives a pass up after a few streams that staged nothing, so no
// send is asked before it says it holds the file.
#[test]
fn no_send_is_asked_until_the_landing_says_it_holds_the_file_that_names_the_pass() {
    let mut road = Told::packing([packed(3, 1)]);
    road.unheld = 2;
    road.names = Ok(vec![named(3, 1)]);
    road.sends = [Ok(vec![fared(3, 1, 300, true)])].into();
    road.lays = [laid(3)].into();

    let outcome = pass(&mut road, &asked());

    assert_eq!(outcome, Outcome::Stands(3), "the pass stands once it crossed");
    assert_eq!(
        road.did(),
        "pack, bind, held, wait moved, held, wait still, held, send 3, named 3, lay, keep 3",
        "the send is asked before the landing holds the file, or the wait for it is told \
         otherwise than as moved first and still after"
    );
}

#[test]
fn a_landing_that_never_holds_the_file_fails_the_pass_and_nothing_is_sent_or_laid() {
    let mut road = Told::packing([packed(3, 1)]);
    road.unheld = usize::MAX;
    road.waits = 2;

    let outcome = pass(&mut road, &asked());

    assert_eq!(
        outcome,
        Outcome::Failed(refusals::never_held(HERE, &asked(), 3)),
        "a landing that never held the file is said otherwise"
    );
    assert_eq!(
        road.did(),
        "pack, bind, held, wait moved, held, wait still, held, wait still",
        "a pass whose file never crossed is sent or laid all the same"
    );
}

// A look that finds no byte more than the one before says so to the
// wait, which gives the pass up once its parts stood still too long.
#[test]
fn parts_that_stand_still_are_waited_on_as_still_and_fail_the_pass_once_given_up() {
    let mut road = Told::packing([packed(3, 1)]);
    road.sends = [Ok(vec![fared(3, 1, 0, false)])].into();
    road.looks = [
        Ok(vec![fared(3, 1, 120, false)]),
        Ok(vec![fared(3, 1, 120, false)]),
    ]
    .into();
    road.waits = 2;

    let outcome = pass(&mut road, &asked());

    assert_eq!(
        outcome,
        Outcome::Failed(refusals::stood_still(HERE, &asked(), 3)),
        "parts that stood still are said otherwise"
    );
    assert_eq!(
        road.did(),
        "pack, bind, held, send 3, wait moved, fared 3, wait moved, fared 3, wait still",
        "a look that found no byte more is waited on as one that moved, or the pass is laid"
    );
}

// A node answers of a pass by its number, and a harness whose
// record was lost numbers a pass 1 again: parts that landed under
// that number are the earlier pass's. So what landed is held to the
// file as it stands, part for part, and never to a count.
#[test]
fn parts_that_landed_with_another_sum_than_the_file_names_now_fail_the_pass_unlaid() {
    let mut road = Told::packing([packed(1, 2)]);
    road.names = Ok(vec![named(1, 1), named(1, 2)]);
    let mut earlier = fared(1, 2, 300, true);
    earlier.landed = Some("the-sum-of-an-earlier-pass-1".to_owned());
    road.sends = [Ok(vec![fared(1, 1, 300, true), earlier])].into();

    let outcome = pass(&mut road, &asked());

    assert_eq!(
        outcome,
        Outcome::Failed(refusals::another_pass(HERE, &asked(), 1)),
        "parts landed with another sum are taken as the pass sent"
    );
    assert_eq!(
        road.did(),
        "pack, bind, held, send 1, named 1",
        "a pass whose parts aren't the file's is laid or kept"
    );
}

#[test]
fn parts_fewer_or_other_than_the_file_names_fail_the_pass_though_each_said_landed() {
    for names in [
        vec![named(3, 1), named(3, 2)],
        vec![named(3, 2)],
        Vec::new(),
    ] {
        let mut road = Told::packing([packed(3, 1)]);
        road.names = Ok(names.clone());
        road.sends = [Ok(vec![fared(3, 1, 300, true)])].into();

        let outcome = pass(&mut road, &asked());

        assert_eq!(
            outcome,
            Outcome::Failed(refusals::another_pass(HERE, &asked(), 3)),
            "one part landed where the file names {names:?}, and the pass is taken as sent"
        );
    }
}
