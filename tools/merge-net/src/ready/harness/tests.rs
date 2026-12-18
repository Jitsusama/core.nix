//! The cases of the harness's gate's pass: which heads are asked for
//! one, which no pass lets by, what a folder must hold to be one,
//! which base it stands over, and what a head is told.

use std::fs;
use std::path::{Path, PathBuf};

use super::*;
use crate::tests::{commit, git_in, scratch};

/// [`super::judged`], refused as a head asked of itself is.
fn judged(
    commit: &str,
    files: &[String],
    named: Option<&Path>,
    since: Since,
    stands: &dyn Fn(&Based, bool) -> Result<String, String>,
) -> Result<Option<String>, String> {
    super::judged(commit, files, named, since, stands, &as_itself(commit))
}

/// [`super::uncut`], as a head asked of itself is told it.
fn uncut(repo: &Path, commit: &str, main: &str) -> Result<(), String> {
    super::uncut(repo, commit, main).map_err(|cut| cut.said())
}

/// A head's whole name, as `ready` is asked of it.
const HEAD: &str = "19d3faf735635eaed94dbe97c44b0450d4a92668";

/// A base's whole name, as the gate writes it.
const BASE: &str = "414af48a954e7b837326d3226147aac810f8873b";

/// What a run at `head` over `base` that ended `rc` left, with `tip`
/// laid over the head.
fn left(head: &str, base: &str, tip: &str, rc: &str) -> Left {
    Left {
        log: Some(format!(
            "head {head} base {base} tip {tip}\nthe folder harness, judged as 9c1e against \
             9c1e\n{rc}\n"
        )),
    }
}

/// What a main that holds no rules for a merged run says of one.
fn unoffered() -> Result<String, merged::Unweighed> {
    Err(merged::Unweighed::Unoffered)
}

/// What says of every base that it stands, and how.
fn stood() -> impl Fn(&Based, bool) -> Result<String, String> {
    |_, _| Ok("over a base whose harness/ is main's still".to_owned())
}

/// A change to each of `files`.
fn change(files: &[&str]) -> Vec<String> {
    files.iter().map(|&file| file.to_owned()).collect()
}

