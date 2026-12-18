//! What a build that knows no file of what moved reads beside a
//! store that writes one: each record as it was last written whole.
//! Such a build is a command older than its node, or a link's end
//! in an image built before it. It proves a link stood by when one
//! was let in and by the link's mark, so both are held to lying
//! whole where it reads them: the time a link was let in at once,
//! and the mark as its link falls.

use std::fs;

use super::{apart, killed, linked, marked_twice, together};
use crate::store::folders::Folders;
use crate::store::{Store, last_linked};

/// A store over a copy of the folders in `dir` with no file of what
/// moved in it, under either name it has gone by: what a build that
/// knows no such file reads there.
fn knowing_no_file(dir: &tempfile::TempDir) -> (tempfile::TempDir, Folders) {
    let left = killed(dir);
    for name in ["moved.together", "moved.since"] {
        let file = left.path().join("claims").join(name);
        if file.exists() {
            fs::remove_file(&file).expect("the file is taken away");
        }
    }
    let store = apart(&left);
    (left, store)
}

// The mark stands where the last link left it until this link's
// catch-up has stood, and what moves it after is said in the file:
// the time the link was let in is what tells such a build that a
// link stood.
#[test]
fn a_link_let_in_reads_as_stood_to_a_build_that_knows_no_file_of_what_moved() {
    let (dir, store, claims) = together();
    let _link = linked(&store, "tern");
    marked_twice(&store, &claims);
    store.mark_admitted("tern", 9_000).expect("let in");
    let tern = crate::placement::tests::machine("tern", "linux", 32, &[]);
    store.put_machine(&tern).expect("measured");
    store.write_together().expect("written out");
    let (_left, older) = knowing_no_file(&dir);
    let named: Vec<String> = (older.machines().into_iter())
        .map(|machine| machine.name)
        .collect();
    assert_eq!(
        (named, older.linked_until("tern")),
        (vec!["tern".to_owned()], Some(1_000)),
        "it reads the machine, and its mark as the record lies"
    );
    assert_eq!(
        last_linked(&older, "tern"),
        Some(9_000),
        "and the link as let in when it was, which no file of what moved says"
    );
}

#[test]
fn a_fallen_links_mark_reads_as_of_its_fall_to_a_build_that_knows_no_file_of_what_moved() {
    let (dir, store, claims) = together();
    let link = linked(&store, "tern");
    marked_twice(&store, &claims);
    store.write_together().expect("written out");
    store.mark_linked("tern", 3_000).expect("marked once more");
    drop(link);
    let (_left, older) = knowing_no_file(&dir);
    assert_eq!(
        last_linked(&older, "tern"),
        Some(3_000),
        "the mark its link last made lies whole once the link has fallen"
    );
}
