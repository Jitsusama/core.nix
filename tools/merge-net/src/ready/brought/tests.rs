//! The cases of taking main in, each in a repository of its own where
//! git itself is what is asked.

use super::*;
use crate::ready::merged::tests::apart;
use crate::tests::git_in;
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;

/// A tree named for `name` on the branch `head`, whose one commit
/// adds `ours` on a main that has since added `theirs`, with the
/// head's commit and main's. Its own config names who commits,
/// signs nothing and runs no hook, since the merge is made by the
/// git `ready` runs, which heeds its asker's config.
fn tree(name: &str, ours: &str, theirs: &str) -> (PathBuf, String, String) {
    let (repo, main, head) = apart(name, (theirs, "theirs\n"), (ours, "ours\n"));
    for [key, value] in [
        ["user.name", "t"],
        ["user.email", "t@t"],
        ["commit.gpgsign", "false"],
        ["core.hooksPath", "/dev/null"],
    ] {
        git_in(&repo, &["config", key, value]);
    }
    (repo, head, main)
}

/// What `bring` did in `repo` for `commit` behind `main`, where a
/// run is `going` or not and the asker `leaves` its tree or not,
/// with each head it started a run at.
fn brought(repo: &Path, commit: &str, main: &str, set: [bool; 2]) -> (Brought, Vec<String>) {
    let ran = RefCell::new(Vec::new());
    let asked = Asked {
        folder: repo,
        commit,
        main,
        going: set[0],
        leaves: set[1],
    };
    let did = bring(&asked, &|head| {
        ran.borrow_mut().push(head.to_owned());
        (true, Some("its run goes".to_owned()))
    });
    (did, ran.into_inner())
}

#[test]
fn main_is_taken_in_on_the_branch_of_a_tree_at_the_head_and_its_run_started_there() {
    let (repo, head, main) = tree("brought-taken", "ours", "theirs");
    let (did, ran) = brought(&repo, &head, &main, [false, false]);
    let new = git_in(&repo, &["rev-parse", "HEAD"]);
    let made = [
        git_in(&repo, &["log", "-1", "--format=%P"]),
        git_in(&repo, &["log", "-1", "--format=%s"]),
        git_in(&repo, &["symbolic-ref", "--short", "HEAD"]),
        git_in(&repo, &["status", "--porcelain"]),
        git_in(&repo, &["ls-files"]),
    ];
    let _ = fs::remove_dir_all(&repo);
    assert_eq!(
        made,
        [
            format!("{head} {main}"),
            format!("chore: take main in at {}", short(&main)),
            "head".to_owned(),
            String::new(),
            "first\nours\ntheirs".to_owned(),
        ],
        "main wasn't taken in by a merge of the head and main, on the head's branch, \
         that leaves the tree holding both and nothing uncommitted"
    );
    assert_eq!(
        ran,
        [new.as_str()],
        "the run wasn't started once, at the head that took main in"
    );
    assert_eq!(
        did,
        Brought::Taken {
            said: format!(
                "merge-net took origin's main, {}, in here itself, as {new} on head, a \
                 merge that isn't pushed: push head, and ask merge-net ready of {new} \
                 once its run has passed; each VM test merge-net needs names runs at \
                 {new} too, in another tree or here once that run has ended; its run \
                 goes",
                short(&main),
                new = short(&new)
            ),
            head: new,
            sent: true,
        },
        "a writer whose head had main taken in wasn't told the head it made, that it \
         isn't pushed, what to do next and that its run goes"
    );
}

