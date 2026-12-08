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

/// Main's commit once it has, in `repo`, lost each of `removes` and
/// gained each of `writes`, a file and its words, with the head's
/// branch checked out again.
fn main_gains(repo: &Path, removes: &[&str], writes: &[(&str, &str)]) -> String {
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
fn write(repo: &Path, file: &str, words: &str) {
    let at = repo.join(file);
    fs::create_dir_all(at.parent().unwrap()).unwrap();
    fs::write(at, words).unwrap();
}

/// Has git ignore each of `files` in `repo`, by no file it tracks.
fn ignore(repo: &Path, files: &str) {
    write(repo, ".git/info/exclude", files);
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
                    ["rev-list", "--parents", "--max-count=1", "HEAD"],
                    "the head a merge left wasn't asked with each of its parents"
                );
                said.clone()
            },
            &commit,
            &main,
        )
    };
    let another = Err(
        "this tree's head isn't the merge of aaaaaaaaaaaa and bbbbbbbbbbbb \
                       that makes"
            .to_owned(),
    );
    assert_eq!(
        [
            read(Ok(format!("{new} {commit} {main}"))),
            read(Ok(format!("{new} {main} {commit}"))),
            read(Ok(format!("{new} {commit}"))),
            read(Ok(format!("{new} {commit} {main} {new}"))),
            read(Ok(String::new())),
            read(Err("HEAD names\nnothing".to_owned())),
        ],
        [
            Ok(new.clone()),
            another.clone(),
            another.clone(),
            another.clone(),
            another,
            Err("this tree's head couldn't be read after it (HEAD names nothing)".to_owned()),
        ],
        "a head that is the merge of the commit asked of and main wasn't given, or \
         one with other parents, a third or none was, or a head git couldn't read \
         was said as another"
    );
}

