//! A pass taken once more, whole: where the harness or the landing
//! says only a pass that holds the scratch whole can stand next, as
//! a machine that lost the passes before it does, and that it is
//! taken so once and no more.

use super::super::{Laid, Outcome, Unpacked, pass};
use super::{Told, asked, fared, laid, named, packed};

/// The harness's word that it packed none and only a whole pass
/// can be packed next, for `why`.
fn whole_next(why: &str) -> Result<super::super::Packed, Unpacked> {
    Err(Unpacked {
        why: why.to_owned(),
        whole_next: true,
    })
}

#[test]
fn a_harness_that_says_only_a_whole_pass_can_be_next_is_asked_once_more_for_one() {
    let mut road = Told::packing([
        whole_next("the record of its passes is lost"),
        Ok(packed(1, 1)),
    ]);
    road.names = Ok(vec![named(1, 1)]);
    road.sends = [Ok(vec![fared(1, 1, 300, true)])].into();
    road.lays = [Ok(laid(1))].into();

    let outcome = pass(&mut road, &asked());

    assert_eq!(
        outcome,
        Outcome::Stands(1),
        "the pass that holds the scratch whole stands once it crossed"
    );
    assert_eq!(
        road.did(),
        "pack, pack whole, bind, send 1, named 1, lay, keep 1",
        "a harness that asks for a whole pass isn't asked one, or is asked it otherwise"
    );
}

// A landing that lost the folder a pass builds on lays none of it
// and says so: the pass before is none to build on, so the scratch
// goes again, whole.
#[test]
fn a_landing_that_says_only_a_whole_pass_can_be_laid_next_has_the_pass_taken_again_whole() {
    let mut road = Told::packing([Ok(packed(4, 0)), Ok(packed(5, 1))]);
    road.names = Ok(vec![named(5, 1)]);
    road.sends = [Ok(vec![fared(5, 1, 300, true)])].into();
    road.lays = [
        Ok(Laid {
            pass: None,
            whole_next: true,
            why: Some("the pass it follows doesn't stand here".to_owned()),
            ..Laid::default()
        }),
        Ok(laid(5)),
    ]
    .into();

    let outcome = pass(&mut road, &asked());

    assert_eq!(
        outcome,
        Outcome::Stands(5),
        "the whole pass stands where the one before it couldn't be laid"
    );
    assert_eq!(
        road.did(),
        "pack, bind, lay, pack whole, bind, send 5, named 5, lay, keep 5",
        "a pass the landing couldn't build on is kept as landed, or isn't taken again whole"
    );
}

#[test]
fn a_whole_pass_that_is_asked_whole_again_fails_and_no_third_is_taken() {
    let mut road = Told::packing([
        whole_next("the record of its passes is lost"),
        whole_next("its scratch changed under the pass"),
    ]);

    let outcome = pass(&mut road, &asked());

    assert_eq!(
        outcome,
        Outcome::Failed(
            "skiff packed no pass ahead of 0193-ab: its scratch changed under the pass; ask \
             for it again, or carry the session with no pass"
                .to_owned()
        ),
        "a whole pass that failed is said otherwise than in its own failure's words"
    );
    assert_eq!(
        road.did(),
        "pack, pack whole",
        "a pass is taken more than once more, whole"
    );
}

#[test]
fn a_whole_pass_the_landing_cant_lay_fails_in_the_landings_words_and_no_third_is_taken() {
    let unlaid = || {
        Ok(Laid {
            pass: None,
            whole_next: true,
            why: Some("its disk is past its line".to_owned()),
            ..Laid::default()
        })
    };
    let mut road = Told::packing([Ok(packed(4, 0)), Ok(packed(5, 0))]);
    road.lays = [unlaid(), unlaid()].into();

    let outcome = pass(&mut road, &asked());

    assert_eq!(
        outcome,
        Outcome::Failed(
            "tern laid no pass 5 of 0193-ab: its disk is past its line; ask for it again, or \
             carry the session with no pass"
                .to_owned()
        ),
        "a whole pass the landing couldn't lay is said otherwise"
    );
    assert_eq!(
        road.did(),
        "pack, bind, lay, pack whole, bind, lay",
        "a pass is taken more than once more, whole, or the whole one is kept as landed"
    );
}
