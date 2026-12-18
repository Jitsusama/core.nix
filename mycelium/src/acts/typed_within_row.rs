//! The cases of a row that says how lately the person must have
//! written to whoever asks its act (`typed_within_s`): read as an
//! act where it names a whole number of seconds, and left out, its
//! asker told the cause, where it names anything else.

use serde_json::json;

use super::tests::{declarers, declaring};
use super::{TELLS, asked};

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
             \"apart_s\", \"hyphae\", \"takes\", \"hands\" and \"typed_within_s\" and no other"
        ),
        "{why}"
    );
}
