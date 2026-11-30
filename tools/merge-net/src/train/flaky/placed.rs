//! Which check each failed derivation of a red builds, so its red is
//! judged as that check's.

use std::collections::{BTreeMap, BTreeSet};

use super::VM_RUN;

/// Why a red's failed derivations weren't each placed on one check its gate
/// built, kept apart so the train's log tells a flake it couldn't name from
/// one the riders may have built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::train) enum Unplaced {
    /// A failed derivation is named like no check the gate built, and nix
    /// names it as none of their derivations either.
    Unknown,
    /// Nix couldn't say what the riders' checks build, as when their flake
    /// no longer names its checks, so a failure can't be told from theirs.
    Unnamed,
    /// A check the riders added needs a derivation named like a failure
    /// placed on another check, so the failure may be the added check's.
    Shared,
}

/// How nix names the check each top derivation name of `checks` builds:
/// none where it couldn't say.
pub(in crate::train) type Naming<'a> = dyn Fn(&[String]) -> Option<BTreeMap<String, String>> + 'a;

/// How nix lists the name of every derivation `checks` need, theirs
/// included: none where it couldn't say.
pub(in crate::train) type Needing<'a> = dyn Fn(&[String]) -> Option<BTreeSet<String>> + 'a;

/// What nix is asked of the checks a red's gate built.
pub(in crate::train) struct Asked<'a> {
    /// The check each top derivation name of the checks builds; none where
    /// nix couldn't say.
    pub named: &'a Naming<'a>,
    /// The names of every derivation the checks need, their own included,
    /// as nix lists their closures; none where nix couldn't say.
    pub needs: &'a Needing<'a>,
}

/// The check each of the `failed` derivations builds, of the checks
/// `built`: the one of its name, the VM test it runs, or the one nix says
/// builds it, asked only of names neither gives. Not when a check the
/// riders `added`, on which no failure is placed, needs a derivation named
/// like a failure of another check, or nix can't list what it needs: a
/// flake of it would then be judged as that other check, main's, and land.
/// What an added check needs is asked of its whole closure, not its own
/// derivation's name alone, since a dependency of it may fail under a
/// check's name, and is read from the store paths nix lists rather than
/// the name the riders' flake gives it, which they may set to anything.
pub(in crate::train) fn checks_of(
    failed: &[String],
    built: &[String],
    added: &BTreeSet<String>,
    asked: &Asked<'_>,
) -> Result<Vec<String>, Unplaced> {
    let by_name = |name: &str| {
        let check = name.strip_prefix(VM_RUN).unwrap_or(name);
        built
            .iter()
            .any(|one| one == check)
            .then(|| check.to_owned())
    };
    let others: Vec<String> = built
        .iter()
        .filter(|check| {
            !failed
                .iter()
                .any(|name| by_name(name).as_deref() == Some(check))
        })
        .cloned()
        .collect();
    // Each evaluation runs on a lent builder inside the ride, so nix names
    // checks only when a failure isn't named like one.
    let named = if failed.iter().all(|name| by_name(name).is_some()) {
        BTreeMap::new()
    } else {
        (asked.named)(&others).ok_or(Unplaced::Unnamed)?
    };
    let checks: Vec<String> = failed
        .iter()
        .map(|name| by_name(name).or_else(|| named.get(name).cloned()))
        .collect::<Option<_>>()
        .ok_or(Unplaced::Unknown)?;
    // One a failure is placed on is the riders' red already.
    let unsure: Vec<String> = others
        .into_iter()
        .filter(|check| added.contains(check) && !checks.contains(check))
        .collect();
    if unsure.is_empty() {
        return Ok(checks);
    }
    let needed = (asked.needs)(&unsure).ok_or(Unplaced::Unnamed)?;
    let shared = failed
        .iter()
        .zip(&checks)
        .any(|(name, check)| !added.contains(check) && needed.contains(name));
    if shared {
        Err(Unplaced::Shared)
    } else {
        Ok(checks)
    }
}
