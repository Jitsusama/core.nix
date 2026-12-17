//! The floor a take is held to: no build older than the one the machine
//! holds of its kind, by the time each says of itself.
//!
//! A cache's times are signed by nothing, so a build says its own: its
//! revision, the time of the commit it was built from in whole seconds,
//! in a file inside the signed path. That orders builds by when they
//! were committed, not by which came of which. One timed more than a day
//! past this machine's clock is refused too, since once taken it would
//! be the floor for every build made before then.
//!
//! Each kind says its revision in a file of its own, and is held
//! against what the machine holds of that kind: a build of mycelium
//! against the build the node runs, a harness against the harness its
//! profile names, and pi against the pi its own profile names. Pi is
//! held as a harness is, saying none taken after none: the pi a machine
//! takes says no revision yet. A build of mycelium that says no
//! revision is never taken, and a node that can't say the revision it
//! runs takes none at all, since it can't tell a take forward from one
//! back. A harness that says none is refused only where the one the
//! profile names says one, since machines ran harnesses that said none
//! when theirs began to: such a machine takes another that says none,
//! as it did before, and from the first that says one never one that
//! doesn't.
//!
//! A build's revision is read only once nix found the build signed:
//! until then the file is anyone's, and could be a link to anything.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// How far past this machine's clock a build's revision may be: a
/// builder's clock may run ahead of a node's, by far less than a day.
pub const AHEAD: Duration = Duration::from_secs(24 * 60 * 60);

/// What a kind of build is held to the floor by.
pub struct Floor {
    /// The file in a build that says its revision, the time of the
    /// commit it was built from in whole seconds.
    pub file: &'static str,
    /// What holds the build the machine has of the kind now, as a
    /// refusal says it of one.
    holds: &'static str,
    /// Whether a build that says no revision is taken where the one
    /// the machine holds says none either.
    unsaid_after_unsaid: bool,
}

/// A build of mycelium's, which `nix/outputs.nix` writes its revision
/// beside where a machine names it, held against the build the node
/// runs.
pub const MYCELIUM: Floor = Floor {
    file: "share/mycelium/revision",
    holds: "this node runs",
    unsaid_after_unsaid: false,
};

/// A harness's, which what builds one writes its revision into, held
/// against the harness its profile names.
pub const HARNESS: Floor = Floor {
    file: "share/agentic-harness/revision",
    holds: "the harness's profile names",
    unsaid_after_unsaid: true,
};

/// Pi's, which a pi built to be taken writes its revision into, held
/// against the pi its profile names.
pub const PI: Floor = Floor {
    file: "share/pi/revision",
    holds: "pi's profile names",
    unsaid_after_unsaid: true,
};

/// The floor a build of `kind` is held to.
#[must_use]
pub fn of(kind: super::Kind) -> &'static Floor {
    match kind {
        super::Kind::Mycelium => &MYCELIUM,
        super::Kind::Harness => &HARNESS,
        super::Kind::Pi => &PI,
    }
}

/// The harness `profile` names, through its links, which a take of
/// the harness at `path` is held against: none where there is no
/// profile, as on a machine that never took a harness, which has none
/// to go back from. Pi's profile is read alike, `thing` saying which a
/// refusal names. None too where its links end at an entry of `store`
/// that is there no more ([`swept_from`]), which the log says: nix's
/// collector swept a harness its unit had just taken, and a machine
/// held to a build it can't read would take no other until a hand had
/// the store fetch the lost one back.
///
/// # Errors
///
/// When there is a profile and what it names can't be found any other
/// way, so nothing says what the take would go back from.
pub fn named_by(
    profile: &Path,
    store: &Path,
    path: &Path,
    thing: &str,
) -> Result<Option<PathBuf>, String> {
    let absent = |error: &std::io::Error| error.kind() == ErrorKind::NotFound;
    let error = match std::fs::canonicalize(profile) {
        Ok(named) => return Ok(Some(named)),
        Err(_)
            if profile
                .symlink_metadata()
                .is_err_and(|error| absent(&error)) =>
        {
            return Ok(None);
        }
        Err(error) => error,
    };
    match swept_from(store, profile) {
        Some(gone) => {
            said!(
                "mycelium: {} names {}, a build the store holds no more, so {} is held \
                 against no {thing} before it",
                profile.display(),
                gone.display(),
                path.display()
            );
            Ok(None)
        }
        None => Err(format!(
            "{} names a {thing} that can't be found ({error}), so {} can't be held against \
             it and isn't taken",
            profile.display(),
            path.display()
        )),
    }
}

/// The entry of `store` that the links of `profile` end at, where it
/// is there no more: none where they end anywhere else, as at a link
/// of the profile's that is missing, or lead round to one already
/// followed.
fn swept_from(store: &Path, profile: &Path) -> Option<PathBuf> {
    let (mut at, mut followed) = (profile.to_owned(), Vec::new());
    while let Ok(names) = std::fs::read_link(&at) {
        if followed.contains(&at) {
            return None;
        }
        let next = at.parent()?.join(names);
        followed.push(std::mem::replace(&mut at, next));
    }
    let gone = (at.symlink_metadata()).is_err_and(|error| error.kind() == ErrorKind::NotFound);
    (gone && super::checked(store, &at).is_ok()).then_some(at)
}