/// A folder of this case's own, named for `case`, holding `left`.
fn folder(case: &str, left: &Left) -> PathBuf {
    let folder =
        std::env::temp_dir().join(format!("merge-net-harness-{case}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the case's folder wasn't made");
    if let Some(log) = &left.log {
        fs::write(folder.join("gate-19d3faf7.log"), log).expect("the case's log wasn't written");
    }
    folder
}

#[test]
fn a_path_under_the_folder_alone_asks_for_the_gate() {
    for asks in ["harness/packages/a/src/index.ts", "harness"] {
        assert_eq!(
            asked_of(&change(&["docs/net.md", asks])),
            Some(&asks.to_owned()),
            "a change to {asks} wasn't asked for the harness's gate, or another file was named"
        );
    }
    let beside = change(&[
        "tools/merge-net/harness-gate.txt",
        "modules/pi/.gitattributes",
        "docs/harness.md",
        "modules/a/node_modules/b.js",
        "harness-notes.md",
        "old-harness/README.md",
        "mycelium/src/main.rs",
    ]);
    assert_eq!(
        (asked_of(&beside), barred(HEAD, &beside)),
        (None, None),
        "a path that only holds one of the names, at the top or further down, was asked \
         for the gate or refused"
    );
}

#[test]
fn a_twin_of_the_folder_a_top_node_modules_and_the_tops_attributes_have_no_pass() {
    for (moves, of) in [
        ("Harness/a.ts", "but for case, which never lands"),
        ("HARNESS", "but for case, which never lands"),
        ("node_modules/a/index.js", "a node_modules at the top"),
        ("Node_Modules/a.js", "a node_modules at the top"),
        (".gitattributes", "lands only by an owner's hand"),
        (".GitAttributes", "lands only by an owner's hand"),
    ] {
        let good = folder("barred", &left(HEAD, BASE, "none", "rc=0"));
        let said = [
            judged(
                HEAD,
                &change(&["harness/a/b.ts", moves]),
                Some(&good),
                (&|| Ok(()), &unoffered),
                &stood(),
            ),
            judged(
                HEAD,
                &change(&["docs/net.md", moves]),
                None,
                (
                    &|| panic!("main was read for a head no pass lets by"),
                    &unoffered,
                ),
                &|_, _| panic!("a base was asked after for a head no pass lets by"),
            ),
        ];
        fs::remove_dir_all(&good).unwrap();
        for said in said {
            assert!(
                said.as_ref().is_err_and(|why| why.contains(of)
                    && why.starts_with(&format!("19d3faf73563 moves {moves}, "))
                    && !why.contains("merge-gate.sh")),
                "a head moving {moves}, beside a pass or with nothing under harness/, \
                 wasn't refused outright as {of}: {said:?}"
            );
        }
    }
}

#[test]
fn a_pass_read_here_is_held_to_what_git_says_of_main_in_the_repository_named() {
    let repo = scratch("harness-here");
    fs::write(repo.join("w"), "").unwrap();
    fs::create_dir_all(repo.join("harness/a")).unwrap();
    fs::write(repo.join("harness/a/b.ts"), "a\n").unwrap();
    git_in(&repo, &["add", "w", "harness"]);
    let old = commit(&repo, "a");
    git_in(&repo, &["checkout", "-q", "-b", "behind"]);
    let behind = commit(&repo, "b");
    git_in(&repo, &["checkout", "-q", "-"]);
    fs::write(repo.join("harness/a/b.ts"), "b\n").unwrap();
    let main = commit(&repo, "c");
    let files = change(&["harness/a/b.ts"]);
    let kept = |case: &str, head: &str, base: &str| {
        let folder = folder(case, &left(head, base, "none", "rc=0"));
        let log = format!("gate-{}.log", head.get(..8).unwrap());
        fs::rename(folder.join("gate-19d3faf7.log"), folder.join(log)).unwrap();
        folder
    };
    let folders = [
        kept("here-pass", &main, &main),
        kept("here-stale", &main, &old),
        kept("here-cut", &behind, &main),
    ];
    let ask = |head: &str, folder: &PathBuf| {
        here(&repo, head, &main, &files, &|word| {
            (word == FOLDER).then(|| folder.clone().into_os_string())
        })
    };
    let said = [
        ask(&main, &folders[0]),
        ask(&main, &folders[1]),
        ask(&behind, &folders[2]),
    ];
    for folder in &folders {
        fs::remove_dir_all(folder).unwrap();
    }
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        matches!(said.first(), Some(Ok(Some(_)))),
        "a pass at main's own head over main wasn't told: {said:?}"
    );
    for (said, of) in said.iter().skip(1).zip([
        "and origin's main has moved harness/ since, so it is a pass over a harness",
        "origin's main has moved harness/ since the head left it at",
    ]) {
        assert!(
            said.as_ref().is_err_and(|why| why.contains(of)),
            "a pass main's harness has left should hear {of}, and heard: {said:?}"
        );
    }
}

#[test]
fn a_run_at_the_head_that_ended_zero_with_no_tip_over_a_base_that_stands_is_its_pass() {
    assert_eq!(
        passed(HEAD, &left(HEAD, BASE, "none", "rc=0"), &|base| {
            assert_eq!(
                (base.name, base.unheld),
                (BASE, false),
                "another base than the log's was asked after, or as one held nothing"
            );
            Ok(String::new())
        }),
        Ok(String::new()),
        "a run at the head that ended 0 with no tip was no pass"
    );
}

#[test]
fn a_run_that_is_not_the_heads_own_ended_zero_with_no_tip_is_no_pass() {
    let other = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let unended = Left {
        log: Some(format!("head {HEAD} base {BASE} tip none\n")),
    };
    let writers = Left {
        log: Some(format!(
            "head {HEAD} base {BASE} tip none targets under /a/gate\nrc=0\n"
        )),
    };
    for (left, of) in [
        (
            left(HEAD, BASE, "none", "rc=1"),
            "its log ends this head's own run with rc=1",
        ),
        (Left::default(), "it holds no gate-19d3faf7.log"),
        (left(other, BASE, "none", "rc=0"), "another head"),
        (left(HEAD, BASE, other, "rc=0"), "laid the tip"),
        (unended, "holds no line `rc=N`"),
        (writers, "so it is another gate's run"),
    ] {
        let said = passed(HEAD, &left, &|_| {
            panic!("a base was asked after for no pass")
        });
        assert!(
            said.as_ref().is_err_and(|why| why.contains(of)),
            "a folder that should be refused as {of} was: {said:?}"
        );
    }
}

