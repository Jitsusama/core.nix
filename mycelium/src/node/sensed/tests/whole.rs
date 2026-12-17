//! A unit that holds a name, a part spelt by whoever senses it, is
//! kept and told whole: kept only where a sense or a worker
//! machine's ask is of that very unit, and told only to a sense of
//! that very unit, on the helpers of `machines.rs`. So the only name
//! a cell is ever told is one it said itself, and neither a reader
//! that lied nor another cell puts words of its own before it.

use super::machines::{asked_under, asks_as, opening};
use super::*;

const LIBRARY: &str = "refs/library";
const MAIN: &str = "refs/library/main";
const JSAMA: &str = "refs/library/heads/jsama";
const BRANCH: &str = "refs/library/heads/jsama/tern";
const HEAD: &str = "0bc687f08f4940df609ab8bb4776c364fc4bae7e";

/// A table opening the library's refs to every cell and saying the
/// source: its main, and a branch by its name of one part to three.
fn table() -> Value {
    json!({"open": [LIBRARY], "sources": {"refs": {
        "units": [
            [["library"], ["main"]],
            [["library"], ["heads"], "name"],
            [["library"], ["heads"], "name", "name"],
            [["library"], ["heads"], "name", "name", "name"]
        ],
        "fields": {"head": "hex"},
    }}})
}

/// A tray that rests nowhere, whose node read the table.
fn tray_of_refs(dir: &Path) -> Tray {
    let tray = tray();
    tray.opened(&opening(dir, &table()));
    tray
}

/// A reader's line of `unit` holding a head.
fn head_of(unit: &str) -> Value {
    json!({"unit": unit, "fields": {"head": HEAD}})
}

/// What `tray` takes of `lines` of refs at second `at`.
fn found_refs(tray: &Tray, lines: &[Value], at: i64) -> Found {
    tray.found("refs", lines, at * 1000)
        .expect("lines of a source the table says")
}

/// Each unit the cell at `address`, kept by `session`, is told of,
/// by the sense it is told it for, read from nought.
fn told_to(tray: &Tray, session: &str, address: &str) -> Vec<(String, Vec<String>)> {
    let records = tray.of(session, address, 0, Proof::Alone);
    let told = |record: &Value| {
        let units = record["told"].as_array().expect("what it is told");
        let units = units.iter().map(|told| told["unit"].as_str());
        let units: Vec<String> = units.map(|unit| unit.expect("a unit").to_owned()).collect();
        (
            record["said"].as_str().expect("its sense").to_owned(),
            units,
        )
    };
    records.iter().map(told).collect()
}

#[test]
fn a_named_unit_no_sense_is_of_whole_is_unwanted_whatever_sense_is_above_it() {
    let dir = tempfile::tempdir().expect("a folder");
    let tray = tray_of_refs(dir.path());
    tray.stand(&one(&[BRANCH, LIBRARY]), 1_000);
    let lied = [
        head_of(&format!("{BRANCH}/words-of-its-own")),
        head_of("refs/library/heads/words-no-cell-said"),
        head_of(JSAMA),
    ];
    let found = found_refs(&tray, &lied, 61);
    assert_eq!(
        (found.moved, found.same, found.unwanted, found.refused),
        (0, 0, 3, 0),
        "a name no sense said whole is kept nowhere, beneath a sense of a branch or of \
         the repository"
    );
    assert!(found.fed.is_empty(), "and no cell is fed");
    assert_eq!(
        told_to(&tray, "aaaaaa", "AAAAAA"),
        [(BRANCH.to_owned(), vec![]), (LIBRARY.to_owned(), vec![])],
        "so its cell is told no unit it didn't name"
    );
    let found = found_refs(&tray, &[head_of(BRANCH), head_of(MAIN)], 121);
    assert_eq!(
        (found.moved, found.unwanted),
        (2, 0),
        "the branch a sense named whole is kept, and a unit of listed words as before"
    );
}