/// The revision the build `given`'s node runs says of itself, which a
/// take holds a build against, so the node can say which build it is:
/// none where the program the node is lies in no build of its store,
/// as one a person built by hand, or its build says none.
#[must_use]
pub fn revision_run_by(given: &super::Given) -> Option<u64> {
    build_of(&given.store, &given.runs).and_then(|build| MYCELIUM.said_by(&build))
}

/// The build in `store` that holds the program `runs`, if one does.
pub(super) fn build_of(store: &Path, runs: &Path) -> Option<PathBuf> {
    let (within, runs) = (
        std::fs::canonicalize(store).ok()?,
        std::fs::canonicalize(runs).ok()?,
    );
    let name = runs.strip_prefix(&within).ok()?.components().next()?;
    Some(store.join(name))
}

/// The revision the build of mycelium at `path` says, if it says one.
pub(super) fn revision_of(path: &Path) -> Option<u64> {
    MYCELIUM.said_by(path)
}

/// Why the node of `machine`, which runs the build `ran` of its store or
/// a program of none, takes no build of mycelium at `path`, if it
/// takes none: it can't say which revision it runs, so it can't tell a
/// take forward from one back.
///
/// What it gives: a refusal that names the machine and says what its
/// node runs and why that floors nothing, then what mends it, which is
/// no take and nothing its asker does: a switch, or a cloud machine
/// made anew, so it ends as a refusal no call mends does
/// ([`crate::acts::TELLS`]).
pub(super) fn unsaid(machine: &str, ran: Option<&Path>, path: &Path) -> Option<String> {
    let runs = match ran {
        Some(ran) if MYCELIUM.said_by(ran).is_some() => return None,
        Some(ran) => format!(
            "runs {}, which says no revision in {}, so nothing says which builds would take \
             it back and",
            ran.display(),
            MYCELIUM.file
        ),
        None => "runs a program that lies in no build of its store, so it says no revision \
                 and"
        .to_owned(),
    };
    Some(format!(
        "{machine}'s node {runs} {} isn't taken: a switch that names a build for its nodes \
         that says its commit mends it, as does making a cloud machine anew from an image \
         that holds one; no call of mycelium's does: {}",
        path.display(),
        crate::acts::TELLS
    ))
}

/// This machine's clock, in the whole seconds a revision counts.
pub fn now() -> u64 {
    u64::try_from(jiff::Timestamp::now().as_second()).unwrap_or(0)
}

impl Floor {
    /// Why the build at `path` would take the machine back, if it
    /// would: it says no revision, or one older than the build `held`
    /// says, which the machine holds of its kind now. Or why it would
    /// keep the machine from going on: it says one more than [`AHEAD`]
    /// after `now`, in seconds as a revision counts them, and once
    /// taken would be the floor for every build timed before it.
    ///
    /// # Errors
    ///
    /// When the build is below the floor or too far ahead, saying which.
    pub fn passes(&self, path: &Path, held: Option<&Path>, now: u64) -> Result<(), String> {
        let holding = held.and_then(|held| self.said_by(held));
        let Some(revision) = self.said_by(path) else {
            let since = match holding {
                None if self.unsaid_after_unsaid => return Ok(()),
                Some(holding) if self.unsaid_after_unsaid => {
                    format!("and {} one that says {holding}", self.holds)
                }
                _ => "as every build that keeps take's floor does".to_owned(),
            };
            return Err(format!(
                "{} says no revision in {}, {since}, so it isn't taken: one that says none \
                 could be any build, of any age; take one that says its revision there",
                path.display(),
                self.file
            ));
        };
        if revision > now.saturating_add(AHEAD.as_secs()) {
            return Err(format!(
                "{} is revision {revision}, more than a day after {now}, the time by this \
                 machine's clock, so it isn't taken: once it was, no build timed before it \
                 could be; take one timed no more than a day after this machine's clock",
                path.display()
            ));
        }
        match holding {
            Some(holding) if revision < holding => Err(format!(
                "{} is revision {revision}, older than the {holding} {}, so it isn't taken: \
                 a take never goes back to an older build; take one of revision {holding} \
                 or later",
                path.display(),
                self.holds
            )),
            _ => Ok(()),
        }
    }

    /// Why the build at `path` moves the machine nowhere, if it
    /// doesn't: it is another build than `held`, which the machine
    /// holds of its kind now, and says the revision that one says.
    pub fn same(&self, path: &Path, held: Option<&Path>) -> Option<String> {
        let held = held.filter(|&held| held != path)?;
        let revision = self.said_by(path)?;
        (self.said_by(held) == Some(revision)).then(|| {
            format!(
                "{} is revision {revision}, the revision of the build {}, {}",
                path.display(),
                self.holds,
                held.display()
            )
        })
    }

    /// The revision the build at `path` says, if it says one: 0, said
    /// by a build from a tree with no commit to time, is none.
    pub fn said_by(&self, path: &Path) -> Option<u64> {
        std::fs::read_to_string(path.join(self.file))
            .ok()?
            .trim_end()
            .parse()
            .ok()
            .filter(|&revision| revision > 0)
    }
}
