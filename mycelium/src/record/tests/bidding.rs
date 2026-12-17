//! What a node keeps of a person's bidding on a change: read as a
//! socket's client reads one, from its text, whole or not at all.

use serde_json::{Value, json};

use crate::record::bidding::{Bidding, Mode};

/// A bidding to post on a change, made by a press at a launcher, as a
/// node writes one.
fn said() -> Value {
    json!({"change": "https://harbour.example/tide/pull/12", "person": "joel",
        "mode": "post", "by": "press", "surface": "launcher",
        "at": "2026-12-14T15:00:00Z"})
}

/// A showing as a harness names one: the sum of what a row showed, in
/// 64 lowercase hex letters.
const SHOWN: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

/// `said`, with `word` put in place of what it says under `key`.
fn saying(key: &str, word: Value) -> Value {
    let mut said = said();
    said[key] = word;
    said
}

/// `said` without what it says under `key`.
fn without(key: &str) -> Value {
    let mut said = said();
    said.as_object_mut().expect("an object").remove(key);
    said
}

/// What a client reads of `said` from its text, where it is a bidding.
fn read(said: &Value) -> Option<Bidding> {
    serde_json::from_str(&said.to_string()).ok()
}

/// `said`, bid at `at`.
fn bid_at(at: &str) -> Bidding {
    read(&saying("at", json!(at))).expect("a bidding reads")
}

#[test]
fn a_bidding_reads_and_is_written_as_it_was_said() {
    let read = read(&said()).expect("a bidding said whole reads");
    assert_eq!(read.mode, Mode::Post, "it bids what it said");
    assert_eq!(
        serde_json::to_value(&read).expect("a bidding writes"),
        said(),
        "a bidding is written again as it was said, each field by its name"
    );
}

#[test]
fn a_bidding_is_kept_by_its_change_and_its_person() {
    let read = read(&said()).expect("a bidding reads");
    assert_eq!(
        read.key(),
        ("https://harbour.example/tide/pull/12", "joel"),
        "one bidding of a person on a change is what a node holds"
    );
}

#[test]
fn each_mode_reads_by_its_word_and_another_word_is_no_bidding() {
    for (word, mode) in [
        ("post", Mode::Post),
        ("show", Mode::Show),
        ("decline", Mode::Decline),
    ] {
        let read = read(&saying("mode", json!(word)));
        assert_eq!(
            read.map(|read| read.mode),
            Some(mode),
            "`{word}` is not read"
        );
    }
    for word in [json!("arrange"), json!("Post"), json!(""), json!(null)] {
        assert_eq!(
            read(&saying("mode", word.clone())),
            None,
            "a bidding whose mode is {word} was read: one this node doesn't know would be \
             acted on as another"
        );
    }
    assert_eq!(read(&without("mode")), None, "a bidding with no mode");
}

#[test]
fn a_bidding_no_surface_was_proved_for_is_none() {
    for surface in [json!(null), json!(""), json!(7)] {
        assert_eq!(
            read(&saying("surface", surface.clone())),
            None,
            "a bidding whose surface is {surface} was read as one a surface was proved for"
        );
    }
    assert_eq!(
        read(&without("surface")),
        None,
        "a bidding that names no surface was read: a login alone proves no person"
    );
}

#[test]
fn a_change_or_a_person_past_its_bound_is_no_bidding_and_is_never_cut() {
    // Letters, not bytes: a name in another script is held to the same count.
    let of = |letters: usize| "é".repeat(letters);
    for (key, most) in [("change", 300), ("person", 100)] {
        let whole = read(&saying(key, json!(of(most)))).expect("one at its bound reads");
        let kept = serde_json::to_value(&whole).expect("it writes");
        assert_eq!(
            kept[key],
            json!(of(most)),
            "a {key} at its bound is kept whole"
        );
        assert_eq!(
            read(&saying(key, json!(of(most + 1)))),
            None,
            "a {key} a letter past its bound was read: cut, it would be keyed as another"
        );
        assert_eq!(read(&saying(key, json!(""))), None, "an empty {key}");
        assert_eq!(read(&without(key)), None, "no {key}");
    }
}