#[test]
fn a_tree_that_isnt_as_it_was_after_a_failed_merge_is_said_with_what_it_was() {
    let (commit, main) = ("a".repeat(40), "b".repeat(40));
    let merging = ["rev-parse", "--quiet", "--verify", "MERGE_HEAD"];
    // Git as it answers where this ask's merge is under way and
    // taking it back fails; where none is and the head has moved;
    // where none is and a file is changed; and where a merge of
    // another commit is under way, which is asked nothing of.
    let held = |arguments: &[&str]| match arguments[0] {
        "merge" => Err("index.lock\nis held".to_owned()),
        _ => Ok("b".repeat(40)),
    };
    let moved = |arguments: &[&str]| match arguments[..] {
        ["rev-parse", "HEAD"] => Ok("d".repeat(40)),
        _ => Err("none".to_owned()),
    };
    let changed = |arguments: &[&str]| match arguments[0] {
        "rev-parse" if arguments == merging => Err("none".to_owned()),
        "rev-parse" => Ok("a".repeat(40)),
        "status" => Ok(" M first".to_owned()),
        _ => Err("asked what it shouldn't be".to_owned()),
    };
    let anothers = |arguments: &[&str]| match arguments[0] {
        "rev-parse" if arguments == merging => Ok("e".repeat(40)),
        "rev-parse" => Ok("a".repeat(40)),
        "status" => Ok(String::new()),
        _ => Err("another's merge was taken back".to_owned()),
    };
    let begins = "merge-net couldn't take origin's main in here itself, and this tree \
                  isn't as it was";
    let ends = "it was at aaaaaaaaaaaa with nothing uncommitted, and git status says \
                how it stands now; merge-net does nothing more here: git said no";
    let plain = Brought::Stuck(format!("{begins}: {ends}"));
    let both = (commit.as_str(), main.as_str());
    assert_eq!(
        [
            undone(&held, both, "git said no"),
            undone(&moved, both, "git said no"),
            undone(&changed, both, "git said no"),
            undone(&anothers, both, "git said no"),
        ],
        [
            Brought::Stuck(format!(
                "{begins}, as taking the merge back failed (index.lock is held): {ends}"
            )),
            plain.clone(),
            plain.clone(),
            plain,
        ],
        "a tree a failed merge left otherwise than it was wasn't said so, with why \
         taking it back failed and what the tree was, or a merge this ask didn't \
         begin was taken back"
    );
}

#[test]
fn the_head_a_merge_left_is_given_only_where_it_is_that_merge() {
    let (commit, main, new) = ("a".repeat(40), "b".repeat(40), "c".repeat(40));
    let read = |said: Result<String, String>| {
        made(
            &|arguments| {
                assert_eq!(
                    arguments,
                    ["rev-parse", "HEAD", "HEAD^1", "HEAD^2"],
                    "the head a merge left was asked of something a config can add \
                     words to"
                );
                said.clone()
            },
            &commit,
            &main,
        )
    };
    assert_eq!(
        [
            read(Ok(format!("{new}\n{commit}\n{main}"))),
            read(Ok(format!("{new}\n{main}\n{commit}"))),
            read(Ok(format!("{new}\n{commit}\n{new}"))),
            read(Ok(format!("{new}\n{commit}\n{main}\n{new}"))),
            read(Err("HEAD^2 names nothing".to_owned())),
        ],
        [Some(new.clone()), None, None, None, None],
        "a head that is the merge of the commit asked of and main wasn't given, or \
         one with other parents, or none, was"
    );
}

#[test]
fn a_gate_going_anywhere_in_the_tree_counts_as_going_in_it() {
    let gate = |pid, folder: &str| Gate {
        pid,
        ticks: 0,
        folder: PathBuf::from(folder),
    };
    let alive = |gate: &Gate| gate.pid != 3;
    let tree = Path::new("/t/tree");
    assert_eq!(
        [
            within(&[gate(1, "/t/tree/below/deeper")], tree, &alive),
            within(&[gate(2, "/t/tree")], tree, &alive),
            within(&[gate(1, "/t/tree-other"), gate(1, "/t")], tree, &alive),
            within(&[gate(3, "/t/tree/below")], tree, &alive),
        ],
        [true, true, false, false],
        "a gate going below the tree's top, or at it, wasn't counted as going in the \
         tree, or one beside it, above it or ended was"
    );
}

