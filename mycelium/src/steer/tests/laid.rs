//! A laid: the steer that tells a session the ask it raised now lies
//! at the person's side. It names that ask as its `want`, and which
//! showing of it as `raised`; it answers nothing, so it names no
//! look, choice or words. It is delivered as it was said, with the
//! program that wrote it where the machine's did, and it
//! asks nothing of its session, so it wakes no parked one and counts
//! for none waiting unread: a parked session reads it as it next
//! wakes.

use super::*;

/// The ask a laid of these cases names.
const WANT: &str = "to-do:a1b2c3";

#[test]
fn a_laid_is_delivered_as_it_was_said_with_the_showing_and_the_program_it_names() {
    let said = json!({"act": "laid", "want": WANT, "raised": 3,
                      "from": "machine", "by": "to-do"});
    let laid = Steer::new("AB12", &said).expect("a laid naming its want and a showing");
    assert_eq!(
        Value::Object(laid.body.clone()),
        said,
        "a laid goes to the harness as it was said"
    );
    assert!(!laid.only_wakes(), "it is delivered");
    let inboxes = inboxes();
    let name = laid.deliver(inboxes.path()).expect("it is delivered");
    let left = fs::read_to_string(inboxes.path().join("AB12").join(name)).expect("its file");
    assert_eq!(
        serde_json::from_str::<Value>(&left).expect("JSON"),
        said,
        "its inbox holds what was said and no more"
    );
}

#[test]
fn a_laid_names_the_showing_that_was_laid_as_a_count_a_session_is_shown() {
    let bare = json!({"act": "laid", "want": WANT});
    let mut unshown = vec![bare.clone()];
    for raised in [json!(0), json!("3"), json!(1.5), Value::Null] {
        let mut said = bare.clone();
        said["raised"] = raised;
        unshown.push(said);
    }
    for said in unshown {
        assert_eq!(
            Steer::new("AB12", &said).expect_err("a laid naming no showing"),
            "a laid names the showing that was laid, as `raised`",
            "{said}"
        );
    }
}

#[test]
fn a_laid_names_the_want_that_was_laid_and_nothing_it_would_answer_by() {
    for said in [
        json!({"act": "laid"}),
        json!({"act": "laid", "want": " "}),
        json!({"act": "laid", "want": 7}),
        json!({"act": "laid", "look": "look-1"}),
    ] {
        assert_eq!(
            Steer::new("AB12", &said).expect_err("a laid naming no want"),
            "a laid names the want that was laid, as `want`",
            "{said}"
        );
    }
    for (field, given) in [
        ("look", json!("look-1")),
        ("value", json!("yes")),
        ("other", json!("roll it back")),
    ] {
        let mut said = json!({"act": "laid", "want": WANT, "raised": 3});
        said[field] = given;
        assert_eq!(
            Steer::new("AB12", &said).expect_err("a laid that would answer"),
            format!("a laid names only its want, not {field}"),
            "{said}"
        );
    }
}

#[test]
fn a_laid_wakes_no_parked_session_and_counts_for_none_waiting_unread() {
    let said = json!({"act": "laid", "want": WANT, "raised": 3});
    let body: Map<String, Value> = serde_json::from_value(said.clone()).expect("an object");
    assert!(
        waking::asleep(&body, jiff::Timestamp::now()),
        "a laid leaves a parked session asleep"
    );
    let inboxes = inboxes();
    let inbox = inboxes.path().join("AB12");
    fs::create_dir_all(&inbox).expect("an inbox");
    fs::write(inbox.join("left.json"), said.to_string()).expect("a laid left");
    assert_eq!(
        unread(inboxes.path(), "AB12").expect("the inbox is read"),
        0,
        "a laid, waiting unread, counts for none"
    );
    let laid = Steer::new("AB12", &said).expect("a laid");
    assert!(laid.leaves_asleep(), "a node wakes none for it");
}
