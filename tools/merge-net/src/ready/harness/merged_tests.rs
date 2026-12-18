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
/// harness since the head left main, and not the same one, a file of
/// four lines lying beside the folder.
pub(in crate::ready::harness) struct Two {
    pub(in crate::ready::harness) repo: PathBuf,
    /// Where the head left main.
    left: String,
    pub(in crate::ready::harness) head: String,
    pub(in crate::ready::harness) main: String,
}

/// What git tracks in `repo`, committed as it stands: the commit.
pub(in crate::ready::harness) fn kept(repo: &Path) -> String {
    git_in(repo, &["commit", "-qam", "w"]);
    git_in(repo, &["rev-parse", "HEAD"])
}

/// Such a repository, named for `case`, main holding the rules, and
/// the list of what its gate judges by, where `ruled`.
fn two(case: &str, ruled: bool) -> Two {
    let repo = scratch(case);
    fs::create_dir_all(repo.join("harness/scripts")).unwrap();
    fs::write(repo.join("harness/a.ts"), "a\n").unwrap();
    fs::write(repo.join("harness/b.ts"), "b\n").unwrap();
    if ruled {
        fs::write(repo.join("harness/scripts/merged-rules.sh"), "true\n").unwrap();
        let list = repo.join("harness/scripts/judged-by-main.txt");
        fs::write(list, "harness/scripts/**\n").unwrap();
    }
    fs::write(repo.join("beside.ts"), "one\ntwo\nthree\nfour\n").unwrap();
    git_in(&repo, &["add", "harness", "beside.ts"]);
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
    /// The head after `write` changed its tree, and main after `main`
    /// changed its own: this repository with the two moved so.
    fn moved(self, write: &dyn Fn(&Path), main: &dyn Fn(&Path)) -> Self {
        git_in(&self.repo, &["checkout", "-q", "change"]);
        write(&self.repo);
        let head = kept(&self.repo);
        git_in(&self.repo, &["checkout", "-q", "-"]);
        main(&self.repo);
        let main = kept(&self.repo);
        Self { head, main, ..self }
    }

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
    pub(in crate::ready::harness) fn line(&self, main: &str) -> String {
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
pub(in crate::ready::harness) fn laid(case: &str, head: &str, text: &str) -> PathBuf {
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
            rules: &rules,
            tests: None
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
fn a_merged_runs_file_is_read_with_one_line_counting_the_tests_that_ended_zero() {
    let (head, main, made, rules) = (name("a"), name("b"), name("c"), name("d"));
    let around = |third: &str| {
        format!("head {head} main {main} merged {made}\nrules {rules}\n{third}rc=0\n")
    };
    for (third, count) in [("tests 1 rc=0\n", 1), ("tests 315 rc=0\n", 315)] {
        assert_eq!(
            read(&around(third)).map(|weighed| weighed.tests),
            Some(Some(count)),
            "a file whose third line is {third:?} wasn't read as counting {count} test(s)"
        );
    }
    assert_eq!(
        read(&around("")).map(|weighed| weighed.tests),
        Some(None),
        "the three lines of a run that ran no test were read as counting some"
    );
    for (third, how) in [
        ("tests 0 rc=0\n", "counts no test"),
        ("tests rc=0\n", "counts nothing"),
        ("tests 03 rc=0\n", "counts with a nought before"),
        ("tests +3 rc=0\n", "counts with a sign"),
        ("tests 3 rc=1\n", "says the tests ended other than 0"),
        ("tests 3\n", "says no end of the tests"),
        ("tests 3 rc=0 more\n", "says more after the tests' end"),
        ("tests 3 rc=0\ntests 3 rc=0\n", "counts the tests twice"),
        ("ran 3 rc=0\n", "holds a third line of another kind"),
    ] {
        assert_eq!(
            read(&around(third)),
            None,
            "a file that {how} was read as a merged run's: {third:?}"
        );
    }
    assert_eq!(
        read(&format!("{}tests 3 rc=0\n", around(""))),
        None,
        "a file that counts its tests after its end was read as a merged run's"
    );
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
    // Main moves its rules: a run with the main before ran rules
    // main no longer has.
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
            "it ran the rules git names 27ba77ddaf61, and origin's main's copy is",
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
    // Asked from a folder under the top, the folder is read whole all
    // the same.
    let under = both.repo.join("harness/scripts");
    let beneath = lets(&under, &alike, &both.main, Some(&folder));
    let unread = lets(&both.repo, &name("0"), &both.main, Some(&folder));
    fs::remove_dir_all(&both.repo).unwrap();
    let bare = two("merged-unruled", false);
    let unoffered = lets(&bare.repo, &bare.head, &bare.main, None);
    let unruled = lets(&bare.repo, &bare.head, &bare.main, Some(&folder));
    fs::remove_dir_all(&folder).unwrap();
    fs::remove_dir_all(&bare.repo).unwrap();
    for shared in [shared, beneath] {
        assert!(
            matches!(&shared, Err(Unweighed::Never(why))
                if why == "both moved 1 path(s) of harness/ since the head left main, such \
                           as harness/b.ts"),
            "a path both moved, though they wrote it alike, was weighed by a run: {shared:?}"
        );
    }
    assert!(
        matches!(&unruled, Err(Unweighed::Never(why))
            if why.starts_with("origin's main holds no harness/scripts/merged-rules.sh to run")
                && why.ends_with("the folder HARNESS_MERGED_OUT names is read by nothing")),
        "a folder named where main holds no rules was passed over without a word: {unruled:?}"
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
fn a_file_git_makes_as_neither_left_it_and_a_pair_it_cant_merge_are_offered_no_run() {
    // Main renames a file of the folder that the head changes: with
    // the rename read as one move, neither would have moved the path
    // the other did.
    let renamed = two("merged-renamed", true).moved(
        &|repo| fs::write(repo.join("harness/b.ts"), "b\nthe head's\n").unwrap(),
        &|repo| git_in(repo, &["mv", "harness/b.ts", "harness/c.ts"]).clear(),
    );
    // Main takes a file into the folder that the head changes where it
    // lay: git follows it across the folder's edge.
    let crossed = two("merged-crossed", true).moved(
        &|repo| fs::write(repo.join("beside.ts"), "one\ntwo\nthree\nthe head's\n").unwrap(),
        &|repo| git_in(repo, &["mv", "beside.ts", "harness/d.ts"]).clear(),
    );
    let torn = two("merged-torn", true).moved(
        &|repo| fs::write(repo.join("beside.ts"), "the head's\n").unwrap(),
        &|repo| fs::write(repo.join("beside.ts"), "main's\n").unwrap(),
    );
    let said = [&renamed, &crossed, &torn].map(|two| {
        let said = lets(&two.repo, &two.head, &two.main, None);
        fs::remove_dir_all(&two.repo).unwrap();
        said
    });
    for (said, of) in said.iter().zip([
        "both moved 1 path(s) of harness/ since the head left main, such as harness/b.ts",
        "what git makes of the two holds 1 path(s) of harness/ as neither origin's main nor \
         the head left them, such as harness/d.ts",
        "git makes no one tree of origin's main and the head",
    ]) {
        assert!(
            matches!(said, Err(Unweighed::Never(why)) if why == of),
            "a pair no run can weigh, as {of}, was read as: {said:?}"
        );
    }
}

#[test]
fn a_run_by_the_heads_copy_of_the_rules_lets_no_head_by() {
    let two = two("merged-own-rules", true).moved(
        &|repo| fs::write(repo.join("harness/scripts/merged-rules.sh"), "exit 0\n").unwrap(),
        &|repo| fs::write(repo.join("harness/b.ts"), "main's again\n").unwrap(),
    );
    let own = git_in(
        &two.repo,
        &[
            "rev-parse",
            &format!("{}:harness/scripts/merged-rules.sh", two.head),
        ],
    );
    let text = two.line(&two.main).replace(&two.rules(&two.main), &own);
    let folder = laid("own-rules", &two.head, &text);
    let said = lets(&two.repo, &two.head, &two.main, Some(&folder));
    fs::remove_dir_all(&folder).unwrap();
    fs::remove_dir_all(&two.repo).unwrap();
    assert!(
        matches!(&said, Err(Unweighed::Not(why)) if why.contains(&format!(
            "it ran the rules git names {}, and origin's main's copy is",
            short(&own)
        ))),
        "a run by the head's own copy of the rules let the head by: {said:?}"
    );
}

#[test]
fn a_head_main_moved_the_harness_under_merges_on_its_pass_and_a_merged_run_read_here() {
    let two = two("merged-here", true);
    let passing = |case: &str, base: &str| {
        let pass = laid(
            case,
            &two.head,
            &format!(
                "head {} base {base} tip none\n{} as 9c1e against 9c1e\nrc=0\n",
                two.head,
                gate::JUDGES
            ),
        );
        let gate = format!("gate-{}.log", two.head.get(..8).unwrap());
        fs::rename(pass.join(gate.replace("gate-", "merged-")), pass.join(gate)).unwrap();
        pass
    };
    let pass = passing("here-pass", &two.left);
    let foreign = passing("here-foreign", &name("e"));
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
    let unheld = ask(&[(gate::FOLDER, &foreign), (FOLDER, &merged)]);
    // Main moves one of its judges past the pass's base: a run merged
    // with the main that holds the move met it, and the run before
    // did not.
    let list = two.repo.join("harness/scripts/judged-by-main.txt");
    fs::write(list, "# The gate's own scripts.\nharness/scripts/**\n").unwrap();
    let later = kept(&two.repo);
    let rerun = laid("here-later", &two.head, &two.line(&later));
    let [rejudged, unmet] = [&rerun, &merged].map(|run| {
        gate::here(&two.repo, &two.head, &later, &files, &|word| {
            let folder = if word == gate::FOLDER { &pass } else { run };
            (word == gate::FOLDER || word == FOLDER).then(|| OsString::from(folder))
        })
    });
    for folder in [&pass, &foreign, &merged, &rerun] {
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
    assert!(
        unheld.as_ref().is_err_and(|why| why.contains(
            "is no pass of it: its run judged the head against eeeeeeeeeeee, which \
             origin's main doesn't hold"
        )),
        "a pass over a base main doesn't hold stood beside a merged run: {unheld:?}"
    );
    assert!(
        matches!(&rejudged, Ok(Some(told)) if told.contains("and main's rules passed over")),
        "a judge main moved before the merged run's own main kept the head back: {rejudged:?}"
    );
    let of = format!(
        "lets it by on no such run: origin's main has moved 1 path(s) its gate judges by \
         main's own copy (harness/scripts/judged-by-main.txt) since {}, such as \
         harness/scripts/judged-by-main.txt; {} is the main it was merged with",
        short(&two.main),
        short(&two.main)
    );
    assert!(
        unmet.as_ref().is_err_and(|why| why.contains(&of)),
        "a merged run made before main moved a judge let the head by: {unmet:?}"
    );
}

/// What a run that weighed `two`'s head with `older` says to `main`,
/// a main past it, its file laid in a folder named for `case`.
pub(in crate::ready::harness) fn past(
    two: &Two,
    case: &str,
    (older, main): (&str, &str),
) -> Result<String, Unweighed> {
    let folder = laid(case, &two.head, &two.line(older));
    let said = lets(&two.repo, &two.head, main, Some(&folder));
    fs::remove_dir_all(&folder).unwrap();
    said
}

#[test]
fn a_run_with_an_older_main_stands_where_main_has_since_moved_no_path_the_head_moved() {
    let two = two("merged-past", true);
    // Main moves the harness again, twice, beside what the head moved.
    fs::write(two.repo.join("harness/b.ts"), "main's again\n").unwrap();
    let next = kept(&two.repo);
    fs::write(two.repo.join("harness/b.ts"), "main's once more\n").unwrap();
    let later = kept(&two.repo);
    let told = past(&two, "past", (&two.main, &later));
    let between = past(&two, "past-between", (&next, &later));
    // A run names the folder git made of the head and its own main.
    let text = two
        .line(&two.main)
        .replace(&two.made(&two.main), &two.made(&later));
    let folder = laid("past-made", &two.head, &text);
    let unmade = lets(&two.repo, &two.head, &later, Some(&folder));
    fs::remove_dir_all(&folder).unwrap();
    // A main the head left main at or before weighed nothing of main's.
    let before = past(&two, "past-before", (&two.left, &later));
    // A pull's own commit, which main took in, was never main.
    git_in(&two.repo, &["checkout", "-q", "-b", "pull", &two.left]);
    fs::write(two.repo.join("beside.ts"), "a pull's\n").unwrap();
    let pull = kept(&two.repo);
    git_in(&two.repo, &["checkout", "-q", "main"]);
    git_in(&two.repo, &["merge", "-q", "--no-ff", "-m", "p", "pull"]);
    let took = git_in(&two.repo, &["rev-parse", "main"]);
    let never = past(&two, "past-never", (&pull, &took));
    let (made, at) = (two.made(&two.main), short(&two.main).to_owned());
    fs::remove_dir_all(&two.repo).unwrap();
    let told = told.expect("a run with an older main let no head by");
    assert!(
        told.contains(&format!(
            "main's rules passed over the folder git makes of main {at} and the head, {} (",
            short(&made)
        )) && told.contains(
            "), since which origin's main has moved 1 path(s) of harness/, none of them the \
             head's nor what its gate judges by; that main's copies ran"
        ),
        "a head let by on a run with an older main isn't told which main, or what main \
         moved since: {told}"
    );
    assert!(
        between.is_ok(),
        "a run with a main between the two let no head by: {between:?}"
    );
    for (said, of) in [
        (
            unmade,
            "what git makes here of the main it names and the head holds harness/ as",
        ),
        (
            before,
            "is no commit origin's main was at since the head left it",
        ),
        (
            never,
            "is no commit origin's main was at since the head left it",
        ),
    ] {
        assert!(
            matches!(&said, Err(Unweighed::Not(why)) if why.contains(of)),
            "a run with an older main that should let no head by, as {of}, was read as: \
             {said:?}"
        );
    }
}

#[test]
fn a_run_with_an_older_main_stands_where_main_has_since_moved_of_the_heads_paths_only_the_rules() {
    // Both wrote to a list main gives to the rules alone, which the
    // run weighed; main then writes to it again. On 18 December a head
    // was turned back twice in eighteen minutes, the second time for a
    // folder's note main moved after its run of eleven minutes passed.
    let two = crossed("merged-past-given", Some("data/*.txt\n"), None);
    let list = two.repo.join("harness/data/list.txt");
    fs::write(list, "one\ntwo\nthree\nmain's again\nfive\nmain's\n").unwrap();
    let later = kept(&two.repo);
    let said = past(&two, "past-given", (&two.main, &later));
    let of = format!(
        "main's rules passed over the folder git makes of main {} and the head, {} (",
        short(&two.main),
        short(&two.made(&two.main))
    );
    fs::remove_dir_all(&two.repo).unwrap();
    let told = said.expect(
        "a run was let go for a path main gives to the rules alone, which main moved \
         again since",
    );
    assert!(
        told.contains(&of)
            && told.contains(
                "), since which origin's main has moved 1 path(s) of harness/: 1 the head \
                 moved too, harness/data/list.txt, each given to the rules alone by main's \
                 harness/scripts/both-moved-by-rules.txt, whose rules ran before main moved \
                 it again and not since; none of them is what its gate judges by; that \
                 main's copies ran"
            ),
        "a head let by past a path the rules alone hold isn't told which run stands, \
         which path main moved again, that main's list gives it to the rules, or that \
         no rules ran since: {told}"
    );
}

/// A list among the harness's scripts, by its name there, and what
/// it holds.
pub(in crate::ready::harness) type Listed<'a> = &'a [(&'a str, &'a str)];

/// A repository whose main and whose head each wrote to every one of
/// `files`, paths under the harness's folder, since the head left
/// main, where git makes of each one file of the two that neither
/// left: main holding each list of `mains` among its scripts, and the
/// head each of `heads` as its own word for the same.
pub(in crate::ready::harness) fn crossed_at(
    case: &str,
    files: &[&str],
    mains: Listed<'_>,
    heads: Listed<'_>,
) -> Two {
    let repo = scratch(case);
    let scripts = repo.join("harness/scripts");
    fs::create_dir_all(&scripts).unwrap();
    fs::write(scripts.join("merged-rules.sh"), "true\n").unwrap();
    fs::write(scripts.join("judged-by-main.txt"), "harness/scripts/*.sh\n").unwrap();
    let filled = |text: &str| {
        for file in files {
            let file = repo.join("harness").join(file);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
    };
    filled("one\ntwo\nthree\nfour\nfive\nsix\n");
    git_in(&repo, &["add", "harness"]);
    let left = kept(&repo);
    let wrote = |text: &str, gives: Listed<'_>| {
        filled(text);
        for (list, gives) in gives {
            fs::write(scripts.join(list), gives).unwrap();
            git_in(&repo, &["add", "harness"]);
        }
        kept(&repo)
    };
    git_in(&repo, &["checkout", "-q", "-b", "change"]);
    let head = wrote("the head's\ntwo\nthree\nfour\nfive\nsix\n", heads);
    git_in(&repo, &["checkout", "-q", "-"]);
    let main = wrote("one\ntwo\nthree\nfour\nfive\nmain's\n", mains);
    Two {
        repo,
        left,
        head,
        main,
    }
}

/// Such a repository whose one file is a list among the harness's
/// data: main holding `mains` as what it gives to the rules alone,
/// and the head `heads` as its own word for the same.
fn crossed(case: &str, mains: Option<&str>, heads: Option<&str>) -> Two {
    let mains = mains.map(|gives| ("both-moved-by-rules.txt", gives));
    let heads = heads.map(|gives| ("both-moved-by-rules.txt", gives));
    crossed_at(case, &["data/list.txt"], mains.as_slice(), heads.as_slice())
}

#[test]
fn a_path_both_moved_is_weighed_only_where_mains_own_list_gives_it_to_the_rules() {
    let ask = |case: &str, mains: Option<&str>, heads: Option<&str>| {
        let two = crossed(case, mains, heads);
        let folder = laid(case, &two.head, &two.line(&two.main));
        let said = lets(&two.repo, &two.head, &two.main, Some(&folder));
        fs::remove_dir_all(&folder).unwrap();
        fs::remove_dir_all(&two.repo).unwrap();
        said
    };
    let named = "# lists a rule reads whole\n\n  data/*.txt  \n";
    let given = [
        ask("given-named", Some(named), None),
        ask("given-deep", Some("**/*.txt\n"), None),
    ];
    // A star stops at a slash, by git's own glob, and the head's word
    // for what the rules hold gives nothing.
    let kept_back = [
        ask("given-none", None, None),
        ask("given-other", Some("notes/*.txt\n"), None),
        ask("given-shallow", Some("*.txt\n"), None),
        ask("given-heads", None, Some("**/*.txt\n")),
    ];
    for said in given {
        let told = said.expect("a path main gives to the rules alone kept a run from weighing");
        assert!(
            told.starts_with(
                "origin's main has moved harness/ since the head left it, 1 path(s) of it \
                 the head moved too, each given to the rules alone by main's \
                 harness/scripts/both-moved-by-rules.txt, and no other, and main's rules \
                 passed over the folder git makes of the two, "
            ),
            "a head let by over a path both moved isn't told how many the rules alone \
             hold: {told}"
        );
    }
    for said in kept_back {
        assert!(
            matches!(&said, Err(Unweighed::Never(why))
                if why == "both moved 1 path(s) of harness/ since the head left main, such \
                           as harness/data/list.txt"),
            "a path main's list doesn't name was given to the rules alone: {said:?}"
        );
    }
}

#[test]
fn a_list_naming_a_path_beside_the_harness_or_a_pathspecs_magic_is_read_by_nothing() {
    for pattern in [
        "/harness/data/list.txt",
        "../beside.ts",
        "data/../../beside.ts",
        ":(glob)**",
        "!data/list.txt",
        "^data",
    ] {
        let two = crossed(
            "given-outside",
            Some(&format!("data/*.txt\n{pattern}\n")),
            None,
        );
        let folder = laid("given-outside", &two.head, &two.line(&two.main));
        let said = lets(&two.repo, &two.head, &two.main, Some(&folder));
        fs::remove_dir_all(&folder).unwrap();
        fs::remove_dir_all(&two.repo).unwrap();
        let Err(unweighed) = &said else {
            panic!("a list holding the pattern {pattern} let a head by: {said:?}");
        };
        let of = format!(
            "origin's main's harness/scripts/both-moved-by-rules.txt holds the pattern \
             {pattern}, which is no path under harness/, so the list is read by nothing"
        );
        assert!(
            matches!(unweighed, Unweighed::Never(why) if *why == of)
                && unweighed
                    .said()
                    .starts_with("; no kept run told `MERGED=1` can weigh"),
            "a list holding the pattern {pattern} wasn't refused whole: {unweighed:?}"
        );
    }
}
