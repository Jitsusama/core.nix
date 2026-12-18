//! What a sprout says of the surface that asks it, of where its
//! words were typed, of its session's screen and of the gift it
//! asks of the hypha it names, each written as it was read, and a
//! word of a screen or of a gift that is no sprout; and why it says
//! its session stays on the machine it starts on, written as one
//! line, with a why of any other shape that is no sprout.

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

/// The key a sprout says under why its session stays on the
/// machine it starts on.
const STAYS: &str = "stays";

/// What refuses a sprout whose why is of any other shape, saying
/// `other` of the one said.
fn stays_refused(other: &str) -> String {
    format!(
        "a sprout's `stays` is one line of 1 to 240 characters saying why its session stays \
         where it starts, and this one is {other}: say why in a sentence, or leave the word out"
    )
}

// A machine a person works at sends the sessions nobody attends to
// machines made for them, and a session started there for work only
// that machine serves was carried off with the rest. Whoever starts
// such a session knows why it stays, so a sprout says it, one line
// under a key of its own, and a node that takes the sprout on
// writes it as it read it. However it was spaced, it is one line:
// each run of whitespace reads as one space and none ends it, and
// its length is counted after that.
#[test]
fn a_sprout_says_why_its_session_stays_and_is_written_as_one_line() {
    let longest = format!("a{}", " b".repeat(119));
    assert_eq!(longest.chars().count(), 239, "one short of the longest");
    let longest = format!("{longest}c");
    let spaced = format!("  {}  ", longest.replace(' ', " \t\n "));
    for (said, read_as) in [
        ("it drives the browser on this desk", None),
        ("a", None),
        ("\u{e9}t\u{e9} 2", None),
        (longest.as_str(), None),
        (spaced.as_str(), Some(longest.as_str())),
        (
            " its work is\nthis machine's\tkernel ",
            Some("its work is this machine's kernel"),
        ),
    ] {
        let asked = json!({"words": ["make", "tea"], STAYS: said});
        let wanted = json!({"words": ["make", "tea"], STAYS: read_as.unwrap_or(said)});
        let read = serde_json::from_value::<Sprout>(asked.clone());
        let read = read.unwrap_or_else(|why| panic!("a sprout may say it stays, {said:?}: {why}"));
        assert_eq!(
            serde_json::to_value(&read).expect("a sprout writes"),
            wanted,
            "wanted the why written back under its key, as one line"
        );
        let read = serde_json::from_str::<Sprout>(&asked.to_string());
        let read = read.expect("a sprout read from a line may say it too");
        assert_eq!(
            serde_json::to_value(&read).expect("a sprout writes"),
            wanted,
            "wanted the why of a line written back under its key, as one line"
        );
    }
}

// A node from before the word refuses a sprout that holds the key,
// so one that says no why writes the bytes it wrote before there
// was one, or every sprout would be refused there.
#[test]
fn a_sprout_that_says_no_why_writes_what_it_wrote_before_there_was_one() {
    let said = r#"{"words":["make","tea"],"on":"tern","kind":"build"}"#;
    let read = serde_json::from_str::<Sprout>(said).expect("a sprout reads");
    assert_eq!(
        serde_json::to_string(&read).expect("a sprout writes"),
        said,
        "wanted the bytes a sprout of before the word wrote"
    );
    let why = r#"{"words":["make","tea"],"on":"tern","kind":"build","stays":"its desk"}"#;
    let read = serde_json::from_str::<Sprout>(why).expect("a sprout may say why it stays");
    assert_eq!(
        serde_json::to_string(&read).expect("a sprout writes"),
        why,
        "and the why after them, under its key, where one is said"
    );
}

// A session is held where it starts by the word, so it is no rider
// to drop: a why read where none was said would hold a session on a
// machine nobody said it stays on, and one read as left out would
// let a session go that was to stay. One of any other shape is no
// sprout, `null` among them, and its refusal says the shape and
// what is wrong with the one said, never the words themselves.
#[test]
fn a_sprout_whose_why_is_of_any_other_shape_is_refused_whole_saying_the_shape() {
    let long = format!("a{}", " b".repeat(120));
    let wide = "x".repeat(1 << 20);
    for (other, shown) in [
        (json!(""), "empty".to_owned()),
        (json!(" \t\n "), "empty".to_owned()),
        (json!(long), "241 characters long".to_owned()),
        (json!(wide), "1048576 characters long".to_owned()),
        (json!("2026"), "without a letter in it".to_owned()),
        (json!("?! ..."), "without a letter in it".to_owned()),
        (
            json!("its desk\u{1b}[2J"),
            "with a control character in it".to_owned(),
        ),
        (
            json!("its\u{0}desk"),
            "with a control character in it".to_owned(),
        ),
        (json!(null), "null".to_owned()),
        (json!(7), "a number".to_owned()),
        (json!(true), "a boolean".to_owned()),
        (json!(["it stays"]), "a list".to_owned()),
        (json!({"why": "it stays"}), "an object".to_owned()),
    ] {
        let said = json!({"words": ["make", "tea"], STAYS: other});
        let wanted = stays_refused(&shown);
        let refused = serde_json::from_value::<Sprout>(said.clone())
            .expect_err("a why of any other shape is no sprout")
            .to_string();
        assert_eq!(refused, wanted, "of a why that is {shown}");
        let refused = serde_json::from_str::<Sprout>(&said.to_string())
            .expect_err("nor is it of a line of text")
            .to_string();
        assert!(
            refused.starts_with(&wanted),
            "wanted a line refused in the same words, of a why that is {shown}: {refused}"
        );
        assert!(
            wanted.chars().count() < 200,
            "wanted one line under what a refusal may run to, beside what a socket says \
             before it: {wanted}"
        );
    }
}
