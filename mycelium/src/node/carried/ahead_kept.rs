//! The passes ahead this node laid here, kept in a book of its own
//! until each one's session arrives or its landing is dropped.
//!
//! A pass laid ahead stands on this machine as a second copy of a
//! scratch, tens of gigabytes at the most, for a session that runs
//! on another. Its session's arrival takes it up, and the machine
//! that session runs on asks it dropped where no carry will follow.
//! A session that ends where it runs, or whose machine is lost,
//! does neither, and the pass would hold the disk for good. The node
//! that laid it is the one that can take it away: it ran the word
//! that laid it, as a session's account and in its fence, and only
//! it can run the word that drops it.
//!
//! So the node writes down each pass as it lays it: the hypha, the
//! session, the machine that asked, the fence it ran in, when it
//! first laid one for that session, when an ask last named it, and
//! how many bytes its passes said they laid. It reads none of what
//! `pi-carry` keeps of a pass, which is another account's on a
//! machine whose sessions run apart. The book is one file beside the
//! node's record of carries, a realm's own, written whole beside
//! itself, flushed to the disk and moved into place, so a machine
//! that stops hard leaves the book it had or the one it wrote. One
//! process changes it at a time.
//!
//! A pass is laid only where it can be written down first: one this
//! node kept no word of would never be taken away. So a book that
//! can't be read or kept refuses a lay, as does one that holds
//! [`KEPT_MOST`] passes, and neither refuses a drop. What a book
//! that can't be read costs is every pass ahead on this machine, and
//! never a carry, which goes with no pass.
//!
//! What the book says is run as a word, so it is held to what an ask
//! is: a line whose hypha, session or machine no ask could have
//! named ([`Kept::named_as_asked`]) is read as not there.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};

use crate::bulk::lines::is_name;
use crate::carry::settle::put_whole;
use crate::declared::Kind;
use crate::wire::LayAheadAsked;

/// How long a pass no ask names stands here before the next ask on
/// this machine takes it away where its session never arrived: a
/// day, as a part of a carry that failed before its start lies
/// ([`crate::bulk::LEFT_FOR`]). It is read at an ask and never by a
/// clock of the node's own, so a machine nobody asks holds what it
/// held.
pub(super) const UNNAMED_FOR: jiff::SignedDuration = jiff::SignedDuration::from_hours(24);

/// The most passes a node keeps laid ahead, over every session: a
/// lay past it is refused until one is followed or dropped. Each ask
/// writes the book whole, and whoever proves a link's end chooses
/// how many sessions it names.
pub(super) const KEPT_MOST: usize = 512;

/// One session's passes laid ahead here, as the book keeps them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Kept {
    /// The hypha whose scratch the passes are of, by its id.
    pub quest: String,
    /// The session they were sent ahead of.
    pub session: String,
    /// The machine that session runs on, which asked them laid.
    pub from: String,
    /// The fence they were last laid in, which a drop of this node's
    /// own runs in, raised as a lay's is.
    pub fence: Kind,
    /// When this node first laid a pass for the session, kept as
    /// `at`: a session of that id present here since then arrived
    /// in it.
    #[serde(rename = "at")]
    pub first: jiff::Timestamp,
    /// When an ask last named the session's passes here, kept as
    /// `since`: the time a pass no ask names is counted from.
    #[serde(rename = "since")]
    pub named: jiff::Timestamp,
    /// How many bytes its passes said they laid, added up: more than
    /// stands where a later pass laid a file again.
    pub bytes: u64,
    /// When this node last tried to take it away and couldn't, kept
    /// as `failed_at`, which it tries again only a day on.
    #[serde(default, rename = "failed_at", skip_serializing_if = "Option::is_none")]
    pub failed: Option<jiff::Timestamp>,
}

impl Kept {
    /// Whether these are the passes `asked` names, which the machine
    /// `from` asks of.
    pub(super) fn is_of(&self, asked: &LayAheadAsked, from: &str) -> bool {
        self.quest == asked.quest && self.session == asked.session && self.from == from
    }

    /// Whether an ask could have named these: the hypha and the
    /// session within an ask's bounds, and the machine by one plain
    /// name. This node writes down no other, so one that isn't was
    /// written by another hand, and no word is run by it.
    fn named_as_asked(&self) -> bool {
        LayAheadAsked::named_within(&self.quest, &self.session) && is_name(&self.from)
    }

    /// Whether, at `now`, no ask has named it and no drop of this
    /// node's was tried for longer than [`UNNAMED_FOR`].
    pub(super) fn unnamed_a_day(&self, now: jiff::Timestamp) -> bool {
        let since = self
            .failed
            .map_or(self.named, |failed| failed.max(self.named));
        now.duration_since(since) > UNNAMED_FOR
    }
}

/// Why a pass can't be written down.
pub(super) enum Unkept {
    /// The book holds [`KEPT_MOST`] passes.
    Full,
    /// The book couldn't be read or written, and why.
    Failed(String),
}

