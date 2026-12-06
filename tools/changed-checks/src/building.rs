//! Building the checks a run named: which still need building, and
//! building them on the lent builder while one stands, or here.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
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

/// Build `targets`, each that main quarantines alone after the rest, from
/// the derivations `after` evaluated for them. They're built beside each
/// other, `ALONE_AT_ONCE` at a time, after the rest, so what they share is
/// built once by then. A quarantined check's failure blocks nothing unless
/// its entry names subtests and its log names a failure outside them, or
/// none at all.
pub fn built(
    flake: &str,
    system: &str,
    held: &[Held],
    targets: &[String],
    after: &Derivations,
) -> Result<Built, String> {
    let began = Instant::now();
    let (quarantined, blocking): (Vec<&str>, Vec<&str>) = targets
        .iter()
        .map(String::as_str)
        .partition(|name| quarantine::find(held, name).is_some());
    let mut sent = Sent {
        passed: true,
        there: false,
        bytes: None,
        failed: BTreeSet::new(),
    };
    if !blocking.is_empty() {
        sent = build(flake, system, &blocking, after)?;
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
        sent.there |= alone.there;
        // Each build there sent its own, so the run sent them all.
        sent.bytes = match (sent.bytes, alone.bytes) {
            (Some(before), Some(now)) => Some(before + now),
            (before, now) => before.or(now),
        };
    }
    Ok(Built {
        checks: targets.len(),
        took: began.elapsed(),
        sent,
    })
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
    // store says it doesn't hold, collected since or never registered,
    // is built from the flake, as before.
    let registered = registered(targets, after);
    let (built, failed) = quarantine::heard(
        Command::new("nix")
            .args(["build", "--no-link", "--max-silent-time", SILENT_LONGEST])
            .args(["--keep-going", "-L"])
            .args(PURE)
            .args(standing())
            .args(targets.iter().map(|name| match registered.get(name) {
                Some(derivation) => format!("{derivation}^*"),
                None => format!("{flake}#checks.{system}.{name}"),
            })),
    )
    .map_err(|error| format!("running nix: {error}"))?;
    Ok(Sent {
        passed: built.success(),
        there: false,
        bytes: None,
        failed,
    })
}

/// Those of `targets` to build from the derivation `after` has for
/// them, each with it: one written as a path, whose file is there, and
/// which the store doesn't say it lacks. On 6 December a gate ended red
/// with no build failed: Nix was asked to build a derivation by its
/// path, said it didn't know how to build that path, built the other 151
/// of 152, and ended "failed to obtain derivation of" it. A file in the
/// store's folder isn't a path the store holds, so the store is asked,
/// once, which of the files that are there it doesn't hold, and each it
/// names is said and built from the flake.
///
/// A store that couldn't be asked has said nothing of any of them, so
/// each file is taken at its word, as before the store was asked at
/// all, and why is said once. Building them from the flake would put
/// every check of a gate in one evaluator, past the chunks and the
/// memory guard an evaluation is held to, and a store refuses
/// connections just when many runs are live.
fn registered<'a>(targets: &[&'a str], after: &'a Derivations) -> BTreeMap<&'a str, &'a str> {
    let mut there: BTreeMap<&str, &str> = targets
        .iter()
        .filter_map(|name| Some((*name, after.get(*name)?.as_deref()?)))
        .filter(|(_, derivation)| written_as_a_path(derivation) && Path::new(derivation).exists())
        .collect();
    if there.is_empty() {
        return there;
    }
    let all: Vec<&str> = there.values().copied().collect();
    match unheld(&all) {
        Ok(unheld) => there.retain(|name, derivation| {
            let lacked = unheld.contains(*derivation);
            if lacked {
                eprintln!(
                    "changed-checks: {name}'s derivation {derivation} is a file the store says \
                     it doesn't hold, so {name} is built from the flake"
                );
            }
            !lacked
        }),
        Err(why) => eprintln!(
            "changed-checks: the store couldn't be asked which of the {} derivations kept as \
             files it holds, so each is built from its file: {why}",
            all.len()
        ),
    }
    there
}

/// Whether `derivation` is written as a derivation's path in a store
/// is: from the root, ending `.drv`, in the letters a store path is
/// made of. The flake a run evaluates chooses the word, so one written
/// otherwise is never looked for under the folder the run is in, given
/// to nix-store, which reads one beginning `-` as an option, or said in
/// the log, where one holding a line's end would begin a line of its
/// own. Its check is built from the flake.
fn written_as_a_path(derivation: &str) -> bool {
    let letters = derivation
        .bytes()
        .all(|letter| letter.is_ascii_alphanumeric() || b"+-._?=/".contains(&letter));
    let named = Path::new(derivation).extension() == Some(OsStr::new("drv"));
    derivation.starts_with('/') && named && letters
}

/// Those of `paths` the store says it doesn't hold, or why it couldn't
/// be asked. Told to print them, nix-store names them and ends well, so
/// a run that ends otherwise never answered: without that word nix
/// 2.35.6 fails alike for a path it doesn't hold and a store it can't
/// reach. It takes an option that sets one of Nix's settings anywhere
/// among its words until a `--`, which ends them.
fn unheld(paths: &[&str]) -> Result<BTreeSet<String>, String> {
    answered(
        Command::new("nix-store")
            .args(["--check-validity", "--print-invalid", "--"])
            .args(paths)
            .stdin(Stdio::null())
            .output(),
    )
}

/// What nix-store's run came to: the paths it named, where it ended
/// well, and otherwise why the store was never asked, in the line it
/// said so in or by how it ended. Its own line begins "error:", as a
/// failed build's last line does, so it is given without that, to be
/// said within a line of changed-checks' own: a reader of a red takes
/// each line beginning so for Nix's word on the build.
fn answered(ran: io::Result<Output>) -> Result<BTreeSet<String>, String> {
    let ran = ran.map_err(|error| format!("nix-store couldn't be run: {error}"))?;
    if ran.status.success() {
        let named = String::from_utf8_lossy(&ran.stdout);
        return Ok(named.lines().map(str::to_owned).collect());
    }
    let said = String::from_utf8_lossy(&ran.stderr);
    let why = said
        .lines()
        .find_map(|line| line.strip_prefix("error:"))
        .map(str::trim);
    Err(why.map_or_else(
        || format!("nix-store ended with {}", ran.status),
        |why| format!("nix-store said: {why}"),
    ))
}

/// A stand-in: `command` run and waited on however long it takes.
fn within(mut command: Command, limit: Duration) -> io::Result<Output> {
    let _ = limit;
    command.output()
}

/// A stand-in: whatever was named is taken as asked of.
fn asked_only(named: BTreeSet<String>, asked: &[&str]) -> Result<BTreeSet<String>, String> {
    let _ = asked;
    Ok(named)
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
mod tests;
