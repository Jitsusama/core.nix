//! A head main moved the harness under merges on main's rules too,
//! passed over the folder git makes of the two.
//!
//! The harness's gate runs a head's folder as it stands, so where
//! main has moved `harness/` since the head left it, what would land
//! is a folder no gate ran. A kept run told `MERGED=1`
//! (`harness/scripts/hgate-run.sh`) weighs that folder: where main
//! and the head moved no path of it both, every file in it is one a
//! gate judged, on one side or the other, and the run checks out what
//! git makes of the two and runs main's copy of the rules that read
//! the folder whole, `merged-rules.sh` among its scripts. At an end of
//! 0 it leaves `merged-HEAD8.log` in its `out`, three lines: `head
//! SHA main SHA merged TREE`, `rules ID` and `rc=0`, the tree being
//! the folder's in what git made and the id the one git gives the
//! copy of the rules that ran.
//!
//! The file is read from the folder `HARNESS_MERGED_OUT` names, apart
//! from the pass's, since such a run empties its `out` as it starts.
//! It lets a head by where it names that head, a main whose
//! `harness/` is origin's main's still, the folder git makes here of
//! origin's main and the head, and the id git gives origin's main's
//! copy of the rules. That the two moved no path of the folder both
//! is asked of git here as well, though the run refuses such a pair:
//! the file is all that is read of the run.
//!
//! It stands beside the head's own pass and never in its place: that
//! is read from `HARNESS_GATE_OUT` as ever, over whichever base its
//! run named. What neither weighs is the tests a change on one side
//! reaches through a file the other moved, which the net runs after
//! the merge. A main that holds no such rules offers no such run, and
//! a head is then told what it was before there was one.
//!
//! Nothing signs the file. The head's own tests run beside the folder
//! it is written in, so it is the head's word as much as the run's,
//! as a gate's log is.

use std::fs;
use std::path::Path;

use super::{JUDGED, folder_at};
use crate::state::short;

/// The word naming the `out` folder a merged run left.
pub const FOLDER: &str = "HARNESS_MERGED_OUT";

/// The rules a merged run runs, as the tree keeps them.
const RULES: &str = "harness/scripts/merged-rules.sh";

/// Why no merged run lets a head by.
#[derive(Debug, PartialEq, Eq)]
pub enum Unweighed {
    /// Main holds no rules to run over what git makes of two, so no
    /// such run is offered.
    Unoffered,
    /// No such run can speak for the head: why.
    Never(String),
    /// One could, and none read here does: why.
    Not(String),
}

impl Unweighed {
    /// What a head main moved the harness under is told after being
    /// told to be made again on main: nothing, where no such run is
    /// offered.
    pub fn said(&self) -> String {
        match self {
            Self::Unoffered => String::new(),
            Self::Never(why) => format!(
                "; no kept run told `MERGED=1` can weigh the two in that gate's place, since \
                 {why}"
            ),
            Self::Not(why) => format!(
                "; or, since the two moved no path of {JUDGED}/ both, lay a kept run told \
                 `MERGED=1` (`harness/scripts/hgate-run.sh`) in a folder of its own, and ask \
                 again with {FOLDER} naming its `out`, beside the pass's folder, wherever it \
                 was carried back: {why}"
            ),
        }
    }
}

/// What a merged run's file names: the head, the main it was merged
/// with, the folder git made of the two, and the rules that ran.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Weighed<'a> {
    head: &'a str,
    main: &'a str,
    made: &'a str,
    rules: &'a str,
}

/// Whether `name` is an object's whole name, as git writes one.
fn whole(name: &str) -> bool {
    name.len() == 40 && name.bytes().all(|letter| letter.is_ascii_hexdigit())
}

/// What `text`, a merged run's file, names, where it reads as such a
/// run writes it at an end of 0: its three lines and no more, each
/// name an object's whole one.
pub(super) fn read(text: &str) -> Option<Weighed<'_>> {
    let mut lines = text.lines();
    let (first, second, last) = (lines.next()?, lines.next()?, lines.next()?);
    let rules = second.strip_prefix("rules ")?;
    let words: Vec<&str> = first.split(' ').collect();
    let &["head", head, "main", main, "merged", made] = words.as_slice() else {
        return None;
    };
    let shaped = lines.next().is_none() && last == "rc=0";
    (shaped && [head, main, made, rules].into_iter().all(whole)).then_some(Weighed {
        head,
        main,
        made,
        rules,
    })
}

/// The id git gives `main`'s copy of the rules in the repository at
/// `repo`, or none where main holds no such file: what git said where
/// it didn't say.
fn rules_of(repo: &Path, main: &str) -> Result<Option<String>, String> {
    let listed = crate::said_at(repo, &["ls-tree", "--full-tree", main, "--", RULES])?;
    // A line of `ls-tree`: the mode, the kind and the id, then a tab
    // and the path.
    let mut named = listed.split(['\t', ' ']);
    Ok(match (named.next(), named.next(), named.next()) {
        (Some("100644" | "100755"), Some("blob"), Some(id)) => Some(id.to_owned()),
        _ => None,
    })
}

