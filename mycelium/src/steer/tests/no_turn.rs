//! Words that ask no turn: a steer of words alone saying `"no_turn":
//! true`, which its session reads with its next turn and takes none
//! for. The word is written as it was said, at the node first asked
//! and at a link's far end alike; it is said only as `true`, only of
//! words, and never beside `now`; and such words wake no parked
//! session and count for none waiting unread, yet are kept for one
//! that rests parked, which reads them as it next wakes. Words that
//! claim the person are none of these: they lose the field, whatever
//! it says, keep their turn and their waking, and are counted in the
//! log by the node that takes them, each of the first twenty and
//! each hundredth after.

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
    let talking = json!({"text": "the build is green", "from": "OAR001", "id": "talk-1",
                         "no_turn": true});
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
        for from in ["machine", "OAR001"] {
            let said = json!({"text": "the build is green", "from": from, "no_turn": no_turn});
            assert_eq!(
                Steer::new("AB12", &said).expect_err("no turn said other than as true"),
                refusal,
                "{said}"
            );
        }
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
    for from in ["machine", "OAR001"] {
        let said = json!({"text": "stop that", "from": from, "now": true, "no_turn": true});
        assert_eq!(
            Steer::new("AB12", &said).expect_err("words said now that ask no turn"),
            "words are said now or ask no turn, never both",
            "{said}"
        );
    }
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

/// How the log opens each line it says of a steer whose words claim
/// the person and said `no_turn`, which a count of them is read by.
const TURN_KEPT: &str = "`no_turn` dropped from words that claim the person";

/// `said` with its `no_turn` saying `given`.
fn saying_no_turn(said: &Value, given: Value) -> Value {
    let mut said = said.clone();
    said["no_turn"] = given;
    said
}

#[test]
fn words_that_claim_the_person_lose_no_turn_and_keep_their_turn() {
    for theirs in [
        json!({"text": "carry on", "id": "talk-1"}),
        json!({"text": "carry on", "from": "", "id": "talk-1"}),
        json!({"text": "carry on", "from": "joel", "id": "talk-1"}),
        json!({"text": "carry on", "from": "Joel"}),
        json!({"text": "carry on", "from": "PERSON", "at": "2020-01-01T00:00:00Z"}),
        json!({"text": "stop that", "from": "person", "now": true}),
    ] {
        for given in [json!(true), json!(false), json!("true"), Value::Null] {
            let said = saying_no_turn(&theirs, given);
            let words = Steer::new("AB12", &said)
                .unwrap_or_else(|why| panic!("{said} is the person's, and refused: {why}"));
            assert_eq!(
                Value::Object(words.body.clone()),
                theirs,
                "{said} is written as the same words that say nothing of no turn"
            );
            assert!(
                !words.leaves_asleep() && !words.tells_one_asleep() && words.may_talk(),
                "{said} wakes a parked session and takes its turn as the person's words do"
            );
        }
    }
    for anothers in [
        json!({"text": "the build is green", "from": "machine"}),
        json!({"text": "the build is green", "from": "OAR001"}),
    ] {
        let said = saying_no_turn(&anothers, json!(true));
        let words = Steer::new("AB12", &said).expect("a machine's or a cell's words");
        assert_eq!(
            Value::Object(words.body.clone()),
            said,
            "{said} names another writer, so it asks no turn as it said"
        );
        assert!(
            words.leaves_asleep(),
            "{said} wakes no parked session still"
        );
    }
    assert_eq!(
        crate::lines::said_holding(TURN_KEPT),
        Vec::<String>::new(),
        "reading a steer says nothing in the log: the node that takes it does"
    );
}

#[test]
fn the_persons_words_saying_no_turn_amiss_or_beside_now_are_told_with_a_turn_and_counted() {
    let amiss = json!({"text": "carry on", "from": "joel", "no_turn": false});
    let beside = json!({"text": "stop that", "from": "person", "now": true, "no_turn": true});
    for (said, told) in [
        (&amiss, json!({"text": "carry on", "from": "joel"})),
        (
            &beside,
            json!({"text": "stop that", "from": "person", "now": true}),
        ),
    ] {
        let words = Steer::crossed("AB12", said, Crossed::seen(true))
            .unwrap_or_else(|why| panic!("{said} is the person's, and refused: {why}"));
        assert_eq!(
            Value::Object(words.body.clone()),
            told,
            "{said} is told as the same words that say nothing of no turn"
        );
        assert!(
            !words.leaves_asleep() && words.may_talk(),
            "{said} wakes a parked session and takes its turn"
        );
    }
    let dropped = "`no_turn` dropped from words that claim the person: a steer to AB12, handed \
                   over by a link, keeps its turn and its waking";
    assert_eq!(
        crate::lines::said_holding(TURN_KEPT),
        [dropped, dropped],
        "the log counts each, a field said amiss and one said beside `now` alike"
    );
}

