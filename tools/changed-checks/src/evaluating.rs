//! Evaluating a flake's checks to their derivations, a chunk at a time,
//! always pure and past nix's evaluation cache.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::env;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::Instant;

use crate::beside::Slots;
use crate::checks::{self, Derivations};
use crate::runs::{Evaluation, Run};
use crate::{HERE, ahead, costs, gating, refusing, run};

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
    let sharing = (at_once, shared, None);
    evaluated_sharing(flake, system, names, evaluation, sharing, None)
}

/// The checks an evaluation takes first, and what is done with them
/// once they are evaluated, while the rest still are (`ahead.rs`).
pub struct Ahead<'a> {
    /// How many of the evaluation's names they are, from its first.
    pub count: usize,
    /// What their derivations are handed to, once and only where each
    /// of their chunks evaluated, on the thread whose chunk was last.
    pub had: &'a (dyn Fn(Derivations) + Sync),
}

/// Evaluate these of a tree's checks as `evaluated` does, taking first
/// those `ahead` counts, where it counts any. Where `base` names the
/// base's flake, each read of a built path is refused unless that flake
/// holds one among the same checks, as a tree's checks are before a
/// merge (`refusing.rs`).
pub fn evaluated_tree(
    (flake, base): (&str, Option<&str>),
    system: &str,
    names: &[String],
    evaluation: &mut Evaluation,
    ahead: Option<&Ahead>,
) -> Result<Derivations, String> {
    let at_once = checks::at_once_here(env::var_os(HERE).is_some());
    let shared = SHARED.with_borrow(Clone::clone);
    let shared = shared.as_ref().map(|(slots, first)| (&**slots, *first));
    let sharing = (at_once, shared, base);
    evaluated_sharing(flake, system, names, evaluation, sharing, ahead)
}

/// Evaluate as `evaluated` does, `at_once` chunks at a time.
pub fn evaluated_by(
    flake: &str,
    system: &str,
    names: &[String],
    evaluation: &mut Evaluation,
    at_once: usize,
) -> Result<Derivations, String> {
    evaluated_sharing(
        flake,
        system,
        names,
        evaluation,
        (at_once, None, None),
        None,
    )
}

/// Evaluate as `evaluated_by` does, each chunk in one of the places
/// `shared` holds where another side evaluates beside this one, and with
/// each read of a built path refused where `refusing` names the base's
/// flake, unless the base holds one among the chunk's checks too. The
/// checks `ahead` counts are cut apart from the rest and begun before
/// them (`ahead.rs`).
fn evaluated_sharing(
    flake: &str,
    system: &str,
    names: &[String],
    evaluation: &mut Evaluation,
    (at_once, shared, refusing): (usize, Option<(&Slots, bool)>, Option<&str>),
    ahead: Option<&Ahead>,
) -> Result<Derivations, String> {
    let checks = format!("{flake}#checks.{system}");
    // Cut by weight, and by what each check cost at its last evaluation
    // on this machine where that is kept (`costs.rs`).
    let costing = costs::keeping(&crate::cache(), system);
    let known = costs::kept(&costing);
    let unkept = AtomicBool::new(false);
    let (first, rest) = names.split_at(ahead.map_or(0, |ahead| ahead.count.min(names.len())));
    let mut chunks = ahead::cut(first, at_once);
    let led = chunks.len();
    chunks.extend(costs::cut(rest, &known));
    let order: Vec<usize> = (0..led)
        .chain(
            costs::order(&chunks[led..], &known)
                .into_iter()
                .map(|at| led + at),
        )
        .collect();
    // The first checks' derivations, until the last of their chunks has
    // ended, and how many of those have yet to.
    let leading: BTreeSet<&String> = first.iter().collect();
    let gathered = Mutex::new((led, Derivations::new()));
    let side = shared.map(|(slots, first)| slots.side(first, chunks.len()));
    // Why this evaluation failed, once a chunk of it has: a worker takes
    // its chunk before it waits for a place, and one that waits as
    // another fails begins nothing more for a side that failed.
    let failed = OnceLock::new();
    // The costliest chunks begin first, the VM tests' where no cost is
    // known, as they take longest, and the answers
    // stay in the names' order. A further chunk begins only while memory
    // isn't stalling: two at once while it was full stalled Joel's launcher
    // on 29 October.
    let evaluated =
        checks::each_at_once_in(&chunks, &order, at_once, gating::may_evaluate, |chunk| {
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
            let place = side
                .as_ref()
                .map(|side| side.take(calm, gone))
                .transpose()?;
            let began = Instant::now();
            let asked: [&str; 6] = ["eval", "--json", &checks, "--apply", &selecting, UNCACHED];
            let evaluated = match refusing.map(|base| (base, refusing::asked(&asked, true))) {
                None => run("nix", &pure(&asked)).map_err(said)?,
                Some((_, Ok(evaluated))) => evaluated,
                Some((_, Err(refusing::Ended::Failed(why)))) => return Err(said(why)),
                Some((base, Err(refusing::Ended::Refused))) => {
                    let there = format!("{base}#checks.{system}");
                    let same: [&str; 6] =
                        ["eval", "--json", &there, "--apply", &selecting, UNCACHED];
                    if matches!(refusing::asked(&same, false), Err(refusing::Ended::Refused)) {
                        refusing::say_the_bases();
                        run("nix", &pure(&asked)).map_err(said)?
                    } else {
                        // Said before the trace is asked for, which takes as
                        // long again, so no chunk begins meanwhile; and only
                        // the first to fail asks, so one trace is printed.
                        let first = failed.get().is_none();
                        let why = said(refusing::READS_BUILT.to_owned());
                        if first {
                            refusing::traced(&asked);
                        }
                        return Err(why);
                    }
                }
            };
            let took = began.elapsed();
            let derivations: Derivations = serde_json::from_str(&evaluated)
                .map_err(|error| format!("nix gave the checks' derivations oddly: {error}"))
                .map_err(said)?;
            // Kept as each chunk ends, so a run stopped or failed part-way
            // leaves the next what it measured; and with the place given
            // back first, since nix is done and a keep waits for its turn
            // and for the disk.
            drop(place);
            costs::take_in(&costing, &unkept, chunk, took);
            if let Some(ahead) = ahead.filter(|_| chunk.iter().any(|name| leading.contains(name))) {
                let all = {
                    let mut gathered = gathered.lock().unwrap_or_else(PoisonError::into_inner);
                    let theirs = derivations.iter().filter(|(name, _)| chunk.contains(name));
                    gathered
                        .1
                        .extend(theirs.map(|(name, path)| (name.clone(), path.clone())));
                    gathered.0 -= 1;
                    (gathered.0 == 0).then(|| std::mem::take(&mut gathered.1))
                };
                if let Some(all) = all {
                    (ahead.had)(all);
                }
            }
            Ok::<_, String>((chunk.len(), took, derivations))
        })?;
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
