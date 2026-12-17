//! The cases of the main a head's gate was joined on: what each kind
//! of head names, and what is read as no main at all, and why.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use super::*;
use crate::ready::merged::tests::{add, apart};
use crate::tests::git_in;

/// What a repository of these cases holds.
struct Moved {
    /// Where it is.
    repo: PathBuf,
    /// The head, on the branch `change`, cut from the first main.
    head: String,
    /// Main's three commits, oldest first. The second merges a side
    /// branch, as a main made of merges does.
    mains: [String; 3],
    /// The side branch's commit, cut before the first main: one main
    /// holds and never was.
    side: String,
}

/// A repository whose main moved twice since a head was cut that
/// moves a file in each of `folders`.
fn moved(case: &str, folders: &[&str]) -> Moved {
    let (repo, first, side) = apart(case, ("m", "main's\n"), ("s", "a side's\n"));
    git_in(&repo, &["checkout", "-q", "-b", "change", "main"]);
    let mut head = add(&repo, "h", "the head's\n");
    for folder in folders {
        fs::create_dir_all(repo.join(folder)).unwrap();
        head = add(&repo, &format!("{folder}/its"), "the head's\n");
    }
    git_in(&repo, &["checkout", "-q", "main"]);
    git_in(&repo, &["merge", "-q", "--no-ff", "--no-edit", "topic"]);
    let second = git_in(&repo, &["rev-parse", "main"]);
    let third = add(&repo, "n", "main's\n");
    Moved {
        repo,
        head,
        mains: [first, second, third],
        side,
    }
}

/// A folder of `case`'s own holding the log of a gate's run at
/// `head`, which names `base` and ends with `end`.
fn gated(case: &str, head: &str, base: &str, end: &str) -> PathBuf {
    let folder =
        std::env::temp_dir().join(format!("merge-net-joined-on-{case}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    let log = format!("head {head} base {base} tip none\n{end}\n");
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

/// How a head that moves the harness's folder is told its folder's
/// join is no join of its own.
const OTHERS: &str = "the folder HARNESS_GATE_OUT names doesn't say it: its join.txt";

/// Why a head that moves mycelium's folder names no main where no
/// folder of its writers' gate is named.
fn unnamed() -> String {
    "it moves mycelium/, and WRITERS_GATE_OUT names no folder its gate left".to_owned()
}

/// A head whose changed checks passed at itself.
fn own<'a>(commit: &'a str, main: &'a str) -> Head<'a> {
    Head::by(commit, main, &[])
}

#[test]
fn the_commit_of_a_heads_pass_is_the_last_of_those_its_checks_passed_at() {
    let read = [
        Head::by("head", "main", &["head"]),
        Head::by("head", "main", &["checked"]),
        Head::by("head", "main", &["head", "checked"]),
        Head::by("head", "main", &[]),
    ]
    .map(|of| (of.commit, of.main, of.pass));
    assert_eq!(
        read,
        [
            ("head", "main", "head"),
            ("head", "main", "checked"),
            ("head", "main", "checked"),
            ("head", "main", "head")
        ],
        "a head, origin's main or the commit of the head's pass was read from another \
         place than each of `ready`'s askers gives it in"
    );
}

#[test]
fn a_head_of_no_gates_folder_was_joined_on_the_newest_main_its_pass_holds() {
    let Moved {
        repo, head, mains, ..
    } = moved("joined-pass", &[]);
    let [first, _, main] = mains;
    let cut = super::mains(&repo, &own(&head, &main), &nothing);
    // The head takes main in, and its pass is at that commit or at
    // the earlier one.
    git_in(&repo, &["checkout", "-q", "change"]);
    git_in(&repo, &["merge", "-q", "--no-edit", "main"]);
    let took = git_in(&repo, &["rev-parse", "change"]);
    let taken = super::mains(&repo, &own(&took, &main), &nothing);
    let passes = [took.as_str(), head.as_str()];
    let earlier = super::mains(&repo, &Head::by(&took, &main, &passes), &nothing);
    let lost = super::mains(&repo, &Head::by(&took, &main, &["0000"]), &nothing);
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        [cut, taken, earlier],
        [Ok(vec![first.clone()]), Ok(vec![main]), Ok(vec![first])],
        "a head wasn't read as joined on the commit its pass left main at, a first \
         parent of a main made of merges, on the main its pass took in, or on the main \
         of the earlier commit whose pass speaks for it"
    );
    assert_eq!(
        lost,
        Err(
            "git named no first parent of origin's main that 0000, where its changed \
             checks passed, holds"
                .to_owned()
        ),
        "a pass at a commit this clone lacks named a main, or wasn't said to name none"
    );
}

#[test]
fn a_head_that_moves_mycelium_was_joined_on_the_base_its_writers_gates_log_names() {
    let Moved {
        repo,
        head,
        mains,
        side,
    } = moved("joined-writers", &["mycelium"]);
    let [first, second, main] = mains;
    let named = |base: &str, end: &str, of: &Head| {
        let folder = gated("writers", &head, base, end);
        let read = super::mains(&repo, of, &only(writers::FOLDER, &folder));
        fs::remove_dir_all(&folder).unwrap();
        read
    };
    let passes = [head.as_str(), first.as_str()];
    let (of, lent) = (own(&head, &main), Head::by(&head, &main, &passes));
    let parent = git_in(&repo, &["rev-parse", &format!("{head}~1")]);
    let another = |base: &str| {
        Err(format!(
            "the folder WRITERS_GATE_OUT names doesn't say it: its log names the base \
             {}, and the newest of origin's main's first parents this head holds is {}",
            &base[..12],
            &first[..12]
        ))
    };
    let read = [
        named(&first, "rc=0", &of),
        // Its changed checks' pass lent by an earlier commit, its
        // gate's log is its own still.
        named(&first, "rc=0", &lent),
        // A main the head doesn't hold, a commit main holds and never
        // was, one of the head's own, and part of a name.
        named(&second, "rc=0", &of),
        named(&side, "rc=0", &of),
        named(&parent, "rc=0", &of),
        named(&first[..12], "rc=0", &of),
        named(&first, "rc=1", &of),
        super::mains(&repo, &of, &nothing),
    ];
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        read,
        [
            Ok(vec![first.clone()]),
            Ok(vec![first.clone()]),
            another(&second),
            another(&side),
            another(&parent),
            another(&first),
            Err(
                "the folder WRITERS_GATE_OUT names doesn't say it: its log ends this \
                 head's own run with rc=1, not rc=0"
                    .to_owned()
            ),
            Err(unnamed()),
        ],
        "the base a writers' gate's log names wasn't read as the main the head was \
         joined on where git gives the same for the head, or one was read from a base \
         git doesn't give for it, from a run that failed or with no folder named, or \
         why none was read wasn't said"
    );
}

#[test]
fn a_head_that_moves_the_harness_was_joined_on_its_joins_main_or_its_logs_base() {
    let Moved {
        repo, head, mains, ..
    } = moved("joined-harness", &["harness"]);
    let [first, second, main] = mains;
    let of = own(&head, &main);
    let folder = gated("harness", &head, &first, "rc=0");
    let by_log = super::mains(&repo, &of, &only(harness::FOLDER, &folder));
    // A kept run joined the head with the second main and gated that.
    let tree = git_in(&repo, &["merge-tree", "--write-tree", &second, &head]);
    let word = format!("main {second}\nhead {head}\ntree {tree}\n");
    fs::write(folder.join("join.txt"), word).unwrap();
    let by_join = super::mains(&repo, &of, &only(harness::FOLDER, &folder));
    // A word of another head's join is no join of this one's.
    let other = format!("main {second}\nhead {first}\ntree {tree}\n");
    fs::write(folder.join("join.txt"), other).unwrap();
    let by_another = super::mains(&repo, &of, &only(harness::FOLDER, &folder));
    fs::remove_dir_all(&folder).unwrap();
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        [by_log, by_join],
        [Ok(vec![first]), Ok(vec![second])],
        "a harness head wasn't read as joined on the base its log names, or on the \
         main of its join where its folder holds one"
    );
    assert!(
        by_another
            .as_ref()
            .is_err_and(|why| why.starts_with(OTHERS)),
        "a main was read from another head's join, or why none was wasn't said: \
         {by_another:?}"
    );
}

