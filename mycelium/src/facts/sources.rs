//! Where a machine's facts are read from, beyond the machine
//! itself: the files and folders its measure reads, how long it
//! waits for a read that may not answer, and which queue's record
//! speaks for its room.

use std::path::{Path, PathBuf};
use std::time::Duration;

use super::work_disk::WITHIN;
use super::{SystemFiles, TakesHyph};
use crate::place;

/// Where a machine's facts are read from, beyond the machine itself.
#[derive(Debug, Clone)]
pub struct Sources {
    /// Its account's home, whose disk is the one measured.
    pub home: PathBuf,
    /// Its queue's record, if it keeps one anywhere.
    pub queue: Option<PathBuf>,
    /// A queue's record its node is told of, which another account than
    /// the node's keeps, as the worker on a worker machine does.
    pub told_queue: Option<PathBuf>,
    /// Where a queue's record another account keeps is looked for by a node
    /// told of none, as a worker machine's door keeps one in the data home
    /// its node and its worker share; none where nothing is looked for.
    pub found_queue: Option<PathBuf>,
    /// Its disk guard's status, if it keeps one anywhere.
    pub disk_guard: Option<PathBuf>,
    /// The file its machine's disk guard keeps its counts of each
    /// disk in, for any account to read, if one is looked for.
    pub disk_account: Option<PathBuf>,
    /// What its configuration declares, or none where nothing it declares
    /// is to be trusted, so its facts say only what is measured.
    pub declared: Option<PathBuf>,
    /// Its node's record of which probed networks answered.
    pub reached: PathBuf,
    /// Its updater's last update's ending.
    pub updated: PathBuf,
    /// Its node's last take's ending.
    pub taken: PathBuf,
    /// Its kernel's folder of what it says, `/proc` or a stand-in, whose
    /// processor pressure over the last minute its room carries.
    pub procs: PathBuf,
    /// Its kernel's root of control groups, `/sys/fs/cgroup` or a
    /// stand-in, below which a ceiling names the groups its disk pressure
    /// is read from.
    pub cgroups: PathBuf,
    /// Its system's files of what it was built from.
    pub system: SystemFiles,
    /// Whether how busy its processors are is counted from what its system
    /// says. Unlike its other facts the count moves with the work beside
    /// it, so a machine measured to stand in for another leaves it unsaid.
    /// A caller measuring the machine it runs on keeps it as
    /// [`Sources::here`] sets it: false drops the count from what the
    /// machine says, and nothing says it was dropped.
    pub busy: bool,
    /// How long its measure waits for a read of a place that may
    /// not answer, each on a thread of its own: its work disk
    /// ([`super::WorkDisk::read`]) and the link its sessions'
    /// harness stands at ([`super::BuiltFrom::starts_under`]). A
    /// second on a machine, and half a minute for one measured from
    /// nowhere, as a test's is, whose builder may be too busy to
    /// answer in a second.
    pub reads_within: Duration,
    /// Whether its node's build reads a hypha's id, as the node
    /// asked its own reader ([`Sources::taking`]). Any other
    /// program that measures holds no yes of it, a link's end
    /// measuring for a node that gives it no answer among them:
    /// the build it would answer for is its own, which may be
    /// newer than the node's.
    pub takes_hyph: TakesHyph,
}

/// The file a machine's disk guard keeps its counts in: in the
/// guard's own folder of where its system keeps a service's state.
fn disk_account() -> PathBuf {
    let state = if std::env::consts::OS == "macos" {
        "/var/db"
    } else {
        "/var/lib"
    };
    Path::new(state).join("disk-guard").join("account.json")
}

impl Sources {
    /// Where this machine's account keeps each. A machine measured in
    /// this crate's own tests looks for no record in its data home: one
    /// a door keeps on the machine building the tests would say that
    /// machine's runs for every node such a test starts, so such a test
    /// looks only where it has its thread look ([`find_at`]). A test
    /// outside the crate gives what it starts a data home of its own.
    #[must_use]
    pub fn here() -> Self {
        Self {
            home: std::env::home_dir().unwrap_or_else(std::env::temp_dir),
            queue: place::queue(),
            told_queue: None,
            found_queue: found_here(),
            disk_guard: place::disk_guard(),
            disk_account: Some(disk_account()),
            declared: Some(place::declared()),
            reached: place::reached(),
            updated: place::updated(),
            taken: crate::take::kept_in(&place::state()),
            procs: "/proc".into(),
            cgroups: "/sys/fs/cgroup".into(),
            system: SystemFiles::here(),
            busy: true,
            reads_within: WITHIN,
            takes_hyph: TakesHyph::Unread,
        }
    }

