//! Whether a kept pass already stands for a candidate, so the train lands
//! it with no run. Each candidate cost one changed-checks run over the
//! join of origin's main and its riders before it landed: by the record's
//! `seconds`, 235 to 617 a train on a quiet machine on 5 December, and
//! 1558 to 1909 at a load of 40 to 60. Most trains carry one rider whose
//! head already holds main's tip, so the merge the train makes holds the
//! tree that head passed at, file for file, and its run builds again
//! what was built.
//!
//! A pass stands for a candidate only when the candidate's tree is the
//! tree of the commit it was kept at, by git's own name for a tree and
//! nothing nearer: two trees a file apart are two trees. With several
//! riders only the join of them all counts, which is the candidate, so a
//! rider's pass stands only where its head already holds every other
//! rider and main's tip. The pass is the one `ready` takes for a head
//! that sits on main, held here to no less: a changed-checks run that
//! built what it named, against a base main holds, kept here or brought
//! from another machine (`ready/passes.rs`); a `needs` asked at that
//! commit, answered by this merge-net from a list that still speaks for
//! main's; and a pass kept at that commit for every VM test it named,
//! one main's quarantine list names included, since a rule that runs
//! nothing excuses nothing. The merge-net asked is the one main builds
//! (`ready/built.rs`), as an older one answers by rules main has left.
//! No rider of the candidate fell at its head, nor did the commit whose
//! pass would stand. Anything short of all of it runs as before the
//! rule.
//!
//! The commits asked are the candidate's riders, then those a record
//! was kept for in the last day, each only where the train's checkout
//! holds it: a join gated by its own commit on another machine and
//! brought here stands as a rider's head does.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::rules::heard::{Judge, named_by_git};
use crate::{gated, ready};

/// The kept pass that stands for a candidate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Stood {
    /// The candidate's tree, as git names it.
    pub tree: String,
    /// The commit that holds the same tree, whose pass stands.
    pub commit: String,
}

/// Where a kept pass is read from.
pub(super) struct Kept<'a> {
    /// The net's state folder.
    pub root: &'a Path,
    /// The train's checkout, which holds the candidate and its riders.
    pub checkout: &'a Path,
    /// nix-offload's folder of passes, a file a commit, where the
    /// machine keeps one.
    pub passed: Option<PathBuf>,
    /// What the merge-net asked was built from, as `build.rs` lists it.
    pub built: &'a str,
}

impl<'a> Kept<'a> {
    /// What this merge-net reads on this machine, for the train whose
    /// state is under `root` and whose checkout is `checkout`.
    pub(super) fn here(root: &'a Path, checkout: &'a Path) -> Self {
        Self {
            root,
            checkout,
            passed: ready::record_of(""),
            built: ready::built::BUILT_FROM,
        }
    }

    /// What passed at `commit`, here or brought from another machine.
    fn record(&self, commit: &str) -> String {
        let own = self.passed.as_ref().map(|folder| folder.join(commit));
        ready::record_in(own.as_deref(), self.root, commit)
    }
}

/// The kept pass that stands for `candidate`, cut on main at `base`
/// from the riders at `merged`, by what is `kept`, or nothing when the
/// candidate runs.
pub(super) fn stood(kept: &Kept, base: &str, candidate: &str, merged: &[String]) -> Option<Stood> {
    let git = |arguments: &[&str]| super::run_git(kept.checkout, arguments);
    if ready::built::older_by(&git, kept.built, base).is_some() {
        return None;
    }
    if merged
        .iter()
        .any(|head| super::fell(kept.root, head).is_some())
    {
        return None;
    }
    let tree = git(&["rev-parse", "--verify", &format!("{candidate}^{{tree}}")]).ok()?;
    let program = named_by_git(kept.built)?;
    // No needs kept yet is none heard, and a file that doesn't read is
    // taken as the same: the candidate then runs, as before the rule.
    let needs = fs::read_to_string(kept.root.join("needs.jsonl")).unwrap_or_default();
    let asked = Asked {
        kept,
        base,
        needs: &needs,
        program: &program,
    };
    holding(kept, &tree, merged)
        .into_iter()
        .find(|commit| asked.passed(commit))
        .map(|commit| Stood { tree, commit })
}

/// The commits that hold `tree` among those whose pass may stand: the
/// riders at `merged`, then those a record was kept for in the last
/// day, each once and only where the checkout holds it.
fn holding(kept: &Kept, tree: &str, merged: &[String]) -> Vec<String> {
    let passed = kept.passed.as_deref();
    let brought = ready::passes::brought(kept.root, "");
    let folders: Vec<&Path> = passed.into_iter().chain([brought.as_path()]).collect();
    let mut commits = merged.to_vec();
    // A record's name goes to git as a commit's, so only one that reads
    // as a commit's name is asked of it.
    let named = |name: &String| name.bytes().all(|byte| byte.is_ascii_hexdigit());
    for recent in ready::recent_in(&folders).into_iter().filter(named) {
        if !commits.contains(&recent) {
            commits.push(recent);
        }
    }
    let said = crate::logged(kept.checkout, &commits, &["--format=%H %T"]).unwrap_or_default();
    said.lines()
        .filter_map(|line| line.split_once(' '))
        .filter(|(_, held)| *held == tree)
        .map(|(commit, _)| commit.to_owned())
        .collect()
}

/// What a commit holding the candidate's tree is asked, and by whom.
struct Asked<'a> {
    kept: &'a Kept<'a>,
    /// Origin's main, which the candidate was cut on.
    base: &'a str,
    /// Every `needs` kept, as `needs.jsonl` holds them.
    needs: &'a str,
    /// The name git gives what the merge-net asked was built from.
    program: &'a str,
}

impl Asked<'_> {
    /// Whether `commit` holds the pass `ready` takes for a head that
    /// sits on main: a gate that built what it named there, a `needs`
    /// this merge-net answered there, and every VM test it named.
    fn passed(&self, commit: &str) -> bool {
        let checkout = self.kept.checkout;
        if super::fell(self.kept.root, commit).is_some() {
            return false;
        }
        let record = self.kept.record(commit);
        let on_main = |base: &str| {
            super::run_git(checkout, &["merge-base", "--is-ancestor", base, self.base]).is_ok()
        };
        if !ready::built_there(&record, &on_main) {
            return false;
        }
        let Ok(files) = crate::touched_in(checkout, self.base, commit) else {
            return false;
        };
        let judge = Judge::in_repo(checkout, self.base, &files);
        let speaks = |head: &str, list: Option<&str>| judge.speaks(head, list);
        let heard = gated::heard_at(self.needs, &[commit], Some(self.program), &speaks);
        let Some(named) = heard.and_then(|heard| heard.named) else {
            return false;
        };
        // No quarantine list is given, so none of the tests named is
        // excused and each is owed its pass.
        let owed = ready::passes::owed(&named, &[record], &Value::Null);
        owed.nothing()
    }
}

/// What the train says as it lands `candidate` on the pass that
/// `stood` for it, each named whole, as the record names them.
pub(super) fn said(candidate: &str, stood: &Stood) -> String {
    format!(
        "the candidate {candidate} holds the tree {}, which is the tree of {}, where \
         changed-checks and each VM test needs named passed, so the train lands it on that \
         pass with no run",
        stood.tree, stood.commit
    )
}

#[cfg(test)]
#[path = "stood_tests.rs"]
mod tests;