#[test]
fn a_base_is_asked_after_only_where_it_is_a_commits_whole_name_and_its_no_is_the_runs() {
    for base in [
        "414af48a",
        "--output=/b/a",
        "414af48a954e7b837326d3226147aac810f8873z",
    ] {
        let said = passed(HEAD, &left(HEAD, base, "none", "rc=0"), &|_| {
            panic!("a base that is no commit's whole name was asked after")
        });
        assert!(
            said.as_ref()
                .is_err_and(|why| why.contains("no commit's whole name")),
            "the base {base} was let by: {said:?}"
        );
    }
    assert_eq!(
        passed(HEAD, &left(HEAD, BASE, "none", "rc=0"), &|_| Err(
            "main moved".to_owned()
        )),
        Err("main moved".to_owned()),
        "a run over a base that doesn't stand was a pass"
    );
}

#[test]
fn a_base_stands_while_mains_harness_is_its_own_and_not_once_main_moves_it() {
    let repo = scratch("harness-base");
    // `commit` writes the file `w` anew and commits what git tracks.
    fs::write(repo.join("w"), "").unwrap();
    git_in(&repo, &["add", "w"]);
    let before = commit(&repo, "a");
    fs::create_dir_all(repo.join("harness/a")).unwrap();
    fs::write(repo.join("harness/a/b.ts"), "a\n").unwrap();
    git_in(&repo, &["add", "harness"]);
    let base = commit(&repo, "b");
    let beside = commit(&repo, "c");
    fs::write(repo.join("harness/a/b.ts"), "b\n").unwrap();
    let moved = commit(&repo, "d");
    let ask = |repo: &PathBuf, name: &str, main: &str| {
        let based = Based { name, unheld: true };
        unmoved(repo, &based, (main, main))
    };
    let said = [
        ask(&repo, &base, &beside),
        ask(&repo, &before, &before),
        ask(&repo, &base, &moved),
        ask(&repo.join("harness/a"), &base, &moved),
        ask(&repo, &before, &base),
        ask(&repo, "0000000000000000000000000000000000000000", &base),
        ask(&repo, &base, "0000000000000000000000000000000000000000"),
    ];
    fs::remove_dir_all(&repo).unwrap();
    let still = Ok("over a base whose harness/ is main's still".to_owned());
    assert_eq!(
        said.get(..2),
        Some(&[still.clone(), still][..]),
        "a base whose harness main still has, or a tree with no harness on either side, \
         didn't stand"
    );
    // No main here keeps a list, so none offers an early pass a reading.
    for (said, of) in said.iter().skip(2).zip([
        "so it is a pass over a harness main no longer has",
        "so it is a pass over a harness main no longer has",
        "so it is a pass over a harness main no longer has",
        "wasn't read here",
        "origin's main wasn't read for its harness/",
    ]) {
        assert!(
            said.as_ref()
                .is_err_and(|why| why.contains(of) && !why.contains("; nor does it")),
            "a base stood that should not, as {of}, or was read as an early pass: {said:?}"
        );
    }
}

#[test]
fn a_head_that_moves_nothing_of_the_harnesss_is_asked_for_no_folder() {
    assert_eq!(
        judged(
            HEAD,
            &change(&["mycelium/src/main.rs"]),
            None,
            (
                &|| panic!("main was read for a head that asks for no gate"),
                &unoffered
            ),
            &stood()
        ),
        Ok(None),
        "a head that moves nothing the harness's gate judges was asked for a folder"
    );
}

