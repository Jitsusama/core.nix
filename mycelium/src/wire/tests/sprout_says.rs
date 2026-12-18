//! What a sprout says of the surface that asks it, of where its
//! words were typed, of its session's screen and of the gift it
//! asks of the hypha it names, each written as it was read, and a
//! word of a screen or of a gift that is no sprout.

use serde_json::json;

use crate::wire::Sprout;

// The launcher's sprout says it is the launcher's by one key,
// and a node that takes the sprout on to another writes it as
// it read it.
#[test]
fn a_sprout_says_the_surface_that_asks_it_and_is_written_as_it_was_read() {
    let said = json!({"words": ["make", "tea"], "surface": "launcher"});
    let read = serde_json::from_value::<Sprout>(said.clone());
    let read = read.expect("a sprout may say which surface asks it");
    assert_eq!(
        serde_json::to_value(&read).expect("a sprout writes"),
        said,
        "wanted the surface written back under its key"
    );
}

// A node from before the word refuses a sprout that holds the
// key, so one that names no surface must write none, or every
// sprout would be refused there.
#[test]
fn a_sprout_that_names_no_surface_writes_no_key_of_one() {
    let said = json!({"words": ["make", "tea"]});
    let read = serde_json::from_value::<Sprout>(said.clone()).expect("a sprout reads");
    assert_eq!(
        serde_json::to_value(&read).expect("a sprout writes"),
        said,
        "wanted nothing written beyond what was said"
    );
}

// A surface that takes the person's words says they were typed
// at it by one key, which a node writes as it read it.
#[test]
fn a_sprout_says_its_words_were_typed_where_it_was_asked_and_is_written_as_it_was_read() {
    let said = json!({"words": ["make", "tea"], "typed_here": true});
    let read = serde_json::from_value::<Sprout>(said.clone());
    let read = read.expect("a sprout may say its words were typed where it was asked");
    assert_eq!(
        serde_json::to_value(&read).expect("a sprout writes"),
        said,
        "wanted the word written back under its key"
    );
}

// A window that draws a session itself asks for one pi draws
// nothing of, and a node that takes the sprout on to another
// writes that as it read it.
#[test]
fn a_sprout_says_its_session_has_no_screen_of_pis_and_is_written_as_it_was_read() {
    let said = json!({"words": ["make", "tea"], "screen": "none"});
    let read = serde_json::from_value::<Sprout>(said.clone());
    let read = read.expect("a sprout may say its session has no screen of pi's");
    assert_eq!(
        serde_json::to_value(&read).expect("a sprout writes"),
        said,
        "wanted the word written back under its key"
    );
}

// A word read as nothing would start a session pi draws where
// one it doesn't was asked for, or the other way about, so any
// word but the one is no sprout, and its refusal says the one.
#[test]
fn a_sprout_whose_screen_is_any_word_but_none_is_refused_naming_the_one_it_takes() {
    for (other, what) in [
        (json!("pi"), "another string"),
        (json!(""), "another string"),
        (json!("None"), "another string"),
        (json!(true), "a boolean"),
        (json!(null), "null"),
        (json!(0), "a number"),
        (json!(["none"]), "a list"),
        (json!({"none": true}), "an object"),
    ] {
        let said = json!({"words": ["make", "tea"], "screen": other});
        let refused = serde_json::from_value::<Sprout>(said.clone())
            .expect_err("a screen that isn't the one word is no sprout")
            .to_string();
        assert_eq!(
            refused,
            format!(
                "`screen` takes the one value \"none\", for a session with no screen of \
                 pi's, and this is {what}: say \"none\", or leave it out for a session pi \
                 draws"
            ),
            "of {said}"
        );
        assert!(refused.len() < 240, "one short line: {refused}");
    }
}

// A sprout asks that the machine its session lands on be given the
// hypha it names by one key, a yes, which a node writes as it read
// it. A no said aloud reads as left out and is written as nothing,
// so a node from before the word is told it only where it is asked.
#[test]
fn a_sprout_asks_that_its_quest_be_given_and_writes_no_key_where_it_asks_no_gift() {
    let named = json!({"words": ["make", "tea"], "quest": "QEST-20261207-K3STR1"});
    let mut said = named.clone();
    said["give"] = json!(true);
    let read = serde_json::from_value::<Sprout>(said.clone());
    let read = read.expect("a sprout may ask that its quest be given");
    assert_eq!(
        serde_json::to_value(&read).expect("a sprout writes"),
        said,
        "wanted the ask written back under its key"
    );
    said["give"] = json!(false);
    let read = serde_json::from_value::<Sprout>(said).expect("a no is read");
    assert_eq!(
        serde_json::to_value(&read).expect("a sprout writes"),
        named,
        "wanted a no written as nothing"
    );
}

// The word says what must happen before a start, so it is no rider
// to drop: said as anything but a yes or a no, the sprout is refused
// whole and never read as one that asked no gift.
#[test]
fn a_sprout_whose_ask_that_its_quest_be_given_is_no_yes_or_no_is_refused_whole() {
    for other in [
        json!("yes"),
        json!("true"),
        json!(1),
        json!(null),
        json!([true]),
        json!({"give": true}),
    ] {
        let said = json!({"words": ["make", "tea"], "quest": "QEST-20261207-K3STR1",
                          "give": other});
        let refused = serde_json::from_value::<Sprout>(said.clone())
            .expect_err("a gift asked as no yes or no is no sprout")
            .to_string();
        assert!(
            refused.starts_with("invalid type") && refused.contains("expected a boolean"),
            "of {said}: {refused}"
        );
    }
}
