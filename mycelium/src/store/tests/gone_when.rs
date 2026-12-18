//! When a store let each session go: a session another machine ran
//! whose presence was let go here is answered with the time it was
//! let go, as the store kept it then, and that time stands until the
//! same machine lets the same session go again. One body of asserts
//! runs over the folders and over the fake, so the fake can't drift
//! from what the folders do.

use std::fs;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::removed::folders;
use crate::store::{Presence, Store, memory};

/// Each session `store` let go, its presence read, with when it says
/// it did, in milliseconds since the epoch.
fn let_go(store: &impl Store) -> Vec<(Presence, i64)> {
    (store.gone_when().into_iter())
        .map(|one| (one.presence(), one.at))
        .collect()
}

/// When `store` says it let go of the `session` that `machine` ran,
/// each time it says so.
fn when(store: &impl Store, session: &str, machine: &str) -> Vec<i64> {
    (let_go(store).into_iter())
        .filter(|(one, _)| one.session == session && one.elsewhere.as_deref() == Some(machine))
        .map(|(_, at)| at)
        .collect()
}

/// A presence as a session says one.
fn presence(session: &str) -> Value {
    json!({"session": session, "addresses": [], "groups": [], "state": "listening"})
}

/// Now, as a store counts it.
fn now() -> i64 {
    jiff::Timestamp::now().as_millisecond()
}

/// Waits until the clock a store reads is past `at`, so a let-go made
/// next is told from one made then. No load makes it late, since the
/// clock moves on while this waits its turn: the five seconds bound
/// only a clock that stands still or was set back.
fn past(at: i64) {
    let give_up = Instant::now() + Duration::from_secs(5);
    while now() <= at {
        assert!(
            Instant::now() < give_up,
            "the clock read no later than {at} for five seconds"
        );
        std::thread::yield_now();
    }
}

/// Has `store` carry `session` as `machine` says it, then let it go.
fn carried_then_let_go(store: &impl Store, session: &str, machine: &str) {
    store
        .put_presence(session, machine, &presence(session))
        .expect("its link keeps it");
    store
        .remove_presence(session, machine)
        .expect("its link lets it go");
}

/// What any store answers of the times it let sessions go: each is
/// the time of its own let-go, and stands through every other.
fn each_let_go_is_answered_with_its_own_time(store: &impl Store) {
    store
        .put_presence("s-tern", "tern", &presence("s-tern"))
        .expect("its link keeps it");
    assert_eq!(
        let_go(store),
        [],
        "none is let go while its link carries it"
    );
    let before = now();
    store
        .remove_presence("s-tern", "tern")
        .expect("its link lets it go");
    let after = now();
    let first = when(store, "s-tern", "tern");
    assert!(
        matches!(first[..], [at] if (before..=after).contains(&at)),
        "a session let go is answered once, with the time it was let go, from {before} to \
         {after}: {first:?}"
    );
    past(after);
    carried_then_let_go(store, "s-wren", "wren");
    carried_then_let_go(store, "s-tern-too", "tern");
    assert_eq!(
        when(store, "s-tern", "tern"),
        first,
        "its time stands through another machine's session let go, and another of its own \
         machine's"
    );
    let since = [
        when(store, "s-wren", "wren"),
        when(store, "s-tern-too", "tern"),
    ];
    assert!(
        (since.iter()).all(|times| matches!(times[..], [at] if at > after && at <= now())),
        "and each let go since is answered with its own time, later than {after}: {since:?}"
    );
}

/// What any store answers of a session one machine let go twice:
/// once, with the time of the later.
fn a_session_let_go_again_is_answered_with_the_later_time(store: &impl Store) {
    carried_then_let_go(store, "s-tern", "tern");
    let between = now();
    past(between);
    carried_then_let_go(store, "s-tern", "tern");
    let again = when(store, "s-tern", "tern");
    assert!(
        matches!(again[..], [at] if at > between && at <= now()),
        "a session its machine let go twice is answered once, with when it was let go last, \
         later than {between}: {again:?}"
    );
}

