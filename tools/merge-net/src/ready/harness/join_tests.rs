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
/// on `main` in `repo`: where it gives no join, why, of whichever
/// kind the why is.
fn asked(
    case: &str,
    repo: &Path,
    text: Option<&str>,
    head: &str,
    main: &str,
) -> Result<Option<Join>, String> {
    asked_whole(case, repo, text, head, main).map_err(|why| match why {
        Unjoined::Word(why) | Unjoined::Here(why) => why,
    })
}

/// As [`asked`], with the kind of why kept.
fn asked_whole(
    case: &str,
    repo: &Path,
    text: Option<&str>,
    head: &str,
    main: &str,
) -> Result<Option<Join>, Unjoined> {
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
            .is_err_and(|why| why.contains("git makes no one tree of origin's main and the head")),
        "a join made before main moved a file of the head's wasn't told to be laid \
         again: {said:?}"
    );
}

#[test]
fn a_join_that_would_land_another_tree_than_the_head_is_laid_again() {
    // Main takes the head's own change by itself, the join is made
    // over that, and main then takes the change back: over the
    // join's main git keeps main's taking back, and over the commit
    // the head left main at it keeps the head's change.
    let (repo, [_, head, _]) = parted("join-lands-other");
    let older = laid(&repo, "harness/heads.ts", "b\n");
    let tree = tree_of(&repo, &older, &head);
    let text = word(&older, &head, &tree);
    let main = laid(&repo, "harness/heads.ts", "a\n");
    let lands = [tree_of(&repo, &main, &head), {
        let join = commit_of(&repo, &tree, &older, &head).unwrap();
        tree_of(&repo, &main, &join)
    }];
    let said = asked("lands-other", &repo, Some(&text), &head, &main);
    fs::remove_dir_all(&repo).unwrap();
    assert_ne!(
        lands[0], lands[1],
        "the case makes no two trees of main with the head and with the join"
    );
    assert!(
        said.as_ref()
            .is_err_and(|why| why.contains("isn't what it makes of origin's main and the head")),
        "a join whose landing is another tree than the head's wasn't refused as \
         that: {said:?}"
    );
}

#[test]
fn a_main_origins_main_took_in_by_a_side_is_none_of_its_first_parents() {
    let (repo, [left, head, _]) = parted("join-side");
    git_in(&repo, &["checkout", "-q", "-b", "side", &left]);
    let side = laid(&repo, "harness/sides.ts", "a\n");
    git_in(&repo, &["checkout", "-q", "main"]);
    git_in(&repo, &["merge", "-q", "--no-ff", "-m", "m", "side"]);
    let main = git_in(&repo, &["rev-parse", "HEAD"]);
    let within = git_in(&repo, &["merge-base", "--is-ancestor", &side, &main]);
    let tree = tree_of(&repo, &side, &head);
    let said = asked(
        "side",
        &repo,
        Some(&word(&side, &head, &tree)),
        &head,
        &main,
    );
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(within, "", "the case's main doesn't hold its side");
    assert!(
        said.as_ref()
            .is_err_and(|why| why.contains("which is none of origin's main's first parents")),
        "a main origin's main holds by a side alone was taken for one of its first \
         parents: {said:?}"
    );
}

/// Nine lines of a file, the first and the last as given.
fn lines(first: &str, last: &str) -> String {
    format!("{first}\n2\n3\n4\n5\n6\n7\n8\n{last}\n")
}

/// A repository named for `name` whose head and main each moved
/// another line of the one file `harness/both.ts`: the repository,
/// the head and main.
fn one_file(name: &str) -> (PathBuf, [String; 2]) {
    let repo = scratch(name);
    fs::write(repo.join("w"), "").unwrap();
    git_in(&repo, &["add", "w"]);
    laid(&repo, "harness/both.ts", &lines("1", "9"));
    git_in(&repo, &["checkout", "-q", "-b", "topic"]);
    let head = laid(&repo, "harness/both.ts", &lines("1", "head"));
    git_in(&repo, &["checkout", "-q", "main"]);
    let main = laid(&repo, "harness/both.ts", &lines("main", "9"));
    (repo, [head, main])
}

