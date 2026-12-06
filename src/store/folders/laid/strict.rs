//! Where the close is at its strictest: only on a machine where an
//! answering end of a build that keeps copies has answered. An end
//! from before runs as the node's account and writes each file a far
//! machine sends for its group to write, keeping no copy, and nothing
//! in the folder tells such a file from one another account wrote in
//! place. Taken as another's, every line such an end relays for a
//! sender held elsewhere would be left unread; taken as the account's
//! own, an account that may write there can write one in place. So
//! the answering end of a link says, by a mark among the claims, that
//! an end of its build has answered here, and each store turns the
//! stricter rule on as it first sees the mark, with no start. Until
//! then such a file is read as the account's own, as before the rule,
//! and only what other accounts laid before their files were judged
//! is taken as it stood ([`Folders::others_first`]).
//!
//! An end from before can still answer after the mark, as where a
//! machine falls back to its image's build for a while. What it
//! writes is then left unread, and is mended by the link and not the
//! file: a listing leaves such a file out, so a far end that holds
//! its message sends it again, and a put of a message whose file is
//! such a one still is new whatever its file says.

use std::collections::BTreeSet;
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use serde_json::Value;

use super::{SAID_EVERY, due};
use crate::store::folder::Folder;
use crate::store::folders::{Folders, moved, now, write_whole};

/// The file, among the claims, that says an answering end of a build
/// that keeps a copy of each file it writes has answered on this
/// machine. It holds when the first did, and is never taken away.
pub(in crate::store::folders) const KEEPS: &str = "ends.keep-copies";

/// The kinds of folder closed where other accounts may write in them.
const KINDS: [&str; 3] = ["messages", "presence", "leases"];

/// What a store and its clones know of the mark.
#[derive(Debug, Default)]
pub(in crate::store::folders) struct Strict {
    /// Whether the mark was seen: it is never taken away, so it is
    /// looked for only until it is.
    seen: AtomicBool,
    /// The first openings this process has asked for: each kind's at
    /// the strictest, and the messages' before it.
    opened: Mutex<BTreeSet<String>>,
    /// When this process last said the stricter close is off.
    off: Mutex<Option<Instant>>,
}

impl Folders {
    /// Says that an answering end of this build has answered here, as
    /// the end of a link that came in does before it serves. What
    /// stands in each closed folder is taken first, as it stood
    /// ([`Self::first_closed`]), so a store that sees the mark finds
    /// it taken. Nothing where the mark stands.
    pub fn keeps_copies(&self) -> io::Result<()> {
        if self.strict() {
            return Ok(());
        }
        self.strict.seen.store(true, Ordering::Relaxed);
        for kind in KINDS {
            // One that can't be opened takes nothing, and is judged
            // at its strictest from the mark on as any is.
            let _ = self.folder(kind);
        }
        let marked = write_whole(&self.claims, KEEPS, &Value::from(now()));
        if marked.is_err() {
            self.strict.seen.store(false, Ordering::Relaxed);
        }
        marked
    }

    /// Whether the close is at its strictest here: the mark stands.
    pub(in crate::store::folders) fn strict(&self) -> bool {
        if self.strict.seen.load(Ordering::Relaxed) {
            return true;
        }
        let found = std::fs::symlink_metadata(self.claims.join(KEEPS));
        let marked = found.is_ok_and(|found| found.is_file());
        if marked && !self.strict.seen.swap(true, Ordering::Relaxed) {
            said!(
                "an answering end of a build that keeps copies has answered on this \
                 machine, so the stricter close is on here from now: a file of this \
                 node's account's own that its group or any account may write in \
                 place is judged as another account's is"
            );
        }
        marked
    }

    /// What a file of this node's account's with no copy must be,
    /// past its own and bearing its kind's mark, to be read, as the
    /// log says it: the account's alone to write, at the strictest.
    pub(in crate::store::folders) fn alone(&self) -> &'static str {
        if self.strict() { " alone to write" } else { "" }
    }

    /// Whether this is the first opening of a folder of `kind` by
    /// this store and its clones: a kind closed at its strictest, or
    /// what names the opening before it.
    pub(in crate::store::folders) fn opens_first(&self, kind: &str) -> bool {
        let mut opened = (self.strict.opened.lock()).unwrap_or_else(PoisonError::into_inner);
        opened.insert(kind.to_owned())
    }

    /// Says, at most hourly, that the stricter close is off here.
    pub(in crate::store::folders) fn says_off(&self) {
        let mut off = (self.strict.off.lock()).unwrap_or_else(PoisonError::into_inner);
        if due(&mut off, SAID_EVERY) {
            said!(
                "the stricter close is off here, as no answering end of a build that \
                 keeps copies has answered on this machine: a file of this node's \
                 account's own that its group or any account may write in place is \
                 read as its own, and what stands in a folder other accounts may \
                 write in isn't taken as it stood, until one does, said at most hourly"
            );
        }
    }

    /// `ids`, the listing of the closed folder `messages`, less each
    /// message whose file is this account's own that another may write
    /// in place, with no copy kept of it, where the close is at its
    /// strictest: what an end from before wrote since. It is read by
    /// none, so it is listed by none, and a far end that holds it
    /// sends it again. One look at each file with no copy.
    pub(in crate::store::folders) fn unloose(
        &self,
        messages: &Folder,
        mut ids: BTreeSet<String>,
    ) -> BTreeSet<String> {
        if !self.strict() || ids.is_empty() {
            return ids;
        }
        let copies: BTreeSet<String> = (messages.copies().unwrap_or_default())
            .into_iter()
            .collect();
        ids.retain(|id| {
            let file = format!("{id}.json");
            let loose = || {
                let day = moved(messages, id);
                messages.loose(&file) || day.is_some_and(|day| day.loose(&file))
            };
            copies.contains(&file) || !loose()
        });
        ids
    }
}
