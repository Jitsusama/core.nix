//! What a build that passed is held to: the derivations the run
//! compared.
//!
//! A flake's word reads the tree as it stands when Nix evaluates it,
//! and every build here starts after the run compared the tree: the
//! first a moment on, each build alone once that one has ended, and a
//! build once more a whole build later, an hour on at the longest. A
//! word that names a commit is built as that commit. A tree with
//! changes no commit holds can be pinned to nothing, so a file saved
//! under the run is built and passes under the name the comparison
//! chose. A derivation handed over by its file can't move so.
//!
//! So a build that carries a flake's word no commit pins is asked
//! which derivations it built, as every build once more is, and is
//! held to those the run compared for its checks: each of them, and
//! no other. Each, since a check built as another derivation is one
//! the run never compared. No other, since two checks may be compared
//! as one derivation: where one of them moved, the other still names
//! the derivation compared for both, and only the stranger beside it
//! tells. Nix writes an entry for a word, and more than one where two
//! words came to one derivation, so its entries can be matched to no
//! word and are read as a set.
//!
//! A build held and not met is taken as failed, though it passed. Of
//! a check main quarantines whole that blocks nothing, as any failure
//! of it does, which the line after it says.
//!
//! Nix names what it built only where every build passed: under
//! `--keep-going` with one build failed, nix 2.35.6 names none, so a
//! build that failed is told by how it ended alone. Where it read a
//! tree no commit pins, it can be held to nothing: its log may be of
//! a derivation the run never compared, as an unmet build's is, so
//! no test either log names is left for a quarantine entry to excuse
//! (`Outcome`), and only an entry of the whole check excuses it.

use std::collections::BTreeSet;

use serde_json::Value;

use super::{named, written_as_a_path};

/// How much of a line of Nix's, or of a derivation, is said again.
const SAID_AT_MOST: usize = 300;

/// A line of Nix's, or a derivation Nix or a flake named, as it is
/// said again: another program's words, read by a session told to
/// act, so cut short and without control characters.
pub(super) fn again_said(line: &str) -> String {
    line.chars()
        .filter(|c| !c.is_control())
        .take(SAID_AT_MOST)
        .collect()
}

/// How the checks of a first build, or of a build alone, were built
/// where one is held: from the flake, in a tree no commit pins.
pub(super) const AS_IT_STANDS: &str = "built from the tree as it stands";

/// How the checks of a build once more were built.
pub(super) const ONCE_MORE: &str = "built once more";

/// What is said of checks a build that passed built as other
/// derivations than the run compared for them.
const MOVED: &str = "they came to other derivations than this run compared, so the tree has \
                     moved since, and that build is taken as failed though it passed";

/// What is said of derivations a build that passed built beside
/// those the run compared for its checks.
const STRANGE: &str = "the checks came to derivations this run compared for none of them, so \
                       the tree has moved since, and that build is taken as failed though it \
                       passed";

/// What is said of the checks of a build that passed, where Nix named
/// no derivation it built.
const UNNAMED: &str = "Nix didn't say as which derivations, so whether they are the ones this \
                       run compared isn't known, and that build is taken as failed though it \
                       passed";

/// What is said of the checks a build that failed built from the
/// tree as it stands.
const UNHELD: &str = "in a build that failed, which Nix names nothing of, so a file saved \
                      since this run compared the tree may be what failed and running again \
                      tells";

/// What is said in place of a compared derivation that isn't written
/// as a path in a store: the flake chooses that word, and any prose
/// can be one.
const UNWRITTEN: &str = "a word not written as a path in a store";

/// How the build a run ends on ended, for what may excuse it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Outcome {
    /// It passed, as what the run compared wherever it was held.
    Passed,
    /// It failed as what the run compared, so a test its log names
    /// failed in a check compared.
    Failed,
    /// It passed as other derivations than the run compared, or
    /// failed reading a tree no commit pins: taken as failed, and no
    /// test its log names is known to be a compared check's.
    Unknown,
}

/// Those of `targets`, each handed to Nix by the word beside it in
/// `words`, a build reads from the tree as it stands: by a flake's
/// word, where the tree was no `commit` to pin it to.
pub(super) fn as_it_stands<'a>(
    commit: Option<&str>,
    targets: &[&'a str],
    words: &[String],
) -> Vec<&'a str> {
    let read = targets.iter().zip(words);
    read.filter(|(_, word)| commit.is_none() && !word.ends_with("^*"))
        .map(|(name, _)| *name)
        .collect()
}

/// How a run ended on a build that failed, having built `read` from
/// the tree as it stands, which is said here, once, of the build the
/// run ends on. Nix names nothing of such a build, so it is held to
/// nothing, and its reader would look for the failure in the change
/// compared.
pub(super) fn failed(read: &[&str]) -> Outcome {
    if read.is_empty() {
        return Outcome::Failed;
    }
    let said = named(&format!("{AS_IT_STANDS} {UNHELD}"), read);
    eprintln!("changed-checks: {said}");
    Outcome::Unknown
}

/// What a derivation is named, after its hash; none where it has
/// none.
fn name(derivation: &str) -> Option<&str> {
    let (_, file) = derivation.rsplit_once('/')?;
    file.split_once('-').map(|(_, name)| name)
}

