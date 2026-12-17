//! Where other accounts may write in the presence folder it is
//! closed, and a presence is read from the copy this account keeps
//! of it. A reading is made anew there too by looking at the files
//! that moved, each named by a write of the store's own, by its
//! watch of the folder or by its watch of the copies; the folder
//! and its copies are listed whole only as an open folder is, and
//! at each reading while no watch hears the copies.
//!
//! The measure these hold: an idle node on a machine of several
//! accounts listed its copies 35 to 70 times a second and looked
//! at each one's stamp, 4,570 times a second. Each case is red
//! where a closed folder is listed at every reading made anew, and
//! says beside it the fault of its own that turns it red. They are
//! a Linux's alone: a Mac tells of changes made before its watch
//! began, and the copies' folder is made as the watch is, so no
//! count of listings holds there.

use std::fs;
use std::path::PathBuf;

use notify::event::{Flag, MetadataKind, ModifyKind};
use notify::{Event, EventKind};
use serde_json::json;

use super::super::super::{Folders, moves};
use super::super::{lay, shared, write_over};
use super::{holds, put, sessions, title, until};
use crate::store::{Changes, Store};

/// A store whose presence folder its group may write in, with its
/// changes watched, what keeps them coming, the folder and the one
/// of the account's own that keeps its copies.
fn watched_shared() -> (tempfile::TempDir, Folders, Changes, PathBuf, PathBuf) {
    let (dir, store, presence, own) = shared();
    let changes = store.changes().expect("the store tells its changes");
    (dir, store, changes, presence, own)
}

// Its own fault: a closed folder taken as one no watch hears, so
// each write of the store's own lists the folder and its copies.
#[tokio::test]
async fn a_presence_this_store_writes_in_a_closed_folder_is_read_by_its_name() {
    let (_dir, store, _changes, _presence, own) = watched_shared();
    for session in ["s-one", "s-two", "s-three"] {
        put(&store, session, "first");
    }
    assert_eq!(
        sessions(&store),
        ["s-one", "s-three", "s-two"],
        "the first reading lists the folder"
    );
    assert!(own.join("s-two.json").exists(), "each read from its copy");
    let listed = store.presence_listings();
    for round in ["second", "third", "fourth"] {
        put(&store, "s-two", round);
        assert_eq!(
            title(&store, "s-two").as_deref(),
            Some(round),
            "a write of the store's own is read by the next reading"
        );
    }
    store.remove_presence("s-three", "tern").expect("let go");
    assert_eq!(
        sessions(&store),
        ["s-one", "s-two"],
        "one the store let go is read as gone"
    );
    assert_eq!(
        store.presence_listings() - listed,
        0,
        "three writes and a let-go of the store's own, each read by its name"
    );
}

// Its own fault: a copy another store of the account writes, as the
// end of a link another machine dialled does, that this store's
// watch names and no look looks at; or one opened more than once.
#[tokio::test]
async fn a_copy_another_store_of_the_account_writes_is_read_by_its_name() {
    let (dir, store, _changes, _presence, own) = watched_shared();
    let (mesh, claims) = (dir.path().join("mesh"), dir.path().join("claims"));
    let apart = Folders::open(&mesh, &claims).expect("the end's own store opens");
    put(&store, "s-own", "first");
    assert_eq!(sessions(&store), ["s-own"], "the first reading");
    let (listed, parsed) = (store.presence_listings(), store.facts_parsed());
    put(&apart, "s-far", "first");
    until("the copy another store wrote is read", || {
        holds(&store, "s-far")
    });
    assert!(own.join("s-far.json").exists(), "read from its copy");
    assert_eq!(
        store.facts_parsed() - parsed,
        1,
        "only the file named is opened, and once"
    );
    apart.remove_presence("s-far", "tern").expect("let go");
    until("the copy another store let go reads as gone", || {
        !holds(&store, "s-far")
    });
    assert_eq!(sessions(&store), ["s-own"], "and what stood is kept");
    assert_eq!(
        store.presence_listings() - listed,
        0,
        "a write and a let-go of another store's, each read by its name"
    );
}

// Its own fault: a copy that moves with nothing moving in the
// shared folder, heard by no watch, so it is read a minute late or
// never; or a file laid over a name whose copy stands, read in the
// copy's place once its event names it.
#[tokio::test]
async fn a_copy_moved_alone_is_read_by_its_name_and_a_file_laid_over_it_never_is() {
    let (_dir, store, _changes, presence, own) = watched_shared();
    put(&store, "s-own", "first");
    put(&store, "s-far", "first");
    assert_eq!(sessions(&store), ["s-far", "s-own"], "the first reading");
    let listed = store.presence_listings();
    let says = |title: &str| json!({"session": "s-far", "machine": "tern", "title": title});
    lay(&presence, "s-far", &says("laid"), true);
    // A watch tells in the order things were written, so once a file
    // laid after it is read, the one laid over the copy was told of.
    let after = json!({"session": "s-after", "machine": "tern"});
    lay(&presence, "s-after", &after, false);
    until("the file laid after it is read", || {
        holds(&store, "s-after")
    });
    assert_eq!(
        title(&store, "s-far").as_deref(),
        Some("first"),
        "the copy is read still, whatever is laid over its name"
    );
    write_over(&own, "s-far", &says("second"));
    until("the copy moved alone is read", || {
        title(&store, "s-far").as_deref() == Some("second")
    });
    assert_eq!(
        store.presence_listings() - listed,
        0,
        "a file laid over a copy and the copy moved alone list nothing"
    );
}

