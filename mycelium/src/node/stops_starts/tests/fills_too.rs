//! The machines an armed node fills beside those it may stop, in
//! cases: what root's file must read to be taken and the bounds it
//! is held to, that a machine it names is filled as its link is let
//! in and added to nothing but the fillings, that it is read at
//! each look of a node that acts and by no other, and what a file
//! not taken costs.

use std::fs;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde_json::json;
use tokio::time::Instant;

use super::acts::{may, osprey, skiff_beside_osprey, skiff_that_made_osprey};
use super::armed::{folder, lay, me, mode};
use super::empties::{looks, only_kept_line};
use super::fills::{filled_with, fills, osprey_times, program};
use crate::node::Shared;
use crate::node::stops_starts::empties::Hands;
use crate::node::stops_starts::fills::{FILLED_AGAIN_AFTER, Filling};
use crate::node::stops_starts::fills_too::{FILLS_TOO_AT, Too, too_as};
use crate::store::Store as _;
use crate::store::memory::Memory;

/// The file under `dir` that would name more machines to fill, in a
/// folder held as root's would be, not yet laid.
fn too_at(dir: &Path) -> PathBuf {
    folder(dir).with_file_name("fills-too")
}

/// The machines `names` as the file says them.
fn names(names: &[&str]) -> Too {
    Too::On(names.iter().map(|&one| one.to_owned()).collect())
}

/// One look of `skiff`, armed to stop the machines `armed` and the
/// one to act, with the file at `file`: the machines it names to
/// fill are laid in `hands`.
async fn looks_at(skiff: &Shared<Memory>, armed: &[&str], file: &Path, hands: &Hands) {
    let acts = (skiff.names_by(Some(&may(armed)), (file, me()), &hands.filling)).await;
    assert!(acts, "a node that is the one to act names machines to fill");
}

/// Marks in `skiff`'s store that the link of each of `machines` was
/// let in at `at`, by what proved its name.
fn let_in(skiff: &Shared<Memory>, machines: &[&str], at: i64) {
    for machine in machines {
        (skiff.store.mark_admitted(machine, at)).expect("a link let in");
    }
}

// The file says its word on its first line and then a machine's name
// alone a line, each named once however often it is said: the word
// alone names none, and so does no file.
#[test]
fn the_file_names_machines_to_fill_a_name_alone_a_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = too_at(dir.path());
    assert_eq!(too_as(&file, me()), Too::Off, "no file");
    for (said, too) in [
        (
            "fills-too\nosprey\nkestrel\n",
            names(&["kestrel", "osprey"]),
        ),
        ("fills-too\nkestrel\nosprey", names(&["kestrel", "osprey"])),
        ("fills-too\nosprey\nosprey\n", names(&["osprey"])),
        ("fills-too\n", names(&[])),
        ("fills-too", names(&[])),
    ] {
        lay(&file, said);
        assert_eq!(too_as(&file, me()), too, "the file {said:?}");
    }
}

// Nothing half written or mistyped names a machine: no word or
// another file's, a line that says more than a name, as a line of
// the arming file may, a blank line and a name that could be no
// machine's are each a file not taken; and so is one that isn't
// root's alone.
#[test]
fn a_file_that_reads_otherwise_or_is_not_roots_alone_is_not_taken() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = too_at(dir.path());
    let long = format!("fills-too\n{}\n", "o".repeat(65));
    for said in [
        "",
        "\n",
        "osprey\n",
        "fills\nosprey\n",
        "armed\nosprey\n",
        "FILLS-TOO\nosprey\n",
        "fills-too \nosprey\n",
        "fills-too\nosprey zone-a/osprey-vm TERN01\n",
        "fills-too\nosprey \n",
        "fills-too\n\nosprey\n",
        "fills-too\nosprey\n\n",
        "fills-too\nos/prey\n",
        long.as_str(),
    ] {
        lay(&file, said);
        assert!(
            matches!(too_as(&file, me()), Too::Untaken(_)),
            "the file {said:?} is {:?}",
            too_as(&file, me())
        );
    }
    lay(&file, "fills-too\nosprey\n");
    assert_eq!(too_as(&file, me()), names(&["osprey"]), "root's alone");
    assert!(
        matches!(too_as(&file, me() + 1), Too::Untaken(_)),
        "a file another user owns names none"
    );
    mode(&file, 0o664);
    assert!(
        matches!(too_as(&file, me()), Too::Untaken(_)),
        "nor does one its group may write"
    );
}