/// The derivations Nix said a build built, in `said`, what it wrote on
/// its standard output asked for `--json`: nix 2.35.6 writes a list,
/// an entry a word it was handed, each with its `drvPath`, and writes
/// an entry more than once where two words came to one derivation.
/// None where what it wrote isn't that, to the letter: a Nix that
/// words it otherwise has named nothing this can hold a check to.
pub(super) fn derivations(said: &[u8]) -> Option<BTreeSet<String>> {
    let entries: Vec<Value> = serde_json::from_slice(said).ok()?;
    let derivation = |entry: &Value| entry["drvPath"].as_str().map(str::to_owned);
    entries.iter().map(derivation).collect()
}

/// The checks a build built, each with the derivation the run
/// compared for it, and how they were built.
pub(super) struct Compared<'a> {
    /// How they were built, as a line said of them begins.
    pub how: &'static str,
    /// Each check, with the derivation compared for it. Every check
    /// of the build is among them: one that didn't evaluate has no
    /// derivation and is never built (`checks::compare`).
    pub checks: Vec<(&'a str, &'a str)>,
}

impl Compared<'_> {
    /// Why the build, having passed and written `said` on its
    /// standard output, passed something the run never compared: Nix
    /// named no derivation it built, or didn't name the one compared
    /// for a check, or named one compared for none. None where what
    /// it built is what was compared, no more and no less.
    pub fn unmet(&self, said: &[u8]) -> Option<String> {
        let line = |why: &str, of: &[&str]| named(&format!("{}, {why}", self.how), of);
        let Some(built) = derivations(said) else {
            let all: Vec<&str> = self.checks.iter().map(|(name, _)| *name).collect();
            return Some(line(UNNAMED, &all));
        };
        let other: Vec<&str> = self
            .checks
            .iter()
            .filter(|(_, compared)| !built.contains(*compared))
            .map(|(name, _)| *name)
            .collect();
        if !other.is_empty() {
            return Some(line(MOVED, &other));
        }
        let strange: Vec<String> = built
            .iter()
            .filter(|built| self.compared_for_none(built))
            .map(|built| again_said(built))
            .collect();
        let strange: Vec<&str> = strange.iter().map(String::as_str).collect();
        (!strange.is_empty()).then(|| line(STRANGE, &strange))
    }

    /// Whether `built`, a derivation Nix named, is one the run
    /// compared for none of the checks.
    fn compared_for_none(&self, built: &str) -> bool {
        !self.checks.iter().any(|(_, compared)| *compared == built)
    }

    /// What is said after the line of checks built as other
    /// derivations: the first of them, the derivation compared for
    /// it, and one Nix named that was compared for no check. By the
    /// two a reader tells a tree that moved from a Nix that names a
    /// derivation in another spelling than its evaluation wrote: one
    /// real build showed nix 2.35.6 names it letter for letter, and
    /// no case can show that of every Nix. A change to a shared file
    /// moves many checks at once, so the one said beside the check
    /// is of its derivation's name, and where none is, one is said
    /// as no pair. The compared word is said where it is written as
    /// a path (`written_as_a_path`). None where each check was built
    /// as compared, or Nix named nothing this can read, which that
    /// line says.
    pub fn spelled(&self, said: &[u8]) -> Option<String> {
        let built = derivations(said)?;
        let moved = |(_, compared): &&(&str, &str)| !built.contains(*compared);
        let (check, compared) = self.checks.iter().find(moved)?;
        let written = written_as_a_path(compared);
        let its_name = name(compared).filter(|_| written);
        let strangers: Vec<&String> = built
            .iter()
            .filter(|built| self.compared_for_none(built))
            .collect();
        let of_its_name = |stranger: &&&String| its_name.is_some() && name(stranger) == its_name;
        let named = match (strangers.iter().find(of_its_name), strangers.first()) {
            (Some(pair), _) => again_said(pair),
            (None, Some(stranger)) => format!(
                "none of its name, {} among those compared for no check",
                again_said(stranger)
            ),
            (None, None) if built.is_empty() => "none".to_owned(),
            (None, None) => "only derivations compared for other checks".to_owned(),
        };
        let compared = if written {
            again_said(compared)
        } else {
            UNWRITTEN.to_owned()
        };
        Some(format!(
            "{check} was compared as {compared}, and Nix named {named}"
        ))
    }

    /// Whether the build, having passed and written `said` on its
    /// standard output, built what the run compared. Why it didn't is
    /// said here, since Nix's own lines say nothing of it.
    pub fn met(&self, said: &[u8]) -> bool {
        let unmet = self.unmet(said);
        if let Some(unmet) = &unmet {
            eprintln!("changed-checks: {unmet}");
            if let Some(spelled) = self.spelled(said) {
                eprintln!("changed-checks: {spelled}");
            }
        }
        unmet.is_none()
    }
}

/// How a run ended on a first build that passed, having built `read`
/// from the tree as it stands and written `said` on its standard
/// output: where it read any, it is held to `checks`, each with the
/// derivation the run compared for it.
pub(super) fn passed(read: &[&str], checks: Vec<(&str, &str)>, said: &[u8]) -> Outcome {
    let how = AS_IT_STANDS;
    if read.is_empty() || (Compared { how, checks }).met(said) {
        Outcome::Passed
    } else {
        Outcome::Unknown
    }
}
