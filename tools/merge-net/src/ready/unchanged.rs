//! A head that changes no file.
//!
//! On 8 December #8769's head was a merge whose tree was its merge
//! base's, a commit main already held. Its gate passed in 0.2 s with
//! nothing to build, and `ready` then refused it as never gated: a
//! change with no diff has no patch id, so no run was matched to it,
//! its own included (`earlier/mod.rs`). Merging such a head makes
//! main's own tree, so its own run, which built nothing, is its pass,
//! and what is left of it to judge is its own steps and main itself.
//!
//! What it does change is which commits main holds. A head that
//! merged another's branch and kept none of it (`git merge -s ours`)
//! changes no file either, and merged, main would say it holds that
//! branch: `ready` would answer its writer that nothing of it is left
//! to merge, and a head cut from it would be weighed against a tree
//! main never had. So each commit such a head brings holds its tree.

use std::path::Path;
use std::process::{Command, ExitCode};

use crate::state::{State, short};

/// What git says, run with `arguments` in the repository at `folder`,
/// or why it said nothing.
fn git_at(folder: &Path, arguments: &[&str]) -> Result<String, String> {
    let ran = Command::new("git")
        .arg("-C")
        .arg(folder)
        .args(arguments)
        .output()
        .map_err(|error| format!("git couldn't be run: {error}"))?;
    if ran.status.success() {
        Ok(String::from_utf8_lossy(&ran.stdout).trim().to_owned())
    } else {
        Err(String::from_utf8_lossy(&ran.stderr).trim().to_owned())
    }
}

/// The tree `rev` holds in the repository at `folder`.
fn tree_of(folder: &Path, rev: &str) -> Result<String, String> {
    git_at(
        folder,
        &["rev-parse", "--verify", &format!("{rev}^{{tree}}")],
    )
}

/// Whether merging `commit` into `main`, in the repository at
/// `folder`, makes the tree `main` holds. A merge that conflicts, or
/// that git couldn't make, makes no tree and so not main's. A head
/// with no change since the one commit git names as where it left
/// main can still fail this, where the two meet at more than one.
fn lands_as_mains(folder: &Path, main: &str, commit: &str) -> bool {
    let lands = crate::earlier::merged_tree(folder, main, commit);
    lands.is_some() && lands == tree_of(folder, main).ok()
}

/// The commits `commit` would bring to `main`, in the repository at
/// `folder`, that hold another tree than its own: what a head that
/// changes no file merged in and kept none of, or made and undid.
fn others(folder: &Path, main: &str, commit: &str) -> Result<Vec<String>, String> {
    let own = tree_of(folder, commit)?;
    let range = format!("{main}..{commit}");
    let brought = git_at(folder, &["log", "--format=%H %T", &range])?;
    Ok(brought
        .lines()
        .filter_map(|line| line.split_once(' '))
        .filter(|(_, tree)| *tree != own)
        .map(|(other, _)| other.to_owned())
        .collect())
}

/// What `ready` makes of a head no run of its change is matched to.
#[derive(Debug, PartialEq, Eq)]
enum Judged {
    /// It changed a file, or no run passed at it: refused as a head
    /// never gated.
    Ungated,
    /// It passes by its own run, said so.
    Passes(String),
    /// It changes no file and passed its run, and is refused for this.
    Refused(String),
}

/// What is asked of a head that changes no file, each asked only once
/// the one before it holds.
struct Asks<'a> {
    /// Whether a changed-checks run passed at it.
    gated: &'a dyn Fn() -> bool,
    /// The commits it brings that hold another tree ([`others`]).
    brings: &'a dyn Fn() -> Result<Vec<String>, String>,
    /// Whether merging it makes main's own tree ([`lands_as_mains`]).
    same: &'a dyn Fn() -> bool,
}

