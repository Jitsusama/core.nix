//! What far/holds.rs holds: which session has a hypha loaded, a running
//! one before a parked one and none that has ended, is out of reach or
//! says no address or hypha of the right shape, or doesn't name the
//! to-dos it holds; and that a session
//! taking up the hypha of an ended session's to-do is judged for,
//! though no to-do reads otherwise by it.

use super::*;

/// The session going by `address` with QEST-1-REEF loaded, saying no
/// to-dos and naming none it holds, changed by `more`.
fn holding(address: &str, more: &Value) -> Value {
    let mut session = far(address, &json!([]));
    session["presence"]["toDosHeld"] = json!([]);
    for (name, value) in more.as_object().into_iter().flatten() {
        session[name] = value.clone();
    }
    session
}

#[test]
fn a_hypha_is_held_by_a_session_that_runs_with_it_loaded_before_one_that_is_parked() {
    let parked = json!({"state": "ended", "presence": {"session": "s-AUK001",
        "quest": "QEST-1-REEF", "state": "parked", "toDosHeld": []}});
    let ended = json!({"state": "ended"});
    let stamped = json!({"presence": {"session": "s-GULL04", "quest": "QEST-1-REEF",
        "ended": "2026-12-17T04:00:00Z", "toDosHeld": []}});
    let other = json!({"presence": {"session": "s-WREN07",
        "questInfo": {"id": "QEST-2-SHOAL"}, "toDosHeld": ["QEST-2-SHOAL:w1"]}});
    let unnamed = json!({"presence": {"session": "s-RUFF08", "quest": "QEST-3-TIDE"}});
    let no_list = json!({"presence": {"session": "s-SMEW09", "quest": "QEST-3-TIDE",
        "toDosHeld": "none"}});
    let sessions = [
        holding("AUK001", &parked),
        holding("COOT02", &ended),
        holding("DOVE03", &json!({"state": "unreachable"})),
        holding("GULL04", &stamped),
        holding("no address", &json!({})),
        holding(
            "LARK05",
            &json!({"presence": {"session": "s-LARK05", "toDosHeld": []}}),
        ),
        holding("TERN22", &json!({})),
        holding("SWAN06", &json!({"here": true})),
        holding("WREN07", &other),
        holding("RUFF08", &unnamed),
        holding("SMEW09", &no_list),
    ];
    let held = |sessions: &[Value]| crate::far::holds::of(sessions.iter());
    assert_eq!(
        held(&sessions),
        Holds::from([
            ("QEST-1-REEF".to_owned(), "TERN22".to_owned()),
            ("QEST-2-SHOAL".to_owned(), "WREN07".to_owned()),
        ]),
        "the first that runs with it loaded holds a hypha, here or elsewhere: none \
         that ended, is out of reach, or says no address or no hypha, and none whose \
         presence names no list of the to-dos it holds, which a harness that would \
         mark his done lost doesn't"
    );
    assert_eq!(
        held(&sessions[..6]),
        Holds::from([("QEST-1-REEF".to_owned(), "AUK001".to_owned())]),
        "a parked one holds it while none runs with it loaded"
    );
}

#[test]
fn a_session_taking_up_the_hypha_of_an_ended_sessions_to_do_is_judged_for() {
    let mut said = Said::default();
    let _ = said.heard(&whole(&far("SKIFF1", &json!([sign_in()]))));
    let elsewhere = holding(
        "WREN07",
        &json!({"presence": {"session": "s-WREN07", "quest": "QEST-2-SHOAL",
            "toDosHeld": []}}),
    );
    let old = holding(
        "RUFF08",
        &json!({"presence": {"session": "s-RUFF08", "quest": "QEST-1-REEF"}}),
    );
    let next = holding("TERN22", &json!({}));
    assert!(
        !said.heard(&json!({"id": 2, "changed": [next]})),
        "a session with the hypha loaded changes nothing while the to-do's own runs"
    );
    let _ = said.heard(&json!({"id": 2, "gone": ["session:s-TERN22"]}));
    let mut ended = far("SKIFF1", &json!([]));
    ended["presence"]["ended"] = json!("2026-12-17T04:00:00Z");
    let _ = said.heard(&json!({"id": 2, "changed": [ended]}));
    assert_eq!(said.holds(), &Holds::new(), "none has it loaded now");
    assert!(
        !said.heard(&json!({"id": 2, "changed": [elsewhere]})),
        "a session that loads another hypha is weighed no further"
    );
    assert_eq!(
        (
            said.heard(&json!({"id": 2, "changed": [old]})),
            said.holds().get("QEST-1-REEF")
        ),
        (false, None),
        "nor is one that loads the hypha and names no to-dos it holds: its harness \
         may be one that marks his done lost, so it holds nothing and is passed nothing"
    );
    assert!(
        said.heard(&json!({"id": 2, "changed": [next]})),
        "one that loads the hypha of the ended session's to-do is judged for, though \
         it says no to-do"
    );
    assert_eq!(
        said.holds().get("QEST-1-REEF").map(String::as_str),
        Some("TERN22"),
        "and is the one that holds it"
    );
    let mut again = next.clone();
    again["presence"]["at"] = json!("2026-12-17T05:00:00Z");
    assert!(
        !said.heard(&json!({"id": 2, "changed": [again]})),
        "said again with it still loaded, it is weighed no further"
    );
}
