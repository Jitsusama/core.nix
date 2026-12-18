//! Which word of a lane's start is the program its machine declares
//! for the session's tree, said to its holder beside where its
//! launcher is declared.
//!
//! A holder told where its launcher is declared starts its program
//! within the launcher declared by then. The words after the
//! launcher's name the program that cuts the lane's tree, or makes
//! its own folder, and a launcher takes them for a session's start
//! only where that program is the one it declares itself. A holder
//! that kept the program of the day its hold began handed today's
//! launcher yesterday's program after its machine was laid anew, and
//! the lane ended at its first start after that. So the node says
//! which word is that program and the key of `trees` it is declared
//! under, and the holder reads the two as one.

use super::beside::{a_machine, sprouts};
use super::made_there::{runs_apart, sprouts_none, within};
use super::repository::declares_one_here;
use super::*;

/// What the holder `given` keeps was told of where its launcher is
/// declared.
fn follows(given: &Path) -> Value {
    let told = fs::read_to_string(given).expect("its words");
    let said = told
        .lines()
        .skip_while(|word| *word != "--within-follows")
        .nth(1)
        .expect("where its launcher is declared");
    serde_json::from_str(said).expect("what it follows is JSON")
}

/// Where a launcher is declared, in the four words that said it
/// before a tree's program was said beside them. That a holder from
/// before reads past the fifth is held by the holder's own cases,
/// run on the code from before.
#[derive(Debug, serde::Deserialize)]
struct FollowsBefore {
    file: PathBuf,
    declarers: Vec<u32>,
    kind: crate::declared::Kind,
    words: usize,
}

/// Holds what the holder `given` keeps was told to this: the word it
/// names as its tree's program is `program`, the fifth after its
/// launcher's, declared under `key`; and the four words from before
/// say of it what they always did.
fn told_its_tree_program(machine: &Shared<Memory>, given: &Path, program: &Path, key: &str) {
    let words = within(given);
    let told = follows(given);
    let before: FollowsBefore = serde_json::from_value(told.clone())
        .unwrap_or_else(|error| panic!("{key}: the words from before are in {told}: {error}"));
    let kind = before.kind;
    let launcher = crate::declared::launcher(&machine.declared, kind, &machine.runs.declarers)
        .unwrap_or_else(|why| panic!("{key}: the machine declares its {kind} launcher: {why}"));
    assert_eq!(
        (before.file, before.declarers, before.words),
        (
            machine.declared.clone(),
            machine.runs.declarers.clone(),
            launcher.len()
        ),
        "{key}: the words from before say where its launcher is declared, as ever: {told}"
    );
    assert_eq!(
        told.get("tree"),
        Some(&json!({"word": launcher.len() + 4, "key": key})),
        "{key}: the holder is told which word is its tree's program, and its key: {told}"
    );
    assert_eq!(
        words.get(launcher.len() + 4).map(Path::new),
        Some(program),
        "{key}: and that word is the program the machine declares under it: {words:?}"
    );
}

// The lanes of two machines laid anew are the case: each had begun
// in a tree its machine cut, and each ended at its first start after
// the lay, its launcher handed the program of the day before. A lane
// in a tree cut for a zone is told the word that holds `trees.cut`.
#[tokio::test]
async fn a_lane_in_a_tree_cut_for_a_zone_is_told_which_word_is_the_cuts_program() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, cut) = a_machine(dir.path(), "skiff");

    let asked = json!({"words": ["hello"], "zone": "areas/rows"});
    sprouts(&skiff, asked).await.expect("it sprouts here");

    told_its_tree_program(&skiff, &given, &cut, "cut");
}

// One in a tree cut of a repository is told the word that holds
// `trees.repository`, never the key of the program that cuts a
// zone's.
#[tokio::test]
async fn a_lane_in_a_tree_cut_of_a_repository_is_told_which_word_is_that_cuts_program() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _) = a_machine(dir.path(), "skiff");
    let program = dir.path().join("cut-of");
    declares_one_here(&skiff, &program);

    let asked = json!({"words": ["hello"], "folder": "github:Owner/Skiff"});
    sprouts(&skiff, asked).await.expect("it sprouts here");

    told_its_tree_program(&skiff, &given, &program, "repository");
}

// And one asked for no repository, whose own folder its launcher's
// account makes by the program the machine declares for that, is
// told the word that holds `trees.own`.
#[tokio::test]
async fn a_lane_with_a_folder_of_its_own_is_told_which_word_is_the_program_that_makes_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, given, _) = a_machine(dir.path(), "skiff");
    let own = dir.path().join("own");
    runs_apart(&mut skiff, Some(&own));

    sprouts_none(&skiff).await;

    told_its_tree_program(&skiff, &given, &own, "own");
}

// A lane that begins in no tree its machine cuts, and has no folder
// made for it, runs no such word: its holder is told where its
// launcher is declared and nothing of a tree's program.
#[tokio::test]
async fn a_lane_that_runs_no_tree_program_is_told_of_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, given, _) = a_machine(dir.path(), "skiff");
    runs_apart(&mut skiff, None);

    sprouts_none(&skiff).await;

    let told = follows(&given);
    assert!(
        told.get("words").is_some_and(Value::is_u64),
        "its holder is told where its launcher is declared: {told}"
    );
    assert_eq!(
        told.get("tree"),
        None,
        "and of no word that is a tree's program: {told}"
    );
}
