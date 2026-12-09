//! The checks main has added since a change's pass, which `ready`
//! builds at the merge where main moved a nix file that left the pass
//! stale.
//!
//! A nix file in a crate the change shares with main is where that
//! crate's checks are made, renamed and wired to what they read, and a
//! check made there since the pass was named by no run. Until 7
//! December such a head took main in and was gated again. For a change
//! to a crate nearly every other reads, each crate's folder is shared,
//! so a nix file moved anywhere closed the road: on 7 December one
//! such head was refused for it twice in forty minutes, each refusal a
//! twenty-minute run at a head that took main in, while main moved
//! again.
//!
//! Nix is asked for the names of the checks at the commit that passed
//! and at what the head lands as, which it says in seconds, where
//! saying which checks build otherwise at the two is a whole
//! evaluation of each, the twenty minutes this is in place of. Each
//! check the merge has that the pass lacked, one main made or renamed
//! anywhere since, is built beside those the pass named
//! (`overlap.rs`), VM tests apart: the net runs those after the merge,
//! as it does all of main's. The names are those at the pass, not at
//! the head: a head that has since taken main in holds main's new
//! checks, and no run named them.
//!
//! Still not built: a check main first made to read the change's files
//! there under the name it had. The net runs it after the merge, as it
//! does one so wired in a nix file outside the shared crates.

use std::path::Path;

use super::carried::{Uncarried, listed};
use super::merged::{Nix, lands_as, stopped_within};
use crate::SYSTEM;
use crate::state::short;

/// How long nix may take to say a commit's checks' names, in seconds:
/// it says them in seconds, so one past five minutes waits on
/// something that isn't coming.
const WITHIN: &str = "300";

/// The way out where asking again ends the same each time.
const OR: &str = ", or take origin's main in, which asks nix nothing of them";

/// `named`, with each check main has added since the pass where a nix
/// file is among `shared`, the files main moved that left the pass
/// stale, and how many of them that is. `added` says the checks, given
/// the file, and is asked only then: it has nix evaluate twice.
pub fn with_added(
    mut named: Vec<String>,
    shared: &[String],
    added: &dyn Fn(&str) -> Result<Vec<String>, Uncarried>,
) -> Result<(Vec<String>, usize), Uncarried> {
    let is_nix = |file: &&String| {
        Path::new(file)
            .extension()
            .is_some_and(|kind| kind == "nix")
    };
    let Some(file) = shared.iter().find(is_nix) else {
        return Ok((named, 0));
    };
    let mut count = 0;
    for check in added(file)? {
        if !named.contains(&check) {
            named.push(check);
            count += 1;
        }
    }
    Ok((named, count))
}

/// The checks what the head `of.1` lands on `main` as has that
/// `of.0`, the commit its pass was at, lacks, VM tests apart, asked of
/// nix since main moved `file`, saying so and what came of it.
pub fn added(of: (&str, &str), main: &str, file: &str) -> Result<Vec<String>, Uncarried> {
    let passed = short(of.0);
    eprintln!("merge-net: {}", asking(file, passed));
    let top = crate::git(&["rev-parse", "--show-toplevel"]).map_err(Uncarried::owed)?;
    let nix = || stopped_within(WITHIN);
    let added = added_by(&nix, (Path::new("."), &top), (of.0, of.1, main))?;
    if added.is_empty() {
        eprintln!(
            "merge-net: the merge has no check that the pass at {passed} lacked, VM tests apart"
        );
    } else {
        eprintln!(
            "merge-net: the merge has these checks that the pass at {passed} lacked, built \
             beside those it named: {}",
            added.join(", ")
        );
    }
    Ok(added)
}

/// What is said before nix is asked what main added since the pass at
/// `passed`, main having moved `file`. A path is the tree's own text,
/// and a newline in one would forge a line of what `ready` says, so
/// it is said plainly ([`super::plainly`]), as what nix says is
/// (`carried.rs`).
fn asking(file: &str, passed: &str) -> String {
    let file = super::plainly(file);
    format!(
        "main has moved {file} since the pass, a nix file among those that left it stale, \
         so nix is asked which checks the merge has that the pass at {passed} lacked, \
         stopped where it hasn't said within {WITHIN} seconds, here"
    )
}

