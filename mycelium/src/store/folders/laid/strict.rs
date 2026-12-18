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
//! then such a file is read as the account's own, as before the rule.
//! What other accounts laid before their files were judged is taken
//! as it stood either way ([`Folders::others_first`]).
//!
//! An end from before can still answer after the mark, as where a
//! machine falls back to its image's build for a while. What it
//! writes for a sender held elsewhere is then left unread, and is
//! mended by the link and not the file: a listing judges such a file
//! and leaves out one it doesn't take, so a far end that holds its
//! message sends it again, and that put writes it over with a copy.
//! It wakes nobody, since the end from before woke the message's
//! sessions as it wrote it.

use std::collections::BTreeSet;
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde_json::Value;

use super::{SAID_EVERY, due};
use crate::store::folder::Folder;
use crate::store::folders::{Folders, moved, now, write_whole};

/// The file, among the claims, that says an answering end of a build
/// that keeps a copy of each file it writes has answered on this
/// machine. It holds when the first did, and is never taken away.
pub(in crate::store::folders) const KEEPS: &str = "ends.keep-copies";

/// The file, among the claims, an answering end holds locked while
/// it takes what stood and lays [`KEEPS`].
const LAYING: &str = "ends.keep-copies.lock";

/// The longest an answering end waits for [`LAYING`], whatever it
/// has left: one that gives up serves with the close off and holds
/// the stricter rule from the opening that first sees the mark, so
/// a longer wait would buy it nothing and spend what its dialler
/// waits on a hello.
const LAYS_WITHIN: Duration = Duration::from_secs(2);

/// How often an answering end that waits for [`LAYING`] looks again.
const LOOKS_AGAIN: Duration = Duration::from_millis(20);

/// The kinds of folder closed where other accounts may write in
/// them, and what each holds, as the log says it.
const KINDS: [(&str, &str); 3] = [
    ("messages", "message"),
    ("presence", "presence"),
    ("leases", "holding"),
];

/// What a store and its clones know of the mark.
#[derive(Debug, Default)]
pub(in crate::store::folders) struct Strict {
    /// Whether the mark was seen: it is never taken away, so it is
    /// looked for only until it is.
    seen: AtomicBool,
    /// The first openings this process has asked for: each kind's at
    /// the strictest, and the one of what other accounts laid in the
    /// messages, which comes before the messages' own.
    opened: Mutex<BTreeSet<String>>,
    /// When this process last said the stricter close is off: none
    /// where it never held it off.
    pub(super) off: Mutex<Option<Instant>>,
}

/// Whether `error`, of opening a closed folder in the mesh's own,
/// says that what stands in its place can't be opened as one:
/// nothing, a link or something else that is no folder, or a folder
/// this account may not open. Each is what an account that may write
/// the mesh's own folder can put there, and none passes by itself.
/// Any other fault may.
fn stands_unopenable(error: &io::Error) -> bool {
    use rustix::io::Errno;
    let said = error.raw_os_error().map(Errno::from_raw_os_error);
    matches!(
        said,
        Some(Errno::NOTDIR | Errno::LOOP | Errno::NOENT | Errno::ACCESS)
    )
}

impl Folders {
    /// Says that an answering end of this build has answered here, as
    /// the end of a link that came in does before it serves. What
    /// stands in each closed folder is taken first, as it stood, so
    /// a store that sees the mark finds it taken. Ends answer in
    /// processes of their own, several at once, so each takes and
    /// lays the mark with [`LAYING`] locked, one after another, and
    /// one that waited finds the mark laid. Whatever taking is
    /// marked already is done again ([`Self::takes_again`]): no mark
    /// stands, so an end before this one took and laid none, or
    /// stopped part-way, and what the account wrote since was read
    /// as its own all along. The mark is laid only where each
    /// closed folder's taking ran to its end and was marked so: a
    /// file a taking couldn't read or keep, or a folder it couldn't
    /// list, is counted in the taking's line and judged from the
    /// mark on as any file laid is. Where one wasn't, or the lock
    /// isn't had `within` what the end has left to wait and
    /// [`LAYS_WITHIN`] at most, the fault, and this end serves with
    /// the stricter close off. Nothing where the mark stands.
    pub fn keeps_copies(&self, within: Duration) -> io::Result<()> {
        if self.strict() {
            return Ok(());
        }
        let _laying = self.lays_alone(within.min(LAYS_WITHIN))?;
        if self.strict() {
            return Ok(());
        }
        self.strict.seen.store(true, Ordering::Relaxed);
        let marked = (self.takes_again())
            .and_then(|()| write_whole(&self.claims, KEEPS, &Value::from(now())));
        if marked.is_err() {
            self.strict.seen.store(false, Ordering::Relaxed);
        }
        marked
    }

