//! The old-words list, `mycelium/tests/old-words.txt`, on a head's
//! road (`mod.rs`): read by its own lines where its id moved.
//!
//! The list holds a line a file, a path and how many old words the
//! file may hold, and each head that takes such words out of a file
//! lowers its line. Git's id carries three lines around each change,
//! so a line main lowered beside a head's own moves the id with no
//! conflict, though the landing changed no line of the head's own.
//! Where the list's id moves it is read again with
//! no lines around the change: the same then, each line the head
//! changes stands over the merge as at the head, and it keeps its
//! road. A folder's note is read so only where main took no line
//! out of it; the list is read so wherever its own lines read the
//! same, since lowering a line takes it out and lays it again, and
//! all a line holds of another is to stand after the one above it,
//! which the program below holds on the merge's tree.
//!
//! What the two make together is one program's to say: `sources`
//! holds each line to its file and to its place, so it is still to
//! run on the merge's tree. It judges the list by files the head
//! may never move, so a run of it stands only on a tree made with
//! the main read, whatever an earlier merge's tree said. The lines'
//! sum, which only falls, is the merge gate's to hold at the merge.

use super::{Met, Shared, own_lines};

/// The list, from the repository's root.
pub(super) const LIST: &str = "mycelium/tests/old-words.txt";

/// How the list is named to a head.
pub(super) const NAMED: &str = "the old-words list";

/// The list's program, as it is asked wherever main moved the list:
/// on the tree made with the main read, whatever an earlier one said.
const ASKED: &str = "`cargo test --test sources`, whatever ran on an earlier merge's tree, \
     main having moved the old-words list, which that program holds to the files it counts, \
     the head's or not";

/// What follows [`ASKED`] where the list is the only file of the
/// head's main moved that a test reads.
const ONLY: &str = ", and nothing more, the list being the only file of the head's main \
     moved that a test reads; the landing line says that tree's id, the main it was made \
     with and the program's counts";

/// What follows [`ASKED`] before the runs an earlier merge's tree
/// may spare, which the list's own is none of.
const UNLESS: &str = "; and, unless they ran on a merge's tree made since main last moved \
     one of the others, ";

/// What is said of the list read by its own lines alone.
const ALONE: &str = ", the old-words list's id made with `--unified=0` besides, of its own \
     lines alone, where main changed lines beside them and none of them";

/// Whether `file` is the list.
pub(super) fn is(file: &str) -> bool {
    file == LIST
}

/// Whether the list is among `shared`.
fn among(shared: &[Shared]) -> bool {
    shared.iter().any(|shared| shared.list)
}

/// [`ASKED`] before what the other files ask, where the list is
/// among `shared`.
pub(super) fn first(shared: &[Shared]) -> String {
    if among(shared) {
        format!("{ASKED}; and, by the others, ")
    } else {
        String::new()
    }
}

/// What is still to run where the list is among `shared`, after the
/// machine it runs on is said: [`ASKED`] first and apart, since no
/// earlier tree spares it, then `rest`, what the other files ask,
/// which a tree made since main last moved them does. Nothing where
/// the list is not among them.
pub(super) fn run(shared: &[Shared], rest: &str) -> Option<String> {
    among(shared).then(|| {
        if rest.is_empty() {
            format!(": {ASKED}{ONLY}")
        } else {
            format!(": {ASKED}{UNLESS}{rest}")
        }
    })
}

/// [`ALONE`], where the list among `shared` was read by its own
/// lines alone.
pub(super) fn alone(shared: &[Shared]) -> &'static str {
    if shared.iter().any(|shared| shared.list && shared.alone) {
        ALONE
    } else {
        ""
    }
}

/// Reads `read`, the list main moved too, as one: where its id
/// moved, its id by its own lines alone, or why it keeps the one it
/// has.
pub(super) fn read(met: &Met, read: &mut Shared) {
    read.list = true;
    if read.merged == read.at_head {
        return;
    }
    let own = own_lines(met, &read.file);
    if own.same() {
        read.at_head.clone_from(&own.at_head);
        read.merged = own.merged;
        read.alone = true;
        return;
    }
    let around = if own.at_head.is_none() {
        "git gave no id for its own lines at the head"
    } else {
        "its own lines read apart over that merge too"
    };
    read.around = Some(around.to_owned());
}
