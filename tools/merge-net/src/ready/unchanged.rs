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
//! main never had. So no commit such a head brings may hold what main
//! lacks. That is asked of the head this passes and no other: one that
//! sits on main with a run of its own, or changes a file too, is asked
//! nothing of the commits it brings, as before.

use std::path::Path;
use std::process::ExitCode;

use super::stamped::Stood;
use crate::state::{State, short};

/// What git says, run with `arguments` in the repository at `folder`,
/// or why it said nothing.
fn git_at(folder: &Path, arguments: &[&str]) -> Result<String, String> {
    let ran = crate::gits::git()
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

/// The most commits a head that changes no file may bring: each is
/// merged into main to be weighed, a moment apiece.
const AT_MOST: usize = 200;

/// The commits `commit` would bring to `main`, itself apart, in the
/// repository at `folder`, that hold what main lacks, so that merging
/// one into main makes another tree than main's: what a head that
/// changes no file merged in and kept none of, or made and undid. A
/// merge that took an earlier main in holds nothing main lacks, nor
/// does a commit main landed another way. `Err` where git can't list
/// them, there are more than `at_most`, or no plain merge is made
/// here (`earlier/unpinned.rs`): each would else read as a commit
/// main lacks, and its writer be sent to cut away what has nothing
/// wrong with it.
fn others(folder: &Path, main: &str, commit: &str, at_most: usize) -> Result<Vec<String>, String> {
    let brought = git_at(folder, &["rev-list", &format!("{main}..{commit}")])?;
    let brought: Vec<&str> = brought.lines().filter(|other| *other != commit).collect();
    if brought.len() > at_most {
        return Err(format!(
            "it brings {} commits, and no more than {at_most} are weighed one by one",
            brought.len()
        ));
    }
    crate::earlier::unpinned::refused(folder)?;
    Ok(brought
        .into_iter()
        .filter(|other| !lands_as_mains(folder, main, other))
        .map(str::to_owned)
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
    /// The commits it brings that hold what main lacks ([`others`]).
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
                "{head} changes no file, but the commits it would bring to origin's main \
                 couldn't be weighed, so it isn't passed: {why}"
            ));
        }
    };
    if let Some(first) = others.first() {
        return Judged::Refused(format!(
            "{head} changes no file, but merging it would have origin's main hold {} of its \
             commits whose changes main lacks, {} among them, and nothing of what they \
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

/// What a head at `commit` that no run kept under `root` passed at
/// is refused with, where GitHub was read to hold `stood` on it. A
/// yes there was said where the head was weighed, so its writer is
/// sent to that weighing and isn't told to make the run again here.
/// Without one, the head is told how a run is made or brought.
fn ungated_as(root: &Path, commit: &str, stood: &Stood) -> String {
    if matches!(stood, Stood::Yes(_)) {
        super::passes::yes_unrun_here(commit)
    } else {
        super::passes::ungated(root, commit)
    }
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
        brings: &|| others(here, main, commit, AT_MOST),
        same: &|| lands_as_mains(here, main, commit),
    };
    let refusal = match judged(stands, commit, files, &asks) {
        Judged::Passes(said) => return passes(&said),
        Judged::Refused(why) => why,
        // No run of the head is kept here, so nothing is learnt of it:
        // another machine's may have passed.
        Judged::Ungated => {
            let stood = super::stands::forewarn(commit);
            super::stands::unjudged(ungated_as(&State::from_env().root, commit, &stood))
        }
    };
    eprintln!("merge-net: {refusal}");
    ExitCode::FAILURE
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ready::merged::tests::{add, apart};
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
        // Both its parents are main's, as #8769's were: it brings
        // itself alone, and is asked what it lands as.
        assert_eq!(
            others(&repo, &both, &crossed, AT_MOST),
            Ok(Vec::new()),
            "a merge of two commits main holds brought more than itself"
        );
    }

    #[test]
    fn a_head_that_merged_a_branch_and_kept_none_of_it_brings_its_commits() {
        let (repo, main, head) = apart("unchanged-ours", ("m", "main's\n"), ("h", "the head's\n"));
        let empty = empty(&repo, "empty", &main, &head);
        git_in(&repo, &["merge", "-q", "-s", "ours", "--no-edit", &head]);
        let ours = git_in(&repo, &["rev-parse", "HEAD"]);
        // A head that took main in, and again once main had moved:
        // its first merge holds an earlier main's tree, not its own.
        git_in(&repo, &["checkout", "-q", "-b", "twice", &empty]);
        git_in(&repo, &["merge", "-q", "--no-edit", &main]);
        git_in(&repo, &["checkout", "-q", "main"]);
        let next = add(&repo, "n", "main's next\n");
        git_in(&repo, &["checkout", "-q", "twice"]);
        git_in(&repo, &["merge", "-q", "--no-edit", &next]);
        let twice = git_in(&repo, &["rev-parse", "HEAD"]);
        git_in(&repo, &["checkout", "-q", "main"]);
        let last = add(&repo, "l", "main's last\n");
        assert_eq!(
            (
                others(&repo, &main, &empty, AT_MOST),
                others(&repo, &main, &ours, AT_MOST),
                others(&repo, &last, &twice, AT_MOST),
                lands_as_mains(&repo, &last, &twice),
            ),
            (Ok(Vec::new()), Ok(vec![head]), Ok(Vec::new()), true),
            "an empty commit brought what main lacks, a merge that kept none of a branch \
             brought nothing, or a head that took main in twice brought its first merge"
        );
        assert_eq!(
            (
                others(&repo, &last, &twice, 1).unwrap_or_default(),
                others(&repo, &last, &twice, 1).is_err(),
                others(&repo, &last, &twice, 2).is_ok(),
                others(&repo, &main, "no-such-commit", AT_MOST).is_err(),
                others(&repo, "no-such-main", &empty, AT_MOST).is_err(),
            ),
            (Vec::new(), true, true, true, true),
            "more commits than are weighed, or commits git couldn't list, were read as \
             none, or as many as are weighed weren't"
        );
        // Council 000071, E (F4): where no plain merge is made, each
        // commit a head brings read as one main lacks.
        git_in(&repo, &["config", "merge.text.name", "x"]);
        let unmade = others(&repo, &last, &twice, AT_MOST);
        assert!(
            unmade
                .as_ref()
                .is_err_and(|why| why.contains("sets merge.text.name,")),
            "the commits a head brings were weighed where no plain merge is made, so \
             each read as one main lacks: {unmade:?}"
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
                &refused("hold 2 of its commits whose changes main lacks, 0123456789ab among them"),
            ),
            (
                "unread",
                &[],
                Asks {
                    gated: yes,
                    brings: unread,
                    same: yes,
                },
                &refused("couldn't be weighed, so it isn't passed: git said no"),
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

    #[test]
    fn a_head_whose_yes_github_holds_isnt_told_to_bring_a_run_this_machine_lacks() {
        const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";
        let root = Path::new("/state");
        assert_eq!(
            ungated_as(root, HEAD, &Stood::Yes(None)),
            format!(
                "this machine keeps no changed-checks run of 0123456789ab, whose yes GitHub \
                 holds, so nothing of it is weighed again here and that yes is left as it \
                 stands; ask the keeper of main, by a question that names the head whole, \
                 {HEAD}, to weigh and merge it where its run is kept, or take origin's \
                 main in, pass its gate at that head and merge at that yes"
            ),
            "a head whose yes GitHub holds, with no run of it kept here, is told to run \
             it or to carry a record over by hand, or isn't told whom to ask and with \
             which name"
        );
        for stood in [
            Stood::Unsent,
            Stood::Nothing,
            Stood::Unread("gh api: HTTP 502".to_owned()),
        ] {
            assert_eq!(
                ungated_as(root, HEAD, &stood),
                crate::ready::passes::ungated(root, HEAD),
                "a head with no yes read at GitHub ({stood:?}) and no run kept here isn't \
                 told how a run is made or brought"
            );
        }
    }
}
