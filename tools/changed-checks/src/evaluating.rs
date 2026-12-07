//! Evaluating a flake's checks to their derivations, a chunk at a time,
//! always pure and past nix's evaluation cache.

use std::cell::RefCell;
use std::env;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::{Arc, OnceLock};
use std::thread;
use std::time::Instant;

use crate::beside::Slots;
use crate::checks::{self, Derivations};
use crate::runs::{Evaluation, Run};
use crate::{HERE, gating, run};

/// Each evaluation goes past nix's evaluation cache. Evaluated through
/// `--apply`, a result can't be kept there, so the cache saved nothing (one
/// chunk took 115 s with it and 108 to 127 s without), while two evaluations
/// at once, or two runs, found its database busy.
pub const UNCACHED: &str = "--no-eval-cache";

/// Every evaluation is pure, and no flake's own config is taken. A fenced
/// session's run goes to a lent builder with a flake it chose, which may
/// read only what the commit holds there (ISXEG8, 11 November): an impure
/// evaluation reads the machine's files and environment, and a flake's
/// `nixConfig`, once taken, could turn purity off again.
pub const PURE: [&str; 6] = [
    "--option",
    "pure-eval",
    "true",
    "--option",
    "accept-flake-config",
    "false",
];

/// Nix's words `asked`, then those that keep its evaluation [`PURE`].
pub fn pure<'a>(asked: &[&'a str]) -> Vec<&'a str> {
    asked.iter().copied().chain(PURE).collect()
}

/// A tree's checks are evaluated with each read of a built path refused.
/// A check that reads one, as `builtins.pathExists` of a package's file
/// does, has Nix build it inside every evaluation, before anything is
/// compared: on 7 December one round of the after-merge net waited 22
/// minutes on such a build. A base is never asked so, since it may be
/// from before main's own such reads were mended.
const UNBUILT: [&str; 3] = ["--option", "allow-import-from-derivation", "false"];

/// What Nix 2.35 says of a read it refused so, after the path's name.
const REFUSED: &str = "because the option 'allow-import-from-derivation' is disabled";

/// Why an evaluation failed where Nix refused a check's read of a built
/// path; `main.rs` says whose read it is likely to be.
pub const READS_BUILT: &str = "a check reads a built path while it is evaluated";

/// Have Nix evaluate as `asked`, pure, with each read of a built path
/// refused, and give what it printed, trimmed. What it says of itself
/// goes to standard error as it comes. Where that holds a read refused,
/// the evaluation is asked once more for its trace, which names the file
/// and line that read the path, and fails as [`READS_BUILT`].
fn unbuilt(asked: &[&str]) -> Result<String, String> {
    let unrun = |error: std::io::Error| format!("running nix: {error}");
    let words: Vec<&str> = pure(asked).into_iter().chain(UNBUILT).collect();
    let mut nix = Command::new("nix")
        .args(&words)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(unrun)?;
    let said = nix.stderr.take();
    // Read beside its answer, so neither pipe fills while the other waits.
    let heard = thread::spawn(move || {
        let mut refused = false;
        for line in said.into_iter().flat_map(|said| BufReader::new(said).split(b'\n')) {
            let Ok(line) = line else { break };
            let line = String::from_utf8_lossy(&line);
            refused |= line.contains(REFUSED);
            eprintln!("{line}");
        }
        refused
    });
    let ran = nix.wait_with_output().map_err(unrun)?;
    let refused = heard.join().unwrap_or(false);
    if ran.status.success() {
        return String::from_utf8(ran.stdout)
            .map(|said| said.trim().to_owned())
            .map_err(|_| format!("nix {} printed what isn't text", words.join(" ")));
    }
    if !refused {
        return Err(format!("nix {} failed: {}", words.join(" "), ran.status));
    }
    // Only its trace is wanted, so its answer is dropped and how it ends
    // is left unread: it fails as the first did.
    let _ = Command::new("nix")
        .args(&words)
        .arg("--show-trace")
        .stdout(Stdio::null())
        .status();
    Err(READS_BUILT.to_owned())
}

/// Evaluate each of a flake's checks for a system to its derivation's path,
/// noting in the run what each chunk of them took, as the side named.
pub fn derivations(
    flake: &str,
    system: &str,
    side: &'static str,
    noted: &mut Run,
) -> Result<Derivations, String> {
    let mut evaluation = Run::evaluating(side);
    let found = evaluated(flake, system, &names(flake, system)?, &mut evaluation)?;
    noted.evaluated(evaluation);
    Ok(found)
}

/// The names of a flake's checks for a system.
pub fn names(flake: &str, system: &str) -> Result<Vec<String>, String> {
    // A base got beside its tree holds its lock by now, which every
    // other run with that base waits on: its side is owed first call
    // from here, before its chunks are known (`Slots::owe`).
    SHARED.with_borrow(|shared| {
        if let Some((slots, true)) = shared {
            slots.owe();
        }
    });
    let checks = format!("{flake}#checks.{system}");
    let naming: [&str; 6] = [
        "eval",
        "--json",
        &checks,
        "--apply",
        "builtins.attrNames",
        UNCACHED,
    ];
    let listed = run("nix", &pure(&naming))?;
    serde_json::from_str(&listed).map_err(|error| format!("nix named the checks oddly: {error}"))
}

