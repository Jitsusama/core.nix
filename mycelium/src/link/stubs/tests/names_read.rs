//! What a making of stubs reads to know which names more than one
//! session goes by: of a reading that differs from the one before in
//! one presence, that presence alone, since how many sessions go by
//! each name is kept between readings with where sessions live
//! ([`crate::link::usable::known`]) and moved by what came, went or
//! said something new. Counted afresh of every session standing at
//! each making, it was most of what a making cost a node's one
//! thread, and grew with every session of the realm.
//!
//! A module of `../../stubs.rs`'s tests, kept apart since that file
//! is past the length a file may have.

use super::super::super::built;
use super::*;

/// How many lanes of kestrel's each case tells tern of.
const LANES: usize = 8;

/// The lanes of kestrel's a case tells of, each going by one name of
/// its own, their ids opening with `of` so no other case's stubs are
/// theirs.
fn lanes(of: &str) -> Vec<Presence> {
    let lane_of = |nth: usize| {
        lane(
            &format!("{of}-k{nth}"),
            "kestrel",
            &[&format!("K{nth}{of}")],
        )
    };
    (0..LANES).map(lane_of).collect()
}

/// What `told` says under `key` of `session`, null where it tells no
/// stub of it or the stub says no such thing.
fn says(told: &Told, session: &str, key: &str) -> Value {
    let stub = told.stubs.get(session);
    (stub.and_then(|stub| stub.get(key)).cloned()).unwrap_or_default()
}

#[test]
fn a_making_reads_who_goes_by_what_of_the_one_session_that_said_something_new() {
    // Proves a making of stubs counts who goes by which name from
    // what stood, reading only the presence that differs: one session
    // of eight says another title, and of the eight one is read.
    let mut said = lanes("NEW");
    told_tern(&Reading::new(said.clone()));
    built::taken("lives read");

    let moved = said.first_mut().expect("a case tells of eight lanes");
    let body = Arc::make_mut(&mut moved.body).as_object_mut();
    let body = body.expect("a lane's body is a map");
    body.insert("title".to_owned(), json!("another lane"));
    let again = told_tern(&Reading::new(said.clone()));
    let read = built::taken("lives read");
    assert_eq!(
        says(&again, "NEW-k0", "title"),
        "another lane",
        "the one that moved says what it says now"
    );
    assert_eq!(
        read, 1,
        "a making in which one of {LANES} sessions moved read what {read} go by"
    );

    // Told again of the same presences, nothing is read: a reading
    // in which none moved is never a build of every presence.
    told_tern(&Reading::new(said.clone()));
    let read = built::taken("lives read");
    assert_eq!(
        read, 0,
        "a making in which no session moved read what {read} go by"
    );

    // One gone leaves nothing to read: what it gave is taken back.
    said.pop();
    let fewer = told_tern(&Reading::new(said));
    let read = built::taken("lives read");
    assert_eq!(
        fewer.stubs.len(),
        LANES - 1,
        "the seven that stay are told still"
    );
    assert_eq!(
        read, 0,
        "a making with one session gone read what {read} go by"
    );
}

#[test]
fn a_name_a_newcomer_goes_by_is_left_off_a_stub_with_the_newcomer_alone_read() {
    // Proves a count kept between readings still tells a name two
    // sessions go by from one that is a session's own: a session
    // here comes to go by a lane's name, the lane's stub is made
    // again without it though the lane said nothing new, and only the
    // newcomer is read.
    let mut realm = lanes("TWO");
    let before = told_tern(&Reading::new(realm.clone()));
    assert_eq!(
        says(&before, "TWO-k1", "addresses"),
        json!(["K1TWO"]),
        "a name one session goes by is on its stub"
    );
    built::taken("lives read");

    let newcomer = json!({"session": "TWO-h0", "addresses": ["k1two"]});
    realm.push(presence("TWO-h0", None, newcomer));
    let after = told_tern(&Reading::new(realm));
    let read = built::taken("lives read");
    assert_eq!(
        says(&after, "TWO-k1", "addresses"),
        json!([]),
        "a name two sessions go by now is on neither's stub"
    );
    assert_eq!(
        says(&after, "TWO-k2", "addresses"),
        json!(["K2TWO"]),
        "and a name still one session's own stays on its stub"
    );
    assert_eq!(
        read, 1,
        "a making that one session came to read what {read} go by"
    );
}
