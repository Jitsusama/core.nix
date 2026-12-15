//! A gate's pass stands at the merge through what no build compiles.
//!
//! A pass main's moves left stale had each check it named built at
//! the merge, and a VM test's pass stood all the while at a head no
//! more than ninety minutes behind main (`carried.rs`). On 9 December
//! the desktop's writers said what that cost between 05:00 and 07:10
//! UTC: 85 checks built in 17 min 48 s, 81 in a 28 minute ask, 126
//! in a 14 minute one and 101 in a fourth, each because another
//! writer's merge had moved a QML file the change moved too, and each
//! as long again as the gate that had passed. With several writers in
//! one module that was most merges: a wait behind another's merge, a
//! queue once more.
//!
//! The two changes merge with no conflict and each passed. A file
//! both moved that no build compiles is read as it is merged, and a
//! break the two make there is as likely across two files of one
//! module, which never left a pass stale. A kept weighing already
//! stands through such a move for ten minutes. So a pass stands
//! through it too, for as long as a VM test's does: the checks that
//! judge the whole tree are built at the merge, none of those the
//! pass named, and main's own run after the merge reads what the two
//! make together and tells whoever merged since its last pass.
//!
//! What is tied to a build is weighed as before (`Reached::tied`),
//! and so is any file but one of a kind listed here as read as it
//! is merged (`READ_AS_MERGED`). A nix file is none: a check's
//! derivation is read from it, and two edits that merge clean can
//! leave one that no longer evaluates, which stops more than its own
//! check. Nor is what an evaluation or a build may read under
//! another name, a list in JSON or a patch a build applies: a kind
//! is added to the list by whoever has read that none does. Each
//! pass heard this way is a line of `through.jsonl`, marked as a
//! pass's.

use std::path::Path;

use super::Reached;
use crate::ready::overlap::Here;
use crate::state::short;

/// The endings of the files a pass stands through where both moved
/// them: a desktop's QML and the scripts beside it, which the shell
/// reads as it runs, and prose. The four asks of 9 December were
/// each of a QML file.
const READ_AS_MERGED: [&str; 3] = ["qml", "js", "md"];

/// Where a gate's pass is first weighed under the state folder,
/// apart from a VM test's (`first-weighed/` there): a pass that
/// stood early begins no count for a VM test's pass, which is first
/// weighed only once main's moves reach the test.
pub(super) const KEPT: &str = "passes";

/// A pass that stands at the merge: the main its commit parted from,
/// what main has since moved that reaches the change, the line said
/// of it and what a yes says.
#[derive(Debug, PartialEq)]
pub(super) struct Stood {
    pub base: String,
    pub moved: String,
    pub line: String,
    pub said: String,
}

/// Whether the pass at `checked`, a commit that parted from main at
/// `base`, stands at the merge of a head that `stands` so against
/// main, or why its checks are built: `reached` is what main has
/// moved since `base` that reaches the change, and `behind` how many
/// minutes behind main the commit was when first weighed, asked only
/// of a pass that nothing else turns, since asking begins its count.
pub(super) fn stood(
    (stands, checked): (&str, &str),
    base: &str,
    reached: Result<Reached, String>,
    behind: &dyn Fn() -> Result<u64, String>,
) -> Result<Stood, String> {
    let reached = reached.map_err(|why| {
        format!(
            "git didn't say what main has moved since that pass: {}",
            crate::ready::plainly(&why)
        )
    })?;
    // A pass is stale by what reaches it: one that finds none was
    // judged otherwise than it is here, and is weighed.
    if reached.files.is_empty() {
        return Err("what main moved that left the pass stale wasn't found again".to_owned());
    }
    let moved = super::named(&reached.files);
    if reached.tied {
        return Err(format!(
            "main has moved {moved} since that pass, tied to a build"
        ));
    }
    // A name with no ending is its own last part, and is none listed.
    let as_merged = |file: &String| {
        let ending = file.rsplit('.').next();
        ending.is_some_and(|ending| READ_AS_MERGED.contains(&ending))
    };
    if !reached.files.iter().all(as_merged) {
        return Err(format!(
            "main has moved {moved} since that pass, not all of a kind read as it is \
             merged ({}): a nix file, or one an evaluation or a build may read",
            READ_AS_MERGED.join(", ")
        ));
    }
    let behind = behind().map_err(|why| format!("main has moved {moved} since, and {why}"))?;
    let (head, within) = (short(checked), super::super::carried::STANDS_FOR / 60);
    let stood = format!(
        "{head} was {behind} minutes behind main when ready first weighed it, counted \
         from the first merge it lacks, within the {within} a pass stands for, and that \
         weighing holds {within} more"
    );
    Ok(Stood {
        base: base.to_owned(),
        line: format!(
            "the checks that pass named aren't built at the merge: origin's main has since \
             moved {moved}, which the change moved too and no build compiles, and {stood}; \
             main's own run after the merge reads what the two make together"
        ),
        said: format!(
            "ready: {stands} and changed-checks built what it named at {head}, the same \
             change; origin's main has since moved {moved}, which that run didn't see and \
             no build compiles, so the checks it named aren't built again: {stood}, and \
             what the two make together is left to main's own run after the merge"
        ),
        moved,
    })
}

