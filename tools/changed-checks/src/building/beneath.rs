//! What a failed build is built once more for where its builders
//! ended red: derivations the base's checks rest on too.
//!
//! A gate builds what its change moved, and what that rests on where
//! the store holds no output of it. A derivation among the requisites
//! of the base's derivations is, letter for letter, one the change
//! didn't move: its inputs are the base's, so the change can't be why
//! it ended red, and a run that fails on it tells its writer nothing
//! of the change. Where every builder that ended red is such a one,
//! the build is handed to Nix once more, with the checks that waited
//! on them, and no more than once: red a second time, the tree is
//! red there and the run fails.
//!
//! A derivation the base's checks don't rest on differs from the
//! base's, and the change may be why it is red: where one of those
//! ended red, nothing is built again. Nor is anything where the build
//! failed some other way too (`nix/said.rs`), or where the store
//! couldn't say what the base's checks rest on.
//!
//! Each build once more is said with the derivations and how both
//! builds ended, and kept as a line of JSON in
//! `changed-checks/once-more.jsonl` under the state folder, for
//! whoever keeps the machine to count: a red it hides is a reason to
//! take it out.
//!
//! The same word of the store counts, of the derivations a build
//! built, those the base's checks rest on: built only because this
//! store held no output of them, they are what a machine sharing its
//! base's outputs would have been spared.

use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::json;

use super::nix::Said;
use super::{Kept, answered, is_a_file, named, within, written_as_a_path};
use crate::checks::Derivations;
use crate::state;

/// How long the store is given to say what the base's checks rest on.
/// On 15 December it named the 26,790 paths core's 1,598 checks rest
/// on in 3.5 s.
const ANSWERS_WITHIN: Duration = Duration::from_secs(60);

/// What the base's checks rest on, or why the store couldn't say.
pub(super) type Rested = Result<BTreeSet<String>, String>;

/// What is said of derivations built once more.
const ONCE: &str = "ended red as the very derivations the base's checks rest on, which this \
                    change moved none of, so they are built once more, with the checks that \
                    waited on them, and no more than once";

/// What is said of derivations that ended red and aren't built again.
const OWN: &str = "ended red as derivations the base's checks don't rest on, which this change \
                   may have moved, so nothing is built once more";

/// What the store says the derivations of `base` rest on, themselves
/// among them. Only one that is a file written as a store's path is
/// asked of, since nix-store fails its whole ask for one path it
/// doesn't hold: a base evaluated by an earlier run may have lost
/// some to a collection, and what rests on those alone is then taken
/// for the change's own, which builds nothing again.
fn rested_on(base: &Derivations) -> Rested {
    let files: Vec<&str> = base
        .values()
        .filter_map(Option::as_deref)
        .filter(|file| written_as_a_path(file) && is_a_file(file))
        .collect();
    if files.is_empty() {
        return Ok(BTreeSet::new());
    }
    let mut asking = Command::new("nix-store");
    asking
        .args(["--query", "--requisites", "--"])
        .args(files)
        .stdin(Stdio::null());
    answered(within(asking, ANSWERS_WITHIN))
}

impl Kept<'_> {
    /// What the base's checks rest on, asked of the store by the
    /// first build here to want it and once a run.
    pub(super) fn rested(&self) -> &Rested {
        self.rested.get_or_init(|| rested_on(self.before))
    }
}

/// Say how many of the derivations a build built, by what it `said`,
/// the base's checks rest on; nothing of a build that built none.
pub(super) fn counted(said: &Said, kept: &Kept) {
    let built = said.built.len();
    if built == 0 {
        return;
    }
    match kept.rested() {
        Ok(rested) => {
            let same = said.built.intersection(rested).count();
            let derivations = if built == 1 {
                "derivation"
            } else {
                "derivations"
            };
            eprintln!(
                "changed-checks: of the {built} {derivations} this build built, the base's \
                 checks rest on {same}"
            );
        }
        Err(why) => eprintln!(
            "changed-checks: the store couldn't say what the base's checks rest on, so what \
             this build built isn't counted against them: {why}"
        ),
    }
}

/// The derivations a failed build is built once more for, by what it
/// `said`: those whose builders ended red, where that is all that
/// failed and the base's checks rest on every one. Which they are,
/// and why nothing is built again where it isn't, are said here.
pub(super) fn again<'a>(said: &'a Said, kept: &Kept) -> Option<Vec<&'a str>> {
    let red = said.red()?;
    let rested = match kept.rested() {
        Ok(rested) => rested,
        Err(why) => {
            eprintln!(
                "changed-checks: the store couldn't say what the base's checks rest on, so \
                 nothing that ended red is built once more: {why}"
            );
            return None;
        }
    };
    let own: Vec<&str> = red
        .iter()
        .copied()
        .filter(|one| !rested.contains(*one))
        .collect();
    if own.is_empty() {
        eprintln!("changed-checks: {}", named(ONCE, &red));
        Some(red)
    } else {
        eprintln!("changed-checks: {}", named(OWN, &own));
        None
    }
}

/// How a build once more ended.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Ended {
    Green,
    Red,
    Unbegun,
}

/// Say and keep how the build once more of `red` ended, in a tree
/// that was `commit` when the run compared it, if it was a commit.
pub(super) fn ended(red: &[&str], commit: Option<&str>, how: Ended) {
    let (again, said) = match how {
        Ended::Green => ("green", "what ended red before ended green"),
        Ended::Red => (
            "red",
            "that build ended red too, and nothing is built a third time, so the run fails; \
             red before",
        ),
        Ended::Unbegun => (
            "unbegun",
            "that build never began, so the run stays failed; red before",
        ),
    };
    let said = format!("built once more, {said}");
    eprintln!("changed-checks: {}", named(&said, red));
    let at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let line = json!({"at": at, "commit": commit, "red": red, "again": again});
    let log = state().join("changed-checks/once-more.jsonl");
    if let Err(why) = appended(&log, &line.to_string()) {
        eprintln!(
            "changed-checks: the build once more couldn't be kept in {}: {why}",
            log.display()
        );
    }
}

/// Add `line` to the end of `log`, in a folder made where there is
/// none.
fn appended(log: &Path, line: &str) -> io::Result<()> {
    if let Some(folder) = log.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut file = OpenOptions::new().create(true).append(true).open(log)?;
    file.write_all(format!("{line}\n").as_bytes())
}
