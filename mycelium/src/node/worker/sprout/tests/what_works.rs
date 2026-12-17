//! What a sprout refused for its asker's own fault ends on: the call
//! that works from where that asker stands, letter for letter. Its
//! words past the most a lane is told end on a sprout of its words
//! alone, after two dashes, since a lane's words may open with one,
//! which begins in its asker's tree; a folder named that is no
//! folder within that tree ends on what `--in` may name, a folder
//! within it or a repository, a checkout outside the tree being the
//! folder a cell most often names, and on leaving it out. Where that tree is gone
//! no call from there begins a lane, and the refusal says so and who
//! to tell.
//!
//! The lead's rule of 11 December 2026 (ce089263): a refusal ends by
//! naming the call that works, or says none does and who to tell.

use super::beside::{a_machine, sprouts};
use super::*;

/// What a folder named that a lane can't begin in is refused ending
/// on, after why and that its hold sprouts nothing there.
pub(super) const WITHIN_ITS_TREE: &str = ": name with --in a folder within its asker's tree or a repository as \
     <host>:<owner>/<repo>, or leave --in out for that tree itself";

// A sprout's words past 8192 bytes were refused «so nothing was
// started», and what to do next was left to the asker. It says how
// many they were and ends on the call, and one byte fewer begins.
#[tokio::test]
async fn words_past_the_most_are_refused_ending_on_the_sprout_that_works() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, given, _) = a_machine(dir.path(), "skiff");
    let past = json!({"words": ["x".repeat(4096), "y".repeat(4096)]});

    let refused = sprouts(&machine, past).await;

    assert_eq!(
        refused.map(|started| started.folder),
        Err(
            "a sprout's words may be 8192 bytes at most and these are 8193, so nothing was \
             started: say what the lane is for in fewer, with `mycelium --realm work sprout \
             -- WORDS`"
                .to_owned()
        ),
        "two words of 4096 bytes are 8193 joined, a byte past the most"
    );
    assert!(!given.exists(), "and nothing was started");
    let most = json!({"words": ["x".repeat(4096), "y".repeat(4095)]});
    let taken = sprouts(&machine, most).await;
    assert_eq!(
        taken.map(|started| started.folder),
        Ok(fs::canonicalize(dir.path()).expect("its tree is there")),
        "8192 bytes are the most, and begin in its hold's tree"
    );
}

// A folder named that isn't there, isn't a folder or isn't within
// the asker's tree was refused «so HOLD sprouts nothing there» and no
// more, and then ending on the call that begins in the tree itself,
// which a cell naming another repository's checkout had no use for.
// Each ends on what `--in` may name, a repository among it.
#[tokio::test]
async fn a_folder_no_lane_begins_in_is_refused_ending_on_the_sprout_that_works() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, given, _) = a_machine(dir.path(), "skiff");
    let tree = fs::canonicalize(dir.path()).expect("its tree is there");
    fs::write(dir.path().join("notes"), "a file").expect("a file in its tree");
    let nothing_there = format!(", so 5e551011 sprouts nothing there{WITHIN_ITS_TREE}");
    let in_folder = |folder: &str| sprouts(&machine, json!({"words": ["hello"], "folder": folder}));

    let outside = in_folder("/").await;
    assert_eq!(
        outside.map(|started| started.folder),
        Err(format!(
            "/ isn't within its hold's tree, {}{nothing_there}",
            tree.display()
        )),
        "a folder outside its tree"
    );
    let a_file = in_folder("notes").await;
    assert_eq!(
        a_file.map(|started| started.folder),
        Err(format!(
            "{} isn't a folder{nothing_there}",
            tree.join("notes").display()
        )),
        "a file in its tree"
    );
    let missing = match in_folder("missing").await {
        Err(why) => why,
        Ok(started) => panic!("a folder its tree hasn't begins nothing: {started:?}"),
    };
    assert!(
        missing.ends_with(&nothing_there),
        "a folder its tree hasn't ends on the call too: {missing}"
    );
    assert!(!given.exists(), "and nothing was started");
}

/// Says in the record of the hold `5e551011`, kept in `held`, that
/// its tree is `folder`, as its holder would: whole, through a file
/// beside it renamed into place.
fn held_in(held: &Path, folder: &Path) {
    let record = held.join("5e551011.json");
    let staged = record.with_file_name(".5e551011.json.tmp");
    let kept = fs::read(&record).expect("its record");
    let mut said: Value = serde_json::from_slice(&kept).expect("a record");
    said["folder"] = json!(folder);
    fs::write(&staged, said.to_string()).expect("its record is written");
    fs::rename(&staged, &record).expect("its record is put in place");
}

// A hold whose own tree is gone was refused «so HOLD sprouts nothing
// there» and no more, with a folder named or with none. A sprout of
// its words alone would find that tree gone too, so the refusal says
// that no call from there begins a lane, and who to tell.
#[tokio::test]
async fn a_hold_whose_tree_is_gone_is_refused_saying_no_call_begins_a_lane_and_who_to_tell() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, given, _) = a_machine(dir.path(), "skiff");
    let gone = dir.path().join("gone");
    held_in(&machine.held, &gone);
    let asks = [
        json!({"words": ["hello"]}),
        json!({"words": ["hello"], "folder": "src"}),
    ];

    for asked in asks {
        let named = asked.to_string();
        let refused = sprouts(&machine, asked).await;
        assert_eq!(
            refused.map(|started| started.folder),
            Err(format!(
                "its hold's tree {} isn't there: No such file or directory (os error 2), so \
                 5e551011 sprouts nothing there: no call from here begins a lane while that \
                 tree is gone: tell your orchestrator, as a finding",
                gone.display()
            )),
            "asked {named}, its hold's tree gone"
        );
    }
    assert!(!given.exists(), "and nothing was started");
}