// It is held to the arming file's bounds: 512 machines at the most,
// and 65536 bytes whatever it names.
#[test]
fn the_file_is_held_to_the_arming_files_bounds() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = too_at(dir.path());
    let naming = |machines: usize| -> String {
        let lines: Vec<String> = (0..machines).map(|one| format!("osprey-{one}\n")).collect();
        lines.concat()
    };
    lay(&file, &format!("fills-too\n{}", naming(512)));
    let Too::On(named) = too_as(&file, me()) else {
        panic!("a file of 512 machines is taken");
    };
    assert_eq!(named.len(), 512, "each of its machines is named");
    lay(&file, &format!("fills-too\n{}", naming(513)));
    let Too::Untaken(why) = too_as(&file, me()) else {
        panic!("a file of 513 machines isn't taken");
    };
    assert!(why.contains("more than 512 machines"), "{why}");
    lay(&file, &format!("fills-too\n{}", "osprey\n".repeat(9_000)));
    assert_eq!(
        too_as(&file, me()),
        names(&["osprey"]),
        "63010 bytes that name one machine"
    );
    lay(&file, &format!("fills-too\n{}", "osprey\n".repeat(10_000)));
    let Too::Untaken(why) = too_as(&file, me()) else {
        panic!("a file of 70010 bytes isn't taken");
    };
    assert!(why.contains("more than 65536 bytes"), "{why}");
}

// A machine the file names is filled as a machine the node may stop
// is: at a let-in of its link that proved its name, by the program
// root's file of the filling names, run with the machine's name
// alone, its end a line of the day's file.
#[tokio::test]
async fn a_machine_the_file_names_is_filled_as_its_link_is_let_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let (kept, file, hands) = (looks(dir.path()), too_at(dir.path()), Hands::default());
    lay(&file, "fills-too\nosprey\n");
    looks_at(&skiff, &[], &file, &hands).await;
    let_in(&skiff, &["osprey"], Timestamp::now().as_millisecond());
    let with = Filling::On(program(dir.path(), "exit 0"));
    assert!(
        fills(&skiff, &hands, with, (&kept, Instant::now())).await,
        "the let-in of a machine the file names is due a filling"
    );
    assert_eq!(
        filled_with(dir.path()),
        osprey_times(1),
        "the program is run once, with the machine's name alone"
    );
    let line = only_kept_line(&kept);
    assert_eq!(line["fill"], json!("osprey"), "its line names the machine");
    assert_eq!(line["ended"], json!("filled"), "and how its filling ended");
}

// The file's names are added to the machines a look names to fill,
// beside those the arming file names and the makes of the node's
// book, each once and the node's own machine never.
#[tokio::test]
async fn its_names_are_added_to_the_machines_filled_and_the_nodes_own_never() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_made_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let too = ["kestrel", "osprey", "skiff", "tern"].map(str::to_owned);
    assert_eq!(
        skiff.to_fill(&may(&["tern"]), &too).await,
        ["kestrel", "osprey", "tern"],
        "kestrel, which the file alone names, beside a make of the book and a machine \
         the node may stop, and not skiff's own"
    );
}

// Only the node whose look is armed and the one to act fills a
// machine the file names: one that stands back reads no file and
// names no machine, whatever the file says.
#[tokio::test]
async fn a_node_that_is_not_the_one_to_act_fills_none_the_file_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let (kept, file, hands) = (looks(dir.path()), too_at(dir.path()), Hands::default());
    lay(&file, "fills-too\nosprey\n");
    let stood_back = (skiff.names_by(None, (&file, me()), &hands.filling)).await;
    assert!(!stood_back, "a node that isn't the one to act names none");
    let at = Timestamp::now().as_millisecond();
    let_in(&skiff, &["osprey"], at);
    let with = || Filling::On(program(dir.path(), "exit 0"));
    assert!(
        !fills(&skiff, &hands, with(), (&kept, Instant::now())).await,
        "the file stands, and the node stands back"
    );
    assert_eq!(filled_with(dir.path()), None, "no program is run");
    looks_at(&skiff, &[], &file, &hands).await;
    assert!(
        fills(&skiff, &hands, with(), (&kept, Instant::now())).await,
        "its look acts, and the let-in it saw standing back is due"
    );
    assert_eq!(filled_with(dir.path()), osprey_times(1), "run once then");
    (skiff.names_by(None, (&file, me()), &hands.filling)).await;
    let_in(&skiff, &["osprey"], at + 1);
    let later = Instant::now() + FILLED_AGAIN_AFTER;
    assert!(
        !fills(&skiff, &hands, with(), (&kept, later)).await,
        "it stands back again, the file standing still"
    );
}

