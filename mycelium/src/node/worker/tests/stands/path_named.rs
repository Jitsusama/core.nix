//! A start named for a hold by the path of a session's record: the
//! end of the session that record is of is held, as it is where
//! the start names the session by its id, and a record of another
//! session holds none.

use serde_json::json;

use super::super::super::{Holdings, Said};
use super::super::presence;
use super::connects;
use super::restarts::{ended, lives_to_a_link, machine, named_for, said_of, says_ended};

// A session may name what its hold starts next by the path of its
// own record, which pi takes after `--session` as it takes an id.
// The node reads such a word as the session its file's name ends
// in, so the end that session says as it quits is held as one
// named by the id alone is: while its connection is open, and once
// its program has gone.
#[tokio::test(start_paused = true)]
async fn an_end_said_in_a_hold_named_a_start_by_its_sessions_record_reads_as_living() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = machine(dir.path());
    let hold = shared.held.join("5e551011.json");
    let record = "/home/kestrel/sessions/2001-02-03T04-05-06Z_09h5.jsonl";
    named_for(&hold, "again", &json!(["pi", "--session", record]));
    let holdings = Holdings::default();
    let present = connects(&shared, &holdings, Some(500));
    let answer = present.be(presence("09h5", "3WRKR5"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    let answer = present.be(ended("09h5", "3WRKR5"));
    assert!(matches!(answer, Ok(Said::Present)), "held: {answer:?}");
    present.leave();
    holdings.let_go_ended(&shared);
    assert!(
        lives_to_a_link(&shared.store, "09h5"),
        "it reads as living once its program has gone, its hold named a start by its record"
    );
    assert_eq!(
        said_of("09h5", "the hold it ran in starts that session no more"),
        (1, 0),
        "the log says once that the end was held, and never that it was written"
    );
}

// A record is a session's own by its whole name, or by what that
// name ends in after its last `_`, and never by ending in the id's
// letters alone: a start named by another session's record starts
// the session that says its end no more, so that end is written as
// it is said.
#[tokio::test(start_paused = true)]
async fn an_end_said_in_a_hold_named_a_start_by_anothers_record_is_written() {
    for name in ["2001-02-03T04-05-06Z_x09h6", "x09h6", "09h6_another"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = machine(dir.path());
        let hold = shared.held.join("5e551011.json");
        let record = format!("/home/kestrel/sessions/{name}.jsonl");
        named_for(&hold, "again", &json!(["pi", "--session", record]));
        let holdings = Holdings::default();
        let present = connects(&shared, &holdings, Some(500));
        let answer = present.be(presence("09h6", "3WRKR5"));
        assert!(answer.is_ok(), "named by {name}, it is present: {answer:?}");
        let answer = present.be(ended("09h6", "3WRKR5"));
        assert!(
            answer.is_ok(),
            "named by {name}, its end is taken: {answer:?}"
        );
        assert!(
            says_ended(&shared.store, "09h6"),
            "written as said, its hold named a start by the record {name}"
        );
        assert_eq!(
            said_of("09h6", "").0,
            0,
            "named by {name}: and the log says none held"
        );
    }
}
