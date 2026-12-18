//! The steps of a pass that goes well, each kind of pass in the
//! order its steps are taken and with the steps it leaves out.

use super::super::{Laid, Outcome, Packed, pass, refusals};
use super::{Told, asked, fared, laid, named, packed};

#[test]
fn a_pass_with_parts_is_bound_sent_laid_and_kept_in_that_order() {
    let mut road = Told::packing([Ok(packed(3, 2))]);
    road.names = Ok(vec![named(3, 1), named(3, 2)]);
    road.sends = [Ok(vec![fared(3, 1, 0, false), fared(3, 2, 0, false)])].into();
    road.looks = [
        Ok(vec![fared(3, 1, 300, true), fared(3, 2, 120, false)]),
        Ok(vec![fared(3, 1, 300, true), fared(3, 2, 300, true)]),
    ]
    .into();
    road.lays = [Ok(laid(3))].into();

    let outcome = pass(&mut road, &asked());

    assert_eq!(
        outcome,
        Outcome::Stands(3),
        "a pass packed, sent, laid and kept stands whole at the landing by its number"
    );
    assert_eq!(
        road.did(),
        "pack, bind, send 3, wait moved, fared 3, wait moved, fared 3, named 3, lay, \
         keep 3",
        "the steps of a pass are taken in another order, or one of them twice or never"
    );
}

// The harness says a pass stands by what it kept, and a landing
// takes away a pass no lay named for a day: an order numbered on
// the harness's word alone would start its session where no pass
// stands. So the landing is asked to lay it all the same, which
// answers at once where it holds it, and only that answer says the
// pass stands.
#[test]
fn a_pass_the_harness_says_stands_is_asked_laid_and_stands_on_the_landings_word() {
    let mut road = Told::packing([Ok(Packed::Stands {
        pass: 2,
        renamed: false,
    })]);
    road.lays = [Ok(laid(2))].into();

    let outcome = pass(&mut road, &asked());

    assert_eq!(
        outcome,
        Outcome::Stands(2),
        "where nothing changed since a pass the landing holds, that pass stands"
    );
    assert_eq!(
        road.did(),
        "pack, lay",
        "a pass that stands already is bound, sent or kept again, or the landing isn't asked"
    );
}

// A landing that holds the pass no more says only a whole pass can
// stand next, and the hands take one: the session's order then
// numbers a pass that is there.
#[test]
fn a_pass_the_harness_says_stands_that_the_landing_holds_no_more_is_taken_again_whole() {
    let mut road = Told::packing([
        Ok(Packed::Stands {
            pass: 2,
            renamed: false,
        }),
        Ok(packed(3, 0)),
    ]);
    let gone = Laid {
        whole_next: true,
        why: Some("no pass of it stands here".to_owned()),
        ..Laid::default()
    };
    road.lays = [Ok(gone), Ok(laid(3))].into();

    let outcome = pass(&mut road, &asked());

    assert_eq!(
        outcome,
        Outcome::Stands(3),
        "the whole pass taken in its place stands"
    );
    assert_eq!(
        road.did(),
        "pack, lay, pack whole, bind, lay, keep 3",
        "a pass the landing holds no more isn't taken again whole, each step in its order"
    );
}

// Where the landing answers anything else, no pass stands: its
// word of another pass, of none, or no word at all each fail the
// pass, so the session's order numbers none.
#[test]
fn a_pass_the_harness_says_stands_fails_where_the_landing_says_another_or_none() {
    let stands = || {
        Told::packing([Ok(Packed::Stands {
            pass: 2,
            renamed: false,
        })])
    };
    let none = Laid {
        why: Some("its folder is gone".to_owned()),
        ..Laid::default()
    };
    let unreached = "skiff asked nothing, so no pass was laid".to_owned();
    for (answer, why) in [
        (
            Ok(laid(1)),
            refusals::another_laid("skiff", &asked(), (2, 1)),
        ),
        (
            Ok(none),
            refusals::unlaid(&asked(), 2, "its folder is gone"),
        ),
        (Err(unreached.clone()), unreached),
    ] {
        let mut road = stands();
        road.lays = [answer].into();

        let outcome = pass(&mut road, &asked());

        assert_eq!(
            outcome,
            Outcome::Failed(why),
            "a pass the landing doesn't say stands is taken as standing"
        );
        assert_eq!(road.did(), "pack, lay", "and more is asked for it");
    }
}

