//! The cases of a join's word: which text is one, what a folder's is
//! held to in git, and what the commit made of it is.

use std::fs;
use std::path::{Path, PathBuf};

use super::*;
use crate::tests::{commit, git_in, scratch};

/// A whole name of no object.
const NAMED: &str = "19d3faf735635eaed94dbe97c44b0450d4a92668";

/// Commits `text` as `file` in `repo`, with whatever else is staged,
/// and gives the commit: the file `w` that [`commit`] writes is left
/// as it was, so two sides made so share no change.
fn laid(repo: &Path, file: &str, text: &str) -> String {
    fs::create_dir_all(repo.join(file).parent().unwrap()).unwrap();
    fs::write(repo.join(file), text).unwrap();
    git_in(repo, &["add", file]);
    git_in(repo, &["commit", "-qm", "w"]);
    git_in(repo, &["rev-parse", "HEAD"])
}

/// A repository whose main moved one file of `harness/` and whose
/// head, cut before that, moved another: the repository, the commit
/// the head left main at, the head and main.
fn parted(name: &str) -> (PathBuf, [String; 3]) {
    let repo = scratch(name);
    fs::write(repo.join("w"), "").unwrap();
    git_in(&repo, &["add", "w"]);
    laid(&repo, "harness/mains.ts", "a\n");
    let left = laid(&repo, "harness/heads.ts", "a\n");
    git_in(&repo, &["checkout", "-q", "-b", "topic"]);
    let head = laid(&repo, "harness/heads.ts", "b\n");
    git_in(&repo, &["checkout", "-q", "main"]);
    let main = laid(&repo, "harness/mains.ts", "b\n");
    (repo, [left, head, main])
}

/// A folder of this case's own, named for `case`, holding `text` as
/// a join's word where there is any.
fn folder(case: &str, text: Option<&str>) -> PathBuf {
    let folder = std::env::temp_dir().join(format!(
        "merge-net-joins-word-{case}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    if let Some(text) = text {
        fs::write(folder.join(FILE), text).unwrap();
    }
    folder
}

/// A join's word, as the run writes it of these three.
fn word(main: &str, head: &str, tree: &str) -> String {
    format!("main {main}\nhead {head}\ntree {tree}\n")
}

/// The tree git makes of `main` and `head` in `repo`.
fn tree_of(repo: &Path, main: &str, head: &str) -> String {
    let said = git_in(repo, &["merge-tree", "--write-tree", main, head]);
    said.lines().next().unwrap().to_owned()
}

/// What `text`, left in a folder of `case`'s, is read as for `head`
/// on `main` in `repo`.
fn asked(
    case: &str,
    repo: &Path,
    text: Option<&str>,
    head: &str,
    main: &str,
) -> Result<Option<Join>, String> {
    let folder = folder(case, text);
    let said = left_in(repo, &folder, head, main);
    fs::remove_dir_all(&folder).unwrap();
    said
}

#[test]
fn only_the_three_lines_a_run_writes_are_a_joins_word() {
    let good = word(NAMED, NAMED, NAMED);
    assert_eq!(
        read(&good),
        Some([NAMED, NAMED, NAMED]),
        "the three lines a run writes weren't read as a join's word"
    );
    let upper = NAMED.to_uppercase();
    for wrong in [
        String::new(),
        good.trim_end().to_owned(),
        format!("{good}\n"),
        format!("{good}rc=0\n"),
        format!("head {NAMED}\nmain {NAMED}\ntree {NAMED}\n"),
        format!("main {NAMED}\nhead {NAMED}\n"),
        word(&NAMED[..39], NAMED, NAMED),
        word(NAMED, &upper, NAMED),
        word(NAMED, NAMED, &format!("{NAMED} ")),
        good.replace('\n', "\r\n"),
        format!(" {good}"),
    ] {
        assert_eq!(
            read(&wrong),
            None,
            "{wrong:?} was read as a join's word, which a run writes no such"
        );
    }
}

#[test]
fn a_folder_with_no_word_of_a_join_names_none() {
    let (repo, [_, head, main]) = parted("join-none");
    let said = asked("none", &repo, None, &head, &main);
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(said, Ok(None), "a folder with no word of a join named one");
}

#[test]
fn a_join_git_makes_is_the_commit_a_run_made_of_it() {
    let (repo, [_, head, main]) = parted("join-made");
    let tree = tree_of(&repo, &main, &head);
    let text = word(&main, &head, &tree);
    let said = [
        asked("made-a", &repo, Some(&text), &head, &main),
        asked("made-b", &repo, Some(&text), &head, &main),
    ];
    let made = said[0].as_ref().unwrap().as_ref().unwrap().commit.clone();
    let shape = git_in(
        &repo,
        &[
            "log",
            "-1",
            "--format=%T %P %an <%ae> %at %cn <%ce> %ct %s",
            &made,
        ],
    );
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        said[0], said[1],
        "a join made twice of the same three bore two names"
    );
    assert_eq!(
        said[0],
        Ok(Some(Join {
            main: main.clone(),
            commit: made.clone()
        })),
        "a join git makes wasn't named over its main"
    );
    assert_eq!(
        shape,
        format!(
            "{tree} {main} {head} hgate-run <hgate-run@localhost> 0 hgate-run \
             <hgate-run@localhost> 0 what git makes of main and the head"
        ),
        "the commit made of a join isn't the one a run makes of it: its tree, its \
         parents in order, who made it and when, and what it says"
    );
}