    /// Locks [`LAYING`] among the claims for this process alone,
    /// until what it answers is let go: the fault where the file
    /// can't be had, or another end holds it past `within`, as one
    /// stopped part-way would for ever. The file is opened as a
    /// claim's lock is, without waiting and never through a link, so
    /// a FIFO or a link in its place fails the end's mark and holds
    /// up nothing, and it is made for this account alone to open,
    /// and made so again where it stands looser, since any account
    /// that may open a file may hold its lock.
    fn lays_alone(&self, within: Duration) -> io::Result<std::fs::File> {
        use rustix::fs::{FlockOperation, Mode, OFlags};
        use std::os::unix::fs::PermissionsExt as _;
        let named = |what: &str, error: io::Error| {
            io::Error::new(
                error.kind(),
                format!("{LAYING} couldn't be {what}: {error}"),
            )
        };
        let flags = OFlags::WRONLY
            | OFlags::CREATE
            | OFlags::NONBLOCK
            | OFlags::NOCTTY
            | OFlags::NOFOLLOW
            | OFlags::CLOEXEC;
        let opened = rustix::fs::open(self.claims.join(LAYING), flags, Mode::from_raw_mode(0o600))
            .map_err(|error| named("opened", error.into()))?;
        let laying = std::fs::File::from(opened);
        let found = (laying.metadata()).map_err(|error| named("looked at", error))?;
        if !found.is_file() {
            let why = format!("{LAYING} is no plain file");
            return Err(io::Error::new(io::ErrorKind::InvalidData, why));
        }
        if found.permissions().mode() & 0o077 != 0 {
            let alone = std::fs::Permissions::from_mode(0o600);
            (laying.set_permissions(alone))
                .map_err(|error| named("made this account's alone to open", error))?;
        }
        let since = Instant::now();
        loop {
            match rustix::fs::flock(&laying, FlockOperation::NonBlockingLockExclusive) {
                Ok(()) => return Ok(laying),
                Err(rustix::io::Errno::WOULDBLOCK) if since.elapsed() < within => {
                    std::thread::sleep(LOOKS_AGAIN);
                }
                Err(rustix::io::Errno::WOULDBLOCK) => {
                    let why = format!(
                        "another answering end holds {LAYING}, which this end could \
                         wait {} ms for: on Linux `lslocks` names the holder",
                        within.as_millis()
                    );
                    return Err(io::Error::new(io::ErrorKind::WouldBlock, why));
                }
                Err(error) => return Err(named("locked", error.into())),
            }
        }
    }