#[test]
fn a_head_with_no_folder_named_is_told_how_a_pass_is_made_and_read() {
    let said = judged(
        HEAD,
        &change(&["harness/a/b.ts"]),
        None,
        (&|| Ok(()), &unoffered),
        &stood(),
    )
    .expect_err("a head moving the harness merged with no folder named");
    for words in [
        "19d3faf73563 moves harness/a/b.ts, which merges on the harness's gate",
        "HARNESS_GATE_OUT names no folder here",
        "its writer runs main's copy of one program at the pushed head",
        "`git fetch -q origin main && git show \
         FETCH_HEAD:harness/scripts/head-lands/lay.sh | bash -s -- ADDRESS \
         19d3faf735635eaed94dbe97c44b0450d4a92668 BRANCH`",
        "ends 0 on a yes written on the head, and asks no cell",
        "By hand in its place: on a cloud room, in a tree of this repository at the head",
        "`pnpm install --frozen-lockfile` there",
        "run main's copy of the gate from that folder, `cd harness && \
         HARNESS_GATE_OUT=FOLDER bash MAINTREE/harness/scripts/merge-gate.sh \
         19d3faf735635eaed94dbe97c44b0450d4a92668`, MAINTREE the whole path of a tree \
         of this repository at origin's main",
        "ask again as `HARNESS_GATE_OUT=FOLDER merge-net ready \
         19d3faf735635eaed94dbe97c44b0450d4a92668` wherever such a folder lies",
        "or where the `out` folder of a kept run (`harness/scripts/hgate-run.sh`) was \
         carried back",
    ] {
        assert!(said.contains(words), "the refusal lacks «{words}»: {said}");
    }
}

#[test]
fn a_pass_in_the_folder_named_is_told_and_another_is_refused_with_what_is_wrong() {
    let files = change(&["harness/a/b.ts"]);
    let good = folder("pass", &left(HEAD, BASE, "none", "rc=0"));
    let unmoved: Since = (&|| Ok(()), &unoffered);
    let told = judged(HEAD, &files, Some(&good), unmoved, &stood());
    let stale = judged(HEAD, &files, Some(&good), unmoved, &|_, weighed| {
        assert!(!weighed, "a base was asked after as a merged run's");
        Err("main moved".to_owned())
    });
    let cut = judged(
        HEAD,
        &files,
        Some(&good),
        (
            &|| Err("main moved it under the head".to_owned()),
            &unoffered,
        ),
        &|_, _| panic!("a folder was read for a head main moved the harness under"),
    );
    assert_eq!(
        cut,
        Err(
            "19d3faf73563 moves harness/a/b.ts, which merges on the harness's gate passed \
             at the head, and main moved it under the head"
                .to_owned()
        ),
        "a head main moved the harness under was told to run a gate, or let by"
    );
    let bad = folder("failed", &left(HEAD, BASE, "none", "rc=3"));
    let refused = judged(HEAD, &files, Some(&bad), unmoved, &stood());
    // What the gate leaves of a run that failed: its end, and no log.
    let red = folder("red", &Left::default());
    fs::write(red.join("rc.txt"), "rc=3\n").expect("the folder's end wasn't written");
    let failed = judged(HEAD, &files, Some(&red), unmoved, &stood());
    let empty = folder("empty", &Left::default());
    let unsaid = judged(HEAD, &files, Some(&empty), unmoved, &stood());
    fs::remove_dir_all(&empty).unwrap();
    let gone = judged(HEAD, &files, Some(&empty), unmoved, &stood());
    fs::remove_dir_all(&good).unwrap();
    fs::remove_dir_all(&bad).unwrap();
    fs::remove_dir_all(&red).unwrap();
    let told = told
        .expect("a pass in the folder named was refused")
        .expect("a pass that stands wasn't told");
    assert!(
        told.starts_with(
            "the harness's gate passed at 19d3faf73563, over a base whose harness/ is \
             main's still ("
        ) && told.ends_with("that main's copy of the gate ran is its writer's word"),
        "the pass wasn't told with whose word the gate's copy is: {told}"
    );
    for (said, of) in [
        (stale, "is no pass of it: main moved"),
        (
            refused,
            "is no pass of it: its log ends this head's own run with rc=3, not rc=0; its \
             writer runs",
        ),
        (
            failed,
            "is no pass of it: it holds no gate-19d3faf7.log; the last run into that \
             folder, whichever head's it was, ended rc=3; its writer runs",
        ),
        (
            unsaid,
            "is no pass of it: it holds no gate-19d3faf7.log; the folder is there, and \
             its rc.txt says no run's end; its writer runs",
        ),
        (
            gone,
            "is no pass of it: it holds no gate-19d3faf7.log, and no folder is there; \
             its writer runs",
        ),
    ] {
        assert!(
            said.as_ref().is_err_and(
                |why| why.contains(of) && why.starts_with("19d3faf73563 moves harness/a/b.ts")
            ),
            "a folder that should be refused as {of} was: {said:?}"
        );
    }
}