/// [`stood`], of the head `here` in the repository at `repo`, its
/// first weighing kept under the state folder `root` as of `now`:
/// read of the commit that passed, `here.checked`, from where that
/// parted from main. For a head that has taken main in, that is
/// neither the head nor where the head parted: asked of the head,
/// main would seem to have moved less, and the pass to be younger.
pub(super) fn at(
    repo: &Path,
    root: &Path,
    here: &Here,
    stands: &str,
    now: u64,
) -> Result<Stood, String> {
    let behind = || {
        let gated = (here.checked, here.main);
        super::super::carried::minutes_behind(repo, gated, (&root.join(KEPT), now))
    };
    let base = crate::git_at(repo, &["merge-base", here.main, here.checked])?;
    let reached = super::reached_since(repo, here.commit, here.main, &base);
    stood((stands, here.checked), &base, reached, &behind)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::fs;
    use std::process::ExitCode;

    use super::super::{Asks, FRESH_FOR, MEANS, Weighing, keep, merges_by};
    use super::*;

    /// What was built and what a yes said at each ask, each line said,
    /// and the time of each ask at which the pass was asked.
    type Told = (Vec<(Vec<String>, String)>, Vec<String>, Vec<u64>);

    /// What the head `0123abcd` had built and was told at each of
    /// `asks`, its weighings kept under a folder named `name`: each
    /// ask is made at a time, of a pass that stands or not, and main
    /// has moved a file tied to no build. A weighing kept at main
    /// `a1` at 1000 is there where `kept` says so.
    fn asked_of(name: &str, kept: bool, asks: &[(u64, bool)]) -> Told {
        let root = crate::tests::scratch(name);
        let named = vec!["one".to_owned(), "two".to_owned()];
        if kept {
            let weighing = Weighing {
                main: "a1".to_owned(),
                built: named.clone(),
                program: "a-program".to_owned(),
                at: 1000,
                means: MEANS,
            };
            keep(&root, "0123abcd", &weighing).expect("a weighing couldn't be kept");
        }
        let (given, said) = (RefCell::new(Vec::new()), RefCell::new(Vec::new()));
        let asked = RefCell::new(Vec::new());
        let weigh = |named: &[String], said: &str| {
            given.borrow_mut().push((named.to_vec(), said.to_owned()));
            ExitCode::SUCCESS
        };
        for &(now, stands) in asks {
            let pass = || {
                asked.borrow_mut().push(now);
                stands.then(|| Stood {
                    base: "a0".to_owned(),
                    moved: "m".to_owned(),
                    line: "the pass stands".to_owned(),
                    said: "a pass's yes".to_owned(),
                })
            };
            let reached = |_: &str| {
                Ok(Reached {
                    files: vec!["m".to_owned()],
                    tied: false,
                })
            };
            let asks = Asks {
                program: None,
                now,
                reached: &reached,
                say: &|line| said.borrow_mut().push(line.to_owned()),
                through: &|_, _| {},
                pass: &pass,
            };
            let _ = merges_by(&root, "0123abcd", (&named, "yes"), &asks, &weigh);
        }
        // The folder is this case's own.
        let _ = fs::remove_dir_all(&root);
        (given.into_inner(), said.into_inner(), asked.into_inner())
    }

    // Which commit a pass is read of is the whole of what holds a
    // head that took main in to the pass it had: asked here of a
    // real git, as `merges` asks.
    #[test]
    fn a_head_that_took_main_in_is_read_at_the_commit_that_passed() {
        use crate::ready::merged::tests::add;
        use crate::tests::git_in;
        let repo = crate::tests::scratch("pass-at");
        let first = add(&repo, "a.qml", "one\ntwo\nthree\nfour\nfive\n");
        git_in(&repo, &["branch", "topic"]);
        add(&repo, "a.qml", "ONE\ntwo\nthree\nfour\nfive\n");
        git_in(&repo, &["checkout", "-q", "topic"]);
        let passed = add(&repo, "a.qml", "one\ntwo\nthree\nfour\nFIVE\n");
        git_in(&repo, &["merge", "-q", "--no-edit", "main"]);
        let head = git_in(&repo, &["rev-parse", "HEAD"]);
        git_in(&repo, &["checkout", "-q", "main"]);
        let main = add(&repo, "a.qml", "ONE\ntwo\nTHREE\nfour\nfive\n");
        let root = repo.join("state");
        let here = Here {
            commit: &head,
            checked: &passed,
            main: &main,
            shared: &[],
            files: &[],
            heard: &|| None,
            behind: true,
            on_main: &|_| false,
        };

        let stood = at(&repo, &root, &here, "it merges", crate::state::now());

        let counted = root.join(KEPT).join("first-weighed");
        let kept = (counted.join(&passed).exists(), counted.join(&head).exists());
        let beside = root.join("first-weighed").exists();
        // The repository is this case's own.
        let _ = fs::remove_dir_all(&repo);
        let stood = stood.expect("a pass didn't stand through a QML file both moved");
        assert_eq!(
            (stood.base.as_str(), stood.moved.as_str()),
            (first.as_str(), "a.qml"),
            "a head that took main in wasn't read from where its pass parted from main"
        );
        assert!(
            stood.said.contains(short(&passed)),
            "the yes didn't name the commit that passed: {}",
            stood.said
        );
        assert_eq!(
            kept,
            (true, false),
            "the count wasn't kept of the commit that passed, or was kept of the head"
        );
        assert!(
            !beside,
            "a pass's count was kept where a VM test's is, and would begin one's early"
        );
    }

    // The count a pass stands by is a VM test's own (`carried.rs`),
    // asked here of a real git.
    #[test]
    fn how_far_behind_main_a_pass_was_is_counted_from_the_first_merge_it_lacks() {
        use crate::ready::carried::minutes_behind;
        use crate::ready::merged::tests::apart;
        let (repo, main, head) = apart("pass-behind", ("m", "main's\n"), ("h", "the head's\n"));
        // Counted from the date git gave main's commit, so each edge
        // is the minute it says, whatever this machine's clock reads.
        let made = crate::tests::git_in(&repo, &["show", "-s", "--format=%ct", &main]);
        let made: u64 = made
            .trim()
            .parse()
            .expect("git gave no date for main's commit");
        let at = |kept: &str, commit: &str, minutes: u64| {
            let root = repo.join(kept);
            minutes_behind(&repo, (commit, &main), (&root, made + minutes * 60))
        };
        let came = [
            // First weighed half an hour after main's merge, asked
            // again 90 minutes after that, and first weighed at 90.
            at("soon", &head, 30),
            at("soon", &head, 120),
            at("edge", &head, 90),
            // Asked again 91 minutes after its first weighing.
            at("soon", &head, 121),
            // First weighed 91 minutes after main's merge.
            at("late", &head, 91),
            // Main lacks no merge of its own.
            at("soon", &main, 0),
        ];
        // The repository is this case's own.
        let _ = fs::remove_dir_all(&repo);
        let stood: [Result<u64, String>; 3] = [Ok(30), Ok(30), Ok(90)];
        assert_eq!(
            came[..3],
            stood,
            "a pass within its ninety, or at its edge, wasn't counted as it was first weighed"
        );
        let turned = [
            "that weighing holds for",
            "past the 90 a pass stands for",
            "isn't known",
        ];
        for (came, why) in came[3..].iter().zip(turned) {
            assert!(
                came.as_ref().is_err_and(|said| said.contains(why)),
                "a pass stood past its time, or was turned for another cause than {why}: \
                 {came:?}"
            );
        }
    }

    #[test]
    fn a_pass_that_stands_has_none_of_its_checks_built_and_one_that_doesnt_has_all() {
        let (given, said, asked) = asked_of("pass-alone", false, &[(1000, true), (1060, false)]);
        assert_eq!(
            asked,
            [1000, 1060],
            "a pass wasn't asked at each ask no weighing spoke at"
        );
        let named = vec!["one".to_owned(), "two".to_owned()];
        assert_eq!(
            given,
            [
                (Vec::new(), "a pass's yes".to_owned()),
                (named, "yes".to_owned())
            ],
            "a pass that stands had checks built, or one that doesn't had not all of them"
        );
        assert_eq!(
            said,
            ["the pass stands"],
            "a pass that stands wasn't said, or something was said of one that doesn't"
        );
    }

    #[test]
    fn a_pass_is_asked_only_where_no_weighing_speaks_and_is_said_alone_where_it_stands() {
        // Within ten minutes the weighing speaks; past them it speaks
        // no more, and the pass is asked.
        let late = 1000 + FRESH_FOR + 60;
        let asks = [(1060, true), (late, true), (late, false)];
        let (given, said, asked) = asked_of("pass-kept", true, &asks);
        assert_eq!(
            asked,
            [late, late],
            "the pass was asked while a weighing spoke, or not once it spoke no more"
        );
        let built: Vec<&[String]> = given.iter().map(|(named, _)| named.as_slice()).collect();
        assert_eq!(
            (built[0].len(), built[1].len(), built[2].len()),
            (0, 0, 2),
            "what was built over a weighing and a pass wasn't none, none and all"
        );
        assert!(
            given[0]
                .1
                .starts_with("yes; they were built where it landed on a1"),
            "a weighing that speaks wasn't heard before the pass: {}",
            given[0].1
        );
        assert_eq!(
            given[1].1, "a pass's yes",
            "a pass that stands past a weighing's say wasn't what the yes said"
        );
        assert_eq!(
            said[1], "the pass stands",
            "the pass was said with more than its line"
        );
        assert_eq!(
            said.len(),
            3,
            "a line was said beside each ask's own: {said:?}"
        );
        assert!(
            said[2].contains("are built again"),
            "a weighing that speaks no more, over a pass that doesn't stand, wasn't said: {}",
            said[2]
        );
    }

    /// What a pass at `c0ffee`, parted from main at `a1`, is told
    /// where main moved `files` since, `tied` to a build or not, and
    /// it was `behind` so: with whether how far behind was asked.
    fn asked(
        files: &[&str],
        tied: bool,
        behind: Result<u64, &str>,
    ) -> (Result<Stood, String>, bool) {
        let asked = std::cell::Cell::new(false);
        let reached = Reached {
            files: files.iter().map(|&file| file.to_owned()).collect(),
            tied,
        };
        let behind = || {
            asked.set(true);
            behind.map_err(str::to_owned)
        };
        let stood = stood(("it merges", "c0ffee"), "a1", Ok(reached), &behind);
        (stood, asked.get())
    }

    #[test]
    fn a_pass_stands_through_files_both_moved_that_no_build_compiles() {
        let (stood, asked) = asked(&["a.qml", "b.js"], false, Ok(67));
        let stood = stood.expect("a pass didn't stand through files no build compiles");
        assert!(asked, "how far behind main the pass was wasn't asked");
        assert_eq!(
            (stood.base.as_str(), stood.moved.as_str()),
            ("a1", "a.qml, b.js"),
            "a pass that stands didn't keep where it parted from main and what main moved"
        );
        assert!(
            stood.line.contains("aren't built at the merge")
                && stood
                    .line
                    .contains("c0ffee was 67 minutes behind main when ready first weighed it")
                && stood.line.contains("within the 90")
                && stood.line.contains("holds 90 more"),
            "the line of a pass that stands didn't say what isn't built and why: {}",
            stood.line
        );
        assert!(
            stood
                .said
                .starts_with("ready: it merges and changed-checks built")
                && stood.said.contains("aren't built again")
                && stood.said.contains("main's own run after the merge"),
            "the yes of a pass that stands didn't say what was left to main's run: {}",
            stood.said
        );
    }

    #[test]
    fn a_pass_is_weighed_where_a_build_a_nix_file_or_its_age_says_so() {
        let turned = [
            (asked(&["a.rs"], true, Ok(1)), "tied to a build", false),
            (
                asked(&["a.qml", "c/checks.nix"], false, Ok(1)),
                "not all of a kind read as it is merged (qml, js, md)",
                false,
            ),
            (
                asked(&["a.qml", "pkgs/fix.patch"], false, Ok(1)),
                "not all of a kind",
                false,
            ),
            (
                asked(&["a.qml", "bin/qml"], false, Ok(1)),
                "not all of a kind",
                false,
            ),
            (asked(&[], false, Ok(1)), "wasn't found again", false),
            (
                asked(&["a.qml"], false, Err("it was 93 minutes behind")),
                "it was 93 minutes behind",
                true,
            ),
        ];
        for ((stood, asked), why, counted) in turned {
            let said = stood.expect_err("a pass stood that should be weighed");
            assert!(
                said.contains(why),
                "a pass was weighed for another cause: {said}"
            );
            assert_eq!(
                asked, counted,
                "a pass's count began, or didn't, otherwise than it should: {said}"
            );
        }
        let unsaid = stood(
            ("it merges", "c0ffee"),
            "a1",
            Err("no such commit".into()),
            &|| Ok(1),
        );
        assert!(
            unsaid.is_err_and(|why| why.contains("git didn't say")),
            "a pass stood where git didn't say what main moved"
        );
    }
}
