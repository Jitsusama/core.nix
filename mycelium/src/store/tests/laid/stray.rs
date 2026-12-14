//! What one sweep and the looks after it do with a stray presence: a
//! file laid by hand, named for its session and bearing no mark of
//! its own, that names a machine no record is kept of and no link
//! claims. The sweep is the one a node's start runs. No case here
//! lays a file that names this machine itself.
//!
//! Where the store reads the file, a look at the latest time there
//! is lets go of nothing while it is unmarked, the sweep marks it
//! out of reach, a look a day from that mark lets go of nothing, and
//! a look a millisecond past that takes it away. It is read in a folder of the account's
//! alone; and in a shared folder opened at its strictest where it
//! is laid since as the account's own that no other may write in
//! place.
//!
//! Where the store reads it as none, the sweep marks nothing and a
//! look at the latest time lets go of nothing; asked by the session's name to mark it
//! out of reach and to let go of it, the store answers with no
//! error; and after all four the file is as it was laid, its mode
//! too. It is read as none in that shared folder, opened at its
//! strictest, where it is laid since as another account's, or as
//! the account's own that its group may write in place. A test
//! runs as one account, so another account's file is one of a mode
//! `lay` gives it, as throughout these tests. What else of the
//! store writes over such a file is no case here.

use super::*;
use crate::store::{UNRECORDED_KEPT, let_go_unrecorded, memory, out_of_reach_of_unclaimed};

/// What a stray presence says: a session of skiff, a machine no
/// record is kept of.
fn stray() -> Value {
    json!({"session": "stray", "machine": "skiff", "addresses": ["LONE01"],
           "groups": [], "state": "listening"})
}

/// What becomes of the one presence `store` holds, which names
/// skiff: it reads as a session that lives and is in reach, and a
/// look at the latest time lets go of nothing while it is unmarked;
/// the sweep marks it out of reach; a look a day from that mark
/// lets go of nothing, and a look a millisecond past that lets go
/// of it.
fn the_one_presence_is_marked_by_the_sweep_and_let_go_past_a_day(store: &impl Store) {
    let held = store.presences();
    assert_eq!(held.len(), 1, "the one presence reads: {held:?}");
    assert_eq!(held[0].elsewhere.as_deref(), Some("skiff"));
    assert!(held[0].lives, "it reads as living, as any carried here");
    assert_eq!(held[0].unreachable_since, None, "and as in reach so far");
    assert!(
        let_go_unrecorded(store, i64::MAX).is_empty(),
        "unmarked, a look at the latest time lets go of nothing"
    );

    let before = now();
    out_of_reach_of_unclaimed(store, before).expect("swept as a node's start sweeps");
    let since = (store.presences().first())
        .and_then(|presence| presence.unreachable_since)
        .expect("the sweep marks it out of reach");
    assert!(
        (before..=now()).contains(&since),
        "from the sweep, no link having reached its machine: {since}"
    );
    assert!(
        let_go_unrecorded(store, since + UNRECORDED_KEPT).is_empty(),
        "a look a day from the mark lets go of nothing"
    );
    assert_eq!(store.presences().len(), 1);

    assert_eq!(
        let_go_unrecorded(store, since + UNRECORDED_KEPT + 1),
        ["skiff"],
        "a look a millisecond past the day lets go of it"
    );
    assert!(store.presences().is_empty(), "and the presence is gone");
}

/// In a mesh that is the account's alone, a file laid by hand is
/// marked by the sweep and taken away by a look past a day.
#[test]
fn a_stray_presence_in_a_folder_of_the_accounts_alone_is_let_go_past_a_day_from_the_sweep() {
    let (_dir, mesh, claims) = unopened();
    for own in ["presence", "messages"] {
        fs::set_permissions(mesh.join(own), fs::Permissions::from_mode(0o755)).expect("its own");
    }
    let store = Folders::open(&mesh, &claims).expect("the folders open");
    let file = mesh.join("presence/stray.json");
    fs::write(&file, stray().to_string()).expect("laid by hand");

    the_one_presence_is_marked_by_the_sweep_and_let_go_past_a_day(&store);
    assert!(!file.exists(), "the file itself is taken away");
}

/// The fake does the same with a presence put under a name it keeps
/// no record of. It lays no file: a presence is put with its machine
/// said apart, so the word is struck from what is put.
#[test]
fn the_fake_lets_go_of_a_presence_put_under_no_record_as_the_folders_do() {
    let store = memory::Memory::default();
    let mut said = stray();
    said.as_object_mut().expect("an object").remove("machine");
    store.put_presence("stray", "skiff", &said).expect("kept");

    the_one_presence_is_marked_by_the_sweep_and_let_go_past_a_day(&store);
}

/// In a worker machine's shared presence folder, opened at its
/// strictest, the file laid since as the account's own that no
/// other may write in place is read, and goes the same way: the
/// control of the two the store reads as none.
#[test]
fn a_stray_presence_the_account_alone_may_write_in_a_shared_folder_is_let_go_the_same() {
    let (_dir, store, messages, _own) = worker_store();
    let presence = messages.parent().expect("the mesh").join("presence");
    lay(&presence, "stray", &stray(), false);

    the_one_presence_is_marked_by_the_sweep_and_let_go_past_a_day(&store);
    assert!(
        !presence.join("stray.json").exists(),
        "the file itself is taken away"
    );
}

/// In that folder the file laid as another account's, and the one
/// laid as the account's own that its group may write in place, are
/// each read as none: the sweep marks nothing and a look at the
/// latest time lets go of nothing; the store, asked by the session's name
/// to mark it out of reach and to let go of it, answers with no
/// error; and after all four the file is as it was laid, its mode
/// too.
#[test]
fn a_stray_presence_a_shared_folder_reads_as_none_is_left_as_it_was_laid() {
    for (anothers, mode) in [(true, 0o645), (false, 0o664)] {
        let (_dir, store, messages, _own) = worker_store();
        let presence = messages.parent().expect("the mesh").join("presence");
        if anothers {
            lay(&presence, "stray", &stray(), true);
        } else {
            lay_as(&presence, "stray.json", &stray(), mode);
        }
        let file = presence.join("stray.json");
        assert_eq!(mode_of(&file), mode, "laid at the mode {mode:o}");

        let none = store.presences();
        assert!(none.is_empty(), "at {mode:o} it is no presence: {none:?}");
        out_of_reach_of_unclaimed(&store, now()).expect("swept as a node's start sweeps");
        let marked = store.presences();
        assert!(marked.is_empty(), "at {mode:o} the sweep marks nothing");
        assert!(
            let_go_unrecorded(&store, i64::MAX).is_empty(),
            "at {mode:o} a look at the latest time lets go of nothing"
        );
        (store.mark_unreachable("stray", "skiff", now(), Some(now()), i64::MAX))
            .expect("asked by name to mark it, the store answers with no error");
        (store.remove_presence("stray", "skiff"))
            .expect("asked by name to let go of it, the store answers with no error");
        assert_eq!(
            fs::read(&file).ok(),
            Some(stray().to_string().into_bytes()),
            "at {mode:o} it says what it was laid saying"
        );
        assert_eq!(mode_of(&file), mode, "and its mode is as it was laid");
    }
}
