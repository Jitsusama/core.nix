//! A hold begun by an arrival that lands parked: the session that
//! arrival brings is the hold's own, so the program that lays it
//! names the hold's next start and marks the hold parked as that
//! session would, and the hold is told who asked its start as before.
//!
//! A session carried at rest lands by `pi-carry arrive` alone, which
//! starts no pi. It asks its node, as the process the kernel shows
//! below the hold's program, to name pi reopening the session as
//! what the hold starts next, and to mark the hold parked. A node
//! that read no session in that arrival's words would take the
//! naming as another's and tell the hold of no asker from then on.

use serde_json::{Value, json};

use super::super::super::asker::asked;
use super::super::super::reads::client_with;
use super::{marks_its_hold, record_of, started_by, still_told, told_once_named};
use crate::node::worker::Holdings;

/// The command that lands `session` parked on skiff from tern, as a
/// carry the cell 7WRKR1 ordered gives it.
fn landing(session: &str) -> Value {
    let one = crate::carry::Done {
        session: session.to_owned(),
        started_before: None,
    };
    let ordered = crate::carry::Ordered {
        by: "7WRKR1".to_owned(),
        why: "tern is short of memory".to_owned(),
    };
    let start =
        crate::carry::parked_arriving("QEST-20261112-HARBOR", "tern", "skiff", &one, &ordered)
            .expect("a cell's order, with its reason, rides a parked arrival");
    json!(start.command)
}

// VTE40Q's term of 18 December 2026: from a hold whose command is an
// arrival that lands parked, a naming of pi reopening the session it
// brings, by its record's path or by its id, is the hold's own and
// marks nothing, and the same program marks the hold parked.
#[tokio::test]
async fn a_hold_an_arrival_that_lands_parked_began_names_its_sessions_pi_and_parks_unmarked() {
    for named in [record_of("01a1"), "01a1".to_owned()] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = started_by(dir.path(), Some(landing("01a1")));
        let after = told_once_named(&skiff, &named).await;
        still_told(&skiff, &after, &format!("its session named as {named}"));
        let parking = json!({"ParkOwn": {}});
        let (_, parked) = asked(client_with(&skiff, &Holdings::default()), parking).await;
        assert_eq!(
            parked,
            json!({"Ok": "Parked"}),
            "named as {named}: the hold is marked parked for it"
        );
        assert!(
            crate::hold::parked(&skiff.held, "5e551011").exists(),
            "named as {named}: where its holder reads the mark"
        );
        assert!(
            !skiff.is_marked("5e551011"),
            "named as {named}: and parking marks it another's no more than the naming did"
        );
    }
}

// And the arrival's words are no way round the mark: a naming of a
// session that arrival doesn't bring marks the hold, as from a hold
// begun by any other command.
#[tokio::test]
async fn a_hold_an_arrival_that_lands_parked_began_is_marked_by_a_naming_of_another_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = started_by(dir.path(), Some(landing("01a1")));
    assert!(
        marks_its_hold(&skiff, &record_of("01a2")).await,
        "a session the arrival doesn't bring is none of the hold's own"
    );
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = started_by(dir.path(), Some(landing("01a1")));
    let after = told_once_named(&skiff, "01a1").await;
    still_told(&skiff, &after, "beside it, the one it brings");
}
