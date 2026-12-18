//! A cleared answer: the third thing an answer may give, beside a
//! choice's `value` and the person's words as `other`. It says
//! `"cleared": true` and clears an ask held in an open panel, with no
//! yes and no no. It names a want, never a look, and the showing it
//! clears; it gives nothing else; and it is written as it was said,
//! at the node first asked and at a link's far end. It grants
//! nothing: it is no pick a node passes on for another machine, no
//! line the person typed, and no line a secret ask is answered by.

use super::*;

/// The want the answers of these cases name.
const WANT: &str = "question@2026-12-18T06:00:00.000Z";

/// A cleared answer as the person's launcher lays one.
fn clearing() -> Value {
    json!({"act": "answer", "want": WANT, "raised": 3, "cleared": true,
           "from": "joel", "at": "2026-12-18T06:30:00.000Z", "id": "talk-1"})
}

/// [`clearing`] saying `given` as its `field` too, or in place of
/// what it said there.
fn clearing_with(field: &str, given: Value) -> Value {
    let mut said = clearing();
    said[field] = given;
    said
}

/// [`clearing`] without its `field`.
fn clearing_without(field: &str) -> Value {
    let mut said = clearing();
    let _ = said.as_object_mut().expect("an object").remove(field);
    said
}

#[test]
fn a_cleared_answer_is_written_as_it_was_said_here_and_at_a_links_far_end() {
    let said = clearing();
    let cleared = Steer::new("AB12", &said).expect("a cleared answer");
    assert_eq!(
        Value::Object(cleared.body.clone()),
        said,
        "a cleared answer goes to the harness as it was said"
    );
    let carried = Value::Object(cleared.body.clone());
    let afar = Steer::crossed("AB12", &carried, Crossed::seen(true))
        .expect("the answer a link carried is a steer at its far end");
    assert_eq!(
        Value::Object(afar.body.clone()),
        said,
        "a link's far end writes it as the node first asked did"
    );
    let inboxes = inboxes();
    let name = afar.deliver(inboxes.path()).expect("it is delivered");
    let left = fs::read_to_string(inboxes.path().join("AB12").join(name)).expect("its file");
    assert_eq!(
        serde_json::from_str::<Value>(&left).expect("JSON"),
        said,
        "its inbox holds what was said: no choice, no words"
    );
    assert!(
        !cleared.only_wakes() && !cleared.leaves_asleep() && cleared.may_talk(),
        "it is delivered, wakes a parked session and goes with a talk, as any answer does"
    );
}

#[test]
fn an_answer_gives_exactly_one_of_a_choice_words_and_a_clearing() {
    for (field, given) in [
        ("value", json!("yes")),
        ("other", json!("roll it back")),
        ("value", json!("")),
        ("value", json!(7)),
        ("other", Value::Null),
    ] {
        let said = clearing_with(field, given);
        assert_eq!(
            Steer::new("AB12", &said).expect_err("a cleared answer that gives more"),
            "a cleared answer gives no choice and no words",
            "{said}"
        );
    }
    let none = clearing_without("cleared");
    assert_eq!(
        Steer::new("AB12", &none).expect_err("an answer that gives none of the three"),
        "an answer gives a choice's value or the person's words",
        "{none} is refused in the standing words"
    );
}

#[test]
fn an_answer_is_cleared_only_as_true() {
    for cleared in [
        json!(false),
        json!("true"),
        json!(1),
        json!([true]),
        Value::Null,
    ] {
        let said = clearing_with("cleared", cleared);
        assert_eq!(
            Steer::new("AB12", &said).expect_err("an answer cleared other than as true"),
            "an answer is cleared only as `\"cleared\": true`",
            "{said}"
        );
    }
}

#[test]
fn only_a_want_is_cleared_and_only_by_the_showing_it_names() {
    let mut looked = clearing_without("want");
    looked["look"] = json!("look-1");
    assert_eq!(
        Steer::new("AB12", &looked).expect_err("a look cleared"),
        "only a want is cleared, never a look",
        "{looked}"
    );
    let mut unshown = vec![clearing_without("raised")];
    for raised in [json!(0), json!("3"), json!(1.5), Value::Null] {
        unshown.push(clearing_with("raised", raised));
    }
    for said in unshown {
        assert_eq!(
            Steer::new("AB12", &said).expect_err("a cleared answer naming no showing"),
            "a cleared answer names the showing it clears, as `raised`",
            "{said}"
        );
    }
    let unnamed = clearing_without("want");
    assert_eq!(
        Steer::new("AB12", &unnamed).expect_err("a cleared answer naming no want"),
        "an answer names the want or the look it answers",
        "{unnamed} is refused in the standing words"
    );
}

#[test]
fn only_an_answer_is_cleared() {
    for said in [
        json!({"text": "the build is green", "cleared": true}),
        json!({"act": "pause", "cleared": true}),
        json!({"act": "close", "cleared": true}),
        json!({"act": "fill", "text": "ready to deal", "cleared": true}),
        json!({"act": "resume", "cleared": true}),
    ] {
        assert_eq!(
            Steer::new("AB12", &said).expect_err("a clearing that answers nothing"),
            "only an answer names an ask, a look or a choice",
            "{said} is refused in the standing words"
        );
    }
    let laid = json!({"act": "laid", "want": WANT, "raised": 3, "cleared": true});
    assert_eq!(
        Steer::new("AB12", &laid).expect_err("a laid that would clear"),
        "a laid names only its want, not cleared",
        "{laid}"
    );
}

#[test]
fn a_cleared_answer_grants_nothing_a_pick_or_a_typed_line_would() {
    let mut cleared = Steer::new("AB12", &clearing()).expect("a cleared answer");
    assert!(
        !cleared.picks(),
        "it is no pick, so no node passes it on for another machine"
    );
    let typed = clearing_with("typed", json!(true));
    let only_words = "only words of the person's own are said as typed, and this steer does \
                      an act or names another writer: say it without `typed`";
    assert_eq!(
        Steer::not_one("AB12", &typed).as_deref(),
        Some(only_words),
        "a cleared answer said typed is no steer, in the standing words"
    );
    assert_eq!(
        cleared
            .seen(&typed, true)
            .expect_err("typed said of a cleared answer"),
        only_words,
        "the node that saw the person's own login ask refuses it whole"
    );
    assert!(
        !cleared.asked_as().1,
        "so no cleared answer's line bears that the person typed it"
    );
}

#[test]
fn a_cleared_answer_to_a_secret_ask_carries_no_line_its_command_answers_by() {
    let want = "secret-ask@2026-12-18T06:00:00Z";
    let said = json!({"act": "answer", "want": want, "raised": 1, "cleared": true,
                      "from": "joel"});
    let cleared = Steer::new("AB12", &said).expect("a cleared answer to a secret ask");
    assert_eq!(
        Value::Object(cleared.body.clone()),
        said,
        "it is written as it was said, and says nothing the person did not"
    );
    for word in ["other", "value", "text"] {
        assert!(
            !cleared.body.contains_key(word),
            "it bears no `{word}`, which a line that says a secret's command ran would be read from"
        );
    }
    let ran = json!({"act": "answer", "want": want, "raised": 1, "cleared": true,
                     "other": r#"{"state":"ran"}"#, "from": "machine"});
    assert_eq!(
        Steer::new("AB12", &ran).expect_err("a cleared answer bearing a command's line"),
        "a cleared answer gives no choice and no words",
        "no steer is both cleared and a command's answer: {ran}"
    );
}
