//! What a start says beside its work: its title, who asked for
//! its cell, its zone and whether it is strict, each left out
//! where none so an older end reads it, and what a title may be.
//! And the fence a start's answer says its hold began in: each word
//! handed on as it was said, the key left out where none is said, and
//! a word this build doesn't know read as not said, the rest of the
//! answer whole.

use std::path::PathBuf;

use serde_json::{Value, json};

use crate::wire::{Start, Started, TITLE_LONGEST, title_refused};

#[test]
fn a_start_with_no_title_says_nothing_of_it_so_an_older_end_reads_it() {
    let said = r#"{"work":{},"command":["pi"]}"#;
    let start = serde_json::from_str::<Start>(said).expect("a start from an older end reads");
    assert_eq!(
        (&start.title, &start.owner),
        (&None, &None),
        "it names neither"
    );
    let written = serde_json::to_string(&start).expect("a start writes");
    assert!(
        !written.contains("title") && !written.contains("owner"),
        "{written}"
    );
    let titled = Start {
        title: Some("Draws the lane".to_owned()),
        owner: Some("OAR001".to_owned()),
        ..start
    };
    let written = serde_json::to_string(&titled).expect("a start writes");
    assert_eq!(
        serde_json::from_str::<Start>(&written).expect("a titled start reads"),
        titled,
        "the title and owner cross whole, as a relay carries them"
    );
}

