//! A term that holds a field of a said source to a range, which only
//! a count or a time is held to, and `into`, a sense's own term as
//! `on` is, which no source's field goes by.

use serde_json::json;

use super::*;

#[test]
fn a_count_or_a_time_of_a_said_source_is_held_to_a_range_and_no_other_kind() {
    let threads = threads();
    let answers = |said: &str| threads.answers(&Sense::parse(said).expect("a sense"));
    for sound in [
        format!("{CHANNEL} replies=70.."),
        format!("{CHANNEL} replies=..70"),
        format!("{CHANNEL} on=latest replies=50..70"),
        format!("{CHANNEL} replies=many,3.."),
        format!("{THREAD} seen=2026-12-05T20:00:00Z.."),
        format!("{THREAD} seen=..2026-12-05T20:00:00Z"),
        format!("{THREAD} seen=2026-12-05T20:00:00Z..2026-12-06T20:00:00Z"),
        format!("{THREAD} into=replies replies=3.."),
        format!("{THREAD} on=latest into=kind,seen kind=thread seen=2026-12-05T20:00:00Z.."),
    ] {
        assert_eq!(answers(&sound), Some(Ok(())), "{sound}");
    }
    let range = "and only a count or a time is held to a range";
    let none = "and its term names none it could";
    for (unsound, why) in [
        (
            format!("{CHANNEL} kind=1..2"),
            format!("the field kind of threads holds one of channel, thread, {range}"),
        ),
        (
            format!("{CHANNEL} where=..9"),
            format!("the field where of threads holds an id: 1 to 32 capitals and digits, {range}"),
        ),
        (
            format!("{CHANNEL} digest=2026-12-05T20:00:00Z.."),
            format!("the field digest of threads holds 7 to 64 letters of lowercase hex, {range}"),
        ),
        (
            format!("{CHANNEL} latest=1796..1797"),
            format!(
                "the field latest of threads holds a stamp: digits, a dot and digits, at most 30 \
                 bytes, {range}"
            ),
        ),
        // A field that is held to ranges, though not to this one.
        (
            format!("{CHANNEL} replies=2026-12-05T20:00:00Z.."),
            format!("the field replies of threads holds a count, {none}"),
        ),
        (
            format!("{CHANNEL} seen=3.."),
            format!("the field seen of threads holds a time as 2026-12-04T19:00:00Z, {none}"),
        ),
        (
            format!("{CHANNEL} replies=70..50,007.."),
            format!("the field replies of threads holds a count, {none}"),
        ),
        (
            format!("{THREAD} into=title title=3.."),
            "threads has no field title".to_owned(),
        ),
    ] {
        assert_eq!(answers(&unsound), Some(Err(why)), "{unsound}");
    }
}

#[test]
fn no_field_of_a_said_source_goes_by_a_senses_own_terms() {
    let shape = json!([[["harbour"], "id"]]);
    for own in ["on", "into"] {
        let fields = json!({"ahead": "stamp", own: "count"});
        let refused =
            sources(&one("threads", &shape, &fields)).expect_err("a field no sense could name");
        assert_eq!(
            refused,
            "field 2 of threads is named by none: a field is 1 to 16 lowercase letters, and \
             neither `on` nor `into`",
            "{own}"
        );
    }
    assert!(
        sources(&one(
            "threads",
            &shape,
            &json!({"onto": "count", "int": "count"})
        ))
        .is_ok(),
        "a field named beside them is one"
    );
}
