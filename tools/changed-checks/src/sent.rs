//! The whole run sent to another machine, by `nix-offload there
//! --changed`, rather than evaluated and built beside the person's work.
//!
//! Where it goes is nix-offload's to say: a lent builder, or this machine
//! where it builds for itself, which runs four at once and turns the
//! fifth away, saying where to take it. Until 5 December a run turned
//! away so was told here that no builder took it and that `--here` runs
//! it on this machine, which would have run it beside the four, outside
//! their turns. So what nix-offload says of the machine is read
//! (`there --takes`), and such a run is told to go where nix-offload
//! said.
//!
//! Since 8 December a run on such a machine asks to wait for its turn
//! rather than be turned away at once: a writer turned away asked again
//! by hand until a turn was free, where no other machine took the run,
//! which is the waiting done worse. It is still turned away once it has
//! waited nix-offload's longest, and at once where whoever asked set
//! `NIX_OFFLOAD_WAITS_HERE` to something else, to be told where to go.

use std::env;
use std::process::Command;

use crate::building::clean_commit;
use crate::{HERE, ORIGIN_MAIN, Options, first};

/// What `nix-offload there --changed` exits with when nowhere took the
/// run.
const NOT_TAKEN: i32 = 75;

/// The word `nix-offload there --takes` adds on a machine that builds
/// for itself, where a run it takes runs on that machine.
const BUILDS_ITSELF: &str = "builds-itself";

/// The variable, with its value, that has a run wait for its turn on a
/// machine that builds for itself, as nix-offload reads it. A base kept
/// ahead of time sets it: main's keeper asks for it, and no session
/// reads its words to take the run elsewhere, so turned away with the
/// four turns held it left main's base unkept each minute it was asked.
/// So does any run on a machine that builds for itself ([`waits`]).
const WAITS_HERE: (&str, &str) = ("NIX_OFFLOAD_WAITS_HERE", "1");

/// Whether a run asks to wait for its turn: one that keeps a base
/// (`keep_base`), or one on a machine that builds for `itself` whose
/// asker `set` nothing of its own for the variable. What an asker set
/// is left as it is, so a session that would rather be told at once
/// where to take its run says so with any value but the one that waits.
fn waits(keep_base: bool, itself: bool, set: bool) -> bool {
    keep_base || (itself && !set)
}

/// Where a run offered to another machine went.
pub enum Went {
    /// It ran there, and ended so.
    Ended(u8),
    /// It wasn't sent, or nowhere took it, so it runs here if asked to.
    Nowhere,
    /// This machine builds for itself and turned it away, saying where
    /// to take it, having waited its longest for a turn or been asked
    /// not to wait: it isn't run here outside the turns it was kept from.
    TurnedAway,
}