/// As [`added`], of the repository `at.0`, whose checkout `nix` reads
/// at `at.1`, for the commit that passed `of.0`, the head `of.1` and
/// the main `of.2`. Only a pass at the very commit that lands, which
/// main has moved nothing since, has nix asked nothing.
fn added_by(nix: Nix, at: (&Path, &str), of: (&str, &str, &str)) -> Result<Vec<String>, Uncarried> {
    let ((repo, top), (passed, commit, main)) = (at, of);
    let lands = lands_as(repo, main, commit).map_err(Uncarried::owed)?;
    if lands == passed {
        return Ok(Vec::new());
    }
    // Nix fetches nothing a clone lacks. The head and main are whole
    // by now (`stands.rs`); a pass at another commit, which a clone
    // cut without files fetched and never checked out, is not, and
    // nix failing there sent the head to take main in and be gated.
    super::partial::fetched(repo, passed);
    let (at_pass, at_merge) = (names(nix, top, passed)?, names(nix, top, &lands)?);
    newly(&at_pass, at_merge).map_err(Uncarried::owed)
}

/// What nix is given to say the names of the checks at `rev`, a commit
/// of the checkout at `top`.
fn names_args(top: &str, rev: &str) -> Vec<String> {
    vec![
        "eval".to_owned(),
        "--json".to_owned(),
        format!("git+file://{top}?rev={rev}#checks.{SYSTEM}"),
        "--apply".to_owned(),
        "builtins.attrNames".to_owned(),
    ]
}

/// The names of the checks at `rev`, as `nix` says them. A nix that
/// was stopped, killed or never ran says nothing of them, so the ask
/// is made again (`carried.rs`).
fn names(nix: Nix, top: &str, rev: &str) -> Result<Vec<String>, Uncarried> {
    let unsaid = |why: &str| format!("nix didn't say which checks {} has: {why}", short(rev));
    let said = listed(nix, &names_args(top, rev), (WITHIN, OR), &unsaid)?;
    // No flake of this tree is without a check, so a list of none is
    // no answer, and would read as every check the merge has added.
    if said.is_empty() {
        return Err(Uncarried::owed(unsaid("its answer names none")));
    }
    Ok(said)
}

