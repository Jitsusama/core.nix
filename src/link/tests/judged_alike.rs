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

#[test]
fn the_addresses_kept_are_the_first_its_own_and_the_newest_at_each_count() {
    // Proves the one rule a presence is judged by and a room's row is
    // cut by keeps, at each count, the first address a session lists,
    // its own and the newest of the rest, and under a count of two
    // those two all the same. Council 000177 (F4, F9, F14): the rule
    // took a count and no case held it but through its two callers.
    let said = said();
    let all: Vec<&str> = said.iter().map(String::as_str).collect();
    let kept = |most: usize| forage::kept_of(LANE, &all, most);

    for most in [0, 1, 2] {
        assert_eq!(
            kept(most),
            [SIGNED, OWN],
            "at {most}: other than the two kept whatever the count"
        );
    }
    assert_eq!(
        kept(8),
        [
            SIGNED, OWN, "PAST65", "PAST66", "PAST67", "PAST68", "PAST69", "PAST70"
        ],
        "at eight: other than the first, its own and the newest six"
    );
    assert_eq!(
        kept(64),
        judged(),
        "at sixty-four: other than what a presence is judged by"
    );
    assert_eq!(kept(72), all, "at as many as it lists: one is let go");
}
