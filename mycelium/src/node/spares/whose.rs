//! Whose the broker's records and pi's are, and how each is read.
//!
//! Found under the node's own state home they are its own account's,
//! and are read as they always were. A node told where its sessions'
//! harness keeps its state reads them there, where the sessions'
//! account writes them, a fenced session of it among them. So each is
//! then opened without following a link at its name and without
//! waiting, read no further than [`MOST`], and believed only in ids
//! that are plain names and only of a folder owned by the account
//! that owns the folder the records lie in, or for a tree known by
//! the root alone the root, asked of that folder's own name with no
//! link followed there, whoever owns the folder told. That
//! keeps the account from stopping the node by what it lays there,
//! from refusing runs in what isn't its own, and from writing the
//! node's log and another machine's refusal in words of its choosing.
//! It is no boundary against that account, which may rewrite or
//! remove its records: they refuse a run and spare none. How many
//! records a run reads is not bounded, nor what they hold together
//! while it is judged.

use std::fs;
use std::io::Read as _;
use std::os::fd::OwnedFd;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};

use crate::share::ledger::is_quest;

use super::opening::{OPENED_AS, path_of};
use super::{Session, Trees, quest_of};

/// The most of a record another account writes that is read, in
/// bytes: a longer one names nothing.
pub(super) const MOST: u64 = 1 << 20;

/// Whose the records are.
pub(super) enum Whose {
    /// The node's own account's.
    Own,
    /// Another account's: `recorded` owns the folder the broker's
    /// records lie in and `rooted` the root the trees are cut under,
    /// each nobody where nothing is at that name.
    Theirs {
        recorded: Option<u32>,
        rooted: Option<u32>,
    },
}

impl Whose {
    /// Whose the records of `trees` are. Under a folder told, the
    /// folder the records lie in and the root the trees are cut under
    /// are each asked for their owner as a run is judged, so one made
    /// since the node started counts. Each is asked of its own name,
    /// with no link followed there: a link laid at that name is its
    /// layer's, whoever owns what it points at.
    pub(super) fn of(trees: &Trees) -> Self {
        let owner = |folder: &Path| fs::symlink_metadata(folder).ok().map(|found| found.uid());
        if trees.told.is_none() {
            return Self::Own;
        }
        Self::Theirs {
            recorded: owner(&trees.records),
            rooted: owner(&trees.root),
        }
    }

    /// Whether a run may be spared its fence by them: by the node's
    /// own alone.
    pub(super) const fn spares(&self) -> bool {
        matches!(self, Self::Own)
    }

    /// Whether the root the trees are cut under makes `tree`, a
    /// folder in it, a work tree. The node's own makes any. Another
    /// account's makes only a folder at that very name, with no link
    /// followed there, owned by the account that owns the root: so a
    /// root laid as a link to the root of the machine makes no
    /// folder there a work tree.
    pub(super) fn binds(&self, tree: &Path) -> bool {
        match self {
            Self::Own => true,
            Self::Theirs { rooted, .. } => owned_by(tree, *rooted).is_some(),
        }
    }

    /// The path of the work tree a record makes of `tree`, or none
    /// where it makes none. The node's own makes one of any folder.
    /// Another account's makes one only of a folder at that very
    /// name, with no link followed there, owned by the account that
    /// owns the folder the records lie in, and names it by the path
    /// of the folder that was opened and asked for its owner: so a
    /// record naming the root of the machine makes no folder a work
    /// tree, a link is never bound, whoever owns what it points at,
    /// and a name laid as a link since names nothing else.
    pub(super) fn bound(&self, tree: &Path) -> Option<PathBuf> {
        match self {
            Self::Own => fs::canonicalize(tree).ok(),
            Self::Theirs { recorded, .. } => path_of(&owned_by(tree, *recorded)?).ok(),
        }
    }

    /// What the record at `path` holds, or none where it can't be
    /// read. Another account's is opened without following a link at
    /// its name and without waiting, as a pipe laid there would have
    /// it wait, and is none where it holds more than [`MOST`].
    pub(super) fn read(&self, path: &Path) -> Option<Vec<u8>> {
        use rustix::fs::{Mode, OFlags};
        if self.spares() {
            // The node's own: a record gone since it was listed
            // records no tree, and one unread is taken as gone.
            return fs::read(path).ok();
        }
        let flags = OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let file = fs::File::from(rustix::fs::open(path, flags, Mode::empty()).ok()?);
        let mut held = Vec::new();
        file.take(MOST + 1).read_to_end(&mut held).ok()?;
        let whole = u64::try_from(held.len()).is_ok_and(|read| read <= MOST);
        whole.then_some(held)
    }

    /// The `sessions` a record says hold its tree: of another
    /// account's record, only those whose id is a plain name.
    pub(super) fn holders(&self, sessions: Vec<String>) -> Vec<String> {
        let kept = |session: &String| self.spares() || plain(session);
        sessions.into_iter().filter(kept).collect()
    }

    /// The quest `session` works, one [`Self::holders`] kept, as pi's
    /// record of it in `sessions` says ([`quest_of`]): of another
    /// account's record, none where it can't be read as [`Self::read`]
    /// reads, or names what is no quest's id.
    pub(super) fn quest_of(&self, session: &str, sessions: &Path) -> Option<String> {
        if self.spares() {
            return quest_of(session, sessions);
        }
        let text = self.read(&sessions.join(format!("{session}.json")))?;
        let quest = serde_json::from_slice::<Session>(&text).ok()?.quest?;
        is_quest(&quest).then_some(quest)
    }
}

/// The folder at `tree`, opened with no link followed at its name,
/// where `account` owns it: none where nobody is the account.
fn owned_by(tree: &Path, account: Option<u32>) -> Option<OwnedFd> {
    use rustix::fs::{Mode, OFlags};
    // A slash left at the end of a name has a link there followed.
    let tree: PathBuf = tree.components().collect();
    let flags = OPENED_AS | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let opened = rustix::fs::open(tree.as_path(), flags, Mode::empty()).ok()?;
    let owner = rustix::fs::fstat(&opened).ok()?.st_uid;
    (Some(owner) == account).then_some(opened)
}

/// Whether `id` is a plain name: letters, digits, `-` and `_`, and at
/// least one.
pub(super) fn plain(id: &str) -> bool {
    let of_a_name = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    !id.is_empty() && id.chars().all(of_a_name)
}

/// The quest a run asked at `machine`'s own socket runs for, where
/// `session` is proved to ask it: the one pi's record of it under
/// `trees` names.
///
/// # Errors
///
/// When pi keeps no quest for it, or the node was told where its
/// sessions' harness keeps its state: that quest picks the scratch
/// the run's fence may write, and a record another account writes
/// hands no run one.
pub(in crate::node) fn quest_asked_here(
    session: &str,
    trees: &Trees,
    machine: &str,
) -> Result<String, String> {
    if trees.told.is_some() {
        return Err(format!(
            "pi's record of {session:?} is another account's to write, where {machine}'s node \
             is told its sessions' harness keeps its state, so it names the run no quest"
        ));
    }
    quest_of(session, &trees.sessions).ok_or_else(|| format!("pi keeps no quest for {session:?}"))
}
