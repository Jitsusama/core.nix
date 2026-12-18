//! What a worker machine's node keeps of the harness laid for its
//! sessions: which one its link names, which it named before, and
//! the hold that went first on it ([`super::first`]).
//!
//! A harness is laid as the link a machine's sessions start under is
//! moved to another: [`crate::take::harness::NAME`] among its
//! profiles, or the link the node was told its sessions start under.
//! The node reads that link whenever it is asked of the lay and
//! takes a name it hasn't kept as a harness laid anew: what it kept
//! as laid is the harness laid before, and no hold has gone first.
//! It is kept beside the holds ([`kept`]), so a node started again
//! knows which hold went and what became of it, and a boot, which
//! ends every hold, takes it away with them.
//!
//! The harness laid before is held against nix's collection by a
//! root of the node's own ([`crate::take::harness::BEFORE`]), made as
//! the lay is first seen: once the link moves nothing else holds it,
//! and it is what a session lost to the new one is begun again on.
//! Between the link's move and that root a collection may take it;
//! a session is begun on it only while it stands, a folder within
//! the node's store ([`before`]).

use std::fs;
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};

use rustix::fs::{Mode, OFlags};
use serde::{Deserialize, Serialize};

use crate::node::Shared;
use crate::store::Store;

pub(in crate::node) mod said;

/// What became of the hold that went first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Verdict {
    /// Its session was present from a program begun since.
    Back,
    /// It didn't come back, for `why`.
    Lost { why: String },
}

/// The hold that went first on a laid harness.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct First {
    /// The hold's id.
    pub(super) hold: String,
    /// The session it named to be started with.
    pub(super) session: String,
    /// When it was named its start, as an RFC 3339 time.
    pub(super) at: String,
    /// The process that asked, and when it started where the node
    /// reads that: no presence of its own says the hold is back.
    pub(super) process: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) started: Option<u64>,
    /// The program the hold ran as it was named.
    pub(super) program: u32,
    /// What became of it, once that is known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) verdict: Option<Verdict>,
}

/// What a node keeps of the harness laid for its sessions.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(super) struct Lay {
    /// The harness the link names, or none where it names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) laid: Option<PathBuf>,
    /// The harness it named before that, where this node saw one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) before: Option<PathBuf>,
    /// The hold that went first on it, where one has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) first: Option<First>,
}

/// The file in `held` that keeps what the node knows of the lay. Its
/// name is no hold's id and ends as no record does, so it is read as
/// no hold's file.
fn kept(held: &Path) -> PathBuf {
    held.join("laid-harness.first")
}

/// The most bytes read of what is kept: two paths and a hold's few
/// words, with room to spare.
const KEPT_MOST: u64 = 64 << 10;

/// What the file in `held` keeps, read without waiting, through no
/// link and only from a plain file; a lay with nothing known where
/// none stands or it doesn't read.
fn kept_says(held: &Path) -> Lay {
    let flags =
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let said = rustix::fs::open(kept(held), flags, Mode::empty())
        .ok()
        .map(fs::File::from)
        .filter(|file| file.metadata().is_ok_and(|looked| looked.is_file()))
        .and_then(|file| {
            let mut said = Vec::new();
            file.take(KEPT_MOST).read_to_end(&mut said).ok()?;
            Some(said)
        });
    said.and_then(|said| serde_json::from_slice(&said).ok())
        .unwrap_or_default()
}

/// The harness the link `shared`'s sessions start under names now.
fn named<S>(shared: &Shared<S>) -> Option<PathBuf> {
    let builds = &shared.builds;
    let link = (builds.starts_under.clone())
        .unwrap_or_else(|| builds.harness.profiles.join(crate::take::harness::NAME));
    fs::read_link(link).ok()
}

/// What `shared`'s node keeps of the lay, as its link stands now: a
/// harness it hasn't kept as laid is one laid anew, kept from here
/// with the one before it, which nix is asked to hold, and with no
/// hold gone first. Each program frozen under the one before is
/// ended, its hold left parked ([`super::frozen::laid_anew`]).
pub(super) fn read<S: Store>(shared: &Shared<S>) -> Lay {
    let was = kept_says(&shared.held);
    let laid = named(shared);
    if was.laid == laid {
        return was;
    }
    let lay = Lay {
        before: was.laid.or(was.before),
        laid,
        first: None,
    };
    keep(&shared.held, &lay);
    super::frozen::laid_anew(shared);
    if let Some(before) = &lay.before {
        holds(shared, before);
    }
    lay
}

/// Keeps `lay` in `held`, the node's alone, over what stood there:
/// written whole beside it and moved into its place, so it is read
/// whole or as it was, and a link in the way isn't followed. One
/// that can't be written is said in the log, and the lay is then
/// judged anew by whoever reads next.
pub(super) fn keep(held: &Path, lay: &Lay) {
    let flags =
        OFlags::WRONLY | OFlags::CREATE | OFlags::TRUNC | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let (file, beside) = (kept(held), held.join("laid-harness.first-being-written"));
    let written = serde_json::to_vec(lay)
        .map_err(std::io::Error::other)
        .and_then(|said| {
            let made = rustix::fs::open(&beside, flags, Mode::RUSR | Mode::WUSR)?;
            fs::File::from(made).write_all(&said)?;
            fs::rename(&beside, &file)
        });
    if let Err(error) = written {
        said!(
            "what this node keeps of the harness laid for its sessions couldn't be written, \
             so the next hold to ask may go first again: {error}"
        );
    }
}

/// Asks nix to hold `before`, the harness laid before the one the
/// link names, against its collection, where something runs to ask
/// it in: a harness nix can't hold is said in the log, and a session
/// is begun on it for as long as it stands all the same.
fn holds<S: Store>(shared: &Shared<S>, before: &Path) {
    let Ok(runtime) = tokio::runtime::Handle::try_current() else {
        return;
    };
    let (realise, links) = (shared.builds.realise.clone(), shared.builds.links.clone());
    let before = before.to_owned();
    runtime.spawn(async move {
        if let Err(why) = crate::take::harness::holds_before(&realise, &links, &before).await {
            said!(
                "the harness laid before couldn't be held against collection, so a collection \
                 may take it: {why}"
            );
        }
    });
}

/// Whether `path` lies within `store` once every link in either is
/// followed, so no word of it leads out again.
fn stands_in(store: &Path, path: &Path) -> bool {
    let real = |path: &Path| fs::canonicalize(path).ok();
    real(store)
        .zip(real(path))
        .is_some_and(|(store, path)| path.starts_with(store))
}

/// The harness laid before the one `lay` keeps as laid, where it
/// stands still, a folder within `store`: what the node keeps of a
/// link that names its store's own entries says no other, so a path
/// anywhere else is one it never wrote.
pub(super) fn before<'a>(store: &Path, lay: &'a Lay) -> Option<&'a Path> {
    (lay.before.as_deref()).filter(|before| before.is_dir() && stands_in(store, before))
}
