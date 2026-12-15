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
//! on them, and no more than once in a run, however many of its
//! builds end red: failed a second time, the run fails. A build once
//! more that passes is held to the derivations the run compared, as
//! every build once more is (`once_more`).
//!
//! A derivation the base's checks don't rest on differs from the
//! base's, and the change may be why it is red: where one of those
//! ended red, nothing is built again. Nor is anything where the build
//! failed some other way too (`nix/said.rs`), or where the store
//! couldn't say what the base's checks rest on.
//!
//! Each build once more is said with the derivations and how both
//! builds ended, those whose builders ended red the second time
//! among it, and kept as a line of JSON in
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
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::json;

use super::compared::again_said;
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

/// What a run keeps of its base for the builds it makes.
#[derive(Default)]
pub(super) struct Base {
    /// What the store says its checks rest on, asked once a run.
    rested: OnceLock<Rested>,
    /// Whether the run has made its one build once more.
    spent: AtomicBool,
}

/// What is said of derivations built once more.
const ONCE: &str = "ended red as the very derivations the base's checks rest on, which this \
                    change moved none of, so they are built once more, with the checks that \
                    waited on them, and no more than once";

/// What is said of derivations that ended red after the run's one
/// build once more was asked for: asked for, since one that never
/// began has spent the run's one all the same.
const SPENT: &str = "this run's one build once more was asked for already, so nothing more \
                     that ended red is built again";

/// What is said of derivations that ended red and aren't built again.
const OWN: &str = "ended red as derivations the base's checks don't rest on, which this change \
                   may have moved, so nothing is built once more";

/// What the store says the derivations of `base` rest on, themselves
/// among them. Only one that is a file written as a store's path is
/// asked of, since nix-store fails its whole ask for one path it
/// doesn't hold: a base evaluated by an earlier run may have lost
/// some to a collection, and what rests on those alone is then taken
/// for the change's own, which builds nothing again. How many it
/// wasn't asked of is said, and where it could be asked of none, it
/// has said nothing of what the base's checks rest on.
fn rested_on(base: &Derivations) -> Rested {
    let named: Vec<&str> = base.values().filter_map(Option::as_deref).collect();
    let files: Vec<&str> = named
        .iter()
        .copied()
        .filter(|file| written_as_a_path(file) && is_a_file(file))
        .collect();
    let (all, gone) = (named.len(), named.len() - files.len());
    if all == 0 {
        return Ok(BTreeSet::new());
    }
    if files.is_empty() {
        return Err(format!(
            "none of the base's {all} derivations is a file this store holds"
        ));
    }
    if gone > 0 {
        let (are, were, them) = match gone {
            1 => ("is no file", "wasn't", "it"),
            _ => ("are no files", "weren't", "them"),
        };
        eprintln!(
            "changed-checks: {gone} of the base's {all} derivations {are} in this store and \
             {were} asked of, so what rests on {them} alone reads as the change's own"
        );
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
        self.base.rested.get_or_init(|| rested_on(self.before))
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
/// failed, the base's checks rest on every one and the run has made
/// no build once more yet. Which they are, and why nothing is built
/// again where it isn't, are said here: Nix's words are read to the
/// letter, so a Nix that words them otherwise turns this off, and
/// said, that shows the first time it happens.
pub(super) fn again<'a>(said: &'a Said, kept: &Kept) -> Option<Vec<&'a str>> {
    let Some(red) = said.red() else {
        if let Some(unread) = said.unread() {
            eprintln!(
                "changed-checks: nothing that ended red is built once more, as the build also \
                 said: {}",
                again_said(&unread)
            );
        }
        return None;
    };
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
    if !own.is_empty() {
        eprintln!("changed-checks: {}", named(OWN, &own));
        None
    } else if kept.base.spent.swap(true, Ordering::SeqCst) {
        eprintln!("changed-checks: {}", named(SPENT, &red));
        None
    } else {
        eprintln!("changed-checks: {}", named(ONCE, &red));
        Some(red)
    }
}

/// How a build once more ended.
#[derive(Debug, PartialEq)]
pub(super) enum Ended<'a> {
    /// It passed, as the derivations the run compared.
    Green,
    /// It passed, and not as the derivations the run compared by what
    /// Nix named of it: others, fewer, or none it could read.
    Unheld,
    /// It failed: by these builders ending red, where that is all it
    /// said failed.
    Red(Option<Vec<&'a str>>),
    /// It never began.
    Unbegun,
    /// It couldn't be run to its end.
    Broke,
}

/// Say and keep how the build once more of `red` ended, in a tree
/// that was `commit` when the run compared it, if it was a commit.
/// One that failed is said with the builders that ended red in it:
/// by then a red of the change's own may be all that is left.
pub(super) fn ended(red: &[&str], commit: Option<&str>, how: &Ended) {
    let (again, said) = match how {
        Ended::Green => ("green", "what ended red before ended green"),
        Ended::Unheld => (
            "unheld",
            "that build passed, though not as the derivations the run compared by what Nix \
             named of it, so the run doesn't pass by it; red before",
        ),
        Ended::Red(_) => (
            "red",
            "that build failed too, and nothing is built a third time; red before",
        ),
        Ended::Unbegun => (
            "unbegun",
            "that build never began, and no other is asked for; red before",
        ),
        Ended::Broke => (
            "broke",
            "that build couldn't be run to its end, so the run ends as broken; red before",
        ),
    };
    let said = format!("built once more, {said}");
    eprintln!("changed-checks: {}", named(&said, red));
    let at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let mut line = json!({"at": at, "commit": commit, "red": red, "again": again});
    match how {
        Ended::Red(Some(then)) => {
            let said = "in the build once more these ended red";
            eprintln!("changed-checks: {}", named(said, then));
            line["red_again"] = json!(then);
        }
        Ended::Red(None) => eprintln!(
            "changed-checks: the build once more failed in words this doesn't read as builders \
             ending red alone"
        ),
        _ => {}
    }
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