#[test]
fn a_scratch_no_pass_is_due_for_says_why_in_the_harnesss_words_and_asks_nothing_more() {
    let why = "it packs and lays within two seconds of a move";
    let mut road = Told::packing([Ok(Packed::Not(why.to_owned()))]);

    let outcome = pass(&mut road, &asked());

    assert_eq!(
        outcome,
        Outcome::Not(why.to_owned()),
        "no pass is due, which is said otherwise than in the harness's words"
    );
    assert_eq!(road.did(), "pack", "a pass not due is taken further");
}

// The file of a pass that stands, written anew, names the session's
// trees anew: the landing reads it again, and nothing of the scratch
// crosses or is kept for it.
#[test]
fn a_pass_whose_file_was_written_anew_is_bound_and_laid_and_neither_sent_nor_kept() {
    let mut road = Told::packing([Ok(Packed::Stands {
        pass: 2,
        renamed: true,
    })]);
    road.lays = [Ok(laid(2))].into();

    let outcome = pass(&mut road, &asked());

    assert_eq!(
        outcome,
        Outcome::Stands(2),
        "the pass stands as it stood, once the landing read its file again"
    );
    assert_eq!(
        road.did(),
        "pack, bind, lay",
        "a pass whose file alone was written anew takes other steps than the bind and the lay"
    );
}

// A pass of no scratch names the session's trees and holds nothing of the
// scratch, so the landing is asked to lay it and no pass of the
// scratch stands there: the carry is ordered with none.
#[test]
fn a_pass_of_no_scratch_is_bound_and_laid_and_no_pass_of_the_scratch_stands() {
    let mut road = Told::packing([Ok(Packed::Pass {
        pass: 1,
        parts: 0,
        no_scratch: true,
    })]);
    road.lays = [Ok(Laid {
        pass: Some(1),
        no_scratch: true,
        ..Laid::default()
    })]
    .into();

    let outcome = pass(&mut road, &asked());

    assert_eq!(
        outcome,
        Outcome::Not(refusals::NO_SCRATCH.to_owned()),
        "a pass of no scratch leaves a pass standing, or fails"
    );
    assert_eq!(
        road.did(),
        "pack, bind, lay",
        "a pass of no scratch is sent, kept or packed again whole"
    );
}

// The landing reads the pass it lays, and its word that it holds
// nothing of the scratch stands over the harness's: a pass numbered
// in an order there would leave out files the landing never held.
#[test]
fn a_pass_the_landing_says_holds_no_scratch_stands_as_none_and_is_never_kept() {
    let mut road = Told::packing([Ok(packed(2, 1))]);
    road.names = Ok(vec![named(2, 1)]);
    road.sends = [Ok(vec![fared(2, 1, 300, true)])].into();
    road.lays = [Ok(Laid {
        pass: Some(2),
        no_scratch: true,
        ..Laid::default()
    })]
    .into();

    let outcome = pass(&mut road, &asked());

    assert_eq!(
        outcome,
        Outcome::Not(refusals::NO_SCRATCH.to_owned()),
        "a pass the landing says holds no scratch is said to stand"
    );
    assert_eq!(
        road.did(),
        "pack, bind, send 2, named 2, lay",
        "a pass the landing says holds no scratch is kept as landed"
    );
}

// A pass may hold no part: only paths gone since the pass before.
#[test]
fn a_pass_of_no_part_is_bound_laid_and_kept_and_no_send_is_asked() {
    let mut road = Told::packing([Ok(packed(4, 0))]);
    road.lays = [Ok(laid(4))].into();

    let outcome = pass(&mut road, &asked());

    assert_eq!(outcome, Outcome::Stands(4), "a pass of no part stands too");
    assert_eq!(
        road.did(),
        "pack, bind, lay, keep 4",
        "a pass of no part asks a send, or isn't kept as landed"
    );
}