    /// The queue's record another account keeps that says this machine's
    /// room, of the two it may have: the one its node is told of, there
    /// or not, and told of none the one found where it looks for one
    /// ([`Sources::found_queue`]), once anything of that name is there.
    /// A link, a folder or a record gone stale is something there, so
    /// one found that says nothing still speaks ahead of its own
    /// login's: a door that stopped never reads as an idle room. So is
    /// one that can't be looked for, as behind a fault of its folder's.
    /// Nothing is there where the name isn't, or sits below a plain
    /// file.
    pub(super) fn kept_by_another(&self) -> Option<&Path> {
        self.told_queue.as_deref().or_else(|| self.found())
    }

    /// The queue's record found where this looks for one
    /// ([`Sources::found_queue`]) that speaks for this machine's room:
    /// none where its node is told of one, which wins, or where nothing
    /// of that name is there.
    #[must_use]
    pub fn found(&self) -> Option<&Path> {
        if self.told_queue.is_some() {
            return None;
        }
        let found = self.found_queue.as_deref()?;
        let absent = std::fs::symlink_metadata(found).is_err_and(|error| {
            matches!(
                error.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
            )
        });
        (!absent).then_some(found)
    }

    /// Nothing beyond the machine itself: no queue, guard, declaration,
    /// reached networks or update, and no disk. A machine measured
    /// from them still says its own processors, memory and power, but
    /// not how busy those processors are or how much of a disk is free,
    /// since a test's machine judged by either would turn on whatever
    /// else its builder runs: two measured a moment apart from the
    /// root's disk differed by the bytes written between them.
    #[cfg(test)]
    pub(crate) fn nowhere() -> Self {
        Self {
            home: "/nowhere".into(),
            queue: None,
            told_queue: None,
            found_queue: None,
            disk_guard: None,
            disk_account: None,
            declared: None,
            reached: "/nowhere".into(),
            updated: "/nowhere".into(),
            taken: "/nowhere".into(),
            procs: "/nowhere/proc".into(),
            cgroups: "/nowhere/cgroup".into(),
            system: SystemFiles::nowhere(),
            busy: false,
            reads_within: Duration::from_secs(30),
            takes_hyph: TakesHyph::Unread,
        }
    }

    /// What `declared` declares, and otherwise nothing beyond the machine
    /// itself, as [`Sources::nowhere`] says.
    #[cfg(test)]
    pub(crate) fn declaring(declared: PathBuf) -> Self {
        Self {
            declared: Some(declared),
            ..Self::nowhere()
        }
    }
}

/// Has every [`Sources::here`] made on this thread look for the
/// queue's record another account keeps at `found`, as a node's data
/// home would hold it, for as long as what it answers is kept. The
/// crate's own tests otherwise look for none, since the data home they
/// run in is whoever builds them's.
#[cfg(test)]
#[must_use = "the thread looks there only while this is kept"]
pub(crate) fn find_at(found: PathBuf) -> Looking {
    FOUND_AT.set(Some(found));
    Looking
}

/// A test's thread looking for a record found where the test said
/// ([`find_at`]), until this is dropped: a thread that runs a test
/// after it looks for none again.
#[cfg(test)]
pub(crate) struct Looking;

#[cfg(test)]
impl Drop for Looking {
    fn drop(&mut self) {
        FOUND_AT.set(None);
    }
}

#[cfg(test)]
thread_local! {
    /// Where a test has this thread look for a record found.
    static FOUND_AT: std::cell::RefCell<Option<PathBuf>> =
        const { std::cell::RefCell::new(None) };
}

/// Where [`Sources::here`] looks for a record found: in the data home
/// ([`crate::place::found_queue`]).
#[cfg(not(test))]
fn found_here() -> Option<PathBuf> {
    place::found_queue()
}

/// Where [`Sources::here`] looks for a record found in the crate's own
/// tests: only where one had its thread look ([`find_at`]), since the
/// data home they run in is whoever builds them's.
#[cfg(test)]
fn found_here() -> Option<PathBuf> {
    FOUND_AT.with_borrow(Clone::clone)
}
