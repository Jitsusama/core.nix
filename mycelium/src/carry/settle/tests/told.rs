//! What a carry's session is told of trees that weren't let go: where
//! they stay, said by the name of the machine it was carried from.

use super::back::carried_from;
use super::*;

// Trees pi-carry held stay on the machine the carry was made from, and
// the session, read wherever it now runs, is told that machine by name.
#[test]
fn a_session_is_told_by_name_where_the_trees_pi_carry_held_may_be_let_go() {
    let carry = carried_from("osprey", 30);
    let held = Outcome::Held("a tree holds work".to_owned());
    assert_eq!(
        telling(&carry, None, &held),
        Some(
            "The trees your carry from osprey to tern left on osprey weren't let go; \
             pi-carry said: a tree holds work. pi-carry is asked again a day after, until \
             a week has passed since the carry; take what's in them, or let them go on \
             osprey, before then."
                .to_owned()
        ),
        "a session is told the machine its held trees stay on, by its name"
    );
}

// Trees kept for good are told the same way, by the machine's name.
#[test]
fn a_session_is_told_by_name_where_trees_kept_for_good_may_be_let_go() {
    let carry = carried_from("osprey", 30);
    let held = Outcome::Held("a tree holds work".to_owned());
    let kept = Outcome::Kept("a tree is checked out elsewhere".to_owned());
    assert_eq!(
        telling(&carry, Some(&held.said()), &kept),
        Some(
            "The trees your carry from osprey to tern left on osprey weren't let go; \
             pi-carry said: a tree is checked out elsewhere. They stay for good: take \
             what's in them, or let them go on osprey by hand."
                .to_owned()
        ),
        "a session is told the machine its kept trees stay on, by its name"
    );
}
