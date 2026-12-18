//! Whether a carry's hands say a session lands parked on the
//! machine it goes to: only where that machine told the node they
//! are of that it lands one so, and the session's done file, read
//! again as the carry read it, says plainly that its session was at
//! rest. Anything less starts the session by the arrival that wakes
//! it, which every machine takes.

use std::fs;
use std::path::Path;

use super::super::{Hands, Through};
use super::hands_at;
use crate::carry::{Arriving, Done};

/// The hypha the case carries.
const QUEST: &str = "QEST-20261218-BBBBBB";

/// What a node says to the hands it made: nothing of any arrival or
/// of the rest, and that tern alone lands a session parked.
fn node() -> Arriving {
    Arriving {
        said: Box::new(|_, _, _| None),
        end: Box::new(|_, _, _| Ok(())),
        lands_parked: Box::new(|to| to == "tern"),
        rest_went: Box::new(|_| false),
    }
}

/// Leaves `session`'s done file in `handover`, saying `more` beside
/// its session and its trees.
fn left(handover: &Path, session: &str, more: &str) {
    let done = format!(r#"{{"session": "{session}", "trees": []{more}}}"#);
    fs::write(handover.join(format!("{session}.done.json")), done).expect("a done file");
}

/// Whether `hands` say the session of `done` named `session` lands
/// parked on `to`.
fn lands(hands: &mut Through, done: &[Done], session: &str, to: &str) -> bool {
    let one = (done.iter().find(|one| one.session == session)).expect("its done file was read");
    hands.lands_parked(one, to)
}

#[test]
fn hands_say_a_session_lands_parked_only_by_its_done_file_and_the_machines_word_both() {
    let (_dir, at, hands) = hands_at(QUEST);
    left(&at, "s-rest", r#", "landsParked": true"#);
    left(&at, "s-woke", "");
    left(&at, "s-not", r#", "landsParked": false"#);
    left(&at, "s-word", r#", "landsParked": "true""#);
    let (_other, _, mut unasked) = hands_at(QUEST);
    let mut hands = hands.arriving(node());
    let done = hands.done().expect("the handover is read");
    assert!(
        lands(&mut hands, &done, "s-rest", "tern"),
        "a done file that says so, to a machine that said it lands one parked"
    );
    assert!(
        !lands(&mut hands, &done, "s-rest", "wren"),
        "to a machine that never said so, none lands parked"
    );
    for (session, which) in [
        ("s-woke", "says nothing of it"),
        ("s-not", "says it doesn't"),
        ("s-word", "says it in a word that is no plain yes"),
    ] {
        assert!(
            !lands(&mut hands, &done, session, "tern"),
            "nor does one whose done file {which}"
        );
    }
    assert!(
        !lands(&mut unasked, &done, "s-rest", "tern"),
        "nor any by hands with no node to ask what tern said"
    );

    // Written anew since the carry read it, it is no word of what
    // the carry starts from.
    left(&at, "s-rest", r#", "landsParked": true, "fence": "strict""#);
    assert!(
        !lands(&mut hands, &done, "s-rest", "tern"),
        "a done file that changed since it was read says nothing"
    );
    let done = hands.done().expect("the handover is read again");
    assert!(
        lands(&mut hands, &done, "s-rest", "tern"),
        "until the carry has read it as it stands"
    );
}