#[test]
fn a_word_this_node_doesnt_know_is_kept_as_said_and_one_past_its_bound_is_none() {
    for key in ["by", "surface"] {
        let newer = read(&saying(key, json!("tide-pool"))).expect("a newer word reads");
        let kept = serde_json::to_value(&newer).expect("it writes");
        assert_eq!(
            kept[key],
            json!("tide-pool"),
            "a {key} not known here is kept"
        );
        let whole = "a".repeat(64);
        assert!(
            read(&saying(key, json!(whole))).is_some(),
            "a {key} of 64 letters is no word"
        );
        assert_eq!(
            read(&saying(key, json!(format!("{whole}a")))),
            None,
            "a {key} of 65 letters was read as a word"
        );
        assert_eq!(read(&without(key)), None, "no {key}");
    }
}

#[test]
fn a_bidding_bid_at_no_instant_is_none() {
    for at in [
        json!("yesterday"),
        json!("2026-12-14"),
        json!(null),
        json!(7),
    ] {
        assert_eq!(
            read(&saying("at", at.clone())),
            None,
            "a bidding bid at {at} was read: it could be set neither before nor after another"
        );
    }
    assert_eq!(read(&without("at")), None, "a bidding with no time");
}

#[test]
fn a_bidding_that_says_more_than_this_node_knows_is_none() {
    let narrowed = saying("until", json!("2026-12-15T00:00:00Z"));
    assert_eq!(
        read(&narrowed),
        None,
        "a bidding saying more than this node reads was read without it: what it left out \
         may be what narrows the bidding"
    );
}

#[test]
fn only_a_bidding_bid_later_replaces_the_one_held() {
    let held = bid_at("2026-12-14T15:00:00Z");
    assert!(
        bid_at("2026-12-14T15:00:00.001Z").replaces(&held),
        "one bid a millisecond later doesn't replace the one held"
    );
    for at in [
        "2026-12-14T15:00:00Z",
        "2026-12-14T14:59:59.999Z",
        // The same instant, said by another clock's offset.
        "2026-12-14T10:00:00-05:00",
        // Later by its letters, earlier by its instant.
        "2026-12-14T19:00:00+05:00",
    ] {
        assert!(
            !bid_at(at).replaces(&held),
            "one bid at {at} replaces one bid at 15:00:00Z: copies landing in another order \
             would leave another bidding held"
        );
    }
}

/// The one of `heard` a node ends holding, taking each in order as it
/// takes any: kept where nothing is held, or where it replaces the one
/// that is.
fn held_after(heard: &[&Bidding]) -> Bidding {
    let mut held: Option<&Bidding> = None;
    for bid in heard {
        if held.is_none_or(|held| bid.replaces(held)) {
            held = Some(bid);
        }
    }
    held.expect("something was heard").clone()
}

#[test]
fn of_two_bid_at_one_instant_the_same_one_stands_whichever_is_heard_first() {
    let bid = |key: &str, word: &str| read(&saying(key, json!(word))).expect("it reads");
    let (post, show, decline) = (
        bid("mode", "post"),
        bid("mode", "show"),
        bid("mode", "decline"),
    );
    let (typed, panel) = (bid("by", "typed"), bid("surface", "panel"));
    // Each pair with the one that stands last: the one that holds more
    // back, then the greater `by`, then the greater `surface`.
    for (one, stands) in [
        (&post, &show),
        (&show, &decline),
        (&post, &decline),
        (&post, &typed),
        (&post, &panel),
        (&typed, &show),
    ] {
        assert_eq!(
            &held_after(&[one, stands]),
            stands,
            "heard after it: {one:?}"
        );
        assert_eq!(
            &held_after(&[stands, one]),
            stands,
            "heard before {one:?}, it was written over: two nodes hearing the two in turn would \
             hold one each"
        );
    }
}