#[test]
fn a_join_over_an_older_main_stands_where_what_lands_is_what_it_made() {
    let (repo, [_, head, older]) = parted("join-older");
    let tree = tree_of(&repo, &older, &head);
    let text = word(&older, &head, &tree);
    let main = commit(&repo, "d");
    let said = asked("older", &repo, Some(&text), &head, &main);
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        said.as_ref()
            .is_ok_and(|join| join.as_ref().is_some_and(|join| join.main == older)),
        "a join over a main origin's has moved past, with what lands the same either \
         way, wasn't named over the main it was made with: {said:?}"
    );
}

#[test]
fn a_word_git_does_not_make_here_is_no_join_of_the_heads() {
    let (repo, [left, head, main]) = parted("join-wrong");
    let tree = tree_of(&repo, &main, &head);
    let heads = git_in(&repo, &["rev-parse", &format!("{head}^{{tree}}")]);
    git_in(&repo, &["checkout", "-q", "-b", "aside", &left]);
    let aside = commit(&repo, "e");
    git_in(&repo, &["checkout", "-q", "-b", "clash", &left]);
    let clash = laid(&repo, "harness/mains.ts", "c\n");
    let clashing = git_in(&repo, &["rev-parse", &format!("{clash}^{{tree}}")]);
    git_in(&repo, &["checkout", "-q", "main"]);
    let cases = [
        ("shape", "rc=0\n".to_owned(), &head, "isn't the three lines"),
        (
            "other",
            word(&main, &aside, &tree),
            &head,
            "which isn't the one asked about",
        ),
        (
            "off",
            word(&aside, &head, &tree),
            &head,
            "which is none of origin's main's first parents",
        ),
        (
            "holds",
            word(&main, &left, &tree),
            &left,
            "which holds the head already",
        ),
        ("tree", word(&main, &head, &heads), &head, "and git makes"),
        (
            "clash",
            word(&main, &clash, &clashing),
            &clash,
            "the two conflict",
        ),
    ];
    let said: Vec<_> = cases
        .iter()
        .map(|(case, text, head, _)| asked(case, &repo, Some(text), head, &main))
        .collect();
    fs::remove_dir_all(&repo).unwrap();
    for (said, (case, _, _, of)) in said.iter().zip(&cases) {
        assert!(
            said.as_ref().is_err_and(|why| why.contains(of)),
            "the case {case} should hear «{of}», and heard: {said:?}"
        );
    }
}

#[test]
fn a_join_main_has_since_moved_a_file_of_is_laid_again() {
    let (repo, [_, head, older]) = parted("join-moved");
    let tree = tree_of(&repo, &older, &head);
    let text = word(&older, &head, &tree);
    let main = laid(&repo, "harness/heads.ts", "c\n");
    let said = asked("moved", &repo, Some(&text), &head, &main);
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        said.as_ref()
            .is_err_and(|why| why.contains("lay the gate again at a join with origin's main")),
        "a join made before main moved a file of the head's wasn't told to be laid \
         again: {said:?}"
    );
}
