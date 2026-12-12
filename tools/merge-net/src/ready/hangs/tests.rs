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

/// What [`unnamed`] says of the head and main [`parted`] made, the
/// head's pass its own, by the tree git merges them into, the
/// repository removed after.
fn read((repo, main, head): (PathBuf, String, String)) -> Result<usize, String> {
    let merged = crate::earlier::merged_tree(&repo, &main, &head);
    assert!(merged.is_some(), "git didn't merge the head onto main");
    let said = unnamed(&repo, &main, (&head, &head), merged.as_deref());
    fs::remove_dir_all(&repo).unwrap();
    said
}

/// The path [`unnamed`] says is still named, or nothing where it says
/// none is: of a head that takes each of `gone` away, leaving each of
/// `kept`, while main adds `reader` holding `text`.
fn named(case: &str, gone: &[&str], kept: &[&str], reader: &str, text: &str) -> String {
    let base: Vec<(&str, &str)> = gone.iter().chain(kept).map(|&path| (path, "a\n")).collect();
    read(parted(
        case,
        &base,
        &|repo| {
            for path in gone {
                fs::remove_file(repo.join(path)).unwrap();
            }
        },
        &|repo| lay(repo, &[(reader, text)]),
    ))
    .err()
    .map(|why| why.split(" names ").nth(1).unwrap_or_default().to_owned())
    .unwrap_or_default()
}

/// What [`named`] gives where `path` is said still named.
fn whose(path: &str) -> String {
    format!("{path}, which the change took away")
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
        // One before it that names nothing: the read goes on past it.
        &|repo| {
            lay(
                repo,
                &[("afore", "reads none\n"), ("fresh", "reads gone too\n")],
            );
        },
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
        named(case, gone, &["kept"], reader, text)
    };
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
            String::new(),
            String::new(),
        ),
        "in turn: a path named up through `../`, a folder left empty named as `./site`, \
         a file named bare beside its reader and one named further down weren't each \
         found; a folder's bare name, a word, was; a file of the same name in the \
         reader's own folder was taken for one in another"
    );
}

// Each is a name that is no path: a folder Nix reads as its
// `default.nix`, a QML type and a Python module, named by a file
// beside it. A folder that keeps a file is named by `./site` still,
// and takes nothing with it.
#[test]
fn a_folder_stands_for_its_default_and_a_stem_for_a_type_or_module_beside_it() {
    let mark = "q/PixelMark.qml";
    let module = "t/desktop_session.py";
    assert_eq!(
        (
            named(
                "default",
                &["m/x/default.nix"],
                &["m/x/refs.nix"],
                "m/home.nix",
                "import ./x {\n"
            ),
            named(
                "type",
                &[mark],
                &["kept"],
                "q/Launcher.qml",
                "PixelMark {\n"
            ),
            named(
                "module",
                &[module],
                &["kept"],
                "t/a.py",
                "from desktop_session import a\n"
            ),
            named(
                "elsewhere",
                &[mark],
                &["kept"],
                "r/Launcher.qml",
                "PixelMark {\n"
            ),
            named(
                "source",
                &["t/old.rs"],
                &["kept"],
                "t/main.rs",
                "mod old;\n"
            ),
            named(
                "stays",
                &["m/x/site/index.html"],
                &["m/x/site/site.css"],
                "m/x/checks.nix",
                "src = ./site;\n"
            ),
        ),
        (
            whose("m/x/default.nix"),
            whose(mark),
            whose(module),
            String::new(),
            String::new(),
            String::new()
        ),
        "in turn: a folder named for the `default.nix` taken from it, a QML type and a \
         Python module named by a file beside it weren't each found; a type named from \
         another folder, a Rust file's stem, or a folder that keeps a file, was"
    );
}

#[test]
fn a_folder_is_left_empty_where_the_merged_tree_keeps_none_of_it_and_so_is_each_over_it() {
    let owned =
        |paths: &[&str]| -> Vec<String> { paths.iter().map(|&path| path.to_owned()).collect() };
    let gone = owned(&["a/b/c/x", "a/b/d/y", "k/z", "top"]);
    assert_eq!(
        (
            folders_gone(&gone, &owned(&["a", "a/b", "a/b/d", "k"])),
            folders_gone(&gone, &owned(&["a"])),
            folders_gone(&gone, &[]),
        ),
        (
            owned(&["a/b/c"]),
            owned(&["a/b", "a/b/c", "a/b/d", "k"]),
            owned(&["a", "a/b", "a/b/c", "a/b/d", "k"]),
        ),
        "a folder the merged tree keeps was taken as left empty, or one over an emptied \
         folder that is empty too wasn't"
    );
}

// The pass is an earlier commit's: the head is the same change made
// again over a main that had by then added a file naming the path.
// That file is in the head's own tree, and no run saw it.
#[test]
fn what_main_moved_before_the_head_was_made_again_is_read_from_the_commit_that_passed() {
    let repo = scratch("hangs-remade");
    lay(&repo, &[("list", "a\n"), ("gone", "a\n")]);
    let base = committed(&repo);
    fs::remove_file(repo.join("gone")).unwrap();
    let passed = committed(&repo);
    git_in(&repo, &["checkout", "-q", &base]);
    lay(&repo, &[("fresh", "reads gone\n")]);
    let older = committed(&repo);
    fs::remove_file(repo.join("gone")).unwrap();
    let head = committed(&repo);
    git_in(&repo, &["checkout", "-q", &older]);
    lay(&repo, &[("other", "a\n")]);
    let main = committed(&repo);
    let merged = crate::earlier::merged_tree(&repo, &main, &head);
    let by_the_pass = unnamed(&repo, &main, (&head, &passed), merged.as_deref());
    let by_the_head = unnamed(&repo, &main, (&head, &head), merged.as_deref());
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        (by_the_pass, by_the_head),
        (
            Err(
                "fresh, as it lands with what origin's main has moved, names gone, which \
                 the change took away"
                    .to_owned()
            ),
            Ok(1),
        ),
        "a file main added before the head was made again, which its pass never saw, \
         wasn't read; or one a pass at the head itself saw was"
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
    let none = "0000000000000000000000000000000000000000";
    let own = (head.as_str(), head.as_str());
    let stands = unnamed(&repo, &main, own, merged.as_deref());
    let no_tree = unnamed(&repo, &main, own, None);
    let no_such_tree = unnamed(&repo, &main, own, Some(none));
    let no_such_pass = unnamed(&repo, &main, (&head, none), merged.as_deref());
    // Main took nothing away, so asked the other way about there is
    // nothing to name, with a tree or without.
    let none_gone = unnamed(&repo, &head, (&main, &main), None);
    let blob = git_in(&repo, &["rev-parse", &format!("{main}:fresh")]);
    fs::remove_file(repo.join(".git/objects").join(&blob[..2]).join(&blob[2..])).unwrap();
    let unshown = unnamed(&repo, &main, own, merged.as_deref());
    let unknown = unnamed(&repo, &main, (none, none), None);
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        (stands, none_gone),
        (Ok(1), Ok(0)),
        "a head whose taken path nothing names, or one that took nothing away, was ended"
    );
    for (said, of) in [
        (no_tree, "git made no tree of its merge"),
        (no_such_tree, "git diff"),
        (no_such_pass, "git diff"),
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
