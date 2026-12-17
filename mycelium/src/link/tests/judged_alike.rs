//! The addresses a link reads of a session's presence, each reader
//! against the one list a presence is judged by: what the session
//! answers to and what its presence lists are that list's, so a link
//! hears a session by its newest address and its own as the worker's
//! refusal and the cell's finder do, and by no older one let go.

use super::*;
use crate::link::presence::heard::names::may_answer_to;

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

/// A presence of [`LANE`] that lists `addresses`, as tern says it.
fn lane_listing(addresses: &Value) -> store::Presence {
    store::Presence {
        session: LANE.to_owned(),
        body: Arc::new(json!({"session": LANE, "addresses": addresses})),
        elsewhere: Some("tern".to_owned()),
        lives: true,
        unreachable_since: None,
    }
}

#[test]
fn a_presence_may_answer_to_a_name_only_where_it_says_it() {
    // Proves what is asked of a presence before its names are built
    // says yes wherever they could hold the name, in either case, and
    // no only where they can't: the names are its id and some of what
    // it lists, so one listed that is let go past the sixty-four is a
    // yes, which the names built then settle.
    let lane = lane_listing(&json!(said()));
    let may = |name: &str| may_answer_to(&lane, &[name.to_owned()]);

    assert!(may(LANE), "its id");
    assert!(may(&LANE.to_uppercase()), "its id in upper case");
    assert!(may("past70"), "an address it lists, in lower case");
    assert!(may("PAST01"), "one it lists and is judged by no more");
    assert!(!may("OTHER1"), "an address it never lists");
    assert!(
        !may_answer_to(&lane, &[]),
        "no name is asked of it, so it answers to none"
    );
    let unlisted = lane_listing(&json!("SIGNED"));
    assert!(
        !may_answer_to(&unlisted, &[SIGNED.to_owned()]),
        "its addresses are no list, so it lists none"
    );
    assert!(
        may_answer_to(&unlisted, &[LANE.to_owned()]),
        "its id all the same"
    );
}

/// Whether `store` keeps a presence of `session`.
fn keeps(store: &Memory, session: &str) -> bool {
    store.presences().iter().any(|one| one.session == session)
}

#[tokio::test]
async fn a_workers_presence_that_shares_no_name_builds_the_names_of_no_session_standing() {
    // Proves a worker's presence is held against the sessions that
    // stand elsewhere with the names of none of them built where it
    // shares none: a working lane says its presence every few
    // seconds, and each one built the names of every session a node
    // knows of.
    let skiff = Memory::default();
    skiff.start_here(
        "here01",
        json!({"session": "here01", "addresses": ["HERE01"]}),
        true,
    );
    let osprey = json!({"session": "ospr01", "addresses": ["OSPREY"]});
    skiff
        .put_presence("ospr01", "osprey", &osprey)
        .expect("osprey's session is kept");
    let worker = |connection: Connection| Connection {
        worker: true,
        ..connection
    };
    let (_skiff_end, _far_reading, mut far_writing) = skiff_over(skiff.clone(), worker, None);
    let have = Frame::Have {
        messages: Vec::new(),
        living: Some(Vec::new()),
    };
    let hello = Frame::Hello(realm("tern").hello());
    says(&mut far_writing, &[hello, have, planted("first", "FIRST1")]).await;
    until(&skiff, |store| keeps(store, "first")).await;
    // What the first word built is not the lane's.
    built::taken("answers");

    says(&mut far_writing, &[planted("lane", "LANE01")]).await;
    until(&skiff, |store| keeps(store, "lane")).await;

    let built = built::taken("answers");
    assert_eq!(
        built, 0,
        "the lane shares a name with neither session standing, and the names of {built} \
         were built to know it"
    );
}
