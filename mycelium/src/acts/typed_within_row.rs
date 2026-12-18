//! The cases of a row that says how lately the person must have
//! written to whoever asks its act (`typed_within_s`): read as an
//! act where it names a whole number of seconds, and left out, its
//! asker told the cause, where it names anything else.

use std::num::NonZeroU32;
use std::time::Duration;

use jiff::Timestamp;
use serde_json::json;

use super::tests::{declarers, declaring};
use super::typed_within::{held, refuses_strict, refuses_unnamed};
use super::{TELLS, asked};

/// The six refusals an act held to the person's line gives on the
/// machine and act named: a strict asker's, an unnamed one's, a
/// line too old, and no line held by a node that started the same
/// day, on another day and in another year.
fn refusals((machine, name): (&str, &str)) -> Vec<String> {
    let within = NonZeroU32::new(86_400).expect("a number above none");
    let now: Timestamp = "2026-03-01T00:00:10Z".parse().expect("a time");
    let old = Some(Duration::from_secs(99_999));
    let mut said = vec![
        refuses_strict(machine, name),
        refuses_unnamed(machine, name),
    ];
    said.extend(held((machine, name), within, "4UHC5Q", old, (now, now)).err());
    for started in [
        "2026-03-01T00:00:01Z",
        "2026-02-28T23:59:59Z",
        "2025-12-31T23:59:59Z",
    ] {
        let started = started.parse().expect("a time");
        said.extend(held((machine, name), within, "4UHC5Q", None, (started, now)).err());
    }
    said
}

// A refusal is one line read whole, under 240 characters, and a
// machine's name runs to 34 letters: each refusal of an act held
// to the person's line fits at such a name and an act's of 24,
// with seconds of five digits and an address of six letters.
#[test]
fn each_refusal_of_an_act_held_to_a_line_is_under_240_characters_at_long_names() {
    let (machine, name) = ("m".repeat(34), "a".repeat(24));
    let said = refusals((&machine, &name));
    assert_eq!(said.len(), 6, "wanted each of the six refused: {said:?}");
    for why in said {
        assert!(why.len() < 240, "{} characters: {why}", why.len());
    }
}

// A node that holds no line says when it started, since its memory
// is all it holds: the time of day where that is today, and the day
// alone where it isn't, which says as much in fewer letters.
#[test]
fn a_node_that_holds_no_line_says_the_day_it_started_where_that_is_not_today() {
    let said = refusals(("skiff", "says-so"));
    let ends = "saw none. Tell their steward what it would do, or ask once they write to \
                4UHC5Q from there";
    let opens = "skiff runs says-so only within 86400 s of the person's line to 4UHC5Q; its \
                 node, started";
    for (why, started) in said[3..].iter().zip(["00:00:01Z", "28 Feb", "31 Dec 2025"]) {
        assert_eq!(why, &format!("{opens} {started}, {ends}"));
    }
}

// An act that opens a page before the person, or posts in their
// name, runs for any session its node answers, whoever that session
// last heard from. A row now says the seconds within which the
// person must have written to its asker, and stays an act.
#[test]
fn a_row_that_says_how_lately_the_person_wrote_to_its_asker_is_read_as_an_act() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    for seconds in [json!(1), json!(1800), json!(4_294_967_295_u32)] {
        let file = declaring(
            folder.path(),
            &json!({"opens-a-page": {"runs": ["/bin/true"], "typed_within_s": seconds}}),
        );
        let act = asked(&file, "opens-a-page", &declarers(), "kestrel");
        assert_eq!(
            act.map(|act| act.runs),
            Ok(vec!["/bin/true".to_owned()]),
            "a row naming {seconds} seconds is an act, its words those it declares"
        );
    }
}

// Read past, a row whose seconds are in no shape would run for an
// asker the person never wrote to: the reverse of what whoever
// declared it meant. It is no act, and its asker is told what the
// key holds, what mends it and whose that is.
#[test]
fn a_row_whose_seconds_since_a_line_are_in_no_shape_is_left_out_and_says_what_it_held() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    for (held, said) in [
        (json!(0), "0"),
        (json!(-30), "-30"),
        (json!(1.5), "1.5"),
        (json!(4_294_967_296_u64), "4294967296"),
        (json!("1800"), "\"1800\""),
        (json!(null), "null"),
        (json!([1800]), "[1800]"),
        (json!(true), "true"),
    ] {
        let file = declaring(
            folder.path(),
            &json!({
                "opens-a-page": {"runs": ["/bin/true"], "typed_within_s": held},
                "frees": {"runs": ["/bin/true"]},
            }),
        );
        assert_eq!(
            asked(&file, "opens-a-page", &declarers(), "kestrel"),
            Err(format!(
                "kestrel declares an act named opens-a-page that its node doesn't read, so \
                 it isn't run: its \"typed_within_s\" holds {said}, and the seconds since \
                 the person's line that it runs within are a whole number from 1 to \
                 4294967295, or the key is left out. What mends it is kestrel's \
                 configuration declaring it so, which is for whoever keeps kestrel to \
                 bring about. No ask runs opens-a-page there until then: {TELLS}"
            )),
            "a row whose `typed_within_s` is {said} is no act"
        );
        assert!(
            asked(&file, "frees", &declarers(), "kestrel").is_ok(),
            "and the act beside it stands"
        );
    }
}

// The line a row left out for a stray key leaves names every key a
// row may hold, so whoever declared it reads which they are.
#[test]
fn a_row_left_out_for_a_key_no_row_holds_is_told_typed_within_s_among_those_one_may() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = declaring(
        folder.path(),
        &json!({"frees": {"runs": ["/bin/true"], "typed_within": 1800}}),
    );
    let why = asked(&file, "frees", &declarers(), "kestrel").expect_err("its row is unread");
    assert!(
        why.contains(
            "its row holds the key \"typed_within\", and a row holds \"runs\", \"does\", \
             \"apart_s\", \"hyphae\", \"takes\", \"hands\", \"typed_within_s\", \
             \"most_a_line\" and \"beside\" and no other"
        ),
        "{why}"
    );
}