/// Held by whoever changes a book, so no change is lost between two
/// asks answered at once.
static CHANGING: Mutex<()> = Mutex::new(());

/// The book of the passes laid ahead here, in its file.
pub(super) struct Book(PathBuf);

impl Book {
    /// `realm`'s own book beside the record of carries `carries`:
    /// one realm's node never reads another's, though each keeps its
    /// state in the machine's one folder.
    pub(super) fn beside(carries: &Path, realm: &str) -> Self {
        Self(carries.with_file_name(format!("laid-ahead-{realm}.json")))
    }

    /// Each session's passes the book keeps, none where it was never
    /// written, and none of a line no ask could have named
    /// ([`Kept::named_as_asked`]).
    ///
    /// # Errors
    ///
    /// Where the file is there and can't be read as a book.
    pub(super) fn read(&self) -> Result<Vec<Kept>, String> {
        let unread =
            |why: &dyn std::fmt::Display| format!("{} can't be read: {why}", self.0.display());
        match fs::read(&self.0) {
            Ok(bytes) => serde_json::from_slice::<Vec<Kept>>(&bytes)
                .map(|kept| kept.into_iter().filter(Kept::named_as_asked).collect())
                .map_err(|error| unread(&error)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(unread(&error)),
        }
    }

    /// Reads the book, has `change` change it, and keeps it where
    /// that says it changed anything, whole: beside itself first,
    /// flushed to the disk and moved into place, as the node writes
    /// its other whole files ([`put_whole`]), so neither a reader
    /// nor a machine that stops hard finds it half written.
    fn changed(&self, change: impl FnOnce(&mut Vec<Kept>) -> bool) -> Result<(), String> {
        let _one = CHANGING.lock().unwrap_or_else(PoisonError::into_inner);
        let mut kept = self.read()?;
        if !change(&mut kept) {
            return Ok(());
        }
        let unkept = |error: io::Error| format!("{} can't be kept: {error}", self.0.display());
        let bytes = serde_json::to_vec(&kept).map_err(|error| unkept(error.into()))?;
        put_whole(&self.0, &bytes).map_err(unkept)
    }

    /// Writes down that `asked`, which `from` asks at `now` and which
    /// runs in `fence` here, names its session's passes: those kept
    /// are named anew, and where none is kept and the ask lays one,
    /// the session's first is. With `anew`, a lay of passes kept
    /// begins them again as first laid now with no byte laid: what
    /// was kept is a landing its session arrived in and left.
    ///
    /// # Errors
    ///
    /// Where a pass to lay is the first of its session and the book
    /// is full, or the book can't be read or kept.
    pub(super) fn named(
        &self,
        asked: &LayAheadAsked,
        (from, fence): (&str, Kind),
        (now, anew): (jiff::Timestamp, bool),
    ) -> Result<(), Unkept> {
        let mut full = false;
        let changed = self.changed(|kept| {
            if let Some(one) = kept.iter_mut().find(|one| one.is_of(asked, from)) {
                one.named = now;
                if !asked.drop {
                    one.fence = fence;
                }
                if anew && !asked.drop {
                    (one.first, one.bytes, one.failed) = (now, 0, None);
                }
                return true;
            }
            full = !asked.drop && kept.len() >= KEPT_MOST;
            if asked.drop || full {
                return false;
            }
            kept.push(Kept {
                quest: asked.quest.clone(),
                session: asked.session.clone(),
                from: from.to_owned(),
                fence,
                first: now,
                named: now,
                bytes: 0,
                failed: None,
            });
            true
        });
        match changed {
            Ok(()) if full => Err(Unkept::Full),
            Ok(()) => Ok(()),
            Err(why) => Err(Unkept::Failed(why)),
        }
    }

    /// Adds `bytes` to what the passes `asked` names, from `from`,
    /// said they laid.
    pub(super) fn laid(&self, asked: &LayAheadAsked, from: &str, bytes: u64) -> Result<(), String> {
        self.changed(|kept| {
            let one = kept.iter_mut().find(|one| one.is_of(asked, from));
            one.is_some_and(|one| {
                one.bytes = one.bytes.saturating_add(bytes);
                bytes > 0
            })
        })
    }

    /// Forgets the passes `asked` names, from `from`: dropped, or
    /// never laid, or their session's own now.
    pub(super) fn forget(&self, asked: &LayAheadAsked, from: &str) -> Result<(), String> {
        self.changed(|kept| {
            let before = kept.len();
            kept.retain(|one| !one.is_of(asked, from));
            kept.len() != before
        })
    }

    /// Writes down that a drop of this node's own of the passes
    /// `asked` names, from `from`, failed at `now`.
    pub(super) fn failed(
        &self,
        asked: &LayAheadAsked,
        from: &str,
        now: jiff::Timestamp,
    ) -> Result<(), String> {
        self.changed(|kept| {
            let one = kept.iter_mut().find(|one| one.is_of(asked, from));
            one.is_some_and(|one| {
                one.failed = Some(now);
                true
            })
        })
    }
}
