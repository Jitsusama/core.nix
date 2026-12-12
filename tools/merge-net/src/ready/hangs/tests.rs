//! The cases of a path taken away and what still names it: each in a
//! repository of its own, a head and a main parted from one base and
//! merged by git as `ready` merges them.

use std::fs;
use std::path::{Path, PathBuf};

use super::*;
use crate::tests::{git_in, scratch};

/// Five lines, the second and the last as given: a head and a main
/// that each change one of the two merge with no conflict.
fn lines(second: &str, last: &str) -> String {
    format!("one\n{second}\nthree\nfour\n{last}\n")
}

/// Writes each of `files`, its folders made, in `repo`.
fn lay(repo: &Path, files: &[(&str, &str)]) {
    for (file, text) in files {
        let path = repo.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
}

/// Commits everything in `repo` as it stands, and gives the commit.
fn committed(repo: &Path) -> String {
    git_in(repo, &["add", "-A"]);
    git_in(repo, &["commit", "-qm", "w"]);
    git_in(repo, &["rev-parse", "HEAD"])
}

/// A repository named for `case` holding `base`, then a head made by
/// `heads` and a main made by `mains`, each from that base: the
/// repository, the main and the head.
fn parted(
    case: &str,
    base: &[(&str, &str)],
    heads: &dyn Fn(&Path),
    mains: &dyn Fn(&Path),
) -> (PathBuf, String, String) {
    let repo = scratch(&format!("hangs-{case}"));
    lay(&repo, base);
    let base = committed(&repo);
    heads(&repo);
    let head = committed(&repo);
    git_in(&repo, &["checkout", "-q", &base]);
    mains(&repo);
    let main = committed(&repo);
    (repo, main, head)
}

/// What [`unnamed`] says of the head and main [`parted`] made, by the
/// tree git merges them into, the repository removed after.
fn read((repo, main, head): (PathBuf, String, String)) -> Result<usize, String> {
    let merged = crate::earlier::merged_tree(&repo, &main, &head);
    assert!(merged.is_some(), "git didn't merge the head onto main");
    let said = unnamed(&repo, &main, &head, merged.as_deref());
    fs::remove_dir_all(&repo).unwrap();
    said
}

// The head takes `gone` away and mends the line of `list` that named
// it; main moves another line of `list`, which so names the path at
// main and at the base, and no longer once merged.
#[test]
fn a_file_the_head_mended_names_the_path_no_longer_once_merged() {
    let said = read(parted(
        "mended",
        &[("list", &lines("reads gone", "five")), ("gone", "a\n")],
        &|repo| {
            fs::remove_file(repo.join("gone")).unwrap();
            lay(repo, &[("list", &lines("reads new", "five"))]);
        },
        &|repo| lay(repo, &[("list", &lines("reads gone", "main's"))]),
    ));
    assert_eq!(
        said,
        Ok(1),
        "a pass was ended over a path its own head had stopped naming, or the one path \
         taken away wasn't counted"
    );
}

#[test]
fn a_file_main_added_that_names_the_path_ends_the_say_and_is_named() {
    let said = read(parted(
        "added",
        &[("list", "a\n"), ("gone", "a\n")],
        &|repo| fs::remove_file(repo.join("gone")).unwrap(),
        &|repo| lay(repo, &[("fresh", "reads gone too\n")]),
    ));
    assert_eq!(
        said,
        Err(
            "fresh, as it lands with what origin's main has moved, names gone, which the \
             change took away"
                .to_owned()
        ),
        "a name main added for a path the head took away was left hanging, or not said"
    );
}

// The head renames the list and takes the script away; main adds a
// line naming the script to the list under its old name, and git
// lays that line in the list where the head put it.
#[test]
fn a_file_main_moved_is_read_where_the_heads_rename_lands_it() {
    let said = read(parted(
        "renamed",
        &[("a/list", &lines("two", "five")), ("a/old.sh", "a\n")],
        &|repo| {
            git_in(repo, &["mv", "a/list", "a/lists"]);
            fs::remove_file(repo.join("a/old.sh")).unwrap();
        },
        &|repo| lay(repo, &[("a/list", &lines("two", "runs ./old.sh"))]),
    ));
    assert_eq!(
        said,
        Err(
            "a/lists, as it lands with what origin's main has moved, names a/old.sh, \
             which the change took away"
                .to_owned()
        ),
        "main's line was read under the name the head took away, where the merged tree \
         holds nothing"
    );
}

// Each is a way this tree's own files name another: a sibling
// folder's file through `../`, a folder as `./site`, a file beside
// the reader by its bare name, and one further down with no `./`.
#[test]
fn a_path_is_found_from_the_readers_folder_up_down_bare_and_as_a_folder() {
    let named = |case: &str, gone: &[&str], reader: &str, text: &str| {
        let base: Vec<(&str, &str)> = gone.iter().map(|&path| (path, "a\n")).collect();
        read(parted(
            case,
            &[&base[..], &[("kept", "a\n")]].concat(),
            &|repo| {
                for path in gone {
                    fs::remove_file(repo.join(path)).unwrap();
                }
            },
            &|repo| lay(repo, &[(reader, text)]),
        ))
        .err()
        .map(|why| why.split(" names ").nth(1).unwrap_or_default().to_owned())
    };
    let whose = |path: &str| Some(format!("{path}, which the change took away"));
    let site = ["m/x/site/index.html", "m/x/site/site.css"];
    assert_eq!(
        (
            named(
                "up",
                &["m/q/Ago.js"],
                "m/p/checks.nix",
                "cp ${../q/Ago.js}\n"
            ),
            named("folder", &site, "m/x/checks.nix", "src = ./site;\n"),
            named(
                "bare",
                &["t/old.txt"],
                "t/read.rs",
                "include_str!(\"old.txt\")\n"
            ),
            named(
                "down",
                &["t/data/old.txt"],
                "t/read.rs",
                "\"data/old.txt\"\n"
            ),
            named("word", &site, "m/x/notes.md", "the site is drawn\n"),
            named("far", &["m/q/Ago.js"], "m/p/checks.nix", "cp ${./Ago.js}\n"),
        ),
        (
            whose("m/q/Ago.js"),
            whose("m/x/site"),
            whose("t/old.txt"),
            whose("t/data/old.txt"),
            None,
            None,
        ),
        "in turn: a path named up through `../`, a folder left empty named as `./site`, \
         a file named bare beside its reader and one named further down weren't each \
         found; a folder's bare name, a word, was; a file of the same name in the \
         reader's own folder was taken for one in another"
    );
}

#[test]
fn nothing_taken_away_ends_nothing_and_whatever_git_doesnt_say_ends_the_say() {
    let (repo, main, head) = parted(
        "unsaid",
        &[("list", "a\n"), ("gone", "a\n")],
        &|repo| fs::remove_file(repo.join("gone")).unwrap(),
        &|repo| lay(repo, &[("fresh", "reads another\n")]),
    );
    let merged = crate::earlier::merged_tree(&repo, &main, &head);
    let stands = unnamed(&repo, &main, &head, merged.as_deref());
    let no_tree = unnamed(&repo, &main, &head, None);
    // Main took nothing away, so asked the other way about there is
    // nothing to name, with a tree or without.
    let none_gone = unnamed(&repo, &head, &main, None);
    let blob = git_in(&repo, &["rev-parse", &format!("{main}:fresh")]);
    fs::remove_file(repo.join(".git/objects").join(&blob[..2]).join(&blob[2..])).unwrap();
    let unshown = unnamed(&repo, &main, &head, merged.as_deref());
    let unknown = unnamed(
        &repo,
        &main,
        "0000000000000000000000000000000000000000",
        None,
    );
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        (stands, none_gone),
        (Ok(1), Ok(0)),
        "a head whose taken path nothing names, or one that took nothing away, was ended"
    );
    for (said, of) in [
        (no_tree, "git made no tree of its merge"),
        (
            unshown,
            "fresh is taken as naming a path the change took away",
        ),
        (unknown, "git didn't say what the change took away"),
    ] {
        assert!(
            said.as_ref().is_err_and(|why| why.contains(of)),
            "the say wasn't ended, as {of}: {said:?}"
        );
    }
}
