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
//!
//! So Nix is asked which derivations this build built, and each check
//! is held to the one the run compared for it. Built as another, the
//! tree moved under the run: what passed is something the run never
//! compared, and the run fails saying so, though the build passed.
//! Nix names them only where every build passed: under `--keep-going`
//! with one build failed, nix 2.35.6 names none, so a build once more
//! that failed is told by how it ended alone, and held to nothing.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::{NO_FILE, from_the_flake, is_a_file, named};

/// How much of a line of Nix's is said again.
const SAID_AT_MOST: usize = 300;

/// What is said of checks a build once more that passed built as
/// other derivations than the run compared for them.
const MOVED: &str = "built once more, they came to other derivations than this run compared, so \
                     the tree has moved since and the run fails though that build passed";

/// What is said of checks a build once more that passed is held to,
/// where Nix named no derivation it built.
const UNNAMED: &str = "Nix didn't say which derivations the build once more built, so whether \
                       they are the ones this run compared isn't known, and the run fails \
                       though that build passed";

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
/// was a commit, where the run compared each check in `compared` as
/// the derivation beside it.
pub(super) struct Failed<'a> {
    pub flake: &'a str,
    pub system: &'a str,
    pub commit: Option<&'a str>,
    pub targets: &'a [&'a str],
    pub words: &'a [String],
    pub compared: BTreeMap<&'a str, &'a str>,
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
    /// Each check it builds that it is held to a derivation for, the
    /// one the run compared, with it.
    compared: Vec<(&'a str, &'a str)>,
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
        // Every check it builds is held to what was compared, a file
        // handed over among them: Nix names that file for it.
        let compared = targets
            .iter()
            .filter_map(|name| Some((*name, *self.compared.get(name)?)))
            .collect();
        Some(Again {
            targets,
            words,
            alone: lost.alone,
            beside: lost.beside,
            compared,
        })
    }
}

impl Again<'_> {
    /// Why this build, having passed and written `said` on its
    /// standard output, passed nothing the run compared: the checks
    /// Nix didn't name the derivation compared among those it built,
    /// or named no derivation of. None where each was built as the
    /// derivation compared for it.
    fn unheld(&self, said: &[u8]) -> Option<String> {
        let built = derivations(said);
        let unbuilt = |compared: &str| built.as_ref().is_none_or(|built| !built.contains(compared));
        let other: Vec<&str> = self
            .compared
            .iter()
            .filter(|(_, compared)| unbuilt(compared))
            .map(|(name, _)| *name)
            .collect();
        let why = if built.is_some() { MOVED } else { UNNAMED };
        (!other.is_empty()).then(|| named(why, &other))
    }

    /// Whether the run passed by this build, which ended `rebuilt`,
    /// having said `errors`, its lines that begin `error:`, and
    /// written `said` on its standard output. Why a run stays failed
    /// where this build passed, that it built another derivation than
    /// was compared, and that it lost a file too, are said here,
    /// since Nix's own lines say none of them.
    pub fn passed(&self, rebuilt: bool, errors: &[String], said: &[u8]) -> bool {
        if rebuilt {
            // Said in place of that it passed, which would be said of
            // what the run never compared.
            if let Some(unheld) = self.unheld(said) {
                eprintln!("changed-checks: {unheld}");
                return false;
            }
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