// Its own fault: a copy taken away with nothing moving in the
// shared folder, as a session's end is where another account's file
// has its name, heard by no watch: its session is read as living
// for a minute more, or until something else moves.
#[tokio::test]
async fn a_copy_taken_away_alone_is_let_go_by_its_name() {
    let (_dir, store, _changes, presence, own) = watched_shared();
    put(&store, "s-own", "first");
    put(&store, "s-far", "first");
    assert_eq!(sessions(&store), ["s-far", "s-own"], "the first reading");
    // Its session's own account lays its file over the name, so the
    // file there is no longer this account's to take away.
    let anothers = json!({"session": "s-far", "machine": "tern"});
    lay(&presence, "s-far", &anothers, true);
    let listed = store.presence_listings();
    fs::remove_file(own.join("s-far.json")).expect("the copy taken away");
    until("the copy taken away reads as gone", || {
        !holds(&store, "s-far")
    });
    assert_eq!(sessions(&store), ["s-own"], "and what stood is kept");
    assert_eq!(
        store.presence_listings() - listed,
        0,
        "a copy taken away alone is let go by its name"
    );
}

// Its own fault: a watch of the copies that failed, overflowed,
// told of their folder itself or named nothing at all, read as
// having named every copy that moved.
#[tokio::test]
async fn a_watch_that_may_have_missed_a_copy_has_the_folder_listed_whole() {
    let (_dir, store, _changes, _presence, own) = watched_shared();
    put(&store, "s-own", "first");
    assert_eq!(sessions(&store), ["s-own"], "the first reading");
    let listed = store.presence_listings();
    let permissions = EventKind::Modify(ModifyKind::Metadata(MetadataKind::Permissions));
    let missed = [
        ("failed", Err(notify::Error::generic("the watch failed"))),
        (
            "overflowed",
            Ok(Event::new(EventKind::Other).set_flag(Flag::Rescan)),
        ),
        (
            "told of the copies' folder itself",
            Ok(Event::new(permissions).add_path(own.clone())),
        ),
        ("named nothing", Ok(Event::new(EventKind::Any))),
    ];
    let mut whole = 0;
    for (how, event) in missed {
        put(&store, "s-own", how);
        assert_eq!(
            title(&store, "s-own").as_deref(),
            Some(how),
            "a write read by its name"
        );
        assert_eq!(
            store.presence_listings() - listed,
            whole,
            "a write of the store's own lists nothing, before the watch {how}"
        );
        moves(&store.reading, &own, &event);
        whole += 1;
        assert_eq!(sessions(&store), ["s-own"], "read again");
        assert_eq!(
            store.presence_listings() - listed,
            whole,
            "the folder is listed whole once the watch {how}"
        );
    }
}

// Its own fault: copies taken as heard once their watch has ended,
// so a copy that moves then is read a minute late; or taken as
// unheard still once a watch hears them again.
#[tokio::test]
async fn the_copies_are_listed_at_each_reading_from_their_watchs_end_until_one_stands_again() {
    let (_dir, store, changes, _presence, _own) = watched_shared();
    put(&store, "s-own", "first");
    assert_eq!(sessions(&store), ["s-own"], "the first reading");
    drop(changes);
    let listed = store.presence_listings();
    for round in ["second", "third"] {
        put(&store, "s-own", round);
        assert_eq!(title(&store, "s-own").as_deref(), Some(round), "read");
    }
    assert_eq!(
        store.presence_listings() - listed,
        2,
        "each reading lists the folder while no watch hears its copies"
    );
    let _changes = store.changes().expect("the store tells its changes");
    put(&store, "s-own", "fourth");
    assert_eq!(
        title(&store, "s-own").as_deref(),
        Some("fourth"),
        "the first reading under the new watch"
    );
    let listed = store.presence_listings();
    for round in ["fifth", "sixth"] {
        put(&store, "s-own", round);
        assert_eq!(title(&store, "s-own").as_deref(), Some(round), "read");
    }
    assert_eq!(
        store.presence_listings() - listed,
        0,
        "each is read by its name once a watch hears the copies again"
    );
}
