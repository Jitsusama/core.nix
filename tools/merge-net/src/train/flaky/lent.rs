//! What the train asks of lent builders to judge a red: a build of some
//! checks at a commit, and which check each derivation name builds. Kept
//! apart from the judging, which changes with what a red may excuse, while
//! this changes only with how nix-offload is asked.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::Value;

use super::super::gated::words_of;
use super::plainly_named;
use crate::state::short;

/// What the train asks of lent builders to judge a red: the real ones are
/// `Lenders`, and a test's record what each build asks for.
pub(in crate::train) trait Lent {
    /// Build `checks` of `flake` from `checkout`, their words in `log`:
    /// the exit code and the words. The flake alone decides which commit
    /// is built; `commit` only labels the log line saying the build.
    fn build(
        &mut self,
        checkout: &Path,
        flake: &str,
        log: &Path,
        checks: &[&str],
        commit: &str,
    ) -> (Option<i32>, String);

    /// The check each derivation name of `checks` builds at `flake`; none
    /// where nix couldn't say.
    fn named(
        &self,
        checkout: &Path,
        flake: &str,
        checks: &[String],
    ) -> Option<BTreeMap<String, String>>;

    /// The name of each derivation `checks` need at `flake`, theirs
    /// included; none where nix couldn't say.
    fn needs(&self, checkout: &Path, flake: &str, checks: &[String]) -> Option<BTreeSet<String>>;
}

/// The lent builders, through nix-offload.
pub(in crate::train) struct Lenders;

impl Lent for Lenders {
    fn build(
        &mut self,
        checkout: &Path,
        flake: &str,
        log: &Path,
        checks: &[&str],
        commit: &str,
    ) -> (Option<i32>, String) {
        build(checkout, flake, log, checks, commit)
    }

    fn named(
        &self,
        checkout: &Path,
        flake: &str,
        checks: &[String],
    ) -> Option<BTreeMap<String, String>> {
        named_at(checkout, flake, checks)
    }

    fn needs(&self, checkout: &Path, flake: &str, checks: &[String]) -> Option<BTreeSet<String>> {
        needed_at(checkout, flake, checks)
    }
}

/// Build `checks` of `flake` from the train's `checkout`, on a lent builder
/// only, their words in `log`: its exit code and its words. `commit` only
/// names, in the train's log, what the flake builds.
fn build(
    checkout: &Path,
    flake: &str,
    log: &Path,
    checks: &[&str],
    commit: &str,
) -> (Option<i32>, String) {
    let Ok(words) = fs::File::create(log) else {
        return (None, String::new());
    };
    let Ok(errors) = words.try_clone() else {
        return (None, String::new());
    };
    let named = match checks {
        [one] => (*one).to_owned(),
        many => format!("its {} checks", many.len()),
    };
    println!(
        "merge-net: the train builds {named} again at {}, its words in {}",
        short(commit),
        log.display()
    );
    let ran = Command::new("nix-offload")
        .args(["there", "--lent-only", "-L", flake])
        .args(
            checks
                .iter()
                .map(|check| format!("checks.{}.{check}", crate::SYSTEM)),
        )
        .current_dir(checkout)
        .env_remove("SSH_AUTH_SOCK")
        .stdout(words)
        .stderr(errors)
        .status();
    let code = ran.ok().and_then(|status| status.code());
    (code, words_of(log))
}

/// The check each derivation name of `checks` builds at `flake`, read on
/// a lent builder; none where it can't be read, or a check isn't plainly
/// named.
fn named_at(checkout: &Path, flake: &str, checks: &[String]) -> Option<BTreeMap<String, String>> {
    if !checks.iter().all(|check| plainly_named(check)) {
        return None;
    }
    let names: Vec<String> = checks
        .iter()
        .map(|check| Value::from(check.as_str()).to_string())
        .collect();
    let apply = format!(
        "checks: builtins.listToAttrs (map (check: \
         {{ name = checks.${{check}}.name; value = check; }}) [ {} ])",
        names.join(" ")
    );
    let attribute = format!("{flake}#checks.{}", crate::SYSTEM);
    Command::new("nix-offload")
        .args(crate::world::eval_args(
            &attribute,
            &["--json", "--apply", &apply],
        ))
        .current_dir(checkout)
        .output()
        .ok()
        .filter(|ran| ran.status.success())
        .and_then(|ran| serde_json::from_slice::<BTreeMap<String, String>>(&ran.stdout).ok())
}

/// The name of each derivation `checks` need at `flake`, theirs included,
/// read on a lent builder from the store paths of their closures, which
/// nix names by what each derivation is rather than by a name the flake
/// says; none where it can't be read, or a check isn't plainly named.
fn needed_at(checkout: &Path, flake: &str, checks: &[String]) -> Option<BTreeSet<String>> {
    if !checks.iter().all(|check| plainly_named(check)) {
        return None;
    }
    let installables: Vec<String> = checks
        .iter()
        .map(|check| format!("{flake}#checks.{}.{check}", crate::SYSTEM))
        .collect();
    let mut asked = vec!["nix", "path-info", "--derivation", "--recursive"];
    asked.extend(installables.iter().map(String::as_str));
    let ran = Command::new("nix-offload")
        .args(crate::world::sent_args(&asked))
        .current_dir(checkout)
        .output()
        .ok()
        .filter(|ran| ran.status.success())?;
    derivations_in(&String::from_utf8_lossy(&ran.stdout))
}

/// The name of each derivation among the store paths `listed`, one a line:
/// `vm-test-run-vm-pi` for `/nix/store/<hash>-vm-test-run-vm-pi.drv`, as a
/// failed build names it. A path that isn't a derivation is a source.
/// None for a listing that can't be a whole closure: one naming no
/// derivation, since a check's closure holds its own, or with a line that
/// is no store path. Read as needing nothing, a listing lost or cut short
/// would let a rider's red be excused as main's flake.
pub(super) fn derivations_in(listed: &str) -> Option<BTreeSet<String>> {
    let mut names = BTreeSet::new();
    for path in listed
        .lines()
        .map(str::trim)
        .filter(|path| !path.is_empty())
    {
        let file = path.strip_prefix("/nix/store/")?;
        if file.contains('/') {
            return None;
        }
        let Some(drv) = file.strip_suffix(".drv") else {
            continue;
        };
        names.insert(drv.split_once('-')?.1.to_owned());
    }
    (!names.is_empty()).then_some(names)
}
