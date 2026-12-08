//! The cases of records beyond the node that go unread together: how
//! each is counted, and the one question the keeper is asked of them.
//! Those of one copy unread are in copied.rs, and those of the node's
//! own read failing in sent.rs.

use std::fs;

use super::*;

// Each record beyond the node is counted apart: two unread three reads
// running are asked of the keeper in one question, each with its own
// count and the words of its own read. One that reads while the other
// stays unread is counted anew from there, so the two are then asked
// of at different reads. One that reads, or is no longer there, is
// counted no more.
#[test]
fn each_record_unread_is_counted_apart_and_one_gone_is_counted_no_more() {
    let scene = Scene::new();
    let folder = tempfile::tempdir().expect("a folder");
    let path = folder.path().join("seats-status.json");
    fs::write(&path, "{\"asks\": []}").expect("a record that names no time");
    let unit = Asked {
        seats: Some(path.clone()),
        ..Asked::default()
    };
    let mut state = State::default();
    // What a read asks the keeper: the seats' record is unread at
    // each, and the unanswered where the node is `slow`.
    let keeper_asked = |state: &mut State, slow: bool| -> Vec<String> {
        let unanswered = if slow {
            Err("the node was slow")
        } else {
            Ok("")
        };
        let due = further(&unit, &scene.look(NOW), state, unanswered).0;
        due.into_iter()
            .filter(|line| line.to == KEEPER && line.asks)
            .map(|line| line.text)
            .collect()
    };
    let before = [
        keeper_asked(&mut state, true),
        keeper_asked(&mut state, true),
    ];
    assert!(
        before.iter().all(Vec::is_empty),
        "the keeper was asked before the third read running: {before:?}"
    );
    assert_eq!(
        keeper_asked(&mut state, true),
        [
            "Cadence signal: its reads of 2 records have failed, so it says nothing those \
             records would have it say until each reads again: the seats' record, 3 reads \
             running, whose last words were \"it names no time it was written\"; the \
             unanswered, 3 reads running, whose last words were \"the node was slow\""
        ],
        "the keeper wasn't asked once of both records, each in its own read's words"
    );
    // The unanswered reads once and is unread again: its count begins
    // anew while the seats' record's runs on.
    let between = [
        keeper_asked(&mut state, false),
        keeper_asked(&mut state, true),
    ];
    assert!(
        between.iter().all(Vec::is_empty),
        "the keeper was asked at a read neither record's count asks at: {between:?}"
    );
    let sixth = keeper_asked(&mut state, true);
    let seventh = keeper_asked(&mut state, true);
    let ([of_seats], [of_waits]) = (sixth.as_slice(), seventh.as_slice()) else {
        panic!("the keeper wasn't asked of each record at its own read: {sixth:?}, {seventh:?}");
    };
    assert!(
        of_seats.contains("its read of the seats' record has failed 6 reads running")
            && of_seats.ends_with("That read's last words: \"it names no time it was written\""),
        "the keeper wasn't asked of the seats' record at its sixth, alone: {of_seats}"
    );
    assert!(
        of_waits.contains("its read of the unanswered has failed 3 reads running")
            && of_waits.ends_with("That read's last words: \"the node was slow\""),
        "the keeper wasn't asked of the unanswered at its own third, alone: {of_waits}"
    );
    fs::remove_file(&path).expect("the record goes");
    let (_, read_as) = further(&unit, &scene.look(NOW), &mut state, Ok(""));
    assert!(
        state.blind.is_empty() && read_as.iter().any(|read| read == "no seats' record"),
        "a record gone, or one that read, was still counted unread: {:?}, {read_as:?}",
        state.blind
    );
}