#[test]
fn what_is_said_before_a_merge_is_said_only_where_main_was_taken_in() {
    let taken = Brought::Taken {
        head: "new".to_owned(),
        sent: false,
        said: "main was taken in".to_owned(),
    };
    let left = Brought::Left(Some("the tree was left".to_owned()));
    let stuck = Brought::Stuck("the tree isn't as it was".to_owned());
    assert_eq!(
        [
            taken.after("it passed before"),
            left.clone().after("it passed before"),
            stuck.clone().after("it passed before"),
        ],
        [
            Brought::Taken {
                head: "new".to_owned(),
                sent: false,
                said: "it passed before; main was taken in".to_owned(),
            },
            left,
            stuck,
        ],
        "what stands before a merge's line wasn't said ahead of it, or was said of a \
         tree that was left or isn't as it was"
    );
}

#[test]
fn a_run_left_to_its_writer_is_said_with_the_head_that_took_main_in() {
    let (main, new) = ("b".repeat(40), "c".repeat(40));
    assert_eq!(
        taken(&main, "change", &new, None),
        "merge-net took origin's main, bbbbbbbbbbbb, in here itself, as cccccccccccc on \
         change, a merge that isn't pushed: push change, and ask merge-net ready of \
         cccccccccccc once its run has passed; each VM test merge-net needs names runs \
         at cccccccccccc too, in another tree or here once that run has ended; run \
         changed-checks at cccccccccccc, committed so it's sent, which builds only \
         what main moved",
        "a writer left to run the head that took main in wasn't told to, at that head"
    );
}

#[test]
fn a_tree_that_isnt_readys_to_move_is_left_as_it_is_and_no_run_started() {
    let (repo, head, main) = tree("brought-left", "ours", "theirs");
    let only = "merge-net takes origin's main in itself only in a tree at the head asked \
                of, on a branch of its own, asked from its top, with nothing \
                uncommitted, no merge under way and no run that speaks for the head, \
                and";
    let elsewhere = "f".repeat(40);
    let mut came = vec![
        brought(&repo, &head, &main, [false, true]),
        brought(&repo, &head, &main, [true, false]),
        brought(&repo, &elsewhere, &main, [false, false]),
    ];
    fs::write(repo.join("first"), "edited\n").unwrap();
    came.push(brought(&repo, &head, &main, [false, false]));
    git_in(&repo, &["checkout", "-q", "--", "first"]);
    fs::create_dir(repo.join("below")).unwrap();
    came.push(brought(&repo.join("below"), &head, &main, [false, false]));
    // A merge of the writer's own, begun and not yet committed.
    git_in(&repo, &["merge", "-q", "--no-ff", "--no-commit", &main]);
    came.push(brought(&repo, &head, &main, [false, false]));
    let theirs = repo.join(".git/MERGE_HEAD").exists();
    git_in(&repo, &["merge", "--abort"]);
    // A tag named as each branch is makes git's short name for the
    // branch another, which must pass for no other branch.
    git_in(&repo, &["switch", "-qc", "lock-follows/nixpkgs-0a1b2c3d"]);
    git_in(&repo, &["tag", "lock-follows/nixpkgs-0a1b2c3d"]);
    came.push(brought(&repo, &head, &main, [false, false]));
    git_in(&repo, &["tag", "main", &main]);
    git_in(&repo, &["switch", "-q", "main"]);
    came.push(brought(&repo, &main, &main, [false, false]));
    git_in(&repo, &["switch", "-q", "--detach", &head]);
    came.push(brought(&repo, &head, &main, [false, false]));
    let stands = [
        git_in(&repo, &["rev-parse", "HEAD"]),
        git_in(&repo, &["rev-parse", "refs/heads/head"]),
        git_in(&repo, &["rev-parse", "refs/heads/main"]),
        git_in(&repo, &["rev-list", "--all", "--merges", "--count"]),
    ];
    let _ = fs::remove_dir_all(&repo);
    let left = |what: &str| (Brought::Left(Some(format!("{only} {what}"))), Vec::new());
    assert_eq!(
        came,
        [
            (Brought::Left(None), Vec::new()),
            left(
                "a run goes in this tree, or merge-net's own run at this head goes on \
                 or didn't pass"
            ),
            left(&format!(
                "this tree is at {}, not ffffffffffff",
                short(&head)
            )),
            left("this tree holds changes not committed"),
            left("the ask was made below this tree's top"),
            left("a merge is under way in this tree"),
            (Brought::Left(None), Vec::new()),
            left("this tree is on main, which no change merges from"),
            left("this tree is on no branch"),
        ],
        "a tree whose asker leaves it, one a run goes in, one at another commit, one \
         with edits, one asked from below its top, one half merged, one on a branch \
         of lock-follows' or on main, or one on no branch had main taken in or a run \
         started, or its writer wasn't told which it was"
    );
    assert!(
        theirs,
        "the writer's own merge was taken back by an ask that left the tree"
    );
    assert_eq!(
        stands,
        [head.clone(), head, main, "0".to_owned()],
        "a tree left as it is was moved off its head, a branch of it was moved, or a \
         merge was made in it"
    );
}

