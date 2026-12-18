//! What the maker shut, kept through a start of the node, each a case
//! of `super`.
//!
//! A node holds what its maker shut in memory. One that starts again
//! with nothing kept takes every sense of such a unit until its maker
//! says shut once more, so a cell whose harness keeps a refused sense
//! said reads a taken record, is told its unit is open, and is woken
//! again as the same refusal comes back within the minute. Kept in a
//! file as it moves, each unit a cell is refused is held shut from the
//! first gathering of the node that starts over it, and its maker is
//! asked of it at once.

use std::fs;

use super::let_go::{HOUR, TWELVE, asked_of_changes, gathered, sensing_it};
use super::*;

/// Where a node whose receptors' folder is `receptors` keeps what its
/// maker shut.
fn rests(receptors: &Path) -> PathBuf {
    receptors.with_file_name("sensed").join("shut.json")
}

/// The one cell of these cases, held strictly, sensing [`TWELVE`].
fn strict() -> Vec<(String, Cell)> {
    vec![sensing_it("AAAAAA", Kind::Strict)]
}

/// [`TWELVE`] as asked of, and shut, at the strict fence.
fn at_strict() -> BTreeMap<String, Kind> {
    BTreeMap::from([(TWELVE.to_owned(), Kind::Strict)])
}

/// A node resting beside `receptors` whose one cell is refused
/// [`TWELVE`] as osprey, its maker, shut it.
fn refused_its_cell(receptors: &Path) -> Sensing {
    let sensing = Sensing::at(None).resting_in(Some(receptors));
    assert_eq!(gathered(&sensing, strict(), 1_000), [true], "asked");
    assert!(
        sensing.shut_by_maker("osprey", &[TWELVE.to_owned()], &at_strict()),
        "its maker's word is kept"
    );
    assert_eq!(
        gathered(&sensing, strict(), 2_000),
        [false],
        "so its cell is refused"
    );
    sensing
}

/// What `file` holds, as the object it is written as.
fn resting(file: &Path) -> Value {
    let rested = fs::read(file).expect("what its maker shut rests");
    serde_json::from_slice(&rested).expect("as an object")
}

#[tokio::test(start_paused = true)]
async fn a_node_started_again_refuses_at_once_what_its_maker_shut_and_asks_of_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let receptors = dir.path().join("receptors");
    let before = refused_its_cell(&receptors);
    before.tray.rest().expect("its tray rests");
    drop(before);

    let again = Sensing::at(None).resting_in(Some(&receptors));

    assert_eq!(
        gathered(&again, strict(), 3_000),
        [false],
        "its first gathering refuses the cell as the node before it did, on no word of \
         its maker's to this one"
    );
    let read = again.tray.of("aaaaaa", "AAAAAA", 0, Proof::Alone);
    let states: Vec<&Value> = read.iter().map(|record| &record["state"]).collect();
    assert_eq!(
        states,
        [&json!("refused")],
        "so the cell's record never reads taken between"
    );
    let woke = tokio::time::timeout(Duration::ZERO, again.shut_said_again());
    assert!(woke.await.is_ok(), "what asks the maker is woken");
    assert_eq!(
        asked_of_changes(&again),
        Some((vec![TWELVE.to_owned()], at_strict())),
        "and its maker is asked of the unit at once, at the cell's fence"
    );
    assert_eq!(
        again.opened_by_maker("osprey", &[TWELVE.to_owned()], &at_strict()),
        1,
        "its maker's answer without that word opens it"
    );
    assert_eq!(
        gathered(&again, strict(), 4_000),
        [true],
        "so its cell senses it once more"
    );
}

#[test]
fn what_its_maker_shut_rests_as_it_moves_naming_what_a_cell_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let receptors = dir.path().join("receptors");
    let sensing = refused_its_cell(&receptors);
    let file = rests(&receptors);
    assert_eq!(
        resting(&file),
        json!({"shut": {(TWELVE): {"maker": "osprey", "fence": "strict", "refused": "strict"}}}),
        "the unit rests with who shut it, at which fence and to how strict a cell"
    );
    let mode = fs::metadata(&file).expect("it is there").permissions();
    assert_eq!(mode.mode() & 0o777, 0o600, "for its account alone");
    fs::remove_file(&file).expect("it is taken away");
    assert_eq!(gathered(&sensing, strict(), 3_000), [false]);
    assert!(
        !file.exists(),
        "a gathering that moved nothing of it writes nothing"
    );
    assert_eq!(
        sensing.opened_by_maker("osprey", &[TWELVE.to_owned()], &at_strict()),
        1,
        "opened by its maker"
    );
    assert_eq!(gathered(&sensing, strict(), 4_000), [true]);
    assert_eq!(
        resting(&file),
        json!({"shut": {}}),
        "it rests no more, so a start refuses its cell nothing"
    );
}

