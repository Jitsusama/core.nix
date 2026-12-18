//! How an armed node has a machine it started dialled at once, in
//! cases: that a start of a machine outside its book keeps the way
//! to it as a line of a file in the folder its looks are kept in,
//! and that a look takes out the line of a machine the node kept or
//! read as stopped since, one root's file names no longer and one
//! its book holds.

use std::fs;
use std::path::Path;

use jiff::Timestamp;

use super::acts::{line, may, osprey, outside, skiff_beside_osprey, skiff_that_made_osprey};
use super::empties::looks;
use super::starts::stopped_since;
use crate::balance::Act;
use crate::node::Shared;
use crate::node::stops_starts::acts::Acting;
use crate::node::stops_starts::starts::{By, Started, Starting, keep_stopped};
use crate::store::Store as _;
use crate::store::memory::Memory;

/// The file of the folder a node's looks are kept in that says the
/// ways to the machines it started.
const STARTED: &str = "started";

/// What the file in `folder` says, nothing where there is none.
fn said(folder: &Path) -> String {
    fs::read_to_string(folder.join(STARTED)).unwrap_or_default()
}

/// One asking to start osprey, made whole for `skiff` as a look
/// begins it, by what root's file says of it, its line kept in
/// `folder`.
async fn starts_osprey(skiff: &Shared<Memory>, folder: &Path) {
    let asked = ("osprey".to_owned(), Some(outside()), By::Look);
    let held = (Acting::default(), Started::default());
    (skiff.clone())
        .asks_start(asked, held, folder.to_owned())
        .await;
}

/// One look of `skiff`, armed for `names`, that would start
/// nothing, its lines kept in `folder`.
async fn looks_once(skiff: &Shared<Memory>, names: &[&str], folder: &Path) {
    let held = (&Acting::default(), &mut Starting::default());
    let look = line(false, Act::Stop, None);
    skiff.starts_by(&look, &may(names), held, folder).await;
}

// A machine outside the book that the node's provider started is
// kept as a way to dial, in a file of the folder its looks are kept
// in: a note of the machine and when, and under it the way as a
// line of a links file says one, the node's provider and the place
// root's file says. So the node's own discovery, which follows that
// file, dials the machine as its start ends, where it waited on
// whoever writes the node's links file. One its provider didn't
// start is kept as none, nor is a make of the book, which the node
// dials by its book.
#[tokio::test]
async fn a_machine_the_node_starts_outside_its_book_is_kept_as_a_way_to_dial() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 600), "exit 0");
    let folder = looks(dir.path());
    let before = Timestamp::now().as_second();
    starts_osprey(&skiff, &folder).await;
    let kept = said(&folder);
    let lines: Vec<&str> = kept.lines().collect();
    let [note, way] = lines.as_slice() else {
        panic!("a note and a way are kept of the machine started: {kept:?}");
    };
    let at = note
        .strip_prefix("# osprey ")
        .and_then(|at| at.parse::<i64>().ok());
    assert!(
        at.is_some_and(|at| at >= before),
        "the note says the machine and the second its start ended: {note:?}"
    );
    assert_eq!(
        *way,
        format!("{}:osprey-vm", skiff.providers[0]),
        "the way is the node's provider and the place root's file says"
    );

    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 600), "exit 1");
    let folder = looks(dir.path());
    starts_osprey(&skiff, &folder).await;
    assert_eq!(said(&folder), "", "one its provider didn't start");

    let dir = tempfile::tempdir().expect("a temporary folder");
    let now = Timestamp::now();
    let stopped = stopped_since("osprey", (now, 3_000), "osprey-place is TERMINATED");
    let skiff = skiff_that_made_osprey(dir.path(), &stopped, "exit 0");
    let folder = looks(dir.path());
    starts_osprey(&skiff, &folder).await;
    assert_eq!(said(&folder), "", "a make of the book");
}

// A way is kept until the node keeps or reads its machine as
// stopped: a look takes out the line of a machine among those the
// node stopped, of one whose record reads stopped on a word its way
// in said since the line was laid, of one root's file names no
// longer and of one the book holds, and leaves the rest. A record
// that reads stopped on a word from before the line was laid is the
// one left from before the start, and takes nothing out.
#[tokio::test]
async fn a_way_is_kept_until_its_machine_is_kept_or_read_as_stopped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let now = Timestamp::now();
    let terminated = "its place is TERMINATED";
    let skiff = skiff_beside_osprey(
        dir.path(),
        &stopped_since("osprey", (now, 60), terminated),
        "exit 0",
    );
    let up = |name: &str| {
        let mut one = osprey(Some(0), 0, 0);
        name.clone_into(&mut one.name);
        one
    };
    let tern = stopped_since("tern", (now, 3_000), terminated);
    for one in [up("kestrel"), up("heron"), tern] {
        skiff.store.put_machine(&one).expect("it is kept");
        skiff.store.mark_worker(&one.name, true);
    }
    let folder = looks(dir.path());
    keep_stopped(&folder, "heron").expect("heron is kept as stopped");
    let later = now.as_second() + 3_600;
    let kept = format!(
        "# osprey 100\np:osprey-vm\n# kestrel 100\np:kestrel-vm\n# heron 100\np:heron-vm\n\
         # gull 100\np:gull-vm\n# tern {later}\np:tern-vm\n"
    );
    fs::write(folder.join(STARTED), kept).expect("the file is laid");
    looks_once(&skiff, &["osprey", "kestrel", "heron", "tern"], &folder).await;
    assert_eq!(
        said(&folder),
        format!("# kestrel 100\np:kestrel-vm\n# tern {later}\np:tern-vm\n"),
        "osprey reads stopped since, heron is kept as stopped and gull is armed for no \
         longer; kestrel runs, and tern's record is from before its start"
    );

    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_made_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let folder = looks(dir.path());
    fs::write(folder.join(STARTED), "# osprey 100\np:osprey-vm\n").expect("the file is laid");
    looks_once(&skiff, &["osprey"], &folder).await;
    assert_eq!(said(&folder), "", "a machine the book holds");
}