    /// Takes what stands in each closed folder as it stood, whether
    /// or not a taking of it is marked, as the end that holds
    /// [`LAYING`] does before it lays the mark
    /// ([`Self::taken_again`]). A folder of the account's alone
    /// holds nothing to take and is marked by nobody, and a marker
    /// an end before left of it goes ([`Self::untaken`]): where it
    /// is given to others later, its first closed opening takes
    /// what stands then, as on a machine no end marked, and this
    /// end's own opening of it is one it hasn't made. A folder
    /// whose place holds what can't be opened as one
    /// ([`stands_unopenable`]) is marked as taken with nothing
    /// taken, so no store takes it after the mark and what stands
    /// there is judged, what other accounts laid in the messages
    /// too: a fault would hold the mark off for every folder
    /// wherever an account that may write the mesh's own folder
    /// puts a link or a folder of its own in one's place. The fault
    /// where a folder can't be opened for any other cause, as where
    /// the account's own copies can't be had, which may pass and
    /// marks nothing; where a taking can't be marked or a marker
    /// taken away; and where what other accounts laid in the
    /// messages isn't marked as taken, since the account's own
    /// waits with theirs ([`Self::others_first`]): the folders
    /// after it are opened by nobody yet.
    fn takes_again(&self) -> io::Result<()> {
        for (kind, what) in KINDS {
            // This opening is the end's to do, marked or not.
            self.opens_first(kind);
            let unmarked = |error: io::Error| {
                let why =
                    format!("what stood in the {what} folder couldn't be marked as taken: {error}");
                io::Error::new(error.kind(), why)
            };
            let unopened = |error: io::Error| {
                let why = format!(
                    "the {what} folder couldn't be opened, for a cause that may pass, \
                     so nothing of it is marked and the next end tries again: {error}"
                );
                io::Error::new(error.kind(), why)
            };
            self.asks_again();
            let root = Folder::open(&self.dir, &[]).map_err(unopened)?;
            let closed = match root.folder(kind) {
                Ok(folder) => self.opened_as(&root, folder, kind).map_err(unopened)?,
                Err(error) if stands_unopenable(&error) => {
                    said!(
                        "the {what} folder couldn't be opened, so nothing in it is \
                         taken as it stood, and what stands there is judged from now \
                         as any file laid is: {error}"
                    );
                    self.taken_unopened(kind, &error).map_err(unmarked)?;
                    continue;
                }
                Err(error) => return Err(unopened(error)),
            };
            if !closed.closed() {
                // Its first closed opening is still to come.
                let mut opened =
                    (self.strict.opened.lock()).unwrap_or_else(PoisonError::into_inner);
                opened.remove(kind);
                drop(opened);
                self.untaken(kind, what)?;
            } else if kind == "messages" && !self.others_judged() {
                let theirs = "what other accounts laid there isn't marked as taken";
                return Err(unmarked(io::Error::other(theirs)));
            } else {
                self.taken_again(&closed, kind, what).map_err(unmarked)?;
            }
        }
        Ok(())
    }

    /// Whether the close is at its strictest here: the mark stands.
    /// A process that held the close off says the once that it is on.
    pub(in crate::store::folders) fn strict(&self) -> bool {
        if self.strict.seen.load(Ordering::Relaxed) {
            return true;
        }
        let found = std::fs::symlink_metadata(self.claims.join(KEEPS));
        let marked = found.is_ok_and(|found| found.is_file());
        let held_off = || {
            let off = (self.strict.off.lock()).unwrap_or_else(PoisonError::into_inner);
            off.is_some()
        };
        if marked && !self.strict.seen.swap(true, Ordering::Relaxed) && held_off() {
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
                 keeps copies has answered a link on this machine: until one does, a \
                 file of this node's account's own that its group or any account may \
                 write in place is read as its own, said at most hourly"
            );
        }
    }

    /// `ids`, the listing of the closed folder `messages`, less each
    /// message whose file is this account's own that another may write
    /// in place, with no copy kept of it, where the close is at its
    /// strictest and judging it takes none: what an end from before
    /// wrote since for a sender held elsewhere. Each such file is
    /// judged here as a reading of it would ([`Self::taken`]), since
    /// a node reads at its start only what is listed: taken, a copy
    /// is kept and it is listed; left unread, it is listed by none,
    /// and a far end that holds it sends it again. One look at each
    /// file with no copy listed, by the names kept of the copies
    /// where they stand ([`Folder::copies_held`]). A listing that
    /// can't list the copies holds nothing by here
    /// ([`Folder::names`]).
    pub(in crate::store::folders) fn unloose(
        &self,
        messages: &Folder,
        mut ids: BTreeSet<String>,
    ) -> BTreeSet<String> {
        if !self.strict() || ids.is_empty() {
            return ids;
        }
        let file = |id: &str| format!("{id}.json");
        let loose = |id: &str| {
            let day = moved(messages, id);
            messages.loose(&file(id)) || day.is_some_and(|day| day.loose(&file(id)))
        };
        // Named before any is judged, with the copies' names given
        // back: a file taken has its copy kept, which is told to the
        // names kept, and names an ask still holds are copied whole.
        let unjudged: Vec<String> = {
            let copies = messages.copies_held().unwrap_or_default();
            let bare = (ids.iter()).filter(|id| !copies.contains(&file(id)) && loose(id));
            bare.cloned().collect()
        };
        for id in unjudged {
            if self.taken(messages, &id, &file(&id)).is_none() {
                ids.remove(&id);
            }
        }
        ids
    }
}
