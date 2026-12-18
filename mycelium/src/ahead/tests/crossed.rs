//! What a pass does where its parts reach the landing before its
//! ahead file has: the landing takes no part until it holds the
//! file that names it, and that file crosses the two machines'
//! link a look after the bind.

use super::super::{Outcome, pass};
use super::{Told, asked, fared, laid, named, packed};
use crate::wire::BulkPart;

/// Part 1 of pass 3 as the landing gave it up, holding no ahead
/// file from skiff that names it.
fn uncrossed() -> BulkPart {
    let mut part = fared(3, 1, 0, false);
    let words = crate::bulk::refusals::no_ahead_file("tern", "skiff", &part.file);
    part.refused = Some(words);
    part
}

// The harm: a bind is answered as the mark is written, and the
// ahead file crosses to the landing at the next look of the two
// machines' link, so a send asked at once was refused there and
// failed the pass, which left its carry to bring the scratch whole.
// The landing's refusal ends on its way, that the pass be sent
// again once the file has crossed, and the hands take it.
#[test]
fn a_part_refused_until_its_ahead_file_has_crossed_is_sent_again_and_the_pass_stands() {
    let mut road = Told::packing([Ok(packed(3, 1))]);
    road.names = Ok(vec![named(3, 1)]);
    road.sends = [
        Ok(vec![uncrossed()]),
        Ok(vec![uncrossed()]),
        Ok(vec![fared(3, 1, 300, true)]),
    ]
    .into();
    road.lays = [Ok(laid(3))].into();

    let outcome = pass(&mut road, &asked());

    assert_eq!(
        outcome,
        Outcome::Stands(3),
        "the pass stands once the landing held its ahead file and took its part"
    );
    assert_eq!(
        road.did(),
        "pack, bind, send 3, wait still, send 3, wait still, send 3, named 3, lay, keep 3",
        "the send is asked again after a wait that counts the parts as still, and no look \
         is made of a send the landing gave up"
    );
}

// Waited on as parts that stand still are, so a file that never
// crosses holds a pass, and the carry behind it, no longer than
// still parts do: the pass then fails in the landing's own words,
// which say what was missing.
#[test]
fn a_pass_whose_ahead_file_never_crosses_is_given_up_in_the_landings_words() {
    let mut road = Told::packing([Ok(packed(3, 1))]);
    road.sends = [Ok(vec![uncrossed()]), Ok(vec![uncrossed()])].into();
    road.waits = 1;

    let outcome = pass(&mut road, &asked());

    assert_eq!(
        outcome,
        Outcome::Failed(uncrossed().refused.expect("it was refused")),
        "the landing's words, once the wait gives the pass up"
    );
    assert_eq!(
        road.did(),
        "pack, bind, send 3, wait still, send 3, wait still",
        "it is sent again for as long as the wait grants, and nothing is laid"
    );
}
