//! The sessions a link let go, as the `gone` kind lists them: one
//! another machine ran whose presence a link dropped here, with the
//! machine that last said it, that presence whole and since when,
//! for as long as no presence of it stands in this node's reading.
//! It says a link let the presence go, never that the session ended.

use std::time::{Duration, Instant};

use super::told_lost::{looks_in, started};
use super::*;

/// What a machine says of `session`, as its link carries it.
fn said_of(session: &str) -> Value {
    json!({"session": session, "addresses": [session.to_ascii_uppercase()], "groups": [],
           "busy": false, "state": "listening", "at": "2026-12-15T00:00:00Z"})
}

/// Has `machine`'s link carry `session` to `store`.
fn carried(store: &Memory, session: &str, machine: &str) {
    store
        .put_presence(session, machine, &said_of(session))
        .expect("its link keeps it");
}

/// Has `machine`'s link let `session` go from `store`.
fn dropped(store: &Memory, session: &str, machine: &str) {
    store
        .remove_presence(session, machine)
        .expect("its link lets it go");
}

/// Now, as a store counts it.
fn clock() -> i64 {
    jiff::Timestamp::now().as_millisecond()
}

/// Waits until the clock a store reads is past `at`, so a let-go made
/// next is told from one made then. No load makes it late: the clock
/// moves on while this waits its turn, and it is asked once more
/// before the wait is given up, so the five seconds bound only a
/// clock that stands still or was set back.
fn clock_past(at: i64) {
    let give_up = Instant::now() + Duration::from_secs(5);
    while clock() <= at {
        assert!(
            Instant::now() < give_up || clock() > at,
            "the clock read no later than {at} for five seconds"
        );
        std::thread::yield_now();
    }
}

/// The gone skiff's node lists, as the daemon interface lists the
/// kind, by key.
fn gone(skiff: &Shared<Memory>) -> BTreeMap<String, Value> {
    use crate::daemon::Holds as _;
    skiff
        .records("gone")
        .unwrap_or_default()
        .into_iter()
        .map(|(key, record)| (key, record.value()))
        .collect()
}

/// The keys of those records, in their order.
fn gone_keys(skiff: &Shared<Memory>) -> Vec<String> {
    gone(skiff).into_keys().collect()
}

/// When the record `one` says its session was let go, in
/// milliseconds since the epoch.
fn since(one: &Value) -> Option<i64> {
    one["since"].as_i64()
}

// A session elsewhere whose presence a link dropped was listed
// nowhere: its record went from the `session` kind and no kind said
// a link had let it go, so who watched it could not tell that from
// a record never there.
#[tokio::test]
async fn a_session_a_link_let_go_is_listed_gone_with_its_machine_presence_and_since() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    carried(&store, "s-tern", "tern");
    let skiff = started(dir.path(), &store);
    looks_in(&skiff, 0);
    assert_eq!(
        gone_keys(&skiff),
        [""; 0],
        "none is listed gone while its link carries it"
    );

    let before = clock();
    dropped(&store, "s-tern", "tern");
    let after = clock();
    looks_in(&skiff, 0);

    let listed = gone(&skiff);
    let [(key, one)] = &listed.iter().collect::<Vec<_>>()[..] else {
        panic!("the one session a link let go is listed gone once: {listed:?}");
    };
    assert_eq!(
        (key.as_str(), &one["kind"], &one["session"], &one["machine"]),
        (
            "gone:s-tern",
            &json!("gone"),
            &json!("s-tern"),
            &json!("tern")
        ),
        "it is keyed by its session and names the machine whose link let it go"
    );
    assert_eq!(
        one["presence"],
        said_of("s-tern"),
        "it carries the presence that machine last said, whole"
    );
    assert!(
        since(one).is_some_and(|at| (before..=after).contains(&at)),
        "and since when, the millisecond the store let it go, from {before} to {after}: \
         {one}"
    );
    assert_eq!(
        one["heard"], one["since"],
        "and it is heard when it was let go"
    );
    assert_eq!(
        one["key"], "gone:s-tern",
        "and the record says the key it is listed by"
    );
}