#[test]
fn a_named_unit_is_told_to_a_sense_of_that_very_unit_and_to_none_above_it() {
    let dir = tempfile::tempdir().expect("a folder");
    let tray = tray_of_refs(dir.path());
    let mut sensing = cells(&[
        ("aaaaaa", cell("AAAAAA", &[LIBRARY, JSAMA])),
        ("bbbbbb", cell("BBBBBB", &[BRANCH])),
    ]);
    tray.stand(&sensing, 1_000);
    let found = found_refs(&tray, &[head_of(BRANCH), head_of(MAIN)], 61);
    assert_eq!((found.moved, found.unwanted), (2, 0), "both are kept");
    let fed: Vec<&str> = found.fed.iter().map(String::as_str).collect();
    assert_eq!(fed, ["AAAAAA", "BBBBBB"], "each cell told something is fed");
    assert_eq!(
        told_to(&tray, "bbbbbb", "BBBBBB"),
        [(BRANCH.to_owned(), vec![BRANCH.to_owned()])],
        "the cell that named the branch is told its head"
    );
    let above = [
        (LIBRARY.to_owned(), vec![MAIN.to_owned()]),
        (JSAMA.to_owned(), vec![]),
    ];
    assert_eq!(
        told_to(&tray, "aaaaaa", "AAAAAA"),
        above,
        "a sense of the repository is told its main and no branch another cell named, \
         and a sense of a branch whose name the other's opens with is told nothing"
    );
    sensing.extend(cells(&[("cccccc", cell("CCCCCC", &[LIBRARY, JSAMA]))]));
    tray.stand(&sensing, 122_000);
    assert_eq!(
        told_to(&tray, "cccccc", "CCCCCC"),
        above,
        "nor is a sense taken once the branch is held told how it stands"
    );
}

#[test]
fn a_named_unit_only_a_sense_above_was_of_is_told_by_its_next_reading_and_no_earlier_one() {
    let dir = tempfile::tempdir().expect("a folder");
    let tray = tray_of_refs(dir.path());
    let above = || cells(&[("aaaaaa", cell("AAAAAA", &[LIBRARY]))]);
    let both = || {
        let mut both = above();
        both.extend(cells(&[("bbbbbb", cell("BBBBBB", &[BRANCH]))]));
        both
    };
    tray.stand(&both(), 1_000);
    found_refs(&tray, &[head_of(BRANCH)], 61);
    // The cell that named the branch lets go, and the repository's
    // sense stays: no reader reads a branch for a sense above it.
    tray.stand(&above(), 62_000);
    tray.stand(&both(), 122_000);
    assert_eq!(
        told_to(&tray, "bbbbbb", "BBBBBB"),
        [(BRANCH.to_owned(), vec![])],
        "a sense taken of a branch only a sense above was of is told no head read for an \
         earlier asker: nothing read the branch meanwhile"
    );
    let found = found_refs(&tray, &[head_of(BRANCH)], 181);
    assert_eq!(
        (found.moved, found.same),
        (0, 1),
        "the next reading holds what the last did"
    );
    let fed: Vec<&str> = found.fed.iter().map(String::as_str).collect();
    assert_eq!(fed, ["BBBBBB"], "and feeds the cell that named the branch");
    assert_eq!(
        told_to(&tray, "bbbbbb", "BBBBBB"),
        [(BRANCH.to_owned(), vec![BRANCH.to_owned()])],
        "which is told then how its branch stands"
    );
    assert_eq!(
        told_to(&tray, "aaaaaa", "AAAAAA"),
        [(LIBRARY.to_owned(), vec![])],
        "and the sense above is told nothing of it"
    );
}

#[tokio::test]
async fn a_named_unit_is_kept_for_a_worker_machine_that_asks_of_that_very_unit() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_under(dir.path(), &table());
    let asked = asks_as(&shared, "wren", "refs", &[LIBRARY], 0);
    assert!(
        asked.is_ok(),
        "a worker machine may ask of the repository: {asked:?}"
    );
    let found = found_refs(&shared.sensing.tray, &[head_of(BRANCH)], 61);
    assert_eq!(
        (found.moved, found.unwanted),
        (0, 1),
        "a branch a worker machine asks of only from above is kept nowhere"
    );
    let asked = asks_as(&shared, "heron", "refs", &[BRANCH], 0);
    assert!(asked.is_ok(), "nor of the branch: {asked:?}");
    let lines = [head_of(BRANCH), head_of(&format!("{BRANCH}/more"))];
    let found = found_refs(&shared.sensing.tray, &lines, 121);
    assert_eq!(
        (found.moved, found.unwanted),
        (1, 1),
        "one a worker machine asks of whole is kept for it, and nothing beneath it"
    );
}