#[test]
fn a_head_that_isnt_the_merge_starts_no_run_and_is_all_that_is_said() {
    let (commit, main) = ("a".repeat(40), "b".repeat(40));
    let asked = Asked {
        folder: Path::new("/nowhere"),
        commit: &commit,
        main: &main,
        going: false,
        leaves: false,
    };
    let ran = RefCell::new(0);
    let came = [Ok(format!("{main} {commit}")), Err("no head".to_owned())].map(|said| {
        moved(&|_| said.clone(), &asked, "head", &|| Ok(()), &|_| {
            *ran.borrow_mut() += 1;
            (true, None)
        })
    });
    let stuck = |amiss: &str| {
        Brought::Stuck(format!(
            "merge-net merged origin's main in here, and {amiss}, so it starts no run: \
             read git log here before anything else is done in this tree"
        ))
    };
    assert_eq!(
        came,
        [
            stuck(
                "this tree's head isn't the merge of aaaaaaaaaaaa and bbbbbbbbbbbb that \
                 makes"
            ),
            stuck("this tree's head couldn't be read after it (no head)"),
        ],
        "a tree whose head after the merge isn't that merge, or can't be read, wasn't \
         said so as the last thing said"
    );
    assert_eq!(
        ran.into_inner(),
        0,
        "a run was started at a head that isn't the merge of the commit asked of and \
         main"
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
fn tried(repo: &Path, head: &str, main: &str, file: &str) -> (Brought, [String; 3]) {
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
fn a_merge_git_cant_finish_is_taken_back_and_the_tree_left_as_it_was() {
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
    let status = |repo: &Path| git_in(repo, &["status", "--porcelain"]);
    let before = status(&repo);
    let (did, ran) = brought(&repo, &head, &main, [false, false]);
    let after = [
        git_in(&repo, &["rev-parse", "HEAD"]),
        repo.join(".git/MERGE_HEAD").exists().to_string(),
        status(&repo),
    ];
    let _ = fs::remove_dir_all(&repo);
    assert_eq!(
        after,
        [head, "false".to_owned(), before],
        "a tree git couldn't finish the merge in wasn't left at its head, with no \
         merge under way and nothing changed"
    );
    let Brought::Left(Some(said)) = did else {
        panic!("a merge git couldn't finish wasn't said as the tree left: {did:?}");
    };
    let begins = "merge-net couldn't take origin's main in here itself, and left this \
                  tree as it was: git merge of ";
    assert!(
        said.starts_with(begins),
        "a merge git couldn't finish wasn't said as taken back, with git's words: {said}"
    );
    assert_eq!(
        ran,
        Vec::<String>::new(),
        "a run was started where main wasn't taken in"
    );
}

/// What a writer is told where the merge would write over `file`.
fn in_the_way(file: &str) -> Brought {
    Brought::Left(Some(format!(
        "merge-net takes origin's main in itself only where the merge writes over no \
         file that isn't committed, and it would over {file} in this tree: move it away \
         or commit it before main is taken in, since git writes over a file it ignores \
         without a word"
    )))
}

#[test]
fn a_file_not_committed_where_main_adds_one_keeps_the_tree_from_being_moved() {
    // A file of nobody's stands where main's would land: one git
    // would refuse to write over, and one it ignores and would
    // write over without a word.
    let (way, stood, main) = tree("brought-way", "ours", "theirs");
    let (ignored, kept, onto) = tree("brought-ignored", "ours", "theirs");
    write(&way, "theirs", "nobody's\n");
    write(&ignored, "theirs", "nobody's\n");
    ignore(&ignored, "theirs\n");
    let came = [
        tried(&way, &stood, &main, "theirs"),
        tried(&ignored, &kept, &onto, "theirs"),
    ];
    let left = |head: String| {
        (
            in_the_way("theirs"),
            [head, "false".to_owned(), "nobody's\n".to_owned()],
        )
    };
    assert_eq!(
        came,
        [left(stood), left(kept)],
        "a tree holding a file that isn't committed where main adds one, ignored or \
         not, had main taken in, or the file written over, or its writer wasn't told \
         the file"
    );
}

#[test]
fn a_file_not_committed_where_the_merge_makes_a_folder_keeps_the_tree_from_being_moved() {
    // Main adds a file under a folder, where the tree holds an
    // ignored file of that folder's name, which git would remove.
    let (leading, led, _) = tree("brought-leading", "ours", "theirs");
    let adds = main_gains(&leading, &[], &[("out/x", "x\n")]);
    write(&leading, "out", "nobody's\n");
    ignore(&leading, "out\n");
    // Main makes a file of a folder the head holds, where the tree
    // keeps an ignored file in that folder.
    let (folder, _, _) = tree("brought-folder", "ours", "theirs");
    let held = main_gains(&folder, &[], &[("d/a", "a\n")]);
    git_in(&folder, &["merge", "-q", "--no-edit", &held]);
    let within = git_in(&folder, &["rev-parse", "HEAD"]);
    let files = main_gains(&folder, &["d"], &[("d", "a file now\n")]);
    write(&folder, "d/b", "nobody's\n");
    ignore(&folder, "d/b\n");
    let came = [
        tried(&leading, &led, &adds, "out"),
        tried(&folder, &within, &files, "d/b"),
    ];
    let left = |file: &str, head: String| {
        (
            in_the_way(file),
            [head, "false".to_owned(), "nobody's\n".to_owned()],
        )
    };
    assert_eq!(
        came,
        [left("out", led), left("d/b", within)],
        "a tree holding an ignored file where the merge makes a folder, or in a \
         folder the merge makes a file, had main taken in, or the file removed, or its \
         writer wasn't told the file"
    );
}

#[test]
fn a_file_the_head_stopped_tracking_that_main_moved_keeps_the_tree_from_being_moved() {
    // The head keeps its own copy of a file it no longer commits,
    // and main has since changed the file: the merge clashes, and
    // git leaves main's file in the tree, over the copy.
    let (repo, _, _) = tree("brought-dropped", "ours", "theirs");
    let main = main_gains(&repo, &[], &[("first", "main's\n")]);
    git_in(&repo, &["rm", "-q", "--cached", "first"]);
    git_in(&repo, &["commit", "-qm", "first is kept and not committed"]);
    let head = git_in(&repo, &["rev-parse", "HEAD"]);
    write(&repo, "first", "nobody's\n");
    ignore(&repo, "first\n");
    assert_eq!(
        tried(&repo, &head, &main, "first"),
        (
            in_the_way("first"),
            [head, "false".to_owned(), "nobody's\n".to_owned()],
        ),
        "a tree holding its own copy of a file the head stopped committing and main \
         has changed had the copy written over, or its writer wasn't told the file \
         before the clash"
    );
}

#[test]
fn files_not_committed_out_of_the_merges_way_keep_no_tree_from_being_moved() {
    // Main makes a folder of a file the head commits, and adds a
    // file in a folder the tree holds uncommitted files in, beside
    // them; an ignored file stands elsewhere.
    let (repo, head, _) = tree("brought-through", "ours", "theirs");
    let main = main_gains(
        &repo,
        &["first"],
        &[("first/x", "x\n"), ("notes/theirs", "theirs\n")],
    );
    write(&repo, "notes/mine", "nobody's\n");
    write(&repo, "elsewhere", "nobody's\n");
    ignore(&repo, "elsewhere\n");
    let (did, ran) = brought(&repo, &head, &main, [false, false]);
    let read = |file: &str| fs::read_to_string(repo.join(file)).unwrap_or_default();
    let holds = [
        git_in(&repo, &["log", "-1", "--format=%P"]),
        read("first/x"),
        read("notes/theirs"),
        read("notes/mine"),
        read("elsewhere"),
    ];
    let new = git_in(&repo, &["rev-parse", "HEAD"]);
    let _ = fs::remove_dir_all(&repo);
    assert!(
        matches!(did, Brought::Taken { .. }),
        "a tree whose uncommitted files stand out of the merge's way was left: {did:?}"
    );
    assert_eq!(
        holds,
        [
            format!("{head} {main}"),
            "x\n".to_owned(),
            "theirs\n".to_owned(),
            "nobody's\n".to_owned(),
            "nobody's\n".to_owned(),
        ],
        "main wasn't taken in where a file the head commits stands where main makes a \
         folder and uncommitted files stand beside what main adds, or one of those \
         files was lost"
    );
    assert_eq!(
        ran,
        [new],
        "the run wasn't started at the head that took main in"
    );
}

#[test]
fn a_tree_git_cant_say_what_stands_in_is_left() {
    let folder = std::env::temp_dir().join(format!("merge-net-clear-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    write(&folder, "out/x", "");
    let asks = RefCell::new(Vec::new());
    let silent = |arguments: &[&str]| {
        asks.borrow_mut().push(arguments.join(" "));
        Err("git is\ngone".to_owned())
    };
    let came = [
        clear(
            &silent,
            &folder,
            &["absent/z".to_owned(), "out/y".to_owned()],
        ),
        clear(&silent, &folder, &["out/x".to_owned()]),
    ];
    // A name too long for the filesystem to look up, which isn't
    // the same as nothing standing there.
    let unread = clear(&silent, &folder, &["x".repeat(4000)]);
    let _ = fs::remove_dir_all(&folder);
    assert!(
        unread.as_ref().is_err_and(|said| said.starts_with(
            "merge-net couldn't read what stands where the merge of origin's main \
             writes, so it takes main in for no one here: xxxx"
        )),
        "a place the filesystem couldn't look up was taken as holding nothing: {unread:?}"
    );
    assert_eq!(
        came,
        [
            Ok(()),
            Err(
                "merge-net couldn't read what stands where the merge of origin's main \
                 writes, so it takes main in for no one here: git is gone"
                    .to_owned()
            ),
        ],
        "a tree with nothing where the merge writes wasn't clear, or one git couldn't \
         say what stands in was"
    );
    assert_eq!(
        asks.into_inner(),
        ["--literal-pathspecs ls-files -z --others -- out/x"],
        "git wasn't asked only of what stands where the merge writes, for every file \
         there it doesn't track, ignored or not"
    );
}
