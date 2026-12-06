//! What a failed build is built once more for: derivations Nix was
//! handed by their files and couldn't obtain.
//!
//! A file can go, or the store stop holding it, between the look for it
//! and Nix's read: Nix then fails with no build failed. Those checks
//! are built once more, from the flake, and no more than once, since a
//! flake's word can't be lost so. Where nothing else failed the rest
//! are handed over again beside them, built already and so no work: the
//! run passes by a build of every check and not by what the first one
//! said. Where something did, the run has failed, and only those are
//! built, to say how they end.
//!
//! The build once more starts a whole build after the tree was
//! evaluated, an hour on at the longest, and a flake's word reads the
//! tree as it stands when Nix evaluates it. Where the tree was its
//! commit when the run compared it, the word names that commit, so what
//! is built is what was compared; a tree with changes no commit holds
//! can only be built as it stands, and the line says which.

use std::collections::{BTreeMap, BTreeSet};

use super::{NO_FILE, from_the_flake, is_a_file, named};
use crate::checks;

/// How much of a line of Nix's is said again.
const SAID_AT_MOST: usize = 300;

/// What Nix said it couldn't obtain of the derivations a build handed
/// it by their files (`lost`).
#[derive(Debug, Default, PartialEq)]
pub(super) struct Lost<'a> {
    /// The checks whose derivations those are.
    pub checks: Vec<&'a str>,
    /// Whether nothing else failed in that build, by what Nix said.
    pub alone: bool,
    /// The first line that says something else failed, or that this
    /// doesn't know.
    pub beside: Option<String>,
}

/// The file an `error` line says Nix couldn't obtain a derivation of.
fn file(error: &str) -> Option<&str> {
    let file = error.strip_prefix("error: failed to obtain derivation of '")?;
    file.strip_suffix('\'')
}

/// What `errors`, the lines of a failed build that begin `error:`, say
/// Nix couldn't obtain of `handed`, the derivations that build was
/// handed by their files, each with its checks. nix 2.35.6 says a line
/// of each, `error: failed to obtain derivation of '<file>'`, and,
/// where more than one build failed, one line more naming them all.
///
/// Those checks are built once more, from the flake. The run can pass
/// by it only where every error is such a line of a file handed over,
/// or the line of all, naming none but those: any other error is a
/// build that failed, or a line this doesn't know, and the failure
/// stands. Only a file this build handed over is taken, and what a
/// build prints comes after its name; but a flake evaluated beside
/// them can fail in these very words, so they are trusted for no
/// check's passing: `build` hands Nix every word again.
pub(super) fn lost<'a>(errors: &[String], handed: &BTreeMap<&str, Vec<&'a str>>) -> Lost<'a> {
    let unobtained: BTreeSet<&str> = errors
        .iter()
        .filter_map(|error| file(error))
        .filter(|file| handed.contains_key(file))
        .collect();
    let of_those = |error: &&String| {
        file(error).is_some_and(|file| unobtained.contains(file))
            || error
                .strip_prefix("error: build of ")
                .and_then(|all| all.strip_suffix(" failed"))
                .is_some_and(|all| {
                    all.split(", ").all(|one| {
                        one.strip_prefix('\'')
                            .and_then(|one| one.strip_suffix("^*'"))
                            .is_some_and(|file| unobtained.contains(file))
                    })
                })
    };
    let beside = errors.iter().find(|error| !of_those(error)).cloned();
    Lost {
        alone: !unobtained.is_empty() && beside.is_none(),
        checks: unobtained
            .iter()
            .flat_map(|file| handed[file].iter().copied())
            .collect(),
        beside,
    }
}

/// The files among `words`, each with the checks of `targets` handed
/// to Nix by it.
fn handed<'a>(targets: &[&'a str], words: &'a [String]) -> BTreeMap<&'a str, Vec<&'a str>> {
    let mut handed: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (name, word) in targets.iter().zip(words) {
        if let Some(file) = word.strip_suffix("^*") {
            handed.entry(file).or_default().push(name);
        }
    }
    handed
}

/// What the checks `names` would weigh together, evaluated from the
/// flake by one evaluator, where that is more than an evaluation is
/// held to (`checks::WEIGHT`).
pub(super) fn too_heavy(names: &[&str]) -> Option<usize> {
    let weight: usize = names.iter().map(|name| checks::weight(name)).sum();
    (weight > checks::WEIGHT).then_some(weight)
}

/// A line of Nix's as it is said again: cut short, and without control
/// characters, though Nix's own line has been passed on already.
fn again_said(line: &str) -> String {
    line.chars()
        .filter(|c| !c.is_control())
        .take(SAID_AT_MOST)
        .collect()
}

/// A build that failed, as `build` made it: `targets` of the flake
/// `flake` for `system`, each handed to Nix by the word beside it in
/// `words`, in a tree that was `commit` when the run compared it, if it
/// was a commit.
pub(super) struct Failed<'a> {
    pub flake: &'a str,
    pub system: &'a str,
    pub commit: Option<&'a str>,
    pub targets: &'a [&'a str],
    pub words: &'a [String],
}