thread_local! {
    /// The chunks this thread's evaluations share with another side's,
    /// and whether this side's go first.
    static SHARED: RefCell<Option<(Arc<Slots>, bool)>> = const { RefCell::new(None) };
}

/// Do `work` as one of two sides evaluated side by side on a builder made
/// for the run: each chunk an evaluation this thread begins meanwhile
/// evaluates takes one of `slots`, which the other side's take too, so
/// the two together have no more under way than one evaluation takes.
/// The base's side goes `first` (`beside::Side`).
pub fn sharing<T>(slots: &Arc<Slots>, first: bool, work: impl FnOnce() -> T) -> T {
    SHARED.set(Some((Arc::clone(slots), first)));
    let done = work();
    SHARED.set(None);
    done
}

/// Evaluate these of a flake's checks for a system to their derivations'
/// paths, noting in the evaluation what each chunk of them took.
pub fn evaluated(
    flake: &str,
    system: &str,
    names: &[String],
    evaluation: &mut Evaluation,
) -> Result<Derivations, String> {
    // As many go at once as a builder made for the run has room for, and two
    // on the person's own machine (`checks::at_once` says why).
    let at_once = checks::at_once_here(env::var_os(HERE).is_some());
    let shared = SHARED.with_borrow(Clone::clone);
    let shared = shared.as_ref().map(|(slots, first)| (&**slots, *first));
    evaluated_sharing(flake, system, names, evaluation, (at_once, shared, false))
}

/// Evaluate as `evaluated` does, with each read of a built path refused
/// ([`UNBUILT`]), as a tree's checks are.
pub fn evaluated_unbuilt(
    flake: &str,
    system: &str,
    names: &[String],
    evaluation: &mut Evaluation,
) -> Result<Derivations, String> {
    let at_once = checks::at_once_here(env::var_os(HERE).is_some());
    let shared = SHARED.with_borrow(Clone::clone);
    let shared = shared.as_ref().map(|(slots, first)| (&**slots, *first));
    evaluated_sharing(flake, system, names, evaluation, (at_once, shared, true))
}

/// Evaluate as `evaluated` does, `at_once` chunks at a time.
pub fn evaluated_by(
    flake: &str,
    system: &str,
    names: &[String],
    evaluation: &mut Evaluation,
    at_once: usize,
) -> Result<Derivations, String> {
    evaluated_sharing(flake, system, names, evaluation, (at_once, None, false))
}

/// Evaluate as `evaluated_by` does, each chunk in one of the places
/// `shared` holds where another side evaluates beside this one, and with
/// each read of a built path refused where `refusing`.
fn evaluated_sharing(
    flake: &str,
    system: &str,
    names: &[String],
    evaluation: &mut Evaluation,
    (at_once, shared, refusing): (usize, Option<(&Slots, bool)>, bool),
) -> Result<Derivations, String> {
    let checks = format!("{flake}#checks.{system}");
    let chunks = checks::chunks(names);
    let side = shared.map(|(slots, first)| slots.side(first, chunks.len()));
    // Why this evaluation failed, once a chunk of it has: a worker takes
    // its chunk before it waits for a place, and one that waits as
    // another fails begins nothing more for a side that failed.
    let failed = OnceLock::new();
    // The VM tests' chunks begin first, as they take longest, and the answers
    // stay in the names' order. A further chunk begins only while memory
    // isn't stalling: two at once while it was full stalled Joel's launcher
    // on 29 October.
    let evaluated = checks::each_at_once_in(
        &chunks,
        &checks::begin_order(&chunks),
        at_once,
        gating::may_evaluate,
        |chunk| {
            // Said before the place is left, so none that waits takes it:
            // no chunk of this side's, and where this is the base's no
            // chunk of the tree's either (`Side::failed`).
            let said = |why: String| {
                if let Some(side) = &side {
                    side.failed();
                }
                failed.get_or_init(|| why).clone()
            };
            let selecting = checks::selecting(chunk).map_err(said)?;
            // Beside another side, a chunk waits for a place the two share,
            // and has none once the base wasn't had. A stall is asked of
            // there too, as this side's first worker asks nothing of it.
            let calm = gating::may_evaluate;
            let gone = || failed.get().cloned();
            let _place = side
                .as_ref()
                .map(|side| side.take(calm, gone))
                .transpose()?;
            let began = Instant::now();
            let asked: [&str; 6] = ["eval", "--json", &checks, "--apply", &selecting, UNCACHED];
            let evaluated = if refusing {
                unbuilt(&asked)
            } else {
                run("nix", &pure(&asked))
            }
            .map_err(said)?;
            let took = began.elapsed();
            let derivations: Derivations = serde_json::from_str(&evaluated)
                .map_err(|error| format!("nix gave the checks' derivations oddly: {error}"))
                .map_err(said)?;
            Ok::<_, String>((chunk.len(), took, derivations))
        },
    )?;
    let mut found = Derivations::new();
    for (checks, took, derivations) in evaluated {
        evaluation.chunk(checks, took);
        found.extend(derivations);
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_side_shares_its_chunks_only_while_it_goes_beside_the_other() {
        let shares = || SHARED.with_borrow(Option::is_some);
        assert!(!shares(), "a thread began as one of two sides");
        assert!(
            sharing(&Arc::new(Slots::of(2)), true, shares),
            "a side's evaluations weren't given the places the two share"
        );
        assert!(
            !shares(),
            "a thread kept to the shared places once its side was done"
        );
    }
}
