//! The addresses a link reads of a session's presence, each reader
//! against the one list a presence is judged by: what the session
//! answers to and what its presence lists are that list's, so a link
//! hears a session by its newest address and its own as the worker's
//! refusal and the cell's finder do, and by no older one let go.

use super::*;

/// A session whose id ends in the address `OWN`.
const LANE: &str = "20261205-0a1b2c3d4e5f";

/// The address [`LANE`] always has: its id's last eight.
const OWN: &str = "2C3D4E5F";

/// The address [`LANE`] signs its words with, the first it lists.
const SIGNED: &str = "SIGNED";

/// Seventy-two addresses: the one the session signs with first, its
/// own second, where the newest alone would let it go, and seventy
/// older ones oldest first.
fn said() -> Vec<String> {
    let older = (1..=70).map(|n| format!("PAST{n:02}"));
    [SIGNED.to_owned(), OWN.to_owned()]
        .into_iter()
        .chain(older)
        .collect()
}

/// The sixty-four of [`said`] its presence is judged by: the first,
/// its own and the newest sixty-two of the older ones.
fn judged() -> Vec<String> {
    let newest = (9..=70).map(|n| format!("PAST{n:02}"));
    [SIGNED.to_owned(), OWN.to_owned()]
        .into_iter()
        .chain(newest)
        .collect()
}

#[test]
fn a_session_answers_to_the_addresses_its_presence_is_judged_by() {
    // Proves what a link holds a session to answer to is the list its
    // presence is judged by and its id after: of seventy-two the
    // first, its own and the newest, never the first sixty-four nor
    // the first and the newest read without whose list it is.
    let body = json!({"session": LANE, "addresses": said()});

    // The tests' own `names` reads a frame, so the link's is named whole.
    let answers = super::super::names(LANE, &body);

    let mut judged = judged();
    judged.push(LANE.to_owned());
    assert_eq!(answers, judged, "the judged sixty-four, then its id");
}

#[test]
fn a_presence_lists_the_addresses_it_is_judged_by() {
    // Proves a presence lists, as a link asks it, the addresses it is
    // judged by in either case: the newest past the first sixty-four
    // and its own, which the newest alone would let go, and no older
    // one let go, nor its session's id.
    let presence = store::Presence {
        session: LANE.to_owned(),
        body: Arc::new(json!({"session": LANE, "addresses": said()})),
        elsewhere: Some("tern".to_owned()),
        lives: true,
        unreachable_since: None,
    };

    let listed = |name: &str| lists(&presence, name);

    assert!(listed(SIGNED), "the one it signs with");
    assert!(listed("PAST70"), "its newest, the 72nd it lists");
    assert!(listed("past09"), "the oldest kept, in lower case");
    assert!(listed(&OWN.to_lowercase()), "its own, the 2nd");
    assert!(!listed("PAST08"), "the newest let go");
    assert!(!listed("PAST01"), "the oldest, among the first 64");
    assert!(!listed(LANE), "its id is no address it lists");
}