/// Each of the checks `at_merge` that isn't among `at_pass`, VM tests
/// apart. A name nix wouldn't read as one refuses the lot, with the
/// name: each is handed to nix as part of a flake's address.
fn newly(at_pass: &[String], at_merge: Vec<String>) -> Result<Vec<String>, String> {
    let plain = |name: &str| {
        let letters = |letter: char| letter.is_ascii_alphanumeric() || "-_".contains(letter);
        !name.is_empty() && name.chars().all(letters)
    };
    let added: Vec<String> = at_merge
        .into_iter()
        .filter(|check| !check.starts_with("vm-") && !at_pass.contains(check))
        .collect();
    match added.iter().find(|check| !plain(check)) {
        Some(odd) => Err(format!(
            "the merge has a check named {odd:?}, which nix isn't handed as part of a flake's \
             address"
        )),
        None => Ok(added),
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;
    use crate::ready::merged::tests::{apart, stand_in};
    use crate::tests::git_in;

    fn checks(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn only_a_nix_file_that_left_the_pass_stale_has_nix_asked_what_main_added() {
        let named = checks(&["one", "two"]);
        let unasked = |_: &str| -> Result<Vec<String>, Uncarried> {
            panic!("nix was asked what main added, with no nix file among what it moved")
        };
        let plain = checks(&["tools/a/src/main.rs", "tools/a/checks.nix.md", "nix"]);
        assert_eq!(
            with_added(named.clone(), &plain, &unasked),
            Ok((named.clone(), 0)),
            "a pass no nix file left stale wasn't built as it was named"
        );
        let wired = checks(&["tools/a/src/main.rs", "tools/a/checks.nix"]);
        let asked_of = std::cell::RefCell::new(Vec::new());
        let added = |file: &str| {
            asked_of.borrow_mut().push(file.to_owned());
            Ok(checks(&["three", "one"]))
        };
        assert_eq!(
            (with_added(named.clone(), &wired, &added), asked_of.take()),
            (
                Ok((checks(&["one", "two", "three"]), 1)),
                checks(&["tools/a/checks.nix"])
            ),
            "a check main added wasn't built beside those the pass named, once each, or \
             nix wasn't asked once, of the nix file"
        );
        let unsaid = Uncarried {
            again: true,
            ..Uncarried::owed("nix was stopped: ask again".to_owned())
        };
        assert_eq!(
            with_added(named, &wired, &|_| Err(unsaid.clone())),
            Err(unsaid),
            "a nix that said nothing of what main added was read as none added"
        );
    }

    #[test]
    fn the_checks_the_merge_has_that_the_pass_lacked_are_those_main_added() {
        let at_pass = checks(&["one", "two", "vm-a"]);
        assert_eq!(
            newly(&at_pass, checks(&["one", "three", "two", "vm-a", "vm-b"])),
            Ok(checks(&["three"])),
            "a check the pass had, or a VM test, was taken as one main added, or one main \
             added wasn't"
        );
        assert_eq!(
            newly(&at_pass, checks(&["one", "vm-a"])),
            Ok(Vec::new()),
            "a merge that lacks a check the pass had was said to add one"
        );
        let odd = newly(&at_pass, checks(&["one", "a#b"]));
        assert!(
            odd.as_ref().is_err_and(|why| why.contains("\"a#b\"")),
            "a name nix isn't handed was built, or left out in silence: {odd:?}"
        );
    }

    #[test]
    fn nix_is_asked_for_the_names_at_the_pass_and_at_what_the_head_lands_as() {
        let (repo, main, head) = apart("added", ("m", "main's\n"), ("h", "the head's\n"));
        let top = repo.display().to_string();
        // A nix that names one check more away from the commit named:
        // the flake asked of is its third word.
        let more_away_from = |rev: &str| {
            format!(
                "[ \"$1 $2 $4 $5\" = 'eval --json --apply builtins.attrNames' ] || exit 3; \
                 case \"$3\" in git+file://{top}?rev={rev}#checks.{SYSTEM}) echo '[\"one\"]';; \
                 *) echo '[\"one\",\"two\"]';; esac"
            )
        };
        let asked = |script: &str, passed: &str, commit: &str| {
            added_by(&|| stand_in(script), (&repo, &top), (passed, commit, &main))
        };
        assert_eq!(
            asked(&more_away_from(&head), &head, &head),
            Ok(checks(&["two"])),
            "a check the merge has that the pass lacked wasn't said, so nix wasn't asked \
             of the pass and of what the head lands as, or not for their checks' names"
        );
        let more_at_main = format!(
            "case \"$3\" in *rev={main}#*) echo '[\"one\",\"two\"]';; *) echo '[\"one\"]';; esac"
        );
        assert_eq!(
            asked(&more_at_main, &head, &head),
            Ok(Vec::new()),
            "nix was asked of main, which isn't what the head lands as"
        );
        // 7 December's council: a head that took main in since its
        // pass holds main's new checks, which no run named.
        git_in(&repo, &["merge", "-q", "--no-ff", "-m", "main in", &main]);
        let took = git_in(&repo, &["rev-parse", "HEAD"]);
        assert_eq!(
            asked(&more_away_from(&head), &head, &took),
            Ok(checks(&["two"])),
            "a head that took main in since its pass had none of main's new checks said, \
             so the names were those at the head, not at the pass"
        );
        assert_eq!(
            asked("exit 3", &main, &main),
            Ok(Vec::new()),
            "nix was asked what main added since a pass at the very commit that lands"
        );
        std::fs::remove_dir_all(&repo).unwrap();
    }

    // Nix fetches nothing a clone lacks: a pass at a commit a clone cut
    // without files never checked out is given its files before nix
    // is asked of it.
    #[test]
    fn a_pass_a_cut_clone_never_checked_out_is_whole_before_nix_reads_it() {
        let (from, clone) = crate::ready::partial::tests::cut("added-cut", "--filter=blob:none");
        let top = clone.display().to_string();
        let [older, head] = ["HEAD~1", "HEAD"].map(|rev| git_in(&clone, &["rev-parse", rev]));
        let lacks = || {
            let listed = ["rev-list", "--objects", "--no-walk", "--missing=print"];
            let said = git_in(&clone, &[&listed[..], &[&older]].concat());
            said.lines().filter(|line| line.starts_with('?')).count()
        };
        let lacked = lacks();
        let names = || stand_in("echo '[\"one\"]'");
        let added = added_by(&names, (&clone, &top), (&older, &head, &head));
        let left = lacks();
        for repo in [&from, &clone] {
            std::fs::remove_dir_all(repo).unwrap();
        }
        assert_eq!(
            (lacked, left),
            (1, 0),
            "the clone didn't lack the one file of the older commit to begin with, or \
             still lacked it once nix had been asked of the pass there"
        );
        assert_eq!(
            added,
            Ok(Vec::new()),
            "a pass in a clone cut without files wasn't asked of as any other is"
        );
    }

    #[test]
    fn a_nix_that_says_no_names_is_told_apart_from_one_that_names_none_added() {
        let (repo, main, head) = apart("added-unsaid", ("m", "main's\n"), ("h", "the head's\n"));
        let top = repo.display().to_string();
        let of = (head.as_str(), head.as_str(), main.as_str());
        let asked = |script: &str| added_by(&|| stand_in(script), (&repo, &top), of);
        // Whether the ask is made again, and what the refusal holds.
        let unsaid = [
            ("exit 124", true, "stopped, not done within 300 seconds"),
            ("kill -9 $$", true, "ended by a signal"),
            ("exit 127", true, "didn't run here"),
            (
                "echo 'error: no flake' >&2; exit 1",
                false,
                "error: no flake",
            ),
            ("echo nonsense", false, "its answer doesn't read"),
            ("echo '[]'", false, "its answer names none"),
        ];
        // A nix that names the pass's checks, and runs the row's
        // script only when asked of what the head lands as.
        let later = |script: &str| {
            format!("case \"$3\" in *rev={head}#*) echo '[\"one\"]';; *) {script};; esac")
        };
        for (script, again, why) in unsaid {
            let (first, second) = (asked(script), asked(&later(script)));
            let unsaid = |said: &Result<Vec<String>, Uncarried>, of_the_pass: bool| {
                said.as_ref().is_err_and(|said| {
                    said.again == again
                        && said.why.starts_with("nix didn't say which checks ")
                        && said.why.contains(why)
                        && said.why.contains(short(&head)) == of_the_pass
                        && (!again || said.why.ends_with(OR))
                })
            };
            assert!(
                unsaid(&first, true) && unsaid(&second, false),
                "a nix that ran {script:?}, of the pass or of what the head lands as, was \
                 read as naming the checks, or wasn't said so, with this ask's own way \
                 out: {first:?} {second:?}"
            );
        }
        let unstarted = added_by(&|| Command::new("/nonexistent/timeout"), (&repo, &top), of);
        assert!(
            unstarted.as_ref().is_err_and(|said| said.again
                && said.why.contains("didn't run here (")
                && said.why.ends_with(OR)),
            "a nix that couldn't be started was read as naming the checks: {unstarted:?}"
        );
        assert_eq!(
            asked("echo '[\"one\"]'"),
            Ok(Vec::new()),
            "a nix that names the same checks at the pass and at the merge was said to \
             name one added"
        );
        let forged = asking("a\nready: yes.nix", "c1");
        assert!(
            forged.starts_with("main has moved a ready: yes.nix since the pass, ")
                && !forged.contains('\n'),
            "a path that holds a newline began a line of its own: {forged:?}"
        );
        std::fs::remove_dir_all(&repo).unwrap();
    }
}
