//! The cases of what stands in a merge's way, each in a repository of
//! its own where git itself is what is asked.

use super::*;
use crate::ready::brought::Brought;
use crate::ready::brought::tests::{brought, ignore, main_gains, tree, tried, write};
use crate::tests::git_in;
use std::cell::RefCell;
use std::fs;

/// What a writer is told where the merge would write over `files`,
/// with what follows where it clashes too.
fn told(files: &str, clashes: &str) -> Brought {
    Brought::Stuck(format!(
        "merge-net takes origin's main in itself only where the merge writes over no \
         file that isn't committed, and it would over {files} in this tree: move what \
         is named away or commit it, then ask merge-net ready again; a merge by hand \
         before that loses it, since git writes over a file it ignores without a \
         word{clashes}"
    ))
}

/// A tree left at `head`, with no merge under way and its writer's
/// file as it was.
fn kept(head: String) -> [String; 3] {
    [head, "false".to_owned(), "nobody's\n".to_owned()]
}

#[test]
fn a_file_not_committed_where_main_adds_one_keeps_the_tree_from_being_moved() {
    // A file of nobody's stands where main's would land: one git
    // would refuse to write over, and one it ignores and would
    // write over without a word.
    let (way, stood, main) = tree("brought-way", "ours", "theirs");
    let (ignored, under, onto) = tree("brought-ignored", "ours", "theirs");
    write(&way, "theirs", "nobody's\n");
    write(&ignored, "theirs", "nobody's\n");
    ignore(&ignored, "theirs\n");
    let came = [
        tried(&way, &stood, &main, "theirs"),
        tried(&ignored, &under, &onto, "theirs"),
    ];
    assert_eq!(
        came,
        [
            (told("theirs", ""), kept(stood)),
            (told("theirs", ""), kept(under)),
        ],
        "a tree holding a file that isn't committed where main adds one, ignored or \
         not, had main taken in, or the file written over, or its writer wasn't told \
         the file as the last thing said"
    );
}

#[test]
fn a_file_not_committed_where_the_merge_makes_a_folder_keeps_the_tree_from_being_moved() {
    // Main adds a file under a folder, where the tree holds an
    // ignored file of that folder's name, which git would remove.
    let (leading, led, _) = tree("brought-leading", "ours", "theirs");
    let adds = main_gains(&leading, &[], &[("out/x", "x\n"), ("out/y", "y\n")]);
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
    assert_eq!(
        came,
        [
            (told("out", ""), kept(led)),
            (told("d/b", ""), kept(within))
        ],
        "a tree holding an ignored file where the merge makes a folder, or in a \
         folder the merge makes a file, had main taken in, or the file removed, or its \
         writer wasn't told the file, once"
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
            told(
                "first",
                "; the merge clashes too in first, so main is then taken in by hand"
            ),
            kept(head),
        ),
        "a tree holding its own copy of a file the head stopped committing and main \
         has changed had the copy written over, or its writer wasn't told the file \
         and the clash"
    );
}

#[test]
fn a_file_git_names_neither_way_keeps_the_tree_from_being_moved() {
    // A checkout nested in the tree, under a folder git ignores:
    // git lists no file in it, tracked or not, and a merge writes
    // over one all the same.
    let (repo, head, _) = tree("brought-nested", "ours", "theirs");
    let main = main_gains(&repo, &[], &[("v/dep/x", "main's\n")]);
    ignore(&repo, "v/\n");
    fs::create_dir_all(repo.join("v/dep")).unwrap();
    git_in(&repo.join("v/dep"), &["init", "-q"]);
    write(&repo, "v/dep/x", "nobody's\n");
    assert_eq!(
        tried(&repo, &head, &main, "v/dep/x"),
        (told("v/dep/x", ""), kept(head)),
        "a tree holding a file git names neither as committed nor as not, where \
         main adds one, had main taken in or the file written over"
    );
}

#[test]
fn each_file_in_the_way_is_named_up_to_a_few_and_the_rest_counted() {
    let (repo, head, _) = tree("brought-several", "ours", "theirs");
    let files = ["w1", "w2", "w3", "w4", "w5"];
    let main = main_gains(&repo, &[], &files.map(|file| (file, "main's\n")));
    for file in files {
        write(&repo, file, "nobody's\n");
    }
    ignore(&repo, "w*\n");
    assert_eq!(
        tried(&repo, &head, &main, "w5"),
        (told("w1, w2, w3 and 2 more", ""), kept(head)),
        "a tree holding several files where main adds them wasn't told the first \
         few and how many more"
    );
}