#[test]
fn a_merge_git_cant_make_is_taken_back_and_the_tree_left_as_it_was() {
    // Both sides add the same file, which git can't merge.
    let (clash, clashed, onto) = tree("brought-clash", "w", "w");
    let (did, ran) = brought(&clash, &clashed, &onto, [false, false]);
    let after = [
        git_in(&clash, &["rev-parse", "HEAD"]),
        git_in(&clash, &["status", "--porcelain"]),
    ];
    let half = clash.join(".git/MERGE_HEAD").exists();
    let _ = fs::remove_dir_all(&clash);
    assert_eq!(
        after,
        [clashed, String::new()],
        "a tree git couldn't merge main into wasn't left at its head with nothing \
         changed"
    );
    assert!(!half, "a merge git couldn't make was left half made");
    let Brought::Left(Some(said)) = did else {
        panic!("a merge git couldn't make wasn't said as the tree left: {did:?}");
    };
    let begins = "merge-net couldn't take origin's main in here itself, and left this \
                  tree as it was: git merge of ";
    assert!(
        said.starts_with(begins) && said.contains("CONFLICT"),
        "a merge git couldn't make wasn't said as taken back, with git's own words of \
         the clash: {said}"
    );
    assert_eq!(
        ran,
        Vec::<String>::new(),
        "a run was started where main wasn't taken in"
    );
}

#[test]
fn a_file_not_committed_where_main_adds_one_keeps_the_tree_from_being_moved() {
    // A file of nobody's stands where main's would land: one git
    // would refuse to write over, and one it ignores and would
    // write over without a word.
    let (way, stood, main) = tree("brought-way", "ours", "theirs");
    let (ignored, kept, onto) = tree("brought-ignored", "ours", "theirs");
    fs::write(way.join("theirs"), "nobody's\n").unwrap();
    fs::write(ignored.join("theirs"), "nobody's\n").unwrap();
    fs::create_dir_all(ignored.join(".git/info")).unwrap();
    fs::write(ignored.join(".git/info/exclude"), "theirs\n").unwrap();
    let came = [
        brought(&way, &stood, &main, [false, false]),
        brought(&ignored, &kept, &onto, [false, false]),
    ];
    let after = [
        git_in(&way, &["rev-parse", "HEAD"]),
        fs::read_to_string(way.join("theirs")).unwrap_or_default(),
        git_in(&ignored, &["rev-parse", "HEAD"]),
        fs::read_to_string(ignored.join("theirs")).unwrap_or_default(),
        git_in(&ignored, &["status", "--porcelain"]),
    ];
    let _ = fs::remove_dir_all(&way);
    let _ = fs::remove_dir_all(&ignored);
    let left = (
        Brought::Left(Some(
            "merge-net takes origin's main in itself only where no file that isn't \
             committed stands where main adds one, and theirs does in this tree"
                .to_owned(),
        )),
        Vec::new(),
    );
    assert_eq!(
        came,
        [left.clone(), left],
        "a tree holding a file that isn't committed where main adds one, ignored or \
         not, had main taken in or a run started, or its writer wasn't told the file"
    );
    assert_eq!(
        after,
        [
            stood,
            "nobody's\n".to_owned(),
            kept,
            "nobody's\n".to_owned(),
            String::new(),
        ],
        "a tree left for a file in main's way was moved off its head, or the file \
         was written over"
    );
}