#[test]
fn a_from_that_is_no_string_claims_the_person_for_the_field_and_for_the_telling_alike() {
    for from in [
        Value::Null,
        json!(5),
        json!(["machine"]),
        json!({"is": "machine"}),
    ] {
        let theirs = json!({"text": "carry on", "from": from, "id": "talk-1"});
        let said = saying_no_turn(&theirs, json!(true));
        assert!(
            claims_the_person(&said),
            "{said} names no writer in letters, so it is told as the person's words are"
        );
        let words = Steer::new("AB12", &said)
            .unwrap_or_else(|why| panic!("{said} is the person's, and refused: {why}"));
        assert_eq!(
            Value::Object(words.body.clone()),
            theirs,
            "{said} is told as the person's, so it loses `no_turn` as the person's words do"
        );
        assert!(
            !words.leaves_asleep() && !words.tells_one_asleep() && words.may_talk(),
            "{said} wakes a parked session and takes its turn"
        );
    }
}

#[test]
fn a_typed_line_that_says_no_turn_loses_the_field_and_is_typed_still() {
    let typed = json!({"text": "carry on", "from": "joel", "typed": true});
    let said = saying_no_turn(&typed, json!(true));
    let mut here = Steer::new("AB12", &said).expect("a typed line");
    here.seen(&said, true)
        .expect("the node saw the person's own login say it");
    let makers = Crossed {
        checked: true,
        makers: true,
    };
    let afar = Steer::crossed("AB12", &said, makers).expect("a typed line from this one's maker");
    for (written, place) in [(&here, "at the socket"), (&afar, "at a link's far end")] {
        assert_eq!(
            Value::Object(written.body.clone()),
            typed,
            "a typed line claims the person, so {place} it is written typed and with no `no_turn`"
        );
        assert!(
            !written.leaves_asleep(),
            "a typed line wakes a parked session {place}, whatever it said of a turn"
        );
    }
}

#[test]
fn a_links_far_end_counts_each_field_it_drops_from_the_persons_words_once() {
    let theirs = json!({"text": "carry on", "from": "joel", "id": "talk-1"});
    let said = saying_no_turn(&theirs, json!(true));
    let afar = Steer::crossed("AB12", &said, Crossed::seen(true))
        .expect("the person's words a node from before this handed over");
    assert_eq!(
        Value::Object(afar.body.clone()),
        theirs,
        "a link's far end writes the person's words with no `no_turn`"
    );
    let dropped = "`no_turn` dropped from words that claim the person: a steer to AB12, handed \
                   over by a link, keeps its turn and its waking";
    assert_eq!(
        crate::lines::said_holding(TURN_KEPT),
        [dropped],
        "its log says one line of the field it dropped"
    );
    let carried = Value::Object(afar.body.clone());
    let further = Steer::crossed("AB12", &carried, Crossed::seen(true))
        .expect("the words as they were kept cross another link");
    assert_eq!(
        (
            Value::Object(further.body.clone()),
            crate::lines::said_holding(TURN_KEPT).len()
        ),
        (theirs, 1),
        "no node further on meets the field, so none counts it a second time"
    );
    let quiet = json!({"text": "the build is green", "from": "machine", "no_turn": true});
    let kept = Steer::crossed("AB12", &quiet, Crossed::seen(false)).expect("a machine's words");
    assert_eq!(
        (
            Value::Object(kept.body.clone()),
            crate::lines::said_holding(TURN_KEPT).len()
        ),
        (quiet, 1),
        "a machine's words keep the field and are counted for nothing"
    );
}

#[test]
fn the_first_twenty_fields_dropped_are_each_said_and_each_hundredth_after_with_its_count() {
    let said = json!({"text": "carry on", "from": "joel", "no_turn": true});
    let dropped_to = |count: usize| {
        for _ in crate::lines::said_holding(TURN_KEPT).len()..count {
            Steer::crossed("AB12", &said, Crossed::seen(true)).expect("the person's words");
        }
        crate::lines::said_holding(TURN_KEPT)
    };
    let first = dropped_to(20);
    assert_eq!(
        first.len(),
        20,
        "each of the first twenty is said: {first:?}"
    );
    assert!(
        first
            .iter()
            .all(|line| !line.contains("since this node began")),
        "each of the first twenty is said with no count: {first:?}"
    );
    let crossing = || Steer::crossed("AB12", &said, Crossed::seen(true));
    crossing().expect("the twenty-first");
    assert_eq!(
        crate::lines::said_holding(TURN_KEPT).len(),
        20,
        "the twenty-first is dropped and kept as any, and goes unsaid"
    );
    for dropped in 22..100 {
        let afar = crossing().expect("the person's words");
        assert!(
            !afar.body.contains_key("no_turn") && !afar.leaves_asleep(),
            "dropped field {dropped} is dropped though its line goes unsaid"
        );
    }
    assert_eq!(
        crate::lines::said_holding(TURN_KEPT).len(),
        20,
        "none from the twenty-first to the ninety-ninth is said"
    );
    crossing().expect("the hundredth");
    let hundredth = "`no_turn` dropped from words that claim the person, the 100th since this \
                     node began: a steer to AB12, handed over by a link, keeps its turn and its \
                     waking";
    assert_eq!(
        crate::lines::said_holding(TURN_KEPT).get(20..),
        Some([hundredth.to_owned()].as_slice()),
        "the hundredth is said, with its count"
    );
}
