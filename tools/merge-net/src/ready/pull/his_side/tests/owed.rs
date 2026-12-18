//! Cases for what `needs` says of a read `ready` will want: the read
//! owed, and why nothing could be said of one.

use std::fs;

use super::super::{READER, owed};
use super::{cut, sided};
use crate::state::short;

// A writer learns a read is owed from `needs`, while the gate runs,
// and not from ready's refusal after it (council 000072, F29).
#[test]
fn needs_is_told_a_read_is_owed_of_a_head_that_moves_a_listed_file() {
    let (repo, main) = sided("his-side-owed");
    let moves = cut(&repo, ("topic", &main), &["side/whole.rs"], "moved\n");
    let beside = cut(&repo, ("aside", &main), &["other.rs"], "moved\n");
    let rows = [&moves, &beside].map(|head| owed(&repo, head, &main));
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        rows,
        [
            Some(format!(
                "his-side: merge-net ready will say no yes of {} until a his-side reader \
                 has read it: it moves 1 file of tools/merge-net/his-side.txt, where a \
                 change can reach the person (side/whole.rs); ask one to read {moves} \
                 now; {READER}",
                short(&moves)
            )),
            None,
        ],
        "a head that moves a listed file wasn't said to owe a read, with its file and \
         how a reader is asked; or one that moves none was"
    );
}

// A `needs` that says nothing of a read says none is owed. Where git
// couldn't say which listed files the head moves, as against a base
// the tree holds no ref of, it said nothing either, and the two read
// alike to a writer who then met the read first in ready's refusal.
#[test]
fn needs_says_why_where_git_cant_say_which_listed_files_a_head_moves() {
    let (repo, main) = sided("his-side-unsaid");
    let moves = cut(&repo, ("topic", &main), &["side/whole.rs"], "moved\n");
    let nowhere = "refs/remotes/origin/nowhere";
    let said = owed(&repo, &moves, nowhere).unwrap_or_default();
    fs::remove_dir_all(&repo).unwrap();
    let opens = format!(
        "his-side: merge-net needs couldn't read which files of tools/merge-net/his-side.txt \
         {} moves against {nowhere}, so it can't say whether merge-net ready will want a \
         his-side reader's yes: git ls-tree ",
        short(&moves)
    );
    let closes = "; merge-net ready reads it again, and a head that moves a file of that list \
                  can ask its reader now";
    assert!(
        said.starts_with(&opens) && said.ends_with(closes),
        "a head git couldn't read the listed files of was told nothing, or not what \
         couldn't be read, why, and what its writer can do: {said}"
    );
}