/// What `ready` makes of `commit`, which `stands` so against main and
/// changed these `files` since it left it. The run is asked for all
/// the same: it took a fifth of a second, and a head nobody ran
/// anything at is its writer's to gate.
fn judged(stands: &str, commit: &str, files: &[String], asks: &Asks) -> Judged {
    if !files.is_empty() || !(asks.gated)() {
        return Judged::Ungated;
    }
    let head = short(commit);
    let others = match (asks.brings)() {
        Ok(others) => others,
        Err(why) => {
            return Judged::Refused(format!(
                "{head} changes no file, but which commits it would bring to origin's main \
                 couldn't be read, so it isn't passed: {why}"
            ));
        }
    };
    if let Some(first) = others.first() {
        return Judged::Refused(format!(
            "{head} changes no file, but merging it would have origin's main hold {} of its \
             commits with another tree than its own, {} among them, and nothing of what they \
             change: main would be said to hold them, and a head cut from them weighed \
             against a tree main never had. Land what they change as a change of its own, \
             or cut this head without them",
            others.len(),
            short(first)
        ));
    }
    if !(asks.same)() {
        return Judged::Refused(format!(
            "{head} changes no file from where git says it left origin's main, yet merging \
             it doesn't make main's own tree, as where the two meet at more than one commit \
             or git couldn't merge them: take origin's main in, gate that and ask again"
        ));
    }
    Judged::Passes(format!(
        "ready: {stands} and it changes no file, so it lands as origin's main's own tree; \
         changed-checks passed at it with nothing to build"
    ))
}

