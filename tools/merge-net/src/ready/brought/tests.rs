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
pub(in crate::ready::brought) fn tree(
    name: &str,
    ours: &str,
    theirs: &str,
) -> (PathBuf, String, String) {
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

/// Main's commit once it has, in `repo`, lost each of `removes` and
/// gained each of `writes`, a file and its words, with the head's
/// branch checked out again.
pub(in crate::ready::brought) fn main_gains(
    repo: &Path,
    removes: &[&str],
    writes: &[(&str, &str)],
) -> String {
    git_in(repo, &["checkout", "-q", "main"]);
    for file in removes {
        git_in(repo, &["rm", "-q", "-r", file]);
    }
    for (file, words) in writes {
        write(repo, file, words);
        git_in(repo, &["add", file]);
    }
    git_in(repo, &["commit", "-qm", "main moves"]);
    let main = git_in(repo, &["rev-parse", "HEAD"]);
    git_in(repo, &["checkout", "-q", "head"]);
    main
}

/// Writes `words` as `file` in `repo`, under folders made for it.
pub(in crate::ready::brought) fn write(repo: &Path, file: &str, words: &str) {
    let at = repo.join(file);
    fs::create_dir_all(at.parent().unwrap()).unwrap();
    fs::write(at, words).unwrap();
}

/// Has git ignore each of `files` in `repo`, by no file it tracks.
pub(in crate::ready::brought) fn ignore(repo: &Path, files: &str) {
    write(repo, ".git/info/exclude", files);
}

/// What `bring` did in `repo` for `commit` behind `main`, where a
/// run is `going` or not and the asker `leaves` its tree or not,
/// with each head it started a run at.
pub(in crate::ready::brought) fn brought(
    repo: &Path,
    commit: &str,
    main: &str,
    set: [bool; 2],
) -> (Brought, Vec<String>) {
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

/// Git as it answers of a tree whose head is forty of `head`, with
/// `dirty` for what isn't committed, and a merge under way or not.
fn answers(
    head: &'static str,
    dirty: &'static str,
    merging: bool,
) -> impl Fn(&[&str]) -> Result<String, String> {
    move |arguments| match arguments {
        ["rev-parse", "--quiet", "--verify", "MERGE_HEAD"] if merging => Ok("e".repeat(40)),
        ["rev-parse", "--quiet", "--verify", "MERGE_HEAD"] => Err("none".to_owned()),
        ["rev-parse", "HEAD"] => Ok(head.repeat(40)),
        ["status", "--porcelain", "--untracked-files=no"] => Ok(dirty.to_owned()),
        _ => Err("asked what it shouldn't be".to_owned()),
    }
}

#[test]
fn a_tree_is_said_as_it_was_after_a_refused_merge_only_where_it_is() {
    let commit = "a".repeat(40);
    let stuck = Brought::Stuck(
        "merge-net couldn't take origin's main in here itself, and this tree isn't as it \
         was: it was at aaaaaaaaaaaa with nothing uncommitted, and git status says how it \
         stands now; merge-net does nothing more here: git said no"
            .to_owned(),
    );
    let why = Unmade::Uncommitted("git said\nno".to_owned());
    let refused = Unmade::Unmoved("git said\nno".to_owned());
    assert_eq!(
        [
            undone(&answers("a", "", false), &commit, &why),
            undone(&answers("d", "", false), &commit, &why),
            undone(&answers("a", " M first", false), &commit, &why),
            undone(&answers("a", "", true), &commit, &why),
            undone(&answers("a", "", false), &commit, &refused),
            undone(&answers("d", "", false), &commit, &refused),
        ],
        [
            Brought::Left(Some(
                "merge-net couldn't take origin's main in here itself, and left this tree \
                 as it was: git said no"
                    .to_owned()
            )),
            stuck.clone(),
            stuck.clone(),
            stuck.clone(),
            Brought::Stuck(
                "merge-net couldn't take origin's main in here itself, and this tree's \
                 head and the files git tracks are as they were: git said no"
                    .to_owned()
            ),
            stuck,
        ],
        "a tree at its head with nothing changed wasn't said as left as it was, or one \
         whose head moved, that holds a change, or that is half merged was; or a move \
         git refused wasn't the last thing said, with what is known of the tree"
    );
}

#[test]
fn a_head_is_the_merge_only_where_git_reads_it_as_that_commit() {
    let new = "c".repeat(40);
    let read = |said: Result<String, String>| {
        made(
            &|arguments| {
                assert_eq!(
                    arguments,
                    ["rev-parse", "HEAD"],
                    "the head a merge left wasn't what was asked after"
                );
                said.clone()
            },
            &new,
        )
    };
    assert_eq!(
        [
            read(Ok(new.clone())),
            read(Ok("d".repeat(40))),
            read(Err("HEAD names\nnothing".to_owned())),
        ],
        [
            Ok(()),
            Err("this tree's head is dddddddddddd, not that merge".to_owned()),
            Err("this tree's head couldn't be read after it (HEAD names nothing)".to_owned()),
        ],
        "a head that is the merge this ask made wasn't passed, or another was, or a \
         head git couldn't read was said as another"
    );
}

#[test]
fn a_head_that_isnt_the_merge_starts_no_run_and_is_all_that_is_said() {
    let (commit, main, new) = ("a".repeat(40), "b".repeat(40), "c".repeat(40));
    let asked = Asked {
        folder: Path::new("/nowhere"),
        commit: &commit,
        main: &main,
        going: false,
        leaves: false,
    };
    let ran = RefCell::new(0);
    let run = |_: &str| {
        *ran.borrow_mut() += 1;
        (true, None)
    };
    let came = [
        moved(
            &answers("d", "", false),
            &asked,
            "head",
            &|| Ok(new.clone()),
            &run,
        ),
        moved(
            &|_| Err("no head".to_owned()),
            &asked,
            "head",
            &|| Ok(new.clone()),
            &run,
        ),
        moved(
            &answers("a", "", false),
            &asked,
            "head",
            &|| Err(Unmade::Uncommitted("git made nothing".to_owned())),
            &run,
        ),
        moved(
            &answers("a", "", false),
            &asked,
            "head",
            &|| Err(Unmade::Unmoved("git moved nothing".to_owned())),
            &run,
        ),
    ];
    let stuck = |amiss: &str| {
        Brought::Stuck(format!(
            "merge-net merged origin's main in here as cccccccccccc, and {amiss}, so it \
             starts no run: read git log here before anything else is done in this tree"
        ))
    };
    assert_eq!(
        came,
        [
            stuck("this tree's head is dddddddddddd, not that merge"),
            stuck("this tree's head couldn't be read after it (no head)"),
            Brought::Left(Some(
                "merge-net couldn't take origin's main in here itself, and left this tree \
                 as it was: git made nothing"
                    .to_owned()
            )),
            Brought::Stuck(
                "merge-net couldn't take origin's main in here itself, and this tree's \
                 head and the files git tracks are as they were: git moved nothing"
                    .to_owned()
            ),
        ],
        "a tree whose head after the merge isn't that merge, or can't be read, wasn't \
         said so as the last thing said, one git made no merge in wasn't said as left, \
         or one git refused to move wasn't told that alone"
    );
    assert_eq!(
        ran.into_inner(),
        0,
        "a run was started at a head that isn't the merge this ask made"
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
            left("a merge is under way in this tree, which is its writer's to finish or end"),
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

/// What `bring` did in `repo` for `head` behind `main`, with the
/// tree's head after, whether a merge was left under way, and what
/// `file` then held.
pub(in crate::ready::brought) fn tried(
    repo: &Path,
    head: &str,
    main: &str,
    file: &str,
) -> (Brought, [String; 3]) {
    let (did, ran) = brought(repo, head, main, [false, false]);
    assert_eq!(
        ran,
        Vec::<String>::new(),
        "a run was started where main wasn't taken in"
    );
    let after = [
        git_in(repo, &["rev-parse", "HEAD"]),
        repo.join(".git/MERGE_HEAD").exists().to_string(),
        fs::read_to_string(repo.join(file)).unwrap_or_default(),
    ];
    let _ = fs::remove_dir_all(repo);
    (did, after)
}

#[test]
fn a_merge_that_clashes_is_made_by_no_one_and_the_tree_never_touched() {
    // Both sides add the same file, which git can't merge.
    let (clash, clashed, onto) = tree("brought-clash", "w", "w");
    let (did, after) = tried(&clash, &clashed, &onto, "w");
    assert_eq!(
        did,
        Brought::Left(Some(
            "merge-net takes origin's main in itself only where git merges it with no \
             clash, and merging it here clashes in w"
                .to_owned()
        )),
        "a merge that clashes wasn't left to its writer, with the file it clashes in"
    );
    assert_eq!(
        after,
        [clashed, "false".to_owned(), "ours\n".to_owned()],
        "a tree whose merge with main clashes was moved off its head, left half \
         merged, or had its file written with the clash's marks"
    );
}

#[test]
fn a_merge_git_cant_commit_leaves_the_tree_as_it_was() {
    // A signer that fails, as one with no terminal to ask at does,
    // whatever kind of key the asker's own config signs with.
    let (repo, head, main) = tree("brought-signer", "ours", "theirs");
    for [key, value] in [
        ["commit.gpgsign", "true"],
        ["gpg.format", "openpgp"],
        ["gpg.program", "false"],
    ] {
        git_in(&repo, &["config", key, value]);
    }
    let (did, after) = tried(&repo, &head, &main, "ours");
    assert_eq!(
        after,
        [head, "false".to_owned(), "ours\n".to_owned()],
        "a tree git couldn't commit the merge in wasn't left at its head, with no \
         merge under way"
    );
    let Brought::Left(Some(said)) = did else {
        panic!("a merge git couldn't commit wasn't said as the tree left: {did:?}");
    };
    let begins = "merge-net couldn't take origin's main in here itself, and left this \
                  tree as it was: git couldn't commit the merge of ";
    assert!(
        said.starts_with(begins) && said.contains("sign"),
        "a merge git couldn't commit wasn't said as that, with git's words: {said}"
    );
}

#[test]
fn no_setting_of_the_askers_makes_another_merge_of_it() {
    // Each, heeded, makes a merge that keeps none of main; the
    // branch's name holds what an option on the command line is cut
    // at.
    for (name, key) in [
        ("brought-steered", "branch.he=ad.mergeOptions"),
        ("brought-strategy", "pull.twohead"),
    ] {
        let (repo, head, main) = tree(name, "ours", "theirs");
        git_in(&repo, &["branch", "-m", "he=ad"]);
        let steers = key
            .strip_prefix("pull.")
            .map_or("--no-ff -s ours", |_| "ours");
        git_in(&repo, &["config", key, steers]);
        let (did, ran) = brought(&repo, &head, &main, [false, false]);
        let new = git_in(&repo, &["rev-parse", "HEAD"]);
        let made = [
            git_in(&repo, &["log", "-1", "--format=%P"]),
            git_in(&repo, &["ls-files"]),
            git_in(&repo, &["status", "--porcelain"]),
        ];
        let _ = fs::remove_dir_all(&repo);
        assert_eq!(
            made,
            [
                format!("{head} {main}"),
                "first\nours\ntheirs".to_owned(),
                String::new(),
            ],
            "{key} made another merge than the one weighed, or left the tree holding \
             less than both sides"
        );
        assert!(
            matches!(did, Brought::Taken { .. }),
            "a tree that sets {key} didn't have main taken in: {did:?}"
        );
        assert_eq!(
            ran,
            [new],
            "the run wasn't started at the head that took main in, under {key}"
        );
    }
}

#[test]
fn a_move_git_refuses_over_a_file_is_the_last_thing_said_and_the_file_kept() {
    // A file that wasn't there when the tree was read, as one made
    // between the reading and the move: the move is asked directly.
    let (repo, head, main) = tree("brought-gap", "ours", "theirs");
    let Ok(merge) = weighed(&repo, &head, &main) else {
        panic!("git couldn't weigh a merge that clashes nowhere");
    };
    write(&repo, "theirs", "nobody's\n");
    ignore(&repo, "theirs\n");
    let asked = Asked {
        folder: &repo,
        commit: &head,
        main: &main,
        going: false,
        leaves: false,
    };
    let ran = RefCell::new(0);
    let did = moved(
        &|arguments| crate::git_at(&repo, arguments),
        &asked,
        "head",
        &|| merged(&asked, "head", &merge.tree),
        &|_| {
            *ran.borrow_mut() += 1;
            (true, None)
        },
    );
    let after = [
        git_in(&repo, &["rev-parse", "HEAD"]),
        fs::read_to_string(repo.join("theirs")).unwrap_or_default(),
        git_in(&repo, &["status", "--porcelain"]),
    ];
    let _ = fs::remove_dir_all(&repo);
    let Brought::Stuck(said) = did else {
        panic!("a move git refused wasn't the last thing said: {did:?}");
    };
    let begins = "merge-net couldn't take origin's main in here itself, and this tree's \
                  head and the files git tracks are as they were: git made the merge of ";
    assert!(
        said.starts_with(begins)
            && said.contains("wouldn't move this tree to it")
            && said.contains("ask merge-net ready again")
            && said.contains("theirs"),
        "a move git refused over a file wasn't said as that, with git's words of the \
         file and what to do about it: {said}"
    );
    assert_eq!(
        (after, ran.into_inner()),
        ([head, "nobody's\n".to_owned(), String::new()], 0),
        "a move git refused left the tree off its head, the ignored file written \
         over or something uncommitted, or a run was started"
    );
}

#[test]
fn a_tree_that_verifies_what_it_merges_or_cant_say_what_it_signs_is_left() {
    let (strict, at, onto) = tree("brought-verifies", "ours", "theirs");
    git_in(&strict, &["config", "merge.verifySignatures", "true"]);
    let (did, after) = tried(&strict, &at, &onto, "ours");
    assert_eq!(
        (did, after),
        (
            Brought::Left(Some(
                "merge-net takes origin's main in itself only where git isn't set to \
                 verify what it merges, and merge.verifySignatures is set in this tree, \
                 which the merge made here would pass in main's place"
                    .to_owned()
            )),
            [at, "false".to_owned(), "ours\n".to_owned()]
        ),
        "a tree that has git verify what it merges had main taken in, or wasn't told why"
    );
    let (unsure, head, main) = tree("brought-unsure", "ours", "theirs");
    git_in(&unsure, &["config", "commit.gpgsign", "perhaps"]);
    let (did, after) = tried(&unsure, &head, &main, "ours");
    assert_eq!(
        after,
        [head, "false".to_owned(), "ours\n".to_owned()],
        "a tree whose signing git couldn't read had main taken in"
    );
    let Brought::Left(Some(said)) = did else {
        panic!("a tree whose signing git couldn't read wasn't said as left: {did:?}");
    };
    assert!(
        said.contains("left this tree as it was: git couldn't say whether commits are signed")
            && said.contains("perhaps"),
        "a signing setting git couldn't read wasn't said with git's words: {said}"
    );
}

#[test]
fn a_head_that_slipped_back_is_moved_nowhere_and_the_merge_is_of_the_commit_asked() {
    let (repo, head, main) = tree("brought-slipped", "ours", "theirs");
    // The head goes back to the commit before, as its writer's hand
    // does between the tree being read and the merge.
    git_in(&repo, &["reset", "-q", "--hard", "HEAD~1"]);
    let back = git_in(&repo, &["rev-parse", "HEAD"]);
    let Ok(merge) = weighed(&repo, &head, &main) else {
        panic!("git couldn't weigh a merge that clashes nowhere");
    };
    let holds = git_in(&repo, &["ls-tree", "--name-only", &merge.tree]);
    let asked = Asked {
        folder: &repo,
        commit: &head,
        main: &main,
        going: false,
        leaves: false,
    };
    let did = merged(&asked, "head", &merge.tree);
    let after = git_in(&repo, &["rev-parse", "HEAD"]);
    let _ = fs::remove_dir_all(&repo);
    assert_eq!(
        (holds.as_str(), merge.writes),
        ("first\nours\ntheirs", vec![PathBuf::from("theirs")]),
        "the merge weighed wasn't of the commit asked of and main, whatever the \
         tree's head had become"
    );
    assert_eq!(
        (did, after),
        (
            Err(Unmade::Uncommitted(format!(
                "this tree's head moved to {} while the merge was weighed",
                short(&back)
            ))),
            back
        ),
        "a head that slipped back was carried forward to the merge, or wasn't said"
    );
}
