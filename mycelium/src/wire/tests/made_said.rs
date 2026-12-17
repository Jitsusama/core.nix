//! What the program that made a machine says it did to it, and what
//! the node answers it kept, as the socket reads each and writes it
//! back.

use crate::wire::{MadeWord, Request, Response};

// A maker's program and a node may be builds apart, so the line each
// writes is held to the letter here.
#[test]
fn a_makers_word_and_its_answer_are_written_as_they_are_read() {
    for word in ["stopped", "started", "released"] {
        let said = format!(
            r#"{{"MadeSaid":{{"place":"tern-place","said":"{word}","by":"the person, by hand"}}}}"#
        );
        let ask: Request = serde_json::from_str(&said).expect("the word reads");
        assert_eq!(
            serde_json::to_string(&ask).expect("it writes"),
            said,
            "{word} is written as it was read"
        );
    }
    for kept in [false, true] {
        let answered = format!(r#"{{"MadeSaid":{{"kept":{kept},"words":"of tern"}}}}"#);
        let answer: Response = serde_json::from_str(&answered).expect("the answer reads");
        assert_eq!(
            serde_json::to_string(&answer).expect("it writes"),
            answered,
            "an answer that kept it, {kept}, is written as it was read"
        );
    }
}

#[test]
fn a_makers_word_that_is_none_of_the_three_or_says_nobody_is_no_ask() {
    let known = r#"{"MadeSaid":{"place":"tern-place","said":"stopped","by":"a hand"}}"#;
    assert!(
        serde_json::from_str::<Request>(known).is_ok(),
        "one of the three, with whose words they are, reads"
    );
    for said in [
        r#"{"MadeSaid":{"place":"tern-place","said":"paused","by":"a hand"}}"#,
        r#"{"MadeSaid":{"place":"tern-place","said":"stopped"}}"#,
        r#"{"MadeSaid":{"said":"stopped","by":"a hand"}}"#,
    ] {
        assert!(
            serde_json::from_str::<Request>(said).is_err(),
            "{said} is refused as no ask"
        );
    }
}

// A later maker's program may say more than the three keys this
// build knows, and its word reads as the three alone.
#[test]
fn a_makers_word_with_a_key_from_later_reads_as_the_three_it_knows() {
    let known = r#"{"MadeSaid":{"place":"tern-place","said":"stopped","by":"a hand"}}"#;
    let more = r#"{"MadeSaid":{"place":"tern-place","said":"stopped","by":"a hand","later":1}}"#;
    let ask: Request = serde_json::from_str(more).expect("a later program's word reads");
    assert_eq!(
        serde_json::to_string(&ask).expect("it writes"),
        known,
        "the three keys are kept, and the key from later is not"
    );
}

// One shell reads a bare word that opens with an equals sign as a
// command's path, so a place that opens with one is written between
// quotes; one within a place is plain.
#[test]
fn a_call_writes_a_place_that_opens_with_an_equals_sign_between_quotes() {
    assert_eq!(
        MadeWord::Stopped.call("=tern"),
        "`mycelium made --by WORDS -- '=tern' stopped`",
        "a place that opens with an equals sign is written between quotes"
    );
    assert_eq!(
        MadeWord::Stopped.call("zone=a/tern"),
        "`mycelium made --by WORDS -- zone=a/tern stopped`",
        "one within a place is written bare"
    );
}

// The command reads a bare place that is a flag of its own, a
// cluster of its short letters or two dashes as that flag, so a
// place that opens with a dash is written after two dashes, where
// every word is a place or a word said; and so is every other,
// one shape being taught for all.
#[test]
fn a_call_writes_a_place_that_opens_with_a_dash_after_two_dashes() {
    for (place, call) in [
        ("-h", "`mycelium made --by WORDS -- -h released`"),
        ("--", "`mycelium made --by WORDS -- -- released`"),
        (
            "-tern's",
            "`mycelium made --by WORDS -- '-tern'\\''s' released`",
        ),
        (" -h", "`mycelium made --by WORDS -- ' -h' released`"),
    ] {
        assert_eq!(
            MadeWord::Released.call(place),
            call,
            "{place} follows two dashes"
        );
    }
    assert_eq!(
        MadeWord::Released.call("tern-place"),
        "`mycelium made --by WORDS -- tern-place released`",
        "a place that opens with none follows two dashes as well"
    );
}