// The file is the node's account's to write, and so is anything else
// that runs as it: what isn't the object a node keeps there, or names
// what no node could have kept, shuts nothing.
#[test]
fn a_file_that_is_not_what_a_node_keeps_there_shuts_nothing() {
    let shut = |held: Value| json!({"shut": {(TWELVE): held}}).to_string();
    let said = [
        String::new(),
        "not json".to_owned(),
        "[]".to_owned(),
        json!({"shut": [TWELVE]}).to_string(),
        shut(json!("osprey")),
        shut(json!({"maker": "", "fence": "strict", "refused": "strict"})),
        shut(json!({"maker": "osprey", "fence": "walled", "refused": "strict"})),
        shut(json!({"maker": "osprey", "fence": "strict"})),
        json!({"shut": {"no unit": {"maker": "osprey", "fence": "none", "refused": "none"}}})
            .to_string(),
    ];
    for said in said {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let receptors = dir.path().join("receptors");
        let file = rests(&receptors);
        fs::create_dir_all(file.parent().expect("its folder")).expect("made");
        fs::write(&file, &said).expect("written");

        let again = Sensing::at(None).resting_in(Some(&receptors));

        assert_eq!(
            gathered(&again, strict(), 1_000),
            [true],
            "the cell senses its unit over a file that says {said:?}"
        );
        assert_eq!(
            again.let_go_of_maker("osprey"),
            0,
            "nothing is kept: {said:?}"
        );
    }
}

#[test]
fn no_more_units_than_the_most_a_node_keeps_are_taken_up_as_it_starts() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let receptors = dir.path().join("receptors");
    let file = rests(&receptors);
    fs::create_dir_all(file.parent().expect("its folder")).expect("made");
    let shut = json!({"maker": "osprey", "fence": "strict", "refused": "strict"});
    let units = (0..SHUT_BY_MAKER_MOST + 8).map(|at| (format!("{TERN}/{at}"), shut.clone()));
    let units: serde_json::Map<String, Value> = units.collect();
    fs::write(&file, json!({"shut": units}).to_string()).expect("written");

    let again = Sensing::at(None).resting_in(Some(&receptors));

    assert_eq!(
        again.let_go_of_maker("osprey"),
        SHUT_BY_MAKER_MOST,
        "a file that names more keeps the most and no unit past them"
    );
}

// A session that starts again leaves its node for a moment, and a
// node that starts gathers before its sessions have said their
// presence. Either way a gathering finds the unit refused to no cell
// while the cell refused it is only away.
#[test]
fn a_unit_rests_while_the_cell_refused_it_is_away() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let receptors = dir.path().join("receptors");
    let sensing = refused_its_cell(&receptors);
    let file = rests(&receptors);
    let rested = resting(&file);
    assert_eq!(
        gathered(&sensing, Vec::new(), 3_000),
        [false; 0],
        "its cell is away"
    );
    assert_eq!(
        resting(&file),
        rested,
        "the unit rests as it did, so a node that starts meanwhile refuses the cell as \
         it comes back"
    );
}

// No time rests in the file, so a name taken up from it is carried
// from the start: a cell has the hour from then to come back in.
#[tokio::test(start_paused = true)]
async fn a_name_taken_up_as_a_node_starts_is_carried_for_an_hour_from_its_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let receptors = dir.path().join("receptors");
    drop(refused_its_cell(&receptors));
    tokio::time::advance(HOUR * 3).await;

    let again = Sensing::at(None).resting_in(Some(&receptors));

    tokio::time::advance(HOUR * 9 / 10).await;
    assert_eq!(
        gathered(&again, strict(), 3_000),
        [false],
        "a cell that comes within the hour of the start is refused, however long ago \
         the node before it wrote the file"
    );
    drop(again);
    let later = Sensing::at(None).resting_in(Some(&receptors));
    tokio::time::advance(HOUR).await;
    assert_eq!(
        gathered(&later, strict(), 4_000),
        [true],
        "and one that comes an hour past a start senses it till its maker says so"
    );
}

#[test]
fn a_node_started_again_refuses_a_cell_that_comes_after_its_first_gathering() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let receptors = dir.path().join("receptors");
    drop(refused_its_cell(&receptors));

    let again = Sensing::at(None).resting_in(Some(&receptors));

    assert_eq!(
        gathered(&again, Vec::new(), 3_000),
        [false; 0],
        "it gathers before any session has said its presence"
    );
    assert_eq!(
        gathered(&again, strict(), 4_000),
        [false],
        "and the cell that comes is refused as the node before it refused it"
    );
    assert_eq!(
        asked_of_changes(&again),
        Some((vec![TWELVE.to_owned()], at_strict())),
        "its maker asked of the unit at once"
    );
}
