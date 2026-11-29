//! A red candidate's riders, built apart. From 10:20 to 11:50 on 28
//! November the train halved a candidate of ten riders whose
//! `mycelium-site-reads-live` failed: five, then two that landed, then one
//! at a time, about 24 minutes a run, while a pull request behind them
//! slipped two hours. The check alone builds in minutes, so once a
//! candidate of more than `FEWEST` riders fails checks the gate names,
//! each rider is merged alone onto the candidate's base and those checks
//! alone are built there, one rider after another on the train's one lent
//! send. The riders whose build fails fall, saying which check and where
//! its words are, and the rest board the next candidate whole.
//!
//! It finds a rider only where its own break shows: the checks pass at
//! the base, built first, so a rider that mends a red main has isn't the
//! only one to pass and leave the rest blamed; a rider's build fails
//! twice, so one flake can't drop it; and at least one rider's passes. A
//! red none of them breaks alone, as two riders breaking it only together
//! do, or one every rider's build shares, as a builder's does, is left to
//! the halving as before. So is a red whose words name no failed check, a
//! VM test among them, which takes a builder's VM lane for many minutes a
//! rider, a check main's quarantine lists, which is known to fail by
//! chance, more than `MOST_CHECKS` checks, or more than `MOST_RIDERS`
//! riders; and a rider that conflicts with the base alone says nothing
//! and stays aboard.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::Merging;
use super::flaky::{self, Lent};
use super::gated::Gated;
use crate::state::short;

/// How many riders a red candidate needs before they're built apart: with
/// two, halving finds the breaker in one run, as building both would.
pub(super) const FEWEST: usize = 3;

/// How many failed checks are built for each rider: more than a few is a
/// red that changed-checks' own run says better than one per rider.
pub(super) const MOST_CHECKS: usize = 4;

/// How many riders a red candidate may carry and still be built apart:
/// the builds run one after another on the train's one send, and past a
/// dozen of a few minutes each, the halving's runs of about 24 minutes
/// find a breaker as soon.
pub(super) const MOST_RIDERS: usize = 12;

/// What a VM test's name, and its run's derivation's, starts with.
const VM_TEST: &str = "vm-";

/// What building a red candidate's riders apart found.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Found {
    /// These riders' builds failed while another's passed, each with the
    /// log of its build: they broke the candidate.
    Breaking(Vec<(String, PathBuf)>),
    /// Nothing told one rider apart, for this reason; the train halves.
    Unfound(String),
}

/// The red candidate's riders, as `cut` merged them, and the commit it
/// was cut on, in the train's `checkout`.
pub(super) struct Riders<'a> {
    /// The train's checkout, at the candidate.
    pub checkout: &'a Path,
    /// The commit the candidate was cut on.
    pub base: &'a str,
    /// The candidate.
    pub candidate: &'a str,
    /// Where the candidate's gate wrote its words.
    pub log: &'a Path,
    /// Each rider the candidate merged, in the order it merged them.
    pub riding: &'a [Merging],
    /// Every test main's quarantine at the base lists, or why it didn't
    /// read.
    pub listed: &'a Result<BTreeSet<String>, String>,
}

