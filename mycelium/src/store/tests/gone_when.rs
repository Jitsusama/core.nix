//! The sessions a store let go, as it answers them: a session another
//! machine ran whose presence was let go here. One body of asserts
//! runs over the folders and over the fake, so the fake can't drift
//! from what the folders do.

use std::fs;

use serde_json::{Value, json};

use super::removed::folders;
use crate::store::{Presence, Store, memory};

/// Each session `store` let go, with when it says it did, in
/// milliseconds since the epoch.
fn let_go(store: &impl Store) -> Vec<(Presence, i64)> {
    // A stand-in until a store says when: no time is answered.
    (store.gone().into_iter()).map(|one| (one, 0)).collect()
}

/// A presence as a session says one.
fn presence(session: &str) -> Value {
    json!({"session": session, "addresses": [], "groups": [], "state": "listening"})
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

/// What any store's plain reading of the gone is: the same sessions
/// as it answers with their times, in the same order, the times left
/// out.
fn the_gone_are_the_let_go_without_their_times(store: &impl Store) {
    for (session, machine) in [("s-wren", "wren"), ("s-tern", "tern"), ("s-gull", "wren")] {
        carried_then_let_go(store, session, machine);
    }
    let presences: Vec<Presence> = (let_go(store).into_iter()).map(|(one, _)| one).collect();
    assert_eq!(presences.len(), 3, "each let go is answered: {presences:?}");
    assert_eq!(
        store.gone(),
        presences,
        "the gone are the sessions let go, in the order they are answered with their times"
    );
}

#[test]
fn the_fakes_gone_are_its_let_go_without_their_times() {
    the_gone_are_the_let_go_without_their_times(&memory::Memory::default());
}

#[test]
fn the_folders_gone_are_their_let_go_without_their_times() {
    let (_dir, store, _claims) = folders();
    the_gone_are_the_let_go_without_their_times(&store);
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
