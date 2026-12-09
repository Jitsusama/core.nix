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
                      where git ignores the file: move what is named away or commit it, \
                      then ask merge-net ready again, which names any other that stands \
                      there, before main is taken in by hand";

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
        takes: true,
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
    // A merge that can't be weighed, as of a main git doesn't hold:
    // why is said with that, and main is still theirs to take in.
    let (repo, head, _) = in_the_way_of("brought-hand-unweighed");
    let (unweighed, _) = brought(&repo, &head, &"1".repeat(40), [true, false]);
    let _ = fs::remove_dir_all(&repo);
    // An asker that moves nothing on a writer's word is told nothing.
    let (repo, at, onto) = in_the_way_of("brought-hand-leaves");
    let (quiet, _) = brought(&repo, &at, &onto, [false, true]);
    let _ = fs::remove_dir_all(&repo);
    assert_eq!(
        [clear, quiet],
        [
            Brought::Left(Some(format!(
                "{ONLY}a run goes in this tree, or merge-net's own run at this head \
                 goes on or didn't pass"
            ))),
            Brought::Left(None),
        ],
        "a tree left with nothing in the merge's way, or one whose asker is told \
         nothing, was told of a file in the way"
    );
    let Brought::Left(Some(said)) = unweighed else {
        panic!("a tree left whose merge couldn't be weighed wasn't left: {unweighed:?}");
    };
    let begins = format!(
        "{ONLY}a run goes in this tree, or merge-net's own run at this head goes on or \
         didn't pass; merge-net couldn't weigh the merge of origin's main here, so it \
         takes main in for no one here: "
    );
    assert!(
        said.starts_with(&begins)
            && said.ends_with(", so whether a merge by hand writes over a file here isn't known"),
        "a way that couldn't be read under a tree left wasn't said after why: {said}"
    );
}

#[test]
fn a_tree_at_another_commit_is_told_what_stands_there_and_is_left() {
    // Main adds what the commit asked of holds too, so merging main
    // into that commit writes `theirs` alone, and into the tree's own
    // head, a commit back, `ours` as well, where an ignored file is,
    // and four files more than a line names.
    let (repo, head, _) = tree("brought-hand-elsewhere", "ours", "theirs");
    let more = ["p", "q", "r", "s"];
    let gained: Vec<(&str, &str)> = std::iter::once(("ours", "ours\n"))
        .chain(more.map(|name| (name, "main's\n")))
        .collect();
    let main = main_gains(&repo, &[], &gained);
    git_in(&repo, &["reset", "-q", "--hard", "HEAD~1"]);
    let back = git_in(&repo, &["rev-parse", "HEAD"]);
    write(&repo, "ours", "nobody's\n");
    for name in more {
        write(&repo, name, "nobody's\n");
    }
    ignore(&repo, "ours\np\nq\nr\ns\n");
    let (did, _) = brought(&repo, &head, &main, [false, false]);
    let kept = fs::read_to_string(repo.join("ours")).unwrap_or_default();
    let _ = fs::remove_dir_all(&repo);
    assert_eq!(
        (did, kept.as_str()),
        (
            Brought::Left(Some(format!(
                "{ONLY}this tree is at {}, not {}; and a merge of origin's main into \
                 this tree as it stands would write over ours, p, q and 2 more, which \
                 isn't committed, without a word where git ignores the file: before \
                 main is taken in here, move what is named away or commit it, then ask \
                 merge-net ready of {} here again, which names any other that stands \
                 there",
                short(&back),
                short(&head),
                short(&head)
            ))),
            "nobody's\n"
        ),
        "a tree at another commit wasn't read for the merge of its own head, was \
         kept from being told how the head asked of takes main in, or wasn't sent to \
         ask again for the files a line doesn't name"
    );
}
