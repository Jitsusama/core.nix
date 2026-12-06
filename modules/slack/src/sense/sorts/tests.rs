//! What is kept of Slack's word for a conversation's sort, over answers
//! made up here: that its word alone makes a channel, how long one it
//! wouldn't say the sort of rests, and that each rest ends.

use serde_json::json;

use super::*;
use crate::sense::tests::lists;

/// Slack's answer that it can't find the conversation asked of.
fn not_found() -> Value {
    json!({"ok": false, "error": "channel_not_found"})
}

/// Turns `rounds` asking rounds, saying whether `id` rested through
/// every one of them but the last, and whether it rests after it.
fn rested(sorts: &mut Sorts, id: &str, rounds: u32) -> (bool, bool) {
    let mut through = true;
    for _ in 1..rounds {
        sorts.turned();
        through &= sorts.rests(id);
    }
    sorts.turned();
    (through, sorts.rests(id))
}

#[test]
fn a_conversation_is_of_the_sort_slack_answers_and_of_none_it_doesn_t() {
    let mut sorts = Sorts::default();
    let listed = lists(&[]);
    let says = |id: &str, what: Value| json!({"ok": true, "channel": {"id": id, "name": what}});
    let channel = json!({"ok": true, "channel": {"id": "C2", "is_channel": true}});
    assert_eq!(sorts.took("C2", Some(&channel)), Ok(Sort::Channel));
    let direct = json!({"ok": true, "channel": {"id": "C7", "is_mpim": true, "is_channel": true}});
    assert_eq!(
        sorts.took("C7", Some(&direct)),
        Ok(Sort::Direct),
        "a group's direct message is one though it says it is a channel besides"
    );
    assert_eq!(
        (sorts.of("C2", &listed), sorts.of("C7", &listed)),
        (Some(Sort::Channel), Some(Sort::Direct)),
        "what Slack answered is kept"
    );
    assert!(
        !sorts.rests("C2") && !sorts.rests("C7"),
        "and one it sorted rests nowhere"
    );
    for unsaid in [
        says("C6", json!("a name")),
        not_found(),
        json!({"ok": true}),
    ] {
        let mut sorts = Sorts::default();
        assert_eq!(
            sorts.took("C6", Some(&unsaid)),
            Err(Short::Unread),
            "{unsaid} says no sort, so the conversation is unread"
        );
        assert_eq!(sorts.of("C6", &listed), None, "and is of no sort");
        assert!(sorts.rests("C6"), "and rests");
    }
}

#[test]
fn one_slack_wont_say_the_sort_of_rests_two_hours_of_rounds_and_no_longer() {
    let mut sorts = Sorts::default();
    assert_eq!(sorts.took("C6", Some(&not_found())), Err(Short::Unread));
    assert_eq!(
        rested(&mut sorts, "C6", RESTS_UNSAID),
        (true, false),
        "it rests each of {RESTS_UNSAID} asking rounds, and its rest ends with the last"
    );
    assert_eq!(
        RESTS_UNSAID, 240,
        "two hours of rounds, so ids a cell chooses cost an ask each that seldom"
    );
}

#[test]
fn one_slack_twice_stops_at_rests_as_a_unit_it_wont_read_and_no_longer() {
    for stop in [None, Some(json!({"ok": false, "error": "internal_error"}))] {
        let mut sorts = Sorts::default();
        assert_eq!(sorts.took("C4", stop.as_ref()), Err(Short::Stop));
        assert!(!sorts.rests("C4"), "a first stop rests nothing: {stop:?}");
        assert_eq!(sorts.took("C4", stop.as_ref()), Err(Short::Stop));
        assert!(sorts.rests("C4"), "the second running rests it: {stop:?}");
        assert_eq!(
            rested(&mut sorts, "C4", RESTS_UNREAD),
            (true, false),
            "for each of {RESTS_UNREAD} asking rounds, and its rest ends with the last"
        );
    }
}

#[test]
fn a_rest_outlives_whatever_named_its_conversation() {
    let mut sorts = Sorts::default();
    let channel = json!({"ok": true, "channel": {"id": "C2", "is_channel": true}});
    assert_eq!(sorts.took("C2", Some(&channel)), Ok(Sort::Channel));
    assert_eq!(sorts.took("C6", Some(&not_found())), Err(Short::Unread));
    sorts.keep(|_| false);
    assert_eq!(
        sorts.of("C2", &lists(&[])),
        None,
        "what was learnt of a conversation nothing names is forgotten"
    );
    assert!(
        sorts.rests("C6"),
        "a rest is kept whatever names its conversation, so a cell that drops a unit and \
         says it again buys no second ask"
    );
}