// A press is made on what a row showed, and a review posts only the
// draft that was shown: so a bidding may say which, in its harness's
// sum of it, and a node reads its shape and nothing in it. One in
// another shape is no bidding: a word cut or mended would stand for a
// draft nobody was shown.
#[test]
fn a_bidding_says_the_showing_it_was_pressed_on_whole_or_is_none() {
    let shown = saying("showing", json!(SHOWN));
    let whole = serde_json::from_value::<Bidding>(shown.clone());
    assert_eq!(
        whole.ok().and_then(|read| serde_json::to_value(read).ok()),
        Some(shown),
        "a bidding that names its showing is not written again as it was said"
    );
    for (word, what) in [
        (SHOWN[1..].to_owned(), "a letter short"),
        (format!("{SHOWN}0"), "a letter long"),
        (SHOWN.to_uppercase(), "in capitals"),
        (SHOWN.replace('0', "g"), "with a letter that is no hex"),
        (SHOWN.replace('0', " "), "with a blank in it"),
        (String::new(), "of no letters"),
    ] {
        let why = serde_json::from_value::<Bidding>(saying("showing", json!(word)))
            .map_or_else(|why| why.to_string(), |read| format!("read as {read:?}"));
        assert_eq!(
            why, "`showing` is 64 lowercase hex letters",
            "of a showing {what}"
        );
    }
    for word in [json!(null), json!(7), json!([SHOWN])] {
        assert_eq!(
            read(&saying("showing", word.clone())),
            None,
            "a bidding whose showing is {word} was read"
        );
    }
}

// Two presses at one instant that differ in what was shown alone are
// still two biddings, and every node that hears both ends holding the
// same one: the one that names a showing over the one that names
// none, then the greater by its bytes.
#[test]
fn of_two_bid_at_one_instant_on_two_showings_the_same_one_stands_whichever_is_heard_first() {
    let on = |showing: &str| read(&saying("showing", json!(showing))).expect("it reads");
    let none = read(&said()).expect("it reads");
    let (lesser, greater) = (on(SHOWN), on(&SHOWN.replace('0', "f")));
    for (one, stands) in [(&none, &lesser), (&lesser, &greater), (&none, &greater)] {
        for heard in [[one, stands], [stands, one]] {
            let held = held_after(&heard);
            assert_eq!(&held, stands, "of {heard:?}, whichever was heard first");
        }
    }
}

#[test]
fn a_field_refused_is_named_with_its_bound() {
    let refused = |said: &Value| {
        serde_json::from_str::<Bidding>(&said.to_string())
            .expect_err("it is no bidding")
            .to_string()
    };
    for (key, most) in [
        ("change", 300),
        ("person", 100),
        ("by", 64),
        ("surface", 64),
    ] {
        let why = refused(&saying(key, json!("")));
        assert!(
            why.starts_with(&format!("`{key}` is 1 to {most} letters")),
            "an empty {key} is refused in other words: {why}"
        );
    }
}

// A word a reader couldn't spell again would key, or be judged as,
// another than the one written, so the bidding is none, never mended.
#[test]
fn a_bidding_with_a_word_a_reader_couldnt_spell_again_is_none_naming_the_word() {
    for key in ["change", "person", "by", "surface"] {
        for (word, wrong) in [
            ("press\n", "holds a letter that doesn't show"),
            ("pre\u{200b}ss", "holds a letter that doesn't show"),
            (" press", "begins or ends with a blank"),
            ("press ", "begins or ends with a blank"),
        ] {
            let why = serde_json::from_value::<Bidding>(saying(key, json!(word)))
                .map_or_else(|why| why.to_string(), |read| format!("read as {read:?}"));
            assert_eq!(why, format!("`{key}` {wrong}"), "of a {key} said {word:?}");
        }
    }
    assert!(
        read(&saying("by", json!("a press"))).is_some(),
        "a blank within a word made it no bidding"
    );
}
