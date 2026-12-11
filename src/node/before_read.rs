//! What a node answers before the messages its store held as it
//! started are read.
//!
//! A node reads the newest of its store's messages as it starts, off
//! its one thread ([`super::Shared::read_messages_apart`]), and took
//! no client until they were read, so none listed a part of them. On
//! 11 December 2026 a room whose store held 94,612 messages read
//! 50,000 of them in 28.8 s. Its sessions try its socket again 1, 3,
//! 7, 15 and 31 s after a node went, each to say its presence, and
//! the machine that made the room carries a session's end out 20 s
//! after it hears it: the try at 15 s was answered at 29 s, so the
//! room's rows ended there and came back, each start of its node.
//!
//! So clients are taken once the sessions are judged, and each ask
//! waits here for that read's end, as it waited unanswered in the
//! socket's backlog, but the words of [`NODE`] on the node's socket
//! and of [`WORKER`] on a worker's, which are answered at once:
//!
//! - `Present` counts the asking process present in the node's
//!   memory and the store's ([`super::be_present`]). It is the claim
//!   a later start is charged by (`asker::charged`), and each word
//!   that starts one waits here, so nothing reads the claim before
//!   the read ends but the judgements, as they read every presence.
//! - `Presence` keeps a worker session's own presence
//!   (`worker::Present::be`): it reads the store's presences, the
//!   connections' holdings (`worker::Holdings`, memory this run
//!   alone fills), and its hold's record and wake mark, and writes
//!   that one presence and takes its hold's park mark away. Each
//!   later presence on the connection is taken the same way; every
//!   other word on it waits, in its turn.
//! - `StartedBy` reads the book of starts, read whole as the node is
//!   made ([`super::Shared::of`]), so before its first judgement and
//!   its first client, and the sessions that judgement set
//!   ([`super::Shared::started_by`]).
//! - `Returns` reads those sessions' rows
//!   ([`super::Shared::returns_told`]).
//!
//! None of the four writes a kept message or anything a reader of
//! messages reads: a presence is its session's own row, written
//! whole by its own word. What a presence starts is a judgement of
//! the sessions ([`super::Shared::judge_sessions_apart`]), as the
//! store tells the node's loop of it, and that is no new thing while
//! the store is read: the loop ran through the read before this,
//! and judged at each presence a link's end wrote of another
//! machine's sessions. A judgement tells the links, keeps what is
//! seated, and looks at what the room's parked seats are owed
//! (`worker::rouse`): that look reads the lines that landed since
//! this node watched and leaves its floor where it was until the
//! store's are read, then looks again as that read hands them over.
//! So a seat is woken for a line the store held no sooner than it
//! was, and for none it would not have been, and no session is
//! woken or started off a part. The records made of the
//! messages, the unanswered, the ties and the latest of each group,
//! are made on the node's thread with what it holds and made again
//! as the read ends, as they were while it ran, and no client reads
//! one before then.
//!
//! A word not named here waits, so a new one does until it is named.
//! An ask behind one that waits on the same connection is answered
//! after it, whatever it is. One whose asker hangs up while it waits
//! is let go as the read ends, by the write that then fails. A read
//! that ends badly frees them too, to read the part it held, as each
//! client did that was taken after one before.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use tokio::sync::watch;

/// The words the node's own socket answers before the read ends.
pub(super) const NODE: [&str; 3] = ["Present", "StartedBy", "Returns"];

/// The word a worker's socket answers before the read ends.
pub(super) const WORKER: [&str; 1] = ["Presence"];

/// What stands for a line that names no word.
const NO_WORD: &str = "a line that names no word";

/// The word `line` asks by, as a client wrote it: the name its JSON
/// opens with, alone or as its one key. Nothing of the line is read
/// past that name, so a line that names a secret's value is copied
/// nowhere for this. None where it opens with no name.
fn word(line: &str) -> Option<&str> {
    let line = line.trim_start();
    let named = line.strip_prefix('{').map_or(line, str::trim_start);
    let (name, _) = named.strip_prefix('"')?.split_once('"')?;
    Some(name)
}

/// The read of the messages the store held as the node started, as
/// the asks that wait for it see it. None waits where no node began
/// one, as a node made for a test that takes no client.
#[derive(Debug)]
pub(super) struct AtStart {
    /// Whether that read still runs.
    reading: watch::Sender<bool>,
    /// How many asks have waited for it.
    waited: AtomicUsize,
}

impl Default for AtStart {
    fn default() -> Self {
        Self {
            reading: watch::Sender::new(false),
            waited: AtomicUsize::new(0),
        }
    }
}

/// The read running ([`AtStart::begin`]), which is over as this is
/// let go, however it ended.
#[derive(Debug)]
pub(super) struct Read(Arc<AtStart>);

impl AtStart {
    /// Notes that the read runs, until what this answers is let go.
    pub(super) fn begin(self: &Arc<Self>) -> Read {
        self.reading.send_replace(true);
        Read(Arc::clone(self))
    }

    /// Waits for the read's end where `line` asks by a word that is
    /// none of `before`, and not at all where no read runs. The
    /// first to wait is said in the log, by its word alone.
    ///
    /// What it gives: a session's presence and a link end's two asks
    /// are answered while the store is read, and nothing that reads
    /// the node's messages reads a part of them.
    pub(super) async fn unless(&self, line: &str, before: &[&str]) {
        let mut reading = self.reading.subscribe();
        let word = word(line);
        if !*reading.borrow() || word.is_some_and(|word| before.contains(&word)) {
            return;
        }
        if self.waited.fetch_add(1, Ordering::AcqRel) == 0 {
            said!(
                "{} waits for the messages this node's store held as it started to be read, \
                 as each ask does but a session's presence and a link end's of who started \
                 its sessions and how their returns stand; it says so of the first alone",
                word.unwrap_or(NO_WORD)
            );
        }
        // The sender lives as long as this does, so it can't fail.
        let _ = reading.wait_for(|reading| !*reading).await;
    }
}

impl Drop for Read {
    fn drop(&mut self) {
        self.0.reading.send_replace(false);
        let waited = self.0.waited.load(Ordering::Acquire);
        if waited > 0 {
            said!(
                "the read of the messages this node's store held as it started is over, and \
                 the {waited} asks that waited for it are answered now"
            );
        }
    }
}
