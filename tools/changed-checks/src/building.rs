//! Building the checks a run named: which still need building, and
//! building them on the lent builder while one stands, or here.

use std::collections::BTreeSet;
use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use crate::checks::Derivations;
use crate::evaluating::PURE;
use crate::quarantine::{self, Held};
use crate::there::{self, Sent};
use crate::{offload_dir, run, state};

/// The seconds a check built here may print nothing before Nix fails it,
/// as nix-offload's `there` gives every build it sends. A build here goes
/// to the standing builders too, which a hung one would otherwise hold,
/// with every run waiting on it, for good. An hour is chosen wide, so a
/// check that's only slow isn't failed.
const SILENT_LONGEST: &str = "3600";

/// Set on the far side's run to the checks that passed at its commit
/// already, which it builds none of again (`passed_at` says how).
const PASSED: &str = "CHANGED_CHECKS_PASSED";

/// Those of the checks a comparison moved that `passed` doesn't say passed
/// at the commit already, saying of each it leaves out, when building, that
/// it isn't built again.
pub fn unpassed(
    moved: &[&str],
    passed: &[String],
    commit: Option<&str>,
    building: bool,
) -> Vec<String> {
    moved
        .iter()
        .copied()
        .filter(|name| {
            let already = passed.iter().any(|check| check == name);
            if already && building {
                let short = commit.and_then(|commit| commit.get(..12));
                eprintln!(
                    "changed-checks: {name} passed at {} already, so it isn't built again",
                    short.unwrap_or_default()
                );
            }
            !already
        })
        .map(str::to_owned)
        .collect()
}

/// A build of the checks a run named: how many, how long it took, and how
/// it ended.
pub struct Built {
    pub checks: usize,
    pub took: Duration,
    pub sent: Sent,
}

/// How many checks main quarantines are built at once, each alone. On 30
/// November one gate built five of them one after another, for 27 of its
/// 39 minutes, while the builder had room for all five.
const ALONE_AT_ONCE: usize = 6;

/// Build `targets` from the derivations `after` evaluated for them, in
/// the order `ordered` gives: main's quarantine and the repository's
/// rules (`rules.rs`). The rules are built first, and one that fails ends
/// the build there, since every rule reads the whole tree and takes about
/// a minute, where the rest may take an hour. Each check main quarantines
/// is built alone after the rest, `ALONE_AT_ONCE` beside each other, so
/// what they share is built once by then. A quarantined check's failure
/// blocks nothing unless its entry names subtests and its log names a
/// failure outside them, or none at all.
pub fn built(
    flake: &str,
    system: &str,
    (held, rules): (&[Held], &BTreeSet<String>),
    targets: &[String],
    after: &Derivations,
) -> Result<Built, String> {
    let began = Instant::now();
    let [first, blocking, quarantined] = ordered(targets, held, rules);
    let mut sent = Sent {
        passed: true,
        there: false,
        bytes: None,
        failed: BTreeSet::new(),
    };
    if !first.is_empty() {
        sent = build(flake, system, &first, after)?;
        if !sent.passed {
            eprintln!("changed-checks: a repository rule failed, so nothing else was built");
            return Ok(Built {
                checks: first.len(),
                took: began.elapsed(),
                sent,
            });
        }
    }
    if !blocking.is_empty() {
        sent = joined(sent, build(flake, system, &blocking, after)?);
    }
    for (name, alone) in each_alone(flake, system, &quarantined, after)? {
        if let Some(entry) = quarantine::find(held, name).filter(|_| !alone.passed) {
            if entry.excuses(&alone.failed) {
                let why = entry.said(&alone.failed);
                eprintln!("changed-checks: {name} failed, but {why}, so it blocks nothing");
            } else {
                let unlisted = entry.unlisted(&alone.failed);
                let which = if unlisted.is_empty() {
                    "no test its log names".to_owned()
                } else {
                    unlisted.join(", ")
                };
                eprintln!(
                    "changed-checks: {name} failed in {which}, which main's quarantine doesn't \
                     excuse, so it blocks"
                );
                sent.passed = false;
            }
        }
        // Whether it blocks is judged above, and its subtests aren't the run's.
        let alone = Sent {
            passed: true,
            failed: BTreeSet::new(),
            ..alone
        };
        sent = joined(sent, alone);
    }
    Ok(Built {
        checks: targets.len(),
        took: began.elapsed(),
        sent,
    })
}

