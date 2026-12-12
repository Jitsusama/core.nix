//! What a sprout refused for its asker's own fault ends on: the call
//! that works from where that asker stands, letter for letter. Its
//! words past the most a lane is told, and a folder named that is no
//! folder within its asker's tree, each end on a sprout of its words
//! alone, which begins in that tree.
//!
//! The lead's rule of 11 December 2026 (ce089263): a refusal ends by
//! naming the call that works, or says none does and who to tell.

use super::beside::{a_room, sprouts};
use super::*;

/// What a folder named that a lane can't begin in is refused ending
/// on, in a room whose realm is `work`, after why and that its hold
/// sprouts nothing there.
pub(super) const WITHIN_ITS_TREE: &str = ": a lane begins in a folder within its asker's tree, named with --in, or in that tree \
     itself, with `mycelium --realm work sprout WORDS`";

// A sprout's words past 8192 bytes were refused «so nothing was
// started», and what to do next was left to the asker. It says how
// many they were and ends on the call, and one byte fewer begins.
#[tokio::test]
async fn words_past_the_most_are_refused_ending_on_the_sprout_that_works() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, given, _) = a_room(dir.path(), "skiff");
    let past = json!({"words": ["x".repeat(4096), "y".repeat(4096)]});

    let refused = sprouts(&room, past).await;

    assert_eq!(
        refused.map(|started| started.folder),
        Err(
            "a sprout's words may be 8192 bytes at most and these are 8193, so nothing was \
             started: say what the lane is for in fewer, with `mycelium --realm work sprout \
             WORDS`"
                .to_owned()
        ),
        "two words of 4096 bytes are 8193 joined, a byte past the most"
    );
    assert!(!given.exists(), "and nothing was started");
    let most = json!({"words": ["x".repeat(4096), "y".repeat(4095)]});
    let taken = sprouts(&room, most).await;
    assert_eq!(
        taken.map(|started| started.folder),
        Ok(fs::canonicalize(dir.path()).expect("its tree is there")),
        "8192 bytes are the most, and begin in its hold's tree"
    );
}

// A folder named that isn't there, isn't a folder or isn't within
// the asker's tree was refused «so HOLD sprouts nothing there» and no
// more. Each ends on the call that begins in the tree itself.
#[tokio::test]
async fn a_folder_no_lane_begins_in_is_refused_ending_on_the_sprout_that_works() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, given, _) = a_room(dir.path(), "skiff");
    let tree = fs::canonicalize(dir.path()).expect("its tree is there");
    fs::write(dir.path().join("notes"), "a file").expect("a file in its tree");
    let nothing_there = format!(", so 5e551011 sprouts nothing there{WITHIN_ITS_TREE}");
    let in_folder = |folder: &str| sprouts(&room, json!({"words": ["hello"], "folder": folder}));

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
