//! A word another program said is read as the word it is, whatever
//! it is shaped as. An object under the one name `serde_json` keeps
//! to itself for a word's text is never read as the text under that
//! name: an ask or an answer that keeps a word as it was said
//! refuses one that is or holds such an object, or that nests past
//! what is said again, since a record passes such a word on to no
//! reader; and a reader that reads a word for what it says loses
//! that word alone.

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::wire::{
    Asked, Bidden, Document, Hypha, HyphaPiece, KeptHold, Maker, NoneJoined, RecallFor, Request,
    Response, Returned, Tell, Typed, Unattended,
};

/// The one name `serde_json` keeps to itself for a word's text.
const NAME: &str = "$serde_json::private::RawValue";

/// An object under that name, over the text of the number seven.
const OVER_SEVEN: &str = r#"{"$serde_json::private::RawValue":"7"}"#;

/// The same over the text of `true`.
const OVER_TRUE: &str = r#"{"$serde_json::private::RawValue":"true"}"#;

/// The same over no text at all.
const OVER_NO_TEXT: &str = r#"{"$serde_json::private::RawValue":5}"#;

/// What a word is, how it is read to its refusal, and the word.
type Row = (&'static str, fn(&str) -> String, String);

/// Why `said` is refused as a `T`.
fn refused<T: DeserializeOwned + Serialize>(said: &str) -> String {
    match serde_json::from_str::<T>(said) {
        Err(why) => why.to_string(),
        Ok(read) => panic!(
            "wanted {said} refused, and it read as {}",
            serde_json::to_string(&read).expect("what was read writes")
        ),
    }
}

/// A reader of `said`, a word's text.
fn text(said: &str) -> serde_json::Deserializer<serde_json::de::StrRead<'_>> {
    serde_json::Deserializer::from_str(said)
}

/// As many lists as `deep`, each the one word of the list around it.
fn nested(deep: usize) -> String {
    format!("{}{}", "[".repeat(deep), "]".repeat(deep))
}

