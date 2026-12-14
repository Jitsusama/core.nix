//! The cases of a merged run's file: what it must hold to be read,
//! which head, main, rules and folder it must name to let a head by,
//! and which heads no such run is offered.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use super::*;
use crate::ready::harness as gate;
use crate::tests::{git_in, scratch};

/// A repository whose main and whose head each moved a file of the
/// harness since the head left main, and not the same one.
struct Two {
    repo: PathBuf,
    /// Where the head left main.
    left: String,
    head: String,
    main: String,
}

/// What git tracks in `repo`, committed as it stands: the commit.
fn kept(repo: &Path) -> String {
    git_in(repo, &["commit", "-qam", "w"]);
    git_in(repo, &["rev-parse", "HEAD"])
}

/// Such a repository, named for `case`, main holding the rules where
/// `ruled`.
fn two(case: &str, ruled: bool) -> Two {
    let repo = scratch(case);
    fs::create_dir_all(repo.join("harness/scripts")).unwrap();
    fs::write(repo.join("harness/a.ts"), "a\n").unwrap();
    fs::write(repo.join("harness/b.ts"), "b\n").unwrap();
    if ruled {
        fs::write(repo.join("harness/scripts/merged-rules.sh"), "true\n").unwrap();
    }
    git_in(&repo, &["add", "harness"]);
    let left = kept(&repo);
    git_in(&repo, &["checkout", "-q", "-b", "change"]);
    fs::write(repo.join("harness/a.ts"), "the head's\n").unwrap();
    let head = kept(&repo);
    git_in(&repo, &["checkout", "-q", "-"]);
    fs::write(repo.join("harness/b.ts"), "main's\n").unwrap();
    let main = kept(&repo);
    Two {
        repo,
        left,
        head,
        main,
    }
}

impl Two {
    /// The harness's folder in what git makes of `main` and the head.
    fn made(&self, main: &str) -> String {
        let tree = git_in(
            &self.repo,
            &["merge-tree", "--write-tree", main, &self.head],
        );
        git_in(&self.repo, &["rev-parse", &format!("{tree}:harness")])
    }

    /// The id git gives `main`'s copy of the rules.
    fn rules(&self, main: &str) -> String {
        let rules = format!("{main}:harness/scripts/merged-rules.sh");
        git_in(&self.repo, &["rev-parse", &rules])
    }

    /// The three lines a run that weighed the head with `main` leaves.
    fn line(&self, main: &str) -> String {
        format!(
            "head {} main {main} merged {}\nrules {}\nrc=0\n",
            self.head,
            self.made(main),
            self.rules(main)
        )
    }
}

