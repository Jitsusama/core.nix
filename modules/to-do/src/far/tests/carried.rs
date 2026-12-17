//! What far.rs keeps of a to-do whose session was carried to another
//! machine than it said the to-do from: that nothing the session names
//! or says takes it back, there or back on the first machine, until it
//! says or names the to-do where it runs.

use super::kept::{ENDED, KEY, LEFT, SETTLED, alone, book, presence, states};
use super::*;

const CARRIED: &str = "the to-do sign-in of QEST-1-REEF is kept on the list: the session SKIFF1, \
                       which said it, runs on another machine than it said it from, so nothing \
                       says whether it still waits";

/// What the node says changed of SKIFF1 once it runs on `machine`, its
/// presence saying `items`, or none, and naming `held`, or nothing.
fn runs_on(machine: &str, items: Option<&Value>, held: Option<&Value>) -> Value {
    let mut more = presence("SKIFF1", items);
    more["machine"] = json!(machine);
    if let Some(held) = held {
        more["presence"]["toDosHeld"] = held.clone();
    }
    more
}

// A carry brings along only the to-dos of the hypha its session has
// loaded, sixteen at most: the rest stay in the file of the machine it
// left. So what a carried session names or says where it arrives says
// nothing of a to-do it said from the machine before (DM2UB0 5debcf15).
#[test]
fn one_whose_session_was_carried_is_taken_back_only_once_said_where_it_runs() {
    let session = far("SKIFF1", &json!([sign_in()]));
    let heard = |then: &[Value]| {
        let mut said = Said::default();
        let _ = said.heard(&whole(&session));
        let _ = said.news();
        for one in then {
            let _ = said.heard(&change(&session, one));
        }
        (states(&said), said.news())
    };
    let (none, key) = (json!([]), json!([KEY]));
    let without = || runs_on("quay", Some(&none), None);
    let stays = (alone(Value::Null), vec![CARRIED.to_owned()]);
    assert_eq!(
        [
            heard(&[runs_on("quay", None, Some(&none))]),
            heard(&[without(), without(), without()])
        ],
        [stays.clone(), stays.clone()],
        "carried, it names nothing held, or says its to-dos without it over and over: \
         the row stays from its first presence there"
    );
    let back = || runs_on("harbour", Some(&none), None);
    assert_eq!(
        heard(&[without(), back(), back(), back()]),
        stays,
        "carried away and back, what it says without it still takes nothing back"
    );
    assert_eq!(
        heard(&[
            runs_on("quay", None, Some(&none)),
            runs_on("quay", None, Some(&key)),
            runs_on("quay", None, Some(&none))
        ]),
        (Vec::new(), vec![CARRIED.to_owned(), SETTLED.to_owned()]),
        "named as held where it runs now, it is that machine's, and is taken back there"
    );
    let there = runs_on("quay", Some(&json!([sign_in()])), None);
    assert_eq!(
        heard(&[there, without(), without()]),
        (Vec::new(), vec![LEFT.to_owned()]),
        "as it is once said there"
    );

    let mut left = far("SKIFF1", &none);
    left["presence"]["ended"] = json!("2026-12-17T04:00:00Z");
    let mut arrived = far("SKIFF1", &none);
    (arrived["key"], arrived["machine"]) = (json!("session:quay:s-SKIFF1"), json!("quay"));
    arrived["presence"]["toDosHeld"] = none.clone();
    let both = |records: Value| {
        let mut said = Said::default();
        let _ = said.heard(&whole(&session));
        let _ = said.news();
        let _ = said.heard(&json!({"id": 2, "records": records}));
        (states(&said), said.news())
    };
    let ended = (alone(json!("ended")), vec![ENDED.to_owned()]);
    assert_eq!(
        [both(json!([left, arrived])), both(json!([arrived, left]))],
        [ended.clone(), ended],
        "of two records of its name and address the one on its own machine is its own, \
         and that one's end takes nothing back"
    );

    let (_folder, path) = book();
    let mut said = Said::keeping(path.clone());
    let _ = said.heard(&whole(&session));
    let _ = said.heard(&change(&session, &without()));
    drop(said);
    let mut said = Said::keeping(path);
    let _ = said.heard(&whole(&far("SKIFF1", &none)));
    for _ in 0..3 {
        let _ = said.heard(&change(&session, &back()));
    }
    assert_eq!(
        states(&said),
        alone(Value::Null),
        "that it was carried is kept with it, so a daemon started after it came back \
         takes nothing back either"
    );
}
