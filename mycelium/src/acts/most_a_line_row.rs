//! The cases of a row that says the most runs its act begins for
//! one line of the person's to whoever asks it (`most_a_line`):
//! read as an act where it names a whole number beside the seconds
//! since that line, and left out, its asker told the cause, where it
//! names anything else or stands with no such seconds.

use serde_json::json;

use super::tests::{declarers, declaring};
use super::{TELLS, asked};

/// What a row left unread is told ends with, on kestrel, for the
/// act `opens-a-page`: what mends it, whose that is and who is told.
fn mends() -> String {
    format!(
        "What mends it is kestrel's configuration declaring it so, which is for whoever \
         keeps kestrel to bring about. No ask runs opens-a-page there until then: {TELLS}"
    )
}

// An act that raises a window before the person runs once for the
// line they typed, and no more for it however often its session
// asks. A row says the most runs a line lets, beside the seconds
// that line may be old by, and stays an act.
#[test]
fn a_row_that_says_the_most_runs_one_line_lets_is_read_as_an_act() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    for most in [json!(1), json!(4), json!(4_294_967_295_u32)] {
        let file = declaring(
            folder.path(),
            &json!({"opens-a-page": {"runs": ["/bin/true"], "typed_within_s": 1800,
                                     "most_a_line": most}}),
        );
        let act = asked(&file, "opens-a-page", &declarers(), "kestrel");
        assert_eq!(
            act.map(|act| act.runs),
            Ok(vec!["/bin/true".to_owned()]),
            "a row naming {most} runs a line is an act, its words those it declares"
        );
    }
}

// Read past, a row whose most runs are in no shape would run as
// often as it is asked for one line: the reverse of what whoever
// declared it meant. It is no act, and its asker is told what the
// key holds, what mends it and whose that is.
#[test]
fn a_row_whose_most_a_line_is_in_no_shape_is_left_out_and_says_what_it_held() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    for (held, said) in [
        (json!(0), "0"),
        (json!(-1), "-1"),
        (json!(1.5), "1.5"),
        (json!(4_294_967_296_u64), "4294967296"),
        (json!("4"), "\"4\""),
        (json!(null), "null"),
        (json!([4]), "[4]"),
        (json!(true), "true"),
    ] {
        let file = declaring(
            folder.path(),
            &json!({
                "opens-a-page": {"runs": ["/bin/true"], "typed_within_s": 1800,
                                 "most_a_line": held},
                "frees": {"runs": ["/bin/true"]},
            }),
        );
        assert_eq!(
            asked(&file, "opens-a-page", &declarers(), "kestrel"),
            Err(format!(
                "kestrel declares an act named opens-a-page that its node doesn't read, so \
                 it isn't run: its \"most_a_line\" holds {said}, and the runs it begins \
                 for one line of the person's are a whole number from 1 to 4294967295, or \
                 the key is left out. {}",
                mends()
            )),
            "a row whose `most_a_line` is {said} is no act"
        );
        assert!(
            asked(&file, "frees", &declarers(), "kestrel").is_ok(),
            "and the act beside it stands"
        );
    }
}

// The runs are counted against a line of the person's, and a row
// that names no seconds since one is held to no line: read past,
// it would run for any asker and count nothing. It is no act, and
// its asker is told which key it lacks.
#[test]
fn a_row_that_says_its_most_a_line_and_no_seconds_since_one_is_left_out_and_says_so() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = declaring(
        folder.path(),
        &json!({
            "opens-a-page": {"runs": ["/bin/true"], "most_a_line": 1},
            "frees": {"runs": ["/bin/true"]},
        }),
    );
    assert_eq!(
        asked(&file, "opens-a-page", &declarers(), "kestrel"),
        Err(format!(
            "kestrel declares an act named opens-a-page that its node doesn't read, so it \
             isn't run: its row holds \"most_a_line\" and no \"typed_within_s\", and its \
             runs are counted for a line of the person's only where the row says the \
             seconds since that line. {}",
            mends()
        )),
        "a row that counts its runs for a line and is held to none is no act"
    );
    assert!(
        asked(&file, "frees", &declarers(), "kestrel").is_ok(),
        "and the act beside it stands"
    );
}

// The seconds since the person's line are said before the most
// runs a line lets where a row has both in no shape: one cause is
// said, the same at every read.
#[test]
fn a_row_whose_seconds_and_most_a_line_are_both_in_no_shape_says_its_seconds() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = declaring(
        folder.path(),
        &json!({"opens-a-page": {"runs": ["/bin/true"], "typed_within_s": 0,
                                 "most_a_line": 0}}),
    );
    let why = asked(&file, "opens-a-page", &declarers(), "kestrel").expect_err("it is unread");
    assert!(
        why.contains("its \"typed_within_s\" holds 0, and the seconds since"),
        "{why}"
    );
}

// The line a row left out for a stray key leaves names every key a
// row may hold, so whoever declared it reads which they are.
#[test]
fn a_row_left_out_for_a_key_no_row_holds_is_told_most_a_line_among_those_one_may() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = declaring(
        folder.path(),
        &json!({"frees": {"runs": ["/bin/true"], "most_a_lines": 1}}),
    );
    let why = asked(&file, "frees", &declarers(), "kestrel").expect_err("its row is unread");
    assert!(
        why.contains(
            "its row holds the key \"most_a_lines\", and a row holds \"runs\", \"does\", \
             \"apart_s\", \"hyphae\", \"takes\", \"hands\", \"typed_within_s\", \
             \"most_a_line\" and \"beside\" and no other"
        ),
        "{why}"
    );
}