#[test]
fn a_head_that_moves_both_folders_was_joined_on_both_gates_mains() {
    let Moved {
        repo, head, mains, ..
    } = moved("joined-both", &["harness", "mycelium"]);
    let [first, second, main] = mains;
    let of = own(&head, &main);
    let (of_harness, of_writers) = (
        gated("both-harness", &head, &first, "rc=0"),
        gated("both-writers", &head, &first, "rc=0"),
    );
    let both = |word: &str| match word {
        harness::FOLDER => Some(of_harness.clone().into_os_string()),
        writers::FOLDER => Some(of_writers.clone().into_os_string()),
        _ => None,
    };
    let by_logs = super::mains(&repo, &of, &both);
    // A kept run joined the head with the second main and gated that
    // for the harness; its writers' gate ran at the head as itself.
    let tree = git_in(&repo, &["merge-tree", "--write-tree", &second, &head]);
    let word = format!("main {second}\nhead {head}\ntree {tree}\n");
    fs::write(of_harness.join("join.txt"), word).unwrap();
    let read = super::mains(&repo, &of, &both);
    let one = super::mains(&repo, &of, &only(harness::FOLDER, &of_harness));
    for folder in [&repo, &of_harness, &of_writers] {
        fs::remove_dir_all(folder).unwrap();
    }
    assert_eq!(
        [by_logs, read, one],
        [
            Ok(vec![first.clone()]),
            Ok(vec![second, first]),
            Err(unnamed())
        ],
        "a head that moves both folders wasn't read as joined on the one main both \
         logs name, or on each gate's main where they differ, or was read with one \
         gate's folder unnamed"
    );
}