// The record says only that a link let the presence go here, so it
// stands no longer than that is true: a presence of the session
// standing again takes it away as it is asked, with no look between.
#[tokio::test]
async fn a_session_let_go_that_a_link_carries_again_is_listed_gone_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    carried(&store, "s-tern", "tern");
    let skiff = started(dir.path(), &store);
    dropped(&store, "s-tern", "tern");
    looks_in(&skiff, 0);
    assert_eq!(
        gone_keys(&skiff),
        ["gone:s-tern"],
        "a session a link let go is listed gone"
    );

    carried(&store, "s-tern", "wren");
    skiff.read_sessions();
    assert_eq!(
        gone_keys(&skiff),
        [""; 0],
        "once a presence of it stands in the node's reading, whichever machine says it, \
         it is listed gone no more, before any look"
    );

    dropped(&store, "s-tern", "wren");
    looks_in(&skiff, 0);
    assert_eq!(
        gone_keys(&skiff),
        ["gone:s-tern"],
        "and let go again it is listed gone again"
    );
}

// A session carried from one machine to another may be let go by the
// link of each: one record a session, saying the later word.
#[tokio::test]
async fn a_session_two_machines_links_let_go_is_listed_once_by_the_later_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    carried(&store, "s-roams", "wren");
    let skiff = started(dir.path(), &store);
    dropped(&store, "s-roams", "wren");
    let first = clock();
    clock_past(first);
    carried(&store, "s-roams", "tern");
    dropped(&store, "s-roams", "tern");
    looks_in(&skiff, 0);

    let listed = gone(&skiff);
    let [(key, one)] = &listed.iter().collect::<Vec<_>>()[..] else {
        panic!("a session two links let go is listed gone once: {listed:?}");
    };
    assert_eq!(
        (key.as_str(), &one["machine"]),
        ("gone:s-roams", &json!("tern")),
        "it names the machine whose link let it go later, though wren sorts after tern \
         and was let go first"
    );
    assert!(
        since(one).is_some_and(|at| at > first),
        "and says since the later let-go, past {first}: {one}"
    );
}

// Who watches the kind is told as a look finds the gone moved, and by
// no look that finds them as they were. The last look finds another
// machine's link let the session go since, and no session the node
// reads changed by it, so what tells there is the kind's own watch
// and none that follows the sessions read.
#[tokio::test]
async fn who_watches_the_gone_is_told_by_each_look_that_finds_them_moved_and_no_other() {
    use crate::daemon::Holds as _;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    carried(&store, "s-tern", "tern");
    let skiff = started(dir.path(), &store);
    let Some(mut told) = skiff.told("gone") else {
        panic!("the node holds the kind `gone`, so it can be watched");
    };
    let mut moved = |why: &str| {
        let moved = told.has_changed().expect("the node still stands");
        told.borrow_and_update();
        (moved, why.to_owned())
    };

    looks_in(&skiff, 0);
    dropped(&store, "s-tern", "tern");
    let unlooked = moved("a look that finds none gone, and a let-go no look has taken");
    looks_in(&skiff, 0);
    let taken = moved("the look that finds a session let go");
    looks_in(&skiff, 0);
    let same = moved("a look that finds the gone as they were");
    carried(&store, "s-tern", "tern");
    skiff.read_sessions();
    looks_in(&skiff, 0);
    let back = moved("the look that finds it carried again");
    dropped(&store, "s-tern", "tern");
    looks_in(&skiff, 0);
    let again = moved("the look that finds it let go again");
    clock_past(clock());
    carried(&store, "s-tern", "wren");
    dropped(&store, "s-tern", "wren");
    looks_in(&skiff, 0);
    let other = moved("the look that finds another machine's link let it go since");
    let seen = [unlooked, taken, same, back, again, other];
    let each = seen.each_ref().map(|(moved, _)| *moved);
    let by = seen.each_ref().map(|(_, why)| why.as_str());
    assert_eq!(
        each,
        [false, true, false, true, true, true],
        "who watches is told by, in turn: {by:#?}"
    );
}

// The interface's `hello` names each kind with the fields of its
// records that move: of a session gone, all but the session itself,
// since a later let-go by another machine's link changes the rest.
#[tokio::test]
async fn the_node_says_it_holds_the_gone_and_which_of_their_fields_move() {
    use crate::daemon::Holds as _;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = started(dir.path(), &store);
    assert_eq!(
        skiff.kinds().get("gone"),
        Some(&vec!["machine", "presence", "since"]),
        "the kind `gone` is among those the node holds, its machine, presence and since \
         live"
    );
}