/// Build each of `riders` apart, under the net's state `root`, through
/// `git` in the train's checkout and on the builders `lent`: which riders
/// broke the candidate, or why none was told apart.
pub(super) fn find(
    root: &Path,
    riders: &Riders<'_>,
    git: &dyn Fn(&[&str]) -> Result<String, String>,
    lent: &mut dyn Lent,
) -> Found {
    if riders.riding.len() < FEWEST {
        return Found::Unfound(format!("it carried fewer than {FEWEST} riders"));
    }
    if riders.riding.len() > MOST_RIDERS {
        return Found::Unfound(format!("it carried more than {MOST_RIDERS} riders"));
    }
    let checks = match failed_checks(riders, &*lent) {
        Ok(checks) => checks,
        Err(why) => return Found::Unfound(why),
    };
    let wanted: Vec<&str> = checks.iter().map(String::as_str).collect();
    println!(
        "merge-net: the train builds {} for each of the candidate {}'s {} riders apart",
        checks.join(", "),
        short(riders.candidate),
        riders.riding.len()
    );
    let mut build = |commit: &str, named: &str| {
        let log = super::folder(root).join(format!("{}-apart-{named}.log", riders.candidate));
        let (code, words) = lent.build(riders.checkout, ".", &log, &wanted, commit);
        (flaky::at_base(code, &words), log)
    };
    if let Err(why) = git(&[
        "checkout",
        "--quiet",
        "--force",
        "-B",
        "train-apart",
        riders.base,
    ]) {
        return Found::Unfound(format!("the base didn't check out: {why}"));
    }
    match build(riders.base, "base").0 {
        Gated::Passed => {}
        Gated::Red => return Found::Unfound("the base fails them too".to_owned()),
        Gated::Unsent => return Found::Unfound("no builder took the base's build".to_owned()),
    }
    let mut breaking = Vec::new();
    let mut passed = 0;
    for rider in riders.riding {
        let Ok(commit) = alone(git, riders.base, rider) else {
            continue;
        };
        let head = short(&rider.head);
        match build(&commit, &head) {
            (Gated::Passed, _) => passed += 1,
            (Gated::Red, log) => match build(&commit, &format!("{head}-again")).0 {
                Gated::Red => breaking.push((rider.head.clone(), log)),
                Gated::Passed => {
                    return Found::Unfound(format!(
                        "{head}'s build failed and then passed, so the red may be a flake's"
                    ));
                }
                Gated::Unsent => {}
            },
            (Gated::Unsent, _) => {}
        }
    }
    match (breaking.len(), passed) {
        (0, _) => Found::Unfound("no rider's build failed alone".to_owned()),
        (_, 0) => Found::Unfound("no rider's build passed alone".to_owned()),
        _ => Found::Breaking(breaking),
    }
}

/// The checks the candidate's gate failed, as its words say, each plainly
/// named and none a VM test; or why they can't be built apart.
fn failed_checks(riders: &Riders<'_>, lent: &dyn Lent) -> Result<Vec<String>, String> {
    let words = super::words_of(riders.log);
    let failed = flaky::failed_derivations(&words)
        .filter(|failed| !failed.is_empty())
        .ok_or_else(|| "its words name no failed check".to_owned())?;
    let built = flaky::built(&words);
    let added = flaky::added(&words);
    let named = |others: &[String]| lent.named(riders.checkout, ".", others);
    let mut checks = flaky::checks_of(&failed, &built, &added, &named)
        .ok_or_else(|| "a failed derivation is no check its gate built".to_owned())?;
    checks.sort();
    checks.dedup();
    if checks.len() > MOST_CHECKS {
        return Err(format!("more than {MOST_CHECKS} checks failed"));
    }
    if checks.iter().any(|check| check.starts_with(VM_TEST)) {
        return Err("a VM test failed".to_owned());
    }
    let listed = riders.listed.as_ref().map_err(Clone::clone)?;
    if let Some(check) = checks.iter().find(|check| listed.contains(*check)) {
        return Err(format!("{check} is on main's quarantine list"));
    }
    if !checks.iter().all(|check| flaky::plainly_named(check)) {
        return Err("a failed check isn't plainly named".to_owned());
    }
    Ok(checks)
}

/// The commit of `rider` merged alone onto `base` in the train's checkout,
/// as `cut` would merge it; an error, the merge undone, where it conflicts.
fn alone(
    git: &dyn Fn(&[&str]) -> Result<String, String>,
    base: &str,
    rider: &Merging,
) -> Result<String, String> {
    git(&["checkout", "--quiet", "--force", "-B", "train-apart", base])?;
    let merged = git(&[
        "merge",
        "--quiet",
        "--no-ff",
        "--no-edit",
        "-m",
        &rider.subject,
        "-m",
        &rider.title,
        &rider.head,
    ]);
    if let Err(why) = merged {
        git(&["merge", "--abort"])?;
        return Err(why);
    }
    git(&["rev-parse", "HEAD"])
}

#[cfg(test)]
#[path = "apart/tests.rs"]
mod tests;
