//! When the look of a machine told to empty says a session has ended:
//! once its looks have read it so for ten minutes on end.
//!
//! A session's record reads ended for a moment while its holder begins
//! again, and for as long as a carry another node made takes it across.
//! One look's reading so says nothing of whether the machine still
//! holds it, and a program that stops a machine whose every row says
//! `ended` would stop one whose sessions were on their way back. Each
//! case has skiff's node look more than once, at the times it names
//! after the cases' present.

use jiff::SignedDuration;
use serde_json::{Value, json};

use super::super::carriable;
use super::ended::stays_ended;
use super::set_apart::{ended, node_hands};
use super::{carry_of, emptying_beside, look_when, stays, worker};
use crate::carry::ease::tests::now;
use crate::carry::easing::Easing;
use crate::facts::Machine;
use crate::record::Session;

/// How long the looks read a session as ended before one says so.
const SETTLE: SignedDuration = SignedDuration::from_mins(10);

/// The last moment before [`SETTLE`] has passed.
const SHORT: SignedDuration = SignedDuration::from_millis(10 * 60 * 1000 - 1);

/// What `easing`, skiff's, says under `empties` of a look at
/// `sessions`, `after` the cases' present, in the realm of `machines`.
fn said_in(
    easing: &mut Easing,
    machines: &[Machine],
    sessions: &[Session],
    after: SignedDuration,
) -> Value {
    let line = look_when(easing, machines, &node_hands(sessions), now() + after);
    line.expect("the look gives a line")["empties"].clone()
}

/// As [`said_in`], with skiff told to empty beside a tern that takes
/// carries.
fn said(easing: &mut Easing, sessions: &[Session], after: SignedDuration) -> Value {
    said_in(
        easing,
        &emptying_beside(worker("tern", 4.6)),
        sessions,
        after,
    )
}

/// S1 as one that stays, not said ended.
fn held() -> Value {
    json!([stays("s1", "S1 isn't running")])
}

/// S1 as one that stays and has ended.
fn gone() -> Value {
    json!([stays_ended("s1", "S1 isn't running")])
}

#[test]
fn the_first_look_that_reads_a_session_as_ended_says_no_end_of_it() {
    let first = said(&mut Easing::default(), &[ended("s1")], SignedDuration::ZERO);
    assert_eq!(
        first,
        held(),
        "S1's process went with no park, and one look has read it so: its holder \
         may be beginning again, so the look says only that it stays"
    );
}

#[test]
fn a_session_is_said_ended_once_the_looks_read_it_so_for_ten_minutes() {
    let mut easing = Easing::default();
    let after = |easing: &mut Easing, after| said(easing, &[ended("s1")], after);
    after(&mut easing, SignedDuration::ZERO);
    assert_eq!(
        (after(&mut easing, SHORT), after(&mut easing, SETTLE)),
        (held(), gone()),
        "S1 read ended at every look: a millisecond short of ten minutes after the \
         first it only stays, and at ten minutes it has ended"
    );
}

#[test]
fn the_ten_minutes_begin_again_for_a_session_a_look_read_as_held_between() {
    let mut easing = Easing::default();
    let mins = SignedDuration::from_mins;
    said(&mut easing, &[ended("s1")], SignedDuration::ZERO);
    said(&mut easing, &[carriable("s1", &json!({}))], mins(4));
    said(&mut easing, &[ended("s1")], mins(5));
    let again = |easing: &mut Easing, after| said(easing, &[ended("s1")], after);
    assert_eq!(
        (again(&mut easing, SETTLE), again(&mut easing, mins(15))),
        (held(), gone()),
        "S1 was parked again at four minutes and read ended again at five: at ten \
         it has read ended for five, and stays; at fifteen it has ended"
    );
}

#[test]
fn a_look_of_a_machine_not_told_to_empty_counts_toward_the_ten_minutes() {
    let mut easing = Easing::default();
    let unmarked = [worker("skiff", 4.6), worker("tern", 4.6)];
    let before = said_in(&mut easing, &unmarked, &[ended("s1")], SignedDuration::ZERO);
    assert_eq!(
        before,
        Value::Null,
        "skiff, unmarked, says nothing of emptying"
    );
    let told = |easing: &mut Easing, after| said(easing, &[ended("s1")], after);
    assert_eq!(
        (told(&mut easing, SHORT), told(&mut easing, SETTLE)),
        (held(), gone()),
        "skiff is told to empty after its first look read S1 as ended: the ten \
         minutes run from that look, and not from the first that says a row"
    );
}

#[test]
fn the_ten_minutes_begin_once_a_carry_of_this_nodes_own_is_on_its_way_no_more() {
    let mut easing = Easing::default();
    easing.on_way(Ok(vec![carry_of("s1", "osprey", 2)]), now());
    said(&mut easing, &[ended("s1")], SignedDuration::ZERO);
    easing.on_way(Ok(Vec::new()), now() + SETTLE);
    let landed = |easing: &mut Easing, after| said(easing, &[ended("s1")], after);
    assert_eq!(
        (
            landed(&mut easing, SETTLE),
            landed(&mut easing, SETTLE + SETTLE)
        ),
        (held(), gone()),
        "S1's record read ended while its carry was on its way, which no look counts: \
         at ten minutes, the first look after it, S1 only stays, and ten minutes on \
         it has ended"
    );
}
