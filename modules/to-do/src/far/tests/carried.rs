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

/// SKIFF1's record on the machine it said its sign-in from, ended.
fn left() -> Value {
    let mut left = far("SKIFF1", &json!([]));
    left["state"] = json!("ended");
    left["presence"]["ended"] = json!("2026-12-17T04:00:00Z");
    left
}

/// The record SKIFF1 arrives as on quay where the node keys a session
/// by its machine, its presence as `more` has it.
fn arrived(more: &Value) -> Value {
    let mut arrived = far("SKIFF1", &json!([]));
    (arrived["key"], arrived["machine"]) = (json!("session:quay:s-SKIFF1"), json!("quay"));
    for (name, value) in more.as_object().into_iter().flatten() {
        arrived["presence"][name] = value.clone();
    }
    arrived
}

/// That record once its session has gone from quay again.
fn gone_again() -> Value {
    let mut gone = arrived(&json!({"ended": "2026-12-17T05:00:00Z"}));
    gone["state"] = json!("ended");
    gone
}

// Where the node keys a session by its machine a carry is two records,
// the one left, which ends, and the one that arrives: the session is
// carried all the same, and is so still once the first record is live
// again (MJ1XJC a6401a2e).
#[test]
fn a_carry_that_ends_one_record_and_makes_another_is_a_carry_all_the_same() {
    let session = far("SKIFF1", &json!([sign_in()]));
    let heard = |then: &[Value]| {
        let mut said = Said::default();
        let _ = said.heard(&whole(&session));
        let _ = said.news();
        for changed in then {
            let _ = said.heard(&json!({"id": 2, "changed": changed}));
        }
        (states(&said), said.news())
    };
    let none = json!([]);
    let names_none = || arrived(&json!({"toDosHeld": []}));
    let stays = (alone(Value::Null), vec![CARRIED.to_owned()]);
    assert_eq!(
        [
            heard(&[json!([left(), names_none()])]),
            heard(&[json!([names_none(), left()])])
        ],
        [stays.clone(), stays.clone()],
        "its record here ended and one of its name and address running on another machine, \
         it was carried: the row stays, its session live for his done"
    );
    let without = || change(&session, &presence("SKIFF1", Some(&none)));
    let back = json!([far("SKIFF1", &none), gone_again()]);
    assert_eq!(
        heard(&[
            json!([left(), names_none()]),
            back.clone(),
            without()["changed"].clone(),
            without()["changed"].clone(),
            without()["changed"].clone()
        ]),
        stays,
        "its first record live again and the other ended, three sayings without it take \
         nothing back"
    );
    let mut lists_none = far("SKIFF1", &none);
    lists_none["presence"]["toDosHeld"] = none.clone();
    assert_eq!(
        heard(&[
            json!([left(), names_none()]),
            json!([lists_none, gone_again()])
        ]),
        stays,
        "nor does a list of what it holds there that lacks it"
    );

    let there = |items: &Value| json!([arrived(&json!({"toDos": items}))]);
    let (listed, told) = heard(&[
        json!([left(), names_none()]),
        there(&json!([sign_in()])),
        there(&none),
        there(&none),
    ]);
    assert_eq!(
        (listed, told.last().map(String::as_str)),
        (Vec::new(), Some(LEFT)),
        "said where it arrived, it is that machine's, and is taken back there though \
         the record it left stands ended: {told:?}"
    );
    let both_ended = heard(&[json!([left(), gone_again()])]);
    assert_eq!(
        both_ended,
        (alone(json!("ended")), vec![ENDED.to_owned()]),
        "where no record of its name and address runs, its session has ended"
    );
}