#[test]
fn main_is_the_heads_while_its_harness_is_what_the_head_left_and_not_once_it_moves() {
    let repo = scratch("harness-cut");
    fs::write(repo.join("w"), "").unwrap();
    fs::create_dir_all(repo.join("harness/a")).unwrap();
    fs::write(repo.join("harness/a/b.ts"), "a\n").unwrap();
    git_in(&repo, &["add", "w", "harness"]);
    let left = commit(&repo, "a");
    git_in(&repo, &["checkout", "-q", "-b", "topic"]);
    let head = commit(&repo, "b");
    git_in(&repo, &["checkout", "-q", "-"]);
    let beside = commit(&repo, "c");
    fs::write(repo.join("harness/a/b.ts"), "b\n").unwrap();
    let moved = commit(&repo, "d");
    let said = [
        uncut(&repo, &head, &beside),
        uncut(&repo, &head, &moved),
        uncut(&repo.join("harness/a"), &head, &moved),
        uncut(&repo, "0000000000000000000000000000000000000000", &moved),
    ];
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        said.first(),
        Some(&Ok(())),
        "a head was cut off by a main that moved only beside the harness"
    );
    let since = format!(
        "origin's main has moved harness/ since the head left it at {}, so what would land",
        short(&left)
    );
    for (said, of) in said.iter().skip(1).zip([
        since.as_str(),
        since.as_str(),
        "since the head left it wasn't read",
    ]) {
        assert!(
            said.as_ref().is_err_and(|why| why.contains(of)),
            "a head main moved the harness under should hear {of}, and heard: {said:?}"
        );
    }
}

#[test]
fn a_file_the_head_takes_into_the_harness_that_main_changed_outside_cuts_the_head_off() {
    let repo = scratch("harness-edge");
    let lines = "one\ntwo\nthree\nfour\nfive\nsix\n";
    fs::write(repo.join("w.ts"), lines).unwrap();
    fs::create_dir_all(repo.join("harness")).unwrap();
    fs::write(repo.join("harness/b.ts"), "a\n").unwrap();
    git_in(&repo, &["add", "w.ts", "harness"]);
    commit(&repo, "a");
    git_in(&repo, &["checkout", "-q", "-b", "topic"]);
    git_in(&repo, &["mv", "w.ts", "harness/w.ts"]);
    let head = commit(&repo, "b");
    git_in(&repo, &["checkout", "-q", "-"]);
    fs::write(repo.join("w.ts"), format!("{lines}seven\n")).unwrap();
    let main = commit(&repo, "c");
    let said = uncut(&repo, &head, &main);
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        said.as_ref()
            .is_err_and(|why| why.contains("a harness/ that isn't the head's own")),
        "a head whose landed harness holds a line of main's no gate ran was let by: {said:?}"
    );
}

#[test]
fn an_empty_word_names_no_folder() {
    let repo = scratch("harness-empty-word");
    fs::write(repo.join("w"), "").unwrap();
    git_in(&repo, &["add", "w"]);
    let head = commit(&repo, "a");
    let said = here(&repo, &head, &head, &change(&["harness/a/b.ts"]), &|_| {
        Some(OsString::new())
    });
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        said.as_ref()
            .is_err_and(|why| why.contains("names no folder here")),
        "an empty HARNESS_GATE_OUT was read as a folder: {said:?}"
    );
}

/// Commits `text` as `file` in `repo`, and gives the commit.
pub(super) fn lay(repo: &Path, file: &str, text: &str) -> String {
    fs::write(repo.join(file), text).unwrap();
    git_in(repo, &["add", file]);
    git_in(repo, &["commit", "-qm", "w"]);
    git_in(repo, &["rev-parse", "HEAD"])
}

/// A repository whose main moved one file of `harness/` after a head
/// that moved another left it: the repository, the head and main.
fn moved_past(name: &str) -> (PathBuf, String, String) {
    let repo = scratch(name);
    fs::create_dir_all(repo.join("harness")).unwrap();
    lay(&repo, "harness/mains.ts", "a\n");
    lay(&repo, "harness/heads.ts", "a\n");
    git_in(&repo, &["checkout", "-q", "-b", "topic"]);
    let head = lay(&repo, "harness/heads.ts", "b\n");
    git_in(&repo, &["checkout", "-q", "main"]);
    let main = lay(&repo, "harness/mains.ts", "b\n");
    (repo, head, main)
}