#[test]
fn files_not_committed_out_of_the_merges_way_keep_no_tree_from_being_moved() {
    // Main makes a folder of a file the head commits, adds a file
    // in a folder the tree holds uncommitted files in, beside them,
    // and adds a file where the tree holds an empty folder, under a
    // name that would match another file were it read as a pattern;
    // an ignored file stands elsewhere.
    let (repo, head, _) = tree("brought-through", "ours", "theirs");
    let main = main_gains(
        &repo,
        &["first"],
        &[
            ("first/x", "x\n"),
            ("notes/theirs", "theirs\n"),
            ("q*", "starred\n"),
        ],
    );
    write(&repo, "notes/mine", "nobody's\n");
    write(&repo, "elsewhere", "nobody's\n");
    write(&repo, "qx", "nobody's\n");
    fs::create_dir(repo.join("q*")).unwrap();
    ignore(&repo, "elsewhere\n");
    let (did, ran) = brought(&repo, &head, &main, [false, false]);
    let read = |file: &str| fs::read_to_string(repo.join(file)).unwrap_or_default();
    let holds = [
        git_in(&repo, &["log", "-1", "--format=%P"]),
        read("first/x"),
        read("notes/theirs"),
        read("q*"),
        read("notes/mine"),
        read("elsewhere"),
        read("qx"),
    ];
    let new = git_in(&repo, &["rev-parse", "HEAD"]);
    let _ = fs::remove_dir_all(&repo);
    assert!(
        matches!(did, Brought::Taken { .. }),
        "a tree whose uncommitted files stand out of the merge's way was left: {did:?}"
    );
    let mine = "nobody's\n".to_owned();
    assert_eq!(
        holds,
        [
            format!("{head} {main}"),
            "x\n".to_owned(),
            "theirs\n".to_owned(),
            "starred\n".to_owned(),
            mine.clone(),
            mine.clone(),
            mine,
        ],
        "main wasn't taken in where a file the head commits stands where main makes a \
         folder, uncommitted files stand beside what main adds and an empty folder \
         stands where main adds a file, or one of those files was lost"
    );
    assert_eq!(
        ran,
        [new],
        "the run wasn't started at the head that took main in"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn a_name_that_isnt_text_keeps_a_tree_from_being_moved_only_where_something_stands_there() {
    use std::os::unix::ffi::OsStrExt;
    let (repo, head, _) = tree("brought-bytes", "ours", "theirs");
    let odd = repo.join(std::ffi::OsStr::from_bytes(b"caf\xe9"));
    git_in(&repo, &["checkout", "-q", "main"]);
    fs::write(&odd, "main's\n").unwrap();
    git_in(&repo, &["add", "-A"]);
    git_in(&repo, &["commit", "-qm", "a name that isn't text"]);
    let main = git_in(&repo, &["rev-parse", "HEAD"]);
    git_in(&repo, &["checkout", "-q", "topic"]);
    // Something of nobody's stands there, which git can't be asked
    // of by a name that isn't text.
    fs::write(&odd, "nobody's\n").unwrap();
    let (stood, ran) = brought(&repo, &head, &main, [false, false]);
    let stays = [
        git_in(&repo, &["rev-parse", "HEAD"]),
        fs::read_to_string(&odd).unwrap_or_default(),
    ];
    fs::remove_file(&odd).unwrap();
    let (did, _) = brought(&repo, &head, &main, [false, false]);
    let parents = git_in(&repo, &["log", "-1", "--format=%P"]);
    let _ = fs::remove_dir_all(&repo);
    assert_eq!(
        stood,
        told("caf\u{fffd}", ""),
        "a file in the way under a name that isn't text wasn't the last thing said, \
         named as nearly as text can, or its writer was sent to a merge by hand"
    );
    assert_eq!(
        (stays, ran),
        (
            [head.clone(), "nobody's\n".to_owned()],
            Vec::<String>::new()
        ),
        "a tree holding a file in the way under a name that isn't text was moved, the \
         file written over, or a run started"
    );
    assert!(
        matches!(did, Brought::Taken { .. }) && parents == format!("{head} {main}"),
        "a file main adds under a name that isn't text, where nothing stands, kept \
         main from being taken in: {did:?}"
    );
}

#[test]
fn a_link_not_committed_on_the_way_to_what_main_adds_keeps_the_tree_from_being_moved() {
    // Main adds a file in a folder; the tree holds a link under the
    // folder's name, to a folder of its writer's own.
    let (repo, head, _) = tree("brought-linked", "ours", "theirs");
    let main = main_gains(&repo, &[], &[("d/f", "main's\n")]);
    write(&repo, "kept/f", "nobody's\n");
    ignore(&repo, "kept\n");
    std::os::unix::fs::symlink("kept", repo.join("d")).unwrap();
    let (did, after) = tried(&repo, &head, &main, "kept/f");
    assert_eq!(
        (did, after),
        (told("d", ""), kept(head)),
        "a link in the way of a folder main makes didn't keep the tree from being \
         moved, or what it leads to was written over"
    );
}

/// What `f` holds at a base, as a head rewrote its first line and
/// as main rewrote its last: the plain merge makes one file of them.
const APART: [&str; 3] = [
    "a\nb\nc\nd\ne\nf\ng\n",
    "A\nb\nc\nd\ne\nf\ng\n",
    "a\nb\nc\nd\ne\nf\nG\n",
];

/// A tree whose base holds `f` as the first of `words`, whose head
/// rewrote it as the second and laid `marks` as its `.gitattributes`,
/// and whose main rewrote it as the third: the repository, the head
/// and main.
fn rewritten(name: &str, marks: &str, words: [&str; 3]) -> (PathBuf, String, String) {
    let (repo, ..) = tree(name, "ours", "theirs");
    let base = main_gains(&repo, &[], &[("f", words[0])]);
    git_in(&repo, &["checkout", "-q", "-B", "topic", &base]);
    let main = main_gains(&repo, &[], &[("f", words[2])]);
    write(&repo, "f", words[1]);
    write(&repo, ".gitattributes", marks);
    git_in(&repo, &["add", "-A"]);
    git_in(&repo, &["commit", "-qm", "the head rewrites f"]);
    let head = git_in(&repo, &["rev-parse", "HEAD"]);
    (repo, head, main)
}

/// A tree left for `what` the merge made here wouldn't heed.
fn unheeded_as(what: &str) -> Brought {
    Brought::Left(Some(format!(
        "merge-net takes origin's main in itself only by the plain merge the host makes, \
         and {what}, which the merge made here wouldn't heed"
    )))
}

/// Whether `ready` took main in for the tree of [`rewritten`].
fn taken((repo, head, main): &(PathBuf, String, String)) -> bool {
    let did = brought(repo, head, main, [false, false]).0;
    let _ = fs::remove_dir_all(repo);
    matches!(did, Brought::Taken { .. })
}

// Councils 000061 (F2, F14, F21) and 000064 (F2, F6, F12, F20): the
// merge made here is committed on the writer's branch with no merge
// of the host's after it, so a tree that marks a file both moved to
// merge another way is left, where the plain merge would have been
// committed. A clash is told first, with its files, and a mark on a
// file only main moved costs nothing.
#[test]
fn a_tree_that_marks_a_file_both_moved_to_merge_another_way_is_left_to_its_writer() {
    let unmarked = taken(&rewritten("brought-unmarked", "", APART));
    let one_side = [APART[0], APART[0], APART[2]];
    let unshared = taken(&rewritten("brought-one-side", "f -merge\n", one_side));
    // By no line: the plain merge makes one file and the tree's own
    // git refuses the two.
    let (repo, head, main) = rewritten("brought-unmerged", "f -merge\n", APART);
    let refused = crate::gits::git()
        .arg("-C")
        .arg(&repo)
        .args(["merge-tree", "--write-tree", &head, &main])
        .output()
        .unwrap()
        .status
        .code();
    let clean = weighed(&repo, &head, &main).is_ok_and(|merge| merge.clash.is_none());
    let unmerged = tried(&repo, &head, &main, "f");
    assert_eq!(
        (refused, [unmarked, unshared, clean]),
        (Some(1), [true; 3]),
        "the tree's own git merges a file marked `-merge`, a tree that marks no file \
         both moved wasn't moved, or the plain merge clashes, so the case shows nothing"
    );
    let marked = "this tree marks f, which both moved, to merge another way (merge: unset)";
    assert_eq!(
        unmerged,
        (
            unheeded_as(marked),
            [head, "false".to_owned(), APART[1].to_owned()]
        ),
        "a tree that marks a file both moved to merge by no line had main taken in by \
         lines, or wasn't told which file and what its mark is"
    );
    // By a union of lines, where both rewrote one line: the tree's
    // own git makes one file and the plain merge clashes.
    let alike = [APART[0], APART[1], "B\nb\nc\nd\ne\nf\ng\n"];
    let (repo, head, main) = rewritten("brought-union", "f merge=union\n", alike);
    git_in(&repo, &["merge-tree", "--write-tree", &head, &main]);
    assert_eq!(
        tried(&repo, &head, &main, "f").0,
        Brought::Left(Some(
            "merge-net takes origin's main in itself only where git merges it with no \
             clash, and merging it here clashes in f"
                .to_owned()
        )),
        "a merge the tree marks for a driver wasn't weighed by the plain merge, which \
         clashes, or its writer wasn't told the file it clashes in"
    );
}

// Council 000064, F4, F10, F19 and F20: what the plain merge pins is
// read as the tree has it, with no merge made and no driver run,
// and a tree set otherwise is told the setting. One set to what is
// pinned, or to follow copies, is moved.
#[test]
fn a_tree_set_to_merge_another_way_than_the_plain_merge_is_left_and_told_the_setting() {
    let unfollowed = "merge.renames or diff.renames is false";
    for (key, set, said) in [
        ("merge.renames", "false", unfollowed),
        ("diff.renames", "false", unfollowed),
        ("merge.renormalize", "true", "merge.renormalize is true"),
        (
            "merge.directoryRenames",
            "true",
            "merge.directoryRenames is true",
        ),
        ("merge.default", "union", "merge.default is union"),
    ] {
        let (repo, head, main) = rewritten(&format!("brought-set-{key}"), "", APART);
        git_in(&repo, &["config", key, set]);
        assert_eq!(
            tried(&repo, &head, &main, "f"),
            (
                unheeded_as(&format!(
                    "this tree's git is set to merge another way ({said})"
                )),
                [head, "false".to_owned(), APART[1].to_owned()]
            ),
            "a tree whose {key} is {set} had main taken in by the plain merge, or wasn't \
             told the setting"
        );
    }
    for [key, set] in [
        ["merge.renames", "true"],
        ["diff.renames", "copies"],
        ["merge.renormalize", "false"],
        ["merge.directoryRenames", "conflict"],
        ["merge.default", "text"],
    ] {
        let made = rewritten(&format!("brought-pinned-{key}"), "", APART);
        git_in(&made.0, &["config", key, set]);
        assert!(
            taken(&made),
            "a tree whose {key} is {set}, as the plain merge pins it, wasn't moved"
        );
    }
}

// Council 000064, F7: the plain merge leaves line ends as they are
// whatever the tree's git is set to, so one that renormalizes, and
// so makes one file of the two, has the merge weighed as a clash.
#[test]
fn a_merge_is_weighed_with_line_ends_left_though_the_trees_git_renormalizes() {
    let ends = [
        "a\r\nb\r\nc\r\nd\r\n",
        "a\nb\nc\nd\n",
        "a\r\nb\r\nc\r\nD\r\n",
    ];
    let (repo, head, main) = rewritten("brought-line-ends", "", ends);
    for [key, set] in [["merge.renormalize", "true"], ["core.autocrlf", "input"]] {
        git_in(&repo, &["config", key, set]);
    }
    git_in(&repo, &["merge-tree", "--write-tree", &head, &main]);
    let clashes = weighed(&repo, &head, &main).is_ok_and(|merge| merge.clash.is_some());
    let _ = fs::remove_dir_all(&repo);
    assert!(
        clashes,
        "a merge was weighed with line ends made alike, as the tree's git is set to, \
         where the plain merge the host makes clashes"
    );
}

#[test]
fn a_merge_git_cant_weigh_is_made_by_no_one() {
    let (repo, head, _) = tree("brought-unweighed", "ours", "theirs");
    let (did, after) = tried(&repo, &head, &"f".repeat(40), "ours");
    assert_eq!(
        after,
        [head, "false".to_owned(), "ours\n".to_owned()],
        "a tree whose merge git couldn't weigh was moved"
    );
    let Brought::Left(Some(said)) = did else {
        panic!("a merge git couldn't weigh wasn't said as the tree left: {did:?}");
    };
    assert!(
        said.starts_with(
            "merge-net couldn't weigh the merge of origin's main here, so it takes \
             main in for no one here: "
        ),
        "a merge git couldn't weigh wasn't said as that: {said}"
    );
}

#[test]
fn only_what_git_names_as_committed_is_clear_where_something_stands() {
    let folder = std::env::temp_dir().join(format!("merge-net-clear-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    write(&folder, "out/x", "");
    let asks = RefCell::new(Vec::new());
    // Git that can't say, git that names nothing either way, and git
    // that names what stands as committed.
    let silent = |arguments: &[&str]| {
        asks.borrow_mut().push(arguments.join(" "));
        Err("git is\ngone".to_owned())
    };
    let neither = |_: &[&str]| Ok(String::new());
    let ours = |arguments: &[&str]| {
        Ok(if arguments.contains(&"--others") {
            String::new()
        } else {
            "out/x\0".to_owned()
        })
    };
    let at = |file: &str| [std::path::PathBuf::from(file)];
    let came = [
        clear(&silent, &folder, &[at("absent/z"), at("out/y")].concat()),
        clear(&silent, &folder, &at("out/x")),
        clear(&neither, &folder, &at("out/x")),
        clear(&ours, &folder, &at("out/x")),
    ];
    // A name too long for the filesystem to look up, which isn't
    // the same as nothing standing there.
    let unread = clear(&silent, &folder, &at(&"x".repeat(4000)));
    let _ = fs::remove_dir_all(&folder);
    let cant = "merge-net couldn't read what stands where the merge of origin's main \
                writes, so it takes main in for no one here: ";
    assert_eq!(
        came,
        [
            Ok(Vec::new()),
            Err(format!("{cant}git is gone")),
            Ok(vec!["out/x".to_owned()]),
            Ok(Vec::new()),
        ],
        "a tree with nothing where the merge writes wasn't clear, one git couldn't \
         say what stands in was, a file git names neither way wasn't in the way, or \
         one git names as committed was"
    );
    assert!(
        unread
            .as_ref()
            .is_err_and(|said| said.starts_with(&format!("{cant}xxxx")) && said.len() < 400),
        "a place the filesystem couldn't look up was taken as holding nothing, or \
         its name was said whole: {unread:?}"
    );
    assert_eq!(
        asks.into_inner(),
        ["--literal-pathspecs ls-files -z --others -- out/x"],
        "git wasn't asked only of what stands where the merge writes, first for \
         every file there it doesn't track, ignored or not"
    );
}

#[test]
fn a_file_git_tracks_under_another_case_of_the_name_is_clear_where_it_is_the_same_file() {
    // A filesystem that folds case finds the tracked file under the
    // name main gives it, and git names it neither way by that name.
    // A link stands in for the folding: one file under both names.
    let folder = std::env::temp_dir().join(format!("merge-net-folded-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    write(&folder, "Readme", "ours\n");
    write(&folder, "Other", "nobody's\n");
    // Where the filesystem itself folds case the name stands already,
    // as the same file, and no link is made.
    let _ = fs::hard_link(folder.join("Readme"), folder.join("README"));
    let asks = RefCell::new(Vec::new());
    let folds = |arguments: &[&str]| {
        let any_case = arguments.iter().any(|said| said.starts_with(":("));
        if any_case {
            asks.borrow_mut().push(arguments.join(" "));
            return Ok("Readme\0".to_owned());
        }
        Ok(String::new())
    };
    let cant = |arguments: &[&str]| {
        if arguments.iter().any(|said| said.starts_with(":(")) {
            return Err("git is gone".to_owned());
        }
        Ok(String::new())
    };
    let at = |file: &str| [std::path::PathBuf::from(file)];
    let came = [
        clear(&folds, &folder, &at("README")),
        clear(&folds, &folder, &at("Other")),
        clear(&cant, &folder, &at("README")),
    ];
    let _ = fs::remove_dir_all(&folder);
    assert_eq!(
        came,
        [
            Ok(Vec::new()),
            Ok(vec!["Other".to_owned()]),
            Ok(vec!["README".to_owned()]),
        ],
        "the file git tracks under another case of the name was in the way, or \
         another file, or one git couldn't say of, was clear"
    );
    assert_eq!(
        asks.into_inner(),
        [
            "ls-files -z -- :(icase,literal)README",
            "ls-files -z -- :(icase,literal)Other"
        ],
        "git wasn't asked for the name in any case, taken letter for letter"
    );
}
