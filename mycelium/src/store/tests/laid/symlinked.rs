//! A symbolic link under a session's own name, in a presence
//! folder of the account's alone, that leads to a presence file
//! in that folder which names a machine and that session, under
//! another name: met by a store's reading of every presence, and
//! by a put for the session the file's name is of.
//!
//! Not run here: a mark, a letting go and the node's own leases
//! by the file's name; a link that leads nowhere or out of the
//! folder; a link laid between the store's looks; a closed
//! folder; and a volume that counts no links, where each case
//! fails at its guard.

use std::os::unix::fs::MetadataExt;

use super::misnamed::{alone, carried, sessions_of, tern01};
use super::*;

/// Lays a presence of `stray` carried from skiff as `name` in
/// `presence`, and a symbolic link to it as `stray.json`.
fn linked_from_its_sessions_own_name(presence: &Path, name: &str) {
    lay_as(presence, name, &carried("stray"), 0o644);
    std::os::unix::fs::symlink(name, presence.join("stray.json")).expect("a link laid");

    let through = fs::metadata(presence.join("stray.json")).expect("the link followed");
    let file = fs::symlink_metadata(presence.join(name)).expect("the file looked at");
    assert_eq!(
        (through.dev(), through.ino(), file.nlink()),
        (file.dev(), file.ino(), 1),
        "the link leads to the very file, by its device and inode, which has the one link, \
         or the case holds nothing"
    );
}

/// Whether `stray.json` in `presence` is a symbolic link that
/// leads to `name`, as it was laid.
fn leads_as_laid(presence: &Path, name: &str) -> bool {
    fs::read_link(presence.join("stray.json")).is_ok_and(|to| to == Path::new(name))
}

#[test]
fn a_symlink_under_a_sessions_own_name_leaves_a_misnamed_presence_no_session() {
    let (_dir, store, presence) = alone();
    linked_from_its_sessions_own_name(&presence, "copy.json");

    let read = sessions_of(&store);
    assert!(read.is_empty(), "read under neither name: {read:?}");
    let reading = store.reading();
    assert!(
        reading.whole && !reading.left_out,
        "in a reading whole, with nothing left out"
    );
    assert_eq!(
        lines_saying("a session its name is not of"),
        1,
        "the log says once that the file stands for no session"
    );
    assert!(
        leads_as_laid(&presence, "copy.json"),
        "the link stands as it was laid"
    );

    fs::remove_file(presence.join("stray.json")).expect("the link gone");
    lay_as(&presence, "stray.json", &carried("stray"), 0o644);
    assert_eq!(
        sessions_of(&store),
        ["stray"],
        "a plain file under that name is read, once"
    );
}

#[test]
fn a_put_is_written_over_a_misnamed_presence_a_symlink_leads_to_from_its_sessions_own_name() {
    let (_dir, store, presence) = alone();
    linked_from_its_sessions_own_name(&presence, "tern01.json");

    (store.put_presence("tern01", "tern", &tern01())).expect("tern's word of its session is taken");

    assert!(
        leads_as_laid(&presence, "tern01.json"),
        "the link stands as it was laid"
    );
    let held = store.presences();
    assert_eq!(held.len(), 1, "the one presence: {held:?}");
    assert_eq!(held[0].session, "tern01");
    assert_eq!(
        held[0].elsewhere.as_deref(),
        Some("tern"),
        "written over the file the link led to"
    );
    let reading = store.reading();
    assert!(
        reading.whole && !reading.left_out,
        "in a reading whole, with nothing left out"
    );
}