/// A folder of this case's own, named for `case` and as no case's
/// repository is, holding `text` as the merged run's file of `head`.
fn laid(case: &str, head: &str, text: &str) -> PathBuf {
    let folder =
        std::env::temp_dir().join(format!("merge-net-out-of-{case}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the case's folder wasn't made");
    let file = format!("merged-{}.log", head.get(..8).unwrap());
    fs::write(folder.join(file), text).expect("the case's file wasn't written");
    folder
}

/// A whole name, every letter of it `letter`.
fn name(letter: &str) -> String {
    letter.repeat(40)
}

#[test]
fn a_merged_runs_file_is_read_only_as_the_three_lines_an_end_of_zero_leaves() {
    let (head, main, made, rules) = (name("a"), name("b"), name("c"), name("d"));
    let first = format!("head {head} main {main} merged {made}");
    let good = format!("{first}\nrules {rules}\nrc=0\n");
    assert_eq!(
        read(&good),
        Some(Weighed {
            head: &head,
            main: &main,
            made: &made,
            rules: &rules
        }),
        "the three lines a run leaves at an end of 0 weren't read as what they name"
    );
    for (wrong, how) in [
        (
            format!("{first}\nrules {rules}\nrc=1\n"),
            "ends other than 0",
        ),
        (format!("{first}\nrc=0\n"), "names no rules"),
        (format!("{first}\nrules {rules}\n"), "says no end"),
        (
            format!("{first}\nrules {rules}\nrc=0\nrc=0\n"),
            "holds a fourth line",
        ),
        (
            format!("{first} more\nrules {rules}\nrc=0\n"),
            "says more after the folder",
        ),
        (
            format!("head {head} merged {made} main {main}\nrules {rules}\nrc=0\n"),
            "names the main and the folder the other way round",
        ),
        (
            format!("{first}\nrules {}\nrc=0\n", &rules[..39]),
            "names rules by no whole name",
        ),
        (
            format!(
                "head {head} main {main} merged {}\nrules {rules}\nrc=0\n",
                "g".repeat(40)
            ),
            "names a folder by letters git writes none of",
        ),
        (String::new(), "is empty"),
    ] {
        assert_eq!(
            read(&wrong),
            None,
            "a file that {how} was read as a merged run's: {wrong:?}"
        );
    }
}

#[test]
fn a_run_over_what_git_makes_of_main_and_the_head_by_mains_rules_lets_the_head_by() {
    let two = two("merged-lets", true);
    let folder = laid("lets", &two.head, &two.line(&two.main));
    let told = lets(&two.repo, &two.head, &two.main, Some(&folder));
    // Main moves beside the harness: the folder that would land is
    // the one the run weighed still.
    fs::write(two.repo.join("beside"), "b\n").unwrap();
    git_in(&two.repo, &["add", "beside"]);
    let beside = kept(&two.repo);
    let still = lets(&two.repo, &two.head, &beside, Some(&folder));
    let made = two.made(&two.main);
    fs::remove_dir_all(&folder).unwrap();
    fs::remove_dir_all(&two.repo).unwrap();
    for said in [told, still] {
        let told = said.expect("a run over what would land let no head by");
        assert!(
            told.starts_with("origin's main has moved harness/ since the head left it, no path")
                && told.contains(&format!(
                    "the folder git makes of the two, {}",
                    short(&made)
                ))
                && told.contains(&folder.display().to_string())
                && told.ends_with("are the net's to run after the merge"),
            "what a merged run that stands is told names no folder, or not whose word it \
             is: {told}"
        );
    }
}

#[test]
fn a_run_of_another_head_main_rules_or_folder_lets_no_head_by() {
    let two = two("merged-not", true);
    let good = two.line(&two.main);
    let (made, rules) = (two.made(&two.main), two.rules(&two.main));
    let ask = |case: &str, text: &str, main: &str| {
        let folder = laid(case, &two.head, text);
        let said = lets(&two.repo, &two.head, main, Some(&folder));
        fs::remove_dir_all(&folder).unwrap();
        said
    };
    let others = ask("head", &good.replace(&two.head, &two.left), &two.main);
    let unruled = ask("rules", &good.replace(&rules, &name("d")), &two.main);
    let unmade = ask("made", &good.replace(&made, &name("c")), &two.main);
    let unknown = ask("main", &good.replace(&two.main, &name("b")), &two.main);
    // Main moves the harness again, and its rules: a run with the
    // main before weighed a folder that no longer lands.
    fs::write(two.repo.join("harness/scripts/merged-rules.sh"), "false\n").unwrap();
    let moved = kept(&two.repo);
    let stale = ask("stale", &good, &moved);
    fs::remove_dir_all(&two.repo).unwrap();
    for (said, of) in [
        (others, "it names the head"),
        (
            unruled,
            "it ran the rules git names dddddddddddd, and origin's main's copy is",
        ),
        (
            unmade,
            "it weighed the folder cccccccccccc, and what git makes here",
        ),
        (unknown, "the main it names, bbbbbbbbbbbb, wasn't read here"),
        (
            stale,
            "origin's main has moved harness/ since, so it weighed a folder",
        ),
    ] {
        assert!(
            matches!(&said, Err(Unweighed::Not(why)) if why.contains(of)
                && why.contains("HARNESS_MERGED_OUT names")),
            "a run that should let no head by, as {of}, was read as: {said:?}"
        );
    }
}

#[test]
fn a_head_with_no_file_of_a_merged_run_is_told_where_one_is_read_from() {
    let two = two("merged-none", true);
    let empty = laid("none", &two.left, "");
    let said = [
        lets(&two.repo, &two.head, &two.main, None),
        lets(&two.repo, &two.head, &two.main, Some(&empty)),
    ];
    let bad = laid("shape", &two.head, "head a main b merged c\nrc=0\n");
    let shapeless = lets(&two.repo, &two.head, &two.main, Some(&bad));
    fs::remove_dir_all(&empty).unwrap();
    fs::remove_dir_all(&bad).unwrap();
    fs::remove_dir_all(&two.repo).unwrap();
    let file = format!("its merged-{}.log", two.head.get(..8).unwrap());
    for (said, of) in said.into_iter().chain([shapeless]).zip([
        "HARNESS_MERGED_OUT names no folder here".to_owned(),
        format!("{file} wasn't read ("),
        format!("{file} isn't the three lines a run that ended 0 leaves"),
    ]) {
        let Err(unweighed) = &said else {
            panic!("a head with no merged run's file was let by: {said:?}");
        };
        let told = unweighed.said();
        assert!(
            matches!(unweighed, Unweighed::Not(why) if why.contains(&of))
                && told.starts_with("; or, since the two moved no path of harness/ both, lay")
                && told.contains("`MERGED=1` (`harness/scripts/hgate-run.sh`)")
                && told.contains("ask again with HARNESS_MERGED_OUT naming its `out`"),
            "a head with no merged run's file wasn't told {of}, or how one is made: {told}"
        );
    }
}

#[test]
fn a_pair_that_both_moved_a_path_and_a_main_with_no_rules_are_offered_no_merged_run() {
    let both = two("merged-both", true);
    git_in(&both.repo, &["checkout", "-q", "change"]);
    fs::write(both.repo.join("harness/b.ts"), "main's\n").unwrap();
    let alike = kept(&both.repo);
    let folder = laid("both", &alike, &both.line(&both.main));
    let shared = lets(&both.repo, &alike, &both.main, Some(&folder));
    let unread = lets(&both.repo, &name("0"), &both.main, Some(&folder));
    fs::remove_dir_all(&folder).unwrap();
    fs::remove_dir_all(&both.repo).unwrap();
    let bare = two("merged-unruled", false);
    let unoffered = lets(&bare.repo, &bare.head, &bare.main, None);
    fs::remove_dir_all(&bare.repo).unwrap();
    assert!(
        matches!(&shared, Err(Unweighed::Never(why))
            if why == "both moved 1 path(s) of harness/ since the head left main, such as \
                       harness/b.ts"),
        "a path both moved, though they wrote it alike, was weighed by a run: {shared:?}"
    );
    assert!(
        matches!(&unread, Err(Unweighed::Never(why))
            if why.starts_with("git didn't say what one would: ")),
        "a head git can't read was offered a run, or let by: {unread:?}"
    );
    assert_eq!(
        (unoffered, Unweighed::Unoffered.said()),
        (Err(Unweighed::Unoffered), String::new()),
        "a main that holds no rules offered a merged run, or said something of one"
    );
}

#[test]
fn a_head_main_moved_the_harness_under_merges_on_its_pass_and_a_merged_run_read_here() {
    let two = two("merged-here", true);
    let pass = laid(
        "here-pass",
        &two.head,
        &format!(
            "head {} base {} tip none\n{} as 9c1e against 9c1e\nrc=0\n",
            two.head,
            two.left,
            gate::JUDGES
        ),
    );
    let gate = format!("gate-{}.log", two.head.get(..8).unwrap());
    fs::rename(pass.join(gate.replace("gate-", "merged-")), pass.join(gate)).unwrap();
    let merged = laid("here-merged", &two.head, &two.line(&two.main));
    let files = vec!["harness/a.ts".to_owned()];
    let ask = |words: &[(&str, &PathBuf)]| {
        gate::here(&two.repo, &two.head, &two.main, &files, &|word| {
            let named = words.iter().find(|(name, _)| *name == word)?;
            Some(OsString::from(named.1))
        })
    };
    let alone = ask(&[(gate::FOLDER, &pass)]);
    let both = ask(&[(gate::FOLDER, &pass), (FOLDER, &merged)]);
    let unpassed = ask(&[(gate::FOLDER, &merged), (FOLDER, &merged)]);
    for folder in [&pass, &merged] {
        fs::remove_dir_all(folder).unwrap();
    }
    fs::remove_dir_all(&two.repo).unwrap();
    assert!(
        alone.as_ref().is_err_and(|why| why
            .contains("make the head again on origin's main, and run the harness's gate")
            && why.contains("; or, since the two moved no path of harness/ both, lay a kept run")
            && why.ends_with("HARNESS_MERGED_OUT names no folder here")),
        "a head main moved the harness under, with a pass alone, wasn't told both ways \
         on: {alone:?}"
    );
    let told = both
        .expect("a pass and a merged run didn't let the head by")
        .expect("what let the head by wasn't told");
    assert!(
        told.starts_with(&format!(
            "the harness's gate passed at {} ({}), and origin's main has moved harness/ since",
            short(&two.head),
            pass.display()
        )),
        "the two that let the head by weren't told together: {told}"
    );
    assert!(
        unpassed
            .as_ref()
            .is_err_and(|why| why.contains("is no pass of it: it holds no gate-")),
        "a merged run stood in the place of the head's own pass: {unpassed:?}"
    );
}