/// `targets` in the order they're built: the repository's rules, then
/// the rest, then those main's quarantine `held` names, which build alone.
/// A quarantined rule is held, since its failure may block nothing.
fn ordered<'a>(
    targets: &'a [String],
    held: &[Held],
    rules: &BTreeSet<String>,
) -> [Vec<&'a str>; 3] {
    let (quarantined, blocking): (Vec<&str>, Vec<&str>) = targets
        .iter()
        .map(String::as_str)
        .partition(|name| quarantine::find(held, name).is_some());
    let (first, blocking) = blocking.into_iter().partition(|name| rules.contains(*name));
    [first, blocking, quarantined]
}

/// The build `before` and the build `after` it, as one: it passed when
/// both did, and each build there sent its own, so it sent them all.
fn joined(before: Sent, after: Sent) -> Sent {
    let mut failed = before.failed;
    failed.extend(after.failed);
    Sent {
        passed: before.passed && after.passed,
        there: before.there || after.there,
        bytes: match (before.bytes, after.bytes) {
            (Some(before), Some(now)) => Some(before + now),
            (before, now) => before.or(now),
        },
        failed,
    }
}

/// Build each of `names` alone, so a failure is known for the check it
/// was, `ALONE_AT_ONCE` beside each other, and say how each ended in the
/// order named. A build that can't be run ends it once those beside it
/// have, so no later one is sent for a run that has already failed.
fn each_alone<'a>(
    flake: &str,
    system: &str,
    names: &[&'a str],
    after: &Derivations,
) -> Result<Vec<(&'a str, Sent)>, String> {
    let mut ended = Vec::new();
    for some in names.chunks(ALONE_AT_ONCE) {
        let these = std::thread::scope(|scope| {
            let started: Vec<_> = some
                .iter()
                .map(|name| scope.spawn(move || build(flake, system, &[name], after)))
                .collect();
            // Every one is joined, so none outlives the scope, before the
            // first that couldn't be run ends the rest.
            let joined: Vec<_> = started
                .into_iter()
                .map(|one| {
                    one.join()
                        .unwrap_or_else(|_| Err("a quarantined check's build panicked".to_owned()))
                })
                .collect();
            joined.into_iter().collect::<Result<Vec<_>, _>>()
        })?;
        ended.extend(some.iter().copied().zip(these));
    }
    Ok(ended)
}

/// Build `targets` on the lent builder while one stands, and otherwise
/// here, each from the derivation `after` evaluated for it.
pub fn build(
    flake: &str,
    system: &str,
    targets: &[&str],
    after: &Derivations,
) -> Result<Sent, String> {
    if there::lent(&offload_dir()) {
        let journal = state().join("nix-offload/there.jsonl");
        match published().and_then(|fetched| there::build(&fetched, system, targets, &journal)) {
            Ok(sent) => return Ok(sent),
            Err(why) => eprintln!("changed-checks: building here, since {why}"),
        }
    }
    // Each check is built from the derivation just evaluated, so no
    // evaluator runs beside the builds: one holds its whole heap until its
    // last build ends, 1.4 to 4 GiB through a VM test. A derivation the
    // store has collected since is built from the flake, as before.
    let (built, failed) =
        quarantine::heard(
            Command::new("nix")
                .args(["build", "--no-link", "--max-silent-time", SILENT_LONGEST])
                .args(["--keep-going", "-L"])
                .args(PURE)
                .args(standing())
                .args(targets.iter().map(
                    |name| match after.get(*name).and_then(Option::as_deref) {
                        Some(derivation) if Path::new(derivation).exists() => {
                            format!("{derivation}^*")
                        }
                        _ => format!("{flake}#checks.{system}.{name}"),
                    },
                )),
        )
        .map_err(|error| format!("running nix: {error}"))?;
    Ok(Sent {
        passed: built.success(),
        there: false,
        bytes: None,
        failed,
    })
}

/// What a build here asks for: the standing builders, where the machine
/// has them. Those are never offered to every build, since they may be
/// machines only public code may reach; core.nix's checks are public code
/// with public inputs alone, which `stands-alone` holds, so they may go
/// there.
///
/// Where the machine has a door to them, the build goes through it, and
/// root's daemon behind it names root's own list of them: an account Nix
/// doesn't trust can't name builders, and one it does could name any. Only
/// without one does the build name the list itself, which Nix heeds only
/// from a trusted account.
pub fn standing() -> Vec<String> {
    let door = standing_door();
    if door.exists() {
        return vec!["--store".to_owned(), format!("unix://{}", door.display())];
    }
    let with_standing = offload_dir().join("machines-with-standing");
    if with_standing.exists() {
        vec![
            "--builders".to_owned(),
            format!("@{}", with_standing.display()),
        ]
    } else {
        Vec::new()
    }
}

