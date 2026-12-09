//! Cases of a weighing kept as its build passes (`ready/weighed.rs`),
//! the build `weighed_by`'s own, as an ask's is.

use std::cell::RefCell;
use std::fs;
use std::process::ExitCode;

use super::tests::{add, apart, lacking, stand_in};
use super::*;
use crate::ready::weighed::asked_at;
use crate::tests::git_in;

/// What each ask answered, and how many checks each build was asked
/// for, of `head` asked at each of `mains` in turn in the repository
/// at `repo`, its weighing kept under `root`: `build` answers each,
/// told whether it is the first ask's.
fn built_at(
    (root, repo): (&Path, &Path),
    head: &str,
    mains: &[&str],
    build: &dyn Fn(bool) -> Result<(), Unbuilt>,
) -> (Vec<ExitCode>, Vec<usize>) {
    let counts = RefCell::new(Vec::new());
    let named = ["one".to_owned()];
    let answers = asked_at((root, repo), head, mains, &named, &|main, named| {
        let weighed = weighed_by(repo, head, main, named, &|_, checks| {
            counts.borrow_mut().push(checks.len());
            build(main == mains[0])
        });
        if weighed.is_ok() {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        }
    });
    (answers, counts.into_inner())
}

#[test]
fn a_head_weighed_at_one_main_is_weighed_by_the_whole_tree_alone_at_one_that_moved_apart() {
    let (repo, main, head) = apart("kept-joined", ("m", "main's\n"), ("h", "the head's\n"));
    git_in(&repo, &["checkout", "-q", "main"]);
    let apart_from = add(&repo, "notes.md", "nothing a check reads\n");
    let reaching = add(&repo, "flake.lock", "what every check reads\n");
    let root = repo.join(".git").join("state");
    let mains = [main.as_str(), &apart_from, &reaching, &reaching];
    let (_, built) = built_at((&root, &repo), &head, &mains, &|_| Ok(()));
    fs::remove_dir_all(&repo).unwrap();
    let all = checks().len();
    assert_eq!(
        built,
        [all + 1, all, all + 1, all],
        "the check a pass named wasn't built where the head was first weighed, was built \
         again at a main that moved apart, wasn't at one that moved a lock, or was at \
         that main once weighed there"
    );
}

// 9 December: an ask weighed its checks twice, as another writer's
// merge to files it moved landed while the first weighing ran.
#[test]
fn a_weighing_just_kept_is_heard_through_a_landing_git_merges_that_no_build_compiles() {
    let all = checks().len();
    // What both moved, what main's landing put there, what each ask
    // built and whether the second said yes.
    let landings = [
        (
            "kept-through",
            "h.qml",
            "both's\n",
            vec![all + 1, all],
            true,
        ),
        (
            "kept-tied",
            "h.rs",
            "both's\n",
            vec![all + 1, all + 1],
            true,
        ),
        ("kept-clash", "h.qml", "main's\n", vec![all + 1], false),
    ];
    for (name, file, mains_words, builds, yes) in landings {
        let (repo, main, head) = apart(name, ("m", "main's\n"), (file, "both's\n"));
        git_in(&repo, &["checkout", "-q", "main"]);
        let landed = add(&repo, file, mains_words);
        let root = repo.join(".git").join("state");
        let mains = [main.as_str(), &landed];
        let (answers, built) = built_at((&root, &repo), &head, &mains, &|_| Ok(()));
        fs::remove_dir_all(&repo).unwrap();
        assert_eq!(
            built, builds,
            "{name}: a weighing just kept wasn't heard through a landing on {file}, or \
             was through one a build compiles or git can't merge"
        );
        assert_eq!(
            format!("{:?}", answers[1]) == format!("{:?}", ExitCode::SUCCESS),
            yes,
            "{name}: the ask after the landing on {file} answered otherwise"
        );
    }
}

#[test]
fn a_build_that_fails_keeps_no_weighing_nor_does_a_head_let_by_on_mains_own_red() {
    let failing = [
        Ended::Stopped,
        // At the merge and at main alike, so the head is let by with
        // main's red named: its named check never passed.
        Ended::Builder(7),
    ];
    let mut came = Vec::new();
    for (at, ended) in failing.into_iter().enumerate() {
        let name = format!("kept-failed-{at}");
        let (repo, main, head) = apart(&name, ("m", "main's\n"), ("h", "the head's\n"));
        let root = repo.join(".git").join("state");
        let red = || Unbuilt {
            said: "red".to_owned(),
            ended,
        };
        let build = |first: bool| if first { Err(red()) } else { Ok(()) };
        git_in(&repo, &["checkout", "-q", "main"]);
        let apart_from = add(&repo, "notes.md", "nothing a check reads\n");
        let (answers, counts) = built_at((&root, &repo), &head, &[&main, &apart_from], &build);
        fs::remove_dir_all(&repo).unwrap();
        came.push((answers[0] == ExitCode::SUCCESS, counts.last().copied()));
    }
    let whole = Some(checks().len() + 1);
    assert_eq!(
        came,
        [(false, whole), (true, whole)],
        "a head whose build was stopped was let by, or one that failed as main's does \
         wasn't; or the check a pass named wasn't built at the next main after either: \
         a weighing that didn't pass was kept"
    );
}

// The check comes back at a later main by a nix file moving, which
// ends no weighing's say, and nothing has built it over main's moves.
#[test]
fn a_weighing_whose_merge_lacked_a_check_it_named_is_not_kept() {
    let (repo, main, head) = apart("kept-lacked", ("m", "main's\n"), ("h", "the head's\n"));
    git_in(&repo, &["checkout", "-q", "main"]);
    let apart_from = add(&repo, "notes.md", "nothing a check reads\n");
    let root = repo.join(".git").join("state");
    let script = format!(
        "case \"$*\" in *linux.one*) echo \"{}\" >&2; exit 1;; esac",
        lacking("one")
    );
    let build = |_| {
        built(
            &|_| stand_in(&script),
            "/a/checkout",
            "abc",
            &["one", "two"],
        )
    };
    let (answers, counts) = built_at((&root, &repo), &head, &[&main, &apart_from], &build);
    fs::remove_dir_all(&repo).unwrap();
    let whole = checks().len() + 1;
    assert_eq!(
        (answers[0] == ExitCode::SUCCESS, counts),
        (true, vec![whole, whole]),
        "a head whose merge lacked a named check wasn't let by, or its weighing was kept \
         and the check not asked for again at a main that moved apart"
    );
}
