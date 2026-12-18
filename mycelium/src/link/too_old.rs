//! The words an asker hears where an end, or a link, is too old to be
//! asked a build by name.
//!
//! PROTOCOL.md writes each whole, and what holds the document to the
//! program's words is a test outside the crate (tests/written.rs),
//! which the checks a merge waits for run and which calls only what
//! the crate makes public. So each is worded here, where the end
//! that refuses and the node's side of its link both take it from.

/// What the asker at a machine beside `other` hears where `other`'s end
/// doesn't say it hands on a brake.
#[must_use]
pub fn hands_on_no_brake(other: &str) -> String {
    format!(
        "{other}'s mycelium is too old to be asked a build by a room beside it: it hands on \
         no brake, so nothing but a hand at {other} could hold it there"
    )
}

/// What the asker at `here` hears where `other`'s end doesn't say it
/// holds every take that names it. What renews that end goes by who
/// dialled: one `here` dialled is a process `other`'s way in started,
/// which only a dial replaces, and one that dialled `here` is its
/// node's own (council 000191, F15).
#[must_use]
pub fn says_no_hold(here: &str, other: &str, dialled_from_here: bool) -> String {
    let renewed = if dialled_from_here {
        format!("{other}'s way in starts a newer build and {here} dials it again")
    } else {
        format!("{other}'s node runs a newer build")
    };
    format!(
        "{other}'s end of its link with {here} is too old to be asked a build by a room \
         beside it: it doesn't say it holds every take that names it as one passed on, so \
         one it heard before it heard what {here} is could pass its mark. Ask at {other} \
         itself, or again once {renewed}"
    )
}

/// What a node answers a build asked of `machine` by name where its
/// link there doesn't say its end asks one only of an end that holds
/// it.
#[must_use]
pub fn handed_none_by_name(machine: &str) -> String {
    format!(
        "{machine}'s link here is too old to be handed a build asked of it by name: its end \
         would ask one of a room that doesn't say it holds it. It runs the build this \
         machine's way in started it as when {machine} dialled, and is renewed as {machine} \
         dials again once that way in starts a newer build"
    )
}
