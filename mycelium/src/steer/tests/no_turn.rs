//! Words that ask no turn: a steer of words alone saying `"no_turn":
//! true`, which its session reads with its next turn and takes none
//! for. The word is written as it was said, at the node first asked
//! and at a link's far end alike; it is said only as `true`, only of
//! words, and never beside `now`; and such words wake no parked
//! session and count for none waiting unread, yet are kept for one
//! that rests parked, which reads them as it next wakes.

use super::*;

/// Words of these cases that ask no turn, as a program of the
/// machine's says them.
fn asking_none() -> Value {
    json!({"text": "the build is green", "from": "machine", "by": "to-do", "no_turn": true})
}

#[test]
fn words_that_ask_no_turn_are_written_saying_so_here_and_at_a_links_far_end() {
    let said = asking_none();
    let words = Steer::new("AB12", &said).expect("words that ask no turn");
    assert_eq!(
        Value::Object(words.body.clone()),
        said,
        "words that ask no turn go to the harness as they were said"
    );
    let carried = Value::Object(words.body.clone());
    let afar = Steer::crossed("AB12", &carried, Crossed::seen(false))
        .expect("the words a link carried are a steer at its far end");
    assert_eq!(
        Value::Object(afar.body.clone()),
        said,
        "a link's far end writes them as the node first asked did"
    );
    let inboxes = inboxes();
    let name = afar.deliver(inboxes.path()).expect("they are delivered");
    let left = fs::read_to_string(inboxes.path().join("AB12").join(name)).expect("their file");
    assert_eq!(
        serde_json::from_str::<Value>(&left).expect("JSON"),
        said,
        "the inbox holds what was said, that it asks no turn with it"
    );
    let talking = json!({"text": "the build is green", "id": "talk-1", "no_turn": true});
    let talk = Steer::new("AB12", &talking).expect("words that ask no turn and open a talk");
    assert_eq!(
        Value::Object(talk.body.clone()),
        talking,
        "words that open a talk ask no turn as any words do"
    );
}

#[test]
fn only_words_ask_no_turn_and_only_as_true() {
    let refusal = "only words ask no turn, as `\"no_turn\": true`";
    for no_turn in [
        json!(false),
        json!("true"),
        json!("yes"),
        json!(1),
        json!([true]),
        Value::Null,
    ] {
        let said = json!({"text": "the build is green", "no_turn": no_turn});
        assert_eq!(
            Steer::new("AB12", &said).expect_err("no turn said other than as true"),
            refusal,
            "{said}"
        );
    }
    for said in [
        json!({"act": "pause", "no_turn": true}),
        json!({"act": "resume", "text": "carry on", "no_turn": true}),
        json!({"act": "fill", "text": "ready to deal", "no_turn": true}),
        json!({"act": "close", "no_turn": true}),
        json!({"act": "answer", "want": "question@t", "value": "yes", "no_turn": true}),
        json!({"act": "laid", "want": "to-do:a1b2c3", "raised": 3, "no_turn": true}),
    ] {
        assert_eq!(
            Steer::new("AB12", &said).expect_err("an act that asks no turn"),
            refusal,
            "{said}"
        );
    }
    for said in [
        json!({"act": "park", "at": "2020-01-01T00:00:00Z", "no_turn": true}),
        json!({"act": "again", "at": "2020-01-01T00:00:00Z", "no_turn": true}),
        json!({"act": "wake", "no_turn": true}),
        json!({"act": "carry", "to": "tern", "no_turn": true}),
        json!({"act": "move", "to": "pi", "no_turn": true}),
    ] {
        assert!(
            Steer::new("AB12", &said).is_err(),
            "{said} is refused, in its act's own words or in these"
        );
    }
}

#[test]
fn words_are_said_now_or_ask_no_turn_and_never_both() {
    let said = json!({"text": "stop that", "now": true, "no_turn": true});
    assert_eq!(
        Steer::new("AB12", &said).expect_err("words said now that ask no turn"),
        "words are said now or ask no turn, never both",
        "{said}"
    );
}

#[test]
fn words_that_ask_no_turn_wake_no_parked_session_and_are_kept_for_one() {
    let said = asking_none();
    let body: Map<String, Value> = serde_json::from_value(said.clone()).expect("an object");
    assert!(
        waking::asleep(&body, jiff::Timestamp::now()),
        "words that ask no turn leave a parked session asleep"
    );
    let counted = |left: &Value| {
        let inboxes = inboxes();
        let inbox = inboxes.path().join("AB12");
        fs::create_dir_all(&inbox).expect("an inbox");
        fs::write(inbox.join("left.json"), left.to_string()).expect("a steer left");
        unread(inboxes.path(), "AB12").expect("the inbox is read")
    };
    assert_eq!(
        counted(&said),
        0,
        "words that ask no turn, waiting unread, count for none"
    );
    for takes_a_turn in [
        json!({"text": "the build is green"}),
        json!({"text": "the build is green", "no_turn": false}),
        json!({"text": "the build is green", "no_turn": "true"}),
        json!({"act": "pause", "no_turn": true}),
        json!({"act": "resume", "text": "carry on", "no_turn": true}),
    ] {
        assert_eq!(
            counted(&takes_a_turn),
            1,
            "{takes_a_turn}, as another wrote it into an inbox, waits as any steer does"
        );
    }
    let words = Steer::new("AB12", &said).expect("words that ask no turn");
    assert!(words.leaves_asleep(), "a node wakes none for them");
    assert!(
        words.tells_one_asleep(),
        "they tell a session what it doesn't hold, so they are kept for one that rests parked"
    );
    assert!(
        !words.only_wakes() && words.may_talk(),
        "they are delivered, and may go with a talk as any words may"
    );
    let plain = Steer::new("AB12", &json!({"text": "the build is green"})).expect("plain words");
    assert!(
        !plain.leaves_asleep() && !plain.tells_one_asleep(),
        "words that say nothing of a turn wake a parked session as before"
    );
}
