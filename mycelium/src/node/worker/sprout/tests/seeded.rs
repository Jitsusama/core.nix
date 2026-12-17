//! A worker's session's sprout that names no id for its lane's quest
//! and no quest for it to work: the lane's session is handed a seed
//! all the same, the one a sprout at the node's own socket naming its
//! asker makes, behind a sprout's own guard below its asker's hold as
//! beside it.
//!
//! A session handed no seed is told its work in prose and writes the
//! whole of it out again as it makes its quest. One handed a seed
//! makes its quest from the seed, under an id of its own where the
//! seed names none.

use super::beside::{a_machine, fenced_by, skiff_beside_machines, sprouts};
use super::made_as::{on_tern, seed_of, sprouts_own};
use super::*;

/// The words the sprouts below ask their lanes by.
const WORDS: [&str; 3] = ["tidy", "the", "rows"];

// A lane on a machine beside that names no id carries the seed a
// lane naming the id does, less the id: its words as asked, the cell
// that asked as the one it came from where the sprout names no
// other, and an id of the sprout's own; and it is counted by that
// seed's words, as its session hashes them.
#[tokio::test]
async fn a_lane_beside_that_names_no_id_is_handed_a_seed_naming_the_cell_it_came_from() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    for more in [json!({}), json!({"from": "OTHER1"})] {
        sprouts(&skiff, on_tern(&WORDS, &more))
            .await
            .unwrap_or_else(|why| panic!("saying {more}, it sprouts on tern: {why}"));
    }
    let starts = tern.lock().expect("what tern was asked").clone();
    let [plain, from] = starts.as_slice() else {
        panic!("tern is asked two starts: {starts:?}");
    };

    let seed = seed_of(&plain.command).expect("a lane naming no id is handed a seed");
    let id = seed["id"].clone();
    assert!(
        id.as_str().is_some_and(crate::sprout::is_sprout_id),
        "which says an id of the sprout's own: {seed}"
    );
    assert_eq!(
        seed,
        json!({"v": 1, "words": "tidy the rows", "from": "4UHC5Q", "id": id}),
        "of the first shape, its words as asked and the cell that asked, and no id for its hypha"
    );
    assert!(
        crate::sprout::is_a_sprouts(&plain.command),
        "its command is a sprout's own, which a machine beside can tell: {plain:?}"
    );
    let hashed = plain.asked.as_ref().and_then(|asked| asked.words.clone());
    assert_eq!(
        hashed,
        Some(crate::sprout::hash_of("tidy the rows", "")),
        "it is counted by its seed's words and link, as its session hashes them"
    );
    let seed = seed_of(&from.command).expect("a lane naming where its work comes from has a seed");
    assert_eq!(
        seed["from"], "OTHER1",
        "a cell named as where the work comes from is the one its seed names: {seed}"
    );
    assert!(!given.exists(), "nothing was started on skiff");
}

// A seed names the cell its work comes from only where that is an
// address. Of a lane naming no id whose sprout names another thing
// there, the seed leaves it out and the node's log says so once, by
// who asked, as it does of a lane naming the id.
#[tokio::test]
async fn a_lane_that_names_no_id_has_the_log_say_what_its_seed_left_out() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let before = crate::lines::said().len();
    sprouts(
        &skiff,
        on_tern(&WORDS, &json!({"from": "QEST-20261116-42P0R4"})),
    )
    .await
    .expect("it sprouts on tern");
    let logged = crate::lines::said().split_off(before);
    let starts = tern.lock().expect("what tern was asked").clone();
    let start = starts.first().expect("tern is asked a start");

    let seed = seed_of(&start.command).expect("a lane naming no id is handed a seed");
    assert_eq!(
        seed.get("from"),
        None,
        "a quest's id named so is no address, so its seed names no cell: {seed}"
    );
    let said: Vec<&str> = (logged.iter())
        .filter(|line| line.contains("sprouts a lane handed a seed"))
        .map(String::as_str)
        .collect();
    let wanted = "4UHC5Q in 5e551011 sprouts a lane handed a seed: its seed leaves out the cell \
                  it came from: \"QEST-20261116-42P0R4\" isn't an address, so only its first \
                  words name that cell";
    assert_eq!(
        said,
        [wanted],
        "the log says once what that seed left out, by who asked: {logged:?}"
    );
    assert!(!given.exists(), "nothing was started on skiff");
}

// Below its asker's hold a lane that names no id runs a sprout's own
// command, the seed in it, within the launcher of the fence its hold
// sprouts in; one asked for with no repository is told so in its
// seed.
#[tokio::test]
async fn a_lane_below_its_hold_that_names_no_id_runs_a_sprouts_own_command_with_a_seed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = a_machine(dir.path(), "skiff");
    sprouts(&skiff, json!({"words": WORDS}))
        .await
        .expect("a lane naming no id begins below its hold");
    let ran = fs::read_to_string(&given).expect("the holder was started");
    assert!(
        ran.lines().any(|word| word == "sprout"),
        "its holder runs a sprout's own command: {ran}"
    );
    let command = sprouts_own(&given);
    assert!(
        crate::sprout::is_a_sprouts(&command),
        "word for word a sprout's own: {command:?}"
    );
    let seed = seed_of(&command).expect("a lane naming no id is handed a seed");
    let id = seed["id"].clone();
    assert_eq!(
        seed,
        json!({"v": 1, "words": "tidy the rows", "from": "4UHC5Q", "id": id}),
        "of the first shape, its words as asked and the cell that asked: {seed}"
    );
    assert_eq!(
        fenced_by(&given),
        Some("FENCED=fence"),
        "within the launcher of the fence its hold sprouts in"
    );

    sprouts(&skiff, json!({"words": WORDS, "folder": "none"}))
        .await
        .expect("one with no repository begins");
    let command = sprouts_own(&given);
    let seed = seed_of(&command).expect("a lane with no repository is handed a seed");
    assert_eq!(
        seed["told"],
        json!(crate::sprout::NO_REPOSITORY),
        "a lane with no repository is told so in its seed: {seed}"
    );
}