/// What `ready` answers for `commit`, which no run of its change is
/// matched to: what `passes` makes of the line it is passed by where
/// it changes no file, and else a refusal, of a head never gated
/// unless it is one of its own.
pub fn or_ungated(
    commit: &str,
    main: &str,
    stands: &str,
    files: &[String],
    on_main: &dyn Fn(&str) -> bool,
    passes: &dyn Fn(&str) -> ExitCode,
) -> ExitCode {
    let here = Path::new(".");
    let asks = Asks {
        gated: &|| super::built_there(&super::record(commit), on_main),
        brings: &|| others(here, main, commit),
        same: &|| lands_as_mains(here, main, commit),
    };
    let refusal = match judged(stands, commit, files, &asks) {
        Judged::Passes(said) => return passes(&said),
        Judged::Refused(why) => why,
        Judged::Ungated => super::passes::ungated(&State::from_env().root, commit),
    };
    eprintln!("merge-net: {refusal}");
    ExitCode::FAILURE
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ready::merged::tests::apart;
    use crate::tests::git_in;

    /// What a case answers for the commits a head brings.
    type Brings<'a> = &'a dyn Fn() -> Result<Vec<String>, String>;

    /// A head as a case judges it: its name, the files it changed,
    /// what is answered of it and whether it is judged rightly.
    type Row<'a> = (&'a str, &'a [String], Asks<'a>, &'a dyn Fn(&Judged) -> bool);

    /// A head cut where `main` and `head` meet in `repo`, on a branch
    /// `name`, with one commit that changes nothing.
    fn empty(repo: &Path, name: &str, main: &str, head: &str) -> String {
        let base = git_in(repo, &["merge-base", main, head]);
        git_in(repo, &["checkout", "-q", "-b", name, &base]);
        git_in(repo, &["commit", "-q", "--allow-empty", "-m", "nothing"]);
        git_in(repo, &["rev-parse", "HEAD"])
    }

    #[test]
    fn a_head_that_changes_no_file_lands_as_mains_own_tree_unless_they_meet_twice() {
        // 8 December, #8769: a merge whose tree was its merge base's.
        let (repo, main, head) = apart("unchanged", ("m", "main's\n"), ("h", "the head's\n"));
        let empty = empty(&repo, "empty", &main, &head);
        // A main that took the head in, and a commit of both their
        // parents that kept only main's side: whichever parent git
        // names as where they meet, merging it takes the other's away.
        git_in(&repo, &["checkout", "-q", "main"]);
        git_in(&repo, &["merge", "-q", "--no-edit", &head]);
        let both = git_in(&repo, &["rev-parse", "HEAD"]);
        let kept = format!("{main}^{{tree}}");
        let crossed = git_in(
            &repo,
            &["commit-tree", &kept, "-p", &main, "-p", &head, "-m", "x"],
        );
        assert_eq!(
            (
                lands_as_mains(&repo, &main, &empty),
                lands_as_mains(&repo, &main, &head),
                lands_as_mains(&repo, &both, &crossed),
                lands_as_mains(&repo, &main, "no-such-commit"),
                lands_as_mains(&repo, "no-such-main", &empty),
            ),
            (true, false, false, false, false),
            "a head with no change of its own didn't land as main's tree, or one with a \
             change, one that meets main twice or one git couldn't merge did"
        );
    }

    #[test]
    fn a_head_that_merged_a_branch_and_kept_none_of_it_brings_its_commits() {
        let (repo, main, head) = apart("unchanged-ours", ("m", "main's\n"), ("h", "the head's\n"));
        let empty = empty(&repo, "empty", &main, &head);
        git_in(&repo, &["merge", "-q", "-s", "ours", "--no-edit", &head]);
        let ours = git_in(&repo, &["rev-parse", "HEAD"]);
        assert_eq!(
            (
                others(&repo, &main, &empty),
                others(&repo, &main, &ours),
                others(&repo, &main, "no-such-commit").is_err(),
                others(&repo, "no-such-main", &empty).is_err(),
            ),
            (Ok(Vec::new()), Ok(vec![head]), true, true),
            "an empty commit brought another tree, a merge that kept none of a branch \
             brought none, or commits git couldn't list were read as none"
        );
    }

    #[test]
    fn only_a_gated_head_that_changes_no_file_and_brings_no_other_tree_passes_so() {
        let stands = "abc is behind origin's main, def, and merges as it stands,";
        let moved = ["a-file".to_owned()];
        let (yes, no): (&dyn Fn() -> bool, &dyn Fn() -> bool) = (&|| true, &|| false);
        let (none, some, unread): (Brings, Brings, Brings) = (
            &|| Ok(Vec::new()),
            &|| Ok(vec!["0123456789abcdef".to_owned(), "f".to_owned()]),
            &|| Err("git said no".to_owned()),
        );
        let line = "ready: abc is behind origin's main, def, and merges as it stands, and it \
                    changes no file, so it lands as origin's main's own tree; changed-checks \
                    passed at it with nothing to build";
        let refused = |words: &'static str| move |judged: &Judged| matches!(judged, Judged::Refused(why) if why.contains(words));
        let rows: [Row; 6] = [
            (
                "passes",
                &[],
                Asks {
                    gated: yes,
                    brings: none,
                    same: yes,
                },
                &|judged| *judged == Judged::Passes(line.to_owned()),
            ),
            (
                "changed a file",
                &moved,
                Asks {
                    gated: yes,
                    brings: none,
                    same: yes,
                },
                &|judged| *judged == Judged::Ungated,
            ),
            (
                "no run",
                &[],
                Asks {
                    gated: no,
                    brings: none,
                    same: yes,
                },
                &|judged| *judged == Judged::Ungated,
            ),
            (
                "brings others",
                &[],
                Asks {
                    gated: yes,
                    brings: some,
                    same: yes,
                },
                &refused(
                    "hold 2 of its commits with another tree than its own, 0123456789ab among",
                ),
            ),
            (
                "unread",
                &[],
                Asks {
                    gated: yes,
                    brings: unread,
                    same: yes,
                },
                &refused("couldn't be read, so it isn't passed: git said no"),
            ),
            (
                "another tree",
                &[],
                Asks {
                    gated: yes,
                    brings: none,
                    same: no,
                },
                &refused("doesn't make main's own tree"),
            ),
        ];
        for (row, files, asks, holds) in rows {
            let judged = judged(stands, "abcdef0123456789", files, &asks);
            assert!(holds(&judged), "{row}: wrongly judged as {judged:?}");
        }
    }
}