/// What any store answers of a session let go: the machine that ran
/// it, the id its pi names it by, which a link's presence says as
/// the store's own, and each word that machine said of it, living no
/// more.
fn a_let_go_says_its_machine_its_pi_and_its_presence(store: &impl Store) {
    let said = json!({"session": "s-tern", "addresses": ["TERN01"], "spent": 0.1});
    store
        .put_presence("s-tern", "tern", &said)
        .expect("its link keeps it");
    store
        .remove_presence("s-tern", "tern")
        .expect("its link lets it go");
    let gone = store.gone_when();
    let [one] = &gone[..] else {
        panic!("the one let go is answered once: {gone:?}");
    };
    assert_eq!(
        (one.session.as_str(), one.machine.as_str(), one.pi_id()),
        ("s-tern", "tern", "s-tern"),
        "by its id, the machine that ran it and the id its pi names it by"
    );
    let read = one.presence();
    for word in ["session", "addresses", "spent"] {
        assert_eq!(
            read.body[word], said[word],
            "its presence reads as its machine said it, under {word}"
        );
    }
    assert_eq!(
        (read.session.as_str(), read.elsewhere.as_deref(), read.lives),
        ("s-tern", Some("tern"), false),
        "as that session's, on that machine, living no more"
    );
}

#[test]
fn the_fake_says_a_let_gos_machine_its_pi_and_its_presence() {
    a_let_go_says_its_machine_its_pi_and_its_presence(&memory::Memory::default());
}

#[test]
fn the_folders_say_a_let_gos_machine_its_pi_and_its_presence() {
    let (_dir, store, _claims) = folders();
    a_let_go_says_its_machine_its_pi_and_its_presence(&store);
}

#[test]
fn the_fake_answers_each_let_go_with_its_own_time() {
    each_let_go_is_answered_with_its_own_time(&memory::Memory::default());
}

#[test]
fn the_folders_answer_each_let_go_with_its_own_time() {
    let (_dir, store, _claims) = folders();
    each_let_go_is_answered_with_its_own_time(&store);
}

#[test]
fn the_fake_answers_a_session_let_go_again_with_the_later_time() {
    a_session_let_go_again_is_answered_with_the_later_time(&memory::Memory::default());
}

#[test]
fn the_folders_answer_a_session_let_go_again_with_the_later_time() {
    let (_dir, store, _claims) = folders();
    a_session_let_go_again_is_answered_with_the_later_time(&store);
}

// The folders keep the time in the file of the machine's gone, and
// answer that one: a node started again reads what the one before it
// kept, and reads no clock for it.
#[test]
fn the_folders_answer_the_time_their_file_keeps() {
    let (_dir, store, claims) = folders();
    let kept_at = now() - 60_000;
    let kept = json!({"s-tern": {"at": kept_at, "presence": presence("s-tern")}});
    fs::write(claims.join("tern.gone"), kept.to_string()).expect("a file of the gone is laid");
    assert_eq!(
        when(&store, "s-tern", "tern"),
        [kept_at],
        "a session the file keeps as let go a minute ago is answered with that time"
    );
}

// A file of the gone whose entry says no time is one no build of the
// folders wrote. It is read as it was before a time was answered:
// the whole file says nothing, another machine's stands, and the
// machine's next let-go writes its file anew.
#[test]
fn a_file_of_the_gone_that_says_no_time_is_read_as_none_gone() {
    let (_dir, store, claims) = folders();
    carried_then_let_go(&store, "s-wren", "wren");
    let untimed = json!({"s-tern": {"presence": presence("s-tern")}});
    fs::write(claims.join("tern.gone"), untimed.to_string()).expect("a file with no time is laid");
    let gone = |store: &crate::store::folders::Folders| -> Vec<String> {
        (store.gone().into_iter()).map(|one| one.session).collect()
    };
    assert_eq!(
        gone(&store),
        ["s-wren"],
        "an entry that says no time is none gone, and another machine's file stands"
    );
    carried_then_let_go(&store, "s-tern-too", "tern");
    let mut after = gone(&store);
    after.sort();
    assert_eq!(
        after,
        ["s-tern-too", "s-wren"],
        "the machine's next let-go writes its file anew, the untimed entry gone with the old one"
    );
}