// Council 000077, B: where no plain merge is made in the repository
// the join's word is at no fault and no run mends it, so the head is
// told that apart: the one thing named to take out is what keeps the
// merge from being made, never the word, and no run is told. Council
// 000078, D: where whether one is made couldn't be read, here a list
// of attributes that is a folder, that isn't told as no join being
// made. Council 000079, A: such a reason mostly stands until it is
// mended, as this folder does, so the head is sent to what it names
// and not to ask again; C: a word that names another tree than git
// makes here may be no fault of the word's, so the head is told what
// to read first, no run, and the word is taken out last.
#[test]
fn a_join_no_plain_merge_is_made_for_is_told_apart_from_a_fault_of_its_word() {
    let (repo, head, main) = moved_past("harness-unmade");
    let files = change(&["harness/heads.ts"]);
    let made = git_in(&repo, &["merge-tree", "--write-tree", &main, &head]);
    let folder = folder("unmade-join", &Left { log: None });
    let word = format!("main {main}\nhead {head}\ntree {made}\n");
    fs::write(folder.join(join::FILE), word).unwrap();
    let ask = || {
        here(&repo, &head, &main, &files, &|word| {
            (word == FOLDER).then(|| folder.clone().into_os_string())
        })
    };
    git_in(&repo, &["config", "merge.text.name", "x"]);
    let said = ask();
    git_in(&repo, &["config", "--unset", "merge.text.name"]);
    fs::create_dir_all(repo.join(".git/info/attributes")).unwrap();
    let unread = ask();
    fs::remove_dir(repo.join(".git/info/attributes")).unwrap();
    let heads = git_in(&repo, &["rev-parse", &format!("{head}^{{tree}}")]);
    let other = format!("main {main}\nhead {head}\ntree {heads}\n");
    fs::write(folder.join(join::FILE), other).unwrap();
    let differs = ask();
    fs::remove_dir_all(&folder).unwrap();
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        said.as_ref().is_err_and(|why| {
            why.contains(
                "holds a join.txt, and no join is made in this repository: this tree's \
                 git sets merge.text.name,",
            ) && why.ends_with("names the file to take it out of")
                && !why.contains("that file")
        }),
        "a head whose join isn't made, for a key its repository's git sets, was told \
         to take the join's word out or to run the gate again, or wasn't told the \
         key: {said:?}"
    );
    assert!(
        unread.as_ref().is_err_and(|why| {
            why.contains(
                "holds a join.txt, and whether a join is made in this repository \
                 couldn't be read: reading ",
            ) && why.contains("info/attributes: ")
                && why.ends_with(
                    "; the join.txt stays in the folder, and what the reason names is \
                     mended for the read to be made",
                )
                && !why.contains("no join is made in this repository")
        }),
        "a head whose repository's list of attributes couldn't be read was told that \
         no join is made there, or something of the word's own fault, which nothing \
         has shown, or wasn't sent to the list: {unread:?}"
    );
    assert!(
        differs.as_ref().is_err_and(|why| {
            why.contains("is no pass of it as it stands: its join.txt names the tree ")
                && why.contains(
                    "--get-regexp '^(merge\\.(directory)?|diff\\.)rename' names each place",
                )
                && why.ends_with(
                    "with what is set taken out the join.txt is read as it stands, and \
                     where nothing is set the join.txt is taken out of the folder for a \
                     pass at the head itself to be read",
                )
                && !why.contains("its writer runs")
                && !why.contains("on a cloud room")
        }),
        "a head whose join's word names another tree than git makes here was told to \
         take the word out before reading what is set, or to run the gate, or wasn't \
         told where to read it: {differs:?}"
    );
}

