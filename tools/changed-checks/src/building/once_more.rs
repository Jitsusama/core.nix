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
//! So Nix is asked which derivations this build built, and it is held
//! to those the run compared for its checks (`compared`). A build
//! once more that failed is told by how it ended alone, and where it
//! read the tree as it stands, no test its log names is excused. One
//! that never began (`nix.rs`) leaves a run that had failed failed.
//!
//! A build that lost no file and whose builders ended red is built
//! once more too where the base's checks rest on every derivation
//! that did (`beneath`): `ended` here makes whichever is due.

use std::collections::{BTreeMap, BTreeSet};

use super::compared::{self, Compared, ONCE_MORE, Outcome, again_said};
use super::nix::{self, Said, Unbuilt};
use super::{Kept, NO_FILE, beneath, from_the_flake, is_a_file, named};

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

/// A build that failed, as `build` made it: `targets` of the flake
/// `flake` for `system`, each handed to Nix by the word beside it in
/// `words`, in a tree that was `commit` when the run compared it, if it
/// was a commit, where the run compared each check in `compared` as
/// the derivation beside it, and the build read each of `read` from
/// the tree as it stands.
pub(super) struct Failed<'a> {
    pub flake: &'a str,
    pub system: &'a str,
    pub commit: Option<&'a str>,
    pub targets: &'a [&'a str],
    pub words: &'a [String],
    pub compared: Vec<(&'a str, &'a str)>,
    pub read: &'a [&'a str],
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
    /// What it is held to: each check it builds, with the derivation
    /// the run compared for it.
    compared: Compared<'a>,
    /// The checks it reads from the tree as it stands, and those the
    /// build before it did.
    read: Vec<&'a str>,
    first_read: &'a [&'a str],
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
        let compared = Compared {
            how: ONCE_MORE,
            checks: self
                .compared
                .iter()
                .filter(|(name, _)| targets.contains(name))
                .copied()
                .collect(),
        };
        Some(Again {
            read: compared::as_it_stands(self.commit, &targets, &words),
            first_read: self.read,
            targets,
            words,
            alone: lost.alone,
            beside: lost.beside,
            compared,
        })
    }
}

impl Failed<'_> {
    /// How the run ended on this build, which said `errors`, its lines
    /// that begin `error:`, and `said` of its derivations: by a build
    /// once more where one is due, of what Nix couldn't obtain from a
    /// file (`again`) or of what ended red where the base's checks
    /// rest on it (`beneath`), the subtests that build's log says
    /// failed added to `failed`; and failed where none is. A build
    /// once more of what ended red is handed the first one's words:
    /// what passed is built already, and so no work.
    pub fn ended(
        &self,
        errors: &[String],
        said: &Said,
        kept: &Kept,
        failed: &mut BTreeSet<String>,
    ) -> Result<Outcome, Unbuilt> {
        if let Some(again) = self.again(errors) {
            return match nix::build(&again.words, true) {
                Ok(second) => {
                    failed.extend(second.failed);
                    Ok(again.ended(second.passed, &second.errors, &second.named))
                }
                Err(unbuilt) => again.unbegun(unbuilt),
            };
        }
        let Some(red) = beneath::again(said, kept) else {
            return Ok(compared::failed(self.read));
        };
        let ended = |how| beneath::ended(&red, self.commit, &how);
        let second = match nix::build(self.words, true) {
            Ok(second) => second,
            Err(Unbuilt::Unbegun { .. }) => {
                ended(beneath::Ended::Unbegun);
                return Ok(compared::failed(self.read));
            }
            Err(broke @ Unbuilt::Broke(_)) => {
                ended(beneath::Ended::Broke);
                return Err(broke);
            }
        };
        failed.extend(second.failed);
        if !second.passed {
            ended(beneath::Ended::Red(second.said.red()));
            return Ok(compared::failed(self.read));
        }
        // Held to what the run compared, as the build above is: a pass
        // by fewer or other derivations than the first build was
        // handed says nothing of the checks the run compared.
        let held = Compared {
            how: ONCE_MORE,
            checks: self.compared.clone(),
        };
        if held.met(&second.named) {
            ended(beneath::Ended::Green);
            Ok(Outcome::Passed)
        } else {
            ended(beneath::Ended::Unheld);
            Ok(Outcome::Unknown)
        }
    }
}

impl Again<'_> {
    /// How the run ended where this build never began (`nix.rs`), or
    /// `unbuilt` back where that isn't known. A build before it that
    /// failed a check of its own has failed the run, and asking again
    /// mends none of that; one that only lost files failed nothing, so
    /// the run is asked again. Which line of Nix's keeps the run failed
    /// is said here.
    pub fn unbegun(&self, unbuilt: Unbuilt) -> Result<Outcome, Unbuilt> {
        let (false, Unbuilt::Unbegun { .. }) = (self.alone, &unbuilt) else {
            return Err(unbuilt);
        };
        let beside = self.beside.as_deref().map(again_said).unwrap_or_default();
        eprintln!(
            "changed-checks: what was to be built once more never began, and the run stays \
             failed, as Nix also said: {beside}"
        );
        Ok(compared::failed(self.first_read))
    }

    /// How the run ended on this build, which ended `rebuilt`, having
    /// said `errors`, its lines that begin `error:`, and written
    /// `said` on its standard output. One that passed is held to
    /// what the run compared, and where it isn't met nothing more is
    /// said of it: that it passed would be said of what the run never
    /// compared. Why a run stays failed where this build passed, that
    /// it lost a file too, and what the failure the run ends on read
    /// from the tree as it stands are said here, since Nix's own
    /// lines say none of them.
    pub fn ended(&self, rebuilt: bool, errors: &[String], said: &[u8]) -> Outcome {
        let mut read = Vec::new();
        if rebuilt {
            if !self.compared.met(said) {
                return Outcome::Unknown;
            }
            if self.alone {
                return Outcome::Passed;
            }
            if let Some(beside) = &self.beside {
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
            // One that only lost files again built nothing that failed.
            if !twice.alone {
                read.extend(&self.read);
            }
        }
        // Where something else failed in the build before, that
        // failure stands too.
        if !self.alone {
            read.extend(self.first_read);
        }
        compared::failed(&read)
    }
}
