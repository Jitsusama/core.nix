//! The cases of the main a head's gate was joined on: what each kind
//! of head names, and what is read as no main at all.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use super::*;
use crate::ready::merged::tests::{add, apart};
use crate::tests::git_in;

/// A repository whose main moved twice since a head was cut that
/// moves a file in each of `folders`: the repository, the head, and
/// main's three commits, oldest first.
fn moved(case: &str, folders: &[&str]) -> (PathBuf, String, [String; 3]) {
    let (repo, second, mut head) = apart(case, ("m", "main's\n"), ("h", "the head's\n"));
    for folder in folders {
        fs::create_dir_all(repo.join(folder)).unwrap();
        head = add(&repo, &format!("{folder}/its"), "the head's\n");
    }
    let first = git_in(&repo, &["rev-parse", "main~1"]);
    git_in(&repo, &["checkout", "-q", "main"]);
    let third = add(&repo, "n", "main's\n");
    (repo, head, [first, second, third])
}

/// A folder of `case`'s own holding the log of a gate's pass at
/// `head`, which names `base`.
fn gated(case: &str, head: &str, base: &str) -> PathBuf {
    let folder =
        std::env::temp_dir().join(format!("merge-net-joined-on-{case}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    let log = format!("head {head} base {base} tip none\nrc=0\n");
    fs::write(folder.join(format!("gate-{}.log", &head[..8])), log).unwrap();
    folder
}

/// An environment that names `folder` by `word`, and nothing else.
fn only<'a>(word: &'a str, folder: &'a Path) -> impl Fn(&str) -> Option<OsString> + 'a {
    move |asked| (asked == word).then(|| folder.as_os_str().to_owned())
}

/// An environment that names nothing.
fn nothing(_: &str) -> Option<OsString> {
    None
}

#[test]
fn a_head_of_no_gates_folder_was_joined_on_the_newest_main_its_pass_holds() {
    let (repo, head, [first, _, main]) = moved("joined-pass", &[]);
    let cut = mains(&repo, (&head, &main, &head), &nothing);
    // The head takes main in, and its pass is at that commit or at
    // the earlier one.
    git_in(&repo, &["checkout", "-q", "topic"]);
    git_in(&repo, &["merge", "-q", "--no-edit", "main"]);
    let took = git_in(&repo, &["rev-parse", "topic"]);
    let taken = mains(&repo, (&took, &main, &took), &nothing);
    let earlier = mains(&repo, (&took, &main, &head), &nothing);
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        [cut, taken, earlier],
        [
            Some(vec![first.clone()]),
            Some(vec![main]),
            Some(vec![first])
        ],
        "a head wasn't read as joined on the commit its pass left main at, on the main \
         its pass took in, or on the main of the earlier commit whose pass speaks for it"
    );
}

#[test]
fn a_head_that_moves_mycelium_was_joined_on_the_base_its_writers_gates_log_names() {
    let (repo, head, [first, second, main]) = moved("joined-writers", &["mycelium"]);
    let named = |base: &str| {
        let folder = gated("writers", &head, base);
        let read = mains(
            &repo,
            (&head, &main, &head),
            &only(writers::FOLDER, &folder),
        );
        fs::remove_dir_all(&folder).unwrap();
        read
    };
    let parent = git_in(&repo, &["rev-parse", &format!("{head}~1")]);
    let read = [
        named(&second),
        named(&first),
        named(&parent),
        named(&second[..12]),
        mains(&repo, (&head, &main, &head), &nothing),
    ];
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        read,
        [Some(vec![second]), Some(vec![first]), None, None, None],
        "the base a writers' gate's log names wasn't read as the main the head was \
         joined on, or one was read from a base that is none of main's first parents, \
         from part of a name, or with no folder named"
    );
}

#[test]
fn a_head_that_moves_the_harness_was_joined_on_its_joins_main_or_its_logs_base() {
    let (repo, head, [first, second, main]) = moved("joined-harness", &["harness"]);
    let folder = gated("harness", &head, &first);
    let by_log = mains(
        &repo,
        (&head, &main, &head),
        &only(harness::FOLDER, &folder),
    );
    // A kept run joined the head with the second main and gated that.
    let tree = git_in(&repo, &["merge-tree", "--write-tree", &second, &head]);
    let word = format!("main {second}\nhead {head}\ntree {tree}\n");
    fs::write(folder.join("join.txt"), word).unwrap();
    let by_join = mains(
        &repo,
        (&head, &main, &head),
        &only(harness::FOLDER, &folder),
    );
    // A word of another head's join is no join of this one's.
    let other = format!("main {second}\nhead {first}\ntree {tree}\n");
    fs::write(folder.join("join.txt"), other).unwrap();
    let by_another = mains(
        &repo,
        (&head, &main, &head),
        &only(harness::FOLDER, &folder),
    );
    fs::remove_dir_all(&folder).unwrap();
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        [by_log, by_join, by_another],
        [Some(vec![first]), Some(vec![second]), None],
        "a harness head wasn't read as joined on the base its log names, on the main \
         of its join where its folder holds one, or was read at all from another \
         head's join"
    );
}

#[test]
fn a_head_that_moves_both_folders_was_joined_on_both_gates_mains() {
    let (repo, head, [first, second, main]) = moved("joined-both", &["harness", "mycelium"]);
    let (of_harness, of_writers) = (
        gated("both-harness", &head, &second),
        gated("both-writers", &head, &first),
    );
    let both = |word: &str| match word {
        harness::FOLDER => Some(of_harness.clone().into_os_string()),
        writers::FOLDER => Some(of_writers.clone().into_os_string()),
        _ => None,
    };
    let read = mains(&repo, (&head, &main, &head), &both);
    let one = mains(
        &repo,
        (&head, &main, &head),
        &only(harness::FOLDER, &of_harness),
    );
    for folder in [&repo, &of_harness, &of_writers] {
        fs::remove_dir_all(folder).unwrap();
    }
    assert_eq!(
        [read, one],
        [Some(vec![second, first]), None],
        "a head that moves both folders wasn't read as joined on each gate's main, or \
         was read with one gate's folder unnamed"
    );
}