// Council 000081, N: a join's reason holds what git said and a path
// of the repository's, and with it said as it came every case still
// passed. Each kind is told with a reason that holds a terminal's
// escape, which is said as a space.
#[test]
fn a_refused_joins_reason_is_said_with_nothing_a_terminal_acts_on() {
    let reason = || "a\u{1b}[2Jb".to_owned();
    let kinds = [
        join::Unjoined::Word(reason()),
        join::Unjoined::Here(reason()),
        join::Unjoined::Unread(reason()),
        join::Unjoined::Differs(reason()),
    ];
    for kind in kinds {
        let said = unjoined(HEAD, "harness/heads.ts", Path::new("/gate"), &kind);
        assert!(
            !said.contains('\u{1b}') && said.contains("a [2Jb"),
            "a refused join's reason reached the terminal with a character it acts \
             on, or wasn't said: {kind:?} was told as {said:?}"
        );
    }
}

#[test]
fn a_pass_at_a_join_is_read_in_the_place_of_a_head_main_moved_past() {
    let (repo, head, main) = moved_past("harness-joined");
    let files = change(&["harness/heads.ts"]);
    let made = git_in(&repo, &["merge-tree", "--write-tree", &main, &head]);
    let word = format!("main {main}\nhead {head}\ntree {made}\n");
    let folder = folder("by-a-join", &Left { log: None });
    let ask = |main: &str| {
        here(&repo, &head, main, &files, &|word| {
            (word == FOLDER).then(|| folder.clone().into_os_string())
        })
    };
    // With no word of a join the head is read as itself, and main
    // has moved the folder since it left.
    let alone = ask(&main);
    fs::write(folder.join(join::FILE), "rc=0\n").unwrap();
    let misshapen = ask(&main);
    fs::write(folder.join(join::FILE), &word).unwrap();
    let join = join::left_in(&repo, &folder, &head, &main)
        .unwrap()
        .unwrap();
    let unrun = ask(&main);
    let log = |base: &str| {
        format!(
            "head {} base {base} tip none\n{JUDGES} as 9c1e against 9c1e\nrc=0\n",
            join.commit
        )
    };
    let named = format!("gate-{}.log", join.commit.get(..8).unwrap());
    fs::write(folder.join(&named), log(&head)).unwrap();
    let elsewhere = ask(&main);
    fs::write(folder.join(&named), log(&main)).unwrap();
    let told = ask(&main);
    let moved = lay(&repo, "harness/mains.ts", "c\n");
    let since = ask(&moved);
    fs::remove_dir_all(&folder).unwrap();
    fs::remove_dir_all(&repo).unwrap();
    let whose = format!(
        "{} is the commit of what git makes of main {} and the head {}",
        short(&join.commit),
        short(&main),
        short(&head)
    );
    assert!(
        told.as_ref()
            .is_ok_and(|told| told.as_ref().is_some_and(|told| told
                .contains(&format!("passed at {}", short(&join.commit)))
                && told.contains(&whose))),
        "a pass at the join of main and a head main moved past wasn't told as the \
         join's: {told:?}"
    );
    let opens = format!("{} moves harness/heads.ts", short(&head));
    let weighs = format!("`MAIN_SHA` {main} too");
    for (said, of) in [
        (
            &alone,
            "origin's main has moved harness/ since the head left it at",
        ),
        (
            &misshapen,
            "is no pass of it: its join.txt isn't the three lines",
        ),
        (
            &misshapen,
            "that file is read in the place of the head's own pass",
        ),
        (&unrun, opens.as_str()),
        (&unrun, "is no pass of it: it holds no gate-"),
        (&unrun, whose.as_str()),
        (&elsewhere, "and the join was made over main"),
        (&since, opens.as_str()),
        (
            &since,
            "which the join was made over, so what would land is a folder git makes of \
             the join and origin's main",
        ),
        (
            &since,
            "lay the join again by a kept run told `MAIN_SHA` origin's main",
        ),
        (&since, weighs.as_str()),
    ] {
        assert!(
            said.as_ref().is_err_and(|why| why.contains(of)),
            "a head main moved past should hear «{of}», and heard: {said:?}"
        );
    }
    // The join's commit is on no branch, so no refusal at a join
    // names a command at it, or tells the head to be made again.
    for said in [&unrun, &elsewhere, &since] {
        for never in [
            format!("ready {}", join.commit),
            format!("merge-gate.sh {}", join.commit),
            "make the head again".to_owned(),
        ] {
            assert!(
                said.as_ref().is_err_and(|why| !why.contains(&never)),
                "a refusal at a join should never say «{never}», and said: {said:?}"
            );
        }
    }
}
