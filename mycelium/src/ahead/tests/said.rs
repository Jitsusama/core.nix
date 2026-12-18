//! What `pi-carry ahead` said, as the hands read it: each line the
//! harness answers a pass asked or kept as landed, and each way it
//! can end with no answer.

use super::super::said::kept;
use super::super::{Packed, Unpacked, packed};

/// What the harness answered where it exited `code` having written
/// `line` and a newline.
fn answered(code: i32, line: &str) -> Result<Packed, Unpacked> {
    packed(Some(code), format!("{line}\n").as_bytes())
}

#[test]
fn a_pass_packed_is_read_by_its_number_and_how_many_parts_the_node_sends() {
    let read = answered(
        0,
        concat!(
            r#"{"kind":"ahead","session":"0193-ab","pass":3,"after":2,"parts":2,"#,
            r#""files":40,"bytes":123456,"gone":1}"#
        ),
    );

    assert_eq!(
        read,
        Ok(Packed::Pass {
            pass: 3,
            parts: 2,
            no_scratch: false
        }),
        "a pass's line is read otherwise than as its number and its parts"
    );
}

#[test]
fn a_pass_said_bare_is_read_as_one_that_holds_nothing_of_the_scratch() {
    let read = answered(
        0,
        concat!(
            r#"{"kind":"ahead","session":"0193-ab","pass":1,"after":0,"files":0,"#,
            r#""bytes":0,"gone":0,"bare":true,"parts":0}"#
        ),
    );

    assert_eq!(
        read,
        Ok(Packed::Pass {
            pass: 1,
            parts: 0,
            no_scratch: true
        }),
        "a line that says bare is read as a pass of the scratch"
    );
}

#[test]
fn a_pass_that_stands_is_read_by_its_number_and_whether_its_file_was_written_anew() {
    let stands = answered(0, r#"{"kind":"ahead","session":"0193-ab","stands":2}"#);
    let renamed = answered(
        0,
        r#"{"kind":"ahead","session":"0193-ab","stands":2,"renamed":true}"#,
    );

    assert_eq!(
        stands,
        Ok(Packed::Stands {
            pass: 2,
            renamed: false
        }),
        "a line that says a pass stands is read otherwise"
    );
    assert_eq!(
        renamed,
        Ok(Packed::Stands {
            pass: 2,
            renamed: true
        }),
        "a line that says its file was written anew is read as one that says nothing of it"
    );
}

#[test]
fn a_pass_not_due_is_read_with_the_harnesss_why() {
    let read = answered(
        0,
        r#"{"kind":"ahead","session":"0193-ab","not":"its scratch holds nothing"}"#,
    );

    assert_eq!(
        read,
        Ok(Packed::Not("its scratch holds nothing".to_owned())),
        "a line that says no pass is due is read otherwise than with its why"
    );
}

#[test]
fn a_failed_line_is_read_with_its_why_and_whether_only_a_whole_pass_can_be_next() {
    let failed = answered(
        1,
        r#"{"kind":"failed","why":"No pass of 0193-ab's scratch was written: its disk is full."}"#,
    );
    let whole = answered(
        1,
        r#"{"kind":"failed","why":"The record of its passes is lost.","wholeNext":true}"#,
    );

    assert_eq!(
        failed,
        Err(Unpacked {
            why: "No pass of 0193-ab's scratch was written: its disk is full.".to_owned(),
            whole_next: false
        }),
        "a failed line is read otherwise than with its why"
    );
    assert_eq!(
        whole,
        Err(Unpacked {
            why: "The record of its passes is lost.".to_owned(),
            whole_next: true
        }),
        "a failed line that asks for a whole pass is read as one that asks for none"
    );
}

// The harness says what it does beside its answer too, and a line a
// tool under it printed may come after: the answer is its last line
// that is JSON and names a kind.
#[test]
fn the_answer_is_the_last_line_that_is_json_and_names_a_kind() {
    let output = concat!(
        "packing 0193-ab\n",
        r#"{"kind":"ahead","session":"0193-ab","stands":1}"#,
        "\n",
        r#"{"kind":"ahead","session":"0193-ab","stands":2}"#,
        "\n",
        r#"{"note":"no kind here"}"#,
        "\n\n",
    );

    let read = packed(Some(0), output.as_bytes());

    assert_eq!(
        read,
        Ok(Packed::Stands {
            pass: 2,
            renamed: false
        }),
        "another line than the last that names a kind is read as the answer"
    );
}

#[test]
fn a_harness_that_ends_with_no_answer_says_how_it_ended_and_asks_for_no_whole_pass() {
    let from_before = packed(Some(64), b"Usage: pi-carry ...\n");
    let by_a_signal = packed(None, b"");
    let badly = packed(Some(1), b"TypeError: nothing here is JSON\n");
    let well = packed(Some(0), b"");
    let a_pass_of_no_number = answered(0, r#"{"kind":"ahead","session":"0193-ab","pass":0}"#);
    // A whole pass is asked only in a failure the harness said why of.
    let no_why = answered(1, r#"{"kind":"failed","wholeNext":true}"#);

    let said = |read: Result<Packed, Unpacked>| {
        let unpacked = read.expect_err("no answer is read as one");
        assert!(
            !unpacked.whole_next,
            "a harness that said no why is read as asking for a whole pass: {unpacked:?}"
        );
        unpacked.why
    };
    assert_eq!(
        said(from_before),
        "its harness takes no ask of a pass ahead: it exited 64, as one from before a pass does",
        "a harness from before a pass ahead is said otherwise"
    );
    assert_eq!(
        said(by_a_signal),
        "a signal ended it, saying nothing of why",
        "a harness a signal ended is said otherwise"
    );
    assert_eq!(
        said(badly),
        "it exited 1, saying nothing of why",
        "a harness that failed with no line is said otherwise"
    );
    assert_eq!(
        said(well),
        "it ended well and answered no line of a pass",
        "a harness that ended well with no line is said otherwise"
    );
    assert_eq!(
        said(a_pass_of_no_number),
        concat!(
            "its line names no pass, none that stands and no why: ",
            r#"{"kind":"ahead","pass":0,"session":"0193-ab"}"#
        ),
        "a line that names no pass is said otherwise than with the line"
    );
    assert_eq!(
        said(no_why),
        "it exited 1, saying nothing of why",
        "a failed line with no why is said otherwise"
    );
}

#[test]
fn a_pass_kept_as_landed_is_read_by_its_number_and_a_refusal_by_its_why() {
    let landed = |code, line: &str, pass| kept(Some(code), format!("{line}\n").as_bytes(), pass);

    assert_eq!(
        landed(0, r#"{"kind":"ahead","session":"0193-ab","landed":3}"#, 3),
        Ok(()),
        "a pass the harness kept as landed is read as one it didn't"
    );
    assert_eq!(
        landed(0, r#"{"kind":"ahead","session":"0193-ab","landed":2}"#, 3),
        Err("it ended well and named no such pass as landed".to_owned()),
        "another pass kept as landed is read as this one"
    );
    assert_eq!(
        landed(
            1,
            concat!(
                r#"{"kind":"failed","why":"#,
                r#""Pass 3 is none this machine sent tern of 0193-ab's scratch."}"#
            ),
            3
        ),
        Err("Pass 3 is none this machine sent tern of 0193-ab's scratch.".to_owned()),
        "a refusal to keep a pass is said otherwise than in the harness's words"
    );
    assert_eq!(
        kept(None, b"", 3),
        Err("a signal ended it, saying nothing of why".to_owned()),
        "a harness a signal ended is said otherwise"
    );
}