// The file is read whole at each look and kept by none: a name taken
// out of it is filled no more from the next look, and nor is any
// once the file is taken away.
#[tokio::test]
async fn a_name_taken_out_of_the_file_is_filled_no_more_from_the_next_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let (kept, file, hands) = (looks(dir.path()), too_at(dir.path()), Hands::default());
    let with = || Filling::On(program(dir.path(), "exit 0"));
    let at = Timestamp::now().as_millisecond();
    lay(&file, "fills-too\nosprey\ntern\n");
    looks_at(&skiff, &[], &file, &hands).await;
    let_in(&skiff, &["osprey"], at);
    let_in(&skiff, &["tern"], at + 1);
    fills(&skiff, &hands, with(), (&kept, Instant::now())).await;
    let ran = |machines: &[&str]| -> Option<Vec<String>> {
        Some(machines.iter().map(|&one| one.to_owned()).collect())
    };
    assert_eq!(
        filled_with(dir.path()),
        ran(&["osprey", "tern"]),
        "each machine the file names is filled"
    );
    lay(&file, "fills-too\ntern\n");
    looks_at(&skiff, &[], &file, &hands).await;
    let_in(&skiff, &["osprey", "tern"], at + 2);
    let later = Instant::now() + FILLED_AGAIN_AFTER;
    fills(&skiff, &hands, with(), (&kept, later)).await;
    assert_eq!(
        filled_with(dir.path()),
        ran(&["osprey", "tern", "tern"]),
        "osprey, taken out of the file, is filled no more"
    );
    fs::remove_file(&file).expect("the file is taken away");
    looks_at(&skiff, &[], &file, &hands).await;
    let_in(&skiff, &["osprey", "tern"], at + 3);
    let later = later + FILLED_AGAIN_AFTER;
    assert!(
        !fills(&skiff, &hands, with(), (&kept, later)).await,
        "no file names no machine"
    );
}

// A file not taken names none and costs the machines the node may
// stop nothing of their filling, and the node's log is told why
// once for as long as that reason stands.
#[tokio::test]
async fn a_file_not_taken_names_none_and_is_said_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let (kept, file, hands) = (looks(dir.path()), too_at(dir.path()), Hands::default());
    let why = || Some("a line of it could be no machine's name".to_owned());
    let said = (hands.filling.untaken_too(why())).expect("a file not taken is said");
    assert!(said.contains(FILLS_TOO_AT), "it names the file: {said}");
    assert!(
        said.contains("could be no machine's name"),
        "and why: {said}"
    );
    assert_eq!(hands.filling.untaken_too(why()), None, "once");
    assert_eq!(
        hands.filling.untaken_too(None),
        None,
        "a file taken says nothing"
    );
    lay(&file, "fills-too\nkestrel\nos prey\n");
    looks_at(&skiff, &["osprey"], &file, &hands).await;
    assert_eq!(
        hands.filling.untaken_too(why()),
        None,
        "the look told the log why, so nothing tells it the same again"
    );
    let_in(
        &skiff,
        &["kestrel", "osprey"],
        Timestamp::now().as_millisecond(),
    );
    let with = Filling::On(program(dir.path(), "exit 0"));
    fills(&skiff, &hands, with, (&kept, Instant::now())).await;
    assert_eq!(
        filled_with(dir.path()),
        osprey_times(1),
        "osprey, which the node may stop, is filled all the same, and kestrel, which \
         a file not taken names, by nothing"
    );
}

// A file not taken at one look lets go nothing the node keeps of
// the machines it named before: taken again at the next, none of
// them is filled a second time for a let-in it was filled for.
#[tokio::test]
async fn a_file_not_taken_for_a_look_has_no_machine_filled_twice_for_one_let_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let (kept, file, hands) = (looks(dir.path()), too_at(dir.path()), Hands::default());
    let with = || Filling::On(program(dir.path(), "exit 0"));
    lay(&file, "fills-too\nosprey\n");
    looks_at(&skiff, &[], &file, &hands).await;
    let_in(&skiff, &["osprey"], Timestamp::now().as_millisecond());
    assert!(
        fills(&skiff, &hands, with(), (&kept, Instant::now())).await,
        "its let-in is filled while the file names it"
    );
    mode(&file, 0o664);
    looks_at(&skiff, &[], &file, &hands).await;
    mode(&file, 0o644);
    looks_at(&skiff, &[], &file, &hands).await;
    let later = Instant::now() + FILLED_AGAIN_AFTER;
    assert!(
        !fills(&skiff, &hands, with(), (&kept, later)).await,
        "the let-in it was filled for is due no filling more"
    );
    assert_eq!(filled_with(dir.path()), osprey_times(1), "run once");
}
