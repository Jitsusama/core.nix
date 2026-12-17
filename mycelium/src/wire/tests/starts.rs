//! What a start says beside its work: its title, who asked for
//! its cell, its zone and whether it is strict, each left out
//! where none so an older end reads it, and what a title may be.

use std::path::PathBuf;

use crate::wire::{Start, TITLE_LONGEST, title_refused};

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
