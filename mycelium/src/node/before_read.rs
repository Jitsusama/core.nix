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
//! - `Keeps` says the folders the node was started with, the name
//!   it was told the machine that keeps copies says and whether it
//!   relays, and
//!   `Guarded` the networks it was started to guard: both worked
//!   out as the node is made ([`super::folders_said`],
//!   [`crate::guarded::Guards`]), and neither reads the store. An
//!   end of a link asks both before it says its hello, so held for
//!   the read an end begun while it ran said no hello until it was
//!   over. An end that stood before its node began asks that node
//!   to carry its asks again (`Carry`), which waits for the read.
//!
//! None of the six writes a kept message or anything a reader of
//! messages reads: a presence is its session's own row, written
//! whole by its own word. What a presence starts is a judgement of
//! the sessions ([`super::Shared::judge_sessions_apart`]), as the
//! store tells the node's loop of it, and that is no new thing while
//! the store is read: the loop ran through the read before this,
//! and judged at each presence a link's end wrote of another
//! machine's sessions. A judgement tells the links, keeps what is
//! seated, and looks at what the machine's parked sessions are owed
//! (`worker::rouse`): that look reads the lines that landed since this node
//! watched and leaves its floor where it was until the store's are read,
//! then looks again as that read hands them over. So a session is woken for
//! a line the store held no sooner than it was, and for none it would not
//! have been, and no session is woken or started off a part. The records
//! made of the messages, the unanswered, the ties and the latest of each
//! group, are made on the node's thread with what it holds and made again
//! as the read ends, as they were while it ran, and no client reads
//! one before then.
//!
//! A word not named here waits, so a new one does until it is named.
//! An ask behind one that waits on the same connection is answered
//! after it, whatever it is. A read that ends badly frees them too,
//! to read the part it held, as each client did that was taken after
//! one before.
//!
//! One whose asker hangs up while it waits is let go at once,
//! unanswered, and a worker's session with it, as its connection's
//! end lets it go: told by the socket's own word that the other end
//! is closed whole ([`super::hung_up::closed_whole`]), and by no
//! clock. Asks that waited in the socket's backlog were as many as
//! the backlog held; taken, each holds a task and a descriptor, and
//! an asker that tries again every few seconds through a read of
//! minutes would leave one of each a try. An asker that only ended
//! its own saying still reads its answer, so it waits; so does one
//! that sent more behind its ask, which is read after it; and off
//! Linux no hang-up is told, so each waits there as the read ends.
//!
//! The log says the first to wait by its word where that is a plain
//! one, letters and digits and no more than [`WORD_MOST`] of them,
//! and by no word else: the word is the asker's own writing, and a
//! session in a fence is one of the askers.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use tokio::io::{BufReader, Interest, Lines};
use tokio::net::UnixStream;
use tokio::net::unix::OwnedReadHalf;
use tokio::sync::watch;

use super::hung_up::{closed_whole, to_be_read};

/// The words the node's own socket answers before the read ends.
pub(super) const NODE: [&str; 5] = ["Present", "StartedBy", "Returns", "Keeps", "Guarded"];

/// The word a worker's socket answers before the read ends.
pub(super) const WORKER: [&str; 1] = ["Presence"];

/// What stands for a line that names no word, or none the log says.
const NO_WORD: &str = "a line that names no word";

/// The most letters of a waiting line's word the log says.
const WORD_MOST: usize = 64;

/// The word a line asks by, read as the wire's own reader reads a
/// line and keeping nothing else of it: the name alone where the
/// line is one, and the one key where it is an object of one key.
/// None of an object of more keys, whatever its first is: such a
/// line is no ask of one word, and a reader that takes a word from
/// any key of a line, as the daemon interface takes its hello,
/// would else be let by on the first.
struct Word(Option<String>);

impl<'de> serde::Deserialize<'de> for Word {
    fn deserialize<D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        struct Read;

        impl<'de> serde::de::Visitor<'de> for Read {
            type Value = Word;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a word, or an object of one key")
            }

            fn visit_str<E: serde::de::Error>(self, name: &str) -> Result<Word, E> {
                Ok(Word(Some(name.to_owned())))
            }

            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut said: A,
            ) -> Result<Word, A::Error> {
                use serde::de::IgnoredAny;
                let Some(name) = said.next_key::<String>()? else {
                    return Ok(Word(None));
                };
                said.next_value::<IgnoredAny>()?;
                let mut alone = true;
                while said.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {
                    alone = false;
                }
                Ok(Word(alone.then_some(name)))
            }
        }

        said.deserialize_any(Read)
    }
}

/// The word `line` asks by ([`Word`]): no value in the line is kept
/// or copied for this, so a line that names a secret's value is
/// copied nowhere. None where it is no line of the wire's.
fn word(line: &str) -> Option<String> {
    serde_json::from_str::<Word>(line).ok()?.0
}

/// Whether `word` is one the log says as its asker wrote it: letters
/// and digits alone, as every word of the wire is, and no more than
/// [`WORD_MOST`] of them.
fn plain(word: &str) -> bool {
    let letters = word.bytes().all(|letter| letter.is_ascii_alphanumeric());
    letters && !word.is_empty() && word.len() <= WORD_MOST
}