/// The door nix-offload's NixOS module opens to the standing builders:
/// `NIX_OFFLOAD_STANDING_DOOR`, or /run/nix-offload-standing.sock.
fn standing_door() -> PathBuf {
    env::var_os("NIX_OFFLOAD_STANDING_DOOR").map_or_else(
        || PathBuf::from("/run/nix-offload-standing.sock"),
        PathBuf::from,
    )
}

/// The flake a builder can fetch the working tree from by itself: its
/// commit, from origin, when the tree is that commit and origin has it.
/// Otherwise why not, since then only this machine has what's built.
pub fn published() -> Result<String, String> {
    let Some(commit) = clean_commit()? else {
        return Err("the working tree differs from its commit".to_owned());
    };
    let short = commit.get(..12).unwrap_or(&commit);
    let on = run(
        "git",
        &["branch", "-r", "--contains", &commit, "--list", "origin/*"],
    )?;
    if on.is_empty() {
        return Err(format!(
            "origin doesn't have {short}; push it to build there"
        ));
    }
    let url = run("git", &["remote", "get-url", "origin"])?;
    Ok(there::fetched(&url, &commit))
}

/// Which checks, by name, `CHANGED_CHECKS_PASSED` says passed at `commit`,
/// the working tree's when it's clean: its commit, then each name. A
/// check that passed at a commit passes there again, so nix-offload, which
/// keeps what passed wherever it was built, says so when it sends a run;
/// told of another commit, or of a tree with changes, it names none.
pub fn passed_at(commit: Option<&str>) -> Vec<String> {
    let told = env::var(PASSED).unwrap_or_default();
    let mut words = told.split_whitespace();
    match (words.next(), commit) {
        (Some(told), Some(commit)) if told == commit => words.map(str::to_owned).collect(),
        _ => Vec::new(),
    }
}

/// The working tree's commit, when nothing in it differs from the commit
/// in what Nix reads: no file git tracks, or has been told of, changed.
pub fn clean_commit() -> Result<Option<String>, String> {
    let changed = run("git", &["status", "--porcelain", "--untracked-files=no"])?;
    if !changed.is_empty() {
        return Ok(None);
    }
    run("git", &["rev-parse", "HEAD"]).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rules_build_first_and_the_quarantined_last_even_a_quarantined_rule() {
        let targets = ["vm-a", "a-rule", "example-laptop", "held-rule"].map(str::to_owned);
        let held = ["vm-a", "held-rule"].map(|test| Held {
            test: test.to_owned(),
            listings: Vec::new(),
        });
        let rules = ["a-rule", "held-rule", "not-moved"]
            .map(str::to_owned)
            .into();
        assert_eq!(
            ordered(&targets, &held, &rules),
            [
                vec!["a-rule"],
                vec!["example-laptop"],
                vec!["vm-a", "held-rule"]
            ],
            "a rule wasn't built first, or a quarantined one wasn't held to the end"
        );
    }

    #[test]
    fn two_builds_joined_pass_only_together_and_sent_what_both_sent() {
        let sent = |passed, bytes: Option<u64>, failed: &[&str]| Sent {
            passed,
            there: bytes.is_some(),
            bytes,
            failed: failed.iter().copied().map(str::to_owned).collect(),
        };
        let both = joined(sent(true, Some(3), &["a"]), sent(false, Some(4), &["b"]));
        assert!(!both.passed, "a failed build joined to a passed one passed");
        assert!(both.there, "a build there joined to another wasn't there");
        assert_eq!(both.bytes, Some(7), "the bytes both sent weren't summed");
        let failed: Vec<_> = both.failed.into_iter().collect();
        assert_eq!(
            failed,
            ["a", "b"],
            "the subtests either failed weren't kept"
        );
        let here = joined(sent(true, None, &[]), sent(true, Some(5), &[]));
        assert!(here.passed, "two passed builds joined failed");
        assert_eq!(here.bytes, Some(5), "one build's bytes alone were lost");
    }
}
