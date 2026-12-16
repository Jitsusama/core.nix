//! What the look of a machine told to empty says of a session that
//! neither runs nor is parked this boot.
//!
//! A carry takes no such session, so a look sets each apart and
//! chooses among the rest. A machine told to empty names each all
//! the same, as one that stays, so that a look that names none says
//! its node lists none there. Each case hands skiff's look what its
//! node would: the cells of the sessions it lists, in the boot b2.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use super::super::{carriable, looks_in};
use super::ended::stays_ended;
use super::{
    carry_of, emptying_beside, look, settled_look, short_realm_emptying, stays, worker, would_go,
};
use crate::carry::ease::Cell;
use crate::carry::ease::tests::{a_made, now};
use crate::carry::easing::{Easing, Looked, cells, id};
use crate::declared::Kind;
use crate::facts::Machine;
use crate::record::{Session, State};

/// The cells skiff's node hands a look of `sessions`, each fenced, in
/// the boot b2.
pub(super) fn node_hands(sessions: &[Session]) -> Vec<Cell> {
    let fenced = |session| (id(session).to_owned(), Kind::Fence);
    let looked = Looked {
        sessions,
        fences: &sessions.iter().map(fenced).collect(),
        holdings: &[],
        queued: &BTreeSet::new(),
        unparked: &BTreeSet::new(),
        sizes: &BTreeMap::new(),
        orchestrators: Some(&BTreeSet::new()),
        boot: Some("b2"),
        began: None,
        now: now(),
    };
    cells("skiff", &looked)
}

/// S2, parked in the boot before this one, b1.
pub(super) fn parked_before() -> Session {
    carriable("s2", &json!({"owner": {"bootId": "b1"}}))
}

/// A session of skiff's whose process went while it said it was idle,
/// with no park.
pub(super) fn ended(id: &str) -> Session {
    carriable(id, &json!({"state": "idle"}))
}

/// S4, which no link reaches.
pub(super) fn out_of_reach() -> Session {
    let mut session = ended("s4");
    session.state = State::Unreachable;
    session
}

#[test]
fn a_session_that_neither_runs_nor_is_parked_this_boot_is_named_as_one_that_stays() {
    let sessions = [
        carriable("s3", &json!({})),
        out_of_reach(),
        parked_before(),
        ended("s1"),
    ];
    let realm = emptying_beside(worker("tern", 4.6));
    let line = settled_look(&mut Easing::default(), &realm, &node_hands(&sessions));
    assert_eq!(
        line["empties"],
        json!([
            stays_ended("s1", "S1 isn't running"),
            stays_ended("s2", "S2 isn't running"),
            would_go("s3", "tern"),
            stays("s4", "S4 isn't running"),
        ]),
        "S3, parked this boot, would go; S1, whose process went with no park, S2, \
         parked in the boot before, and S4, out of reach, are each named, and no \
         carry takes one; all four in the order of their addresses, whichever the \
         look set apart; S1 and S2 have ended, and whether S4 has can't be told"
    );
}

#[test]
fn a_look_chooses_among_none_that_neither_run_nor_are_parked_this_boot() {
    let made = |machine: Machine| match &*machine.name {
        "tern" => a_made("tern", 4.6),
        _ => machine,
    };
    let realm: Vec<Machine> = short_realm_emptying().into_iter().map(made).collect();
    let looks = |sessions: &[Session]| {
        let mut easing = Easing::default();
        looks_in(&realm, &mut easing, &node_hands(sessions), &Ok(0))
    };
    let said = looks(&[parked_before(), ended("s3"), out_of_reach()]);
    let three = |two: fn(&str, &str) -> Value| {
        json!([
            two("s2", "S2 isn't running"),
            two("s3", "S3 isn't running"),
            stays("s4", "S4 isn't running"),
        ])
    };
    let (unsettled, named) = (three(stays), three(stays_ended));
    assert_eq!(
        said.iter().map(|line| &line["empties"]).collect::<Vec<_>>(),
        [vec![&unsettled; 10], vec![&named; 11]].concat(),
        "each of the twenty-one looks, a minute apart, names the three, and from \
         the eleventh, ten minutes after the first, says ended the two whose \
         state it can tell"
    );
    assert_eq!(
        said.iter().filter_map(|line| line.get("why")).next_back(),
        Some(&json!("no session runs on skiff")),
        "the last word of why it chose nothing, once skiff was over its limit long \
         enough to carry, is that none runs there to choose"
    );
    let chose = |lines: &[Value]| -> Vec<Value> {
        let chosen = |line: &Value| json!([line.get("choice"), line.get("why")]);
        lines.iter().map(chosen).collect()
    };
    assert_eq!(
        chose(&said),
        chose(&looks(&[])),
        "skiff, over its limit, chooses among none of the three, and says of its \
         choice what a look handed no session says"
    );
}

#[test]
fn one_whose_process_went_with_this_nodes_carry_of_it_on_its_way_is_said_as_on_its_way() {
    let mut easing = Easing::default();
    easing.on_way(Ok(vec![carry_of("s3", "osprey", 2)]), now());
    let realm = emptying_beside(worker("tern", 4.6));
    let line = look(&mut easing, &realm, &node_hands(&[ended("s3")]));
    assert_eq!(
        line.expect("a look of a machine told to empty gives a line")["empties"],
        json!([stays(
            "s3",
            "S3's carry to osprey at 2026-11-16T07:58:00Z hasn't landed yet"
        )]),
        "a session a carry of this node's took is listed here as ended until the \
         machine it goes to says it, and its carry is said before all else"
    );
}

#[test]
fn a_session_the_look_would_have_put_to_sleep_whose_process_went_since_stays() {
    let mut easing = Easing::default();
    easing.asleep.insert("s3".to_owned());
    let realm = emptying_beside(worker("tern", 4.6));
    let line = settled_look(&mut easing, &realm, &node_hands(&[ended("s3")]));
    assert_eq!(
        line["empties"],
        json!([stays_ended("s3", "S3 isn't running")]),
        "one a look would have put to sleep counts as asleep only while it waits: \
         no holder starts again one whose process went with no park, so it has ended"
    );
}