/// Ends once the asker at the other end of `asker` has hung up
/// whole, and never where it hasn't: the socket tells of what can be
/// read there, which is more of its saying, the end of its saying,
/// or its hang-up, and only the last is one. After either of the
/// first two nothing more is told without reading, which is the
/// connection's own to do, so such an asker waits the read out.
///
/// The socket's word may be one the line's own read left standing,
/// as a line that filled the reader whole leaves it: where nothing
/// is to be read now that word is put down and the next waited
/// for, so a hang-up after it is told too.
async fn hung_up(asker: &OwnedReadHalf) {
    let end: &UnixStream = asker.as_ref();
    while end.ready(Interest::READABLE).await.is_ok() {
        if closed_whole(end) {
            return;
        }
        let more = || {
            if to_be_read(end) {
                Ok(())
            } else {
                Err(std::io::ErrorKind::WouldBlock.into())
            }
        };
        if end.try_io(Interest::READABLE, more).is_ok() {
            break;
        }
    }
    std::future::pending::<()>().await;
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
    /// How many of them were let go as their askers hung up.
    gone: AtomicUsize,
}

impl Default for AtStart {
    fn default() -> Self {
        Self {
            reading: watch::Sender::new(false),
            waited: AtomicUsize::new(0),
            gone: AtomicUsize::new(0),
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

    /// The next line of `lines`, a client's connection, that is to
    /// be answered now: read as it comes, and held until the read's
    /// end where it asks by a word that is none of `before`
    /// ([`Self::unless`]). None where the connection ended, or its
    /// asker hung up while its line waited.
    ///
    /// An ask let go so is not done once the read ends: its asker
    /// was told nothing and asks again, so each try done late would
    /// land beside the one that follows it, the crowd at the read's
    /// end this waiting was cut against.
    ///
    /// It can't be dropped while it waits and asked again: the line
    /// it read is held by it alone and goes with it. So it is asked
    /// to its end, never raced against another wait.
    ///
    /// What it gives: a session's presence and a link end's four asks
    /// are answered while the store is read, nothing that reads the
    /// node's messages reads a part of them, and an asker that gave
    /// up leaves nothing held for it until the read ends.
    pub(super) async fn next(
        &self,
        lines: &mut Lines<BufReader<OwnedReadHalf>>,
        before: &[&str],
    ) -> Option<String> {
        let line = lines.next_line().await.ok()??;
        let asker = lines.get_ref().get_ref();
        (self.unless(&line, before, asker).await).then_some(line)
    }

    /// Waits for the read's end where `line`, which `asker` sent,
    /// asks by a word that is none of `before`, and not at all where
    /// no read runs; and answers whether the ask is still to be
    /// answered: not where its asker hung up while it waited
    /// ([`hung_up`]). The first to wait is said in the log, by its
    /// word alone where that is a plain one, and so is the first
    /// let go.
    async fn unless(&self, line: &str, before: &[&str], asker: &OwnedReadHalf) -> bool {
        let mut reading = self.reading.subscribe();
        if !*reading.borrow() {
            return true;
        }
        let word = word(line);
        if word.as_deref().is_some_and(|word| before.contains(&word)) {
            return true;
        }
        if self.waited.fetch_add(1, Ordering::AcqRel) == 0 {
            said!(
                "{} waits for the messages this node's store held as it started to be read, \
                 as each ask does but a session's presence and a link end's four, of what \
                 its node keeps and guards, who started its sessions and how their returns \
                 stand; it says so of the first alone",
                word.as_deref()
                    .filter(|word| plain(word))
                    .unwrap_or(NO_WORD)
            );
        }
        tokio::select! {
            // The sender lives as long as this does, so it can't fail.
            _ = reading.wait_for(|reading| !*reading) => true,
            () = hung_up(asker) => {
                if self.gone.fetch_add(1, Ordering::AcqRel) == 0 {
                    said!(
                        "an ask that waited for the messages this node's store held as it \
                         started to be read is let go unanswered, since its asker hung up; \
                         it says so of the first alone"
                    );
                }
                false
            }
        }
    }
}

impl Drop for Read {
    fn drop(&mut self) {
        self.0.reading.send_replace(false);
        let gone = self.0.gone.load(Ordering::Acquire);
        let waited = self.0.waited.load(Ordering::Acquire).saturating_sub(gone);
        if gone > 0 {
            said!(
                "the read of the messages this node's store held as it started is over: asks \
                 that waited for it and are answered now, {waited}; let go as their askers \
                 hung up, {gone}"
            );
        } else if waited > 0 {
            said!(
                "the read of the messages this node's store held as it started is over, and \
                 the {waited} asks that waited for it are answered now"
            );
        }
    }
}

/// Says how the read of the messages the store held at start `ended`
/// where it failed, and that each ask from then on reads the part of
/// them the node held by then, as the asks that waited for it do.
pub(super) fn read_ended(ended: &Result<(), tokio::task::JoinError>) {
    if let Err(error) = ended {
        said!(
            "the messages the store holds couldn't all be read, so what asks of them from \
             here on reads the part that was: {error}"
        );
    }
}