/// The run sent to another machine by `nix-offload there --changed`, and
/// how it ended there, or that it went nowhere: asked to run here,
/// already the far side's, a base whose merge base origin's main doesn't
/// hold, a nix-offload that doesn't take it, edits not yet in a commit,
/// or nowhere that took it. A run that only keeps a base is never worth
/// a builder of its own, so it goes only to one that stands, and needs a
/// nix-offload that takes `--never-ask`.
pub fn elsewhere(options: &Options, root: &str, base: &str, system: &str) -> Result<Went, String> {
    if options.here || env::var_os(HERE).is_some() {
        return Ok(Went::Nowhere);
    }
    // The far side fetches origin's main, so it has any commit main holds,
    // and the merge base is what the comparison starts from either way.
    let holds = Command::new("git")
        .args(["-C", root, "merge-base", "--is-ancestor", base, ORIGIN_MAIN])
        .status()
        .is_ok_and(|status| status.success());
    if options.base != ORIGIN_MAIN && !holds {
        eprintln!(
            "changed-checks: origin's main doesn't hold {}, so the run isn't sent",
            base.get(..12).unwrap_or(base)
        );
        return Ok(Went::Nowhere);
    }
    let Some(takes) = taken(options) else {
        eprintln!("changed-checks: this machine's nix-offload doesn't take the run");
        return Ok(Went::Nowhere);
    };
    // The far side checks a commit, so edits not yet in one would be passed
    // over for the last commit's checks.
    if clean_commit()?.is_none() {
        eprintln!("changed-checks: uncommitted changes aren't sent; commit to send the run");
        return Ok(Went::Nowhere);
    }
    // A cgroup that can't be read names no unit, so the run isn't the
    // net's and one asked to go first is told it waits its turn instead.
    let cgroup = std::fs::read_to_string("/proc/self/cgroup").unwrap_or_default();
    let first = match first::first(options.first, &takes, &cgroup) {
        first::First::Yes => true,
        first::First::No => false,
        first::First::Refused(why) => {
            eprintln!("changed-checks: {why}");
            false
        }
    };
    let itself = said_builds_itself(&takes);
    let asked_of_waiting = env::var_os(WAITS_HERE.0).is_some();
    if itself {
        eprintln!(
            "changed-checks: this machine builds for itself, so nix-offload runs it here in \
             its turn"
        );
    } else {
        eprintln!("changed-checks: sending the run elsewhere; --here runs it on this machine");
    }
    let status = Command::new("nix-offload")
        .arg("there")
        .args(options.keep_base.then_some("--never-ask"))
        .args(first.then_some("--first"))
        .arg("--changed")
        .args(given(options, base, system))
        .envs(waits(options.keep_base, itself, asked_of_waiting).then_some(WAITS_HERE))
        .current_dir(root)
        .status()
        .map_err(|error| format!("running nix-offload: {error}"))?;
    Ok(match status.code() {
        Some(NOT_TAKEN) if itself => Went::TurnedAway,
        Some(NOT_TAKEN) => {
            eprintln!("changed-checks: no builder took the run");
            Went::Nowhere
        }
        Some(code) => Went::Ended(u8::try_from(code).unwrap_or(1)),
        None => Went::Ended(1),
    })
}

/// What this machine's nix-offload says it takes (`there --takes`), a
/// word a line, or none when it doesn't take this run: any run needs
/// `--changed` taken, and one keeping a base `--never-ask` too.
fn taken(options: &Options) -> Option<String> {
    let wanted: &[&str] = if options.keep_base {
        &["changed", "never-ask"]
    } else {
        &["changed"]
    };
    let words = takes().unwrap_or_default();
    wanted
        .iter()
        .all(|word| words.lines().any(|line| line == *word))
        .then_some(words)
}

/// What this machine's nix-offload says it takes, a word a line, or
/// none when it can't be asked: it isn't there to start, or ends badly.
fn takes() -> Option<String> {
    let takes = Command::new("nix-offload")
        .args(["there", "--takes"])
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    takes
        .status
        .success()
        .then(|| String::from_utf8_lossy(&takes.stdout).into_owned())
}

/// Whether nix-offload says this machine builds for itself, so a run it
/// takes runs here in its turn rather than on a lent builder, or none
/// when it couldn't be asked.
pub fn builds_itself() -> Option<bool> {
    takes().map(|takes| said_builds_itself(&takes))
}

/// Whether `takes`, what nix-offload said it takes, says the machine
/// builds for itself.
fn said_builds_itself(takes: &str) -> bool {
    takes.lines().any(|line| line == BUILDS_ITSELF)
}

/// The run's arguments as the far side is given them: its base as the
/// merge base's commit `base`, which a ref named only here, such as a
/// branch, wouldn't be there; its system named, `system` unless the run
/// named one, since the far side may be another system, which would name
/// its own; and no `--first`, which is asked of nix-offload, never of the
/// far side's run.
fn given(options: &Options, base: &str, system: &str) -> Vec<String> {
    let mut given = Vec::new();
    let mut each = options.given.iter();
    while let Some(word) = each.next() {
        if word == "--first" {
            continue;
        }
        given.push(word.clone());
        if word == "--base" {
            each.next();
            given.push(base.to_owned());
        }
    }
    if options.system.is_none() {
        given.extend(["--system".to_owned(), system.to_owned()]);
    }
    given
}