#[test]
fn an_ask_that_keeps_a_word_refuses_one_under_the_librarys_name() {
    let asks: [Row; 5] = [
        (
            "what a receptor found",
            refused::<Request>,
            format!(r#"{{"Found":{{"source":"changes","lines":[{OVER_SEVEN}]}}}}"#),
        ),
        (
            "a steer",
            refused::<Tell>,
            format!(r#"{{"address":"skiff","steer":{OVER_SEVEN}}}"#),
        ),
        (
            "a steer that holds one within it",
            refused::<Tell>,
            format!(r#"{{"address":"skiff","steer":{{"text":[{OVER_SEVEN}]}}}}"#),
        ),
        (
            "a bidding a link heard",
            refused::<Bidden>,
            format!(r#"{{"from":"tern","bidding":{OVER_SEVEN}}}"#),
        ),
        (
            "a recall a link asks",
            refused::<RecallFor>,
            format!(r#"{{"from":"tern","asked":{OVER_SEVEN}}}"#),
        ),
    ];
    for (what, why, said) in asks {
        let why = why(&said);
        assert!(
            why.contains(NAME),
            "wanted {what} refused for the name it holds: {why}"
        );
    }
}

#[test]
fn an_answer_that_keeps_a_word_refuses_one_under_the_librarys_name() {
    let answers: [Row; 9] = [
        (
            "how an update ended",
            refused::<Response>,
            format!(r#"{{"Updated":{OVER_SEVEN}}}"#),
        ),
        (
            "how a take ended",
            refused::<Response>,
            format!(r#"{{"Taken":{OVER_SEVEN}}}"#),
        ),
        (
            "how a carry ended",
            refused::<Response>,
            format!(r#"{{"Carried":{OVER_SEVEN}}}"#),
        ),
        (
            "the newest starts",
            refused::<Response>,
            format!(r#"{{"Starts":{{"stopped":false,"newest":[{OVER_SEVEN}]}}}}"#),
        ),
        (
            "what a cell senses",
            refused::<Response>,
            format!(r#"{{"Sensed":[{OVER_SEVEN}]}}"#),
        ),
        (
            "what a machine's cells sense",
            refused::<Response>,
            format!(r#"{{"MachineSensed":{{"lines":[{OVER_SEVEN}],"count":1}}}}"#),
        ),
        (
            "what a recall found",
            refused::<Response>,
            format!(r#"{{"Recalled":{{"recalled":{OVER_SEVEN}}}}}"#),
        ),
        (
            "a hypha's record",
            refused::<Hypha>,
            format!(r#"{{"record":{OVER_SEVEN}}}"#),
        ),
        (
            "a kept hold's last ask to begin again",
            refused::<KeptHold>,
            format!(r#"{{"session":"s1","folder":"/w","again":{OVER_SEVEN},"state":"stands"}}"#),
        ),
    ];
    for (what, why, said) in answers {
        let why = why(&said);
        assert!(
            why.contains(NAME),
            "wanted {what} refused for the name it holds: {why}"
        );
    }
}

#[test]
fn a_kept_word_nests_as_deep_as_a_record_says_again_and_no_deeper() {
    let steer = |deep: usize| format!(r#"{{"address":"skiff","steer":{}}}"#, nested(deep));

    let kept = serde_json::from_str::<Tell>(&steer(64)).map(|tell| tell.steer.to_string());
    let past = refused::<Tell>(&steer(65));

    assert_eq!(
        kept.ok(),
        Some(nested(64)),
        "wanted a steer 64 lists deep kept as it was said"
    );
    assert!(
        past.contains("64 deep"),
        "wanted a steer 65 lists deep refused for its depth: {past}"
    );
}

#[test]
fn a_word_read_for_what_it_says_is_not_read_for_the_text_under_the_librarys_name() {
    assert_eq!(
        serde_json::from_str::<NoneJoined>(OVER_TRUE).ok(),
        Some(NoneJoined::from(false)),
        "wanted an object read as nothing said of who was joined"
    );
    let refused = serde_json::from_str::<Unattended>(OVER_TRUE)
        .expect_err("an object says no start is unattended")
        .to_string();
    assert!(
        refused.contains("an object"),
        "wanted the object refused as one: {refused}"
    );
    let over_a_kind = r#"{"$serde_json::private::RawValue":"{\"Said\":\"tea\"}"}"#;
    assert_eq!(
        serde_json::from_str::<Document>(over_a_kind).ok(),
        Some(Document::Otherwise),
        "wanted an object under a name that is no kind read as a kind unknown"
    );
}

#[test]
fn a_word_with_no_text_under_the_librarys_name_costs_a_patient_reader_that_word_alone() {
    let piece =
        format!(r#"{{"quest":"q1","document":"plan","begins":0,"asked_by":{OVER_NO_TEXT}}}"#);
    assert_eq!(
        serde_json::from_str::<HyphaPiece>(&piece)
            .map(|piece| piece.asked_by)
            .ok(),
        Some(None),
        "wanted a piece asked for with nobody said to have asked"
    );
    assert_eq!(
        serde_json::from_str::<Returned>(OVER_NO_TEXT).ok(),
        Some(Returned::default()),
        "wanted a session's return read as nothing said of it"
    );
    for said in [
        format!(r#"{{"cell":{OVER_NO_TEXT}}}"#),
        format!("[{OVER_NO_TEXT}]"),
    ] {
        assert_eq!(
            Maker::or_none(&mut text(&said)).ok(),
            Some(None),
            "wanted {said} read as no maker said"
        );
    }
    for said in [
        format!(r#"{{"later":{OVER_NO_TEXT}}}"#),
        format!("[{OVER_NO_TEXT}]"),
    ] {
        assert_eq!(
            Asked::or_none(&mut text(&said)).ok(),
            Some(None),
            "wanted {said} read as nothing said of who asked"
        );
        assert_eq!(
            Typed::or_none(&mut text(&said)).ok(),
            Some(None),
            "wanted {said} read as nothing said typed"
        );
    }
}

#[test]
fn a_word_past_reading_is_refused_where_it_is_kept_and_where_it_is_read_to_its_end() {
    let steer = r#"{"address":"skiff","steer":1e999}"#;
    assert!(
        serde_json::from_str::<Tell>(steer).is_err(),
        "wanted a steer past any number counted refused, and it read"
    );
    assert!(
        Maker::or_none(&mut text("[1e999]")).is_err(),
        "wanted a list that holds such a number refused where it is read to its end"
    );
}