/// The one build more a failed build is given.
pub(super) struct Again<'a> {
    /// The checks it builds.
    targets: Vec<&'a str>,
    /// The word Nix is given for each.
    pub words: Vec<String>,
    /// Whether the run passes if it does.
    alone: bool,
    /// What the first build said beside, where the run can't.
    beside: Option<String>,
}

impl<'a> Failed<'a> {
    /// The word that builds `name` from the flake once more: at the
    /// commit the run compared, where the tree was one.
    fn pinned(&self, name: &str) -> String {
        from_the_flake(self.flake, self.commit, self.system, name)
    }

    /// The build this one is built once more by, having said `errors`,
    /// its lines that begin `error:`; none where Nix said of no file
    /// handed it that it couldn't obtain its derivation. What is built
    /// once more, from which tree, and why are said here.
    pub fn again(&self, errors: &[String]) -> Option<Again<'a>> {
        let lost = lost(errors, &handed(self.targets, self.words));
        if lost.checks.is_empty() {
            // Nix's words are read to the letter, so a Nix that words
            // them otherwise turns this off: said, it shows the first
            // time it happens.
            let unread = |error: &&String| error.contains("failed to obtain derivation");
            if let Some(unread) = errors.iter().find(unread) {
                eprintln!(
                    "changed-checks: Nix said it failed to obtain a derivation, naming no file \
                     this build handed it, so nothing is built once more: {}",
                    again_said(unread)
                );
            }
            return None;
        }
        // The first build's files have no root once it ends, and this
        // one evaluates the flake before it reads any of them, under
        // the store that took one beside the first: each is looked for
        // again, and one gone by now is built from the flake too.
        let mut gone = Vec::new();
        let mut targets = Vec::new();
        let mut words = Vec::new();
        for (name, word) in self.targets.iter().zip(self.words) {
            let word = if lost.checks.contains(name) {
                self.pinned(name)
            } else if !lost.alone {
                continue;
            } else if word.strip_suffix("^*").is_some_and(|file| !is_a_file(file)) {
                gone.push(*name);
                self.pinned(name)
            } else {
                word.clone()
            };
            targets.push(*name);
            words.push(word);
        }
        // Every word that is no file is evaluated from the flake by
        // this one build's evaluator, which no chunk bounds and no
        // memory guard waits on, as an evaluation's are: a collection
        // that outlasts the first build can lose most of a gate's
        // files at once. Past one chunk's weight none is built once
        // more, and the run fails as it stood, saying so.
        let evaluated: Vec<&str> = targets
            .iter()
            .zip(&words)
            .filter(|(_, word)| !word.ends_with("^*"))
            .map(|(name, _)| *name)
            .collect();
        if let Some(weight) = too_heavy(&evaluated) {
            let too_many = format!(
                "Nix couldn't obtain the derivations of {} checks from the files it was \
                 handed, which built once more from the flake would weigh {weight} in one \
                 evaluator where an evaluation is held to {}, so none is built once more and \
                 the run fails though no build of theirs failed; the store is to be looked at",
                lost.checks.len(),
                checks::WEIGHT
            );
            eprintln!("changed-checks: {}", named(&too_many, &lost.checks));
            return None;
        }
        let from = match self.commit.map(|commit| commit.get(..12).unwrap_or(commit)) {
            Some(short) => format!("the flake at {short}, the commit this run compared"),
            None => "the tree as it stands now, which has changes no commit holds".to_owned(),
        };
        let once_more = format!(
            "Nix couldn't obtain their derivations from the files it was handed, so they are \
             built once more from {from}"
        );
        eprintln!("changed-checks: {}", named(&once_more, &lost.checks));
        if !gone.is_empty() {
            eprintln!("changed-checks: {}", named(NO_FILE, &gone));
        }
        Some(Again {
            targets,
            words,
            alone: lost.alone,
            beside: lost.beside,
        })
    }
}

impl Again<'_> {
    /// Whether the run passed by this build, which ended `rebuilt`,
    /// having said `errors`, its lines that begin `error:`. Why a run
    /// stays failed where this build passed, and that this build lost
    /// a file too, are said here, since Nix's own lines say neither.
    pub fn passed(&self, rebuilt: bool, errors: &[String]) -> bool {
        if rebuilt {
            if let Some(beside) = self.beside.as_deref().filter(|_| !self.alone) {
                eprintln!(
                    "changed-checks: what was built once more passed, and the run stays \
                     failed, as Nix also said: {}",
                    again_said(beside)
                );
            }
        } else {
            let twice = lost(errors, &handed(&self.targets, &self.words));
            if !twice.checks.is_empty() {
                let said = "Nix couldn't obtain their derivations from the files it was handed \
                            a second time, and nothing is built a third, so the run fails \
                            though no build of theirs failed";
                eprintln!("changed-checks: {}", named(said, &twice.checks));
            }
        }
        self.alone && rebuilt
    }
}