// A start says who asked for its cell, a cell or the person, apart
// from the hand that ran the start; one that names none, as an older
// end writes it, reads as before, and one whose word this build
// can't read is still a start, without it.
#[test]
fn a_start_carries_who_asked_for_its_cell_and_reads_without_one() {
    let bare = r#"{"work":{},"command":["pi"]}"#;
    let start = serde_json::from_str::<Start>(bare).expect("a start naming none reads");
    let written = serde_json::to_string(&start).expect("a start writes");
    assert!(!written.contains("made_by"), "{written}");
    // Each is read from a line's text, as a socket and a link read
    // it: a word read out of a value already held proves less.
    let read = |maker: &str| {
        let said = format!(r#"{{"work":{{}},"command":["pi"],"made_by":{maker}}}"#);
        serde_json::from_str::<Start>(&said)
    };
    for maker in [r#"{"cell":"TERN01"}"#, r#""person""#] {
        let start = read(maker).expect("a start naming one reads");
        let written = serde_json::to_value(&start).expect("a start writes");
        assert_eq!(
            written["made_by"].to_string(),
            maker,
            "who asked is written as it was read"
        );
    }
    // A start that didn't read would end the link it came over, so a
    // word a later build may write, or one that could be no cell's,
    // costs the start that word alone. Only a word written as this
    // build writes it names a maker.
    for unread in [
        "null",
        r#""TERN01""#,
        r#"{"cell":7}"#,
        r#"{"machine":"kestrel"}"#,
        r#"{"cell":"TERN 01"}"#,
        r#"{"cell":""}"#,
        r#"{"person":null}"#,
        r#"{"cell":"TERN01","machine":"kestrel"}"#,
        r#"{"cell":"OSPREY","cell":"TERN01"}"#,
        r#"{"cell":"TERN01","cell":"TERN01"}"#,
        r#"["person"]"#,
        "[]",
        "7",
        "0.5",
        "true",
    ] {
        let start = read(unread).expect("still a start");
        assert_eq!(
            (start.command.as_slice(), &start.made_by),
            (["pi".to_owned()].as_slice(), &None),
            "{unread} names no maker, and its start reads without one"
        );
    }
    // What a line's read can't hold at all is no start.
    let deep = format!("{}7{}", "[".repeat(200), "]".repeat(200));
    for unheld in ["1e999", r#""\ud800""#, &deep] {
        assert!(read(unheld).is_err(), "{unheld} is held by no read");
    }
    let twice = r#"{"work":{},"command":["pi"],"made_by":"person","made_by":"person"}"#;
    assert!(
        serde_json::from_str::<Start>(twice).is_err(),
        "nor is a start one that says it twice"
    );
}

// A start carries the zone its work is in to the machine that
// begins it, and an older end, knowing none, reads it as before.
#[test]
fn a_start_carries_its_zone_and_one_with_none_says_nothing_of_it() {
    let said = r#"{"work":{},"command":["pi"]}"#;
    let start = serde_json::from_str::<Start>(said).expect("a start from an older end reads");
    assert_eq!(start.zone, None, "one that doesn't say has no zone");
    let written = serde_json::to_string(&start).expect("a start writes");
    assert!(
        !written.contains("zone"),
        "so an older end reads it: {written}"
    );
    let zoned = Start {
        zone: Some(PathBuf::from("home/someone/harbour")),
        ..start
    };
    let written = serde_json::to_string(&zoned).expect("a start writes");
    assert!(
        written.contains(r#""zone":"home/someone/harbour""#),
        "{written}"
    );
    assert_eq!(
        serde_json::from_str::<Start>(&written).expect("a zoned start reads"),
        zoned,
        "the zone crosses whole, as a relay carries it"
    );
}

#[test]
fn a_title_is_one_short_line() {
    assert_eq!(title_refused("Draws the lane"), None);
    assert_eq!(
        title_refused(&"é".repeat(TITLE_LONGEST)),
        None,
        "characters, not bytes"
    );
    for refused in [
        String::new(),
        "  ".to_owned(),
        "x".repeat(TITLE_LONGEST + 1),
        "two\nlines".to_owned(),
        "a\tgap".to_owned(),
        "an \u{1b}[31mescape".to_owned(),
    ] {
        assert!(title_refused(&refused).is_some(), "{refused:?}");
    }
}

#[test]
fn a_start_not_strict_says_nothing_of_it_so_an_older_node_reads_it() {
    let said = r#"{"work":{},"folder":"src/skiff","command":["pi"]}"#;
    let start = serde_json::from_str::<Start>(said).expect("a start reads");
    assert!(!start.strict, "a start that doesn't say is not strict");
    assert!(
        !serde_json::to_string(&start)
            .expect("a start writes")
            .contains("strict"),
        "one not strict is written as before it was said"
    );
    let strict = Start {
        strict: true,
        ..start
    };
    let written = serde_json::to_string(&strict).expect("a start writes");
    assert!(written.contains(r#""strict":true"#), "{written}");
    assert_eq!(
        serde_json::from_str::<Start>(&written).expect("a strict start reads"),
        strict
    );
    // A field this end doesn't know is passed over, as an older end
    // passes over strict.
    let later = r#"{"work":{},"folder":"src/skiff","command":["pi"],"said_later":true}"#;
    assert!(
        serde_json::from_str::<Start>(later).is_ok(),
        "a start saying more than this end knows still reads"
    );
}

/// A start's answer saying its machine, its hold, its folder and the
/// words that join it, and its `fence` as `said` where one is given.
fn answer_fenced(said: Option<Value>) -> Value {
    let mut answer = json!({
        "machine": "tern",
        "held": "5e55aa01",
        "folder": "/work",
        "attach": ["mycelium", "attach", "5e55aa01"],
    });
    if let Some(said) = said {
        answer["fence"] = said;
    }
    answer
}

/// `said` read as a start's answer and written again, as a node that
/// hands another's answer on writes it.
fn handed_on(said: &Value) -> Value {
    let read: Started = serde_json::from_str(&said.to_string()).expect("a start's answer reads");
    serde_json::to_value(&read).expect("it writes")
}

// A node from before the word says no fence of the hold it began, and
// so does an answer that came through one. The key left out is that
// and nothing more, so it is never written where none was read: an
// answer handed on says no fence its first node didn't say.
#[test]
fn a_starts_answer_that_says_no_fence_is_handed_on_saying_none() {
    let before = answer_fenced(None);
    assert_eq!(
        handed_on(&before),
        before,
        "wanted an answer that says no fence handed on as it came, the key left out"
    );
}

// A later node may say a fence this build has no word for. It costs
// a reader that word and not the answer: the start began, and what
// reads its answer still learns where and as which hold.
#[test]
fn a_starts_answer_whose_fence_this_build_doesnt_know_reads_whole_without_it() {
    for unknown in [
        json!("moat"),
        json!(7),
        json!(null),
        json!({"kind": "strict"}),
    ] {
        let said = answer_fenced(Some(unknown.clone()));
        assert_eq!(
            handed_on(&said),
            answer_fenced(None),
            "wanted the answer read whole and its fence {unknown} read as not said"
        );
    }
}

// The node that begins a hold says the fence it began it in, and a
// node that hands its answer on says the same word: what asked the
// start reads which fence its hold began in, wherever that was, and
// takes none on trust from what the start declared.
#[test]
fn a_starts_answer_says_each_fence_on_as_it_read_it() {
    for word in ["none", "fence", "strict"] {
        let said = answer_fenced(Some(json!(word)));
        assert_eq!(
            handed_on(&said),
            said,
            "wanted the fence `{word}` handed on as it was said"
        );
    }
}
