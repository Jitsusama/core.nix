//! The cases of a tree `ready` leaves to its writer while a file that
//! isn't committed stands where the merge of main writes: a merge by
//! hand loses it, so it is said with why the tree was left.

use super::*;

/// Why a tree is left, up to which of its reasons it was.
const ONLY: &str = "merge-net takes origin's main in itself only in a tree at the head \
                    asked of, on a branch of its own, asked from its top, with nothing \
                    uncommitted, no merge under way and no run that speaks for the head, \
                    and ";

/// What is said after why, of a file `theirs` in the way.
const THEIRS: &str = "; and the merge of origin's main would write over theirs in this \
                      tree, which isn't committed, as a merge by hand does without a word \
                      where git ignores the file: move what is named away or commit it \
                      first, then take origin's main in, by a merge or a rebase, push, and \
                      ask merge-net ready of that head";

/// A tree named `name` whose merge of main writes `theirs`, where a
/// file git ignores stands.
fn in_the_way_of(name: &str) -> (PathBuf, String, String) {
    let (repo, head, main) = tree(name, "ours", "theirs");
    write(&repo, "theirs", "nobody's\n");
    ignore(&repo, "theirs\n");
    (repo, head, main)
}

#[test]
fn a_tree_left_with_a_file_in_the_merges_way_is_told_the_file_last() {
    // A run goes in the tree: it is left, and told what a merge by
    // hand would write over, and nothing of taking main in before.
    let (repo, head, main) = in_the_way_of("brought-hand-run");
    let (did, ran) = brought(&repo, &head, &main, [true, false]);
    let _ = fs::remove_dir_all(&repo);
    assert_eq!(
        (did, ran),
        (
            Brought::Stuck(format!(
                "{ONLY}a run goes in this tree, or merge-net's own run at this head \
                 goes on or didn't pass{THEIRS}"
            )),
            Vec::new()
        ),
        "a tree left for its run, with a file in the merge's way, wasn't told of the \
         file last, or was told to take main in before it"
    );
    // The same asked from below the tree's top, where the file is
    // read from the top all the same.
    let (repo, head, main) = in_the_way_of("brought-hand-below");
    let below = repo.join("below");
    fs::create_dir(&below).unwrap();
    let asked = Asked {
        folder: &below,
        commit: &head,
        main: &main,
        going: false,
        leaves: false,
    };
    let did = bring(&asked, &|_| (true, None));
    let kept = fs::read_to_string(repo.join("theirs")).unwrap_or_default();
    let _ = fs::remove_dir_all(&repo);
    assert_eq!(
        (did, kept.as_str()),
        (
            Brought::Stuck(format!(
                "{ONLY}the ask was made below this tree's top{THEIRS}"
            )),
            "nobody's\n"
        ),
        "an ask from below a tree's top, with a file in the merge's way at its top, \
         wasn't told of the file, or the file was written over"
    );
}

#[test]
fn a_tree_left_is_told_of_no_file_where_none_is_its_to_lose_here() {
    // Nothing in the way: why stands alone, and main is taken in by
    // hand as before.
    let (repo, head, main) = tree("brought-hand-clear", "ours", "theirs");
    let (clear, _) = brought(&repo, &head, &main, [true, false]);
    let _ = fs::remove_dir_all(&repo);
    // A tree at another commit: the merge its writer makes isn't one
    // of this tree as it stands.
    let (repo, head, main) = in_the_way_of("brought-hand-elsewhere");
    git_in(&repo, &["reset", "-q", "--hard", "HEAD~1"]);
    let back = git_in(&repo, &["rev-parse", "HEAD"]);
    let (elsewhere, _) = brought(&repo, &head, &main, [false, false]);
    let _ = fs::remove_dir_all(&repo);
    // An asker that moves nothing on a writer's word is told nothing.
    let (repo, at, onto) = in_the_way_of("brought-hand-leaves");
    let (quiet, _) = brought(&repo, &at, &onto, [false, true]);
    let _ = fs::remove_dir_all(&repo);
    assert_eq!(
        [clear, elsewhere, quiet],
        [
            Brought::Left(Some(format!(
                "{ONLY}a run goes in this tree, or merge-net's own run at this head \
                 goes on or didn't pass"
            ))),
            Brought::Left(Some(format!(
                "{ONLY}this tree is at {}, not {}",
                short(&back),
                short(&head)
            ))),
            Brought::Left(None),
        ],
        "a tree left with nothing in the merge's way, one at another commit, or one \
         whose asker is told nothing, was told of a file in the way"
    );
}