/// What a repository's git is set to and what its own list of
/// attributes holds, in a case of a program the join could start:
/// `PROGRAM` stands for one that leaves a trace.
type Named<'a> = (&'a [[&'a str; 2]], &'a str);

/// A repository of [`one_file`] named for `name` with `named` laid in
/// it, after the word of its join was taken: whether git as `words`
/// gives it started the program making the join, then what the join's
/// word is read as and whether that started the program. Nothing of
/// the case is left behind, so a caller asserts after.
fn started_by(
    name: &str,
    (sets, marks): Named<'_>,
    words: fn(&Path) -> std::process::Command,
) -> (bool, Result<Option<Join>, Unjoined>, bool) {
    let (repo, [head, main]) = one_file(name);
    let text = word(&main, &head, &tree_of(&repo, &main, &head));
    let trace = repo.with_extension("started");
    let program = format!("touch '{}'", trace.display());
    for &[key, value] in sets {
        git_in(&repo, &["config", key, &value.replace("PROGRAM", &program)]);
    }
    fs::create_dir_all(repo.join(".git/info")).unwrap();
    fs::write(repo.join(".git/info/attributes"), marks).unwrap();
    let merge = ["merge-tree", "--write-tree", &main, &head];
    let ran = words(&repo).args(merge).output();
    let before = ran.is_ok() && trace.exists();
    let _ = fs::remove_file(&trace);
    let said = asked_whole(name, &repo, Some(&text), &head, &main);
    let after = trace.exists();
    let _ = fs::remove_file(&trace);
    fs::remove_dir_all(&repo).unwrap();
    (before, said, after)
}

// Council 000071, B (F2, F15): the join is merged by words that leave
// the repository's own list of attributes read. A clone that marks a
// file there for a driver its config names had that program started
// by `ready`, with no limit of time, before either plain merge after
// it refused. Council 000074, H: the join's own words are shown to
// start the program, so the refusal is seen to keep something from
// happening; G: the refusal names the one file to take the line out
// of, and isn't said as a fault of the join's word. Council 000077,
// A: the pin of `text` has git look that driver up among the
// repository's own, which the run's words never did, so a driver
// named `text` is started by the join's own merge and by nothing
// before it: what keeps it out is asked beside the merge.
#[test]
fn a_join_is_made_in_no_repository_whose_own_git_starts_a_program_no_pin_reaches() {
    let rows: [(&str, Named<'_>, &str); 2] = [
        (
            "join-named",
            (&[["merge.text.driver", "PROGRAM"]], ""),
            "this tree's git sets merge.text.driver,",
        ),
        (
            "join-marked",
            (&[["merge.probe.driver", "PROGRAM"]], "* merge=probe\n"),
            "this tree's repository marks how a file merges, or whether it is text, in line 1 ",
        ),
    ];
    for (name, named, opens) in rows {
        let (before, said, after) = started_by(name, named, evenly);
        assert!(
            before,
            "{name}: the join's own words started no program here, so the case shows \
             nothing of what its refusal keeps from happening"
        );
        assert_eq!(
            (
                after,
                matches!(&said, Err(Unjoined::Here(why)) if why.starts_with(opens)),
            ),
            (false, true),
            "{name}: a join was merged in a repository whose own git starts a program \
             no pin reaches, so the program was started; or its writer wasn't told, \
             apart from any fault of the join's word, what names it: {said:?}"
        );
    }
}

// Council 000077, D: a word that names another tree than git makes
// here is told what could make the two differ, a run laid in a
// repository whose git merges otherwise, and how that is mended.
#[test]
fn a_join_whose_tree_isnt_the_one_git_makes_here_is_told_what_makes_them_differ() {
    let (repo, [head, main]) = one_file("join-other-tree");
    let other = git_in(&repo, &["rev-parse", &format!("{main}^{{tree}}")]);
    let text = word(&main, &head, &other);
    let said = asked_whole("other-tree", &repo, Some(&text), &head, &main);
    fs::remove_dir_all(&repo).unwrap();
    let opens = "its join.txt names the tree ";
    let ends = "a run whose repository is set otherwise (merge.default, merge.renormalize) \
                names another tree, and is laid again in one that isn't";
    let told = |why: &Unjoined| match why {
        Unjoined::Word(why) => why.starts_with(opens) && why.ends_with(ends),
        Unjoined::Here(_) => false,
    };
    assert!(
        said.as_ref().is_err_and(told),
        "a join's word that names another tree than git makes here was taken, or its \
         writer wasn't told what makes a run name another: {said:?}"
    );
}

// Councils 000071, B, 000074, B, and 000075, A and G: the run's own
// words leave two keys to the repository's config, the driver for a
// file nothing marks and whether a merge makes each file anew by its
// filters, and under either the join started a program of the
// clone's. The join is made with both pinned, so no value of either
// is read: each row shows the run's words start its program, and the
// join made here start none and make the tree the run named.
#[test]
fn a_join_starts_no_program_a_repository_names_for_every_file_and_makes_the_runs_tree() {
    const CLEAN: [&str; 2] = ["filter.probe.clean", "PROGRAM"];
    const SMUDGE: [&str; 2] = ["filter.probe.smudge", "PROGRAM"];
    const ANEW: [&str; 2] = ["merge.renormalize", "true"];
    let rows: [(&str, Named<'_>); 4] = [
        (
            "join-defaulted",
            (
                &[
                    ["merge.probe.driver", "PROGRAM"],
                    ["merge.default", "probe"],
                ],
                "",
            ),
        ),
        (
            "join-spaced",
            (
                &[
                    ["merge. text.driver", "PROGRAM"],
                    ["merge.default", " text"],
                ],
                "",
            ),
        ),
        (
            "join-renormalized",
            (&[CLEAN, SMUDGE, ANEW], "* filter=probe\n"),
        ),
        (
            "join-both",
            (
                &[
                    CLEAN,
                    SMUDGE,
                    ANEW,
                    ["merge.probe.driver", "PROGRAM"],
                    ["merge.default", "probe"],
                ],
                "* filter=probe\n",
            ),
        ),
    ];
    for (name, named) in rows {
        let (before, said, after) = started_by(name, named, as_the_run);
        assert!(
            before,
            "{name}: the run's own words started no program here, so the case shows \
             nothing of what the join's pins keep from happening"
        );
        assert_eq!(
            (after, said.as_ref().is_ok_and(Option::is_some)),
            (false, true),
            "{name}: a join started a program its repository names for every file, or \
             wasn't made as the tree the run named, which the pinned merge makes where \
             the run's repository set neither key: {said:?}"
        );
    }
}

#[test]
fn two_that_moved_one_file_apart_are_joined_as_git_joins_them() {
    let (repo, [head, main]) = one_file("join-one-file");
    let tree = tree_of(&repo, &main, &head);
    let said = asked(
        "one-file",
        &repo,
        Some(&word(&main, &head, &tree)),
        &head,
        &main,
    );
    let both = said.as_ref().ok().and_then(Option::as_ref).map(|join| {
        git_in(
            &repo,
            &["show", &format!("{}:harness/both.ts", join.commit)],
        )
    });
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        both,
        Some(lines("main", "head").trim_end().to_owned()),
        "the join of two that moved one file apart doesn't hold both moves: {said:?}"
    );
}