/// The paths of the harness's folder that `main` and `commit` both
/// moved since `commit` left main, in the repository at `repo`, in
/// order, a move read as a path gone and a path come.
fn both_moved(repo: &Path, commit: &str, main: &str) -> Result<Vec<String>, String> {
    let left = crate::git_at(repo, &["merge-base", main, commit])?;
    let moved = |by: &str| {
        let asked = [
            "diff",
            "--name-only",
            "--no-renames",
            "-z",
            &left,
            by,
            "--",
            JUDGED,
        ];
        crate::gits::names(repo, &asked)
    };
    let (mains, heads) = (moved(main)?, moved(commit)?);
    let mut both: Vec<String> = mains.intersection(&heads).cloned().collect();
    both.sort_unstable();
    Ok(both)
}

/// The harness's folder in what git makes of `main` and `commit` in
/// the repository at `repo`, as git names that tree: why none is
/// named where git makes no one tree of them, or didn't say.
fn made_of(repo: &Path, commit: &str, main: &str) -> Result<String, String> {
    let tree = super::super::which::merge_of(repo, main, commit)?
        .ok_or_else(|| "git makes no one tree of origin's main and the head".to_owned())?;
    crate::git_at(
        repo,
        &["rev-parse", "--verify", &format!("{tree}:{JUDGED}")],
    )
}

/// Whether `weighed`, what a merged run's file names, is of `commit`
/// and of what would land on `main` in the repository at `repo`, by
/// main's `rules`: what is wrong with it where it isn't.
fn stands(
    repo: &Path,
    (commit, main): (&str, &str),
    rules: &str,
    weighed: &Weighed,
) -> Result<(), String> {
    if weighed.head != commit {
        return Err(format!(
            "it names the head {}, not this one",
            short(weighed.head)
        ));
    }
    let mains = folder_at(repo, main)?;
    let weighs = folder_at(repo, weighed.main).map_err(|why| {
        format!(
            "the main it names, {}, wasn't read here: {why}",
            short(weighed.main)
        )
    })?;
    if weighs != mains {
        return Err(format!(
            "it was merged with the main {}, and origin's main has moved {JUDGED}/ since, so \
             it weighed a folder that would no longer land: lay the run again",
            short(weighed.main)
        ));
    }
    if weighed.rules != rules {
        return Err(format!(
            "it ran the rules git names {}, and origin's main's copy is {}",
            short(weighed.rules),
            short(rules)
        ));
    }
    let made = made_of(repo, commit, main)?;
    if weighed.made != made {
        return Err(format!(
            "it weighed the folder {}, and what git makes here of origin's main and the head \
             holds {JUDGED}/ as {}",
            short(weighed.made),
            short(&made)
        ));
    }
    Ok(())
}

/// Whether a merged run lets `commit`, which `main` moved the harness
/// under, merge in the repository at `repo`, by the folder `named`:
/// what is told of one that does, and why none does.
pub fn lets(
    repo: &Path,
    commit: &str,
    main: &str,
    named: Option<&Path>,
) -> Result<String, Unweighed> {
    let unread = |why: String| Unweighed::Never(format!("git didn't say what one would: {why}"));
    let Some(rules) = rules_of(repo, main).map_err(unread)? else {
        return Err(Unweighed::Unoffered);
    };
    let both = both_moved(repo, commit, main).map_err(unread)?;
    if let Some(such) = both.first() {
        return Err(Unweighed::Never(format!(
            "both moved {} path(s) of {JUDGED}/ since the head left main, such as {}",
            both.len(),
            super::super::plainly(such)
        )));
    }
    let Some(folder) = named else {
        return Err(Unweighed::Not(format!("{FOLDER} names no folder here")));
    };
    let shown = super::super::plainly(&folder.display().to_string());
    let file = format!("merged-{}.log", commit.get(..8).unwrap_or(commit));
    let not = |why: String| {
        Unweighed::Not(format!(
            "the folder {FOLDER} names, {shown}, lets it by on no such run: {why}"
        ))
    };
    let text = fs::read_to_string(folder.join(&file))
        .map_err(|why| not(format!("its {file} wasn't read ({why})")))?;
    let weighed = read(&text).ok_or_else(|| {
        not(format!(
            "its {file} isn't the three lines a run that ended 0 leaves, `head SHA main SHA \
             merged TREE`, `rules ID` and `rc=0`"
        ))
    })?;
    stands(repo, (commit, main), &rules, &weighed).map_err(not)?;
    Ok(format!(
        "origin's main has moved {JUDGED}/ since the head left it, no path of it the head \
         moved too, and main's rules passed over the folder git makes of the two, {} \
         ({shown}); that main's copies ran, of the gate and of the rules, is its writer's \
         word, and the tests one side's change reaches through a file the other moved are \
         the net's to run after the merge",
        short(weighed.made)
    ))
}

#[cfg(test)]
#[path = "merged_tests.rs"]
mod tests;
