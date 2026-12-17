//! How an armed node fills a machine it started, in cases: what
//! root's third file must say of the program, which link of the
//! machine's counts as its coming up, that the program is run with
//! the machine's name alone, and what its end, or no link at all,
//! keeps as a line.

use std::fs;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde_json::json;

use super::acts::{osprey, skiff_beside_osprey};
use super::armed::{folder, lay, me, mode};
use super::empties::{looks, only_kept_line};
use crate::node::stops_starts::fills::{Filling, filling_as, linked_since};
use crate::store::Store as _;
use crate::store::memory::Memory;

/// The file under `dir` that would say how a node fills, in a
/// folder held as root's would be.
fn fills_at(dir: &Path) -> PathBuf {
    folder(dir).with_file_name("fills")
}

/// A program under `dir` that keeps what it was asked in `filled`,
/// a word a line, and ends as `ends` says.
fn program(dir: &Path, ends: &str) -> PathBuf {
    let program = dir.join("fills-a-machine");
    crate::stand_in::program(
        &program,
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$@\" >> '{asked}'\n{ends}\n",
            asked = dir.join("filled").display()
        ),
    );
    program
}

/// What the program under `dir` was asked, a word a line, none where
/// it wasn't run.
fn filled_with(dir: &Path) -> Option<Vec<String>> {
    let asked = fs::read_to_string(dir.join("filled")).ok()?;
    Some(asked.lines().map(str::to_owned).collect())
}

/// How many files `folder` holds.
fn files_in(folder: &Path) -> usize {
    fs::read_dir(folder).expect("the folder reads").count()
}

// Root's third file names the program that fills as its second names
// the one that empties: the word and then a whole path, a line each,
// taken only as root's own. No file, and the node fills nothing.
#[test]
fn roots_file_names_the_program_that_fills_or_is_not_taken() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = fills_at(dir.path());
    assert_eq!(filling_as(&file, me()), Filling::Off, "no file");
    lay(&file, "fills\n/run/fills-a-machine\n");
    let program = PathBuf::from("/run/fills-a-machine");
    assert_eq!(filling_as(&file, me()), Filling::On(program.clone()));
    lay(&file, "fills\n/run/fills-a-machine");
    assert_eq!(
        filling_as(&file, me()),
        Filling::On(program),
        "its last line not ended"
    );
    for said in [
        "",
        "fills\n",
        "fills\n/run/fills-a-machine\nmore\n",
        "empties\n/run/fills-a-machine\n",
        "fills\nfills-a-machine\n",
    ] {
        lay(&file, said);
        assert!(
            matches!(filling_as(&file, me()), Filling::Untaken(_)),
            "the file {said:?} isn't taken"
        );
    }
    lay(&file, "fills\n/run/fills-a-machine\n");
    mode(&file, 0o664);
    assert!(
        matches!(filling_as(&file, me()), Filling::Untaken(_)),
        "a file its group may write isn't taken"
    );
    assert!(
        matches!(filling_as(&file, me() + 1), Filling::Untaken(_)),
        "nor one another user owns"
    );
}

// A machine the node started has come up once the node's own store
// says a link with that name was let in at its start or after, by a
// key or a dial that proved the name: no link, one let in before
// the start, another machine's, and one let in on its hello's word
// alone are each none.
#[test]
fn a_link_counts_only_let_in_since_the_start_and_held_to_its_name() {
    let store = Memory::default();
    assert!(!linked_since(&store, "osprey", 5_000), "never linked");
    store.mark_admitted("osprey", 4_999).expect("a link let in");
    assert!(
        !linked_since(&store, "osprey", 5_000),
        "let in before its start"
    );
    store.mark_admitted("osprey", 5_000).expect("a link let in");
    assert!(linked_since(&store, "osprey", 5_000), "let in as it began");
    assert!(
        !linked_since(&store, "kestrel", 5_000),
        "another machine's link says nothing of this one"
    );
    (store.mark_let_in_by_word("osprey", 5_000)).expect("its mark");
    assert!(
        !linked_since(&store, "osprey", 5_000),
        "let in on its hello's word alone"
    );
    store.mark_admitted("osprey", 6_000).expect("a link let in");
    assert!(
        linked_since(&store, "osprey", 5_000),
        "a later link, held to its name"
    );
}

// A machine the node started is filled once its link is let in
// again: the program root's file names is run with the machine's
// name and no word more, and its end is a line of the day's file.
#[tokio::test]
async fn a_machine_it_started_is_filled_once_its_link_is_let_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let folder = looks(dir.path());
    let since = Timestamp::now().as_millisecond();
    (skiff.store.mark_admitted("osprey", since)).expect("a link let in");
    let with = Filling::On(program(dir.path(), "exit 0"));
    skiff
        .fills_by(with, ("osprey", since), folder.clone())
        .await;
    assert_eq!(
        filled_with(dir.path()),
        Some(vec!["osprey".to_owned()]),
        "the program is run with the machine's name alone"
    );
    let line = only_kept_line(&folder);
    assert_eq!(line["machine"], json!("skiff"));
    assert_eq!(line["word"], json!("armed"));
    assert_eq!(line["fill"], json!("osprey"));
    assert_eq!(line["ended"], json!("filled"));
}

// A program that ends otherwise leaves the machine unfilled: the
// line keeps the code it ended at and its last words, and nothing
// runs it again.
#[tokio::test]
async fn a_program_that_ends_otherwise_leaves_it_unfilled_with_its_last_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let folder = looks(dir.path());
    let since = Timestamp::now().as_millisecond();
    (skiff.store.mark_admitted("osprey", since + 1)).expect("a link let in");
    let with = Filling::On(program(dir.path(), "echo 'no key' >&2\nexit 3"));
    skiff
        .fills_by(with, ("osprey", since), folder.clone())
        .await;
    assert_eq!(
        filled_with(dir.path()),
        Some(vec!["osprey".to_owned()]),
        "run once"
    );
    let line = only_kept_line(&folder);
    assert_eq!(line["fill"], json!("osprey"));
    assert_eq!(
        line["ended"],
        json!({"unfilled": {"code": 3, "said": "no key"}})
    );
}

// A machine whose link is never let in after its start is filled by
// nothing: the node waits ten minutes and no longer, runs no
// program, and keeps that as a line.
#[tokio::test(start_paused = true)]
async fn a_machine_that_never_links_is_left_unfilled_ten_minutes_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let folder = looks(dir.path());
    let since = Timestamp::now().as_millisecond();
    (skiff.store.mark_admitted("osprey", since - 1)).expect("a link let in");
    let with = Filling::On(program(dir.path(), "exit 0"));
    skiff
        .fills_by(with, ("osprey", since), folder.clone())
        .await;
    assert_eq!(filled_with(dir.path()), None, "no program is run");
    let line = only_kept_line(&folder);
    assert_eq!(line["fill"], json!("osprey"));
    assert_eq!(line["ended"], json!("unlinked"));
}

// Where root laid no file, or one that isn't taken, a machine the
// node started is filled by nothing and no line is kept of it.
#[tokio::test]
async fn no_file_or_one_not_taken_fills_nothing_and_keeps_no_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let folder = looks(dir.path());
    let since = Timestamp::now().as_millisecond();
    (skiff.store.mark_admitted("osprey", since)).expect("a link let in");
    let off = Filling::Off;
    skiff.fills_by(off, ("osprey", since), folder.clone()).await;
    let untaken = Filling::Untaken("another user owns it".to_owned());
    skiff
        .fills_by(untaken, ("osprey", since), folder.clone())
        .await;
    assert_eq!(files_in(&folder), 0, "no line is kept");
}
