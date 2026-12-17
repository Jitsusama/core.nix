//! An again: the steer that asks a session to begin again on its own
//! conversation. It says when it was asked and who asks and nothing
//! more, is delivered as it was said, goes with no talk, and wakes no
//! parked session, which begins again as it wakes.

use super::*;

/// When an again of these cases was asked.
const ASKED: &str = "2026-12-16T06:30:00.000Z";

#[test]
fn an_again_says_when_it_was_asked_and_nothing_else() {
    for said in [
        json!({"act": "again"}),
        json!({"act": "again", "at": " "}),
        json!({"act": "again", "at": 7}),
        json!({"act": "again", "at": ASKED, "text": "begin again"}),
        json!({"act": "again", "at": ASKED, "id": "talk-1"}),
        json!({"act": "again", "at": ASKED, "now": true}),
        json!({"act": "again", "at": ASKED, "to": "tern"}),
        json!({"act": "again", "at": ASKED, "why": "a new harness"}),
    ] {
        assert!(Steer::new("AB12", &said).is_err(), "{said} is refused");
    }
    assert_eq!(
        Steer::new("AB12", &json!({"act": "again"})).expect_err("an again saying no time"),
        "an again says when it was asked, as `at`",
        "it is refused in a park's words, named for itself"
    );
    assert_eq!(
        Steer::new("AB12", &json!({"act": "again", "at": ASKED, "text": "go"}))
            .expect_err("an again with words"),
        "an again carries only act, at and from, not text",
    );
}

#[test]
fn an_again_a_cell_signs_is_delivered_as_it_was_said_with_no_talk() {
    let asking = json!({"act": "again", "at": ASKED, "from": "OAR001"});
    let asked = Steer::new("AB12", &asking).expect("an again saying when and who");
    assert_eq!(
        Value::Object(asked.body.clone()),
        asking,
        "an again goes to the harness as it was said"
    );
    assert!(
        !asked.only_wakes() && !claims_the_person(&asking),
        "it is delivered, and as the cell's that signed it"
    );
    assert!(!asked.may_talk(), "it opens no talk, as a park opens none");
    let inboxes = inboxes();
    let name = asked.deliver(inboxes.path()).expect("it is delivered");
    let left = fs::read_to_string(inboxes.path().join("AB12").join(name)).expect("its file");
    assert_eq!(
        serde_json::from_str::<Value>(&left).expect("JSON"),
        asking,
        "its inbox holds what was said and no more"
    );
}

#[test]
fn an_again_wakes_no_parked_session_whenever_it_is_dated() {
    let now: jiff::Timestamp = ASKED.parse().expect("a time");
    for at in [
        "2020-01-01T00:00:00Z",
        ASKED,
        "2999-01-01T00:00:00Z",
        "no time",
    ] {
        let again = json!({"act": "again", "at": at, "from": "OAR001"});
        let body: Map<String, Value> = serde_json::from_value(again.clone()).expect("an object");
        assert!(
            waking::asleep(&body, now),
            "an again dated {at} leaves a parked session asleep"
        );
        let inboxes = inboxes();
        let inbox = inboxes.path().join("AB12");
        fs::create_dir_all(&inbox).expect("an inbox");
        fs::write(inbox.join("left.json"), again.to_string()).expect("an again left");
        assert_eq!(
            unread(inboxes.path(), "AB12").expect("the inbox is read"),
            0,
            "an again dated {at}, waiting unread, counts for none"
        );
    }
    let asked = Steer::new("AB12", &json!({"act": "again", "at": ASKED})).expect("an again");
    assert!(asked.leaves_asleep(), "a node wakes none for it");
}
