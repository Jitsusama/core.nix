//! The harness mesh's own folders as a store: one JSON file per message in
//! `messages/`, and one per session in `presence/` and in `leases/`.
//!
//! Every file is written whole, through a dot-file renamed into place, as
//! the mesh writes its own, so no reader sees half of one. A session's file
//! stays after it ends, so whether it lives is judged from its process, as
//! the mesh judges it, and its end is told as a change the moment its
//! process exits (see `ends`), or the moment the connection it held to its
//! node to say it was present closes. The presence of a session elsewhere is written with
//! its process taken out, which the mesh takes as there, and with `machine`
//! naming where it runs; it is never written over a session of another
//! machine's, nor over one of this machine's but once it has ended here,
//! as a session carried to that machine does. The leases such a session
//! holds are kept in one holding of its own, marked the same way, which
//! goes with its presence.
//!
//! Where the mesh is shared with another account, as a worker machine's
//! is, that account may put a link anywhere inside it, so every folder and
//! file inside is reached without following one (see `folder`): a link
//! named like a message or a presence is neither read nor written through.
//!
//! Claims are locks on files of mycelium's own, outside the mesh, so they
//! hold across every mycelium process on the machine and go when the
//! process holding one does, however it ends.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError, Weak};
use std::time::{Duration, Instant, SystemTime};

use notify::event::ModifyKind;
use notify::{EventKind, RecursiveMode};
use rustix::fs::FlockOperation;
use serde::Deserialize;
use serde_json::Value;
use tokio::sync::mpsc;

use super::ends::Ends;
use super::folder::{Folder, Kind, Stamp, stamp_at};
use super::reading::{Made, Shared};
use super::{Carried, Change, Changes, Claim, Presence, Reading, Store};
use crate::facts::Machine;
use crate::link::tally::Tally;

mod held;
mod laid;
mod listed;
mod rows;

/// A machine's claim, held as a lock on its file and let go when dropped.
///
/// A lock is the open file's, so a process this one starts meanwhile
/// holds it too from its fork until its exec closes its copy, and under
/// load that can be long after the claim is dropped. Unlocking as it is
/// dropped lets go through every copy at once, so a claim let go is free
/// the moment it is, and no link or put-away takes it for another's.
struct Held(fs::File);

impl Drop for Held {
    fn drop(&mut self) {
        // Closing the file lets go anyway once every copy is closed.
        let _ = rustix::fs::flock(&self.0, FlockOperation::Unlock);
    }
}

/// A claim a store gave out, named among those it and its copies hold
/// ([`Store::claimed_here`]) from once it is taken until just before
/// it is let go, so no machine is named whose claim another may hold.
struct Claimed {
    machine: String,
    among: Arc<Mutex<BTreeSet<String>>>,
    _held: Held,
}

impl Drop for Claimed {
    fn drop(&mut self) {
        (self.among.lock().unwrap_or_else(PoisonError::into_inner)).remove(&self.machine);
    }
}

/// How what another machine says it is ends, beside its claim.
const SAID: &str = ".machine";

/// The longest name a node may be told the machine that keeps copies
/// says ([`copies_name`]), which leaves a file's name room for any
/// ending the claims use.
pub const COPIES_NAME_MOST: usize = 200;

/// The file, beside the claims, that says until when a link apart from
/// this machine's node last stood ([`Store::mark_apart`]). No machine's
/// mark is named so, as each opens with its machine's name.
const APART: &str = ".apart";

/// What the name of the file a newer link asks for a machine's claim
/// in ends with, after the machine's name ([`Store::supersede`]).
const ASKED: &str = ".newer";

/// What the name of the file such an ask is written in ends with
/// where the newer link's far end is proved by no more than its word
/// ([`Store::supersede_unproved`]).
const ASKED_UNPROVED: &str = ".unproved";

/// What the name of the file ends with that a link whose far end's
/// name is proved keeps a shared lock on while it asks for a
/// machine's claim ([`Store::keep_for_proved`]).
const KEPT: &str = ".asking";

/// What the name of a file holding the carries a machine's node told of
/// ends with, after the machine's name.
const TOLD: &str = ".carries";

/// The field naming the machine a session runs on, written only on the
/// presence of a session elsewhere.
pub(crate) const MACHINE: &str = "machine";

/// The field saying since when, in milliseconds since the epoch, no link
/// has reached the machine of a session elsewhere.
const UNREACHABLE: &str = "unreachableSince";

/// The field saying when, in milliseconds since the epoch, this run of the
/// node first saw the machine of a session elsewhere out of reach, which
/// is later than [`UNREACHABLE`] where the link dropped while the node was
/// down.
const UNREACHABLE_SEEN: &str = "unreachableSeen";

/// The field saying how long, in milliseconds, earlier runs of the node saw
/// the machine of a session elsewhere out of reach before they stopped.
const UNREACHABLE_SEEN_FOR: &str = "unreachableSeenFor";

/// How long the ends of a machine's links are kept, in milliseconds: a
/// day, which is as far back as anything asks.
const ENDINGS_KEPT: i64 = 24 * 60 * 60 * 1000;

/// What the name of a file holding the sessions a machine ran, let go
/// here, ends with, after the machine's name.
const GONE: &str = ".gone";

/// What ends the name of the file that keeps what was held back from
/// a machine from before its record's hour, beside the record
/// ([`super::held_back`]). No listing of the claims takes a name so
/// ended, and no machine's name holds a dot.
const HELD_LONG: &str = ".heldlong";

/// The name, beside the claims, of the folder each machine's sessions
/// gone are written to as well ([`gone_told`]): a link, made there by
/// whoever makes the machine, to a folder those who may not open the
/// claims may. No machine's mark is named so, as each opens with its
/// machine's name, and every store opened over the claims finds it,
/// the node's and that of a link that runs apart from it alike.
const GONE_TOLD: &str = ".gone-told";

/// Who may open a file of sessions gone written to that folder: the
/// node's account, and its group to read.
const GONE_TOLD_MODE: rustix::fs::RawMode = 0o640;

/// How long a session another machine ran is kept once let go, in
/// milliseconds: a week, as long as the mesh keeps its messages, so one
/// ended any time its talk is still read can be judged by who ran it.
const GONE_KEPT: i64 = 7 * 24 * 60 * 60 * 1000;

/// How long a verdict on a session's process is kept while no end is told,
/// so a process whose end no watch tells is still judged again this often.
const JUDGED_FOR: Duration = Duration::from_secs(60);

/// How long one presence file that isn't read keeps readings short,
/// where no other is unread beside it: under the minute a sense stands
/// while gatherings stop, so a file the disk fails on for good lowers
/// no cell's senses but its own.
const UNREAD_FOR: Duration = Duration::from_secs(30);

/// How soon a presence file read as none is tried again while its file
/// stands as it was, at the first scan made this long on: a session
/// parked never writes its own again, so no change to it would bring
/// it back.
const TRIED_EACH: Duration = Duration::from_secs(30);

/// How many presence files given up are named in the log each
/// [`NAMED_IN`]: a session writes its own presence and may refuse the
/// node its file and allow it again, so it must not set how fast the
/// node's log grows.
const MOST_NAMED: u32 = 12;

/// The time [`MOST_NAMED`] is counted in.
const NAMED_IN: Duration = Duration::from_secs(60);

/// How often a scan of the presence folder says why it came up short.
const SHORT_SAID_EACH: Duration = Duration::from_secs(60);

/// Numbers each staged write of this process, so no two share a file.
static STAGED: AtomicU64 = AtomicU64::new(0);

#[cfg(test)]
thread_local! {
    /// How long before now a store this thread opens is taken to have
    /// opened, as a test asks.
    static OPENED_AGO: std::cell::Cell<Duration> = const { std::cell::Cell::new(Duration::ZERO) };
}

/// The harness mesh's folders on this machine.
#[derive(Debug, Clone)]
pub struct Folders {
    dir: Arc<PathBuf>,
    claims: Arc<PathBuf>,
    /// The folder of this account's alone that closes each kind of
    /// folder other accounts may write in ([`Folders::closes`]), by
    /// the kind's name, once made: kept for every clone of this store.
    closing: Arc<Mutex<BTreeMap<String, Arc<Folder>>>>,
    /// Whether an answering end of a build that keeps copies has
    /// answered here, so the close is at its strictest
    /// ([`laid::strict`]).
    strict: Arc<laid::strict::Strict>,
    /// Until when another account's file in a closed leases folder,
    /// which no copy is kept of, reads as its session at work:
    /// [`NOT_KNOWN_FOR`] from this store's opening.
    not_known_until: jiff::Timestamp,
    /// The files in `messages/` taken as no message, where other
    /// accounts may write there, and whom the sessions held here answer
    /// to, which says whether one is taken ([`laid`]).
    laid: Arc<Mutex<laid::Laid>>,
    /// This machine's processes said to have ended as their connections
    /// closed, whose sessions are judged ended whatever their process.
    ended: Arc<Mutex<BTreeSet<i32>>>,
    /// Each reader of this store's changes, told of an end said here
    /// and of whatever the store's one watch hears.
    told: Arc<Mutex<Vec<mpsc::UnboundedSender<Change>>>>,
    /// The one watch of this store's folders ([`Watching`]), while a
    /// reader of its changes keeps it.
    watching: Arc<Mutex<Weak<Watching>>>,
    /// Each presence as last read, by its file's name, kept until its file
    /// is another: each session rewrites its own every 30 seconds, and the
    /// node reads them all as any one changes, so reading only those that
    /// changed keeps an idle node from reading 150 files a second. Kept by
    /// name, not path, so walking it compares no path's parts. Each scan
    /// reads the map as it stood and puts a new one in its place, so a
    /// read beside a scan still finds every presence kept.
    kept: Arc<Mutex<Arc<BTreeMap<String, Kept>>>>,
    /// The `at` each far session's machine last said to this store,
    /// with that machine, by its file's name: a word that moved its
    /// stamp alone is kept here, unwritten ([`TICKS_FOR`]), and read
    /// over what the file holds where it is the later. Let go once a
    /// scan reads no such file. A mark of out of reach writes the one
    /// it is made over. A process that ends holding one unwritten
    /// loses it, so the next reads that `at` as written, up to five
    /// minutes early, until its machine says it again, which one out
    /// of reach doesn't until it is back.
    said: Arc<Mutex<BTreeMap<String, (String, Value)>>>,
    /// Whether this store writes each word of a far session whole
    /// ([`Self::writing_each`]).
    each: bool,
    /// The name this store's node is told the machine that keeps
    /// copies says ([`Self::told_copies`]): held, never written.
    copies: Option<Arc<str>>,
    /// The name this store's node is told that machine says where
    /// it dials this one ([`Self::told_copies_dial_in`]): held,
    /// never written.
    copies_in: Option<Arc<str>>,
    /// The presence files the scans couldn't read, and when one last said
    /// why it came up short.
    patience: Arc<Mutex<Patience>>,
    /// The one reading of every presence the links share, made again only
    /// once presence has changed.
    reading: Arc<Shared>,
    /// The one reading of the leases that cross the links share, made
    /// again only once a holding has changed.
    leased: Arc<Leased>,
    /// Whether each session's process lives, as last judged.
    judged: Arc<Judged>,
    /// The machines a link last said it reached as a worker since this
    /// store opened, by its admission or its puts. That is the link's
    /// alone to say, and every link that says it runs in the node, so a
    /// machine read back is a worker only where it is named here, never
    /// by its file, which any session running as this account could
    /// write.
    workers: Arc<Mutex<BTreeSet<String>>>,
    /// When this store's node said each machine left, since it opened and
    /// until it made one of that name again, the earliest kept: the
    /// node's word alone, never a file's, as the workers are.
    left: Arc<Mutex<BTreeMap<String, jiff::Timestamp>>>,
    /// Each presence this store's node holds as its own, by its session,
    /// as the node last wrote it and until it lets it go or is refused a
    /// write of it. Where a session
    /// runs fenced, its harness writes the same file, naming its own
    /// process as its fence numbers it, a few milliseconds before the
    /// node writes over it; read in between, the session was ended, told
    /// so to every link, and back at the next reading. So what the node
    /// holds is read from here while the file names an owner that isn't
    /// running.
    own: Arc<Mutex<BTreeMap<String, Own>>>,
    /// Each worker's messages that waited for their sender's presence
    /// as its link ended, until its next link takes them up.
    waited: super::waited::Kept,
    /// Which far ends have each message a link lately spoke of.
    far: super::far::Noted,
    /// What the keeps of what was held back from each machine share
    /// ([`super::held_back`]).
    held_keeps: super::held_back::Keeps,
    /// The one listing of the messages kept that the links share
    /// while this store's watch stands ([`listed`]).
    listing: Arc<listed::Listing>,
    /// The machines whose claim this store and its copies hold now.
    claimed: Arc<Mutex<BTreeSet<String>>>,
    /// The machine rows last read of the claims folder, which every
    /// clone of this store reads and keeps between asks.
    rows: Arc<rows::Rows>,
    /// What each worker's links left to be watched once they ended,
    /// until the machine's one watch takes it up.
    watched: super::left::Watched,
    /// A gate a test shuts on the next scan of the presence folder, so
    /// it can ask beside a scan still under way.
    #[cfg(test)]
    scan_gate: Arc<Mutex<Option<ScanGate>>>,
    /// How often what costs most in reading presence was done, for the
    /// tests that hold the store to doing it once.
    #[cfg(test)]
    counted: Arc<Counted>,
}

/// What keeps a store's changes coming: the watcher of its folders, the
/// thread holding each session's process, and the count of a watch that
/// stands. One a store and its clones, kept by every reader of the
/// changes, gone with the last and made again for the next. Each reader
/// made its own until 7 December, when a room of 36 links ran 36
/// watchers' handlers, each a stat and a read of the record, for every
/// presence written there, some eight a second, and spent over three
/// cores on it with nobody at work on the room. Nothing locks the
/// `Mutex`: it is there so readers on many threads may share what
/// is only `Send`.
type Watching = Mutex<Box<dyn Send>>;

/// What every clone of a folders store shares of its reading of the
/// leases folder, so the links told of one change read it once between
/// them rather than once each, as they do presence ([`Shared`]). A node
/// of 84 links read and parsed every holding once a link at each lease
/// a session took or let go, a fifth of all it did.
#[derive(Debug, Default)]
struct Leased {
    /// The folder's generation: moved by each change to a holding a
    /// watch sees first, and by each the node writes itself.
    moved: Shared,
    /// How many watches of the folder stand. While none does nothing
    /// moves the generation, so nothing read is kept.
    watching: AtomicUsize,
    /// What the log has said of the leases folder for this store and
    /// its clones, at most [`LAID_NAMED_MOST`]: each file of a closed
    /// one named as no holding, so each is said once.
    laid: Mutex<BTreeSet<String>>,
    /// Whether the leases folder last opened was closed, where this
    /// store or a clone has opened one ([`Folders::leases_turn`]).
    closed: Mutex<Option<bool>>,
    /// What was last read, the generation it was read at, and when. Held
    /// while the folder is read, so whoever asks beside waits and takes
    /// that reading: a link asks away from the node's one thread.
    kept: Mutex<Option<(u64, Instant, Arc<Carried>)>>,
}

/// How long a reading of the leases that cross is kept at most, so what
/// no watch tells of is still read again this often: a holding whose
/// permissions changed, one a watch missed, or a read that failed for a
/// while and found none.
const LEASES_KEPT_FOR: Duration = Duration::from_secs(10);

/// A watch of the leases folder, counted while it stands.
struct LeasesWatched(Arc<Leased>);

impl Leased {
    /// Counts a watch of the folder from now until what this answers is
    /// dropped. Whatever changed before it began went unseen, so the
    /// generation moves as it does.
    fn watch(self: &Arc<Self>) -> LeasesWatched {
        self.watching.fetch_add(1, Ordering::AcqRel);
        self.moved.moved();
        LeasesWatched(Arc::clone(self))
    }
}

impl Drop for LeasesWatched {
    fn drop(&mut self) {
        self.0.watching.fetch_sub(1, Ordering::AcqRel);
        // Changes no other watch sees go unseen from here.
        self.0.moved.moved();
    }
}

/// How often a store did what costs most in reading presence.
#[cfg(test)]
#[derive(Debug, Default)]
struct Counted {
    /// Each listing of the presence folder.
    listed: AtomicU64,
    /// Each presence's facts read from its body.
    parsed: AtomicU64,
    /// Whether the next presence read is refused, as for a while.
    refusing: std::sync::atomic::AtomicBool,
    /// Whether the next presence read is refused by permission, as a
    /// file this account may not open is.
    refusing_shut: std::sync::atomic::AtomicBool,
    /// The presence files each read of which fails, by how their names
    /// start, and how, for as long as that is named here.
    failing: Mutex<Option<(String, io::ErrorKind)>>,
    /// Each read tried of the file `failing` names.
    tried: AtomicU64,
    /// Whether the next listing of the presence folder is refused, as for
    /// a while.
    refusing_listing: std::sync::atomic::AtomicBool,
    /// Whether the next open of the presence folder is refused, as for a
    /// while.
    refusing_folder: std::sync::atomic::AtomicBool,
    /// Each listing of the messages kept.
    messages_listed: AtomicU64,
}

/// What the scans of the presence folder keep of where they fell short.
#[derive(Debug, Default)]
struct Patience {
    /// Whether the folder the last scan read was closed, where one has
    /// read it: what was read of one kind is never kept for the other.
    closed: Option<bool>,
    /// Whether the log was told that a file there is none this node's
    /// account vouches for: said once, whichever file it is.
    laid: bool,
    /// Whether the log was told that a file there stands for no
    /// session ([`stands_for_no_session`]): said once, whichever
    /// file it is.
    stands_for_none: bool,
    /// Each presence file the last scan couldn't read and found still
    /// there, by its name. Kept apart from the presences read, so it
    /// outlasts a folder that couldn't be opened.
    unread: BTreeMap<String, Unread>,
    /// When a scan last said why it came up short.
    said: Option<Instant>,
    /// When the time now counted began, and the files named in it as
    /// given up.
    named: Option<(Instant, u32)>,
}

/// A presence file a scan couldn't read, for as long as none reads it.
#[derive(Debug, Clone, Copy)]
struct Unread {
    /// Its file's stamp as it was last tried.
    stamp: Stamp,
    /// When it first wasn't read, whatever its file has been since: a
    /// session rewrites its own each half minute, so counting from each
    /// change would never reach [`UNREAD_FOR`].
    since: Instant,
    /// When it was last tried.
    tried: Instant,
    /// Whether it is read as none, in readings that are whole: so until
    /// it is read or gone, and tried only a [`TRIED_EACH`] on or as its
    /// file changes.
    given_up: bool,
    /// Whether the log has named it as given up; where it hasn't, for
    /// the many named lately, a later try names it.
    named: bool,
}

/// What a scan made of one presence file it tried.
enum Tried {
    /// Read, or refused for what the file is: kept until its stamp moves.
    Kept(Kept),
    /// Gone since it was stamped.
    Gone,
    /// Not read: what is kept of that, and why the scan is short of it,
    /// where it is.
    Unread(Unread, Option<String>),
}

/// A presence the node holds as its own: what it says of its session, and
/// its body, as the node wrote them.
type Own = (Arc<Facts>, Arc<Value>);

/// Each presence in the folder, with what it says of its session where
/// that reads, and whether every file in it was read or found gone.
struct Records {
    read: Vec<(Arc<Value>, Option<Arc<Facts>>)>,
    whole: bool,
    /// When a file read as none is next tried, so no reading made of
    /// these stands past it.
    again: Option<Instant>,
    /// Whether a file kept as read says no presence: one cut short,
    /// of two names or too large, which is read again only as it
    /// changes.
    bodiless: bool,
}

#[cfg(test)]
impl Counted {
    /// How a read of the presence file `name` fails, where a test has
    /// it fail, counting the try.
    fn fails(&self, name: &str) -> Option<io::ErrorKind> {
        let failing = self.failing.lock().unwrap_or_else(PoisonError::into_inner);
        let (_, kind) = failing
            .as_ref()
            .filter(|(named, _)| name.starts_with(named.as_str()))?;
        self.tried.fetch_add(1, Ordering::Relaxed);
        Some(*kind)
    }
}

#[cfg(test)]
impl Folders {
    /// How often this store, or any clone of it, listed the presence
    /// folder.
    pub(crate) fn presence_listings(&self) -> u64 {
        self.counted.listed.load(Ordering::Relaxed)
    }

    /// How often the presence folder's generation has moved, shared by
    /// every clone of this store.
    pub(crate) fn presence_generation(&self) -> u64 {
        self.reading.generation()
    }

    /// How often this store, or any clone of it, read a presence's facts
    /// from its body.
    pub(crate) fn facts_parsed(&self) -> u64 {
        self.counted.parsed.load(Ordering::Relaxed)
    }

    /// How often this store, or any clone of it, listed the messages
    /// it keeps.
    pub(crate) fn message_listings(&self) -> u64 {
        self.counted.messages_listed.load(Ordering::Relaxed)
    }
}

/// What a shut scan gate holds: where it says the scan began, and where
/// the test opens it.
#[cfg(test)]
type ScanGate = (std::sync::mpsc::Sender<()>, std::sync::mpsc::Receiver<()>);

/// Whether each session's process lives, as last judged, kept until an end
/// may have been told. The node reads every presence at each change and
/// each message, many a second, and judging a process reads the system's
/// word on it; with a hundred sessions that was over a thousand reads a
/// second, most of a busy node's reading.
#[derive(Debug, Default)]
struct Judged {
    /// Moves each time a process's end may be told, before it is.
    ends: Arc<AtomicU64>,
    verdicts: Mutex<HashMap<Owner, Verdict>>,
}

/// A process judged: whether it lived, when, at which count of `ends`, and
/// how often it has been judged.
#[derive(Debug, Clone, Copy)]
struct Verdict {
    lives: bool,
    at: Instant,
    ends: u64,
    times: u32,
}

/// A presence as it was read, what it says of its session, and the stamp
/// of the file it was read from: its facts are read from its body once,
/// not at every reading of the store.
#[derive(Debug, Clone)]
struct Kept {
    stamp: Stamp,
    body: Option<Arc<Value>>,
    facts: Option<Arc<Facts>>,
}

impl Kept {
    /// This, a presence read from a file whose stamp moved, as the
    /// reading `was` kept of that file before, where it says what that
    /// one said, and otherwise with what `facts_of` reads its body to
    /// say of its session. Its stamp stays the file's new one, so the
    /// file is opened for it once. A file laid again as it stood, or
    /// touched for a far word that moved nothing, would otherwise be
    /// another reading at each such write, and whatever reads the store
    /// tells a presence that moved by its reading being another,
    /// walking the two whole to find them the same. One with no body
    /// is no reading to share.
    fn shared_with(
        mut self,
        was: Option<&Self>,
        facts_of: impl Fn(&Value) -> Option<Arc<Facts>>,
    ) -> Self {
        match was.filter(|was| was.body.is_some() && was.body == self.body) {
            Some(was) => {
                self.body.clone_from(&was.body);
                self.facts.clone_from(&was.facts);
            }
            None => self.facts = self.body.as_deref().and_then(facts_of),
        }
        self
    }
}

impl Folders {
    /// Writes `holding` as `file` among `holdings`, the leases folder, or
    /// takes the file away where there is none. Where the folder is
    /// closed, another account's file under the name goes too: it is
    /// no holding, and left there it would read as its session at
    /// work ([`Self::holdings_closed`]). No let-go takes another
    /// account's file ([`Folder::remove`]), so it is written over
    /// first, with a holding of no leases, and is then this account's
    /// to take.
    fn put_holding(
        &self,
        holdings: &Folder,
        file: &str,
        holding: Option<&Value>,
    ) -> io::Result<()> {
        let path = self.leases().join(file);
        let was = stamp_at(&path).ok().flatten();
        // What is read of a closed folder is the copy, which a write
        // changes, and a let-go where one is kept, whatever becomes
        // of the file under its name.
        let copied =
            holdings.closed() && (holding.is_some() || matches!(holdings.kept(file), Ok(Some(_))));
        let put = match holding {
            Some(holding) => write_in(holdings, file, holding),
            None if holdings.closed() && holdings.holds(file) && !holdings.ours(file) => {
                let session = file.strip_suffix(".json").unwrap_or(file);
                let none = serde_json::json!({"session": session, "leases": []});
                write_in(holdings, file, &none).and_then(|()| holdings.remove(file))
            }
            None => holdings.remove(file),
        };
        // Once the write has landed, whether or not it took, and only
        // where it changed the file: no clone serves the leases as they
        // were read before from here, and a watch that sees the write
        // after finds it seen. Letting go of a holding that was never
        // there, as most sessions' are, moves nothing.
        let stamp = stamp_at(&path).ok().flatten();
        if stamp != was {
            self.leased.moved.saw(file, stamp);
        } else if copied {
            self.leased.moved.moved();
        }
        put
    }

    /// Every holding in `holdings`, a leases folder one of this
    /// account's closes. Each name this account keeps a copy of reads
    /// as that copy alone, whatever stands under the name, so one
    /// written over, renamed or taken away reads as written. A file no
    /// copy is kept of is read only where it is this account's own
    /// and says what a holding does ([`holding_marked`]), as one an
    /// end from before the copies wrote. Any other is no holding and
    /// is named once in the log ([`Self::says_no_holding`]): this account's
    /// own is none at once, and another account's, which may be a
    /// session's own from a harness that doesn't say its leases to
    /// the node, reads until [`NOT_KNOWN_FOR`] from this store's
    /// opening as its session at work ([`not_known`]), whatever it
    /// says, and as none from then.
    fn holdings_closed(&self, holdings: &Folder) -> Vec<Value> {
        let until = self.not_known_until;
        let waits = (jiff::Timestamp::now() < until).then_some(until);
        let mut read = Vec::new();
        for name in records_in(holdings) {
            match holdings.read(&name) {
                Ok(Some(bytes)) => read.extend(serde_json::from_slice::<Value>(&bytes).ok()),
                Err(error) if Folder::laid(&error) => {
                    let anothers = !holdings.ours(&name);
                    self.says_no_holding(&name, anothers, waits);
                    if let (true, Some(until)) = (anothers, waits) {
                        read.extend(not_known(&name, until));
                    }
                }
                Ok(None) | Err(_) => {}
            }
        }
        read
    }

    /// Notes whether the leases folder just opened is `closed`. Where
    /// it is found this account's own, after one that was closed or
    /// at this store's first opening of it, each copy kept while it
    /// was closed is let go: the folder is read as it stands, and a
    /// copy left would stand again for a holding let go since, were
    /// the folder shared once more.
    fn leases_turn(&self, closed: bool) {
        let mut was = (self.leased.closed.lock()).unwrap_or_else(PoisonError::into_inner);
        if was.replace(closed) == Some(closed) || closed {
            return;
        }
        drop(was);
        let Ok(own) = Folder::open(&self.claims, &["leases-own"]) else {
            return;
        };
        for (copy, _) in own.names().unwrap_or_default() {
            if let Err(error) = own.remove(&copy) {
                let copy = copy.escape_debug();
                said!("couldn't let go the copy kept of the holding {copy}: {error}");
            }
        }
        self.leased.moved.moved();
    }

    /// Whether `what` of the leases folder is yet to be said in the
    /// log by this store and its clones, and whether it is the last
    /// that will be: the first [`LAID_NAMED_MOST`] are, so an account
    /// that lays files there can't fill the log.
    fn says_first(&self, what: &str) -> Option<bool> {
        let mut named = (self.leased.laid.lock()).unwrap_or_else(PoisonError::into_inner);
        if named.len() >= LAID_NAMED_MOST || !named.insert(what.to_owned()) {
            return None;
        }
        Some(named.len() == LAID_NAMED_MOST)
    }

    /// Says once in the log, for this store and its clones, that the
    /// file `name` in a closed leases folder, which no copy is kept
    /// of, is no holding, and what is read in its place: none where
    /// it is this account's own, and where it is `anothers` its
    /// session at work until `waits`, or none where that time has
    /// passed.
    fn says_no_holding(&self, name: &str, anothers: bool, waits: Option<jiff::Timestamp>) {
        let Some(last) = self.says_first(name) else {
            return;
        };
        let name = name.escape_debug();
        match (anothers, waits) {
            (false, _) => said!(
                "the file {name} in the leases folder is this node's account's, with no \
                 copy kept of it, and doesn't say what a holding does or may be written in \
                 place by another account, so it is read as none"
            ),
            (true, Some(until)) => said!(
                "the file {name} in the leases folder is another account's, so what it \
                 says isn't read: its session reads as at work until {until}, and from \
                 then as holding none, unless it says its leases to this node"
            ),
            (true, None) => said!(
                "the file {name} in the leases folder is another account's, so it is read \
                 as none: a session that never says its leases to this node holds none here"
            ),
        }
        if last {
            said!("{LAID_NAMED_MOST} such files in the leases folder are named, and no more are");
        }
    }

    /// The mesh kept in `dir`, its two folders made if they are missing,
    /// with claims kept as locks in `claims`. It is opened as a node's
    /// own store, which keeps a far session's stamp unwritten: one
    /// opened in any process but the node's is to be turned to writing
    /// each ([`Self::writing_each`]), or its node reads such a stamp up
    /// to five minutes behind.
    pub fn open(dir: &Path, claims: &Path) -> io::Result<Self> {
        fs::create_dir_all(dir.join("messages"))?;
        fs::create_dir_all(dir.join("presence"))?;
        fs::create_dir_all(dir.join("leases"))?;
        fs::create_dir_all(claims)?;
        // Changes name the real path, so the folders are kept by it: a path
        // through a link, as macOS's temporary folders are, would match none.
        Ok(Self {
            dir: Arc::new(dir.canonicalize()?),
            claims: Arc::new(claims.canonicalize()?),
            closing: Arc::default(),
            strict: Arc::default(),
            not_known_until: opened() + NOT_KNOWN_FOR,
            laid: Arc::default(),
            ended: Arc::default(),
            told: Arc::default(),
            watching: Arc::default(),
            kept: Arc::default(),
            said: Arc::default(),
            each: false,
            copies: None,
            copies_in: None,
            patience: Arc::default(),
            reading: Arc::default(),
            leased: Arc::default(),
            judged: Arc::default(),
            workers: Arc::default(),
            left: Arc::default(),
            own: Arc::default(),
            waited: super::waited::Kept::default(),
            far: super::far::Noted::default(),
            held_keeps: super::held_back::Keeps::default(),
            listing: Arc::default(),
            claimed: Arc::default(),
            rows: Arc::default(),
            watched: super::left::Watched::default(),
            #[cfg(test)]
            scan_gate: Arc::default(),
            #[cfg(test)]
            counted: Arc::default(),
        })
    }

    /// Writes an ask for `machine`'s claim in its file that ends with
    /// `asks`, marked now, or a millisecond past the last there where
    /// that is as late.
    fn ask_in(&self, machine: &str, asks: &str) -> io::Result<()> {
        let file = format!("{}{asks}", safe(machine)?);
        // A last mark that can't be read refuses the ask, as one written
        // without it might equal the mark the link holding the claim keeps;
        // a read that fails heals by itself. One read whole but no mark at
        // all never will, and no link can hold what it never parsed, so the
        // ask writes a mark of its own over it.
        let last = match self.asked_in(machine, asks) {
            Err(error) if error.kind() == io::ErrorKind::InvalidData => None,
            read => read?,
        };
        let at = last.map_or_else(now, |last| now().max(last + 1));
        write_whole(&self.claims, &file, &Value::from(at))
    }

    /// The mark of the last ask for `machine`'s claim in its file that
    /// ends with `asks`, none where none was written.
    fn asked_in(&self, machine: &str, asks: &str) -> io::Result<Option<i64>> {
        let file = self.claims.join(format!("{}{asks}", safe(machine)?));
        match read_plain(&file).and_then(|bytes| {
            String::from_utf8(bytes)
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
        }) {
            Ok(mark) => mark.trim().parse().map(Some).map_err(|error| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("{}: {error}", file.display()),
                )
            }),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// `machine`'s file that a link whose far end's name is proved
    /// keeps a shared lock on while it asks, opened as the claim's
    /// own is: made where `make` and none is there, and else `None`
    /// where none is.
    fn asking(&self, machine: &str, make: bool) -> io::Result<Option<fs::File>> {
        use rustix::fs::{Mode, OFlags};
        // To read as well as write: where a file's lock is kept as one
        // on its bytes, a shared one wants the file open to read.
        let flags = OFlags::RDWR | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
        let flags = if make { flags | OFlags::CREATE } else { flags };
        let name = format!("{}{KEPT}", safe(machine)?);
        let file =
            match rustix::fs::open(self.claims.join(&name), flags, Mode::from_raw_mode(0o666)) {
                Ok(file) => fs::File::from(file),
                Err(rustix::io::Errno::NOENT) if !make => return Ok(None),
                Err(error) => return Err(error.into()),
            };
        if !file.metadata()?.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{name} is no plain file"),
            ));
        }
        Ok(Some(file))
    }

    /// `machine`'s claim, taken, or `None` while another holds it.
    fn held(&self, machine: &str) -> io::Result<Option<Held>> {
        use rustix::fs::{Mode, OFlags};
        // Opened without waiting, so a FIFO in its place fails the take
        // rather than holding it for a reader.
        let lock = fs::File::from(rustix::fs::open(
            self.claims.join(format!("{}.lock", safe(machine)?)),
            OFlags::WRONLY | OFlags::CREATE | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC,
            Mode::from_raw_mode(0o666),
        )?);
        if !lock.metadata()?.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{}.lock is no plain file", safe(machine)?),
            ));
        }
        match rustix::fs::flock(&lock, FlockOperation::NonBlockingLockExclusive) {
            Ok(()) => Ok(Some(Held(lock))),
            Err(rustix::io::Errno::WOULDBLOCK) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    /// Keeps `body`, the presence of `session` that `machine` ran, among
    /// those gone, letting go of any kept past [`GONE_KEPT`]. Written
    /// whole: a machine ending a few hundred sessions a week keeps the
    /// file to a few hundred presences. Written so to the folder the
    /// claims name too ([`gone_told`]); one that can't be is said, and
    /// in the way of nothing.
    fn keep_gone(&self, session: &str, machine: &str, body: Value) -> io::Result<()> {
        let file = format!("{}{GONE}", safe(machine)?);
        let at = now();
        let mut gone: BTreeMap<String, Gone> = read(&self.claims.join(&file)).unwrap_or_default();
        gone.retain(|_, one| one.at > at - GONE_KEPT);
        gone.insert(session.to_owned(), Gone { at, presence: body });
        let body = serde_json::to_value(gone).map_err(io::Error::other)?;
        write_whole(&self.claims, &file, &body)?;
        if let Err(error) = gone_told(&self.claims, &file) {
            said!(
                "couldn't write sessions gone to the folder {GONE_TOLD} names beside the \
                 claims as well: {error}"
            );
        }
        Ok(())
    }

    /// When each link with `machine` kept here ended, oldest first; none
    /// for a machine whose name isn't safe as a file's, or never ended.
    fn ended_at(&self, machine: &str) -> Vec<i64> {
        safe(machine)
            .ok()
            .and_then(|name| read(&self.claims.join(format!("{name}.ended"))))
            .unwrap_or_default()
    }

    /// Each presence in the folder, as [`Self::presence_records`] reads it.
    #[cfg(test)]
    fn presence_bodies(&self) -> Vec<Arc<Value>> {
        self.presence_records()
            .read
            .into_iter()
            .map(|(body, _)| body)
            .collect()
    }

    /// Each presence in the folder, with what it says of its session where
    /// that reads, read again only where its file changed since it was last
    /// read, and none kept of one gone; each shared, not copied, with what
    /// reads it, and one read again that says what it said is the reading
    /// it was ([`Kept::shared_with`]).
    fn presence_records(&self) -> Records {
        self.presence_records_at(Instant::now())
    }

    /// [`Self::presence_records`] as of `now`, which times how long a
    /// file has gone unread and when a scan last said it came up short.
    fn presence_records_at(&self, now: Instant) -> Records {
        let mut seen = BTreeMap::new();
        // A folder that can't be opened, such as a link put in its place,
        // holds no presence, though one that can't for a while may.
        // As a test asks, the next open refused for a while.
        #[cfg(test)]
        let folder_refused = self.counted.refusing_folder.swap(false, Ordering::AcqRel);
        #[cfg(not(test))]
        let folder_refused = false;
        let folder = if folder_refused {
            Err(io::Error::from(io::ErrorKind::Interrupted))
        } else {
            self.folder("presence")
        };
        let folder = match folder {
            Ok(folder) => folder,
            Err(error) => {
                *self.kept.lock().unwrap_or_else(PoisonError::into_inner) = Arc::default();
                let why = format_args!("its folder couldn't be opened: {error}");
                return self.short_of(Vec::new(), now, why);
            }
        };
        // What was kept is shared, not taken, and the lock let go before
        // the scan, which looks at every file for as long as a contended
        // disk takes: held across it, every other reader of presence
        // waited, the node's one thread among them, and taken, a reader
        // beside it found none kept and opened every file on that thread.
        // Two scans that race each keep a whole view; the later stands.
        let kept = Arc::clone(&self.kept.lock().unwrap_or_else(PoisonError::into_inner));
        #[cfg(test)]
        self.at_scan();
        // Why this scan is short, where it is: the first cause met.
        let mut short: Option<String> = None;
        // The files the last scan left unread, each carried on while it
        // is still there and unread.
        let waited = self.patience().unread.clone();
        let pending = waited.values().filter(|one| !one.given_up).count();
        let mut unread = BTreeMap::new();
        #[cfg(test)]
        self.counted.listed.fetch_add(1, Ordering::Relaxed);
        // A listing that fails says nothing of what the folder holds, so it
        // is never read as empty: the presences last read stand, and the
        // reading only until the next call, as one that missed a file does.
        // As a test asks, the next listing refused for a while.
        #[cfg(test)]
        let listing_refused = self.counted.refusing_listing.swap(false, Ordering::AcqRel);
        #[cfg(not(test))]
        let listing_refused = false;
        let names = if listing_refused {
            Err(io::Error::from(io::ErrorKind::Interrupted))
        } else {
            folder.names()
        };
        let names = match names {
            Ok(names) => names,
            Err(error) => {
                let why = format_args!("its folder couldn't be listed: {error}");
                return self.short_of(read_of(&kept), now, why);
            }
        };
        // The one place what a presence says of its session is read from
        // it: once as its file changes, and kept beside it.
        let facts_of = |body: &Value| {
            #[cfg(test)]
            self.counted.parsed.fetch_add(1, Ordering::Relaxed);
            Facts::deserialize(body).ok().map(Arc::new)
        };
        // Each file is only looked at, never opened, unless its stamp moved:
        // the node reads presence on every change any session makes, so
        // opening every file each time opened the whole folder several
        // times a second.
        for name in record_names(names) {
            let stamp = match folder.stamp(&name) {
                Ok(Some(stamp)) => stamp,
                // Gone since it was listed, or not a plain file.
                Ok(None) => continue,
                Err(error) => {
                    short.get_or_insert_with(|| {
                        format!("couldn't look at {}: {error}", name.escape_debug())
                    });
                    if let Some(one) = waited.get(&name) {
                        unread.insert(name, *one);
                    }
                    continue;
                }
            };
            if let Some(same) = self.kept_same(&kept, &name, stamp) {
                seen.insert(name, same);
                continue;
            }
            let last = waited.get(&name);
            // Whether another file is unread and not given up, so that
            // what fails this one may be no fault of its own.
            let beside = pending > usize::from(last.is_some_and(|one| !one.given_up));
            match self.presence_tried(&folder, &name, stamp, (last, beside), now) {
                Tried::Kept(read) => {
                    let read = read.shared_with(kept.get(&name), facts_of);
                    seen.insert(name, read);
                }
                Tried::Gone => {}
                Tried::Unread(one, why) => {
                    if let Some(why) = why {
                        short.get_or_insert(why);
                    }
                    unread.insert(name, one);
                }
            }
        }
        let again = unread
            .values()
            .filter(|one| one.given_up)
            .map(|one| one.tried + TRIED_EACH)
            .min();
        let read = read_of(&seen);
        let bodiless = seen.values().any(|one| one.body.is_none());
        self.keeps_seen(seen, &unread);
        self.patience().unread = unread;
        if let Some(why) = &short {
            self.says_short(now, format_args!("{why}"));
        }
        Records {
            read,
            whole: short.is_none(),
            again,
            bodiless,
        }
    }

    /// What a scan at `now` makes of the presence file `name`, whose
    /// `stamp` is new to it or which the last scan `waited` on unread,
    /// with whether that scan left another unread `beside` it.
    ///
    /// A file not read for a cause that may pass leaves the scan short,
    /// since it says nothing of its session. One that stays so would
    /// leave every scan short, so every gathering stopped and each cell's
    /// senses lowered for it: so once it alone has gone unread for
    /// [`UNREAD_FOR`] it is read as none, the scan whole. Files unread
    /// together are not given up, since what fails them, as a want of
    /// descriptors does, is then no one file's fault, and a whole scan
    /// would have every session that wrote meanwhile read as gone. A
    /// file this account may not open is read as none from the first,
    /// whatever is unread beside it, since that fault is its own. One
    /// given up is named ([`Folders::names_unread`]), and tried again as
    /// its file changes or at the first scan a [`TRIED_EACH`] on.
    fn presence_tried(
        &self,
        folder: &Folder,
        name: &str,
        stamp: Stamp,
        (waited, beside): (Option<&Unread>, bool),
        now: Instant,
    ) -> Tried {
        if let Some(one) = waited
            && one.given_up
            && one.stamp == stamp
            && now < one.tried + TRIED_EACH
        {
            return Tried::Unread(*one, None);
        }
        // As a test asks, a read refused: the next for a while or by
        // permission, or each of one file.
        #[cfg(test)]
        let refused = if self.counted.refusing.swap(false, Ordering::AcqRel) {
            Some(io::ErrorKind::Interrupted)
        } else if self.counted.refusing_shut.swap(false, Ordering::AcqRel) {
            Some(io::ErrorKind::PermissionDenied)
        } else {
            self.counted.fails(name)
        };
        #[cfg(not(test))]
        let refused: Option<io::ErrorKind> = None;
        let read = match refused {
            Some(kind) => Err(io::Error::from(kind)),
            None => folder.read(name),
        };
        let error = match read {
            Err(error) if !fails_for_the_file(&error) => Some(error),
            read => match kept_from(stamp, read) {
                // One that stands for no session is kept as read and
                // none until its stamp moves, so it is opened once.
                Some(kept)
                    if (kept.body.as_deref())
                        .is_some_and(|body| stands_for_no_session(folder, name, body)) =>
                {
                    self.says_stands_for_none(name);
                    let body = Some(Arc::new(Value::Null));
                    return Tried::Kept(Kept {
                        stamp,
                        body,
                        facts: None,
                    });
                }
                Some(kept) => return Tried::Kept(self.as_said(name, kept)),
                None => None,
            },
        };
        if matches!(folder.stamp(name), Ok(None)) {
            return Tried::Gone;
        }
        // One the node's account doesn't vouch for, in a closed folder,
        // says nothing of any session, so it is kept as read and none
        // until its stamp moves, never as one left unread: said once
        // whichever it is, since another account may lay as many as
        // it likes.
        if error.as_ref().is_some_and(Folder::laid) {
            self.says_laid(name);
            let body = Some(Arc::new(Value::Null));
            return Tried::Kept(Kept {
                stamp,
                body,
                facts: None,
            });
        }
        let shut = error
            .as_ref()
            .is_some_and(|error| error.kind() == io::ErrorKind::PermissionDenied);
        // One gone as it was read and there again is a new file.
        let why = error.map_or_else(
            || "it was put again as it was read".to_owned(),
            |e| e.to_string(),
        );
        let mut one = waited.copied().unwrap_or(Unread {
            stamp,
            since: now,
            tried: now,
            given_up: false,
            named: false,
        });
        one.stamp = stamp;
        one.tried = now;
        let waits = beside || now.saturating_duration_since(one.since) < UNREAD_FOR;
        if !one.given_up && !shut && waits {
            let name = name.escape_debug();
            return Tried::Unread(one, Some(format!("couldn't read {name}: {why}")));
        }
        one.given_up = true;
        one.named = one.named || self.names_unread(now, name, &why);
        Tried::Unread(one, None)
    }

    /// Names in the log the presence file `name`, given up at `now` for
    /// `why`, unless [`MOST_NAMED`] were named in the [`NAMED_IN`] before:
    /// whether it did, so one held back is named at a later try.
    fn names_unread(&self, now: Instant, name: &str, why: &str) -> bool {
        let mut patience = self.patience();
        let (since, named) = match patience.named {
            Some((since, named)) if now.saturating_duration_since(since) < NAMED_IN => {
                (since, named)
            }
            _ => (now, 0),
        };
        if named >= MOST_NAMED {
            return false;
        }
        patience.named = Some((since, named + 1));
        drop(patience);
        said!(
            "couldn't read the presence {}, so it is read as none, and tried again as its \
             file changes or at a reading half a minute on: {why}",
            name.escape_debug()
        );
        true
    }

    /// This store as one that writes each word of a far session
    /// whole, as every store but a node's own must ([`TICKS_FOR`]): a
    /// dialled link's end and a command run in processes of their
    /// own, whose node reads each presence through another store,
    /// which holds nothing this one would keep unwritten.
    #[must_use]
    pub fn writing_each(mut self) -> Self {
        self.each = true;
        self
    }

    /// This store as one whose node is told `name` is what the
    /// machine that keeps copies of the quests this machine shares
    /// says in its hello, or is told of no such machine
    /// ([`Store::copies_named`]). It is held for this process, in
    /// this store and each clone made of it from here on, and
    /// written nowhere: a node gives its start line's, and a link
    /// that comes in what its node said.
    #[must_use]
    pub fn told_copies(mut self, name: Option<&str>) -> Self {
        self.copies = name.map(Arc::from);
        self
    }

    /// This store as one whose node is told `name` is what the
    /// machine that keeps copies of the quests shared with this
    /// machine says in its hello, where that machine dials this
    /// one, or is told of no such machine
    /// ([`Store::copies_dials_in`]). Held as [`Self::told_copies`]
    /// holds its name, and written nowhere.
    #[must_use]
    pub fn told_copies_dial_in(mut self, name: Option<&str>) -> Self {
        self.copies_in = name.map(Arc::from);
        self
    }

    /// The `at` each far session's machine last said to this store.
    fn said(&self) -> MutexGuard<'_, BTreeMap<String, (String, Value)>> {
        // Each change to the map is whole whether or not its thread
        // went on: an insert, a remove, a clear, or a keeping of names
        // by a look in two maps, which can't stop part-way.
        self.said.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Holds `said`, a machine and the `at` it said, of the presence
    /// `file`, or none where `said` is none.
    fn holds(&self, file: &str, said: Option<(String, Value)>) {
        let mut held = self.said();
        match said {
            Some(said) => held.insert(file.to_owned(), said),
            None => held.remove(file),
        };
    }

    /// Begins a word of the presence `file` whose machine and `at` are
    /// `now`, or none where none is to be held. An `at` later than the
    /// one held is held only once the file has moved ([`Self::says`]),
    /// so no reading made meanwhile takes an `at` that then isn't kept.
    /// Any other, and none, is held from before the file moves, since
    /// a reading only ever puts a held `at` over an earlier one.
    fn saying(&self, file: &str, now: Option<(String, Value)>) -> Saying {
        let before = self.said().get(file).cloned();
        let later = match (&before, &now) {
            (_, None) => false,
            (None, Some(_)) => true,
            (Some((_, was)), Some((_, at))) => matches!(
                (time_of(Some(was)), time_of(Some(at))),
                (Some(was), Some(at)) if at > was
            ),
        };
        if !later {
            self.holds(file, now.clone());
        }
        Saying { before, now, later }
    }

    /// Ends the word `saying` began of the presence `file`, whose file
    /// `moved`, touched or written, or didn't: a later `at` is held
    /// once it has, and what was held before goes back where it
    /// hasn't, since the file then stands as it was.
    fn says(&self, file: &str, saying: Saying, moved: bool) {
        match (saying.later, moved) {
            (true, true) => self.holds(file, saying.now),
            (false, false) => self.holds(file, saying.before),
            _ => {}
        }
    }

    /// The `at` to put over `body`, read from the presence file `name`:
    /// the one its machine last said to this store, where one is held
    /// ([`TICKS_FOR`]) and is later than the file's. One held of a
    /// machine whose word the file no longer is is let go.
    fn said_over(&self, name: &str, body: &Value) -> Option<Value> {
        let mut said = self.said();
        let (machine, at) = said.get(name)?;
        if body.get(MACHINE).and_then(Value::as_str) != Some(machine) {
            said.remove(name);
            return None;
        }
        let later = matches!(
            (time_of(body.get("at")), time_of(Some(at))),
            (Some(written), Some(said)) if said > written
        );
        later.then(|| at.clone())
    }

    /// What the last scan `kept` of the presence file `name`, where its
    /// `stamp` stands, as its machine last said it: a stamp may stand
    /// through a word that moved the `at` alone, where the file's time
    /// is told coarsely.
    fn kept_same(&self, kept: &BTreeMap<String, Kept>, name: &str, stamp: Stamp) -> Option<Kept> {
        let same = kept.get(name).filter(|one| one.stamp == stamp)?;
        Some(self.as_said(name, same.clone()))
    }

    /// Keeps what a scan read as `seen`, and lets go of each `at` held
    /// of a file it neither read nor left `unread`: one that stands no
    /// more, one that couldn't be looked at, or one laid since the
    /// scan listed the folder. Of the last two the file's own `at` is
    /// read until its machine says it again.
    fn keeps_seen(&self, seen: BTreeMap<String, Kept>, unread: &BTreeMap<String, Unread>) {
        (self.said()).retain(|name, _| seen.contains_key(name) || unread.contains_key(name));
        *self.kept.lock().unwrap_or_else(PoisonError::into_inner) = Arc::new(seen);
    }

    /// `kept`, read from the presence file `name`, as its machine last
    /// said it ([`Self::said_over`]).
    fn as_said(&self, name: &str, mut kept: Kept) -> Kept {
        if let Some(body) = kept.body.as_mut()
            && let Some(at) = self.said_over(name, body)
            && let Some(fields) = Arc::make_mut(body).as_object_mut()
        {
            fields.insert("at".to_owned(), at);
        }
        kept
    }

    /// The presence `file` as its machine last said it: what the file
    /// holds, under the `at` said since ([`Self::said_over`]).
    fn said_in(&self, presence: &Folder, file: &str) -> Option<Value> {
        let mut body = asked_for(presence, file)?;
        if let Some(at) = self.said_over(file, &body)
            && let Some(fields) = body.as_object_mut()
        {
            fields.insert("at".to_owned(), at);
        }
        Some(body)
    }

    /// What the scans keep of where they fell short.
    fn patience(&self) -> MutexGuard<'_, Patience> {
        self.patience.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Notes whether the presence folder just opened is `closed`.
    /// Where the last one opened was the other kind, what
    /// was read or given up unread then isn't kept: a file read as it
    /// stood, while no other account could write there, is none the
    /// node vouches for once one can. A folder found closed is said,
    /// since a session that writes its own file there reads as none
    /// from then on.
    fn turns(&self, closed: bool) {
        let mut patience = self.patience();
        if patience.closed.replace(closed) == Some(closed) {
            return;
        }
        patience.unread.clear();
        drop(patience);
        *self.kept.lock().unwrap_or_else(PoisonError::into_inner) = Arc::default();
        self.said().clear();
        if closed {
            let alone = self.alone();
            said!(
                "other accounts may write in the presence folder, so a presence there is \
                 read only from this node's own copy of it, or from a file of its \
                 account's{alone} that says what a presence does: on a machine \
                 of one account, take the group's leave to write from it and from the \
                 mesh's own folder"
            );
        } else if let Ok(own) = Folder::open(&self.claims, &["presence-own"]) {
            // Its own again, the folder is read as it stands, so a copy
            // kept while it was closed says nothing more: left, it
            // stood again for a session let go since, were the folder
            // shared once more.
            for (copy, _) in own.names().unwrap_or_default() {
                if let Err(error) = own.remove(&copy) {
                    let copy = copy.escape_debug();
                    said!("couldn't let go the copy kept of the presence {copy}: {error}");
                }
            }
        }
    }

    /// Says once, of the presence file `name`, that a file in the
    /// closed presence folder is none this node's account vouches
    /// for and is read as none; every later one is told so already.
    fn says_laid(&self, name: &str) {
        if !std::mem::replace(&mut self.patience().laid, true) {
            // Its name is another account's to choose, and a link's far
            // end reads this line for what the machine says of it, so
            // only a name the mesh gives a session is said.
            let session = name.strip_suffix(".json").and_then(|of| safe(of).ok());
            let named = session.map_or("under a name no session bears", |_| name);
            let alone = self.alone();
            said!(
                "the presence {named} is no copy of this node's own nor a file of \
                 its account's{alone} that says what a presence does, so it is \
                 read as none, as each such file in the presence folder is from here on"
            );
        }
    }

    /// Says once, of the presence file `name`, that a file in the
    /// presence folder stands for no session
    /// ([`stands_for_no_session`]) and holds no place; every later
    /// one is told so already.
    fn says_stands_for_none(&self, name: &str) {
        if !std::mem::replace(&mut self.patience().stands_for_none, true) {
            // Its name is its writer's to choose, as a laid file's is.
            let session = name.strip_suffix(".json").and_then(|of| safe(of).ok());
            let named = session.map_or("under a name no session bears", |_| name);
            said!(
                "the presence {named} says a machine carries a session its name is not \
                 of, so it stands for no session here and holds no place, as each such \
                 file in the presence folder does from here on"
            );
        }
    }

    /// What a scan at `now` answers where it read no more than `read`
    /// before the folder failed it, saying `why`.
    fn short_of(
        &self,
        read: Vec<(Arc<Value>, Option<Arc<Facts>>)>,
        now: Instant,
        why: std::fmt::Arguments<'_>,
    ) -> Records {
        self.says_short(now, why);
        Records {
            read,
            whole: false,
            again: None,
            bodiless: false,
        }
    }

    /// Says `why` a scan at `now` came up short, at most once each
    /// [`SHORT_SAID_EACH`]: a gathering that stops for it says only that
    /// it did, and a folder that fails at every scan would otherwise
    /// fill the log.
    fn says_short(&self, now: Instant, why: std::fmt::Arguments<'_>) {
        let mut patience = self.patience();
        if patience
            .said
            .is_some_and(|said| now.saturating_duration_since(said) < SHORT_SAID_EACH)
        {
            return;
        }
        patience.said = Some(now);
        drop(patience);
        said!("a reading of the presences came up short: {why}");
    }

    /// Tells a test that shut the scan gate that a scan began, then waits
    /// until it opens. The gate holds only the first scan after it shut,
    /// so a scan beside it runs through.
    #[cfg(test)]
    fn at_scan(&self) {
        let gate = self
            .scan_gate
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some((begun, open)) = gate {
            let _ = begun.send(());
            let _ = open.recv();
        }
    }

    /// Every presence as it stands now, read from the folder, its owners
    /// judged, and when the first verdict it holds is due again.
    fn read_presences(&self) -> Made {
        let boot = boot_id();
        let ended = self.ended_processes().clone();
        let Records {
            read,
            whole,
            again,
            bodiless,
        } = self.presence_records();
        // A file still there that says no presence, as one cut short,
        // is left out as one given up unread is. One whose body reads
        // and says no session's facts isn't: another end may write
        // such a body, and a machine's presence is no lever of its
        // own on which names this node holds as ones it may know.
        // Nor may it write one that reads as none: a body anywhere
        // near what is read back isn't written ([`write_presence`]).
        let left_out = again.is_some() || bodiless;
        let read: Vec<(Arc<Facts>, Arc<Value>)> = read
            .into_iter()
            .filter_map(|(body, facts)| Some((facts?, body)))
            .collect();
        // A process said ended is never judged again, so a verdict kept on
        // it would only age, and hold every reading to its age.
        let owners = read
            .iter()
            .filter(|(facts, _)| facts.machine.is_none())
            .filter_map(|(facts, _)| facts.owner.as_ref())
            .filter(|owner| !ended.contains(&owner.pid))
            .collect();
        self.forget_judged(&owners);
        let own = self.own_presences().clone();
        let presences = read
            .iter()
            .map(|(facts, body)| {
                let elsewhere = facts.machine.clone();
                let lives = elsewhere.is_some() || self.own_lives(facts, &ended, boot.as_deref());
                // A file over a presence the node holds, of an owner that
                // isn't running and is parked nowhere: the node's stands.
                let held = own.get(&facts.session).filter(|(mine, _)| {
                    !lives && self.gives_way(mine, facts, body, boot.as_deref())
                });
                let (facts, body, lives) = match held {
                    Some((mine, said)) => {
                        (mine, said, self.own_lives(mine, &ended, boot.as_deref()))
                    }
                    None => (facts, body, lives),
                };
                Presence {
                    session: facts.session.clone(),
                    unreachable_since: elsewhere.as_ref().and(facts.unreachable_since),
                    elsewhere,
                    lives,
                    body: Arc::clone(body),
                }
            })
            .collect();
        Made {
            // One that missed a file, the listing or the folder says so:
            // a gathering of senses heeds that and stops, rather than
            // take a session it leaves out as gone. A link heeds it
            // too, and what was left out of a whole one, where it asks
            // whether a session names a machine.
            reading: Reading {
                left_out,
                ..if whole {
                    Reading::new(presences)
                } else {
                    Reading::short(presences)
                }
            },
            // A presence refused for a while is read again by the next to
            // ask: a session parked never writes its own again, so no
            // change would bring it back.
            until: if whole {
                let judged = self.judged_until();
                again.map_or(judged, |again| again.min(judged))
            } else {
                Instant::now()
            },
        }
    }

    /// When `reading`'s verdicts are due again, where an end told since it
    /// was made has ended none of the sessions it holds as living here:
    /// each is judged again, once for every clone, as the verdicts are
    /// shared. Those it holds as ended stay so, since an ended process
    /// never lives again, and a process said present again moves the
    /// generation.
    fn still_judged(&self, reading: &Reading) -> Option<Instant> {
        let boot = boot_id();
        let unmoved = reading
            .presences
            .iter()
            .filter(|presence| presence.elsewhere.is_none() && presence.lives)
            .all(|presence| {
                // The owner of one judged living was read from its body.
                presence
                    .body
                    .get("owner")
                    .and_then(|owner| Owner::deserialize(owner).ok())
                    .is_some_and(|owner| self.lives(&owner, boot.as_deref()))
            });
        unmoved.then(|| self.judged_until())
    }

    /// When the earliest verdict kept on a process is due to be judged
    /// again, or [`JUDGED_FOR`] from now where none is kept.
    fn judged_until(&self) -> Instant {
        let verdicts = self
            .judged
            .verdicts
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        verdicts
            .values()
            .map(|verdict| verdict.at)
            .min()
            .unwrap_or_else(Instant::now)
            + JUDGED_FOR
    }

    /// Says the node itself wrote the presence `file`, once the write has
    /// landed, whether or not it took: no clone reads presence as it stood
    /// before from here, and a watch that sees the write after finds it
    /// seen.
    fn wrote(&self, file: &str) {
        let stamp = stamp_at(&self.presence().join(file)).ok().flatten();
        self.reading.saw(file, stamp);
        self.reading.moved();
    }

    /// Whether `owner`'s process lives, judged again only once an end may
    /// have been told since it last was, or [`JUDGED_FOR`] has passed.
    /// Each owner not among `present` is forgotten.
    fn lives(&self, owner: &Owner, boot: Option<&str>) -> bool {
        let ends = self.judged.ends.load(Ordering::Acquire);
        let mut verdicts = self
            .judged
            .verdicts
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let was = verdicts.get(owner).copied();
        if let Some(was) = was
            && was.ends == ends
            && was.at.elapsed() < JUDGED_FOR
        {
            return was.lives;
        }
        let lives = owner.lives(boot);
        verdicts.insert(
            owner.clone(),
            Verdict {
                lives,
                at: Instant::now(),
                ends,
                times: was.map_or(0, |was| was.times) + 1,
            },
        );
        lives
    }

    /// Whether the session of this machine's that `facts` are of still
    /// lives: its process neither said to have `ended` nor judged gone.
    fn own_lives(&self, facts: &Facts, ended: &BTreeSet<i32>, boot: Option<&str>) -> bool {
        facts
            .owner
            .as_ref()
            .is_some_and(|owner| !ended.contains(&owner.pid) && self.lives(owner, boot))
    }

    /// Whether the session `held` is of, as its presence `body` says it,
    /// stands for one: another machine's, or this machine's living, parked
    /// in this `boot` to start again, or woken by its pi host ([`woken`]).
    fn stands(&self, held: &Facts, body: &Value, boot: Option<&str>) -> bool {
        let parked_now = held.state.as_deref() == Some("parked")
            && match (
                boot,
                held.owner
                    .as_ref()
                    .and_then(|owner| owner.boot_id.as_deref()),
            ) {
                (Some(boot), Some(began)) => boot == began,
                _ => true,
            };
        held.machine.is_some()
            || parked_now
            || woken(body, boot, boot_began())
            || self.own_lives(held, &self.ended_processes().clone(), boot)
    }

    /// Whether the parked presence `held` and `was` were read from
    /// gives way to `said`, the node's own presence of its session:
    /// it is this machine's, says its session parked, names a wake,
    /// and the process that wrote it lives no more; and `said` names
    /// the same wake. A wake is the node's word alone, the hold the
    /// process that connected runs below (the worker's socket takes
    /// none from what a session says), so `said` is of a program
    /// below the hold the park names: which of them, the hold's own
    /// or one that started, the store can't tell, and whoever asks it
    /// judges. A park whose writer lives is that writer's to wake,
    /// and one naming no owner is a pi host's.
    ///
    /// Whether the writer lives is asked of the machine each time
    /// ([`Owner::ended`]), never of a verdict kept, which would refuse
    /// a program woken a moment after its writer ended; nor of its
    /// connection having closed, which says nothing of whether it
    /// runs. A writer that has exited and isn't reaped yet is still
    /// ending: what it said last may be on its way still, and a hold
    /// starts no program anew before it has reaped the last. Where a
    /// process's start can't be read, as on a Mac or of a park naming
    /// none, another process that took the writer's number reads as
    /// the writer, and the park stands until that one ends. A writer
    /// this account may not signal is taken as running, unless its
    /// start says the number is another's, and a park naming no
    /// process has none to ask of, so it stands. One a fence numbers
    /// is no process this node sees, so it reads as gone while it
    /// runs: a fence passes its session no wake to name, so its park
    /// names none and stands. The wakes are compared as written, so a
    /// node started with its held folder spelled another way matches
    /// no park an earlier run wrote.
    ///
    /// What it answers is why the file stands, or nothing where it
    /// gives way: empty of one that is no park of this machine's or
    /// is a pi host's, whatever wake either names, of which the
    /// refusal says whose it is and no more; and otherwise the first
    /// clause that held, asked in this order: the wake it names, the
    /// wake said, its writer. The refusal says that clause, since the
    /// process it names may be long gone.
    /// Each clause is words of its own and names no path, since the
    /// refusal goes back to whoever said the presence.
    fn stands_against_wake(
        (held, was): (&Facts, &Value),
        said: &serde_json::Map<String, Value>,
        boot: Option<&str>,
    ) -> Option<&'static str> {
        fn named(wake: Option<&Value>) -> Option<&str> {
            let wake = wake.and_then(Value::as_str);
            wake.filter(|wake| !wake.is_empty())
        }
        if held.machine.is_some() || held.state.as_deref() != Some("parked") {
            return Some("");
        }
        let Some(owner) = &held.owner else {
            return Some("");
        };
        let Some(wake) = named(was.get("wake")) else {
            return Some(super::PARK_NAMES_NO_WAKE);
        };
        match named(said.get("wake")) {
            None => return Some(super::PARK_NAMES_A_WAKE_SAID_BELOW_NONE),
            Some(said) if said != wake => return Some(super::PARK_NAMES_ANOTHER_WAKE),
            Some(_) => {}
        }
        if owner.pid <= 0 {
            return Some(super::PARK_NAMES_NO_PROCESS);
        }
        (!owner.ended(boot)).then_some(super::PARKS_WRITER_NOT_ENDED)
    }

    /// Whether the file `facts` and `body` were read from gives way to
    /// `mine`, the presence the node holds of its session: another wrote
    /// it, and it stands for no session.
    fn gives_way(&self, mine: &Facts, facts: &Facts, body: &Value, boot: Option<&str>) -> bool {
        mine.owner != facts.owner && !self.stands(facts, body, boot)
    }

    /// Forgets each verdict on a process no presence names any more.
    fn forget_judged(&self, present: &BTreeSet<&Owner>) {
        self.judged
            .verdicts
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|owner, _| present.contains(owner));
    }

    fn own_presences(&self) -> MutexGuard<'_, BTreeMap<String, Own>> {
        // Each change to the map is one insert or remove, whole either way.
        self.own.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn ended_processes(&self) -> MutexGuard<'_, BTreeSet<i32>> {
        // Each change to the set is one insert or remove, whole either way.
        self.ended.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Marks `machine` a worker or not, telling nobody, and says whether
    /// the mark moved.
    fn mark(&self, machine: &str, worker: bool) -> bool {
        let mut workers = self.workers.lock().unwrap_or_else(PoisonError::into_inner);
        if worker {
            workers.insert(machine.to_owned())
        } else {
            workers.remove(machine)
        }
    }

    /// Tells every reader `machine` should be read again.
    fn tell_machine(&self, machine: &str) {
        let change = Change::Machine(machine.to_owned());
        self.told
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|told| told.send(change.clone()).is_ok());
    }

    /// Tells every reader the sessions should be judged again.
    fn tell_presence(&self) {
        self.told
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|told| told.send(Change::Presence).is_ok());
    }

    /// The mesh's folder `name`, opened never through a link inside the
    /// mesh. One of a kind that is closed ([`Self::closes`]) is judged
    /// at each opening, since an account that may write in the mesh's
    /// root can put another in its place at any time: it is read as
    /// it stands only where it and the mesh's root are both this
    /// account's alone to write in, or a folder made this account's
    /// own while put aside, and put back with what it held, would be
    /// read so.
    fn folder(&self, name: &str) -> io::Result<Folder> {
        self.asks_again();
        let root = Folder::open(&self.dir, &[])?;
        let folder = root.folder(name)?;
        self.opened_as(&root, folder, name)
    }

    /// `folder`, opened as `name` in the mesh's `root`, judged as
    /// [`Self::folder`] says, for a caller that must tell a fault of
    /// opening it from every other.
    fn opened_as(&self, root: &Folder, mut folder: Folder, name: &str) -> io::Result<Folder> {
        if !(folder.own() && root.own()) {
            folder = self.closes(folder, name)?;
        }
        match name {
            "presence" => self.turns(folder.closed()),
            "leases" => self.leases_turn(folder.closed()),
            _ => {}
        }
        if name == "messages" {
            self.turned(folder.closed());
        }
        Ok(folder)
    }

    /// `shared`, a folder of the mesh's other accounts may write in,
    /// closed where its `kind` is one that is: by a folder of this
    /// account's alone among the claims, `<kind>-own`, made the first
    /// time it is asked for and kept, which holds a copy of each file
    /// this account writes there ([`Folder::closed_by`]). A presence
    /// is then read only from its copy, or with no copy from a file
    /// of this account's that says what a presence does
    /// ([`presence_marked`]), a holding of leases likewise
    /// ([`holding_marked`]), and a message from its copy, or with
    /// none as [`laid`] says. Any other kind is read as it stands.
    /// Each is closed at its strictest only where an answering end
    /// of a build that keeps copies has answered here
    /// ([`laid::strict`]), which is looked for at each opening until
    /// it has: what this account wrote there is then taken as it
    /// stood, once ([`Self::first_closed`]). Until then the log says
    /// hourly that it hasn't. What other accounts laid in `messages/`
    /// is taken as it stood at the first opening there is, either
    /// way ([`Self::others_first`]).
    fn closes(&self, shared: Folder, kind: &str) -> io::Result<Folder> {
        let (marked, what): (fn(&str, &[u8]) -> bool, _) = match kind {
            "presence" => (presence_marked, "presence"),
            "leases" => (holding_marked, "holding"),
            "messages" => (laid::marked, "message"),
            _ => return Ok(shared),
        };
        let mut closing = self.closing.lock().unwrap_or_else(PoisonError::into_inner);
        let known = closing.get(kind).map(Arc::clone);
        let own = if let Some(own) = known {
            own
        } else {
            // Told by its own name, never as the shared folder's fault.
            let path = self.claims.join(format!("{kind}-own"));
            let own = Folder::own_at(&path).map_err(|error| {
                let (kind, path) = (error.kind(), path.display());
                let why = format!(
                    "this node's own copy folder {path} can't be had, so no {what} is \
                     read or written: {error}"
                );
                io::Error::new(kind, why)
            })?;
            let own = Arc::new(own);
            closing.insert(kind.to_owned(), Arc::clone(&own));
            own
        };
        let strict = self.strict();
        let closed = shared.closed_by(own, marked).strictest(strict);
        // Each before any file there is judged by who may write it.
        // What other accounts laid goes first, so the marker of the
        // account's own with none of theirs says theirs were judged
        // since; where theirs can't be marked the account's own waits
        // with it, for an opening that can mark both.
        let others = "messages, another account's";
        if kind == "messages" && self.opens_first(others) && !self.others_first(&closed) {
            self.opens_first(kind);
        }
        if !strict {
            self.says_off();
        } else if self.opens_first(kind) {
            self.first_closed(&closed, kind, what);
        }
        drop(closing);
        Ok(closed)
    }

    fn messages(&self) -> PathBuf {
        self.dir.join("messages")
    }

    fn presence(&self) -> PathBuf {
        self.dir.join("presence")
    }

    fn leases(&self) -> PathBuf {
        self.dir.join("leases")
    }

    /// Lets go of the leases held for `session` as `machine`'s, where
    /// any are: another's are left as they stand.
    fn forget_leases(&self, session: &str, machine: &str) -> io::Result<()> {
        match self.put_leases(session, machine, &[]) {
            Err(error) if error.kind() != io::ErrorKind::PermissionDenied => Err(error),
            _ => Ok(()),
        }
    }

    /// The presence folder and the name of the presence of `session` in
    /// it, if `machine` carries it here.
    fn carried(&self, session: &str, machine: &str) -> io::Result<Option<(Folder, String)>> {
        let file = format!("{}.json", safe(session)?);
        let presence = self.folder("presence")?;
        let carried = read_facts(&presence, &file)
            .is_some_and(|(facts, _)| facts.machine.as_deref() == Some(machine));
        Ok(carried.then_some((presence, file)))
    }
}

/// Whether the file `name`, holding `bytes`, which no copy is kept of,
/// says what a presence does: its `session` is the one its name is of,
/// so it stands for no other under a name it was given since, and it
/// says no list of `leases`, as a holding does and no presence written
/// here does. A presence may say `leases` as an object, as a harness
/// that keeps a lease for each background run says
/// `{"background": true}`, and is one all the same. One that reads as
/// nothing at all, as a file cut short does, says no other kind
/// either, so it is taken as a presence that doesn't read: left out
/// of the reading, as where no folder is closed.
fn presence_marked(name: &str, bytes: &[u8]) -> bool {
    let Ok(said) = serde_json::from_slice::<Value>(bytes) else {
        return true;
    };
    let session = said.get("session").and_then(Value::as_str);
    let named = session
        .and_then(|session| safe(session).ok())
        .is_some_and(|session| name.strip_suffix(".json") == Some(session));
    named && !said.get("leases").is_some_and(Value::is_array)
}

/// Whether the file `name`, holding `bytes`, which no copy is kept of,
/// says what a holding of leases does: its `session` is the one its
/// name is of, so it stands for no other under a name it was given
/// since; its `leases` are a list, which no presence says; and it says
/// nothing more but the `machine` it was carried from, so it is no
/// hand's and nothing else moved here.
fn holding_marked(name: &str, bytes: &[u8]) -> bool {
    let Ok(Value::Object(said)) = serde_json::from_slice::<Value>(bytes) else {
        return false;
    };
    let session = said.get("session").and_then(Value::as_str);
    let named = session
        .and_then(|session| safe(session).ok())
        .is_some_and(|session| name.strip_suffix(".json") == Some(session));
    let only = (said.keys()).all(|word| matches!(word.as_str(), "session" | "leases" | MACHINE));
    named && only && said.get("leases").is_some_and(Value::is_array)
}

/// How long from a store's opening another account's file in a closed
/// leases folder, which no copy is kept of, reads as its session at
/// work: ten minutes, as long as a harness lets a run's lease stand
/// unrenewed, and far past the five seconds, or sixty where refused,
/// at which one that says its leases to the node opens its connection
/// again and says every lease it holds.
const NOT_KNOWN_FOR: jiff::SignedDuration = jiff::SignedDuration::from_mins(10);

/// The subject of the lease such a file is read as: a background
/// command's, which every reader of the holdings takes as its session
/// waiting on work of its own.
const NOT_KNOWN: &str = "background command not known";

/// How many things the log says of a leases folder, a file of a
/// closed one that is no holding each, for each store opened.
const LAID_NAMED_MOST: usize = 64;

/// When a store opened now is taken to have opened: now, or as long
/// before it as a test asks.
fn opened() -> jiff::Timestamp {
    let now = jiff::Timestamp::now();
    #[cfg(test)]
    let now = now - OPENED_AGO.get();
    now
}

/// What another account's file `name` of a closed leases folder, which
/// no copy is kept of, is read as until `until`: the session its name
/// says holding one heavy lease for a background command, so no reader
/// takes it as idle on the word of a file that says nothing. None
/// where its name is no session's.
fn not_known(name: &str, until: jiff::Timestamp) -> Option<Value> {
    let session = safe(name.strip_suffix(".json")?).ok()?;
    let lease = serde_json::json!({"kind": "heavy", "subject": NOT_KNOWN, "until": until});
    Some(serde_json::json!({"session": session, "leases": [lease]}))
}

/// Watches the process of each living session of this machine's whose
/// presence is named among `names` in the mesh `store` keeps, or of every
/// one there where none are named, so its end is told.
fn watch_ends(ends: &Ends, store: &Folders, names: Option<Vec<String>>) {
    let Ok(presence) = store.folder("presence") else {
        return;
    };
    let names = names.unwrap_or_else(|| records_in(&presence).collect());
    let boot = boot_id();
    let owners = names
        .iter()
        .filter_map(|name| read_in::<Facts>(&presence, name))
        .filter(|facts| facts.machine.is_none())
        .filter_map(|facts| facts.owner);
    for owner in owners {
        if owner.lives(boot.as_deref()) {
            ends.watch(owner.pid, || owner.lives(boot.as_deref()));
        }
    }
}

impl Folders {
    /// The messages sent since `since` that could be listed, and
    /// the first fault that kept a folder of them from being, said
    /// with which folder: none where each was listed. A day's folder
    /// that isn't there holds none, which is no fault, as the tidy
    /// may take one between its listing and its opening; the
    /// messages folder itself is made as the store opens, so one
    /// that isn't there was taken away and is a fault. Always read
    /// from the disk, whatever listing is kept ([`listed`]).
    fn listed_since(&self, since: i64) -> (Vec<String>, Option<io::Error>) {
        match self.read_since(since) {
            Ok((messages, read, fault)) => (self.taken_of(&messages, read.since(since)), fault),
            Err(fault) => (Vec::new(), Some(fault)),
        }
    }

    /// The records in `messages/`, read from the disk now: those at
    /// its top and those of each day's folder from `since`'s day on,
    /// with the folder itself and the first fault that kept a day's
    /// folder from being listed. It is an error where the folder
    /// itself can't be opened.
    fn read_since(&self, since: i64) -> io::Result<(Folder, listed::Read, Option<io::Error>)> {
        #[cfg(test)]
        (self.counted.messages_listed).fetch_add(1, Ordering::Relaxed);
        let mut fault = None;
        // A day folder holds only messages sent that day, so one before
        // `since`'s day holds none that new.
        let earliest = day_of(since).unwrap_or_default();
        let messages = (self.folder("messages")).map_err(|error| fault_of("messages", &error))?;
        let names = listed_or(messages.names(), "messages", &mut fault);
        // A closed folder reads a message at the top or in its own
        // day's folder alone, so a file laid in another day's is none.
        let closed = messages.closed();
        let in_its_day = |name: &str, day: &str| {
            let sent = name.strip_suffix(".json").and_then(sent_at);
            !closed || sent.and_then(day_of).as_deref() == Some(day)
        };
        let records = |names: Vec<(String, Kind)>| -> BTreeSet<String> {
            (names.into_iter())
                .filter(|(name, kind)| *kind == Kind::File && is_record_name(name))
                .filter_map(|(name, _)| Some(name.strip_suffix(".json")?.to_owned()))
                .collect()
        };
        let days = names
            .iter()
            .filter(|(name, kind)| *kind == Kind::Folder && is_day(name) && *name >= earliest);
        let mut read = listed::Read::default();
        for (day, _) in days {
            let listed = messages.folder(day).and_then(|folder| folder.names());
            let mut names = listed_or(listed, &format!("messages/{day}"), &mut fault);
            names.retain(|(name, _)| in_its_day(name, day));
            read.days.insert(day.clone(), records(names));
        }
        read.top = records(names);
        Ok((messages, read, fault))
    }

    /// Those of `ids`, listed in `messages`, that are taken as
    /// messages, in the order of their ids. Where the folder is
    /// closed its listing holds each copy kept, whatever became of
    /// its file, and a file refused is left out, as is one an end
    /// from before wrote since the stricter close that isn't taken
    /// as it is judged here: judged at each ask, of a listing kept
    /// as of one read from the disk.
    fn taken_of(&self, messages: &Folder, ids: Vec<String>) -> Vec<String> {
        if !messages.closed() {
            return ids;
        }
        let ids = ids.into_iter().collect();
        let taken = self.unloose(messages, self.unrefused(messages, ids));
        taken.into_iter().collect()
    }

    /// Whether this store's watch stands, so that it is told of each
    /// message written at the top of `messages/`.
    fn is_watched(&self) -> bool {
        let kept = self.watching.lock().unwrap_or_else(PoisonError::into_inner);
        kept.strong_count() > 0
    }

    /// The messages sent since `since`, by the listing kept where it
    /// answers that ([`listed`]) and by the disk where it doesn't,
    /// which is then kept where each folder was listed. With no
    /// watch standing nothing is kept and the disk is read, as it is
    /// by every other reader of a listing.
    fn listed_of_late(&self, since: i64) -> Vec<String> {
        if !self.is_watched() {
            return self.listed_since(since).0;
        }
        let now = tokio::time::Instant::now();
        if let Some(ids) = self.listing.held(since, now)
            && let Ok(messages) = self.folder("messages")
        {
            return self.taken_of(&messages, ids);
        }
        let begun = self.listing.begin();
        let Ok((messages, read, fault)) = self.read_since(since) else {
            self.listing.end(&begun, None);
            return Vec::new();
        };
        let ids = read.since(since);
        let whole = fault.is_none().then_some((since, read, now));
        self.listing.end(&begun, whole);
        self.taken_of(&messages, ids)
    }

    /// Notes in the listing kept that the message `id` was written
    /// by this store, at the top or in `day`'s folder, where `put`
    /// says it was kept now: a day's folder is watched by nothing,
    /// and the watch tells of one at the top only after.
    fn listing_a_put(
        &self,
        day: Option<&str>,
        id: &str,
        put: io::Result<bool>,
    ) -> io::Result<bool> {
        if matches!(put, Ok(true)) {
            self.listing.add(day, id);
        }
        put
    }
}

/// What a listing of `folder` read, or nothing where it failed, with
/// the fault kept as `fault` where none was before it and the folder
/// is there.
fn listed_or<T: Default>(read: io::Result<T>, folder: &str, fault: &mut Option<io::Error>) -> T {
    read.unwrap_or_else(|error| {
        if error.kind() != io::ErrorKind::NotFound {
            fault.get_or_insert_with(|| fault_of(folder, &error));
        }
        T::default()
    })
}

/// The fault `error` as one of listing `folder`, so whoever reads it
/// knows which folder to mend.
fn fault_of(folder: &str, error: &io::Error) -> io::Error {
    io::Error::new(error.kind(), format!("{folder}: {error}"))
}

impl Store for Folders {
    fn message_ids(&self, since: i64) -> Vec<String> {
        self.listed_of_late(since)
    }

    fn message(&self, id: &str) -> Option<Value> {
        let file = format!("{}.json", safe(id).ok()?);
        let messages = self.folder("messages").ok()?;
        if messages.closed() {
            return self.taken(&messages, id, &file);
        }
        // A copy kept while the folder was closed goes before a file
        // that may have been laid over its message then.
        (self.lingering(&file))
            .or_else(|| read_in(&messages, &file))
            .or_else(|| read_in(&moved(&messages, id)?, &file))
    }

    fn put_message(&self, id: &str, body: &Value) -> io::Result<bool> {
        let file = format!("{}.json", safe(id)?);
        // No message says a session: a presence and a holding do, and a
        // file with no copy kept of it is told from them by that.
        let unsaid = (body.get("session").is_some()).then(|| {
            let mut body = body.clone();
            body.as_object_mut().map(|fields| fields.remove("session"));
            body
        });
        let body = unsaid.as_ref().unwrap_or(body);
        let messages = self.folder("messages")?;
        if messages.closed() {
            let put = self.put_closed(&messages, id, &file, body);
            return self.listing_a_put(None, id, put);
        }
        let moved = moved(&messages, id).is_some_and(|day| day.holds(&file));
        if moved || messages.holds(&file) || self.lingering(&file).is_some() {
            return Ok(false);
        }
        let put = write_in(&messages, &file, body).map(|()| true);
        self.listing_a_put(None, id, put)
    }

    fn file_message(&self, id: &str, body: &Value) -> io::Result<bool> {
        let file = format!("{}.json", safe(id)?);
        let Some(day) = sent_at(id).and_then(day_of) else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("the message {id:?} says no day to file it under"),
            ));
        };
        // As a put leaves it out: no message says a session.
        let unsaid = (body.get("session").is_some()).then(|| {
            let mut body = body.clone();
            body.as_object_mut().map(|fields| fields.remove("session"));
            body
        });
        let body = unsaid.as_ref().unwrap_or(body);
        let messages = self.folder("messages")?;
        if messages.closed() {
            let put = self.file_closed(&messages, (id, &file), &day, body);
            return self.listing_a_put(Some(&day), id, put);
        }
        // The looks a put makes: its day's folder, the top, and a
        // copy kept while the folder was closed.
        let in_its_day = (messages.folder(&day)).is_ok_and(|day| day.holds(&file));
        if in_its_day || messages.holds(&file) || self.lingering(&file).is_some() {
            return Ok(false);
        }
        messages.make_folder(&day)?;
        let put = write_in(&messages.folder(&day)?, &file, body).map(|()| true);
        self.listing_a_put(Some(&day), id, put)
    }

    fn tidy_messages(&self, now: i64) -> io::Result<super::Tidied> {
        // The folder as it stands, closed or not: a tidy moves and lets
        // go by a file's name and age, whoever wrote it, as any account
        // that may write there can, and reads what a file says only to
        // know a hold that stands, which keeps a thread at the top.
        let tidied = super::tidy::tidy(&Folder::open(&self.dir, &["messages"])?, now);
        // Whatever it moved or let go, and however far it got: a day's
        // folder is watched by nothing.
        self.listing.drop_kept();
        let tidied = tidied?;
        // The copies hold themselves where `now` may be ahead, as the
        // tidy does, each by what it finds of its own.
        self.expire_copies(now);
        Ok(tidied)
    }

    fn tidies(&self) -> &'static [&'static str] {
        &["messages", "markers", "staged"]
    }

    fn reading(&self) -> Arc<Reading> {
        // One reading a generation, shared by every clone: the links told
        // of one change read the folder once between them.
        self.reading.reading(
            &self.judged.ends,
            || self.read_presences(),
            |reading| self.still_judged(reading),
        )
    }

    fn reading_away(&self) -> Arc<Reading> {
        // Away from the node's thread, waiting out a reading another link
        // is making costs only this link, and the folder is listed once.
        self.reading.awaited(
            &self.judged.ends,
            || self.read_presences(),
            |reading| self.still_judged(reading),
        )
    }

    fn presence_moved(&self) -> u64 {
        // A reading stands for a generation and the ends told, so a move
        // of either may change what it says.
        let ends = self.judged.ends.load(Ordering::Acquire);
        self.reading.generation().wrapping_add(ends)
    }

    fn claim(&self, machine: &str) -> io::Result<Option<Claim>> {
        let Some(held) = self.held(machine)? else {
            return Ok(None);
        };
        let among = Arc::clone(&self.claimed);
        (among.lock().unwrap_or_else(PoisonError::into_inner)).insert(machine.to_owned());
        Ok(Some(Box::new(Claimed {
            machine: machine.to_owned(),
            among,
            _held: held,
        })))
    }

    fn claimed_here(&self) -> BTreeSet<String> {
        (self.claimed.lock().unwrap_or_else(PoisonError::into_inner)).clone()
    }

    fn supersede(&self, machine: &str) -> io::Result<()> {
        self.ask_in(machine, ASKED)
    }

    fn superseded(&self, machine: &str) -> io::Result<Option<i64>> {
        self.asked_in(machine, ASKED)
    }

    fn supersede_unproved(&self, machine: &str) -> io::Result<()> {
        self.ask_in(machine, ASKED_UNPROVED)
    }

    fn superseded_unproved(&self, machine: &str) -> io::Result<Option<i64>> {
        self.asked_in(machine, ASKED_UNPROVED)
    }

    fn keep_for_proved(&self, machine: &str) -> io::Result<Option<Claim>> {
        let Some(file) = self.asking(machine, true)? else {
            return Ok(None);
        };
        // Shared, so every link that asks keeps it at once; not waited
        // for, as the one lock in its way is a look's, let go at once.
        match rustix::fs::flock(&file, FlockOperation::NonBlockingLockShared) {
            Ok(()) => Ok(Some(Box::new(Held(file)))),
            Err(rustix::io::Errno::WOULDBLOCK) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    fn kept_for_proved(&self, machine: &str) -> io::Result<bool> {
        let Some(file) = self.asking(machine, false)? else {
            return Ok(false);
        };
        // The file's lock can't be read, only tried: taken whole where
        // none keeps it, and let go through every copy as it is dropped.
        match rustix::fs::flock(&file, FlockOperation::NonBlockingLockExclusive) {
            Ok(()) => {
                drop(Held(file));
                Ok(false)
            }
            Err(rustix::io::Errno::WOULDBLOCK) => Ok(true),
            Err(error) => Err(error.into()),
        }
    }

    fn linked_until(&self, machine: &str) -> Option<i64> {
        let file = self.claims.join(format!("{}.linked", safe(machine).ok()?));
        mark_in(&file)
    }

    fn mark_linked(&self, machine: &str, at: i64) -> io::Result<()> {
        let file = format!("{}.linked", safe(machine)?);
        write_whole(&self.claims, &file, &Value::from(at))
    }

    fn told_whole_until(&self, machine: &str) -> Option<i64> {
        let file = self.claims.join(format!("{}.whole", safe(machine).ok()?));
        mark_in(&file)
    }

    fn mark_told_whole(&self, machine: &str, at: i64) -> io::Result<()> {
        let file = format!("{}.whole", safe(machine)?);
        write_whole(&self.claims, &file, &Value::from(at))
    }

    fn admitted_at(&self, machine: &str) -> Option<i64> {
        let file = self
            .claims
            .join(format!("{}.admitted", safe(machine).ok()?));
        mark_in(&file)
    }

    fn mark_admitted(&self, machine: &str, at: i64) -> io::Result<()> {
        let file = format!("{}.admitted", safe(machine)?);
        write_whole(&self.claims, &file, &Value::from(at))
    }

    fn let_in_by_word_at(&self, machine: &str) -> Option<i64> {
        let file = self.claims.join(format!("{}.by-word", safe(machine).ok()?));
        mark_in(&file)
    }

    fn mark_let_in_by_word(&self, machine: &str, at: i64) -> io::Result<()> {
        let file = format!("{}.by-word", safe(machine)?);
        write_whole(&self.claims, &file, &Value::from(at))
    }

    fn apart_until(&self) -> Option<i64> {
        mark_in(&self.claims.join(APART))
    }

    fn mark_apart(&self, at: i64) -> io::Result<()> {
        write_whole(&self.claims, APART, &Value::from(at))
    }

    fn held_back(&self, machine: &str, since: i64) -> BTreeSet<String> {
        self.held_back_from(machine, since)
    }

    fn keep_held_back(&self, machine: &str, ids: &BTreeSet<String>, since: i64) -> io::Result<()> {
        self.keep_held_as_of(machine, ids, since, now())
    }

    fn keep_waited(&self, machine: &str, waited: Vec<super::Waited>) {
        self.waited.keep(machine, waited);
    }

    fn take_waited(&self, machine: &str, at_least: Option<Duration>) -> Vec<super::Waited> {
        self.waited.take(machine, at_least)
    }

    fn note_far_has(&self, machine: &str, id: &str, sent: bool) {
        self.far.note(machine, id, sent);
    }

    fn far_has(&self, id: &str) -> Option<super::FarEnds> {
        self.far.has(id)
    }

    fn hand_left(&self, machine: &str, leavings: super::Leavings) -> bool {
        self.watched.hand(machine, leavings)
    }

    fn left_to_watch(&self, machine: &str, holds: bool) -> Option<super::Leavings> {
        self.watched.take(machine, holds)
    }

    fn mark_ended(&self, machine: &str, at: i64) -> io::Result<()> {
        let file = format!("{}.ended", safe(machine)?);
        // Written whole, the last day's alone, so a link dropping each
        // minute keeps the file to about 1,440 numbers.
        let mut ended = self.ended_at(machine);
        ended.retain(|then| *then > at - ENDINGS_KEPT);
        ended.push(at);
        write_whole(&self.claims, &file, &Value::from(ended))
    }

    fn endings(&self, machine: &str, since: i64) -> usize {
        self.ended_at(machine)
            .into_iter()
            .filter(|then| *then >= since)
            .count()
    }

    fn refuse_link(&self, machine: &str, why: &str) -> io::Result<()> {
        let file = format!("{}.refused", safe(machine)?);
        write_whole(&self.claims, &file, &Value::from(why))
    }

    fn link_refused(&self, machine: &str) -> Option<String> {
        read(&self.claims.join(format!("{}.refused", safe(machine).ok()?)))
    }

    fn link_admitted(&self, machine: &str) -> io::Result<()> {
        let file = self.claims.join(format!("{}.refused", safe(machine)?));
        match fs::remove_file(file) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    fn copies_named(&self) -> Option<String> {
        self.copies.as_deref().map(str::to_owned)
    }

    fn copies_dials_in(&self) -> Option<String> {
        self.copies_in.as_deref().map(str::to_owned)
    }

    fn reached_over(&self, way: &str) -> io::Result<Vec<String>> {
        ways_names(&self.claims.join(way_file(way)))
    }

    fn keep_named_over(&self, way: &str, machine: &str) -> io::Result<()> {
        let (file, machine) = (way_file(way), safe(machine)?);
        // Read and written with nothing awaited between, by the links
        // that have a way, which all run on the node's one thread, so
        // no keep comes between another's read and its write. A file
        // that can't be read now is left as it is, the name unkept,
        // rather than written over with this name alone.
        let kept = ways_names(&self.claims.join(&file))?;
        let mut names = super::said_last(kept, machine);
        // One name is written as a build that kept one reads it, so a
        // node taken back to that build still knows it; a list reads
        // there as nothing kept.
        let body = if names.len() == 1 {
            Value::from(names.remove(0))
        } else {
            Value::from(names)
        };
        write_whole(&self.claims, &file, &body)
    }

    fn forget_named_over(&self, way: &str, machine: &str) -> io::Result<()> {
        let file = way_file(way);
        // Read and written with nothing awaited between, on the
        // node's one thread, as a keep is.
        let mut names = ways_names(&self.claims.join(&file))?;
        let kept = names.len();
        names.retain(|name| name != machine);
        match names.len() {
            left if left == kept => Ok(()),
            0 => match fs::remove_file(self.claims.join(&file)) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
                _ => Ok(()),
            },
            // One name is written as a keep writes it.
            1 => write_whole(&self.claims, &file, &Value::from(names.remove(0))),
            _ => write_whole(&self.claims, &file, &Value::from(names)),
        }
    }

    fn way_keeps(&self, machine: &str) -> bool {
        self.way_kept(machine).unwrap_or(false)
    }

    fn way_kept(&self, machine: &str) -> io::Result<bool> {
        let mut unread = None;
        for names in ways(&self.claims)? {
            match names {
                Ok(names) if names.iter().any(|kept| kept == machine) => return Ok(true),
                Ok(_) => {}
                Err(error) => unread = unread.or(Some(error)),
            }
        }
        unread.map_or(Ok(false), Err)
    }

    fn put_tally(&self, machine: &str, tally: &Tally) -> io::Result<()> {
        let file = format!("{}.sent", safe(machine)?);
        let body = serde_json::to_value(tally).map_err(io::Error::other)?;
        write_whole(&self.claims, &file, &body)
    }

    fn tally(&self, machine: &str) -> Option<Tally> {
        read(&self.claims.join(format!("{}.sent", safe(machine).ok()?)))
    }

    fn put_presence(&self, session: &str, machine: &str, body: &Value) -> io::Result<()> {
        let file = format!("{}.json", safe(session)?);
        let said = body;
        let mut body = body.clone();
        let Some(fields) = body.as_object_mut() else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "a presence is an object",
            ));
        };
        if fields.get("session").and_then(Value::as_str) != Some(session) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("the presence of {session:?} names another session"),
            ));
        }
        // A list of leases is a holding's to say: a presence that did
        // would read as a holding where no copy is kept of it.
        fields.retain(|word, said| word != "leases" || !said.is_array());
        // A session of this machine's that ended here and runs on
        // `machine` now, carried there, is that machine's to speak for:
        // the mesh keeps a session's file after it ends, which would
        // otherwise stand for it here as ended for good. One parked here
        // this boot still stands here, for its holder to start again, and
        // so does one its pi host here woke, for its pi to name itself.
        // A session the node holds under a file that gives way to its own
        // stands here as much, whatever that file says, and so does one
        // it holds with no file that reads: the mesh rewrites these files
        // as it runs, and a claim refused is put again at each change.
        // In a closed folder each is judged by what this account reads
        // there, its own copy or a file of its own: one another
        // account wrote, as a pi host's park is on a worker machine,
        // reads as none and holds nothing here.
        let presence = self.folder("presence")?;
        let boot = boot_id();
        let mine = self.own_presences().get(session).cloned();
        let held = read_facts(&presence, &file);
        // A stub and the word of the machine it names settle between
        // them, where the node holds no session of its own by the id.
        let stubbed = match (&held, &mine) {
            (Some((held, was)), None) => {
                super::Stubbed::of(held.machine.as_deref(), was, machine, said)
            }
            _ => super::Stubbed::Apart,
        };
        // What is kept of it as `machine`'s own word, which a word that
        // moved its stamp alone is not written over.
        let mut kept = None;
        let whose = match (held, mine) {
            (Some((held, was)), _) if held.machine.as_deref() == Some(machine) => {
                kept = Some(was);
                None
            }
            (Some((held, _)), _) if stubbed == super::Stubbed::Replaces => {
                // What the stub's teller held with it goes with it,
                // first, so the leases its machine says next are kept.
                if let Some(teller) = held.machine.as_deref() {
                    self.forget_leases(session, teller)?;
                }
                None
            }
            (Some((held, was)), mine) => (self.stands(&held, &was, boot.as_deref())
                || mine
                    .is_some_and(|(mine, _)| self.gives_way(&mine, &held, &was, boot.as_deref())))
            .then_some(held.machine),
            (None, mine) => mine.map(|_| None),
        };
        if let Some(whose) = whose {
            let whose = whose.unwrap_or_else(|| "this machine".to_owned());
            if stubbed == super::Stubbed::Waits {
                return Err(super::behind(session, machine, &whose));
            }
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("{session:?} is a session of {whose}'s, not {machine}'s"),
            ));
        }
        // Only the session's own machine can judge its process, and a link
        // carrying it has reached that machine.
        fields.remove("owner");
        fields.remove(UNREACHABLE);
        fields.remove(UNREACHABLE_SEEN);
        fields.remove(UNREACHABLE_SEEN_FOR);
        fields.insert(MACHINE.to_owned(), Value::String(machine.to_owned()));
        // A stamp alone is kept unwritten and vouched for by the file's
        // time, as a link does for one it carried; one that can't be
        // is written. So is each where this store isn't the node's
        // that reads the folder, and each in a closed folder,
        // where a write also makes the copy this account reads and
        // lays the file again under it.
        let keeps = !self.each && !presence.closed();
        let at = body.get("at").filter(|_| keeps).cloned();
        let saying = self.saying(&file, at.map(|at| (machine.to_owned(), at)));
        if keeps
            && kept.is_some_and(|kept| ticked(&kept, &body))
            && presence.touch(&file, SystemTime::now()).is_ok()
        {
            self.says(&file, saying, true);
            self.wrote(&file);
            // No write follows for the watch to tell of.
            self.tell_presence();
            return Ok(());
        }
        let written = write_presence(&presence, &file, &body);
        self.says(&file, saying, written.is_ok());
        self.wrote(&file);
        written
    }

    fn mark_unreachable(
        &self,
        session: &str,
        machine: &str,
        since: i64,
        seen: Option<i64>,
        at: i64,
    ) -> io::Result<()> {
        let Some((presence, file)) = self.carried(session, machine)? else {
            return Ok(());
        };
        let Some(mut body) = self.said_in(&presence, &file) else {
            return Ok(());
        };
        let Some(fields) = body.as_object_mut() else {
            return Ok(());
        };
        // A mark an earlier run or an older node left keeps its time and
        // gains when this run saw it, which is never before it went.
        if !super::marks_out_of_reach(fields, since, seen, at) {
            return Ok(());
        }
        let written = rewrite_mark(&presence, &file, &body);
        self.wrote(&file);
        written
    }

    fn put_away_unreachable(&self, session: &str, machine: &str, at: i64) -> io::Result<()> {
        let Some((presence, file)) = self.carried(session, machine)? else {
            return Ok(());
        };
        let Some(mut body) = self.said_in(&presence, &file) else {
            return Ok(());
        };
        let Some(fields) = body.as_object_mut() else {
            return Ok(());
        };
        let Some(seen) = fields
            .remove(UNREACHABLE_SEEN)
            .and_then(|seen| seen.as_i64())
        else {
            return Ok(());
        };
        // What earlier runs saw is no less than nothing: a figure
        // below it, which only a hand lays, is put away as none, so
        // the runs after count on from what this one saw.
        let earlier = fields
            .get(UNREACHABLE_SEEN_FOR)
            .and_then(Value::as_i64)
            .unwrap_or(0)
            .max(0);
        let all = earlier.saturating_add(at.saturating_sub(seen).max(0));
        fields.insert(UNREACHABLE_SEEN_FOR.to_owned(), Value::from(all));
        let written = rewrite_mark(&presence, &file, &body);
        self.wrote(&file);
        written
    }

    fn keep_presence(&self, session: &str, machine: &str) -> io::Result<()> {
        let Some((presence, file)) = self.carried(session, machine)? else {
            return Ok(());
        };
        let touched = presence.touch(&file, SystemTime::now());
        self.wrote(&file);
        touched
    }

    fn remove_presence(&self, session: &str, machine: &str) -> io::Result<()> {
        let Some((presence, file)) = self.carried(session, machine)? else {
            return Ok(());
        };
        // Letting it go matters more than remembering it, so a record
        // that can't be written is told, never in the way.
        if let Some(body) = self.said_in(&presence, &file)
            && let Err(error) = self.keep_gone(session, machine, body)
        {
            said!("couldn't keep {session} from {machine} as gone: {error}");
        }
        let removed = presence.remove(&file);
        if removed.is_ok() {
            self.said().remove(&file);
        }
        self.wrote(&file);
        removed?;
        // Leases another machine told of the session were never this
        // one's to let go, and a holding of this machine's own no
        // longer is once the presence is gone: neither is a fault of
        // the session's end.
        self.forget_leases(session, machine)
    }

    fn put_own_presence(&self, session: &str, body: &Value) -> io::Result<()> {
        let file = format!("{}.json", safe(session)?);
        let mut body = body.clone();
        let Some(fields) = body.as_object_mut() else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "a presence is an object",
            ));
        };
        if fields.get("session").and_then(Value::as_str) != Some(session) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("the presence of {session:?} names another session"),
            ));
        }
        // As where another machine's is put: no list of leases.
        fields.retain(|word, said| word != "leases" || !said.is_array());
        let presence = self.folder("presence")?;
        let mine = Owner::mine();
        // What stands there for a session that isn't the node's own.
        let stood = read_facts(&presence, &file).filter(|(held, was)| {
            held.owner.as_ref() != Some(&mine) && self.stands(held, was, mine.boot_id.as_deref())
        });
        // A park laid over a presence the node holds is no wake's to
        // take: who says this one may be the park's own writer, ending.
        let fresh = !self.own_presences().contains_key(session);
        let stands = stood.as_ref().and_then(|(held, was)| {
            let why = Self::stands_against_wake((held, was), fields, mine.boot_id.as_deref());
            if fresh {
                why
            } else {
                Some(why.unwrap_or(super::PARK_OVER_A_HELD_PRESENCE))
            }
        });
        if let (Some((held, _)), Some(why)) = (&stood, stands) {
            // What the node wrote before is no longer its word of the
            // session, so it never stands in once this file stands no
            // more: the names it said may be another's by then. The
            // node's hold of it ends with this, so the two never part.
            self.own_presences().remove(session);
            let whose = match (&held.machine, &held.owner) {
                (Some(machine), _) => format!("the machine {machine:?}"),
                (None, Some(owner)) => format!("the process {}", owner.pid),
                (None, None) => "a pi host here".to_owned(),
            };
            let why = if why.is_empty() {
                String::new()
            } else {
                format!("; {why}")
            };
            return Err(super::refused_as_anothers(format!(
                "{session:?} is a session {whose} holds{why}"
            )));
        }
        // A worker says none of what the node keeps of a session out of
        // reach, since only the node judges that.
        for kept in [MACHINE, UNREACHABLE, UNREACHABLE_SEEN, UNREACHABLE_SEEN_FOR] {
            fields.remove(kept);
        }
        fields.insert(
            "owner".to_owned(),
            serde_json::json!({
                "pid": mine.pid,
                "bootId": mine.boot_id,
                "startTicks": mine.start_ticks,
            }),
        );
        // One whose facts don't read would be read as no session, so it
        // isn't written. That says nothing of whose the session is, so
        // what was kept before it stands.
        let facts = Facts::deserialize(&body).map_err(|error| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("the presence of {session:?} doesn't read: {error}"),
            )
        })?;
        let written = write_presence(&presence, &file, &body);
        // Kept before the reading moves, so none made after reads the
        // session from a file written over this one.
        if written.is_ok() {
            self.own_presences()
                .insert(session.to_owned(), (Arc::new(facts), Arc::new(body)));
            // Said once a wake: written over, the file is the node's.
            if stood.is_some() {
                said!(
                    "the parked presence of {session:?} gave way to a program below the \
                     hold it names, the process that wrote it gone"
                );
            }
        }
        self.wrote(&file);
        written
    }

    fn remove_own_presence(&self, session: &str) -> io::Result<()> {
        let file = format!("{}.json", safe(session)?);
        // Let go before the file is, so what is left of it is read as it
        // stands.
        let let_go = self.own_presences().remove(session).is_some();
        let left = match self.folder("presence") {
            Ok(presence) => match read_facts(&presence, &file) {
                Some((held, _)) if held.owner == Some(Owner::mine()) => {
                    let removed = presence.remove(&file);
                    self.wrote(&file);
                    return removed;
                }
                _ => Ok(()),
            },
            Err(error) => Err(error),
        };
        // Another's file stood over the one let go, or none could be
        // read, and no change to it follows, so the readers are told the
        // session is to be judged again, by the file alone.
        if let_go {
            self.reading.moved();
            self.tell_presence();
        }
        left
    }

    fn gone(&self) -> Vec<Presence> {
        let Ok(entries) = fs::read_dir(&*self.claims) else {
            return Vec::new();
        };
        let since = now() - GONE_KEPT;
        entries
            .filter_map(Result::ok)
            .filter_map(|entry| {
                let machine = entry.file_name().to_str()?.strip_suffix(GONE)?.to_owned();
                Some((machine, read::<BTreeMap<String, Gone>>(&entry.path())?))
            })
            .flat_map(|(machine, gone)| {
                gone.into_iter().filter(move |(_, one)| one.at > since).map(
                    move |(session, one)| Presence {
                        session,
                        body: Arc::new(one.presence),
                        elsewhere: Some(machine.clone()),
                        lives: false,
                        unreachable_since: None,
                    },
                )
            })
            .collect()
    }

    fn holdings(&self) -> Vec<Value> {
        let holdings = match self.folder("leases") {
            Ok(holdings) => holdings,
            Err(error) => {
                // No file's name, so it is said once among them.
                if self.says_first("").is_some() {
                    said!(
                        "the leases folder can't be read, so every session reads as holding \
                         none: {error}"
                    );
                }
                return Vec::new();
            }
        };
        if holdings.closed() {
            return self.holdings_closed(&holdings);
        }
        records_in(&holdings)
            .filter_map(|name| read_in::<Value>(&holdings, &name))
            .collect()
    }

    fn carried_leases(&self) -> Arc<Carried> {
        let leased = &self.leased;
        let mut kept = leased.kept.lock().unwrap_or_else(PoisonError::into_inner);
        // Both before the folder is read: a change that lands as it is
        // read moves the generation on, and what was read isn't served
        // past it.
        let at = leased.moved.generation();
        let watched = leased.watching.load(Ordering::Acquire) > 0;
        if let Some((read_at, read, carried)) = kept.as_ref()
            && watched
            && *read_at == at
            && read.elapsed() < LEASES_KEPT_FOR
        {
            return Arc::clone(carried);
        }
        let read = Instant::now();
        let carried = Arc::new(super::carried_in(&self.holdings()));
        *kept = watched.then(|| (at, read, Arc::clone(&carried)));
        carried
    }

    fn put_leases(&self, session: &str, machine: &str, leases: &[Value]) -> io::Result<()> {
        let file = format!("{}.json", safe(session)?);
        let holdings = self.folder("leases")?;
        // A holding of this machine's goes with its session, once that is
        // carried here from `machine`.
        if let Some(held) = read_in::<Value>(&holdings, &file)
            && held.get(MACHINE).and_then(Value::as_str) != Some(machine)
            && (held.get(MACHINE).is_some() || self.carried(session, machine)?.is_none())
        {
            let whose = held
                .get(MACHINE)
                .and_then(Value::as_str)
                .unwrap_or("this machine");
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("{session:?} holds leases of {whose}'s, not {machine}'s"),
            ));
        }
        let holding = (!leases.is_empty())
            .then(|| serde_json::json!({"session": session, "leases": leases, MACHINE: machine}));
        // A holding heard again as it stands is written by nothing. A
        // link says a session's leases with each word it says of the
        // session's presence, and each hearing wrote them whole, a
        // new file of the same words: each moved the count by which
        // a store with a watch standing keeps what it last read of
        // this folder, so the next to ask what crosses read every
        // holding again ([`Self::carried_leases`]). Only one that
        // stands as the write would leave it is left
        // ([`Folder::holds_whole`]): one gone or cut short, one that
        // says its leases in another order, one another account
        // wrote, and in a closed folder one others may write in
        // place or whose copy says otherwise, go to the write as
        // before.
        if let Some(said) = &holding
            && serde_json::to_vec(said).is_ok_and(|bytes| holdings.holds_whole(&file, &bytes))
        {
            return Ok(());
        }
        self.put_holding(&holdings, &file, holding.as_ref())
    }

    fn put_own_leases(&self, session: &str, leases: &[Value]) -> io::Result<()> {
        let file = format!("{}.json", safe(session)?);
        let presence = self.folder("presence")?;
        // The node's hold of the session says whose it is. A file
        // over it that another wrote and stands for no session takes
        // nothing from it, as where the presence is read; nor does
        // one that is gone or holds no presence, as where a machine's
        // presence is put over such a file, though the reading leaves
        // that session out meanwhile. A fenced session's harness
        // writes that file a moment before the node does, naming a
        // process of its fence. One the node can't open or read says
        // nothing of whose the session is: nothing is kept on it.
        let Some((mine, _)) = self.own_presences().get(session).cloned() else {
            return Err(super::not_the_nodes(session));
        };
        // In a closed folder a file the node's account doesn't vouch
        // for is no presence, so it takes nothing either.
        let over = (presence.read(&file))
            .or_else(|error| {
                if Folder::laid(&error) {
                    Ok(None)
                } else {
                    Err(error)
                }
            })
            .map_err(|error| super::presence_unread(session, &error))?
            .and_then(|bytes| {
                let body: Value = serde_json::from_slice(&bytes).ok()?;
                // One that stands for no session holds no place here
                // either, as where a presence is asked for by name.
                if stands_for_no_session(&presence, &file, &body) {
                    return None;
                }
                Some((Facts::deserialize(&body).ok()?, body))
            });
        let owned = over.is_none_or(|(held, was)| {
            (held.owner == Some(Owner::mine()) && held.machine.is_none())
                || self.gives_way(&mine, &held, &was, boot_id().as_deref())
        });
        if !owned {
            return Err(super::not_the_nodes(session));
        }
        let holdings = self.folder("leases")?;
        // One that doesn't read is no holding anyone reads: written
        // over, but never taken away as the session's own; unless the
        // folder is closed, where a file that reads as no holding
        // stands for nothing but may read as the session at work.
        let standing = read_in::<Value>(&holdings, &file);
        if leases.is_empty() {
            let goes = match &standing {
                Some(standing) => super::own_holding(session, standing),
                None => holdings.closed() && holdings.holds(&file),
            };
            if goes {
                return self.put_holding(&holdings, &file, None);
            }
            return Ok(());
        }
        if let Some(anothers) =
            standing.and_then(|standing| super::anothers_holding(session, &standing))
        {
            return Err(anothers);
        }
        let holding = serde_json::json!({"session": session, "leases": leases});
        self.put_holding(&holdings, &file, Some(&holding))
    }

    fn let_go_own_leases(&self, session: &str, wrote: &[Value]) -> io::Result<()> {
        let file = format!("{}.json", safe(session)?);
        let holdings = self.folder("leases")?;
        let stands = read_in::<Value>(&holdings, &file).is_some_and(|standing| {
            super::own_holding(session, &standing)
                && standing.get("leases").and_then(Value::as_array) == Some(&wrote.to_vec())
        });
        if stands {
            return self.put_holding(&holdings, &file, None);
        }
        Ok(())
    }

    fn machines(&self) -> Vec<Machine> {
        // Each mark is laid on what the rows answer, never on what
        // they keep: a mark let go leaves the row as its file says.
        let mut machines = self.rows.read(&self.claims);
        let workers = self.workers.lock().unwrap_or_else(PoisonError::into_inner);
        let left = self.left.lock().unwrap_or_else(PoisonError::into_inner);
        for machine in &mut machines {
            machine.worker = workers.contains(&machine.name);
            let at = left.get(&machine.name).copied();
            super::held_left(machine, at);
        }
        drop(left);
        drop(workers);
        machines.sort_by(|a, b| a.name.cmp(&b.name));
        machines
    }

    fn machine_said(&self, machine: &str) -> io::Result<bool> {
        // A name no record is kept by is no machine's.
        let Ok(name) = safe(machine) else {
            return Ok(false);
        };
        let record = self.claims.join(format!("{name}{SAID}"));
        match fs::symlink_metadata(&record) {
            Ok(_) => Ok(true),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(io::Error::new(
                error.kind(),
                format!("{}: {error}", record.display()),
            )),
        }
    }

    fn put_machine(&self, machine: &Machine) -> io::Result<()> {
        let file = format!("{}{SAID}", safe(&machine.name)?);
        // The mark moves first, so a watch the record's write wakes reads
        // the machine as its link now says it, and a record that can't be
        // written still leaves the mark the room gate reads as said.
        let moved = self.mark(&machine.name, machine.worker);
        let written = serde_json::to_value(machine)
            .map_err(io::Error::other)
            .and_then(|mut body| {
                // Whether it is a worker is never read back from the record,
                // which a session may write, so the record doesn't say it;
                // one an older node wrote saying it still reads, its word
                // passed over.
                if let Some(record) = body.as_object_mut() {
                    record.remove("worker");
                }
                write_whole(&self.claims, &file, &body)
            });
        // The mark's move is told once the write is done, not as it moves:
        // a watch woken between the two would read the new mark beside the
        // old record, or beside none for a machine new here. Told though
        // the write failed, since the mark moved all the same.
        if moved {
            self.tell_machine(&machine.name);
        }
        written
    }

    fn remove_machine(&self, machine: &str) -> io::Result<bool> {
        // A name no record is kept by is no machine's, as
        // `machine_said` answers it.
        let Ok(name) = safe(machine) else {
            return Ok(false);
        };
        let record = self.claims.join(format!("{name}{SAID}"));
        match fs::remove_file(&record) {
            // Told by the watch of the claims folder, which sees the
            // file go and so tells it only once it is gone; the marks
            // in memory stand, and nothing of them moved to tell.
            Ok(()) => Ok(true),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(io::Error::new(
                error.kind(),
                format!("{}: {error}", record.display()),
            )),
        }
    }

    fn mark_worker(&self, machine: &str, worker: bool) {
        // The mark is in memory alone, so no file's watch tells it, and a
        // worker admitted whose far end says nothing of itself changes only
        // here: a watch of the machines would never hear of it.
        if self.mark(machine, worker) {
            self.tell_machine(machine);
        }
    }

    fn is_worker(&self, machine: &str) -> bool {
        self.workers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .contains(machine)
    }

    fn mark_left(&self, machine: &str, at: jiff::Timestamp) {
        let new = {
            let mut left = self.left.lock().unwrap_or_else(PoisonError::into_inner);
            let new = left.get(machine).is_none_or(|kept| at < *kept);
            if new {
                left.insert(machine.to_owned(), at);
            }
            new
        };
        // As a worker's mark: in memory alone, so no file's watch tells it.
        if new {
            self.tell_machine(machine);
        }
    }

    fn forget_left(&self, machine: &str) {
        let forgot = self
            .left
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(machine)
            .is_some();
        if forgot {
            self.tell_machine(machine);
        }
    }

    fn left_at(&self, machine: &str) -> Option<jiff::Timestamp> {
        self.left
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(machine)
            .copied()
    }

    fn told_carries(&self) -> BTreeMap<String, Vec<Value>> {
        let Ok(entries) = fs::read_dir(&*self.claims) else {
            return BTreeMap::new();
        };
        entries
            .filter_map(Result::ok)
            .filter_map(|entry| {
                let machine = told(&entry.path())?;
                Some((machine, read(&entry.path())?))
            })
            .collect()
    }

    fn told_carries_of(&self, machine: &str) -> io::Result<Vec<Value>> {
        let file = self.claims.join(format!("{}{TOLD}", safe(machine)?));
        match read_plain(&file) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|error| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("{}: {error}", file.display()),
                )
            }),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(io::Error::new(
                error.kind(),
                format!("{}: {error}", file.display()),
            )),
        }
    }

    fn put_told_carries(&self, machine: &str, told: &[Value]) -> io::Result<()> {
        let file = format!("{}{TOLD}", safe(machine)?);
        if told.is_empty() {
            return match fs::remove_file(self.claims.join(file)) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
                _ => Ok(()),
            };
        }
        write_whole(&self.claims, &file, &Value::from(told.to_vec()))
    }

    fn ended(&self, pid: i32) {
        {
            let mut ended = self.ended_processes();
            // An id no process holds any more might be taken by a new one,
            // which has said nothing of ending.
            ended.retain(|&each| process_exists(each));
            ended.insert(pid);
        }
        // Before telling, so no clone told reads the reading from before.
        self.reading.moved();
        self.tell_presence();
    }

    fn present(&self, pid: i32) {
        if self.ended_processes().remove(&pid) {
            self.reading.moved();
            self.tell_presence();
        }
    }

    fn changes(&self) -> io::Result<Changes> {
        let (sender, changes) = mpsc::unbounded_channel();
        // Before the watch is asked for, so one made now tells this
        // reader from its first change.
        self.told
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(sender);
        Ok(Changes {
            changes,
            keep: Box::new(self.watching()?),
            beat: super::Beat::default(),
        })
    }
}

impl Folders {
    /// The one watch of this store's folders, made where no reader of
    /// its changes keeps one.
    fn watching(&self) -> io::Result<Arc<Watching>> {
        let mut kept = self.watching.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(standing) = kept.upgrade() {
            return Ok(standing);
        }
        let made = Arc::new(Mutex::new(self.watch()?));
        // What a listing kept under an earlier watch was told of
        // ended with that watch.
        self.listing.drop_kept();
        *kept = Arc::downgrade(&made);
        Ok(made)
    }

    /// Watches this store's folders and each living session's process,
    /// telling every reader of its changes what either shows, for as
    /// long as what this answers is kept.
    fn watch(&self) -> io::Result<Box<dyn Send>> {
        let readers = Arc::clone(&self.told);
        let messages = self.messages();
        let presence = self.presence();
        let leases = self.leases();
        let claims = Arc::clone(&self.claims);
        let listing = Arc::clone(&self.listing);
        let ends = Arc::new(Ends::new(
            Arc::clone(&readers),
            Arc::clone(&self.judged.ends),
        )?);
        let watching = {
            let store = self.clone();
            let ends = Arc::clone(&ends);
            move |only: Option<Vec<String>>| watch_ends(&ends, &store, only)
        };
        watching(None);
        let (reading, crossing) = (Arc::clone(&self.reading), Arc::clone(&self.leased));
        let mut watcher = crate::watching::watcher(move |event: notify::Result<notify::Event>| {
            // Before any change is told, so no link told reads presence,
            // or the leases held, as they stood before it.
            moves(&reading, &presence, &event);
            moves(&crossing.moved, &leases, &event);
            lists(&listing, &messages, &event);
            let written: Vec<String> = event.as_ref().map_or_else(
                |_| Vec::new(),
                |event| {
                    let here = |path: &&PathBuf| path.parent() == Some(presence.as_path());
                    let name = |path: &PathBuf| Some(path.file_name()?.to_str()?.to_owned());
                    event.paths.iter().filter(here).filter_map(name).collect()
                },
            );
            let seen: Vec<Change> = match event {
                // A failed or overflowing watch may have missed something.
                Err(_) => vec![Change::Rescan],
                Ok(event) if event.need_rescan() => vec![Change::Rescan],
                // A file opened or read holds nothing new; taken as a
                // change, every read would bring another.
                Ok(event) if !alters(event.kind) => Vec::new(),
                Ok(event) => event
                    .paths
                    .iter()
                    .filter_map(|path| {
                        if path.parent() == Some(claims.as_path()) {
                            return said(path)
                                .map(Change::Machine)
                                .or_else(|| told(path).map(Change::Carries));
                        }
                        if !is_record(path) {
                            return None;
                        }
                        // A message gone from the top, as the mesh moves
                        // one six hours old into its day's folder, is no
                        // new one: told as one, every link would send the
                        // hour's moved messages again, as on 27 November,
                        // when each of a room's hourly moves sent about
                        // 1,100 to the node that already held them. Only
                        // one gone is, so a message a failing read can't
                        // judge is still told.
                        if path.parent() == Some(messages.as_path()) {
                            if fs::symlink_metadata(path)
                                .is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
                            {
                                return None;
                            }
                            Some(Change::Message(path.file_stem()?.to_str()?.to_owned()))
                        } else if path.parent() == Some(presence.as_path())
                            || path.parent() == Some(leases.as_path())
                        {
                            Some(Change::Presence)
                        } else {
                            None
                        }
                    })
                    .collect(),
            };
            // Only a presence written may name a new process; a watch
            // that missed something has every one read again.
            if seen.contains(&Change::Rescan) {
                watching(None);
            } else if seen.contains(&Change::Presence) && !written.is_empty() {
                watching(Some(written));
            }
            if seen.is_empty() {
                return;
            }
            // A reader that receives no more is let go; the watcher goes
            // with the last.
            let mut readers = readers.lock().unwrap_or_else(PoisonError::into_inner);
            for change in seen {
                readers.retain(|reader| reader.send(change.clone()).is_ok());
            }
        })
        .map_err(io::Error::other)?;
        // In one batch, so macOS's stream starts once, not once a folder.
        let folders = [
            self.messages(),
            self.presence(),
            self.leases(),
            PathBuf::clone(&self.claims),
        ];
        let new = folders
            .iter()
            .map(|folder| (folder.clone(), RecursiveMode::NonRecursive))
            .collect::<Vec<_>>();
        let answers = crate::watching::watch_all(&mut watcher, &[], &new);
        if let Some(at) = answers.iter().position(|took| !took) {
            return Err(io::Error::other(format!(
                "{} can't be watched",
                folders[at].display()
            )));
        }
        // Only now does a reading stand to be kept: this watch tells it
        // of every change to presence the node doesn't make itself.
        let watch = (self.reading.watch(), self.leased.watch());
        // In this order, as a tuple drops: the watch stops standing
        // before its watcher goes, so nothing it would see is missed.
        Ok(Box::new((watch, watcher, ends)))
    }
}

/// Moves `reading`'s generation where `event` may have changed a record
/// in `presence`, the folder it reads, presence or the leases: once
/// however many watches see it, as each record's stamp is new to only
/// the first. A store's readers share one watch, so two see a change
/// only while one is let go as the next is made. A failed or overflowing watch may have missed one, so moves it
/// outright. A stamp given new permissions moves it too, as a record the
/// store can't read reads as none.
fn moves(reading: &Shared, presence: &Path, event: &notify::Result<notify::Event>) {
    match event {
        Err(_) => reading.moved(),
        Ok(event) if event.need_rescan() => reading.moved(),
        Ok(event) if matches!(event.kind, EventKind::Access(_)) => {}
        Ok(event) => {
            for path in &event.paths {
                if path.parent() != Some(presence) || !is_record(path) {
                    continue;
                }
                if let Some(name) = path.file_name().and_then(|name| name.to_str()) {
                    reading.saw(name, stamp_at(path).ok().flatten());
                }
            }
        }
    }
}

/// Brings the `listing` kept of `messages`, the folder's top, up to
/// `event` ([`listed`]), before any link is told of it: a record
/// there that is a plain file, looked at without following it, is
/// added, so what is kept names it as a listing would. Anything
/// else that may change what a listing reads drops what is kept,
/// for the disk to be read at the next ask: a failed or overflowing
/// watch, which may have missed anything; a record gone from the
/// top, moved into its day's folder or let go; and a day's folder
/// moved or gone. One newly made holds nothing yet, and what comes
/// to lie in it is told of as it leaves the top or as this store
/// writes it. A record that is no plain file, or can't be looked
/// at, is left for the next listing from the disk to judge.
fn lists(listing: &listed::Listing, messages: &Path, event: &notify::Result<notify::Event>) {
    let event = match event {
        Ok(event) if !event.need_rescan() => event,
        _ => return listing.drop_kept(),
    };
    if !alters(event.kind) {
        return;
    }
    let here = |path: &&PathBuf| path.parent() == Some(messages);
    for path in event.paths.iter().filter(here) {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if is_day(name) {
            if !matches!(event.kind, EventKind::Create(_)) {
                listing.drop_kept();
            }
        } else if let Some(id) = name.strip_suffix(".json").filter(|_| is_record_name(name)) {
            match fs::symlink_metadata(path) {
                Ok(found) if found.file_type().is_file() => listing.add(None, id),
                Err(error) if error.kind() == io::ErrorKind::NotFound => listing.drop_kept(),
                _ => {}
            }
        }
    }
}

/// Whether a watch's event may have changed what a record holds: made,
/// written, renamed or removed, rather than opened, closed or given new
/// permissions.
const fn alters(kind: EventKind) -> bool {
    !matches!(
        kind,
        EventKind::Access(_) | EventKind::Modify(ModifyKind::Metadata(_))
    )
}

/// What a presence says of where its session runs and what holds it.
#[derive(Debug, Deserialize)]
struct Facts {
    session: String,
    owner: Option<Owner>,
    machine: Option<String>,
    #[serde(rename = "unreachableSince")]
    unreachable_since: Option<i64>,
    state: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Owner {
    pid: i32,
    boot_id: Option<String>,
    start_ticks: Option<u64>,
}

/// Whether any process holds the id `pid`, a zombie included, and one
/// this account may not signal, which holds it all the same. A number
/// below one is a group of processes to the machine, and none's id.
fn process_exists(pid: i32) -> bool {
    pid > 0
        && rustix::process::Pid::from_raw(pid)
            .is_some_and(|pid| number_held(rustix::process::test_kill_process(pid)))
}

/// Whether `signal`, a null signal's answer, says some process has the
/// number: any answer but that none has it, a refusal among them,
/// which a process of another account gives while it holds the number
/// all the same.
fn number_held(signal: rustix::io::Result<()>) -> bool {
    signal != Err(rustix::io::Errno::SRCH)
}

impl Owner {
    /// This process, as a presence it writes names its owner.
    fn mine() -> Self {
        let pid = std::process::id().cast_signed();
        Self {
            pid,
            boot_id: boot_id(),
            start_ticks: stat(pid).map(|stat| stat.start_ticks),
        }
    }

    /// Whether the process that wrote the presence still runs: the same
    /// boot, and a process of that id that started when it did. One
    /// this account may not signal, as another account's is, says
    /// nothing of whether it runs by refusing, so it lives only where
    /// the machine tells the start it wrote ([`runs`]). A number below
    /// one is a group of processes to the machine, which may refuse a
    /// signal too, and never a writer. A writer the signal reached
    /// that is gone before its start is read ([`Self::asked`]) tells
    /// no start, so it lives to that ask; the next says it doesn't
    /// where its number is free by then, or taken by a process that
    /// tells another start than the one written. Under a refusal no
    /// start told is no life.
    fn lives(&self, boot: Option<&str>) -> bool {
        if let (Some(written), Some(now)) = (self.boot_id.as_deref(), boot)
            && written != now
        {
            return false;
        }
        self.asked()
            .is_some_and(|(signal, now)| runs(signal, self.start_ticks, now.as_ref()))
    }

    /// What the machine answers of the process the presence names,
    /// asked the one way for a life and for an end: a null signal's
    /// answer, and what it tells of the process that has the number
    /// where one does ([`asked_while_held`]). None of a number below
    /// one, of which nothing is asked.
    fn asked(&self) -> Option<(rustix::io::Result<()>, Option<Stat>)> {
        if self.pid <= 0 {
            return None;
        }
        let pid = rustix::process::Pid::from_raw(self.pid)?;
        let signal = rustix::process::test_kill_process(pid);
        Some((signal, asked_while_held(signal, || stat(self.pid))))
    }

    /// Whether the process that wrote the presence is known to run no
    /// more: it wrote in another boot, the process that has its number
    /// started at another time, or the machine says none has it. One
    /// that has exited and isn't reaped yet is still ending, and one
    /// this account may not signal says nothing of whether it runs,
    /// so neither has ended; nor has one that names no process, of
    /// which nothing can be asked, a number below one being a group
    /// of processes to the machine and never a writer. A writer reaped
    /// between the two asks ([`Self::asked`]) tells no start, so it
    /// hasn't ended to that ask; the next says it has where its number
    /// is free by then, or taken by a process that tells another start
    /// ([`runs_no_more`]).
    fn ended(&self, boot: Option<&str>) -> bool {
        if let (Some(written), Some(now)) = (self.boot_id.as_deref(), boot)
            && written != now
        {
            return true;
        }
        self.asked()
            .is_some_and(|(signal, now)| runs_no_more(signal, self.start_ticks, now.as_ref()))
    }
}

/// Reads `path` as `T`, or nothing when it is gone, half-written or not of
/// this kind; the mesh rewrites these files as it runs, so a file that
/// fails now is read again at its next change.
fn read<T: for<'de> Deserialize<'de>>(path: &Path) -> Option<T> {
    serde_json::from_slice(&read_plain(path).ok()?).ok()
}

/// The plain file at `path`, opened to be read, a link followed. It is
/// opened without waiting, so a FIFO in its place never holds the
/// reader for a writer, and anything but a plain file reads as garbled.
fn plain_at(path: &Path) -> io::Result<fs::File> {
    use rustix::fs::{Mode, OFlags};
    let file = fs::File::from(rustix::fs::open(
        path,
        OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC,
        Mode::empty(),
    )?);
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{} is no plain file", path.display()),
        ));
    }
    Ok(file)
}

/// What the plain file at `path` holds ([`plain_at`]).
fn read_plain(path: &Path) -> io::Result<Vec<u8>> {
    use io::Read as _;
    let mut file = plain_at(path)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// The mark of a time the plain file at `path` holds, if it holds one.
fn mark_in(path: &Path) -> Option<i64> {
    std::str::from_utf8(&read_plain(path).ok()?)
        .ok()?
        .trim()
        .parse()
        .ok()
}

/// What is kept of a presence whose file had `stamp`, from its `read`: its
/// body; no body until the stamp moves, when the file was refused for what
/// it is, as a fix to that moves the stamp; or nothing kept at all, so a
/// later pass reads it again, when it was gone since its stat or not read
/// for a cause that may pass, such as a want of descriptors.
fn kept_from(stamp: Stamp, read: io::Result<Option<Vec<u8>>>) -> Option<Kept> {
    match read {
        Ok(Some(bytes)) => Some(Kept {
            stamp,
            body: serde_json::from_slice(&bytes).ok().map(Arc::new),
            // Read by the store that keeps it, which counts each read.
            facts: None,
        }),
        Err(error) if fails_for_the_file(&error) => Some(Kept {
            stamp,
            body: None,
            facts: None,
        }),
        Ok(None) | Err(_) => None,
    }
}

/// Whether a read was refused for what the file is, so that only a change
/// to the file can mend it: as the store judges it from the file's own
/// stat (not plain, of two names, or too large), which its stamp holds.
/// Every other failure may pass with nothing about the file changed, as
/// descriptors or memory may run short for a while and as a policy that
/// refused this account the file may lift, so the file is tried again:
/// [`Folders::presence_tried`] says how soon, and for how long a reading
/// that met one comes up short.
fn fails_for_the_file(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::InvalidData
}

/// Reads the plain file `name` in the mesh's `folder` as `T`, or nothing
/// when it is gone, half-written, not of this kind, or not a plain file,
/// as a link put in its place isn't.
pub(super) fn read_in<T: for<'de> Deserialize<'de>>(folder: &Folder, name: &str) -> Option<T> {
    serde_json::from_slice(&folder.read(name).ok()??).ok()
}

/// The presence `name` in `folder`, as its [`Facts`] and the whole of what
/// it says, read once, where it reads as a presence and holds its
/// place ([`asked_for`]).
fn read_facts(folder: &Folder, name: &str) -> Option<(Facts, Value)> {
    let body = asked_for(folder, name)?;
    Some((Facts::deserialize(&body).ok()?, body))
}

/// What the presence file asked for as `name` in `folder` says,
/// where it holds a place: one that stands for no session
/// ([`stands_for_no_session`]) reads as none here as in the scan,
/// so a presence put under its name is written over it, and a mark,
/// a letting go or the node's own leases by that name meet none.
/// Every read of a presence by a name made of a session's id comes
/// through here, or asks the same of what it read itself, as
/// [`Folders::put_own_leases`] does.
fn asked_for(folder: &Folder, name: &str) -> Option<Value> {
    read_in::<Value>(folder, name).filter(|body| !stands_for_no_session(folder, name, body))
}

/// Whether `body`, read from the presence file `name` in `folder`,
/// stands for no session: it says a machine carries a session, and
/// `name` is not that session's own. The store finds a carried
/// presence again by its session's name alone, and writes one under
/// that name alone, so under another nothing would end it, and it
/// would hold the name it sits under against that name's own
/// session.
///
/// A name is its session's own letter for letter, or where the
/// folder, asked for the session's name, gives this very file
/// ([`another_file`]): a volume that folds letters' case answers
/// so, and then this is the file the store finds that session by.
/// A volume that folds none answers with another file or with
/// none. So the scan and each read by name answer alike of one
/// file, on either kind of volume.
///
/// The folder is looked at three times, the name, its session's
/// own and the name again, and never again after. The file is its
/// session's own where the look at the session's name gives the
/// very file, with the one link, that the look before it or the
/// look after it gave for the name; a look the folder fails gives
/// none. So a true presence written whole between two of the
/// looks, which a volume that folds case lets be asked for under
/// other letters, is still found by the other two. Where nothing
/// folds, the looks give one file for both names only where that
/// file came to stand under the other name between them: by a
/// rename, by a second name given it and its first taken away, or
/// by the one removed and the other made in its number. Each
/// takes the leave to write the session's own file. The words
/// then believed are those read before the looks, which no look
/// ties to the file found. A closed folder's looks are as they
/// were: each answers of the copy the node keeps of that name
/// where it keeps one.
///
/// Its `machine` and `session` are each a word; a session that is
/// no name the mesh gives has no file, so it stands for none under
/// any name. One that says no machine, or a null one, reads as this
/// machine's own session's and is not asked this, whatever its
/// name: a session's own harness names its file by its own rule,
/// turning each letter outside the plain letters, the digits and
/// the hyphen into an underscore, so such a file need not bear its
/// session letter for letter, and this rule must not come to ask
/// it. One that says no session reads as no presence already. In
/// a closed folder a file the node's account vouches for is asked
/// the like by its mark, letter for letter ([`presence_marked`]).
///
/// What a volume that folds case leaves as it was: a file whose
/// name ends in other letters than `.json`'s own is not listed by
/// the scan, and is found by its session's name all the same.
///
/// The one place this is asked, for the scan and for each read of
/// a presence by its name ([`asked_for`]).
fn stands_for_no_session(folder: &Folder, name: &str, body: &Value) -> bool {
    let carried = body.get(MACHINE).is_some_and(Value::is_string);
    let Some(session) = (body.get("session").and_then(Value::as_str)).filter(|_| carried) else {
        return false;
    };
    let Ok(of) = safe(session) else {
        return true;
    };
    let own = format!("{of}.json");
    if name == own {
        return false;
    }
    let first = folder.stamp(name);
    let that = folder.stamp(&own);
    another_file(first, that, folder.stamp(name))
}

/// Whether three looks at a folder say the file under a name is not
/// the one the folder gives for its session's own name: `first` and
/// `again`, the name's stamp before and after `own`, the stamp of
/// the session's own name.
///
/// It is the session's own where `own` is the very file, with the
/// one link, that `first` or `again` is. Anything else is another:
/// another file or none under either name, a second link, or a
/// look the folder fails, as it fails one at a link or a folder.
pub(super) fn another_file(
    first: io::Result<Option<Stamp>>,
    own: io::Result<Option<Stamp>>,
    again: io::Result<Option<Stamp>>,
) -> bool {
    let Some(own) = own.ok().flatten() else {
        return true;
    };
    let is_own = |look: io::Result<Option<Stamp>>| {
        (look.ok().flatten()).is_some_and(|this| this.same_file(&own))
    };
    !is_own(first) && !is_own(again)
}

/// Writes `body` as `name` in the mesh's `folder`, whole, over whatever had
/// the name, a link included, never through it.
fn write_in(folder: &Folder, name: &str, body: &Value) -> io::Result<()> {
    let bytes = serde_json::to_vec(body).map_err(io::Error::other)?;
    folder.write_whole(name, &bytes)
}

/// How long a far session's `at` may stand unwritten in its file while
/// nothing else it says moves, in milliseconds. What reads this store
/// while it runs reads the `at` last said all the same
/// ([`Folders::said_over`]), so only a store whose process is the
/// folder's reader keeps one unwritten: the node's own, never a
/// dialled link's or a command's ([`Folders::writing_each`]). The
/// file itself is read by the node's next run, until each machine
/// says its sessions again, and by this machine's sessions, whose
/// harness takes a starting session's last presence as its own
/// restart, and keeps its address, within ten minutes of that
/// presence's `at`: five leaves that reading half its room where the
/// file is one kept here of the session elsewhere.
const TICKS_FOR: i64 = 5 * 60 * 1000;

/// The time `at`, a presence's stamp, says, where it reads as one.
fn time_of(at: Option<&Value>) -> Option<jiff::Timestamp> {
    at.and_then(Value::as_str)?.parse().ok()
}

/// Whether `said`, a far session's presence as it would be written,
/// moves no more of `kept`, what its file holds, than its stamp: the
/// same in every other word, with the same `at` or one no earlier than
/// the file's and under [`TICKS_FOR`] after it. Where they differ and
/// either reads as no time it is more, and is written. Of 992
/// presences one machine's node wrote in a minute on 8 December, 464
/// were the size they had been, as one whose stamp alone moved is.
fn ticked(kept: &Value, said: &Value) -> bool {
    let (Some(kept), Some(said)) = (kept.as_object(), said.as_object()) else {
        return false;
    };
    let (was, now) = (kept.get("at"), said.get("at"));
    let on = |was: jiff::Timestamp, now: jiff::Timestamp| {
        now.as_millisecond().saturating_sub(was.as_millisecond())
    };
    let stamped = was == now
        || matches!(
            (time_of(was), time_of(now)),
            (Some(was), Some(now)) if now >= was && on(was, now) < TICKS_FOR
        );
    stamped
        && kept.len() == said.len()
        && (said.iter()).all(|(word, says)| word == "at" || kept.get(word) == Some(says))
}

/// The most a presence another end says may be, as written, in bytes:
/// a mebibyte, where one is a few kilobytes. It is far under what a
/// file of the mesh's is read to, 8 MiB, so nothing the node writes
/// into one kept, as an out of reach mark, brings it past that.
const PRESENCE_MOST: usize = 1 << 20;

/// Writes `body` as the presence `name` in the mesh's `presence`
/// folder as [`write_in`] does, unless it is more than
/// [`PRESENCE_MOST`]: one written past what a file of the mesh's is
/// read to would be read as no presence for as long as it stood,
/// leaving every reading short of a session ([`Made`]), which no
/// end's word of one may bring about. What was kept of the session
/// before stands.
fn write_presence(presence: &Folder, name: &str, body: &Value) -> io::Result<()> {
    let bytes = serde_json::to_vec(body).map_err(io::Error::other)?;
    if bytes.len() > PRESENCE_MOST {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("the presence {name:?} is more than the mebibyte one may be"),
        ));
    }
    presence.write_whole(name, &bytes)
}

/// Writes `body` as the presence `name` in the mesh's `presence` folder,
/// with an out of reach mark changed. The file's time is when a link last
/// said the session stands, which the mesh reads, so the rewrite keeps it;
/// a file gone since it was read is left gone.
fn rewrite_mark(presence: &Folder, name: &str, body: &Value) -> io::Result<()> {
    let Some(found) = presence.file(name)? else {
        return Ok(());
    };
    let vouched = found.metadata()?.modified()?;
    write_in(presence, name, body)?;
    presence.touch(name, vouched)
}

/// The folder the mesh moves the message `id` into once it is six hours
/// old, in the mesh's `messages`: `<YYYY-MM-DD>/`, by the UTC day its id
/// says it was sent on. Holds stay at the top until they end.
fn moved(messages: &Folder, id: &str) -> Option<Folder> {
    messages.folder(&day_of(sent_at(id)?)?).ok()
}

/// The name of each plain file in the mesh's `folder` that is a record.
fn records_in(folder: &Folder) -> impl Iterator<Item = String> {
    record_names(folder.names().unwrap_or_default())
}

/// The name of each plain file of `names`, a folder's listing, that is a
/// record.
fn record_names(names: Vec<(String, Kind)>) -> impl Iterator<Item = String> {
    names
        .into_iter()
        .filter(|(name, kind)| *kind == Kind::File && is_record_name(name))
        .map(|(name, _)| name)
}

/// Each presence of `kept` with what it says of its session, shared, not
/// copied, with what reads it.
fn read_of(kept: &BTreeMap<String, Kept>) -> Vec<(Arc<Value>, Option<Arc<Facts>>)> {
    kept.values()
        .filter_map(|one| Some((one.body.clone()?, one.facts.clone())))
        .collect()
}

/// A word of a far presence under way: the machine and `at` held of
/// it `before`, those it says `now`, and whether its `at` is the
/// `later` ([`Folders::saying`]).
struct Saying {
    before: Option<(String, Value)>,
    now: Option<(String, Value)>,
    later: bool,
}

/// A session another machine ran, as kept once let go here.
#[derive(Deserialize, serde::Serialize)]
struct Gone {
    /// When it was let go, in milliseconds since the epoch.
    at: i64,
    /// Its presence, as its machine last wrote it.
    presence: Value,
}

/// Now, in milliseconds since the epoch.
fn now() -> i64 {
    jiff::Timestamp::now().as_millisecond()
}

/// The file a way in's machine name is kept in, named by the way's hash,
/// as its words hold spaces and any character a program's name may.
fn way_file(way: &str) -> String {
    format!("{}.way", blake3::hash(way.as_bytes()).to_hex())
}

/// The names the way in whose file is at `path` keeps, the one said
/// last coming last: a list, or one name, as a way that keeps one is
/// written and a build that kept one wrote. What no machine can be
/// named by is left out, then only as many as a way keeps are read,
/// the last. No file, or one that holds neither, reads as none kept;
/// one that can't be read is an error that names the file, which a
/// hand mending it can't tell from the way's words.
fn ways_names(path: &Path) -> io::Result<Vec<String>> {
    let names = match read_plain(path) {
        Ok(body) => match serde_json::from_slice(&body) {
            Ok(Value::String(name)) => vec![Value::String(name)],
            Ok(Value::Array(names)) => names,
            _ => Vec::new(),
        },
        Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
        Err(error) => {
            let at = path.display().to_string();
            let named = error.to_string().contains(&at);
            return Err(if named {
                error
            } else {
                io::Error::new(error.kind(), format!("{at}: {error}"))
            });
        }
    };
    let mut names: Vec<String> = names
        .into_iter()
        .filter_map(|name| match name {
            Value::String(name) if safe(&name).is_ok() => Some(name),
            _ => None,
        })
        .collect();
    let over = names.len().saturating_sub(super::WAY_KEEPS_MOST);
    Ok(names.split_off(over))
}

/// The names each way in keeps, or why its file can't be read,
/// which says the file; none where no claim was ever kept, and
/// why where the claims can't be listed, or their listing fails
/// part-way, which says the folder.
fn ways(claims: &Path) -> io::Result<impl Iterator<Item = io::Result<Vec<String>>>> {
    let at = claims.to_path_buf();
    let unlisted =
        move |error: io::Error| io::Error::new(error.kind(), format!("{}: {error}", at.display()));
    let kept = match fs::read_dir(claims) {
        Ok(kept) => Some(kept),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(unlisted(error)),
    };
    Ok(kept
        .into_iter()
        .flatten()
        .map(move |entry| entry.map(|entry| entry.path()).map_err(&unlisted))
        .filter(|path| {
            (path.as_ref()).map_or(true, |path| path.extension().is_some_and(|it| it == "way"))
        })
        .map(|path| ways_names(&path?)))
}

/// Writes `body` to `dir/file` whole: staged under a name no other write
/// shares, then renamed into place.
fn write_whole(dir: &Path, file: &str, body: &Value) -> io::Result<()> {
    let staged = dir.join(format!(
        ".{file}.{}.{}.mycelium.tmp",
        std::process::id(),
        STAGED.fetch_add(1, Ordering::Relaxed)
    ));
    let written = serde_json::to_vec(body)
        .map_err(io::Error::other)
        .and_then(|bytes| fs::write(&staged, bytes))
        .and_then(|()| fs::rename(&staged, dir.join(file)));
    if written.is_err() {
        // A staged file left behind is only clutter, which the mesh's own
        // sweep clears; the write's own error is the one worth telling.
        let _ = fs::remove_file(&staged);
    }
    written
}

/// Writes `file`, a machine's sessions gone as `claims` holds them, to
/// the folder [`GONE_TOLD`] names beside them as well, where it names
/// one: where the claims are the node's account's alone, as a room's
/// are, a session reads from there which sessions elsewhere ended.
/// Each other machine's that the folder lacks, or holds a copy of that
/// is behind the claims', is written with it: a folder made anew, as
/// one a restart empties, holds them all once one session more is let
/// go, and a copy a failed write left short, or one of two writing at
/// once put back, is mended by the next. The folder is its maker's,
/// who says by
/// its mode who may read there, so none is made here; and it is
/// written in only while it is this account's and no other may write
/// in it, since what stands at a name there could else be another's.
///
/// # Errors
///
/// When the folder named can't be opened, another account may write
/// in it, the claims can't be listed, or a file can't be written: the
/// first such, naming its file, each other file tried all the same.
fn gone_told(claims: &Path, file: &str) -> io::Result<()> {
    use rustix::fs::{AtFlags, Mode, OFlags};
    let named = claims.join(GONE_TOLD);
    if fs::symlink_metadata(&named).is_err() {
        return Ok(());
    }
    let told = rustix::fs::open(
        &named,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
        Mode::empty(),
    )?;
    let found = rustix::fs::fstat(&told)?;
    if found.st_uid != rustix::process::geteuid().as_raw()
        || Mode::from_raw_mode(found.st_mode).intersects(Mode::WGRP | Mode::WOTH)
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "it isn't this account's alone to write in",
        ));
    }
    // Behind the claims': not there, of another size, or written
    // before it. A link at the name is never the size, so it is
    // written over.
    let behind = |name: &str| {
        let Ok(kept) = rustix::fs::stat(claims.join(name)) else {
            return true;
        };
        !rustix::fs::statat(&told, name, AtFlags::SYMLINK_NOFOLLOW).is_ok_and(|copy| {
            copy.st_size == kept.st_size
                && (copy.st_mtime, copy.st_mtime_nsec) >= (kept.st_mtime, kept.st_mtime_nsec)
        })
    };
    let mut first = Ok(());
    for name in fs::read_dir(claims)?
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.ends_with(GONE) && (name == file || behind(name)))
    {
        let written = read_plain(&claims.join(&name))
            .and_then(|bytes| write_told(&told, &name, &bytes))
            .map_err(|error| io::Error::new(error.kind(), format!("{name}: {error}")));
        if first.is_ok() {
            first = written;
        }
    }
    first
}

/// Writes `bytes` as `name` in the folder `told`, whole, for its group
/// to read whatever this process masks ([`GONE_TOLD_MODE`]): staged
/// under a name made new, so nothing there is written through, made
/// its account's alone and opened to its group after, then renamed
/// into place over whatever had the name, a link included, never
/// through it.
fn write_told(told: &std::os::fd::OwnedFd, name: &str, bytes: &[u8]) -> io::Result<()> {
    use io::Write as _;
    use rustix::fs::{AtFlags, Mode, OFlags};
    let staged = format!(
        ".{name}.{}.{}.mycelium.tmp",
        std::process::id(),
        STAGED.fetch_add(1, Ordering::Relaxed)
    );
    let written = rustix::fs::openat(
        told,
        staged.as_str(),
        OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::RUSR | Mode::WUSR,
    )
    // No mask is in the way of this, as one is of the mode a file is
    // made with.
    .and_then(|file| rustix::fs::fchmod(&file, Mode::from_raw_mode(GONE_TOLD_MODE)).map(|()| file))
    .map_err(io::Error::from)
    .and_then(|file| fs::File::from(file).write_all(bytes))
    .and_then(|()| {
        rustix::fs::renameat(told, staged.as_str(), told, name).map_err(io::Error::from)
    });
    if written.is_err() {
        // Left behind, a staged file there is swept by nothing.
        let _ = rustix::fs::unlinkat(told, staged.as_str(), AtFlags::empty());
    }
    written
}

/// `name` if it is safe as a file's name. The mesh's ids and sessions are
/// letters, digits, `-` and `_`, so anything else, a path above all, is
/// refused.
pub fn safe(name: &str) -> io::Result<&str> {
    let safe = !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'@'));
    if safe {
        Ok(name)
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{name:?} is not a mesh name: use letters, digits, -, _ and @"),
        ))
    }
}

/// `name` if a node can be told it as the name the machine that keeps
/// copies says ([`Store::copies_named`]): one a machine's record
/// is kept under ([`safe`]), of [`COPIES_NAME_MOST`] letters at most.
pub fn copies_name(name: &str) -> io::Result<&str> {
    if name.len() > COPIES_NAME_MOST {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "a name of {} letters is longer than the {COPIES_NAME_MOST} this name may be",
                name.len()
            ),
        ));
    }
    safe(name)
}

/// When a message was sent, from the milliseconds its id starts with.
pub(crate) fn sent_at(id: &str) -> Option<i64> {
    id.split('-').next()?.parse().ok()
}

/// The mesh's id `id` in its parts, where it is of the mesh's whole
/// shape, `<millis>-<from>-<pid>-<tail>`: when it was sent, in digits
/// alone with no zero before them, who by, which is all between that
/// and the process and isn't empty, the number of its process, one a
/// machine gives, and letters or digits after it. No harness or node
/// mints a signed number or a zero before a stamp, so one that holds
/// either is no id. The one reading of that shape: the node keeps a
/// worker's message only where its id is of it, and a tidy moves or
/// lets go of no other.
pub(crate) fn id_parts(id: &str) -> Option<(i64, &str, u32)> {
    let (rest, tail) = id.rsplit_once('-')?;
    let (rest, pid) = rest.rsplit_once('-')?;
    let (millis, from) = rest.split_once('-')?;
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    let lettered = !tail.is_empty() && tail.bytes().all(|byte| byte.is_ascii_alphanumeric());
    if !digits(millis) || !digits(pid) || from.is_empty() || !lettered {
        return None;
    }
    if millis.len() > 1 && millis.starts_with('0') {
        return None;
    }
    Some((millis.parse().ok()?, from, pid.parse().ok()?))
}

/// Whether message `id` was sent at or after `since`, as its id says; one
/// whose id says no time is taken as sent long ago.
pub(crate) fn sent_since(id: &str, since: i64) -> bool {
    sent_at(id).is_some_and(|at| at >= since)
}

/// The UTC day `at`, in milliseconds, falls on, as a day folder is named.
pub(super) fn day_of(at: i64) -> Option<String> {
    let at = jiff::Timestamp::from_millisecond(at).ok()?;
    Some(at.strftime("%Y-%m-%d").to_string())
}

/// Whether `name` is a day folder's, as the mesh names one.
pub(super) fn is_day(name: &str) -> bool {
    name.parse::<jiff::civil::Date>().is_ok()
}

/// The machine whose facts `path` holds, if it holds a machine's facts.
fn said(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    let machine = name.strip_suffix(SAID)?;
    (!machine.is_empty() && !machine.starts_with('.')).then(|| machine.to_owned())
}

/// The machine whose node's carries `path` holds, if it holds those.
fn told(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    let machine = name.strip_suffix(TOLD)?;
    (!machine.is_empty() && !machine.starts_with('.')).then(|| machine.to_owned())
}

/// Whether `path` names a record, not a read marker or a staged write.
fn is_record(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(is_record_name)
}

/// Whether `name` is a record's, not a read marker's or a staged write's.
pub(super) fn is_record_name(name: &str) -> bool {
    // Only this store names records, always in lower case, so a name
    // ending otherwise is no record of its.
    !name.starts_with('.')
        && name
            .strip_suffix(".json")
            .is_some_and(|stem| !stem.is_empty())
}

/// This boot's id, where the system has one (Linux and macOS), as
/// [`crate::facts::boot_id`] reads it: kept once read, since it can't
/// change under a process and each pass over the sessions asks it, and
/// asked again while it hasn't been, as a Mac's `sysctl` may not answer
/// under load.
#[must_use]
pub fn boot_id() -> Option<String> {
    static BOOT: OnceLock<String> = OnceLock::new();
    if let Some(id) = BOOT.get() {
        return Some(id.clone());
    }
    let id = crate::facts::boot_id()?;
    Some(BOOT.get_or_init(|| id).clone())
}

/// When this boot began, in milliseconds since the epoch, as the node's
/// standing reads it: kept once read, as [`boot_id`] is, and asked again
/// while it hasn't been.
#[must_use]
pub fn boot_began() -> Option<i64> {
    static BEGAN: OnceLock<i64> = OnceLock::new();
    if let Some(began) = BEGAN.get() {
        return Some(*began);
    }
    let began = crate::node::standing::began()?;
    Some(*BEGAN.get_or_init(|| began))
}

/// Whether a presence saying `body` is one a pi host here woke in this
/// machine's `boot`, which `began` at, whose own pi hasn't named itself
/// yet. The host writes it with no owner, listening, until that pi's
/// first publish, and parks it again if the start fails, so it stands
/// meanwhile: taken as ended, far ends told its senders it had ended for
/// the half minute its pi took to start on 30 November. One saying it
/// ended or parked doesn't stand, nor one woken in an earlier boot. One
/// naming no boot stands only if it was woken since `began`, as its `at`
/// says, so a wake no host finished never outlives the boot it was in;
/// where either is unknown it is taken as this boot's, as a park is.
#[must_use]
pub fn woken(body: &Value, boot: Option<&str>, began: Option<i64>) -> bool {
    let woke_since = || {
        let at = body
            .get("at")
            .and_then(Value::as_str)
            .and_then(|at| at.parse::<jiff::Timestamp>().ok());
        match (began, at) {
            (Some(began), Some(at)) => at.as_millisecond() >= began,
            _ => true,
        }
    };
    body.get("owner").is_none_or(Value::is_null)
        && body.get("hosted").is_some_and(Value::is_object)
        && body.get("ended").is_none_or(Value::is_null)
        && body.get("state").and_then(Value::as_str) != Some("parked")
        && match (boot, body.get("boot").and_then(Value::as_str)) {
            (Some(boot), Some(woke)) => boot == woke,
            (None, Some(_)) => true,
            (_, None) => woke_since(),
        }
}

/// Whether a presence's writer runs, by what the machine answered of
/// its number: `signal`, a null signal's answer; `now`, what it tells
/// of the process that has the number; and `written`, the start the
/// presence names. A refusal is the answer of another account's
/// process, the writer or one that took its number since, so it is
/// believed only where the start written still stands: with no start
/// to hold it to, any such process would stand in for a writer that
/// ended, for as long as it ran. A process that has exited stays a
/// zombie until its parent reaps it, which a signal still reaches; it
/// has ended all the same.
fn runs(signal: rustix::io::Result<()>, written: Option<u64>, now: Option<&Stat>) -> bool {
    if !number_held(signal) || now.is_some_and(|now| now.exited) {
        return false;
    }
    match (written, now) {
        (Some(written), Some(now)) => written == now.start_ticks,
        _ => signal.is_ok(),
    }
}

/// Whether a presence's writer is known to run no more, by the same
/// answers [`runs`] judges: none has its number, or the process that
/// has it started at another time than the one written. Neither a
/// refusal nor an exit not yet reaped is an end, and with no start
/// written or none told, only a free number is.
fn runs_no_more(signal: rustix::io::Result<()>, written: Option<u64>, now: Option<&Stat>) -> bool {
    !number_held(signal)
        || now
            .zip(written)
            .is_some_and(|(now, written)| now.start_ticks != written)
}

/// What `ask` tells of the process that has a number, asked only
/// where `signal` says one has it: nothing is asked of a number the
/// machine just said none has.
fn asked_while_held(
    signal: rustix::io::Result<()>,
    ask: impl FnOnce() -> Option<Stat>,
) -> Option<Stat> {
    if number_held(signal) { ask() } else { None }
}

/// What the system says of a process (Linux).
struct Stat {
    /// When it started, in clock ticks since boot.
    start_ticks: u64,
    /// Whether it has exited, though not yet been reaped.
    exited: bool,
}

/// What the system says of process `pid`, where it says (Linux).
fn stat(pid: i32) -> Option<Stat> {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    // The command's name, in parentheses, may hold spaces, so the fields
    // are counted from the last `)`: the state is the 3rd field, the 1st
    // after it, and the start time the 22nd, the 20th after it.
    let mut after = stat[stat.rfind(')')? + 1..].split_whitespace();
    let state = after.next()?;
    Some(Stat {
        exited: matches!(state, "Z" | "X"),
        start_ticks: after.nth(18)?.parse().ok()?,
    })
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serde_json::json;

    use super::*;

    /// How long a test waits for the system to tell of a change.
    const PATIENCE: Duration = Duration::from_secs(5);

    /// When process `pid` started, in clock ticks since boot (Linux).
    fn start_ticks(pid: i32) -> Option<u64> {
        stat(pid).map(|stat| stat.start_ticks)
    }

    fn store() -> (tempfile::TempDir, Folders) {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().expect("a temporary folder");
        // This account's alone to write in, whatever this run's mask:
        // one its group may write in is another kind of folder.
        let (mesh, claims) = (dir.path().join("mesh"), dir.path().join("claims"));
        let presence = mesh.join("presence");
        fs::create_dir_all(&presence).expect("the presence folder");
        fs::create_dir_all(&claims).expect("the claims");
        for own in [&presence, &mesh, &claims] {
            fs::set_permissions(own, fs::Permissions::from_mode(0o755)).expect("its own");
        }
        let folders = Folders::open(&mesh, &claims).expect("the folders open");
        (dir, folders)
    }

    /// Writes `body` over the presence of `session` in the `presence`
    /// folder as a session's harness does, staged and renamed in, so it
    /// is a new file whatever its length and the tick it lands in.
    fn write_over(presence: &Path, session: &str, body: &Value) {
        let staged = presence.join(format!(".{session}.json.tmp"));
        fs::write(&staged, body.to_string()).expect("staged");
        fs::rename(&staged, presence.join(format!("{session}.json"))).expect("written over");
    }

    fn me() -> Owner {
        let pid = std::process::id().cast_signed();
        Owner {
            pid,
            boot_id: boot_id(),
            start_ticks: start_ticks(pid),
        }
    }

    // A scan held mid-folder holds back no other reader of presence, as
    // the node's one thread reads it beside a judgement's scan.
    #[test]
    fn presence_is_read_while_another_scan_is_held() {
        let (_dir, folders) = store();
        let said = json!({"session": "s-wren", "title": "a wren's"});
        folders.put_own_presence("s-wren", &said).expect("kept");
        let (begun, begins) = std::sync::mpsc::channel();
        let (open, opens) = std::sync::mpsc::channel();
        *folders.scan_gate.lock().expect("the gate") = Some((begun, opens));
        let held = std::thread::spawn({
            let folders = folders.clone();
            move || folders.presences().len()
        });
        begins.recv_timeout(PATIENCE).expect("the scan begins");
        let (read, came) = std::sync::mpsc::channel();
        std::thread::spawn({
            let folders = folders.clone();
            move || {
                let _ = read.send(folders.presences().len());
            }
        });
        let answered = came.recv_timeout(PATIENCE);
        let _ = open.send(());
        assert_eq!(answered, Ok(1), "presence is read beside a held scan");
        assert_eq!(
            held.join().expect("the held scan ends"),
            1,
            "the held scan sees it too"
        );
    }

    #[test]
    fn the_node_holds_a_presence_as_its_own_only_where_none_other_stands() {
        let (dir, folders) = store();
        let presence = dir.path().join("mesh/presence");
        let said = json!({"session": "s-w", "machine": "tern", "title": "a worker's"});
        folders.put_own_presence("s-w", &said).expect("kept");
        let kept: Value =
            serde_json::from_slice(&fs::read(presence.join("s-w.json")).expect("its file"))
                .expect("JSON");
        assert_eq!(kept.get("machine"), None, "only a link says a machine");
        assert_eq!(kept["owner"]["pid"], json!(me().pid), "the node owns it");
        let standing = folders.presences();
        let held = standing
            .iter()
            .find(|p| p.session == "s-w")
            .expect("it stands");
        assert!(
            held.lives && held.elsewhere.is_none(),
            "a living session here"
        );
        assert!(
            folders
                .put_own_presence("s-x", &json!({"session": "s-w"}))
                .is_err(),
            "a presence of another session"
        );

        // A session another process here holds, living, or parked this boot.
        // The test's parent, which is of its account and outlives it.
        let parent = rustix::process::getppid().map_or(1, |pid| pid.as_raw_nonzero().get());
        let living = Owner {
            pid: parent,
            boot_id: boot_id(),
            start_ticks: start_ticks(parent),
        };
        let theirs = |state: Option<&str>, owner: &Owner| {
            json!({"session": "s-o", "state": state, "owner": {
                "pid": owner.pid, "bootId": owner.boot_id, "startTicks": owner.start_ticks,
            }})
        };
        fs::write(presence.join("s-o.json"), theirs(None, &living).to_string()).expect("written");
        let refused = folders.put_own_presence("s-o", &json!({"session": "s-o"}));
        assert!(refused.is_err(), "a living session of another process");
        folders
            .remove_own_presence("s-o")
            .expect("nothing to let go");
        assert!(presence.join("s-o.json").exists(), "another's is left");
        let gone = Owner {
            // Past any machine's highest process id, so never running.
            pid: 0x3fff_fff0,
            start_ticks: None,
            ..living
        };
        let parked = theirs(Some("parked"), &gone).to_string();
        fs::write(presence.join("s-o.json"), parked).expect("written");
        let refused = folders.put_own_presence("s-o", &json!({"session": "s-o"}));
        assert!(refused.is_err(), "a session parked to start again");
        fs::write(presence.join("s-o.json"), theirs(None, &gone).to_string()).expect("written");
        folders
            .put_own_presence("s-o", &json!({"session": "s-o"}))
            .expect("an ended session's id taken");

        // Another machine's session.
        folders
            .put_presence("s-t", "tern", &json!({"session": "s-t"}))
            .expect("a link keeps it");
        let refused = folders.put_own_presence("s-t", &json!({"session": "s-t"}));
        assert!(refused.is_err(), "another machine's session");

        folders.remove_own_presence("s-w").expect("let go");
        assert!(!presence.join("s-w.json").exists(), "its own is let go");
    }

    /// Lays a park of `s-p` as `file`, written by process `pid` in
    /// this boot, saying `more` over that.
    fn parked_at(file: &Path, pid: i32, more: &Value) {
        let mut body = json!({"session": "s-p", "state": "parked", "owner": {
            "pid": pid, "bootId": boot_id(), "startTicks": start_ticks(pid),
        }});
        for (name, said) in more.as_object().expect("fields") {
            body[name.as_str()] = said.clone();
        }
        fs::write(file, body.to_string()).expect("written");
    }

    // A presence that says its session parked in this boot stands
    // against every presence said of that session, so the node's own
    // of the program its hold wakes was refused wherever the process
    // that wrote the park is gone: a node that kept the presence of a
    // parked hold and started again could never take its session back
    // (read on 6 December 2026, before any node kept one). A wake is
    // the node's word alone, the hold of the process that connected,
    // so a presence naming the wake the park names is that program's.
    // This holds the store's rule alone, over a park written here by
    // hand: that a node which kept one and started again takes its
    // session back is proved through the worker, where one is kept.
    #[test]
    fn a_parked_presence_gives_way_to_the_program_its_wake_wakes() {
        let (dir, folders) = store();
        let file = dir.path().join("mesh/presence/s-p.json");
        let parent = rustix::process::getppid().map_or(1, |pid| pid.as_raw_nonzero().get());
        // Past any machine's highest process id, so never running.
        let gone = 0x3fff_fff0;
        let park = |pid: i32, more: Value| parked_at(&file, pid, &more);
        let woken = |wake: Option<&str>| {
            folders.put_own_presence("s-p", &json!({"session": "s-p", "wake": wake}))
        };
        // Refused as another's, which is what the node ends its hold on.
        let refused =
            |wake: Option<&str>| woken(wake).is_err_and(|error| crate::store::anothers(&error));
        let held = "/held/a.wake";
        park(gone, json!({"wake": held}));
        for other in [None, Some("/held/b.wake"), Some("")] {
            assert!(refused(other), "{other:?} took a parked presence");
        }
        park(gone, json!({}));
        assert!(refused(None), "a park naming no wake is given up");
        park(gone, json!({"wake": ""}));
        assert!(refused(Some("")), "an empty wake is none");
        park(parent, json!({"wake": held}));
        assert!(refused(Some(held)), "a park its writer still holds");
        // One naming no start is its writer's while any process has
        // its number, where the machine tells when each began too.
        let unstarted = json!({"pid": parent, "bootId": boot_id()});
        park(parent, json!({"wake": held, "owner": unstarted}));
        assert!(refused(Some(held)), "a park naming no start gave way");
        // And one naming no process has no writer to ask of.
        for none in [0, -1] {
            let nobody = json!({"pid": none, "bootId": boot_id()});
            park(gone, json!({"wake": held, "owner": nobody}));
            assert!(refused(Some(held)), "a park of no process ({none})");
        }
        park(parent, json!({"wake": held}));
        folders.ended(parent);
        assert!(refused(Some(held)), "a writer only said ended still runs");
        park(gone, json!({"wake": held, "machine": "tern"}));
        assert!(refused(Some(held)), "another machine's session");
        park(gone, json!({"wake": held, "owner": null}));
        assert!(refused(Some(held)), "a pi host's park, of no owner");
        let told = || {
            let said = crate::lines::said();
            let gave = |line: &&String| line.contains("gave way") && line.contains("s-p");
            said.iter().filter(gave).count()
        };
        assert_eq!(told(), 0, "a park that stands says nothing");

        let found = || folders.presences().into_iter().find(|p| p.session == "s-p");
        park(gone, json!({"wake": held}));
        let parked = found().expect("the park is read");
        assert!(!parked.lives, "a park whose writer is gone reads as living");
        let before = told();
        // One that isn't written takes nothing, and says nothing.
        let unread = json!({"session": "s-p", "wake": held, "state": 5});
        let failed = (folders.put_own_presence("s-p", &unread)).expect_err("unread");
        assert!(!crate::store::anothers(&failed), "one unread is no other's");
        assert_eq!(found().map(|p| p.lives), Some(false), "the park stays");
        // Nor one whose facts read and whose write then fails.
        let wide = json!({"session": "s-p", "wake": held, "title": "t".repeat(1 << 21)});
        (folders.put_own_presence("s-p", &wide)).expect_err("too large to write");
        let after = (told(), found().map(|p| p.lives));
        assert_eq!(
            after,
            (before, Some(false)),
            "a write that fails says nothing"
        );
        woken(Some(held)).expect("the program its wake wakes is the session");
        assert_eq!(told(), before + 1, "the log says once, as it gives way");
        woken(Some(held)).expect("its own, written again");
        assert_eq!(told(), before + 1, "and nothing of its own file");
        let read: Value =
            serde_json::from_slice(&fs::read(&file).expect("its file")).expect("JSON");
        assert_eq!(read["owner"]["pid"], json!(me().pid), "the node owns it");
        assert_eq!(read.get("state"), None, "and it says what was said");
        let taken = found().expect("it stands");
        assert!(taken.lives, "the session woken reads as ended");
        assert_eq!(taken.body["wake"], json!(held), "by the wake said");
        // A park laid over a presence the node holds is no wake's to
        // take: who says a presence then may be the park's own writer,
        // whose last words reach the node as it ends. It is refused as
        // any other, which ends the node's hold, and the program woken
        // after is the session.
        park(gone, json!({"wake": held}));
        let kept = refused(Some(held));
        assert!(kept, "a park over a session the node holds gave way");
        assert_eq!(told(), before + 1, "a park that stands says nothing");
        woken(Some(held)).expect("held no more, it is the woken program's");
        assert_eq!(told(), before + 2, "the log says so each time one does");
    }

    // Whether a park's writer runs is asked of the machine as the wake
    // is said, by the process alone: its number and when it began. A
    // verdict kept from a moment before would refuse a program woken
    // just after its writer ended. One that has exited and isn't
    // reaped yet is still ending, so what it said last, read by the
    // node as it ends, takes no park of its own; and one this account
    // may not signal may run still.
    #[test]
    fn a_parks_writer_is_asked_of_the_machine_as_its_wake_is_said() {
        let (dir, folders) = store();
        let file = dir.path().join("mesh/presence/s-p.json");
        let held = "/held/a.wake";
        let woken = |wake: Option<&str>| {
            folders.put_own_presence("s-p", &json!({"session": "s-p", "wake": wake}))
        };
        let refused =
            |wake: Option<&str>| woken(wake).is_err_and(|error| crate::store::anothers(&error));
        // A writer whose number another process took since is gone,
        // where the machine tells when each began, whether or not this
        // account may signal the one that took it.
        if let Some(began) = start_ticks(1) {
            let took = json!({"pid": 1, "bootId": boot_id(), "startTicks": began + 1});
            parked_at(&file, 1, &json!({"wake": held, "owner": took}));
            woken(Some(held)).expect("its number is another's now");
            folders.remove_own_presence("s-p").expect("let go");
        }
        // The first process runs. Where this account may not signal
        // it, as on any machine but inside a build's own sandbox, that
        // it can't be asked says nothing of whether it does.
        parked_at(&file, 1, &json!({"wake": held}));
        assert!(refused(Some(held)), "a writer that runs or can't be asked");

        // One read as living a moment ago, and ended since, is gone at
        // once: no verdict kept of it stands in the way.
        let found = || folders.presences().into_iter().find(|p| p.session == "s-p");
        let quiet = std::process::Stdio::null;
        let mut child = std::process::Command::new("sleep")
            .arg("30")
            .stdout(quiet())
            .stderr(quiet())
            .spawn()
            .expect("a child starts");
        let writer = child.id().cast_signed();
        // Named as it was while it ran, so each park is of the very
        // owner the verdict is kept of.
        let owner = json!({
            "pid": writer, "bootId": boot_id(), "startTicks": start_ticks(writer),
        });
        let park = |state: Value| {
            parked_at(
                &file,
                writer,
                &json!({"wake": held, "owner": owner, "state": state}),
            );
        };
        park(json!("parked"));
        let stood = found().is_some() && refused(Some(held));
        // One that never parked, read as its writer runs, stands by
        // the verdict kept of it.
        park(Value::Null);
        let read = found().is_some();
        let _ = child.kill();
        // Exited and not yet reaped, where the machine says which.
        let exited = || stat(writer).is_none_or(|now| now.exited);
        let until = Instant::now() + PATIENCE;
        while !exited() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(1));
        }
        let reached = exited();
        park(json!("parked"));
        let ending = refused(Some(held));
        park(Value::Null);
        let _ = child.wait();
        assert!(reached, "the writer never read as exited and unreaped");
        assert!(
            stood && read,
            "a park its writer still holds, read as it runs"
        );
        assert!(ending, "a writer not yet reaped gave its park up");
        assert!(refused(Some(held)), "one that says no park gave way");
        park(json!("parked"));
        woken(Some(held)).expect("its writer ended a moment ago");
    }

    // The fake keeps the same rule, or a test of the node over it
    // would trust what nothing held it to, as one of a carried
    // holding did before (our round on #915).
    #[test]
    fn the_fake_gives_a_parked_presence_way_by_the_same_rule() {
        use crate::store::memory::Memory;
        let held = "/held/a.wake";
        let park = |more: Value| {
            let mut body = json!({
                "session": "s-p", "state": "parked", "owner": {"pid": 1}, "wake": held,
            });
            for (name, said) in more.as_object().expect("fields") {
                body[name.as_str()] = said.clone();
            }
            body
        };
        let gone = |more: Value| {
            let fake = Memory::default();
            fake.start_here("s-p", park(more), false);
            fake
        };
        let woken = |fake: &Memory, wake: Option<&str>| {
            fake.put_own_presence("s-p", &json!({"session": "s-p", "wake": wake}))
        };
        let refused = |fake: &Memory, wake: Option<&str>| {
            woken(fake, wake).is_err_and(|error| crate::store::anothers(&error))
        };
        for other in [None, Some("/held/b.wake"), Some("")] {
            let took = !refused(&gone(json!({})), other);
            assert!(!took, "{other:?} took a parked presence");
        }
        let none = gone(json!({"wake": null}));
        assert!(refused(&none, None), "a park naming no wake is given up");
        let empty = gone(json!({"wake": ""}));
        assert!(refused(&empty, Some("")), "an empty wake is none");
        let living = Memory::default();
        living.start_here("s-p", park(json!({})), true);
        assert!(
            refused(&living, Some(held)),
            "a park its writer still holds"
        );
        living.ended(1);
        let stands = refused(&living, Some(held));
        assert!(stands, "a writer only said ended still runs");
        let far = Memory::default();
        // Held here by its living alone: the fake keeps no presence
        // of another machine's that doesn't live.
        far.start_elsewhere("s-p", "tern", park(json!({})));
        assert!(refused(&far, Some(held)), "another machine's session");
        let hosts = gone(json!({"owner": null}));
        assert!(refused(&hosts, Some(held)), "a pi host's park, of no owner");

        let fake = gone(json!({}));
        woken(&fake, Some(held)).expect("the program its wake wakes is the session");
        let taken = (fake.presences().into_iter()).find(|one| one.session == "s-p");
        let taken = taken.expect("it stands");
        assert!(taken.lives, "the session woken reads as ended");
        assert_eq!(taken.body["wake"], json!(held), "by the wake said");
        // Laid over a presence the node holds, a park is refused, and
        // the program woken after takes it.
        fake.start_here("s-p", park(json!({})), false);
        let kept = refused(&fake, Some(held));
        assert!(kept, "a park over a session the node holds gave way");
        woken(&fake, Some(held)).expect("held no more, it is the woken program's");
    }

    /// The words of each clause a park stands by, after whose its
    /// session is: spelled here and not read of the store, so two
    /// swapped there turn a test red.
    const NAMES_NO_WAKE: &str = "holds; its park names no hold that wakes it";
    const SAID_BELOW_NONE: &str =
        "holds; its park names a hold that wakes it, and this presence is said below none";
    const NAMES_ANOTHER_WAKE: &str =
        "holds; its park names another hold than the one this presence is said below";
    const NAMES_NO_PROCESS: &str =
        "holds; its park names no process that wrote it, of which nothing can be asked";
    const WRITER_NOT_ENDED: &str = "holds; the process that wrote its park hasn't ended, or \
                                    another has its number where no start reads";
    const OVER_A_HELD_PRESENCE: &str =
        "holds; its park was laid over a presence this node held of it";

    // A park that stood was refused as "a session the process N holds"
    // whichever clause kept it, naming a process that may be long gone:
    // nobody reading the node's log could tell a hold spelled another
    // way from a writer still ending (round 000035, F4 and F19). Each
    // clause says its own words, true of the state that made it, and
    // where two hold the first asked speaks (round 000039).
    #[test]
    fn a_park_that_stands_says_which_clause_kept_it() {
        let (dir, folders) = store();
        let file = dir.path().join("mesh/presence/s-p.json");
        let parent = rustix::process::getppid().map_or(1, |pid| pid.as_raw_nonzero().get());
        // Past any machine's highest process id, so never running.
        let gone = 0x3fff_fff0;
        let (held, other) = ("/held/a.wake", "/held/b.wake");
        let said = |wake: Option<&str>| json!({"session": "s-p", "wake": wake});
        let why = |refused: io::Result<()>| refused.expect_err("refused").to_string();
        let woken = |wake: Option<&str>| why(folders.put_own_presence("s-p", &said(wake)));
        let nobody = |pid: i32| {
            let owner = json!({"pid": pid, "bootId": boot_id()});
            json!({"wake": held, "owner": owner})
        };
        // The wake a park names is asked first, then the wake said,
        // then its writer.
        for (writer, park, wake, clause) in [
            (gone, json!({}), Some(held), NAMES_NO_WAKE),
            (parent, json!({}), Some(other), NAMES_NO_WAKE),
            (gone, json!({"wake": held}), Some(other), NAMES_ANOTHER_WAKE),
            (
                parent,
                json!({"wake": held}),
                Some(other),
                NAMES_ANOTHER_WAKE,
            ),
            (gone, json!({"wake": held}), None, SAID_BELOW_NONE),
            (gone, json!({"wake": held}), Some(""), SAID_BELOW_NONE),
            (parent, json!({"wake": held}), Some(held), WRITER_NOT_ENDED),
            (gone, nobody(0), Some(held), NAMES_NO_PROCESS),
            (gone, nobody(-1), Some(held), NAMES_NO_PROCESS),
            (gone, nobody(0), Some(other), NAMES_ANOTHER_WAKE),
            // Said below none: the park's own wake still speaks first,
            // and its writer last (round 000042).
            (gone, json!({}), None, NAMES_NO_WAKE),
            (gone, json!({"wake": ""}), Some(held), NAMES_NO_WAKE),
            (parent, json!({"wake": held}), None, SAID_BELOW_NONE),
            (gone, nobody(0), None, SAID_BELOW_NONE),
        ] {
            parked_at(&file, writer, &park);
            let refused = woken(wake);
            assert!(refused.ends_with(clause), "{park} {wake:?}: {refused}");
        }
        // One that is no park, another machine's or a pi host's says
        // whose it is alone, whatever wake it names: none takes it.
        for wake in [json!(held), json!(other), Value::Null] {
            for (more, whose) in [
                (
                    json!({"state": "idle"}),
                    format!("the process {parent} holds"),
                ),
                (
                    json!({"machine": "tern"}),
                    "the machine \"tern\" holds".to_owned(),
                ),
                (json!({"owner": null}), "a pi host here holds".to_owned()),
            ] {
                let mut park = more;
                park["wake"] = wake.clone();
                parked_at(&file, parent, &park);
                let refused = woken(Some(held));
                assert!(refused.ends_with(&whose), "{park}: {refused}");
            }
        }
        // Laid over a presence the node holds, a park says its own
        // clause, and that it was laid over one only where it would
        // give way else; one that is no park says whose it is alone.
        for (writer, park, wake, clause) in [
            (gone, json!({"wake": held}), held, OVER_A_HELD_PRESENCE),
            (gone, json!({"wake": held}), other, NAMES_ANOTHER_WAKE),
            (gone, json!({}), held, NAMES_NO_WAKE),
            (parent, json!({"wake": held}), held, WRITER_NOT_ENDED),
            (parent, json!({"state": "idle"}), held, "holds"),
        ] {
            parked_at(&file, gone, &json!({"wake": held}));
            (folders.put_own_presence("s-p", &said(Some(held)))).expect("it gives way");
            parked_at(&file, writer, &park);
            let refused = woken(Some(wake));
            assert!(
                refused.ends_with(clause),
                "over one held, {park}: {refused}"
            );
        }
        an_earlier_boots_park_bars_none_in_either();
    }

    /// Council 000058 (F11): a park of an earlier boot stands for
    /// none, in the folders and in the fake, so it bars no presence
    /// said of its session, below another hold or below none. A
    /// machine that names no boot takes every park as this boot's,
    /// so there is none to lay.
    fn an_earlier_boots_park_bars_none_in_either() {
        if boot_id().is_none() {
            eprintln!("skipped: this machine names no boot");
            return;
        }
        let owner = json!({"pid": 0x3fff_fff0, "bootId": "an-earlier-boot"});
        for wake in [Some("/held/b.wake"), None] {
            let said = json!({"session": "s-p", "wake": wake});
            let (dir, folders) = store();
            let file = dir.path().join("mesh/presence/s-p.json");
            let before = json!({"wake": "/held/a.wake", "owner": owner});
            parked_at(&file, 0x3fff_fff0, &before);
            let put = folders.put_own_presence("s-p", &said);
            assert!(put.is_ok(), "the folders, said below {wake:?}: {put:?}");
            let fake = crate::store::memory::Memory::default();
            fake.start_here("s-p", fake_park(&json!({"owner": owner})), false);
            let put = fake.put_own_presence("s-p", &said);
            assert!(put.is_ok(), "the fake, said below {wake:?}: {put:?}");
        }
    }

    /// A park of `s-p` in the fake, naming process 1 and the wake
    /// `/held/a.wake`, saying `more` over that.
    fn fake_park(more: &Value) -> Value {
        let mut body = json!({
            "session": "s-p", "state": "parked", "owner": {"pid": 1}, "wake": "/held/a.wake",
        });
        for (name, said) in more.as_object().expect("fields") {
            body[name.as_str()] = said.clone();
        }
        body
    }

    /// Why the fake `store` refuses the node's own presence of `s-p`,
    /// said below the hold `wake` wakes.
    fn fake_refuses(store: &crate::store::memory::Memory, wake: Option<&str>) -> String {
        let said = json!({"session": "s-p", "wake": wake});
        let refused = store.put_own_presence("s-p", &said);
        refused.expect_err("refused").to_string()
    }

    // The fake says the same words of each clause, by the same order.
    // And it held no writer that neither lives nor has ended, which
    // the folders hold a park for, so no test over it could reach that
    // refusal (round 000035, F21); nor could one start its node again
    // (F10).
    #[test]
    fn the_fake_says_which_clause_kept_a_park_as_the_folders_do() {
        use crate::store::memory::Memory;
        let (held, other) = ("/held/a.wake", "/held/b.wake");
        let fake = Memory::default();
        let nobody = |pid: i32| json!({"owner": {"pid": pid}});
        for (lives, more, wake, clause) in [
            (false, json!({"wake": null}), Some(held), NAMES_NO_WAKE),
            (true, json!({"wake": null}), Some(other), NAMES_NO_WAKE),
            (false, json!({}), Some(other), NAMES_ANOTHER_WAKE),
            (true, json!({}), Some(other), NAMES_ANOTHER_WAKE),
            (false, json!({}), None, SAID_BELOW_NONE),
            (false, json!({}), Some(""), SAID_BELOW_NONE),
            (true, json!({}), Some(held), WRITER_NOT_ENDED),
            (false, nobody(0), Some(held), NAMES_NO_PROCESS),
            (false, nobody(-1), Some(held), NAMES_NO_PROCESS),
            (false, nobody(0), Some(other), NAMES_ANOTHER_WAKE),
            (false, json!({"wake": null}), None, NAMES_NO_WAKE),
            (false, json!({"wake": ""}), Some(held), NAMES_NO_WAKE),
            (true, json!({}), None, SAID_BELOW_NONE),
            (false, nobody(0), None, SAID_BELOW_NONE),
        ] {
            fake.start_here("s-p", fake_park(&more), lives);
            let refused = fake_refuses(&fake, wake);
            assert!(refused.ends_with(clause), "{more} {wake:?}: {refused}");
        }
        // One that is no park, another machine's or a pi host's says
        // no clause, whatever wake it names.
        for wake in [json!(held), json!(other), Value::Null] {
            fake.start_here(
                "s-p",
                fake_park(&json!({"wake": wake, "state": "idle"})),
                true,
            );
            let living = fake_refuses(&fake, Some(held));
            fake.start_elsewhere("s-p", "tern", fake_park(&json!({"wake": wake})));
            let far = fake_refuses(&fake, Some(held));
            fake.start_here(
                "s-p",
                fake_park(&json!({"wake": wake, "owner": null})),
                false,
            );
            let hosts = fake_refuses(&fake, Some(held));
            for whose in [living, far, hosts] {
                assert!(whose.ends_with("holds"), "{wake}: {whose}");
            }
        }
        // A writer that lives no more and hasn't ended: one unreaped,
        // or one this account may not signal. It is asked after both
        // wakes, by its number as the folders ask the machine: once
        // it ends the park gives way, as does one another process
        // laid, and one the same process laid again stands.
        for reaped in [true, false] {
            let ending = Memory::default();
            ending.start_here("s-p", fake_park(&json!({})), false);
            ending.leave_writer_ending("s-p");
            let unreaped = fake_refuses(&ending, Some(held));
            assert!(unreaped.ends_with(WRITER_NOT_ENDED), "{unreaped}");
            let below = fake_refuses(&ending, Some(other));
            assert!(below.ends_with(NAMES_ANOTHER_WAKE), "{below}");
            if reaped {
                ending.let_writer_end("s-p");
            } else {
                ending.start_here("s-p", fake_park(&json!({})), false);
                let again = fake_refuses(&ending, Some(held));
                assert!(again.ends_with(WRITER_NOT_ENDED), "{again}");
                let another = json!({"owner": {"pid": 2}});
                ending.start_here("s-p", fake_park(&another), false);
            }
            let said = json!({"session": "s-p", "wake": held});
            (ending.put_own_presence("s-p", &said)).expect("its writer ended");
        }
        // An owner the folders couldn't read is no presence to them,
        // so nothing of it stands, whatever wake is said.
        for unread in [json!({}), json!({"pid": "7"}), json!({"pid": 1_i64 << 31})] {
            fake.start_here("s-p", fake_park(&json!({"owner": unread})), true);
            let said = json!({"session": "s-p", "wake": other});
            (fake.put_own_presence("s-p", &said)).expect("nothing read stands");
        }
        the_fake_started_again_keeps_what_another_wrote();
    }

    /// A node started again holds nothing, and what it wrote reads as
    /// the word of a process that ended: its own park gives way to the
    /// wake it names, and to no other. What another wrote over a
    /// presence it held stands as its writer left it, and says its
    /// own clause before that it was laid over one.
    fn the_fake_started_again_keeps_what_another_wrote() {
        use crate::store::memory::Memory;
        let (held, other) = ("/held/a.wake", "/held/b.wake");
        let own = json!({"session": "s-p", "state": "parked", "wake": held});
        let holding = || {
            let fake = Memory::default();
            fake.put_own_presence("s-p", &own).expect("its own");
            fake
        };
        let again = holding();
        again.start_node_again();
        let read = (again.presences().into_iter()).find(|one| one.session == "s-p");
        assert_eq!(read.map(|one| one.lives), Some(false), "its writer ended");
        let said = json!({"session": "s-p", "wake": held});
        (again.put_own_presence("s-p", &said)).expect("the woken program's");
        // A refusal ends what the node held, so another node shows it.
        let another = holding();
        another.start_node_again();
        let another = fake_refuses(&another, Some(other));
        assert!(another.ends_with(NAMES_ANOTHER_WAKE), "{another}");
        for (lives, more, wake, clause) in [
            (false, json!({}), held, OVER_A_HELD_PRESENCE),
            (false, json!({}), other, NAMES_ANOTHER_WAKE),
            (false, json!({"wake": null}), held, NAMES_NO_WAKE),
            (true, json!({}), held, WRITER_NOT_ENDED),
            (true, json!({"state": "idle"}), held, "holds"),
        ] {
            let over = holding();
            over.start_here("s-p", fake_park(&more), lives);
            let refused = fake_refuses(&over, Some(wake));
            assert!(
                refused.ends_with(clause),
                "over one held, {more}: {refused}"
            );
        }
        // A writer still ending speaks before a park laid over one held.
        let over = holding();
        over.start_here("s-p", fake_park(&json!({})), false);
        over.leave_writer_ending("s-p");
        let refused = fake_refuses(&over, Some(held));
        assert!(refused.ends_with(WRITER_NOT_ENDED), "ending: {refused}");
        // Which processes were said ended is forgotten with the node
        // that heard it, as each opening of the folders starts with none.
        let heard = holding();
        let living = json!({"state": "idle", "owner": {"pid": 7}});
        heard.start_here("s-p", fake_park(&living), true);
        heard.ended(7);
        heard.start_node_again();
        let refused = fake_refuses(&heard, Some(held));
        assert!(refused.ends_with("holds"), "said ended once: {refused}");
        for (lives, more, clause) in [
            (true, json!({}), WRITER_NOT_ENDED),
            (true, json!({"state": "idle"}), "holds"),
            (false, json!({"owner": null}), "holds"),
        ] {
            let laid = holding();
            laid.start_here("s-p", fake_park(&more), lives);
            laid.start_node_again();
            let refused = fake_refuses(&laid, Some(held));
            assert!(
                refused.ends_with(clause),
                "started again, {more}: {refused}"
            );
        }
        // Another machine's, though its writer has this process's number.
        let far = holding();
        let numbered = json!({"owner": {"pid": std::process::id()}});
        far.start_elsewhere("s-p", "tern", fake_park(&numbered));
        far.start_node_again();
        let read = (far.presences().into_iter()).find(|one| one.session == "s-p");
        let read = read.map(|one| (one.lives, one.elsewhere));
        assert_eq!(read, Some((true, Some("tern".to_owned()))), "tern's still");
        let refused = fake_refuses(&far, Some(held));
        assert!(refused.ends_with("holds"), "and no node's own: {refused}");
    }

    // On a machine whose sessions run fenced, a session's harness writes
    // its presence file into this folder before it tells the node, which
    // then writes its own over it. The harness names its own process as
    // its fence numbers it, which is no process the node sees, so read
    // between the two the session was ended, and told so to every link.
    #[test]
    fn a_session_the_node_holds_isnt_ended_by_a_file_written_over_its_presence() {
        let (dir, folders) = store();
        let presence = dir.path().join("mesh/presence");
        let said = json!({"session": "s-w", "title": "a worker's"});
        folders.put_own_presence("s-w", &said).expect("kept");
        let found = || folders.presences().into_iter().find(|p| p.session == "s-w");
        let held = found().expect("it stands");
        let over = json!({"session": "s-w", "title": "its harness's", "owner": {
            // Past any machine's highest process id, so never running.
            "pid": 0x3fff_fff0, "bootId": boot_id(), "startTicks": 7,
        }});
        write_over(&presence, "s-w", &over);
        let read = found().expect("it still stands");
        assert!(read.lives, "a session the node holds reads as ended");
        assert_eq!(read.body, held.body, "it is read as the node wrote it");

        // Once the node lets it go, the file is read as it stands.
        folders.remove_own_presence("s-w").expect("let go");
        let left = found().expect("another's file is left");
        assert!(!left.lives, "a session the node let go still lives");
        assert_eq!(left.body["title"], json!("its harness's"));
    }

    // The node lets go of a session whose file another wrote last, as a
    // harness does a moment before each of the node's writes: the file
    // stays, so no change to it follows, and the session ends for every
    // reader of the store all the same.
    #[tokio::test]
    async fn a_session_let_go_under_a_file_written_over_it_is_told_at_once() {
        let (dir, store) = store();
        let presence = dir.path().join("mesh/presence");
        let said = json!({"session": "s-w", "title": "a worker's"});
        store.put_own_presence("s-w", &said).expect("kept");
        let over = json!({"session": "s-w", "title": "its harness's", "owner": {
            // Past any machine's highest process id, so never running.
            "pid": 0x3fff_fff0, "bootId": boot_id(), "startTicks": 7,
        }});
        write_over(&presence, "s-w", &over);
        // Watched only from here, so the write over it is no change told.
        let mut changes = store.changes().expect("the store tells its changes");
        let lives = || store.presences().iter().any(|one| one.lives);
        assert!(lives(), "a session the node holds reads as ended");

        store.remove_own_presence("s-w").expect("let go");
        assert!(!lives(), "a session let go lives on in a reading kept");
        assert_eq!(
            changes.changes.try_recv(),
            Ok(Change::Presence),
            "its end is told to the store's reader at once"
        );
    }

    // The node's own stands in only for a file that stands for no
    // session. One whose owner runs here, one parked and another
    // machine's are each read as they are, and the node's is read again
    // once a file that stands for none is over it, as each write a
    // harness makes is.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_file_that_stands_over_a_session_the_node_holds_is_read_as_it_is() {
        let (dir, folders) = store();
        let presence = dir.path().join("mesh/presence");
        let said = json!({"session": "s-w", "title": "a worker's"});
        folders.put_own_presence("s-w", &said).expect("kept");
        let over = |body: &Value| {
            write_over(&presence, "s-w", body);
            let read = folders.presences().into_iter().find(|p| p.session == "s-w");
            read.expect("it stands")
        };
        // Past any machine's highest process id, so never running.
        let gone = json!({"pid": 0x3fff_fff0, "bootId": boot_id(), "startTicks": 7});

        let mut child = std::process::Command::new("sleep")
            .arg("30")
            .spawn()
            .expect("a child starts");
        let pid = child.id().cast_signed();
        let living = over(
            &json!({"session": "s-w", "title": "a living process's", "owner": {
                "pid": pid, "bootId": boot_id(), "startTicks": start_ticks(pid),
            }}),
        );
        let _ = child.kill();
        let _ = child.wait();
        assert!(living.lives, "a session whose process runs has ended");
        assert_eq!(living.body["title"], json!("a living process's"));

        let parked = over(&json!({
            "session": "s-w", "title": "a parked one's", "state": "parked", "owner": gone,
        }));
        assert!(!parked.lives, "a parked session lives");
        assert_eq!(parked.body["title"], json!("a parked one's"));

        let far = over(&json!({"session": "s-w", "title": "tern's", "machine": "tern"}));
        assert_eq!(far.elsewhere.as_deref(), Some("tern"), "another machine's");
        assert_eq!(far.body["title"], json!("tern's"));

        // As a pi host writes a session it woke, before its pi names
        // itself.
        let woken = over(&json!({
            "session": "s-w", "title": "a woken one's", "state": "listening",
            "boot": boot_id(), "at": jiff::Timestamp::now().to_string(),
            "hosted": {"host": "lent", "conversation": "s-w"},
        }));
        assert_eq!(woken.body["title"], json!("a woken one's"));

        let again = over(&json!({"session": "s-w", "title": "its harness's", "owner": gone}));
        assert!(again.lives, "a session the node holds reads as ended");
        assert_eq!(again.body["title"], json!("a worker's"));

        // Each presence the node writes is the one that stands in next.
        let next = json!({"session": "s-w", "title": "a worker's next"});
        folders.put_own_presence("s-w", &next).expect("kept again");
        let later = over(&json!({"session": "s-w", "title": "its harness's next", "owner": gone}));
        assert!(later.lives, "a session the node holds reads as ended");
        assert_eq!(later.body["title"], json!("a worker's next"));
    }

    // Refused a put because another process holds the session's file,
    // the node kept the presence it wrote before, and that came back into
    // the reading, unjudged, the moment the other's file stood no more,
    // with names another session may have taken in between.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_session_the_node_was_refused_is_read_by_its_file_alone() {
        let (dir, folders) = store();
        let presence = dir.path().join("mesh/presence");
        let said = json!({"session": "s-w", "title": "a worker's"});
        folders.put_own_presence("s-w", &said).expect("kept");
        let over = |body: &Value| {
            write_over(&presence, "s-w", body);
            let read = folders.presences().into_iter().find(|p| p.session == "s-w");
            read.expect("it stands")
        };
        let harness = json!({"session": "s-w", "title": "its harness's", "owner": {
            // Past any machine's highest process id, so never running.
            "pid": 0x3fff_fff0, "bootId": boot_id(), "startTicks": 7,
        }});
        assert!(
            over(&harness).lives,
            "a session the node holds reads as ended"
        );

        let mut child = std::process::Command::new("sleep")
            .arg("30")
            .spawn()
            .expect("a child starts");
        let pid = child.id().cast_signed();
        over(
            &json!({"session": "s-w", "title": "a living process's", "owner": {
                "pid": pid, "bootId": boot_id(), "startTicks": start_ticks(pid),
            }}),
        );
        let next = json!({"session": "s-w", "title": "a worker's next"});
        let refused = folders.put_own_presence("s-w", &next);
        let _ = child.kill();
        let _ = child.wait();
        assert_eq!(
            refused.map_err(|error| error.kind()),
            Err(io::ErrorKind::PermissionDenied),
            "the node wrote over a session another process holds"
        );

        let left = over(&harness);
        assert!(
            !left.lives,
            "what the node kept before it was refused lives"
        );
        assert_eq!(left.body["title"], json!("its harness's"));
    }

    // Judged by the file alone, a session the node holds was any other
    // machine's to take while its harness's file stood over it: that
    // machine's presence was written, and stood, so the node's next was
    // refused as another machine's session.
    #[test]
    fn a_session_the_node_holds_is_no_other_machines_under_a_file_written_over_it() {
        let (dir, folders) = store();
        let presence = dir.path().join("mesh/presence");
        let said = json!({"session": "s-w", "title": "a worker's"});
        folders.put_own_presence("s-w", &said).expect("kept");
        let over = json!({"session": "s-w", "title": "its harness's", "owner": {
            // Past any machine's highest process id, so never running.
            "pid": 0x3fff_fff0, "bootId": boot_id(), "startTicks": 7,
        }});
        write_over(&presence, "s-w", &over);

        let far = json!({"session": "s-w", "title": "tern's"});
        let taken = folders.put_presence("s-w", "tern", &far);
        assert_eq!(
            taken.map_err(|error| error.kind()),
            Err(io::ErrorKind::PermissionDenied),
            "another machine took a session the node holds"
        );
        let found = || folders.presences().into_iter().find(|p| p.session == "s-w");
        let read = found().expect("it still stands");
        assert_eq!(read.elsewhere, None, "it is this machine's still");
        assert_eq!(read.body["title"], json!("a worker's"));
        folders
            .put_own_presence("s-w", &said)
            .expect("the node's next");

        // Once the node lets it go, what is left is ended, and any
        // machine's to take.
        write_over(&presence, "s-w", &over);
        folders.remove_own_presence("s-w").expect("let go");
        folders.put_presence("s-w", "tern", &far).expect("taken");
        let read = found().expect("it stands");
        assert_eq!(read.elsewhere.as_deref(), Some("tern"));
    }

    /// What a node tells a room of `session`, living on `relayed`
    /// through another of its links: a stub.
    fn stub(session: &str, relayed: &str) -> Value {
        json!({"session": session, "addresses": [], "groups": [], "relayedFrom": relayed})
    }

    /// The presence `store` holds of `session`, if it holds one.
    fn held_of(store: &impl Store, session: &str) -> Option<Presence> {
        let mut held = store.presences().into_iter();
        held.find(|presence| presence.session == session)
    }

    /// Whether `store` holds leases of `session`'s as `machine`'s.
    fn leases_of(store: &impl Store, session: &str, machine: &str) -> bool {
        let held = store.holdings();
        held.iter()
            .any(|one| one["session"] == json!(session) && one["machine"] == json!(machine))
    }

    /// How `store` takes `said`, kestrel's word of `session`: kept, or
    /// the kind of refusal and its words.
    fn kestrel_says(
        store: &impl Store,
        session: &str,
        said: &Value,
    ) -> Result<(), (io::ErrorKind, String)> {
        let put = store.put_presence(session, "kestrel", said);
        put.map_err(|error| (error.kind(), error.to_string()))
    }

    // Two rooms link each other, and their home tells each of the other's
    // sessions. Whichever came first stood: where it was home's stub, the
    // room's own word of its session was refused as not that room's to
    // say, and the room was reached only through home for as long as
    // home's link stood.
    #[test]
    fn a_machines_own_word_takes_the_place_of_a_stub_of_its_session() {
        let (_dir, folders) = store();
        own_word_takes_its_stubs_place(&folders);
        own_word_takes_its_stubs_place(&crate::store::memory::Memory::default());
    }

    /// Keeps kestrel's stub of tern's session in `store` with a lease,
    /// then tern's own word of it, and checks whose stands and what
    /// became of the lease.
    fn own_word_takes_its_stubs_place(store: &impl Store) {
        let told = stub("s-t", "tern");
        assert_eq!(
            kestrel_says(store, "s-t", &told),
            Ok(()),
            "the stub is kept"
        );
        assert_eq!(
            kestrel_says(store, "s-t", &told),
            Ok(()),
            "and kept again, as over kestrel's next link"
        );
        // A node tells a stub as holding no lease. One that came with
        // some is held as any machine's is, until the stub goes.
        store
            .put_leases("s-t", "kestrel", &[json!({"name": "told with a stub"})])
            .expect("held as kestrel's");
        let own = json!({"session": "s-t", "title": "tern's own"});
        assert_eq!(
            store
                .put_presence("s-t", "osprey", &own)
                .map_err(|error| error.kind()),
            Err(io::ErrorKind::PermissionDenied),
            "a machine the stub doesn't name took its session"
        );
        assert!(
            leases_of(store, "s-t", "kestrel"),
            "a word refused let go of what the stub's teller held"
        );

        store
            .put_presence("s-t", "tern", &own)
            .expect("tern speaks for the session a stub says is tern's");
        let read = held_of(store, "s-t").expect("it stands");
        assert_eq!(read.elsewhere.as_deref(), Some("tern"));
        assert_eq!(read.body["title"], json!("tern's own"));
        assert_eq!(read.body.get("relayedFrom"), None, "no stub is left of it");
        // The stub's leases go with the stub, so tern's are kept.
        assert!(
            !leases_of(store, "s-t", "kestrel"),
            "what the stub's teller held outlived the stub"
        );
        store
            .put_leases("s-t", "tern", &[json!({"name": "tern's own"})])
            .expect("tern's leases are kept with its word");
        assert!(leases_of(store, "s-t", "tern"));
        assert!(
            store
                .put_leases("s-t", "kestrel", &[json!({"name": "again"})])
                .is_err(),
            "the stub's teller took the leases of a session tern speaks for"
        );
        store.remove_presence("s-t", "tern").expect("it ends");
        assert!(
            held_of(store, "s-t").is_none(),
            "tern's word of its end left a record standing"
        );
    }

    // The same two links the other way round: the room's own word came
    // first, so home's stub of its session was refused at each link open
    // in the words a session taken by a stranger is, and the log said so
    // each time, 2,628 lines on one room of nothing wrong.
    #[test]
    fn a_stub_waits_behind_the_word_of_the_machine_it_names() {
        let (_dir, folders) = store();
        stub_waits_behind_its_machines_word(&folders);
        stub_waits_behind_its_machines_word(&crate::store::memory::Memory::default());
    }

    /// Keeps tern's own word of its session in `store` with a lease,
    /// then puts kestrel's stub of it, tern in reach and out of it, and
    /// checks that tern's stands until tern's goes.
    fn stub_waits_behind_its_machines_word(store: &impl Store) {
        let denied = io::ErrorKind::PermissionDenied;
        let own = json!({"session": "s-t", "title": "tern's own"});
        store.put_presence("s-t", "tern", &own).expect("kept");
        store
            .put_leases("s-t", "tern", &[json!({"name": "tests"})])
            .expect("its lease is kept");
        let put = |relayed: &str| kestrel_says(store, "s-t", &stub("s-t", relayed));
        let waits = put("tern").expect_err("a stub took the place of its machine's own word");
        let anothers = put("osprey").expect_err("a stub naming another machine took it");
        assert_eq!((waits.0, anothers.0), (denied, denied));
        assert_ne!(
            waits.1, anothers.1,
            "a stub that waits behind its machine's word is refused in the words one \
             naming another machine is"
        );

        // Out of reach, tern's word is still the one that stands: the
        // stub waits until that word is let go.
        store
            .mark_unreachable("s-t", "tern", 1_000, None, i64::MAX)
            .expect("marked out of reach");
        assert_eq!(
            put("tern"),
            Err(waits.clone()),
            "a stub took the place of a word out of reach"
        );
        let stands = held_of(store, "s-t").expect("it stands");
        assert_eq!(stands.elsewhere.as_deref(), Some("tern"));
        assert_eq!(stands.unreachable_since, Some(1_000));
        assert!(leases_of(store, "s-t", "tern"), "with the lease it holds");

        store.remove_presence("s-t", "tern").expect("let go");
        assert_eq!(
            put("tern"),
            Ok(()),
            "the stub lands once tern's word is let go"
        );
        let read = held_of(store, "s-t").expect("it stands");
        assert_eq!(read.elsewhere.as_deref(), Some("kestrel"));
        assert_eq!(read.body["relayedFrom"], json!("tern"));
    }

    // The hold was judged only where a file of the session read, so with
    // its file half-written, or gone, another machine's presence was
    // written over a session the node holds, and the node's next refused.
    #[test]
    fn a_session_the_node_holds_is_no_other_machines_though_no_file_of_it_reads() {
        let (dir, folders) = store();
        let presence = dir.path().join("mesh/presence");
        let said = json!({"session": "s-w", "title": "a worker's"});
        folders.put_own_presence("s-w", &said).expect("kept");
        let far = json!({"session": "s-w", "title": "tern's"});
        let taken = || {
            let taken = folders.put_presence("s-w", "tern", &far);
            taken.map_err(|error| error.kind())
        };

        fs::write(presence.join("s-w.json"), "{\"session\": \"s-w\", \"ti").expect("half-written");
        assert_eq!(
            taken(),
            Err(io::ErrorKind::PermissionDenied),
            "another machine took a session the node holds, its file half-written"
        );
        fs::remove_file(presence.join("s-w.json")).expect("gone");
        assert_eq!(
            taken(),
            Err(io::ErrorKind::PermissionDenied),
            "another machine took a session the node holds, its file gone"
        );
        folders
            .put_own_presence("s-w", &said)
            .expect("the node's next");

        // Our round on the change (F28): the one way past the refusal
        // had no test while the node holds the session. A file naming
        // that machine stands over it, as a link running apart from the
        // node writes one, and that machine says it again.
        let theirs = json!({"session": "s-w", "machine": "tern", "title": "tern's"});
        write_over(&presence, "s-w", &theirs);
        assert_eq!(
            taken(),
            Ok(()),
            "the machine a held session's file names can't say it again"
        );
        folders
            .put_own_presence("s-w", &said)
            .expect_err("the node kept a session another machine's file stands over");
        fs::remove_file(presence.join("s-w.json")).expect("gone");
        folders
            .put_own_presence("s-w", &said)
            .expect("the node's next once that machine's is gone");

        // Once the node lets it go, it is any machine's to take.
        folders.remove_own_presence("s-w").expect("let go");
        assert_eq!(taken(), Ok(()), "a session let go is still held");
    }

    // A presence whose facts don't read was written all the same, and
    // read as no session, so a session the node holds was gone from the
    // reading until its next. Refused, it says nothing of whose the
    // session is, so the one kept before it stands, and stands in.
    #[test]
    fn a_presence_refused_for_facts_that_dont_read_leaves_the_one_before_standing_in() {
        let (dir, folders) = store();
        let presence = dir.path().join("mesh/presence");
        let said = json!({"session": "s-w", "title": "a worker's"});
        folders.put_own_presence("s-w", &said).expect("kept");
        let unread = json!({"session": "s-w", "title": "its next", "state": 7});
        let refused = folders.put_own_presence("s-w", &unread);
        assert_eq!(
            refused.map_err(|error| error.kind()),
            Err(io::ErrorKind::InvalidData),
            "the node wrote a presence that reads as no session"
        );
        let found = || folders.presences().into_iter().find(|p| p.session == "s-w");
        let read = found().expect("the one before it stands");
        assert_eq!(read.body["title"], json!("a worker's"));

        let over = json!({"session": "s-w", "title": "its harness's", "owner": {
            // Past any machine's highest process id, so never running.
            "pid": 0x3fff_fff0, "bootId": boot_id(), "startTicks": 7,
        }});
        write_over(&presence, "s-w", &over);
        let read = found().expect("it still stands");
        assert!(read.lives, "a session the node holds reads as ended");
        assert_eq!(read.body["title"], json!("a worker's"));
    }

    #[test]
    fn a_presence_is_read_again_only_once_its_file_changes_and_forgotten_once_gone() {
        let (dir, folders) = store();
        let presence = dir.path().join("mesh/presence");
        let write = |name: &str, body: &Value| {
            let staged = presence.join(format!(".{name}.tmp"));
            fs::write(&staged, body.to_string()).expect("written");
            fs::rename(&staged, presence.join(name)).expect("renamed into place");
        };
        let titles = |folders: &Folders| -> Vec<String> {
            let mut titles: Vec<String> = folders
                .presence_bodies()
                .iter()
                .filter_map(|body| body["title"].as_str().map(str::to_owned))
                .collect();
            titles.sort();
            titles
        };
        write("s-one.json", &json!({"session": "s-one", "title": "one"}));
        write("s-two.json", &json!({"session": "s-two", "title": "two"}));
        assert_eq!(titles(&folders), ["one", "two"], "each read");
        // Each pass over the sessions reads them all, so one unchanged is
        // the same reading shared, never copied again.
        let (first, again) = (folders.presence_bodies(), folders.presence_bodies());
        assert!(
            first
                .iter()
                .zip(&again)
                .all(|(one, two)| Arc::ptr_eq(one, two)),
            "an unchanged presence is shared, not copied"
        );
        // Written whole again, as a session rewrites its own.
        write(
            "s-one.json",
            &json!({"session": "s-one", "title": "one again"}),
        );
        assert_eq!(
            titles(&folders),
            ["one again", "two"],
            "the changed one read again"
        );
        // Written in place, its length changing.
        fs::write(
            presence.join("s-two.json"),
            json!({"session": "s-two", "title": "two, longer"}).to_string(),
        )
        .expect("written in place");
        assert_eq!(
            titles(&folders),
            ["one again", "two, longer"],
            "one written in place too"
        );
        fs::remove_file(presence.join("s-one.json")).expect("gone");
        assert_eq!(titles(&folders), ["two, longer"], "one gone, forgotten");
        assert_eq!(
            folders.kept.lock().map_or(0, |kept| kept.len()),
            1,
            "only what stands is kept"
        );
    }

    /// Lays `body` as the presence file `name` under `presence`, staged
    /// and renamed into place as the mesh writes its own: another file
    /// each time, so its stamp moves whatever it holds.
    fn laid_whole(presence: &Path, name: &str, body: &Value) {
        let staged = presence.join(format!(".{name}.tmp"));
        fs::write(&staged, body.to_string()).expect("written");
        fs::rename(&staged, presence.join(name)).expect("renamed into place");
    }

    /// Whether `one` and `two`, each a reading of one presence alone, are
    /// the same reading shared: its body and what it says of its session.
    fn one_reading(one: &Records, two: &Records) -> bool {
        let shared = |one: &Option<Arc<Facts>>, two: &Option<Arc<Facts>>| {
            (one.as_ref().zip(two.as_ref())).is_some_and(|(one, two)| Arc::ptr_eq(one, two))
        };
        matches!(
            (one.read.as_slice(), two.read.as_slice()),
            ([one], [two]) if Arc::ptr_eq(&one.0, &two.0) && shared(&one.1, &two.1)
        )
    }

    // A presence laid again as it stood, as a harness writes its own
    // whole at a beat that moved nothing, is the reading it was: what
    // reads the store knows one that didn't move by its reading being
    // the same one, and walks each body that is another whole to find
    // out whether it moved.
    #[test]
    fn a_presence_laid_again_as_it_stood_is_the_reading_it_was() {
        let (dir, folders) = store();
        let presence = dir.path().join("mesh/presence");
        let body = json!({"session": "s-one", "title": "one", "at": "2026-12-08T11:00:00Z"});
        laid_whole(&presence, "s-one.json", &body);
        let first = folders.presence_records();
        assert!(first.read[0].1.is_some(), "it says a session");
        let parsed = folders.facts_parsed();
        laid_whole(&presence, "s-one.json", &body);
        let again = folders.presence_records();
        assert!(
            one_reading(&first, &again),
            "laid again as it stood, it is read as another"
        );
        assert_eq!(
            folders.facts_parsed(),
            parsed,
            "and what it says of its session is read from it again"
        );
    }

    // A far session's presence said again as it was, as a link says each
    // it carries when it is made again, moves its file's time and no
    // more: it is the reading it was, the `at` its machine last said
    // still over what is written.
    #[test]
    fn a_far_presence_said_again_as_it_was_is_the_reading_it_was() {
        let (_dir, store) = store();
        let put = |at: &str| {
            let says = json!({"session": "there", "at": at, "step": "a"});
            (store.put_presence("there", "kestrel", &says)).expect("its machine's word is kept");
        };
        let file = store.presence().join("there.json");
        put("2026-12-08T11:00:00Z");
        put("2026-12-08T11:01:00Z");
        let first = store.presence_records();
        let said = json!("2026-12-08T11:01:00Z");
        assert_eq!(first.read[0].0["at"], said, "read as its machine said it");
        age(&file);
        put("2026-12-08T11:01:00Z");
        assert_ne!(
            time(&file),
            Some(aged()),
            "said again, its file's time moved"
        );
        let again = store.presence_records();
        assert_eq!(again.read[0].0["at"], said, "and still read as said");
        assert!(
            one_reading(&first, &again),
            "said again as it was, it is read as another"
        );
    }

    // The stamp kept of a presence laid again as it stood is the file's
    // new one: kept as it was, every reading after would open the file
    // to find it the same.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_presence_laid_again_as_it_stood_is_opened_for_it_once() {
        use notify::Watcher as _;

        let (dir, folders) = store();
        let presence = dir.path().join("mesh/presence");
        let body = json!({"session": "s-one", "title": "one"});
        laid_whole(&presence, "s-one.json", &body);
        let first = folders.presence_records();
        let (tell, heard) = std::sync::mpsc::channel();
        // Every kind of event, opens included, unlike the store's own.
        let mut watch = notify::RecommendedWatcher::new(
            move |event: notify::Result<notify::Event>| {
                if let Ok(event) = event {
                    let _ = tell.send(event);
                }
            },
            notify::Config::default(),
        )
        .expect("a watcher");
        watch
            .watch(&presence, RecursiveMode::NonRecursive)
            .expect("the folder is watched");
        laid_whole(&presence, "s-one.json", &body);
        opened_until(&heard, &presence.join("laid-mark"));
        let again = folders.presence_records();
        let opened = opened_until(&heard, &presence.join("again-mark"));
        assert_eq!(opened, [presence.join("s-one.json")], "opened as it moved");
        assert!(one_reading(&first, &again), "the reading it was");
        let third = folders.presence_records();
        let opened = opened_until(&heard, &presence.join("third-mark"));
        assert!(opened.is_empty(), "unmoved since, yet opened: {opened:?}");
        assert!(one_reading(&first, &third), "and the reading it was still");
    }

    // A presence laid again with one byte another is read anew, its
    // body and what it says of its session both: only one that stood
    // as it was is the reading it was.
    #[test]
    fn a_presence_laid_again_one_byte_other_is_read_anew() {
        let (dir, folders) = store();
        let presence = dir.path().join("mesh/presence");
        let body = json!({"session": "s-one", "title": "one"});
        laid_whole(&presence, "s-one.json", &body);
        let first = folders.presence_records();
        let parsed = folders.facts_parsed();
        let other = json!({"session": "s-one", "title": "onf"});
        laid_whole(&presence, "s-one.json", &other);
        let again = folders.presence_records();
        assert!(
            !one_reading(&first, &again),
            "another, it is read as it was"
        );
        assert!(
            !Arc::ptr_eq(&first.read[0].0, &again.read[0].0),
            "its body is another"
        );
        assert_eq!(again.read[0].0["title"], json!("onf"), "the one laid");
        assert_eq!(
            folders.facts_parsed(),
            parsed + 1,
            "and what it says of its session is read from it"
        );
    }

    // Nothing is kept of a presence whose file is gone: laid again as
    // it stood, it is read from its file as one never seen is.
    #[test]
    fn nothing_is_kept_of_a_presence_whose_file_is_gone() {
        let (dir, folders) = store();
        let presence = dir.path().join("mesh/presence");
        let body = json!({"session": "s-one", "title": "one"});
        laid_whole(&presence, "s-one.json", &body);
        let first = folders.presence_records();
        let was = Arc::downgrade(&first.read[0].0);
        drop(first);
        assert!(was.upgrade().is_some(), "kept while its file stands");
        fs::remove_file(presence.join("s-one.json")).expect("taken away");
        assert!(
            folders.presence_records().read.is_empty(),
            "gone, none is read"
        );
        assert!(was.upgrade().is_none(), "gone, yet its reading is kept");
        let parsed = folders.facts_parsed();
        laid_whole(&presence, "s-one.json", &body);
        let again = folders.presence_records();
        assert_eq!(
            again.read[0].0["title"],
            json!("one"),
            "laid again, it is read"
        );
        assert_eq!(folders.facts_parsed(), parsed + 1, "from its file");
    }

    /// The presence files a watch that hears opens heard opened, up to the
    /// making of `mark`, which is made once what is asked of has run, so
    /// everything it could have said has been said before the mark.
    #[cfg(target_os = "linux")]
    fn opened_until(heard: &std::sync::mpsc::Receiver<notify::Event>, mark: &Path) -> Vec<PathBuf> {
        const PATIENCE: Duration = Duration::from_secs(30);
        fs::write(mark, "").expect("the mark made");
        let mut opened = Vec::new();
        while let Ok(event) = heard.recv_timeout(PATIENCE) {
            if matches!(event.kind, EventKind::Create(_)) && event.paths.iter().any(|p| p == mark) {
                return opened;
            }
            if matches!(
                event.kind,
                EventKind::Access(notify::event::AccessKind::Open(_))
            ) {
                opened.extend(event.paths.into_iter().filter(|path| is_record(path)));
            }
        }
        panic!("the mark {mark:?} was never heard");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn an_unchanged_presence_is_judged_without_opening_its_file() {
        use notify::Watcher as _;

        let (dir, folders) = store();
        let presence = dir.path().join("mesh/presence");
        for name in ["s-one", "s-two"] {
            fs::write(
                presence.join(format!("{name}.json")),
                json!({"session": name, "title": "first"}).to_string(),
            )
            .expect("written");
        }
        let (tell, heard) = std::sync::mpsc::channel();
        // Every kind of event, opens included, unlike the store's own.
        let mut watch = notify::RecommendedWatcher::new(
            move |event: notify::Result<notify::Event>| {
                if let Ok(event) = event {
                    let _ = tell.send(event);
                }
            },
            notify::Config::default(),
        )
        .expect("a watcher");
        watch
            .watch(&presence, RecursiveMode::NonRecursive)
            .expect("the folder is watched");

        assert_eq!(folders.presence_bodies().len(), 2, "both read");
        let first = opened_until(&heard, &presence.join("first-mark"));
        assert_eq!(first.len(), 2, "the first reading opens each: {first:?}");

        assert_eq!(folders.presence_bodies().len(), 2, "both read again");
        let again = opened_until(&heard, &presence.join("second-mark"));
        assert!(again.is_empty(), "unchanged, yet opened: {again:?}");

        let one = presence.join("s-one.json");
        fs::write(
            &one,
            json!({"session": "s-one", "title": "again, longer"}).to_string(),
        )
        .expect("written in place");
        // The write's own open is heard before this mark, so only what
        // the reading opens comes after it.
        opened_until(&heard, &presence.join("written-mark"));
        assert_eq!(folders.presence_bodies().len(), 2, "both read once more");
        let third = opened_until(&heard, &presence.join("third-mark"));
        assert_eq!(third, [one], "only the changed file is opened");
        // Nothing counts opens past here, and the probe writes below would
        // otherwise pile their events up unread.
        drop(watch);

        // Rewritten in place at its length, its time put back as a mark's
        // rewrite puts it, only the file's change time moves; it is read
        // again all the same.
        let two = presence.join("s-two.json");
        let probe = presence.join("tick-probe");
        let written = fs::metadata(&two)
            .and_then(|found| found.modified())
            .expect("its time");
        past_change_of(&two, &probe);
        fs::write(
            &two,
            json!({"session": "s-two", "title": "again"}).to_string(),
        )
        .expect("rewritten at its length");
        fs::File::options()
            .write(true)
            .open(&two)
            .and_then(|file| file.set_modified(written))
            .expect("its time put back");
        let titles: Vec<Value> = folders
            .presence_bodies()
            .iter()
            .filter(|body| body["session"] == "s-two")
            .map(|body| body["title"].clone())
            .collect();
        assert_eq!(titles, [json!("again")], "read again by its change time");

        // Root reads past a mode, so only another account can see a file
        // made unreadable drop out; the rewrite above pins the change time
        // for both.
        if rustix::process::geteuid().is_root() {
            return;
        }
        past_change_of(&two, &probe);
        let mut mode = fs::metadata(&two).expect("its mode").permissions();
        std::os::unix::fs::PermissionsExt::set_mode(&mut mode, 0o000);
        fs::set_permissions(&two, mode.clone()).expect("made unreadable");
        assert_eq!(
            folders.presence_bodies().len(),
            1,
            "a file made unreadable drops out"
        );
        assert!(
            folders.presence_records().whole,
            "of a reading that is whole"
        );
        std::os::unix::fs::PermissionsExt::set_mode(&mut mode, 0o644);
        fs::set_permissions(&two, mode).expect("made readable again");
        let titles: Vec<Value> = folders
            .presence_bodies()
            .iter()
            .filter(|body| body["session"] == "s-two")
            .map(|body| body["title"].clone())
            .collect();
        assert_eq!(titles, [json!("again")], "a file made readable is read");
    }

    #[test]
    fn only_a_refusal_for_what_the_file_is_waits_for_it_to_change() {
        let (dir, folders) = store();
        let presence = dir.path().join("mesh/presence");
        let folder = folders.folder("presence").expect("the folder");
        fs::write(presence.join("named.json"), "{}").expect("written");
        fs::hard_link(presence.join("named.json"), presence.join("again.json"))
            .expect("a second name");
        // Past the largest file the mesh reads, 8 MiB.
        fs::write(presence.join("large.json"), vec![b' '; 9 << 20]).expect("written");
        fs::write(presence.join("plain.json"), r#"{"session":"s"}"#).expect("written");
        let stamp = folder.stamp("plain.json").expect("stamped").expect("there");
        let read = kept_from(stamp, folder.read("plain.json")).expect("kept");
        assert_eq!(read.body.as_deref(), Some(&json!({"session": "s"})));
        for name in ["named.json", "large.json"] {
            let refused = kept_from(stamp, folder.read(name));
            assert!(
                refused.is_some_and(|one| one.body.is_none()),
                "{name} is kept unread until its stamp moves"
            );
        }
        // As the read path's own failures arrive, through rustix. A file
        // this account may not open may open with nothing about it
        // changed, as where an access policy refused it, so it is tried
        // again as the rest are, though at a slow pace from the first.
        for passing in [
            rustix::io::Errno::ACCESS,
            rustix::io::Errno::PERM,
            rustix::io::Errno::MFILE,
            rustix::io::Errno::NFILE,
            rustix::io::Errno::NOMEM,
            rustix::io::Errno::INTR,
            rustix::io::Errno::IO,
            rustix::io::Errno::STALE,
        ] {
            assert!(
                kept_from(stamp, Err(io::Error::from(passing))).is_none(),
                "{passing} may pass, so it is tried again"
            );
        }
    }

    /// Returns once the file system's clock has ticked past `file`'s last
    /// change, by writing `probe` until its own change time is later, so a
    /// change made next moves `file`'s change time however coarse that
    /// clock is. Each write reads the clock afresh, so no sleep is needed.
    #[cfg(target_os = "linux")]
    fn past_change_of(file: &Path, probe: &Path) {
        use std::os::unix::fs::MetadataExt;
        const TRIES: u32 = 1_000_000;
        let changed = |path: &Path| {
            let found = fs::metadata(path).expect("its stat");
            (found.ctime(), found.ctime_nsec())
        };
        let last = changed(file);
        for tried in 0..TRIES {
            fs::write(probe, tried.to_string()).expect("the probe written");
            if changed(probe) > last {
                return;
            }
        }
        panic!("the clock never passed {file:?}'s change");
    }

    #[test]
    fn this_process_lives_and_one_from_another_boot_does_not() {
        assert!(
            me().lives(boot_id().as_deref()),
            "this test's own process should live"
        );
        let rebooted = Owner {
            boot_id: Some("another boot".to_owned()),
            ..me()
        };
        assert!(
            !rebooted.lives(Some("this boot")),
            "a presence from another boot has ended"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_process_that_started_at_another_time_is_another_process() {
        // A child started now must have started no earlier than this test,
        // whatever field is read, and its pid with this test's start time
        // names a process that has gone.
        let mut child = std::process::Command::new("sleep")
            .arg("5")
            .spawn()
            .expect("a child starts");
        let pid = child.id().cast_signed();
        let started = start_ticks(pid).expect("the child has a start time");
        let mine = me().start_ticks.expect("this process has a start time");
        assert!(
            started >= mine,
            "the child started after this test: {started} < {mine}"
        );
        let reused = Owner {
            pid,
            boot_id: boot_id(),
            start_ticks: Some(started + 1),
        };
        let lives = reused.lives(boot_id().as_deref());
        // The child is only needed while its pid is judged.
        let _ = child.kill();
        let _ = child.wait();
        assert!(!lives, "a pid reused by a later process has ended");
    }

    // That a process can't be signalled says nothing of whether it
    // runs: it is another account's, as a room's seat is to the room's
    // node. The machine's first process is one this account may not
    // signal anywhere but inside a build's own sandbox, where the
    // signal reaches it and this passes either way.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_process_this_account_may_not_signal_lives_while_its_start_stands() {
        let boot = boot_id();
        let first = Owner {
            pid: 1,
            boot_id: boot.clone(),
            start_ticks: start_ticks(1),
        };
        assert!(
            process_exists(1),
            "the first process's number is held, signalled or not, so an end said \
             of it is kept until it is free"
        );
        let Some(began) = first.start_ticks else {
            // A machine that hides another account's processes tells no
            // start of its first, so nothing here can say it lives: what
            // is judged there is laid in the table below, which no
            // machine's answers bound.
            return;
        };
        assert!(
            first.lives(boot.as_deref()),
            "the machine's first process runs, signalled or not"
        );
        let another = Owner {
            start_ticks: Some(began + 1),
            ..first
        };
        assert!(
            !another.lives(boot.as_deref()),
            "one that began at another time has ended, whether or not the \
             process that took its number may be signalled"
        );
    }

    // A number below one names a group of processes to the machine,
    // which answers a signal for it as it does for a process: this
    // process's own group is there for as long as the test runs, and
    // -1 is every process the account may signal. No presence's
    // writer has such a number.
    #[test]
    fn a_number_that_is_a_group_of_processes_is_no_living_writer() {
        let boot = boot_id();
        let own_group = -rustix::process::getpgrp().as_raw_nonzero().get();
        for pid in [0, -1, -0x3fff_fff0, own_group] {
            let group = Owner {
                pid,
                boot_id: boot.clone(),
                start_ticks: None,
            };
            assert!(
                !group.lives(boot.as_deref()),
                "{pid} is no process, so none of that number lives"
            );
            assert!(!process_exists(pid), "and no process holds {pid}");
        }
    }

    /// What the machine tells of a process that runs and started at
    /// `start_ticks`.
    const fn running_since(start_ticks: u64) -> Stat {
        Stat {
            start_ticks,
            exited: false,
        }
    }

    /// What the machine tells of a process that started at
    /// `start_ticks` and has exited, though it isn't reaped yet.
    const fn exited_since(start_ticks: u64) -> Stat {
        Stat {
            start_ticks,
            exited: true,
        }
    }

    // The one asking a life and an end are judged by, of numbers the
    // machine answers the same inside a build's sandbox as on a room:
    // this process, which the signal reaches and whose start is told,
    // a child reaped, whose number none has, and a group's number, of
    // which nothing is asked.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_writer_is_asked_of_the_machine_by_signal_and_then_by_start() {
        use rustix::io::Errno;
        let named = |pid| Owner {
            pid,
            boot_id: None,
            start_ticks: None,
        };
        let mine = Owner::mine();
        let (signal, now) = mine.asked().expect("this process is asked of");
        assert_eq!(signal, Ok(()), "the signal reaches this process");
        assert_eq!(
            now.map(|now| (Some(now.start_ticks), now.exited)),
            Some((mine.start_ticks, false)),
            "and the machine tells its start"
        );
        let mut child = std::process::Command::new("true")
            .spawn()
            .expect("a child starts");
        let gone = named(child.id().cast_signed());
        child.wait().expect("the child is reaped");
        let (signal, now) = gone.asked().expect("a number is asked of");
        assert_eq!(signal, Err(Errno::SRCH), "none has a reaped child's number");
        assert!(now.is_none(), "so nothing is told of it");
        assert!(named(0).asked().is_none(), "nothing is asked of a group");
        assert!(named(-1).asked().is_none(), "nor of every process");
    }

    // The judgement apart from the asking, so every answer a machine
    // gives is laid here, inside a build's sandbox and on a Mac as
    // on a room: no test can make another account's process to be
    // refused by.
    #[test]
    fn a_refusal_is_believed_only_by_the_start_that_stands() {
        use rustix::io::Errno;
        let at = |ticks| Some(running_since(ticks));
        let dead = || Some(exited_since(7));
        let (refused, none, wrote) = (Err(Errno::PERM), Err(Errno::SRCH), Some(7));
        let row = |signal, written, now: Option<Stat>, lives, why: &str| {
            assert_eq!(runs(signal, written, now.as_ref()), lives, "{why}");
        };
        // Refused: another account's process has the number.
        row(refused, wrote, at(7), true, "refused, its start stands");
        row(refused, wrote, at(8), false, "refused by one that took it");
        row(refused, wrote, dead(), false, "refused, exited, not reaped");
        row(refused, wrote, None, false, "refused, nothing told of it");
        row(refused, None, at(7), false, "refused, no start written");
        row(refused, None, None, false, "refused, no start at all");
        // No process has the number: nothing is asked of it after, so
        // a writer gone is judged by the second row where it wrote a
        // start and by the third where it wrote none. The first is
        // what only a start read apart from its signal would give.
        row(none, wrote, at(7), false, "none has it, a start told");
        row(none, wrote, None, false, "none has it, a start written");
        row(none, None, None, false, "none has it, no start at all");
        // The signal reached one.
        row(Ok(()), wrote, at(7), true, "reached, its start stands");
        row(Ok(()), wrote, at(8), false, "reached, begun another time");
        row(Ok(()), wrote, dead(), false, "reached, exited");
        row(Ok(()), wrote, None, true, "reached, no start told: a Mac");
        row(Ok(()), None, None, true, "reached, no start at all");
        row(Ok(()), None, at(7), true, "reached, no start written");
        row(Ok(()), None, dead(), false, "reached, none written, exited");
    }

    // An end is judged apart from the asking as a life is, so a
    // refusal is laid here though the first process refuses nothing
    // inside a build's sandbox: it ends no writer, and neither does an
    // exit not yet reaped, which is still ending.
    #[test]
    fn an_end_is_known_by_a_free_number_or_another_start() {
        use rustix::io::Errno;
        let at = |ticks| Some(running_since(ticks));
        let dead = |ticks| Some(exited_since(ticks));
        let (refused, none, wrote) = (Err(Errno::PERM), Err(Errno::SRCH), Some(7));
        let row = |signal, written, now: Option<Stat>, ended, why: &str| {
            assert_eq!(runs_no_more(signal, written, now.as_ref()), ended, "{why}");
        };
        // No process has the number, whatever was written. Nothing is
        // asked of it after, so the two rows that tell a start lay
        // what only a start read apart from its signal would give.
        row(none, wrote, None, true, "none has it, a start written");
        row(none, None, None, true, "none has it, no start at all");
        row(none, wrote, at(7), true, "none has it, a start told");
        row(none, None, at(7), true, "none has it, none written");
        // Refused: another account's process has the number.
        row(refused, wrote, at(7), false, "refused, its start stands");
        row(refused, wrote, at(8), true, "refused by one that took it");
        row(
            refused,
            wrote,
            dead(7),
            false,
            "refused, exited, not reaped",
        );
        row(refused, wrote, dead(8), true, "refused, its taker exited");
        row(refused, wrote, None, false, "refused, nothing told of it");
        row(refused, None, at(7), false, "refused, no start written");
        row(
            refused,
            None,
            dead(7),
            false,
            "refused, none written, exited",
        );
        row(refused, None, None, false, "refused, no start at all");
        // The signal reached one. No start is told on a Mac, nor of a
        // writer reaped between the two asks.
        row(Ok(()), wrote, at(7), false, "reached, its start stands");
        row(Ok(()), wrote, at(8), true, "reached, begun another time");
        row(Ok(()), wrote, dead(7), false, "reached, exited, not reaped");
        row(Ok(()), wrote, dead(8), true, "reached, its taker exited");
        row(Ok(()), wrote, None, false, "reached, no start told");
        row(Ok(()), None, at(7), false, "reached, no start written");
        row(
            Ok(()),
            None,
            dead(7),
            false,
            "reached, none written, exited",
        );
        row(Ok(()), None, None, false, "reached, no start at all");
    }

    // A refusal is an answer of the process that has the number, so
    // the machine is asked of it as it is of one the signal reached:
    // what a seat's start is read by, where the node may not signal it.
    #[test]
    fn the_machine_is_asked_of_a_number_while_any_process_has_it() {
        use rustix::io::Errno;
        let asked = std::cell::Cell::new(false);
        let told = |signal| {
            asked.set(false);
            let told = asked_while_held(signal, || {
                asked.set(true);
                Some(running_since(7))
            });
            (asked.get(), told.is_some())
        };
        let (reached, refused, none) = (Ok(()), Err(Errno::PERM), Err(Errno::SRCH));
        assert_eq!(
            told(reached),
            (true, true),
            "asked of one the signal reached"
        );
        assert_eq!(told(refused), (true, true), "asked of one that refused it");
        assert_eq!(
            told(none),
            (false, false),
            "nothing asked where none has it"
        );
    }

    // The number is held under every answer but that none has it, so an
    // end said of a seat is kept while the seat refuses, and a writer
    // is known ended by its number only where none has it.
    #[test]
    fn a_number_is_held_under_every_answer_but_that_none_has_it() {
        use rustix::io::Errno;
        assert!(number_held(Ok(())), "a signal that reached one");
        assert!(number_held(Err(Errno::PERM)), "a refusal");
        assert!(!number_held(Err(Errno::SRCH)), "no such process");
    }

    /// A child that sleeps until it is killed, present in `store` as
    /// `session`.
    #[cfg(target_os = "linux")]
    fn present_sleeping(store: &Folders, session: &str) -> std::process::Child {
        let child = std::process::Command::new("sleep")
            .arg("30")
            .spawn()
            .expect("a child starts");
        let pid = child.id().cast_signed();
        let presence = json!({
            "session": session,
            "owner": {"pid": pid, "bootId": boot_id(), "startTicks": start_ticks(pid)},
        });
        write_whole(&store.presence(), &format!("{session}.json"), &presence)
            .expect("its presence written");
        child
    }

    /// Whether `changes` tells a presence once none in `store` lives,
    /// within `PATIENCE`.
    #[cfg(target_os = "linux")]
    async fn ended(
        changes: &mut Changes,
        store: &Folders,
    ) -> Result<bool, tokio::time::error::Elapsed> {
        tokio::time::timeout(PATIENCE, async {
            while let Some(change) = changes.changes.recv().await {
                if change == Change::Presence && !store.presences().iter().any(|one| one.lives) {
                    return true;
                }
            }
            false
        })
        .await
    }

    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_session_ending_is_told_the_moment_its_process_exits() {
        let (_dir, store) = store();
        // Present before the changes are asked for, so the folder tells
        // nothing of it: only the process's end can.
        let mut child = present_sleeping(&store, "ending");
        let mut changes = store.changes().expect("the store tells its changes");
        let lives = |store: &Folders| store.presences().iter().any(|one| one.lives);
        assert!(lives(&store), "the session lives while its process runs");

        // Killed and left unreaped, as a zombie, which a signal still
        // reaches, until the test is done with it.
        child.kill().expect("the child is killed");
        let told = ended(&mut changes, &store).await;
        let _ = child.wait();
        assert_eq!(
            told,
            Ok(true),
            "the session's end wasn't told within {PATIENCE:?}"
        );
    }

    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_session_present_once_changes_are_told_is_told_when_its_process_exits() {
        let (_dir, store) = store();
        let mut changes = store.changes().expect("the store tells its changes");
        let mut child = present_sleeping(&store, "later");
        let lives = |store: &Folders| store.presences().iter().any(|one| one.lives);
        let heard = tokio::time::timeout(PATIENCE, changes.changes.recv()).await;
        assert_eq!(heard, Ok(Some(Change::Presence)), "its presence is told");
        assert!(lives(&store), "the session lives while its process runs");

        child.kill().expect("the child is killed");
        let told = ended(&mut changes, &store).await;
        let _ = child.wait();
        assert_eq!(
            told,
            Ok(true),
            "the end of a process named once the watch began wasn't told within {PATIENCE:?}"
        );
    }

    /// Whether `changes` tells a change of presence within `PATIENCE`.
    async fn presence_told(changes: &mut Changes) -> bool {
        let told = async {
            while let Some(change) = changes.changes.recv().await {
                if change == Change::Presence {
                    return true;
                }
            }
            false
        };
        tokio::time::timeout(PATIENCE, told).await.unwrap_or(false)
    }

    // A node's links each read the store's changes, and each hears a
    // presence another account writes in the folder, however many
    // read beside it.
    #[tokio::test]
    async fn each_reader_of_a_store_hears_a_presence_written_in_its_folder() {
        let (dir, store) = store();
        let presence = dir.path().join("mesh/presence");
        let mut readers: Vec<Changes> = (0..3)
            .map(|_| {
                store
                    .clone()
                    .changes()
                    .expect("the store tells its changes")
            })
            .collect();
        let far = json!({"session": "s-far", "machine": "tern"});
        write_over(&presence, "s-far", &far);
        for (at, reader) in readers.iter_mut().enumerate() {
            assert!(
                presence_told(reader).await,
                "reader {at} of three wasn't told the presence within {PATIENCE:?}"
            );
        }
    }

    // A reader that ends, as a link does, takes nothing from those that
    // stand, and one that begins once every reader has ended hears as
    // the first did.
    #[tokio::test]
    async fn a_reader_gone_leaves_the_rest_hearing_and_one_after_all_went_hears() {
        let (dir, store) = store();
        let presence = dir.path().join("mesh/presence");
        let first = store.changes().expect("the store tells its changes");
        let mut second = store.changes().expect("and tells a second reader");
        drop(first);
        let far = json!({"session": "s-one", "machine": "tern"});
        write_over(&presence, "s-one", &far);
        assert!(
            presence_told(&mut second).await,
            "the reader that stands wasn't told once the other ended"
        );
        drop(second);
        let mut third = store.changes().expect("and tells one that begins after");
        let far = json!({"session": "s-two", "machine": "tern"});
        write_over(&presence, "s-two", &far);
        assert!(
            presence_told(&mut third).await,
            "a reader begun once every reader had ended wasn't told"
        );
    }

    /// How many watches this process holds of `folder`, as the system
    /// lists them for each of its watchers: one for each watcher that
    /// watches it, whatever else that watcher watches.
    #[cfg(target_os = "linux")]
    fn watches_of(folder: &Path) -> usize {
        use std::os::unix::fs::MetadataExt;
        let inode = fs::metadata(folder).expect("the folder is there").ino();
        let named = format!(" ino:{inode:x} ");
        let files = fs::read_dir("/proc/self/fdinfo").expect("this process's files are listed");
        files
            .filter_map(|file| fs::read_to_string(file.ok()?.path()).ok())
            .map(|said| {
                let watches = |line: &&str| line.starts_with("inotify ") && line.contains(&named);
                said.lines().filter(watches).count()
            })
            .sum()
    }

    // A node's links each read the store's changes, and each made a
    // watcher of its own: on 7 December a room of 36 links ran 36
    // handlers, each a stat and a read, for every presence home's
    // stubs rewrote, eight a second, and spent three cores on it with
    // nobody at work there.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_store_read_by_three_keeps_one_watch_of_its_presence() {
        let (dir, store) = store();
        let readers: Vec<Changes> = (0..3)
            .map(|_| {
                store
                    .clone()
                    .changes()
                    .expect("the store tells its changes")
            })
            .collect();
        assert_eq!(
            watches_of(&dir.path().join("mesh/presence")),
            1,
            "one watch hears the folder for all {} readers",
            readers.len()
        );
    }

    // Each reader held every session's process as well, in a thread of
    // its own, so one session's end moved the count the verdicts are
    // kept by once for each reader.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_session_s_end_moves_the_count_once_however_many_read() {
        let (_dir, store) = store();
        let mut child = present_sleeping(&store, "ending");
        let mut readers: Vec<Changes> = (0..3)
            .map(|_| {
                store
                    .clone()
                    .changes()
                    .expect("the store tells its changes")
            })
            .collect();
        let before = store.judged.ends.load(Ordering::Acquire);
        child.kill().expect("the child is killed");
        let mut told = Vec::new();
        for reader in &mut readers {
            told.push(ended(reader, &store).await);
        }
        let _ = child.wait();
        assert_eq!(
            told,
            [Ok(true), Ok(true), Ok(true)],
            "each reader is told the session's end within {PATIENCE:?}"
        );
        assert_eq!(
            store.judged.ends.load(Ordering::Acquire) - before,
            1,
            "one end is one move of the count, whoever reads"
        );
    }

    /// Whether `changes` tells the message `id`, written in `store`'s
    /// folder now, within `PATIENCE`: a watch tells in the order it
    /// hears, so what was written before is heard, and each process
    /// it named held, by then.
    #[cfg(target_os = "linux")]
    async fn heard_to_here(changes: &mut Changes, store: &Folders, id: &str) -> bool {
        fs::write(store.messages().join(format!("{id}.json")), b"{}").expect("a message written");
        let told = async {
            while let Some(change) = changes.changes.recv().await {
                if change == Change::Message(id.to_owned()) {
                    return true;
                }
            }
            false
        };
        tokio::time::timeout(PATIENCE, told).await.unwrap_or(false)
    }

    /// Whether `store` counts `ends` ends of its sessions' processes
    /// within `PATIENCE`, as only what holds the processes counts.
    #[cfg(target_os = "linux")]
    async fn ends_counted(store: &Folders, ends: u64) -> bool {
        let until = Instant::now() + PATIENCE;
        while store.judged.ends.load(Ordering::Acquire) < ends {
            if Instant::now() >= until {
                return false;
            }
            tokio::task::yield_now().await;
        }
        true
    }

    // Council 000081 (F7), 7 December 2026: no test ended a session
    // once a reader had gone. The reader that stands is told that
    // end, and the next one after it.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_reader_gone_leaves_the_one_that_stands_told_each_end_after() {
        let (_dir, store) = store();
        let before = store.judged.ends.load(Ordering::Acquire);
        let first = store.changes().expect("the store tells its changes");
        let mut second = store.changes().expect("and tells a second reader");
        let mut one = present_sleeping(&store, "one");
        let held = heard_to_here(&mut second, &store, "1793046604647-0FX11G-1-0").await;
        drop(first);
        one.kill().expect("the child is killed");
        let counted = ends_counted(&store, before + 1).await;
        let mut two = present_sleeping(&store, "two");
        let held_again = heard_to_here(&mut second, &store, "1793046604647-0FX11G-1-1").await;
        two.kill().expect("the child is killed");
        let counted_again = ends_counted(&store, before + 2).await;
        let told = ended(&mut second, &store).await;
        let _ = (one.wait(), two.wait());
        assert!(
            held && held_again,
            "each presence was heard before its process was killed"
        );
        assert!(counted, "the end after a reader went is counted");
        assert!(counted_again, "and so is the end after that");
        assert_eq!(
            told,
            Ok(true),
            "the reader that stands is told within {PATIENCE:?}"
        );
    }

    // Council 000081 (F14), 7 December 2026: the thread holding the
    // sessions' processes stopped once a telling found no reader, and
    // a watch still kept was handed to the next reader holding no
    // process, so no end was told by its process while that watch
    // stood. Only the order two fields of `Changes` drop in kept
    // that from a node's links.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_watch_kept_past_its_reader_s_receiving_tells_the_next_reader_each_end() {
        let (_dir, store) = store();
        let before = store.judged.ends.load(Ordering::Acquire);
        let mut first = store.changes().expect("the store tells its changes");
        let mut one = present_sleeping(&store, "one");
        let held = heard_to_here(&mut first, &store, "1793046604647-0FX11G-2-0").await;
        // The reader receives no more, while what it keeps stands.
        let (_, none) = mpsc::unbounded_channel();
        drop(std::mem::replace(&mut first.changes, none));
        one.kill().expect("the child is killed");
        let counted = ends_counted(&store, before + 1).await;
        let mut second = store.changes().expect("and tells a second reader");
        let mut two = present_sleeping(&store, "two");
        let held_again = heard_to_here(&mut second, &store, "1793046604647-0FX11G-2-1").await;
        two.kill().expect("the child is killed");
        let counted_again = ends_counted(&store, before + 2).await;
        let told = counted_again && ended(&mut second, &store).await == Ok(true);
        let _ = (one.wait(), two.wait());
        assert!(
            held && held_again,
            "each presence was heard before its process was killed"
        );
        assert!(counted, "the end nobody received is counted");
        assert!(
            counted_again,
            "the end after it is counted too, by the watch the next reader was handed"
        );
        assert!(told, "and that reader is told it within {PATIENCE:?}");
    }

    // Council 000081 (F3, F9, F19 and F1), 7 December 2026: nothing
    // showed the one watch goes with its last reader, and a reader
    // begun after could be told by the old watch's last events. The
    // folder is watched no more once every reader went, and the watch
    // made for the next reader hears.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn the_watch_of_a_store_goes_with_its_last_reader_and_is_made_again_for_the_next() {
        let (dir, store) = store();
        let presence = dir.path().join("mesh/presence");
        let readers: Vec<Changes> = (0..3)
            .map(|_| {
                store
                    .clone()
                    .changes()
                    .expect("the store tells its changes")
            })
            .collect();
        assert_eq!(watches_of(&presence), 1, "one watch while any reads");
        drop(readers);
        let until = Instant::now() + PATIENCE;
        while watches_of(&presence) > 0 && Instant::now() < until {
            tokio::task::yield_now().await;
        }
        assert_eq!(
            watches_of(&presence),
            0,
            "no watch is left once the last reader went, within {PATIENCE:?}"
        );
        let mut next = store.changes().expect("and tells one that begins after");
        assert_eq!(watches_of(&presence), 1, "the next reader has a watch made");
        write_over(
            &presence,
            "s-far",
            &json!({"session": "s-far", "machine": "tern"}),
        );
        assert!(
            presence_told(&mut next).await,
            "the watch made again wasn't heard within {PATIENCE:?}"
        );
    }

    #[test]
    fn a_living_process_is_judged_once_until_an_end_may_be_told() {
        let (_dir, store) = store();
        let mine = me();
        let presence = json!({
            "session": "mine",
            "owner": {"pid": mine.pid, "bootId": mine.boot_id, "startTicks": mine.start_ticks},
        });
        write_whole(&store.presence(), "mine.json", &presence).expect("its presence written");
        let times = |store: &Folders| {
            let verdicts = store.judged.verdicts.lock().ok()?;
            verdicts.get(&mine).map(|verdict| verdict.times)
        };
        for _ in 0..3 {
            assert!(
                store.presences().iter().all(|one| one.lives),
                "the session lives while its process runs"
            );
        }
        assert_eq!(times(&store), Some(1), "judged once while no end is told");

        store.judged.ends.fetch_add(1, Ordering::Release);
        let _ = store.presences();
        assert_eq!(
            times(&store),
            Some(2),
            "judged again once an end may have been told"
        );

        fs::remove_file(store.presence().join("mine.json")).expect("its presence gone");
        let _ = store.presences();
        assert_eq!(times(&store), None, "forgotten once no presence names it");
    }

    #[tokio::test]
    async fn a_process_said_to_have_ended_ends_its_session_until_it_is_present() {
        let (_dir, store) = store();
        let mine = me();
        let presence = json!({
            "session": "mine",
            "owner": {"pid": mine.pid, "bootId": mine.boot_id, "startTicks": mine.start_ticks},
        });
        write_whole(&store.presence(), "mine.json", &presence).expect("its presence written");
        let mut changes = store.changes().expect("the store tells its changes");
        let lives = |store: &Folders| store.presences().iter().any(|one| one.lives);
        assert!(lives(&store), "the session lives while its process runs");

        store.ended(mine.pid);
        assert!(
            !lives(&store),
            "a session whose process said it ended is ended, though the process runs"
        );
        assert_eq!(
            changes.changes.try_recv(),
            Ok(Change::Presence),
            "the end is told to the store's reader at once"
        );

        store.present(mine.pid);
        assert!(
            lives(&store),
            "the session lives again once its process is present"
        );
    }

    /// What both of `clones` take of the leases that cross once they take
    /// one reading between them in which `here` holds `held` leases, and
    /// take it still a moment on, since a watch may tell a change late or
    /// twice. Panics with `what` where they never do.
    async fn read_once_by_both(
        clones: &[Folders; 2],
        held: usize,
        what: &str,
    ) -> Arc<BTreeMap<String, Vec<Value>>> {
        let read_once = async {
            loop {
                let one = clones[0].carried_leases();
                tokio::time::sleep(Duration::from_millis(50)).await;
                if one.get("here").map_or(0, Vec::len) == held
                    && Arc::ptr_eq(&one, &clones[1].carried_leases())
                {
                    return one;
                }
            }
        };
        tokio::time::timeout(PATIENCE, read_once)
            .await
            .unwrap_or_else(|_| panic!("{what}"))
    }

    // On 4 December a node with 84 links read and parsed its whole leases
    // folder once for each link at every lease a session took or let go,
    // a fifth of all the node's processor did.
    #[tokio::test]
    async fn the_leases_that_cross_are_read_once_for_every_clone_until_one_moves() {
        let (_dir, store) = store();
        let flake = json!({"kind": "change", "subject": "core.nix:flake.nix"});
        let lock = json!({"kind": "change", "subject": "core.nix:flake.lock"});
        // Two readers, as two links are, each told of every change by
        // the one watch they share.
        let clones = [store.clone(), store.clone()];
        let watches = [
            clones[0].changes().expect("the store tells its changes"),
            clones[1].changes().expect("the store tells its changes"),
        ];
        let read = |clone: usize| clones[clone].carried_leases();
        let held = json!({"session": "here", "leases": [flake]});
        write_over(&store.leases(), "here", &held);
        let first = read_once_by_both(
            &clones,
            1,
            "another clone takes what the first read, the folder as it was",
        )
        .await;
        assert_eq!(
            first.get("here"),
            Some(&vec![flake.clone()]),
            "what a session holds is read"
        );

        // A lease a session takes moves it, once a watch tells its change.
        let both = json!({"session": "here", "leases": [flake, lock]});
        write_over(&store.leases(), "here", &both);
        let second = read_once_by_both(
            &clones,
            2,
            "a lease taken is read once its change is told, once for both",
        )
        .await;

        // A holding the node itself keeps moves it at once, waiting on no
        // watch, and those asking beside each other, as the links told of
        // one change do, wait on one reading and take it.
        store
            .put_leases("there", "kestrel", std::slice::from_ref(&lock))
            .expect("another machine's session's, kept");
        let together = Arc::new(std::sync::Barrier::new(8));
        let asking: Vec<_> = (0..8)
            .map(|_| {
                let (store, together) = (store.clone(), Arc::clone(&together));
                std::thread::spawn(move || {
                    together.wait();
                    store.carried_leases()
                })
            })
            .collect();
        let taken: Vec<_> = asking
            .into_iter()
            .map(|one| one.join().expect("it asked"))
            .collect();
        assert!(
            !Arc::ptr_eq(&second, &taken[0]),
            "a holding the node wrote has the folder read again"
        );
        assert!(
            taken.iter().all(|one| Arc::ptr_eq(one, &taken[0])),
            "eight asking at once wait on one reading and take it"
        );
        assert_eq!(taken[0], second, "though another machine's never crosses");

        // With no watch standing nothing tells of a change, so nothing
        // read is kept: what is read after the last watch went isn't
        // served once the folder has moved on.
        drop(watches);
        assert_eq!(
            read(0).get("here").map(Vec::len),
            Some(2),
            "the folder is read as it stands once none watches it"
        );
        fs::remove_file(store.leases().join("here.json")).expect("the session's holding gone");
        assert!(
            read(0).is_empty() && read(1).is_empty(),
            "and each reads it as it stands then, keeping nothing"
        );
    }

    #[tokio::test]
    async fn a_write_the_node_makes_is_read_at_once_by_every_clone() {
        // Proves no clone of the store serves a reading of presence older
        // than a write the node itself made, while its changes are watched
        // and one reading may be shared: each write is seen by the very
        // next read on every clone, waiting on no watch.
        let (_dir, store) = store();
        let _changes = store.changes().expect("the store tells its changes");
        let clones = [store.clone(), store.clone()];
        let found = |session: &str| -> Vec<Option<Presence>> {
            clones
                .iter()
                .map(|one| one.presences().into_iter().find(|p| p.session == session))
                .collect()
        };
        assert_eq!(found("s-far"), [None, None], "nothing there yet");

        let far = json!({"session": "s-far", "title": "far"});
        store.put_presence("s-far", "tern", &far).expect("kept");
        for one in found("s-far") {
            let one = one.expect("a session put is read at once");
            assert_eq!(one.elsewhere.as_deref(), Some("tern"));
        }
        store
            .mark_unreachable("s-far", "tern", 1_000, Some(2_000), i64::MAX)
            .expect("marked");
        for one in found("s-far") {
            let one = one.expect("still there");
            assert_eq!(one.unreachable_since, Some(1_000), "a mark is read at once");
        }
        store
            .put_away_unreachable("s-far", "tern", 3_000)
            .expect("put away");
        for one in found("s-far") {
            let one = one.expect("still there");
            assert_eq!(
                (
                    one.body.get(UNREACHABLE_SEEN),
                    one.body.get(UNREACHABLE_SEEN_FOR)
                ),
                (None, Some(&json!(1_000))),
                "a put-away is read at once"
            );
        }
        store.remove_presence("s-far", "tern").expect("let go");
        assert_eq!(found("s-far"), [None, None], "a session let go, at once");

        let own = json!({"session": "s-own"});
        store.put_own_presence("s-own", &own).expect("kept");
        let lives = || -> Vec<Option<bool>> {
            found("s-own")
                .into_iter()
                .map(|one| one.map(|one| one.lives))
                .collect()
        };
        assert_eq!(lives(), [Some(true), Some(true)], "the node's own, at once");
        store.ended(me().pid);
        assert_eq!(lives(), [Some(false), Some(false)], "an end said, at once");
        store.present(me().pid);
        assert_eq!(lives(), [Some(true), Some(true)], "present again, at once");
        store.remove_own_presence("s-own").expect("let go");
        assert_eq!(
            found("s-own"),
            [None, None],
            "the node's own let go, at once"
        );
    }

    #[test]
    fn a_presence_whose_file_is_unchanged_has_its_facts_read_once() {
        // Proves a presence's facts are read from its body once and kept
        // until its file changes, rather than read again by every pass
        // over the sessions.
        let (_dir, store) = store();
        for session in ["s-one", "s-two"] {
            let body = json!({"session": session, "title": "first"});
            write_whole(&store.presence(), &format!("{session}.json"), &body)
                .expect("its presence written");
        }
        for _ in 0..3 {
            assert_eq!(store.presences().len(), 2, "both read");
        }
        assert_eq!(
            store.facts_parsed(),
            2,
            "each read once, however often asked"
        );

        let again = json!({"session": "s-one", "title": "again"});
        write_whole(&store.presence(), "s-one.json", &again).expect("rewritten");
        assert_eq!(store.presences().len(), 2, "both read again");
        assert_eq!(store.facts_parsed(), 3, "only the changed one read again");
    }

    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn an_end_told_is_judged_though_a_reading_is_shared() {
        // Proves a reading of presence shared between the store's clones
        // never keeps a session living past its process's end: once an
        // end is told, the next read on any clone judges it again.
        let (_dir, store) = store();
        let mut child = present_sleeping(&store, "ending");
        let _changes = store.changes().expect("the store tells its changes");
        let other = store.clone();
        let lives = |store: &Folders| store.presences().iter().any(|one| one.lives);
        assert!(
            lives(&store) && lives(&other),
            "it lives while its process runs"
        );

        child.kill().expect("the child is killed");
        child.wait().expect("the child is reaped");
        // As the watch of its process tells it, whether or not that watch
        // has told it yet.
        store.judged.ends.fetch_add(1, Ordering::AcqRel);
        assert!(!lives(&other), "an end told is judged on another clone");
        assert!(!lives(&store), "and on the one it was told to");
    }

    #[tokio::test]
    async fn a_presence_there_before_every_watch_is_gone_from_every_clone_once_removed() {
        // Proves a presence that stood before any watch began, removed by
        // its session unchanged, leaves the reading every clone shares:
        // once the watch both links share tells it gone, neither
        // serves it.
        let (_dir, store) = store();
        let session = json!({"session": "s-old"});
        write_whole(&store.presence(), "s-old.json", &session).expect("written");
        let mut watches = [
            store.changes().expect("the store tells its changes"),
            store.changes().expect("the store tells its changes"),
        ];
        let other = store.clone();
        let has = |store: &Folders| store.presences().iter().any(|one| one.session == "s-old");
        assert!(has(&store) && has(&other), "read while it stands");
        for watch in &mut watches {
            while watch.changes.try_recv().is_ok() {}
        }

        fs::remove_file(store.presence().join("s-old.json")).expect("removed");
        // What is waited on is the presence gone, not the first change
        // told: macOS may still tell a change made before its watch
        // began, so the first told can come before the going. Each change
        // is told only once the generation it moves has moved, so where
        // the going never moves it, this waits out its patience.
        let [watch, _] = &mut watches;
        tokio::time::timeout(PATIENCE, async {
            while has(&other) || has(&store) {
                watch.changes.recv().await.expect("still told");
            }
        })
        .await
        .expect("gone from every clone's reading once its going is told");
    }

    #[tokio::test]
    async fn a_presence_refused_for_a_while_is_read_again_by_the_next_to_ask() {
        // Proves a presence whose read fails for a cause that may pass is
        // read again by the next reading, though nothing about it changed
        // and a reading is shared: a session parked never writes its own
        // again, so no change would bring it back.
        let (_dir, store) = store();
        let _changes = store.changes().expect("the store tells its changes");
        let far = json!({"session": "s-far"});
        store.put_presence("s-far", "tern", &far).expect("kept");
        let has = |store: &Folders| store.presences().iter().any(|one| one.session == "s-far");
        store.counted.refusing.store(true, Ordering::Release);
        assert!(!has(&store), "missing while its read is refused");
        assert!(has(&store), "read again by the next to ask");
    }

    #[tokio::test]
    async fn a_presence_listing_refused_for_a_while_keeps_what_was_last_read_for_one_call() {
        // Proves a listing of the presence folder that fails, for a cause
        // that may pass, is never read as an empty folder, and that the
        // reading made of it isn't kept: the presences last read stand for
        // that call, and the next reads the folder again.
        let (_dir, store) = store();
        let _changes = store.changes().expect("the store tells its changes");
        store
            .put_presence("s-far", "tern", &json!({"session": "s-far"}))
            .expect("kept");
        let has = |store: &Folders, session: &str| {
            store.presences().iter().any(|one| one.session == session)
        };
        assert!(has(&store, "s-far"), "read while it stands");
        store
            .put_presence("s-near", "tern", &json!({"session": "s-near"}))
            .expect("kept");
        store
            .counted
            .refusing_listing
            .store(true, Ordering::Release);
        assert!(
            has(&store, "s-far"),
            "what was last read stands while the listing is refused"
        );
        assert!(
            has(&store, "s-near"),
            "the next to ask reads the folder again"
        );
    }

    #[tokio::test]
    async fn a_presence_folder_refused_for_a_while_keeps_no_reading() {
        // Proves a reading made while the presence folder can't be opened,
        // for a cause that may pass, isn't kept: that one call is left as
        // it was on main, but the next opens the folder again.
        let (_dir, store) = store();
        let _changes = store.changes().expect("the store tells its changes");
        store
            .put_presence("s-far", "tern", &json!({"session": "s-far"}))
            .expect("kept");
        let has = |store: &Folders| store.presences().iter().any(|one| one.session == "s-far");
        store.counted.refusing_folder.store(true, Ordering::Release);
        store.presences();
        assert!(has(&store), "the next to ask opens the folder again");
    }

    #[tokio::test]
    async fn a_reading_that_missed_a_presence_for_a_while_says_it_came_up_short() {
        // Proves a reading made while a presence, the folder's listing or
        // the folder itself is refused, for a cause that may pass, says it
        // isn't whole, so whoever reads it takes no session it leaves out
        // as gone; and that the next to ask is given a whole one.
        let (_dir, store) = store();
        let _changes = store.changes().expect("the store tells its changes");
        let holds = |reading: &Reading| -> Vec<String> {
            let mut sessions: Vec<String> = reading
                .presences
                .iter()
                .map(|one| one.session.clone())
                .collect();
            sessions.sort();
            sessions
        };
        let put = |session: &str| {
            store
                .put_presence(session, "tern", &json!({"session": session}))
                .expect("kept");
        };
        put("s-one");
        let read = store.reading();
        assert!(read.whole, "whole while every presence reads");
        assert_eq!(holds(&read), ["s-one"]);
        // Each put moves the folder's generation, so the reading after
        // it is made afresh.
        put("s-two");
        store.counted.refusing.store(true, Ordering::Release);
        let short = store.reading();
        assert_eq!(holds(&short), ["s-one"], "the presence refused is left out");
        assert!(!short.whole, "and the reading says it came up short");
        let read = store.reading();
        assert_eq!(holds(&read), ["s-one", "s-two"], "the next reads it");
        assert!(read.whole, "and is whole");
        put("s-three");
        store
            .counted
            .refusing_listing
            .store(true, Ordering::Release);
        let short = store.reading();
        assert_eq!(holds(&short), ["s-one", "s-two"], "as last read");
        assert!(!short.whole, "a listing refused left out what it never saw");
        assert!(store.reading().whole, "and the next is whole");
        put("s-four");
        store.counted.refusing_folder.store(true, Ordering::Release);
        let short = store.reading();
        assert_eq!(holds(&short), [""; 0], "a folder refused reads as none");
        assert!(!short.whole, "which says nothing of what it holds");
        let read = store.reading();
        assert_eq!(holds(&read).len(), 4, "the next opens it again");
        assert!(read.whole, "and is whole");
    }

    /// The sessions `store` reads at a scan of its presence folder made
    /// `seconds` after `start`, in order, and whether the scan was
    /// whole.
    fn scanned(store: &Folders, start: Instant, seconds: u64) -> (Vec<String>, bool) {
        let records = store.presence_records_at(start + Duration::from_secs(seconds));
        let mut sessions: Vec<String> = records
            .read
            .iter()
            .filter_map(|(body, _)| body["session"].as_str().map(str::to_owned))
            .collect();
        sessions.sort();
        (sessions, records.whole)
    }

    /// What [`scanned`] answers where it read `sessions` and was `whole`.
    fn read_as(sessions: &[&str], whole: bool) -> (Vec<String>, bool) {
        let sessions = sessions.iter().map(|one| (*one).to_owned()).collect();
        (sessions, whole)
    }

    /// How many lines said so far hold `words`.
    fn said_with(words: &str) -> usize {
        crate::lines::said()
            .iter()
            .filter(|line| line.contains(words))
            .count()
    }

    #[tokio::test]
    async fn a_presence_that_stays_unread_stops_leaving_readings_short_and_is_tried_again() {
        // Proves one file the disk fails on for good costs its own cell
        // alone: a reading it leaves short stops every gathering, and a
        // minute of those lowers every sense on the machine. So past
        // half a minute of failing as it stands, it is read as none in a
        // reading that is whole, named once with its error, and tried
        // again each half minute, since its file may never change.
        let (_dir, store) = store();
        for session in ["s-near", "s-bad"] {
            store
                .put_presence(session, "tern", &json!({"session": session}))
                .expect("kept");
        }
        let fails = |how: Option<io::ErrorKind>| {
            *store.counted.failing.lock().expect("the knob") =
                how.map(|kind| ("s-bad.json".to_owned(), kind));
        };
        let tried = || store.counted.tried.load(Ordering::Relaxed);
        let start = Instant::now();
        fails(Some(io::ErrorKind::Other));
        let short = read_as(&["s-near"], false);
        let whole = read_as(&["s-near"], true);
        assert_eq!(scanned(&store, start, 0), short, "short while it may pass");
        assert_eq!(scanned(&store, start, 29), short, "for half a minute");
        assert_eq!(said_with("read as none"), 0, "its file not given up yet");
        assert_eq!(
            scanned(&store, start, 31),
            whole,
            "past that it is read as none, in a reading that is whole"
        );
        assert_eq!(
            said_with("couldn't read the presence s-bad.json"),
            1,
            "which is said"
        );
        let before = tried();
        assert_eq!(
            store
                .presence_records_at(start + Duration::from_secs(40))
                .again,
            Some(start + Duration::from_secs(61)),
            "a reading made of it stands no longer than until its next try"
        );
        assert_eq!(scanned(&store, start, 45), whole, "whole still");
        assert_eq!(tried(), before, "with the file not tried again so soon");
        assert_eq!(scanned(&store, start, 62), whole, "and half a minute on");
        assert_eq!(tried(), before + 1, "when it is tried again");
        assert_eq!(said_with("read as none"), 1, "it is said once");
        fails(None);
        assert_eq!(scanned(&store, start, 70), whole, "not before its turn");
        assert_eq!(
            scanned(&store, start, 93),
            read_as(&["s-bad", "s-near"], true),
            "its file untouched, it is read at the first try that reads"
        );
    }

    #[tokio::test]
    async fn a_presence_refused_by_permission_is_tried_again_with_its_file_untouched() {
        // Proves a refusal that lifts with nothing about the file changed,
        // as an access policy's does, doesn't leave a parked session, which
        // never writes its presence again, unread until the node restarts.
        let (_dir, store) = store();
        for session in ["s-near", "s-bad"] {
            store
                .put_presence(session, "tern", &json!({"session": session}))
                .expect("kept");
        }
        let shut = ("s-bad.json".to_owned(), io::ErrorKind::PermissionDenied);
        *store.counted.failing.lock().expect("the knob") = Some(shut);
        let start = Instant::now();
        let whole = read_as(&["s-near"], true);
        assert_eq!(scanned(&store, start, 0), whole, "whole at once");
        assert_eq!(said_with("s-bad.json"), 1, "its file named");
        let before = store.counted.tried.load(Ordering::Relaxed);
        assert_eq!(scanned(&store, start, 10), whole, "and soon after");
        assert_eq!(
            store.counted.tried.load(Ordering::Relaxed),
            before,
            "with the file not tried again so soon"
        );
        *store.counted.failing.lock().expect("the knob") = None;
        assert_eq!(
            scanned(&store, start, 31),
            read_as(&["s-bad", "s-near"], true),
            "its file untouched, it is read once the refusal lifts"
        );
        assert_eq!(said_with("s-bad.json"), 1, "and was named once");
    }

    #[tokio::test]
    async fn a_reading_that_comes_up_short_says_why_at_most_once_a_minute() {
        // Proves the one line before a stopped gathering has a cause
        // beside it in the log, and that a folder failing at every scan
        // can't fill the log with it.
        let (_dir, store) = store();
        store
            .put_presence("s-near", "tern", &json!({"session": "s-near"}))
            .expect("kept");
        let start = Instant::now();
        let unlisted = |seconds: u64| {
            store
                .counted
                .refusing_listing
                .store(true, Ordering::Release);
            scanned(&store, start, seconds).1
        };
        assert!(!unlisted(0), "a listing refused leaves the scan short");
        assert_eq!(
            said_with("came up short"),
            1,
            "which is said, with why: {:?}",
            crate::lines::said()
        );
        assert_eq!(said_with("listed"), 1, "naming the listing");
        assert!(!unlisted(10), "short again");
        assert_eq!(said_with("came up short"), 1, "it isn't said again so soon");
        assert!(!unlisted(61), "and a minute on");
        assert_eq!(said_with("came up short"), 2, "it is");
    }

    #[tokio::test]
    async fn files_that_fail_together_are_not_given_up_and_one_rewritten_still_is() {
        // Proves the bound is for one file's own failure. A cause many
        // files share, as a want of descriptors is, would otherwise read
        // every session that wrote meanwhile as gone in a reading that
        // says it is whole. And the half minute is counted from a file's
        // first failure, since a live session rewrites its own that often
        // and counting from each change would never reach it.
        let put = |store: &Folders, session: &str, title: &str| {
            store
                .put_presence(
                    session,
                    "tern",
                    &json!({"session": session, "title": title}),
                )
                .expect("kept");
        };
        let fails = |store: &Folders, start: &str| {
            *store.counted.failing.lock().expect("the knob") =
                Some((start.to_owned(), io::ErrorKind::Other));
        };
        let short = read_as(&["s-near"], false);
        let (_dir, one) = store();
        put(&one, "s-near", "first");
        put(&one, "s-bad", "first");
        fails(&one, "s-bad.json");
        let start = Instant::now();
        assert_eq!(scanned(&one, start, 0), short, "short while it may pass");
        put(&one, "s-bad", "written again");
        assert_eq!(scanned(&one, start, 20), short, "and as it is rewritten");
        assert_eq!(
            scanned(&one, start, 31),
            read_as(&["s-near"], true),
            "given up half a minute from its first failure, not its last change"
        );
        let named = said_with("read as none");
        assert_eq!(named, 1, "and named");
        let (_dir, two) = store();
        for session in ["s-near", "s-bad", "s-bad-too"] {
            put(&two, session, "first");
        }
        fails(&two, "s-bad");
        assert_eq!(scanned(&two, start, 0), short, "short while they may pass");
        assert_eq!(
            scanned(&two, start, 31),
            short,
            "two that fail together are not given up: the cause isn't one file's"
        );
        assert_eq!(scanned(&two, start, 95), short, "however long it lasts");
        assert_eq!(said_with("read as none"), named, "and neither is named");
    }

    #[tokio::test]
    async fn a_presence_that_flips_is_named_no_faster_than_a_bound() {
        // Proves a session, which writes its own presence and may refuse
        // the node its file and allow it again, can't set how fast the
        // node's log grows: a file given up is named once each time, so
        // the naming is held to twelve lines a minute, and one left
        // unnamed is named at a later try.
        let (_dir, store) = store();
        store
            .put_presence("s-near", "tern", &json!({"session": "s-near"}))
            .expect("kept");
        let shuts = |shut: bool| {
            *store.counted.failing.lock().expect("the knob") =
                shut.then(|| ("s-bad.json".to_owned(), io::ErrorKind::PermissionDenied));
        };
        let start = Instant::now();
        for flip in 0..40 {
            for shut in [true, false] {
                shuts(shut);
                store
                    .put_presence(
                        "s-bad",
                        "tern",
                        &json!({"session": "s-bad", "flip": flip, "shut": shut}),
                    )
                    .expect("written again");
                let read = if shut {
                    vec!["s-near"]
                } else {
                    vec!["s-bad", "s-near"]
                };
                assert_eq!(scanned(&store, start, 0), read_as(&read, true));
            }
        }
        let named = || said_with("couldn't read the presence s-bad.json");
        assert_eq!(
            named(),
            12,
            "forty refusals in a minute name it twelve times"
        );
        shuts(true);
        store
            .put_presence(
                "s-bad",
                "tern",
                &json!({"session": "s-bad", "flip": "last"}),
            )
            .expect("written again");
        assert_eq!(scanned(&store, start, 1), read_as(&["s-near"], true));
        assert_eq!(named(), 12, "given up unnamed within the minute");
        assert_eq!(scanned(&store, start, 61), read_as(&["s-near"], true));
        assert_eq!(named(), 13, "and named at its next try, a minute on");
    }

    #[tokio::test]
    async fn a_presence_this_account_may_not_open_is_read_as_none_until_it_changes() {
        // Proves a presence refused by permission is kept as no presence
        // rather than tried at every reading, and said once by its file:
        // the readings that leave it out are whole, so one file the node
        // may not open never has a reader take every session as untold.
        // Its file as it was, it is tried only each half minute, which
        // this test never reaches; changed, it is read at once.
        let (_dir, store) = store();
        let _changes = store.changes().expect("the store tells its changes");
        let holds = |reading: &Reading| -> Vec<String> {
            let mut sessions: Vec<String> = reading
                .presences
                .iter()
                .map(|one| one.session.clone())
                .collect();
            sessions.sort();
            sessions
        };
        let put = |session: &str| {
            store
                .put_presence(session, "tern", &json!({"session": session}))
                .expect("kept");
        };
        let said_of = || {
            crate::lines::said()
                .iter()
                .filter(|line| line.contains("s-shut.json"))
                .count()
        };
        put("s-near");
        assert_eq!(holds(&store.reading()), ["s-near"], "read while it opens");
        // The one file new since then is the one refused.
        put("s-shut");
        store.counted.refusing_shut.store(true, Ordering::Release);
        let read = store.reading();
        assert_eq!(holds(&read), ["s-near"], "the presence refused is left out");
        assert!(read.whole, "of a reading that is whole");
        assert_eq!(said_of(), 1, "its file is said: {:?}", crate::lines::said());
        // Another presence moves the folder's generation, so the next
        // reading looks at every file again.
        put("s-third");
        let read = store.reading();
        assert_eq!(
            holds(&read),
            ["s-near", "s-third"],
            "its file as it was, it isn't opened again"
        );
        assert!(read.whole, "the reading whole still");
        assert_eq!(said_of(), 1, "and it is said once");
        let again = json!({"session": "s-shut", "title": "again"});
        store
            .put_presence("s-shut", "tern", &again)
            .expect("written again");
        let read = store.reading();
        assert_eq!(
            holds(&read),
            ["s-near", "s-shut", "s-third"],
            "its file changed, it is read again"
        );
    }

    #[tokio::test]
    async fn a_process_said_ended_holds_no_reading_to_its_verdict() {
        // Proves a session whose process was said ended, its presence still
        // standing, doesn't hold the shared reading to the age of its last
        // verdict: past JUDGED_FOR, two readings still share one listing.
        let (_dir, store) = store();
        let owner = me();
        let mine = json!({
            "session": "s-mine",
            "owner": {"pid": owner.pid, "bootId": owner.boot_id, "startTicks": owner.start_ticks},
        });
        write_whole(&store.presence(), "s-mine.json", &mine).expect("written");
        let _changes = store.changes().expect("the store tells its changes");
        assert!(
            store.presences().iter().any(|one| one.lives),
            "judged living first"
        );
        store.ended(owner.pid);
        // As a verdict stands once JUDGED_FOR has passed.
        let aged = Instant::now()
            .checked_sub(JUDGED_FOR + Duration::from_secs(1))
            .expect("a time that long ago");
        for verdict in store
            .judged
            .verdicts
            .lock()
            .expect("unpoisoned")
            .values_mut()
        {
            verdict.at = aged;
        }
        assert!(
            !store.presences().iter().any(|one| one.lives),
            "ended once said so"
        );
        let listed = store.presence_listings();
        store.presences();
        store.presences();
        assert_eq!(
            store.presence_listings() - listed,
            0,
            "both served the reading made once it was said ended"
        );
    }

    #[test]
    fn a_message_is_kept_once_and_found_by_when_it_was_sent() {
        let (_dir, store) = store();
        let id = "1793046604647-0FX11G-875563-952d5879";
        assert!(
            store
                .put_message(id, &json!({"text": "first"}))
                .expect("the message is kept"),
            "kept now"
        );
        assert!(
            !store
                .put_message(id, &json!({"text": "again"}))
                .expect("a repeat is taken quietly"),
            "a repeat says it was held already"
        );
        assert_eq!(store.message(id), Some(json!({"text": "first"})));
        assert_eq!(store.message_ids(1_793_046_604_647), [id]);
        assert!(
            store.message_ids(1_793_046_604_648).is_empty(),
            "nothing is that new"
        );
    }

    #[test]
    fn a_link_planted_as_a_message_or_a_presence_leaves_what_it_names_unread_and_unwritten() {
        use std::os::unix::fs::symlink;

        let (dir, store) = store();
        let id = "1793046604647-0FX11G-875563-952d5879";
        let secret = dir.path().join("secret.json");
        let held = br#"{"session": "planted", "machine": "kestrel", "text": "ours"}"#;
        fs::write(&secret, held).expect("a file of the account's own");
        // Seen, so a put-away that read through its link would go on to
        // rewrite it, or put a file of its own in the link's place.
        let seen = dir.path().join("seen.json");
        let held_seen = br#"{"session": "seen", "machine": "kestrel", "unreachableSeen": 1}"#;
        fs::write(&seen, held_seen).expect("another of the account's own");
        symlink(&seen, store.presence().join("seen.json")).expect("one as a presence seen");
        let touched = fs::metadata(&secret).and_then(|meta| meta.modified()).ok();
        symlink(&secret, store.messages().join(format!("{id}.json"))).expect("one as a message");
        symlink(&secret, store.presence().join("planted.json")).expect("one as a presence");
        symlink(&secret, store.leases().join("planted.json")).expect("one as a holding");

        assert_eq!(
            store.message(id),
            None,
            "a message is never read through a link"
        );
        assert!(store.message_ids(0).is_empty(), "nor listed");
        assert!(store.presences().is_empty(), "nor is a presence");
        assert!(store.holdings().is_empty(), "nor a holding");
        store
            .keep_presence("planted", "kestrel")
            .expect("keeping what isn't carried here is quiet");
        store
            .mark_unreachable("planted", "kestrel", 1, Some(1), i64::MAX)
            .expect("marking what isn't carried here is quiet");
        store
            .put_away_unreachable("seen", "kestrel", 2)
            .expect("as is putting it away");
        store
            .put_message(id, &json!({"text": "carried in"}))
            .expect("a message carried in takes the link's place");
        let there = json!({"session": "planted", "title": "π - walgit"});
        store
            .put_presence("planted", "kestrel", &there)
            .expect("as does a presence");
        store
            .put_leases("planted", "kestrel", &[json!({"name": "tests"})])
            .expect("and a holding");

        assert_eq!(
            fs::read(&secret).expect("the account's file stands"),
            held,
            "nothing is written through a link"
        );
        assert_eq!(
            fs::read(&seen).expect("the account's other file stands"),
            held_seen,
            "nor through one put away"
        );
        assert!(
            fs::symlink_metadata(store.presence().join("seen.json"))
                .is_ok_and(|meta| meta.file_type().is_symlink()),
            "which stays the link it was"
        );
        assert_eq!(
            fs::metadata(&secret).and_then(|meta| meta.modified()).ok(),
            touched,
            "nor is its time moved"
        );
        assert_eq!(store.message(id), Some(json!({"text": "carried in"})));
        assert_eq!(store.presences().len(), 1, "what took its place is read");
    }

    #[test]
    fn a_link_planted_in_place_of_a_mesh_folder_is_never_gone_through() {
        use std::os::unix::fs::symlink;

        let (dir, store) = store();
        let elsewhere = dir.path().join("elsewhere");
        fs::create_dir_all(&elsewhere).expect("a folder of the account's own");
        let held = br#"{"session": "planted", "leases": [], "machine": "kestrel"}"#;
        fs::write(elsewhere.join("planted.json"), held).expect("a file in it");
        let id = "1795392000000-planted";
        fs::write(elsewhere.join(format!("{id}.json")), b"{}").expect("and one like a message");
        fs::remove_dir(store.leases()).expect("the mesh's own folder taken away");
        symlink(&elsewhere, store.leases()).expect("a link in its place");
        let day = store.messages().join("2026-11-23");
        symlink(&elsewhere, &day).expect("and one as a day's messages");

        assert!(
            store.holdings().is_empty(),
            "what the link names is never read"
        );
        assert!(
            store
                .put_leases("another", "kestrel", &[json!({"name": "tests"})])
                .is_err(),
            "nor written in"
        );
        assert_eq!(
            fs::read_dir(&elsewhere).expect("the folder reads").count(),
            2,
            "so it holds only its own"
        );
        assert_eq!(
            store.message(id),
            None,
            "nor is a day's message read through a link"
        );
        assert!(store.message_ids(0).is_empty(), "nor listed");
    }

    #[test]
    fn a_message_the_mesh_moved_into_its_day_is_still_found_and_kept_once() {
        let (_dir, store) = store();
        // Sent at 2026-10-26 20:30:04.647 UTC.
        let id = "1793046604647-0FX11G-875563-952d5879";
        let day = store.messages().join("2026-10-26");
        fs::create_dir(&day).expect("a day folder");
        fs::write(day.join(format!("{id}.json")), br#"{"text": "first"}"#)
            .expect("the mesh moves it");
        // Sent at 2026-10-25 12:00 UTC.
        let older = "1792929600000-0FX11G-875563-00000001";
        let earlier = store.messages().join("2026-10-25");
        fs::create_dir(&earlier).expect("an earlier day folder");
        fs::write(earlier.join(format!("{older}.json")), b"{}").expect("an older one");

        assert_eq!(
            store.message(id),
            Some(json!({"text": "first"})),
            "a moved message is read from its day"
        );
        store
            .put_message(id, &json!({"text": "again"}))
            .expect("a repeat is taken quietly");
        assert!(
            !store.messages().join(format!("{id}.json")).exists(),
            "a moved message isn't written again at the top"
        );
        assert_eq!(
            store.message_ids(1_793_046_604_647),
            [id],
            "a moved message is listed, and an older day isn't"
        );
        assert_eq!(
            store.message_ids(0),
            [older, id],
            "every day is listed from the start"
        );
    }

    #[test]
    fn an_id_that_names_a_path_is_refused() {
        let (_dir, store) = store();
        assert!(
            store.put_message("../escape", &json!({})).is_err(),
            "a path is not an id"
        );
        let escape = json!({"session": "../escape"});
        assert!(
            store.put_presence("../escape", "kestrel", &escape).is_err(),
            "nor a session"
        );
    }

    #[test]
    fn a_session_elsewhere_is_kept_without_its_process_and_taken_away_alone() {
        let (_dir, store) = store();
        let pid = std::process::id();
        let here = json!({"session": "here", "owner": {"pid": pid}});
        write_whole(&store.presence(), "here.json", &here)
            .expect("this machine's session is written");
        let there = json!({"session": "there", "owner": {"pid": 1}, "title": "π - walgit"});
        store
            .put_presence("there", "kestrel", &there)
            .expect("the session elsewhere is kept");

        let mut held = store.presences();
        held.sort_by(|a, b| a.session.cmp(&b.session));
        assert_eq!(held[0].elsewhere, None);
        assert!(
            held[0].lives,
            "this machine's session lives, being this test"
        );
        assert_eq!(held[1].elsewhere.as_deref(), Some("kestrel"));
        assert_eq!(
            *held[1].body,
            json!({"session": "there", "title": "π - walgit", "machine": "kestrel"})
        );

        store
            .remove_presence("here", "kestrel")
            .expect("asking to remove this machine's session is quiet");
        store
            .remove_presence("there", "tern")
            .expect("asking for another machine's is quiet");
        assert_eq!(
            store.presences().len(),
            2,
            "neither was another machine's to remove"
        );
        store
            .remove_presence("there", "kestrel")
            .expect("the session elsewhere is let go");
        let left: Vec<String> = store
            .presences()
            .into_iter()
            .map(|presence| presence.session)
            .collect();
        assert_eq!(left, ["here"]);
    }

    #[test]
    fn a_session_elsewhere_let_go_is_kept_as_gone_for_a_week() {
        let (_dir, store) = store();
        let there = json!({"session": "there", "quest": "QEST-20261007-WCJQSG"});
        store
            .put_presence("there", "kestrel", &there)
            .expect("the session elsewhere is kept");
        assert!(
            store.gone().is_empty(),
            "nothing is gone while it is carried"
        );
        store
            .remove_presence("there", "kestrel")
            .expect("the session elsewhere is let go");
        let gone = store.gone();
        assert_eq!(gone.len(), 1, "it is kept once let go");
        assert_eq!(gone[0].session, "there");
        assert_eq!(gone[0].elsewhere.as_deref(), Some("kestrel"));
        assert!(!gone[0].lives, "what is gone lives no more");
        assert_eq!(gone[0].body["quest"], "QEST-20261007-WCJQSG");
        assert!(
            store.presences().is_empty(),
            "what is gone is nowhere the mesh's sessions read"
        );

        let old = now() - GONE_KEPT - 1;
        let kept = json!({"old": {"at": old, "presence": {"session": "old"}}});
        write_whole(&store.claims, "tern.gone", &kept).expect("an old one is written");
        assert_eq!(
            store.gone().len(),
            1,
            "one let go over a week ago isn't read"
        );
        let later = json!({"session": "later"});
        store
            .put_presence("later", "tern", &later)
            .expect("tern's session is kept");
        store
            .remove_presence("later", "tern")
            .expect("tern's session is let go");
        let tern: Value = read(&store.claims.join("tern.gone")).expect("tern's are kept");
        assert_eq!(
            tern.as_object()
                .map(|kept| kept.keys().cloned().collect::<Vec<_>>()),
            Some(vec!["later".to_owned()]),
            "keeping another lets go of those over a week old"
        );
    }

    /// Has `store` keep a session of `machine`'s and let it go, as its
    /// link does when the machine says the session ended.
    fn let_go(store: &Folders, session: &str, machine: &str) {
        let body = json!({"session": session, "quest": "QEST-20261007-WCJQSG"});
        store
            .put_presence(session, machine, &body)
            .expect("the session elsewhere is kept");
        store
            .remove_presence(session, machine)
            .expect("the machine's session is let go");
    }

    /// Sets `folder`'s mode to `mode`. Where that passes the folder's
    /// group on to what is made in it, as a room's image makes the
    /// folder told, and this place refuses the bit, as a Nix build's
    /// sandbox refuses any change of mode that sets it, the mode is
    /// set without it: the store judges the folder by who may write in
    /// it alone, so the case holds either way.
    fn moded(folder: &Path, mode: u32) {
        use std::os::unix::fs::PermissionsExt as _;
        const GROUP_PASSED_ON: u32 = 0o2000;
        let set = |mode| fs::set_permissions(folder, fs::Permissions::from_mode(mode));
        match set(mode) {
            Err(error)
                if mode & GROUP_PASSED_ON != 0
                    && error.kind() == io::ErrorKind::PermissionDenied =>
            {
                set(mode & !GROUP_PASSED_ON).expect("made so, but for its group passed on");
            }
            other => other.expect("made so"),
        }
    }

    /// A folder made beside `store`'s as `mode` says, and named by its
    /// claims as where sessions gone are written too.
    fn folder_told(dir: &Path, store: &Folders, mode: u32) -> PathBuf {
        let told = dir.join("told");
        fs::create_dir(&told).expect("the folder told is there");
        moded(&told, mode);
        std::os::unix::fs::symlink(&told, store.claims.join(".gone-told"))
            .expect("the claims name it");
        told
    }

    // A room's claims are its node's account's alone, so a session
    // there could read of no session elsewhere that it had ended, and
    // took one never told for one gone (the link cell's first row:
    // the harness's reading of sessions gone, on rooms).
    #[test]
    fn a_session_let_go_is_written_as_gone_to_the_folder_the_claims_name_too() {
        use std::os::unix::fs::PermissionsExt as _;
        let (dir, store) = store();
        let told = folder_told(dir.path(), &store, 0o750);
        let_go(&store, "there", "tern");
        let kept = |file: &str| read::<Value>(&store.claims.join(file));
        assert!(kept("tern.gone").is_some(), "kept in the claims");
        assert_eq!(
            read::<Value>(&told.join("tern.gone")),
            kept("tern.gone"),
            "and written whole to the folder the claims name as well"
        );
        let mode = fs::metadata(told.join("tern.gone")).map(|file| file.permissions().mode());
        assert_eq!(
            mode.expect("it is there") & 0o777,
            0o640,
            "for its group to read and no other, opened so after it is \
             made, whatever this process masks (000005 F11 and F27)"
        );

        // A link that runs apart from its node opens a store of its
        // own over the same folders, and lets sessions go itself: it
        // writes there as much (the round on this change, 000002 F1,
        // F12 and F17).
        let apart = Folders::open(&dir.path().join("mesh"), &dir.path().join("claims"));
        let_go(&apart.expect("the folders open"), "other", "tern");
        let both = read::<BTreeMap<String, Value>>(&told.join("tern.gone")).unwrap_or_default();
        assert_eq!(
            both.keys().collect::<Vec<_>>(),
            ["other", "there"],
            "each session of tern's gone, written whole"
        );
        assert_eq!(read::<Value>(&told.join("tern.gone")), kept("tern.gone"));

        // A folder emptied since, as one a restart makes anew is,
        // gets each machine's again as the next session is let go
        // (F2, F16 and F19).
        fs::remove_file(told.join("tern.gone")).expect("emptied");
        let_go(&store, "kite01", "kestrel");
        for file in ["tern.gone", "kestrel.gone"] {
            assert!(kept(file).is_some(), "{file} is kept in the claims");
            assert_eq!(read::<Value>(&told.join(file)), kept(file), "{file}");
        }
        let left = fs::read_dir(&told).expect("the folder lists");
        let mut left: Vec<_> = left.flatten().map(|file| file.file_name()).collect();
        left.sort();
        assert_eq!(
            left,
            ["kestrel.gone", "tern.gone"],
            "nothing staged is left beside them"
        );
    }

    // Such a folder is written in only while it is this account's
    // and no other may write in it: where another may, what stands
    // at a name there may be a link out of it, as the one left here
    // is, which is then written over and never through (000002 F3,
    // F10, F13, F14 and F20; 000005 F12, F13 and F15). Neither that
    // nor a folder that isn't there is in the way of letting a
    // session go, and each is said.
    #[test]
    fn a_folder_the_claims_name_is_written_in_only_while_no_other_account_may() {
        use std::os::unix::fs::PermissionsExt as _;
        let (dir, store) = store();
        let told = folder_told(dir.path(), &store, 0o770);
        let outside = dir.path().join("outside");
        fs::write(&outside, "another's").expect("a file outside the folder is there");
        std::os::unix::fs::symlink(&outside, told.join("tern.gone")).expect("a link is left");
        let a_link =
            || fs::symlink_metadata(told.join("tern.gone")).is_ok_and(|at| at.is_symlink());
        for (session, mode) in [("there", 0o770), ("where", 0o757)] {
            fs::set_permissions(&told, fs::Permissions::from_mode(mode)).expect("made so");
            let_go(&store, session, "tern");
            assert!(
                a_link(),
                "nothing is written where another may write, {mode:o}"
            );
        }
        assert_eq!(store.gone().len(), 2, "each is kept as gone in the claims");
        assert_eq!(said_with(".gone-told"), 2, "and each refusal is said");

        moded(&told, 0o2750);
        let_go(&store, "other", "tern");
        assert!(!a_link(), "the link is written over");
        assert_eq!(
            read::<Value>(&told.join("tern.gone")),
            read::<Value>(&store.claims.join("tern.gone")),
            "written there once only its own account may write in it"
        );
        assert_eq!(
            fs::read_to_string(&outside).ok().as_deref(),
            Some("another's"),
            "and never through it: what it led to is as it was"
        );
        assert_eq!(
            said_with(".gone-told"),
            2,
            "a write that went well says nothing"
        );

        fs::remove_dir_all(&told).expect("the folder is taken away");
        let_go(&store, "third", "tern");
        assert_eq!(
            store.gone().len(),
            4,
            "a name that leads nowhere is in the way of no letting go"
        );
        assert_eq!(said_with(".gone-told"), 3, "and it is said");
    }

    // One file the folder can't take is in the way of no other and
    // leaves nothing staged there, and a copy that is behind the
    // claims', as where a write failed once or two wrote at once, is
    // written again with the next session let go (000005 F3, F4,
    // F5, F14, F17, F21, F22 and F24).
    #[test]
    fn a_file_the_folder_cant_take_is_in_the_way_of_no_other() {
        let (dir, store) = store();
        let told = folder_told(dir.path(), &store, 0o2750);
        let_go(&store, "kite01", "kestrel");
        let kept = |file: &str| read::<Value>(&store.claims.join(file));
        assert_eq!(
            read::<Value>(&told.join("kestrel.gone")),
            kept("kestrel.gone")
        );
        // kestrel's copy there falls behind; tern's name there is a
        // folder that holds a file, which no rename takes the place
        // of; and osprey's in the claims is no plain file.
        fs::write(told.join("kestrel.gone"), "{}").expect("a copy behind stands there");
        fs::create_dir(told.join("tern.gone"))
            .and_then(|()| fs::write(told.join("tern.gone").join("in"), ""))
            .expect("a folder has tern's name there");
        fs::create_dir(store.claims.join("osprey.gone")).expect("osprey's is no file");
        let_go(&store, "there", "tern");
        assert_eq!(store.gone().len(), 2, "the session is let go all the same");
        assert_eq!(
            read::<Value>(&told.join("kestrel.gone")),
            kept("kestrel.gone"),
            "the copy behind is written again, whichever was tried first"
        );
        let left = fs::read_dir(&told).expect("the folder lists");
        let mut left: Vec<_> = left.flatten().map(|file| file.file_name()).collect();
        left.sort();
        assert_eq!(
            left,
            ["kestrel.gone", "tern.gone"],
            "and nothing staged is left beside them"
        );
        let lines = crate::lines::said();
        let said: Vec<_> = lines
            .iter()
            .filter(|line| line.contains(".gone-told"))
            .collect();
        assert_eq!(said.len(), 1, "said once: {said:?}");
        assert!(
            said.iter()
                .any(|line| line.contains("tern.gone") || line.contains("osprey.gone")),
            "naming a file that failed: {said:?}"
        );
    }

    #[test]
    fn a_session_out_of_reach_keeps_when_it_was_last_vouched_for() {
        let (_dir, store) = store();
        let there = json!({"session": "there"});
        store
            .put_presence("there", "kestrel", &there)
            .expect("the session elsewhere is kept");
        let file = store.presence().join("there.json");
        let vouched = SystemTime::UNIX_EPOCH + Duration::from_secs(1_793_046_604);
        fs::File::options()
            .append(true)
            .open(&file)
            .and_then(|file| file.set_modified(vouched))
            .expect("its time is set");

        store
            .mark_unreachable("there", "kestrel", 7, Some(8), i64::MAX)
            .expect("marked");
        store
            .mark_unreachable("there", "kestrel", 9, Some(10), i64::MAX)
            .expect("marked again");
        let held = store.presences();
        assert_eq!(
            held[0].unreachable_since,
            Some(7),
            "it is out of reach since it was first marked"
        );
        assert_eq!(
            held[0].body[UNREACHABLE_SEEN],
            json!(8),
            "as it was first seen"
        );
        assert_eq!(
            fs::metadata(&file).and_then(|meta| meta.modified()).ok(),
            Some(vouched),
            "the file keeps when a link last said it stands"
        );

        let mut naming = json!({"session": "there", "owner": {"pid": 1}});
        naming[UNREACHABLE] = json!(3);
        naming[UNREACHABLE_SEEN] = json!(4);
        naming[UNREACHABLE_SEEN_FOR] = json!(5);
        store
            .put_presence("there", "kestrel", &naming)
            .expect("carried again");
        let held = store.presences();
        assert_eq!(
            held[0].unreachable_since, None,
            "a link carrying it again has reached its machine"
        );
        assert_eq!(
            [UNREACHABLE, UNREACHABLE_SEEN, UNREACHABLE_SEEN_FOR, "owner"]
                .map(|field| held[0].body[field].clone()),
            [Value::Null, Value::Null, Value::Null, Value::Null],
            "and no time or owner the body names stands, as in the store in memory"
        );

        // As an older node left it: out of reach, with no time it was seen.
        let mut older = json!({"session": "there"});
        older[MACHINE] = json!("kestrel");
        older[UNREACHABLE] = json!(5);
        fs::write(&file, older.to_string()).expect("an older mark");
        store
            .mark_unreachable("there", "kestrel", 9, Some(10), i64::MAX)
            .expect("seen at this start");
        let held = store.presences();
        assert_eq!(
            (
                held[0].unreachable_since,
                held[0].body[UNREACHABLE_SEEN].clone()
            ),
            (Some(5), json!(10)),
            "an older mark keeps since when and gains when it was seen"
        );
    }

    /// A stop whose sweep fails still sweeps and puts away what its run saw
    /// of every other machine, then says the sweep's failure; a machine it
    /// can't claim keeps this run's sight.
    #[test]
    fn a_stop_puts_away_though_its_sweep_fails() {
        let (_dir, store) = store();
        // wren is left unseen, as a link apart from the node leaves a drop,
        // so only the stop's sweep gives it a sight to put away.
        for (session, machine, seen) in [("s1", "kestrel", Some(3)), ("s2", "wren", None)] {
            store
                .put_presence(session, machine, &json!({"session": session}))
                .expect("carried");
            store
                .mark_unreachable(session, machine, 8, seen, i64::MAX)
                .expect("marked");
        }
        // kestrel's claim can't be made, so the sweep fails on it, sorted
        // before wren, and the put-away can't claim it either.
        fs::create_dir_all(store.claims.join("kestrel.lock")).expect("in its way");

        assert!(
            crate::store::stop_seeing_out_of_reach(&store, 0, 20).is_err(),
            "the sweep's failure is said"
        );
        let body = |session: &str| {
            store
                .presences()
                .into_iter()
                .find(|one| one.session == session)
                .map(|one| one.body)
                .expect("kept")
        };
        let (s1, s2) = (body("s1"), body("s2"));
        assert_eq!(
            (
                s1[UNREACHABLE_SEEN].clone(),
                s1[UNREACHABLE_SEEN_FOR].clone()
            ),
            (json!(8), Value::Null),
            "kestrel, unclaimed, keeps this run's sight, never before its drop"
        );
        assert_eq!(
            (
                s2[UNREACHABLE_SEEN].clone(),
                s2[UNREACHABLE_SEEN_FOR].clone()
            ),
            (Value::Null, json!(12)),
            "and what this run saw of wren is put away all the same"
        );
    }

    /// A claim let go is free at once, though a process started while it
    /// was held still has its file open, as one another test's thread
    /// forks keeps it until its exec. Else a stop's put-away, claiming
    /// wren just after its sweep let it go, judges a link to hold it.
    #[test]
    fn a_claim_let_go_is_free_though_a_process_started_meanwhile_holds_its_file() {
        let (_dir, store) = store();
        let held = store.held("wren").expect("claimed").expect("free");
        // The copy a fork takes of each file open.
        let forked = held.0.try_clone().expect("copied");
        drop(held);
        assert!(
            store.claim("wren").expect("claimed").is_some(),
            "wren, let go, is free while the fork's copy is still open"
        );
        drop(forked);
    }

    /// A link running apart from the node marks only when the link went,
    /// keeping an older mark's time and the file's; a sight is never before
    /// the drop it kept.
    #[test]
    fn a_link_apart_from_the_node_marks_only_when_it_went() {
        let (_dir, store) = store();
        store
            .put_presence("there", "kestrel", &json!({"session": "there"}))
            .expect("the session elsewhere is kept");
        let file = store.presence().join("there.json");
        let vouched = SystemTime::UNIX_EPOCH + Duration::from_secs(1_793_046_604);
        fs::File::options()
            .append(true)
            .open(&file)
            .and_then(|file| file.set_modified(vouched))
            .expect("its time is set");
        let body = || store.presences()[0].body.clone();
        let marks = || {
            (
                body()[UNREACHABLE].clone(),
                body()[UNREACHABLE_SEEN].clone(),
            )
        };

        store
            .mark_unreachable("there", "kestrel", 7, None, i64::MAX)
            .expect("marked apart from the node");
        assert_eq!(marks(), (json!(7), Value::Null), "when it went, unseen");
        assert_eq!(
            fs::metadata(&file).and_then(|meta| meta.modified()).ok(),
            Some(vouched),
            "keeping the file's time"
        );
        store
            .mark_unreachable("there", "kestrel", 9, None, i64::MAX)
            .expect("marked again");
        assert_eq!(marks(), (json!(7), Value::Null), "the first drop kept");
        store
            .mark_unreachable("there", "kestrel", 9, Some(3), i64::MAX)
            .expect("seen by a clock behind");
        assert_eq!(marks(), (json!(7), json!(7)), "seen no sooner than it went");
    }

    // A far session's presence taken away behind the store and laid
    // again is read as it then lies: nothing its machine said of the
    // one before is read over it.
    #[test]
    fn a_far_presence_laid_again_is_read_as_it_lies() {
        let (_dir, store) = store();
        let read = || {
            let all = store.presences();
            all.first().map(|one| one.body["at"].clone())
        };
        for at in ["2026-12-08T11:00:00Z", "2026-12-08T11:01:00Z"] {
            let says = json!({"session": "there", "at": at});
            (store.put_presence("there", "kestrel", &says)).expect("its machine's word is kept");
            assert_eq!(read(), Some(json!(at)), "read as its machine said it");
        }
        let file = store.presence().join("there.json");
        fs::remove_file(&file).expect("taken away");
        assert_eq!(read(), None, "taken away, it is read as none");
        let earlier = "2026-12-08T10:00:00Z";
        let laid = json!({"session": "there", "machine": "kestrel", "at": earlier});
        fs::write(&file, laid.to_string()).expect("laid again");
        assert_eq!(read(), Some(json!(earlier)), "laid again, as it lies");
    }

    // A far session's presence said again with its `at` alone moved is
    // vouched for by its file's time and not written: of 992 presences
    // one machine's node wrote in a minute on 8 December, 464 were the
    // size they had been, as one whose stamp alone moved is. Anything
    // else that moved is written whole, a word no longer said among
    // it, as is an `at` five minutes on from the one written, one that
    // went back, one that reads as no time, and one whose file can't
    // be touched.
    #[test]
    fn a_far_presence_whose_stamp_alone_moved_is_vouched_for_unwritten() {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let (_dir, store) = store();
        let put = |at: &str, step: Option<&str>| {
            let mut says = json!({"session": "there", "at": at});
            if let Some(step) = step {
                says["step"] = json!(step);
            }
            store
                .put_presence("there", "kestrel", &says)
                .expect("its machine's word of it is kept");
        };
        let file = store.presence().join("there.json");
        // The file as it stands: which it is, and its `at` and `step`.
        let written = || {
            let body = fs::read(&file).expect("its file is there");
            let body: Value = serde_json::from_slice(&body).expect("a presence");
            let which = fs::metadata(&file).expect("its file is there").ino();
            (which, body["at"].clone(), body["step"].clone())
        };
        put("2026-12-08T11:00:00Z", Some("a"));
        let first = written();
        age(&file);
        put("2026-12-08T11:01:00Z", Some("a"));
        assert_eq!(written(), first, "a stamp alone isn't written");
        assert_ne!(time(&file), Some(aged()), "its file's time says it stands");
        put("2026-12-08T11:04:59Z", Some("a"));
        put("2026-12-08T11:04:59Z", Some("a"));
        assert_eq!(written(), first, "nor one under five minutes on, twice");
        put("2026-12-08T11:05:00Z", Some("a"));
        let fifth = written();
        assert_eq!(fifth.1, json!("2026-12-08T11:05:00Z"), "five minutes on");
        assert_ne!(fifth.0, first.0, "is written, as another file");
        put("2026-12-08T11:05:30Z", Some("b"));
        let more = (json!("2026-12-08T11:05:30Z"), json!("b"));
        assert_eq!((written().1, written().2), more, "more than its stamp");
        put("2026-12-08T11:06:00Z", None);
        let less = (json!("2026-12-08T11:06:00Z"), Value::Null);
        assert_eq!((written().1, written().2), less, "a word said no more");
        put("2026-12-08T11:05:00Z", None);
        assert_eq!(written().1, json!("2026-12-08T11:05:00Z"), "one gone back");
        put("no time", None);
        assert_eq!(written().1, json!("no time"), "one that reads as no time");
        put("2026-12-08T11:05:10Z", None);
        assert_eq!(written().1, json!("2026-12-08T11:05:10Z"), "one over it");
        // Root opens any file, so there it is touched as any is.
        if !rustix::process::geteuid().is_root() {
            fs::set_permissions(&file, fs::Permissions::from_mode(0o444)).expect("shut");
            put("2026-12-08T11:06:10Z", None);
            let shut = json!("2026-12-08T11:06:10Z");
            assert_eq!(written().1, shut, "one whose file can't be touched");
        }
    }

    // What reads this store reads the `at` a machine last said, written
    // or not: the node dates a session's leaving by it and orders two
    // machines' words of one session by it. Each such word is told, as a
    // write is by the watch. The record kept as the session is let
    // go holds it, a word refused after it leaving it so, and a mark
    // of out of reach writes it. It is read over that machine's word
    // alone, and a store opened over the folders again reads what
    // was written. It runs under a runtime though it waits on
    // nothing: off Linux the store's watch judges its sessions from a
    // task on one, and is refused where there is none.
    #[tokio::test]
    async fn a_far_stamp_left_unwritten_is_read_as_it_was_said() {
        let (dir, store) = store();
        let put = |session: &str, at: &str| {
            let says = json!({"session": session, "at": at});
            (store.put_presence(session, "kestrel", &says)).expect("its machine's word is kept");
        };
        let file = |session: &str| store.presence().join(format!("{session}.json"));
        let written = |session: &str| {
            let body = fs::read(file(session)).expect("its file is there");
            let body: Value = serde_json::from_slice(&body).expect("a presence");
            body["at"].clone()
        };
        let read = |store: &Folders, session: &str| {
            let all = store.presences();
            let one = all.iter().find(|one| one.session == session);
            one.expect("it is read").body["at"].clone()
        };
        let (first, said) = ("2026-12-08T11:00:00Z", "2026-12-08T11:04:00Z");
        for session in ["gone", "marked", "stays"] {
            put(session, first);
            assert_eq!(read(&store, session), json!(first), "{session} as written");
            put(session, "2026-12-08T11:02:00Z");
            let next = json!("2026-12-08T11:02:00Z");
            assert_eq!(read(&store, session), next, "then as said");
            put(session, said);
            assert_eq!(written(session), json!(first), "{session} is unwritten");
            assert_eq!(read(&store, session), json!(said), "and read as said");
        }
        // Watched only from here. A touch is no change the watch
        // tells, so where none from before the watch is told either,
        // as on Linux, the change is the store's own word.
        let mut changes = store.changes().expect("the store tells its changes");
        put("stays", "2026-12-08T11:04:30Z");
        let told = changes.changes.try_recv();
        assert_eq!(told, Ok(Change::Presence), "a stamp alone is told");
        let large = json!({"session": "gone", "at": "2026-12-08T11:04:30Z",
                           "step": "x".repeat(PRESENCE_MOST)});
        let refused = store.put_presence("gone", "kestrel", &large);
        assert!(refused.is_err(), "a word too large is refused");
        store.remove_presence("gone", "kestrel").expect("let go");
        let gone = store.gone();
        assert_eq!(gone.len(), 1, "one is kept as gone");
        assert_eq!(gone[0].body["at"], json!(said), "dated by the last kept");
        store
            .mark_unreachable("marked", "kestrel", 7, None, i64::MAX)
            .expect("marked out of reach");
        assert_eq!(written("marked"), json!(said), "a mark writes it");
        let (mesh, claims) = (dir.path().join("mesh"), dir.path().join("claims"));
        let again = Folders::open(&mesh, &claims).expect("the folders open again");
        assert_eq!(read(&again, "stays"), json!(first), "what was written");
        let anothers = json!({"session": "stays", "machine": "tern", "at": first});
        fs::write(file("stays"), anothers.to_string()).expect("another's word");
        assert_eq!(read(&store, "stays"), json!(first), "never over another's");
    }

    #[test]
    fn a_stop_puts_away_what_it_saw_and_a_start_sees_afresh() {
        let (_dir, store) = store();
        store
            .put_presence("there", "kestrel", &json!({"session": "there"}))
            .expect("the session elsewhere is kept");
        let file = store.presence().join("there.json");
        let vouched = SystemTime::UNIX_EPOCH + Duration::from_secs(1_793_046_604);
        let modified = || fs::metadata(&file).and_then(|meta| meta.modified()).ok();
        fs::File::options()
            .append(true)
            .open(&file)
            .and_then(|file| file.set_modified(vouched))
            .expect("its time is set");
        store
            .mark_unreachable("there", "kestrel", 7, Some(8), i64::MAX)
            .expect("marked");

        store
            .put_away_unreachable("there", "kestrel", 20)
            .expect("put away as the node stops");
        let body = || store.presences()[0].body.clone();
        assert_eq!(
            (
                body()[UNREACHABLE_SEEN].clone(),
                body()[UNREACHABLE_SEEN_FOR].clone()
            ),
            (Value::Null, json!(12)),
            "seen from 8 to the stop at 20, and no longer seen"
        );
        assert_eq!(modified(), Some(vouched), "the file keeps its time");
        let sweep = || {
            let before = jiff::Timestamp::now().as_millisecond();
            crate::store::out_of_reach_of_unclaimed(&store, before).expect("swept at a start");
            before..=jiff::Timestamp::now().as_millisecond()
        };
        let started = sweep();
        assert!(
            body()[UNREACHABLE_SEEN]
                .as_i64()
                .is_some_and(|seen| started.contains(&seen)),
            "the next start sees it gone from then"
        );
        assert_eq!(
            (
                body()[UNREACHABLE].clone(),
                body()[UNREACHABLE_SEEN_FOR].clone(),
                modified()
            ),
            (json!(7), json!(12), Some(vouched)),
            "keeping since when, what the stopped run saw, and the file's time"
        );

        // As an older node left it: out of reach, with no time it was seen.
        let mut older = json!({"session": "there"});
        older[MACHINE] = json!("kestrel");
        older[UNREACHABLE] = json!(5);
        fs::write(&file, older.to_string()).expect("an older mark");
        fs::File::options()
            .append(true)
            .open(&file)
            .and_then(|file| file.set_modified(vouched))
            .expect("its time is set");
        let started = sweep();
        assert!(
            body()[UNREACHABLE_SEEN]
                .as_i64()
                .is_some_and(|seen| started.contains(&seen)),
            "the start's sweep sees an older node's mark from then"
        );
        assert_eq!(
            (store.presences()[0].unreachable_since, modified()),
            (Some(5), Some(vouched)),
            "and keeps when it went out of reach, and the file's time"
        );
    }

    #[test]
    fn no_machine_writes_over_a_session_not_its_own() {
        let (_dir, store) = store();
        let here = json!({"session": "here", "owner": {"pid": std::process::id()}});
        write_whole(&store.presence(), "here.json", &here)
            .expect("this machine's session is written");
        let claimed = json!({"session": "here", "title": "not yours"});
        assert!(
            store.put_presence("here", "kestrel", &claimed).is_err(),
            "this machine's own"
        );
        let there = json!({"session": "there"});
        store
            .put_presence("there", "kestrel", &there)
            .expect("the Mac's own session is kept");
        assert!(
            store.put_presence("there", "tern", &there).is_err(),
            "another machine's"
        );
        let other = json!({"session": "other"});
        assert!(
            store.put_presence("there", "kestrel", &other).is_err(),
            "a body naming another session"
        );
        assert_eq!(store.presences().len(), 2, "nothing was written over");
    }

    #[test]
    fn a_session_carried_away_and_running_there_takes_the_place_of_its_end_here() {
        let (_dir, store) = store();
        let pid = std::process::id().cast_signed();
        let here = json!({"session": "moved", "owner": {"pid": pid}, "title": "was here"});
        write_whole(&store.presence(), "moved.json", &here)
            .expect("this machine's session is written");
        let change = json!({"kind": "change", "subject": "core.nix:flake.nix"});
        let own = json!({"session": "moved", "leases": [change]});
        write_whole(&store.leases(), "moved.json", &own).expect("its holding here");
        store.ended(pid);

        let there = json!({"session": "moved", "title": "runs there"});
        store
            .put_presence("moved", "kestrel", &there)
            .expect("its file here ended, so the machine it runs on now speaks for it");
        store
            .put_leases("moved", "kestrel", std::slice::from_ref(&change))
            .expect("and for the leases it holds");
        let held = store.presences();
        assert!(
            matches!(held.as_slice(), [one] if one.elsewhere.as_deref() == Some("kestrel")
                && one.lives && one.body["title"] == "runs there"),
            "it stands where it runs: {held:?}"
        );
        assert_eq!(
            store.holdings(),
            [json!({"session": "moved", "leases": [change], "machine": "kestrel"})],
            "its leases are the Mac's"
        );
        assert!(
            store.put_presence("moved", "tern", &there).is_err(),
            "but no third machine speaks for it"
        );

        store.present(pid);
        write_whole(&store.presence(), "moved.json", &here).expect("it runs here again");
        assert!(
            store.put_presence("moved", "kestrel", &there).is_err(),
            "and while it lives here, this machine alone speaks for it"
        );
    }

    #[test]
    fn no_machine_speaks_for_a_session_parked_here_this_boot() {
        let (_dir, store) = store();
        let pid = std::process::id().cast_signed();
        let parked = |boot: Option<String>| {
            json!({"session": "dozing", "state": "parked",
                   "owner": {"pid": pid, "bootId": boot}})
        };
        write_whole(&store.presence(), "dozing.json", &parked(boot_id()))
            .expect("this machine's session is written");
        store.ended(pid);
        let there = json!({"session": "dozing", "title": "runs there"});
        let refused = store.put_presence("dozing", "kestrel", &there);
        assert_eq!(
            refused.map_err(|error| error.kind()),
            Err(io::ErrorKind::PermissionDenied),
            "its holder starts it again here"
        );

        write_whole(
            &store.presence(),
            "dozing.json",
            &parked(Some("an-earlier-boot".to_owned())),
        )
        .expect("parked before the machine restarted");
        store
            .put_presence("dozing", "kestrel", &there)
            .expect("a park of an earlier boot has no holder left, so the Mac speaks for it");
    }

    #[test]
    fn no_machine_speaks_for_a_session_its_host_here_woke_this_boot() {
        let (_dir, store) = store();
        // As a pi host writes a session it woke, before its pi names
        // itself: no owner, listening, and the boot it was parked in.
        let woken = |boot: Option<String>| {
            json!({"session": "waking", "state": "listening", "boot": boot,
                   "at": jiff::Timestamp::now().to_string(),
                   "hosted": {"host": "lent", "conversation": "waking"}})
        };
        write_whole(&store.presence(), "waking.json", &woken(boot_id()))
            .expect("this machine's session is written");
        let there = json!({"session": "waking", "title": "runs there"});
        let refused = store.put_presence("waking", "kestrel", &there);
        assert_eq!(
            refused.map_err(|error| error.kind()),
            Err(io::ErrorKind::PermissionDenied),
            "its pi is starting here"
        );

        write_whole(
            &store.presence(),
            "waking.json",
            &woken(Some("an-earlier-boot".to_owned())),
        )
        .expect("woken before the machine restarted");
        store
            .put_presence("waking", "kestrel", &there)
            .expect("a wake of an earlier boot has no host left, so the Mac speaks for it");
    }

    #[test]
    fn a_sessions_leases_elsewhere_are_kept_apart_from_this_machines_and_go_with_it() {
        let (_dir, store) = store();
        let change = json!({"kind": "change", "subject": "core.nix:flake.nix",
                            "since": "s", "until": "u"});
        let own = json!({"session": "here", "leases": [change]});
        write_whole(&store.leases(), "here.json", &own).expect("this machine's holding");
        assert!(
            store
                .put_leases("here", "kestrel", std::slice::from_ref(&change))
                .is_err(),
            "a holding of this machine's is never written over"
        );
        store
            .put_presence("there", "kestrel", &json!({"session": "there"}))
            .expect("the Mac's session is kept");
        store
            .put_leases("there", "kestrel", std::slice::from_ref(&change))
            .expect("and its leases");
        assert!(
            store.put_leases("there", "tern", &[]).is_err(),
            "nor is another machine's let go"
        );
        let carried = read::<Value>(&store.leases().join("there.json")).expect("written");
        assert_eq!(
            carried,
            json!({"session": "there", "leases": [change], "machine": "kestrel"}),
            "held as the mesh holds a peer's, marked as the Mac's"
        );
        store.remove_presence("there", "kestrel").expect("let go");
        assert_eq!(
            store.holdings(),
            vec![own],
            "its leases go with it, and this machine's stay"
        );
    }

    // At a room's take on 8 December 2026 home's links to up to three
    // other rooms ended, seven takes of seven, on the far end's word
    // `"SESSION" holds leases of TAKER's, not HOME's`, and came back
    // five seconds on to judge again what they had held back: the end
    // of a session let its presence go and then refused, for leases
    // another machine told of it, which were never its to let go.
    #[test]
    fn a_sessions_end_leaves_the_leases_another_machine_told_of_it() {
        let (_dir, store) = store();
        let change = json!({"kind": "change", "subject": "core.nix:flake.nix",
                            "since": "s", "until": "u"});
        store
            .put_presence("there", "kestrel", &json!({"session": "there"}))
            .expect("the Mac's session is kept");
        store
            .put_leases("there", "tern", std::slice::from_ref(&change))
            .expect("no holding stood, so tern's word of its leases is kept");
        let ended = store.remove_presence("there", "kestrel");
        assert!(
            ended.is_ok(),
            "the end of a session whose leases another machine told is refused: {ended:?}"
        );
        assert!(held_of(&store, "there").is_none(), "its presence is let go");
        assert!(
            leases_of(&store, "there", "tern"),
            "and the leases tern told stand, as they were never the Mac's"
        );
    }

    /// Holds `store` to what [`Store::presence_moved`] says of an
    /// end: the count stays across one that lets nothing go, a
    /// session never kept or one kept as another machine's, and has
    /// moved once one that lets a presence go returns.
    fn moves_only_where_an_end_lets_go(store: &impl Store) {
        store
            .put_presence("there", "kestrel", &json!({"session": "there"}))
            .expect("the Mac's session is kept");
        let before = store.presence_moved();
        (store.remove_presence("never", "kestrel")).expect("an end of a session never kept");
        (store.remove_presence("there", "tern")).expect("an end as another machine's");
        assert_eq!(
            store.presence_moved(),
            before,
            "an end that let nothing go moved the count of presence"
        );
        (store.remove_presence("there", "kestrel")).expect("let go");
        assert_ne!(
            store.presence_moved(),
            before,
            "an end that let a presence go left the count where it was"
        );
    }

    // Council 000152 (F2, F7, F11): a link reads the count on either
    // side of an end it hears, to drop what it read of the sessions
    // gone only where the end let one go, and nothing held either
    // store to that. A store moving it for an end of none has every
    // such end buy a reading of the record again; one that moves it
    // after the call returns has a real end missed.
    #[test]
    fn the_count_of_presence_moves_across_an_end_only_where_it_lets_one_go() {
        let (_dir, store) = store();
        moves_only_where_an_end_lets_go(&store);
    }

    #[test]
    fn the_fakes_count_of_presence_moves_across_an_end_only_where_it_lets_one_go() {
        moves_only_where_an_end_lets_go(&crate::store::memory::Memory::default());
    }

    // Council 000152 (F1): the presence goes before the leases are
    // let go, so an end can let a session go and answer an error. The
    // count has moved by then, which is how a link learns the session
    // went though its end failed.
    #[test]
    fn an_end_that_fails_once_the_presence_went_has_moved_the_count_of_presence() {
        let (_dir, store) = store();
        store
            .put_presence("there", "kestrel", &json!({"session": "there"}))
            .expect("the Mac's session is kept");
        // A file where the leases' folder would be opens as no folder.
        let leases = store.leases();
        let _ = fs::remove_dir_all(&leases);
        fs::write(&leases, b"").expect("a file in the folder's place");
        let before = store.presence_moved();
        let ended = store.remove_presence("there", "kestrel");
        assert!(ended.is_err(), "its leases couldn't be let go: {ended:?}");
        assert!(held_of(&store, "there").is_none(), "its presence is let go");
        assert!(
            store.gone().iter().any(|gone| gone.session == "there"),
            "and it is kept among the sessions gone, which a reading anew finds"
        );
        assert_ne!(
            store.presence_moved(),
            before,
            "an end that let a presence go and then failed left the count where it was"
        );
    }

    #[test]
    fn the_fakes_end_that_fails_late_has_let_the_presence_go_and_moved_the_count() {
        let store = crate::store::memory::Memory::default();
        store
            .put_presence("there", "kestrel", &json!({"session": "there"}))
            .expect("the Mac's session is kept");
        store.fail_removes_late(true);
        let before = store.presence_moved();
        (store.remove_presence("never", "kestrel")).expect("an end of none fails in nothing");
        assert_eq!(store.presence_moved(), before, "and moves nothing");
        let ended = store.remove_presence("there", "kestrel");
        assert!(ended.is_err(), "the end fails as it was set to: {ended:?}");
        assert!(held_of(&store, "there").is_none(), "its presence is let go");
        assert!(
            store.gone().iter().any(|gone| gone.session == "there"),
            "and it is kept among the sessions gone, as the folders keep it"
        );
        assert_ne!(store.presence_moved(), before, "and the count has moved");
        assert_eq!(store.removes_failed(), 1, "the failure is counted");
        (store.remove_presence("there", "kestrel")).expect("tried again, nothing is left to fail");
    }

    #[test]
    fn a_claim_is_held_by_one_at_a_time() {
        let (_dir, store) = store();
        let first = store.claim("kestrel").expect("a claim can be asked for");
        assert!(first.is_some(), "the first claim is granted");
        assert!(
            store.claim("kestrel").expect("asked").is_none(),
            "a second waits"
        );
        assert!(
            store.claim("tern").expect("asked").is_some(),
            "another machine's is free"
        );
        drop(first);
        // A claim's lock belongs to its open file, and a process another
        // test forks holds a copy of every descriptor until it execs, so
        // the lock can outlast the drop for that instant. It comes free
        // once the copy closes.
        let deadline = Instant::now() + Duration::from_secs(5);
        let again = loop {
            let claim = store.claim("kestrel").expect("asked");
            if claim.is_some() || Instant::now() > deadline {
                break claim;
            }
            std::thread::yield_now();
        };
        assert!(again.is_some(), "a dropped claim is free again");
    }

    #[test]
    fn an_ask_writes_over_a_mark_that_is_no_mark() {
        let (_dir, store) = store();
        fs::write(store.claims.join("kestrel.newer"), "torn").expect("a garbled mark");
        assert_eq!(
            store.superseded("kestrel").map_err(|error| error.kind()),
            Err(io::ErrorKind::InvalidData),
            "the garbled mark is told apart from no ask"
        );
        store
            .supersede("kestrel")
            .expect("the ask is kept, as no link holds a mark it never parsed");
        assert!(
            store
                .superseded("kestrel")
                .expect("the mark reads now")
                .is_some(),
            "the ask's own mark stands in its place"
        );
    }

    // #650's look (B): one machine's carries told, read on their own.
    #[test]
    fn one_machines_carries_told_read_as_written_or_say_why_not() {
        let (_dir, store) = store();
        assert_eq!(
            store.told_carries_of("kestrel").expect("none told reads"),
            Vec::<Value>::new(),
            "none told reads as none"
        );
        let told = [json!({"session": "moved", "to": "tern"})];
        store
            .put_told_carries("kestrel", &told)
            .expect("the carries kept");
        assert_eq!(
            store.told_carries_of("kestrel").expect("they read"),
            told.to_vec(),
            "they read as told"
        );
        fs::write(store.claims.join(format!("kestrel{TOLD}")), "torn").expect("garbled");
        let garbled = store
            .told_carries_of("kestrel")
            .expect_err("a garbled file is no carries");
        assert_eq!(garbled.kind(), io::ErrorKind::InvalidData);
        assert!(
            garbled.to_string().contains(&format!("kestrel{TOLD}")),
            "the error names its file: {garbled}"
        );
    }

    // #649's round (F4, F10): a mark read as a file waited on a FIFO for
    // a writer that never came, holding the thread that read it.
    #[test]
    fn a_mark_that_is_no_plain_file_reads_as_garbled_and_never_waits() {
        let (_dir, store) = store();
        for mark in [
            "kestrel.newer",
            "kestrel.linked",
            "kestrel.admitted",
            "kestrel.held",
            "tern.lock",
            "tern.carries",
        ] {
            let made = std::process::Command::new("mkfifo")
                .arg(store.claims.join(mark))
                .status()
                .expect("mkfifo runs");
            assert!(made.success(), "the FIFO is made");
        }
        fs::create_dir(store.claims.join("osprey.newer")).expect("a folder for a mark");
        // Read off the test's thread, so a read that waits for a writer
        // fails the test in time rather than hanging it.
        let (told, heard) = std::sync::mpsc::channel();
        let reader = store.clone();
        std::thread::spawn(move || {
            told.send((
                reader.superseded("kestrel").map_err(|error| error.kind()),
                reader.linked_until("kestrel"),
                reader.admitted_at("kestrel"),
                reader.held_back("kestrel", 0),
                reader.superseded("osprey").map_err(|error| error.kind()),
                reader.supersede("kestrel").map_err(|error| error.kind()),
                reader.claim("tern").is_err(),
                reader.told_carries_of("tern").map_err(|error| error.kind()),
            ))
            .expect("the test waits");
        });
        let (newer, linked, admitted, held, folder, asked, lock, carries) = heard
            .recv_timeout(Duration::from_secs(30))
            .expect("a FIFO for a mark never holds the read");
        assert_eq!(newer, Err(io::ErrorKind::InvalidData), "a FIFO is no ask");
        assert_eq!((linked, admitted), (None, None), "a FIFO is no mark");
        assert!(held.is_empty(), "a FIFO holds nothing back");
        assert_eq!(
            folder,
            Err(io::ErrorKind::InvalidData),
            "a folder is no ask"
        );
        assert_eq!(asked, Ok(()), "an ask writes over a FIFO");
        assert!(lock, "a FIFO for the lock takes no claim");
        assert_eq!(
            carries,
            Err(io::ErrorKind::InvalidData),
            "a FIFO tells no carries"
        );
        assert!(
            store
                .superseded("kestrel")
                .expect("the mark reads now")
                .is_some(),
            "the ask's own mark stands in the FIFO's place"
        );
    }

    #[test]
    fn two_asks_for_a_claim_in_one_millisecond_are_told_apart() {
        let (_dir, store) = store();
        store.supersede("kestrel").expect("the first ask is kept");
        let first = store.superseded("kestrel").expect("the first ask reads");
        store.supersede("kestrel").expect("the second ask is kept");
        assert!(
            store.superseded("kestrel").expect("the second ask reads") > first,
            "the second ask's mark is later than the first's"
        );
    }

    // HBZALA 1563e184 and council 000037 (F3, F9, F24), 8 December
    // 2026: the link's cases of an end no hand's pin let in all run
    // on the tests' store, so the store a machine runs could have
    // written such an end's ask in the proved mark's file, which is
    // that fault back whole, and every case passed. Each kind of ask
    // moves its own file and leaves the other's as it stood.
    #[test]
    fn an_unproved_ask_and_a_proved_one_are_kept_in_files_apart() {
        let (_dir, store) = store();
        let (newer, unproved) = ("kestrel.newer", "kestrel.unproved");
        store
            .supersede_unproved("kestrel")
            .expect("the unproved ask is kept");
        let first = store.superseded_unproved("kestrel").expect("it reads");
        assert!(first.is_some(), "the unproved ask is marked");
        assert!(store.claims.join(unproved).is_file(), "in its own file");
        assert!(!store.claims.join(newer).exists(), "and in no other");
        let proved = store.superseded("kestrel").expect("the proved mark reads");
        assert_eq!(proved, None, "so no proved ask stands");

        store.supersede("kestrel").expect("the proved ask is kept");
        let proved = store.superseded("kestrel").expect("it reads");
        assert!(proved.is_some(), "the proved ask is marked");
        assert!(store.claims.join(newer).is_file(), "in its own file");
        let stood = store.superseded_unproved("kestrel").expect("it reads");
        assert_eq!(stood, first, "and the unproved ask is as it stood");

        store
            .supersede_unproved("kestrel")
            .expect("a second unproved ask is kept");
        let stood = store.superseded("kestrel").expect("the proved mark reads");
        assert_eq!(stood, proved, "which leaves the proved ask as it stood");
        let second = store.superseded_unproved("kestrel").expect("it reads");
        assert!(second > first, "and is later than the first of its kind");
    }

    /// Keeps four messages held back from kestrel, as of `now`: two sent
    /// within the week, one before it and one naming no time, and checks
    /// what `store` gives back.
    fn keeps_held_back_within_the_week(store: &impl Store) {
        let now = 1_793_046_604_647;
        let since = now - 7 * 24 * 60 * 60 * 1000;
        let fresh = format!("{}-16V6F4-1-0", now - 1000);
        let aging = format!("{}-16V6F4-1-1", since + 1000);
        let stale = format!("{}-16V6F4-1-2", since - 1000);
        let ids = BTreeSet::from([fresh.clone(), aging.clone(), stale, "unnamed".to_owned()]);
        store
            .keep_held_back("kestrel", &ids, since)
            .expect("what was held back is kept");

        assert_eq!(
            store.held_back("kestrel", since),
            BTreeSet::from([fresh.clone(), aging]),
            "those sent within the week are kept, and the rest dropped"
        );
        assert_eq!(
            store.held_back("kestrel", since + 2000),
            BTreeSet::from([fresh]),
            "one the week has passed since drops as it is read"
        );
        assert!(
            store.held_back("tern", since).is_empty(),
            "nothing is kept for a machine nothing was held back from"
        );
    }

    // Council 000127, on the change that keeps a record by what
    // isn't held: the record a build before that one wrote is a
    // list of ids, whenever each was sent, and it is the one every
    // node reads at its first link under a later build. It is
    // answered whole, whatever messages the store holds: pinned
    // ahead of that change, which must leave it so.
    #[test]
    fn a_record_an_older_build_wrote_is_answered_whole() {
        let (dir, store) = store();
        let sent = |ago: i64, nth: usize| format!("{}-OSPREY01-1-{nth}", now() - ago);
        let lately = sent(60_000, 0);
        let days_ago = sent(72 * 60 * 60 * 1000, 1);
        // One the store holds that the list doesn't name.
        let unnamed = sent(120_000, 2);
        let said = json!({"id": unnamed, "from": "OSPREY01", "text": "a line"});
        store.put_message(&unnamed, &said).expect("it is kept");
        let file = dir.path().join("claims").join("kestrel.held");
        fs::write(file, json!([lately, days_ago]).to_string()).expect("the record is written");
        assert_eq!(
            store.held_back("kestrel", 0),
            BTreeSet::from([lately, days_ago]),
            "each the list names, and nothing else"
        );
    }

    // Council 000131, on the pin above: it reads from no time, as
    // no link does, and one list. A list is cut to the week as it
    // is read, however often, an empty one holds none, one the
    // store holds a message of is answered as any other, and none
    // of them is said to be a record that can't be read.
    #[test]
    fn a_record_an_older_build_wrote_is_cut_to_the_week_and_read_unsaid() {
        let (dir, store) = store();
        let week = now() - 7 * 24 * 60 * 60 * 1000;
        let sent = |at: i64, nth: usize| format!("{at}-OSPREY01-1-{nth}");
        let (past, within) = (sent(week - 1000, 0), sent(week + 1000, 1));
        // One the store holds no message of, so the cut is seen to
        // be the week's and not one by what the store holds.
        let unheld = sent(week + 2000, 2);
        let said = json!({"id": within, "from": "OSPREY01", "text": "a line"});
        store.put_message(&within, &said).expect("it is kept");
        let claims = dir.path().join("claims");
        // In the order a build before wrote one: the oldest first.
        let list = json!([past, within, unheld]).to_string();
        fs::write(claims.join("heron.held"), list).expect("a list");
        fs::write(claims.join("wren.held"), "[]").expect("an empty list");
        let before = crate::lines::said().len();
        assert_eq!(
            store.held_back("heron", week),
            BTreeSet::from([within.clone(), unheld.clone()]),
            "one the week has passed since drops, and the others are answered, held or not"
        );
        // Read again from further back, the record is whole still:
        // the cut is made at each read and never in the file.
        assert_eq!(
            store.held_back("heron", week - 2000),
            BTreeSet::from([past, within, unheld]),
            "a read from before the oldest answers all three"
        );
        assert!(
            store.held_back("wren", week).is_empty(),
            "an empty list holds none"
        );
        // The lines read are this thread's own, so whatever words a
        // reader finds for a list it misreads, they would be here.
        let since = crate::lines::said().split_off(before);
        assert!(
            since.is_empty(),
            "a list is a record that reads, so nothing at all is said of it: {since:?}"
        );
    }

    // KP0L6A (877ba9e2), 7 December 2026: a record of what was held
    // back that didn't read as one was taken as empty with nothing
    // said, so the link after it judged none of it again and no log
    // showed why. One never written says nothing, as ever.
    #[test]
    fn a_record_of_what_was_held_back_that_cant_be_read_is_said() {
        let (dir, store) = store();
        let held = dir.path().join("claims").join("kestrel.held");
        fs::write(held, b"{no list").expect("it is written");
        let before = crate::lines::said().len();
        assert!(
            store.held_back("kestrel", 0).is_empty(),
            "a record that can't be read holds none"
        );
        assert!(
            store.held_back("tern", 0).is_empty(),
            "nor does one never written"
        );
        let said: Vec<String> = crate::lines::said().into_iter().skip(before).collect();
        let wanted = "the record of what was held back from kestrel can't be read, so it is \
                      taken as empty and none of it is judged again: ";
        assert!(
            said.len() == 1 && said[0].starts_with(wanted),
            "the log says the one that can't be read, and nothing of the other: {said:?}"
        );
    }

    /// An hour, in milliseconds.
    const HOUR: i64 = 60 * 60 * 1000;

    /// A minute, in milliseconds.
    const MINUTE: i64 = 60 * 1000;

    /// The clock a keep of what was held back is given here: seven
    /// minutes past a ten of minutes, on 8 December 2026.
    const KEPT_AT: i64 = 1_796_700_000_000 + 7 * MINUTE;

    /// The id of a message sent at `at`, the `nth`.
    fn sent_at_the(at: i64, nth: i64) -> String {
        format!("{at}-TIDE01-1-{nth:04x}")
    }

    /// A message kept in `store`, sent at `at`, the `nth`, by its id.
    fn kept_sent(store: &Folders, at: i64, nth: i64) -> String {
        let id = sent_at_the(at, nth);
        store
            .put_message(&id, &json!({"id": id}))
            .expect("the message is kept");
        id
    }

    /// The ids a record at `file` names under `list`, or none where
    /// it names no such list.
    fn named_in(file: &Path, list: &str) -> Option<BTreeSet<String>> {
        let kept: Value = read(file)?;
        let ids = kept.get(list)?.as_array()?.iter();
        Some(ids.filter_map(Value::as_str).map(str::to_owned).collect())
    }

    /// The lines said on this thread past its first `before` that
    /// say a file of what is older is given up.
    fn given_up_since(before: usize) -> Vec<String> {
        (crate::lines::said().into_iter().skip(before))
            .filter(|line| line.contains("is taken as none, none of that is judged again"))
            .collect()
    }

    // Council 000145, four readers: the sixty keeps a file of what
    // is older stood shut for were no hour. A link keeps only as
    // what it holds moves and as it ends, so links that redialled
    // spent them in minutes, during the very fault they were to
    // outlast; and a node started again began them anew, so a file
    // that never opens could stand for good. The hour is the
    // clock's, from the keep that first found the file shut, and
    // is kept in a file beside it.
    #[test]
    fn a_file_of_what_is_older_stands_shut_an_hour_by_the_clock_through_a_start() {
        if rustix::process::geteuid().is_root() {
            return;
        }
        let (dir, store) = store();
        let claims = dir.path().join("claims");
        let held = BTreeSet::from([kept_sent(&store, KEPT_AT - 2 * MINUTE, 0)]);
        store
            .keep_held_as_of("kestrel", &held, 0, KEPT_AT)
            .expect("what was held back is kept");
        let older = claims.join("kestrel.heldlong");
        assert_eq!(
            fs::read_to_string(&older).ok().as_deref(),
            Some("[]"),
            "the store wrote what is older itself"
        );
        moded(&older, 0o000);
        let before = crate::lines::said().len();
        let read = store.held_back("kestrel", 0);
        for keep in 0..61 {
            store
                .keep_held_as_of("kestrel", &read, 0, KEPT_AT + MINUTE + keep)
                .unwrap_or_else(|error| panic!("keep {keep} is kept: {error}"));
        }
        let said = given_up_since(before);
        assert!(
            said.is_empty() && fs::read(&older).is_err(),
            "sixty-one keeps within the minute gave it up: {said:?}"
        );

        // The node starts again: another store over the same folders.
        drop(store);
        let again = Folders::open(&dir.path().join("mesh"), &claims).expect("the folders open");
        let read = again.held_back("kestrel", 0);
        again
            .keep_held_as_of("kestrel", &read, 0, KEPT_AT + HOUR)
            .expect("a keep a minute short of the hour is kept");
        let said = given_up_since(before);
        assert!(
            said.is_empty() && fs::read(&older).is_err(),
            "it stands a minute short of its hour, through a start: {said:?}"
        );
        again
            .keep_held_as_of("kestrel", &read, 0, KEPT_AT + MINUTE + HOUR)
            .expect("the keep at the hour is kept");
        let said = given_up_since(before);
        assert_eq!(said.len(), 1, "the keep at its hour gives it up, once");
        assert_eq!(
            fs::read_to_string(&older).ok().as_deref(),
            Some("[]"),
            "and it is written over, to be read by the next: {said:?}"
        );
        assert!(
            !claims.join("kestrel.heldshut").exists(),
            "nothing says it is shut any more"
        );
    }

    // Council 000145: nothing held when the time a file may stand
    // shut begins again. One read since it was found shut, and
    // shut again later, stands anew from the keep that finds it
    // so, whichever store keeps.
    #[test]
    fn a_file_of_what_is_older_read_since_it_was_shut_stands_anew_when_shut_again() {
        if rustix::process::geteuid().is_root() {
            return;
        }
        let (dir, store) = store();
        let claims = dir.path().join("claims");
        let held = BTreeSet::from([kept_sent(&store, KEPT_AT - 2 * MINUTE, 0)]);
        store
            .keep_held_as_of("kestrel", &held, 0, KEPT_AT)
            .expect("what was held back is kept");
        let older = claims.join("kestrel.heldlong");
        let before = crate::lines::said().len();

        moded(&older, 0o000);
        let read = store.held_back("kestrel", 0);
        store
            .keep_held_as_of("kestrel", &read, 0, KEPT_AT + MINUTE)
            .expect("a keep that finds it shut is kept");
        moded(&older, 0o644);
        store
            .keep_held_as_of("kestrel", &read, 0, KEPT_AT + 2 * MINUTE)
            .expect("a keep that reads it is kept");
        moded(&older, 0o000);
        drop(store);
        let again = Folders::open(&dir.path().join("mesh"), &claims).expect("the folders open");
        let read = again.held_back("kestrel", 0);
        again
            .keep_held_as_of("kestrel", &read, 0, KEPT_AT + 61 * MINUTE)
            .expect("a keep that finds it shut again is kept");

        let said = given_up_since(before);
        assert!(
            said.is_empty() && fs::read(&older).is_err(),
            "shut again an hour after it was first, and read between, it was given up: {said:?}"
        );
    }

    // Council 000147 (F5, F10, F13): nor does one a link read whole
    // as it opened, with no keep between. A node started again
    // after the fault passed has only that read to take the time
    // away, so without it the next want of descriptors, at the
    // hour, would be given up by its first keep.
    #[test]
    fn a_file_of_what_is_older_a_link_read_since_it_was_shut_stands_anew_when_shut_again() {
        if rustix::process::geteuid().is_root() {
            return;
        }
        let (dir, store) = store();
        let (mesh, claims) = (dir.path().join("mesh"), dir.path().join("claims"));
        let held = BTreeSet::from([kept_sent(&store, KEPT_AT - 2 * MINUTE, 0)]);
        store
            .keep_held_as_of("kestrel", &held, 0, KEPT_AT)
            .expect("what was held back is kept");
        let older = claims.join("kestrel.heldlong");
        let before = crate::lines::said().len();

        moded(&older, 0o000);
        let read = store.held_back("kestrel", 0);
        store
            .keep_held_as_of("kestrel", &read, 0, KEPT_AT + MINUTE)
            .expect("a keep that finds it shut is kept");
        drop(store);
        moded(&older, 0o644);
        let link = Folders::open(&mesh, &claims).expect("the folders open");
        assert_eq!(link.held_back("kestrel", 0), held, "a link reads it whole");
        assert!(
            !claims.join("kestrel.heldshut").exists(),
            "nothing says it is shut any more"
        );
        drop(link);
        moded(&older, 0o000);
        let again = Folders::open(&mesh, &claims).expect("the folders open");
        let read = again.held_back("kestrel", 0);
        again
            .keep_held_as_of("kestrel", &read, 0, KEPT_AT + 61 * MINUTE)
            .expect("a keep that finds it shut again is kept");

        let said = given_up_since(before);
        assert!(
            said.is_empty() && fs::read(&older).is_err(),
            "shut again an hour after it was first, and read between, it was given up: {said:?}"
        );
    }

    /// The lines said on this thread past its first `before` that
    /// name the file of when kestrel's was found shut.
    fn of_the_times_since(before: usize) -> Vec<String> {
        (crate::lines::said().into_iter().skip(before))
            .filter(|line| line.contains("kestrel.heldshut"))
            .collect()
    }

    /// Holds that times which `spoil` leaves in the file beside
    /// one found shut are taken as none: said once, written over
    /// with the keep that found them so as the first, and no
    /// reason for the file to stand longer than an hour from it.
    /// The file given up is one this store wrote itself, and is
    /// written over all the same.
    fn a_time_taken_as_none_begins_at_its_keep(spoil: impl Fn(&Path)) {
        if rustix::process::geteuid().is_root() {
            return;
        }
        let (dir, store) = store();
        let claims = dir.path().join("claims");
        let held = BTreeSet::from([kept_sent(&store, KEPT_AT - 2 * MINUTE, 0)]);
        store
            .keep_held_as_of("kestrel", &held, 0, KEPT_AT)
            .expect("what was held back is kept");
        let (older, shut) = (
            claims.join("kestrel.heldlong"),
            claims.join("kestrel.heldshut"),
        );
        moded(&older, 0o000);
        spoil(&shut);
        let before = crate::lines::said().len();
        let read = store.held_back("kestrel", 0);
        store
            .keep_held_as_of("kestrel", &read, 0, KEPT_AT + MINUTE)
            .expect("the keep that finds no time is kept");
        let said = of_the_times_since(before);
        assert_eq!(said.len(), 1, "what says no time is said, once: {said:?}");
        let times = (fs::read(&shut).ok())
            .and_then(|text| serde_json::from_slice::<(i64, i64, i64)>(&text).ok());
        assert_eq!(
            times,
            Some((KEPT_AT + MINUTE, KEPT_AT + MINUTE, KEPT_AT + MINUTE)),
            "the hour begins at the keep that found no time"
        );

        store
            .keep_held_as_of("kestrel", &read, 0, KEPT_AT + HOUR)
            .expect("a keep a minute short of the hour is kept");
        assert!(
            given_up_since(before).is_empty() && of_the_times_since(before).len() == 1,
            "it stands a minute short of its hour, and the time is said no more"
        );
        store
            .keep_held_as_of("kestrel", &read, 0, KEPT_AT + MINUTE + HOUR)
            .expect("the keep at the hour is kept");
        assert_eq!(
            given_up_since(before).len(),
            1,
            "the keep at its hour gives the file up"
        );
        assert_eq!(
            fs::read_to_string(&older).ok().as_deref(),
            Some("[]"),
            "and writes it over, though it wrote the same there before"
        );
    }

    // G2E0EI's hold on the file beside the record (8 December): one
    // there that says no time is taken as none and said, never as
    // a reason for the file to stand longer than an hour from the
    // keep that found it so.
    #[test]
    fn a_time_first_found_shut_that_says_none_is_said_and_begins_at_that_keep() {
        a_time_taken_as_none_begins_at_its_keep(|shut| {
            fs::write(shut, "soon").expect("the time is written as no time");
        });
    }

    // Council 000147 (F2, F9): nor is one that says a time yet to
    // come, which would have the file stand until that time came,
    // and for good where it is far.
    #[test]
    fn a_time_first_found_shut_that_is_yet_to_come_is_said_and_begins_at_that_keep() {
        a_time_taken_as_none_begins_at_its_keep(|shut| {
            let far = KEPT_AT + 1000 * HOUR;
            fs::write(shut, format!("[{far},{far},{far}]")).expect("the times are written");
        });
    }

    // Council 000147 (F9): nor is one this account has no leave to
    // read, which only writing it again mends.
    #[test]
    fn a_time_first_found_shut_that_none_may_read_is_said_and_begins_at_that_keep() {
        a_time_taken_as_none_begins_at_its_keep(|shut| {
            let (first, last) = (KEPT_AT - 50 * MINUTE, KEPT_AT);
            fs::write(shut, format!("[{first},{first},{last}]")).expect("the times are written");
            moded(shut, 0o000);
        });
    }

    // Council 000147 (F3, F8, F21): what a file given up leaves.
    // The hour's is read without it and kept with what the link
    // holds, none of what was older is judged again, the line says
    // so in its own words, and a keep after says nothing more.
    #[test]
    fn a_file_of_what_is_older_given_up_leaves_its_hour_and_what_the_link_holds() {
        if rustix::process::geteuid().is_root() {
            return;
        }
        let (dir, store) = store();
        let claims = dir.path().join("claims");
        let long_past = kept_sent(&store, KEPT_AT - 180 * MINUTE, 0);
        let hours = kept_sent(&store, KEPT_AT - 2 * MINUTE, 1);
        let held = BTreeSet::from([long_past.clone(), hours.clone()]);
        store
            .keep_held_as_of("kestrel", &held, 0, KEPT_AT)
            .expect("what was held back is kept");
        let older = claims.join("kestrel.heldlong");
        assert_eq!(
            fs::read_to_string(&older).ok(),
            Some(format!("[\"{long_past}\"]")),
            "what is older than the hour is kept beside it"
        );
        drop(store);
        moded(&older, 0o000);
        let before = crate::lines::said().len();

        let store = Folders::open(&dir.path().join("mesh"), &claims).expect("the folders open");
        assert_eq!(
            store.held_back("kestrel", 0),
            BTreeSet::from([hours.clone()]),
            "the hour's is read without what is older"
        );
        let since = BTreeSet::from([kept_sent(&store, KEPT_AT, 2)]);
        store
            .keep_held_as_of("kestrel", &since, 0, KEPT_AT + MINUTE)
            .expect("a keep that finds it shut is kept");
        store
            .keep_held_as_of("kestrel", &since, 0, KEPT_AT + MINUTE + HOUR)
            .expect("the keep at the hour is kept");
        let said = given_up_since(before);
        assert_eq!(said.len(), 1, "the keep at its hour gives it up, once");
        assert!(
            said[0].starts_with(
                "what was held back from kestrel from before its hour, kept in \
                 kestrel.heldlong, was found shut by each keep for an hour, none over an \
                 hour after the one before, or by each for a week, so it is taken as none, \
                 none of that is judged again, and it is written over: "
            ),
            "it says what it gave up and why: {said:?}"
        );
        store
            .keep_held_as_of("kestrel", &since, 0, KEPT_AT + 2 * MINUTE + HOUR)
            .expect("a keep after is kept");
        assert_eq!(given_up_since(before).len(), 1, "a keep after says no more");

        drop(store);
        let again = Folders::open(&dir.path().join("mesh"), &claims).expect("the folders open");
        let left: BTreeSet<String> = since.union(&BTreeSet::from([hours])).cloned().collect();
        assert_eq!(
            again.held_back("kestrel", 0),
            left,
            "the hour's and what the link held, and none of what was older"
        );
    }

    // Council 000147 (F1, F19): two keeps that find the file shut
    // over an hour apart, with none between, are no hour of it
    // shut: a node that wasn't running, or a link whose holds
    // didn't move, looked at nothing meanwhile, and a want of
    // descriptors at each of two starts is two that passed. The
    // later keep is the first again, and the hour runs from it.
    #[test]
    fn a_file_found_shut_over_an_hour_after_the_last_keep_found_it_so_stands_anew() {
        if rustix::process::geteuid().is_root() {
            return;
        }
        let (dir, store) = store();
        let claims = dir.path().join("claims");
        let held = BTreeSet::from([kept_sent(&store, KEPT_AT - 2 * MINUTE, 0)]);
        store
            .keep_held_as_of("kestrel", &held, 0, KEPT_AT)
            .expect("what was held back is kept");
        let older = claims.join("kestrel.heldlong");
        moded(&older, 0o000);
        let before = crate::lines::said().len();
        let read = store.held_back("kestrel", 0);
        store
            .keep_held_as_of("kestrel", &read, 0, KEPT_AT + MINUTE)
            .expect("a keep that finds it shut is kept");

        // The node starts again two hours on, and finds it shut.
        drop(store);
        let again = Folders::open(&dir.path().join("mesh"), &claims).expect("the folders open");
        let read = again.held_back("kestrel", 0);
        let anew = KEPT_AT + MINUTE + 2 * HOUR;
        again
            .keep_held_as_of("kestrel", &read, 0, anew)
            .expect("a keep two hours on is kept");
        again
            .keep_held_as_of("kestrel", &read, 0, anew + HOUR - MINUTE)
            .expect("a keep a minute short of an hour from it is kept");
        let said = given_up_since(before);
        assert!(
            said.is_empty() && fs::read(&older).is_err(),
            "none looked for two hours, and it was given up: {said:?}"
        );
        assert!(
            of_the_times_since(before).is_empty(),
            "an hour that begins anew so is no fault to say"
        );
        again
            .keep_held_as_of("kestrel", &read, 0, anew + HOUR)
            .expect("the keep an hour from it is kept");
        assert_eq!(
            given_up_since(before).len(),
            1,
            "an hour of keeps from the later one gives it up"
        );
    }

    // Council 000148 (F26, F32, F40): keeps over an hour apart
    // each begin the hour anew, so a file that never opens, on a
    // link whose holds move seldom, would stand for good. It
    // stands a week from the first keep that found it shut, and
    // is given up then: a link reaches no further back, so by
    // then it names nothing a keep wouldn't let go.
    #[test]
    fn a_file_found_shut_by_keeps_over_an_hour_apart_is_given_up_at_its_week() {
        const DAY: i64 = 24 * HOUR;
        if rustix::process::geteuid().is_root() {
            return;
        }
        let (dir, store) = store();
        let claims = dir.path().join("claims");
        let held = BTreeSet::from([kept_sent(&store, KEPT_AT - 2 * MINUTE, 0)]);
        store
            .keep_held_as_of("kestrel", &held, 0, KEPT_AT)
            .expect("what was held back is kept");
        let older = claims.join("kestrel.heldlong");
        moded(&older, 0o000);
        let before = crate::lines::said().len();
        let read = store.held_back("kestrel", 0);
        let first = KEPT_AT + MINUTE;
        for days in 0..7 {
            store
                .keep_held_as_of("kestrel", &read, 0, first + days * DAY)
                .unwrap_or_else(|error| panic!("the keep of day {days} is kept: {error}"));
        }
        store
            .keep_held_as_of("kestrel", &read, 0, first + 7 * DAY - MINUTE)
            .expect("a keep a minute short of the week is kept");
        let said = given_up_since(before);
        assert!(
            said.is_empty() && fs::read(&older).is_err(),
            "it stands short of its week, each keep the first again: {said:?}"
        );
        store
            .keep_held_as_of("kestrel", &read, 0, first + 7 * DAY)
            .expect("the keep at the week is kept");
        assert_eq!(
            given_up_since(before).len(),
            1,
            "a week from the first keep that found it shut gives it up"
        );
    }

    // KP0L6A (8fd813c2), 8 December 2026, on K205V7's reads of the
    // claims on the machine every room's link ends at (41bac554,
    // 148b30e1): each machine's record of what was held back from
    // it was written whole each minute, some 380 KB of ids for each
    // of 62 machines, 23 MB a minute on a laptop's drive. Of the
    // 10,365 messages the store held of the hour, a room's record
    // named all but 112: the hour's own traffic, which the store
    // holds anyway. The hour is kept by what isn't held back.
    #[test]
    fn the_hour_held_back_is_kept_by_what_isnt_held() {
        let (dir, store) = store();
        let sent: Vec<String> = (0..40)
            .map(|nth| kept_sent(&store, KEPT_AT - MINUTE - 1000 * nth, nth))
            .collect();
        let held: BTreeSet<String> = sent[2..].iter().cloned().collect();
        store
            .keep_held_as_of("kestrel", &held, 0, KEPT_AT)
            .expect("what was held back is kept");

        let file = dir.path().join("claims").join("kestrel.held");
        assert_eq!(
            named_in(&file, "but"),
            Some(sent[..2].iter().cloned().collect()),
            "it names other than the two of the hour that aren't held back"
        );
        let size = fs::metadata(&file).expect("the record stands").len();
        assert!(
            size < 200,
            "38 held of the hour's 40 took {size} bytes, more than the two that aren't"
        );
        assert_eq!(
            store.held_back("kestrel", 0),
            held,
            "and each held back is answered"
        );
    }

    // A room's own store holds little but what its far end sent it,
    // none of it held back from there: kept by what isn't held, its
    // record would name nearly all the room holds each minute, where
    // it named a handful before. Whichever is the fewer is written.
    #[test]
    fn little_held_of_the_hour_is_kept_by_what_is_held() {
        let (dir, store) = store();
        let sent: Vec<String> = (0..40)
            .map(|nth| kept_sent(&store, KEPT_AT - MINUTE - 1000 * nth, nth))
            .collect();
        // Two it holds, and one of the hour that is no message here.
        let held: BTreeSet<String> = (sent[..2].iter().cloned())
            .chain([sent_at_the(KEPT_AT - 2 * MINUTE, 99)])
            .collect();
        store
            .keep_held_as_of("kestrel", &held, 0, KEPT_AT)
            .expect("what was held back is kept");

        let file = dir.path().join("claims").join("kestrel.held");
        assert_eq!(
            (named_in(&file, "and"), named_in(&file, "but")),
            (Some(held.clone()), None),
            "it names other than the three held, and nothing of what isn't"
        );
        assert_eq!(
            store.held_back("kestrel", 0),
            held,
            "and each held back is answered"
        );
    }

    // G2E0EI (bec6e5bf): the hour is the one the record was written
    // against, said in the record, and never the reader's own. A
    // link that opens three hours after the last keep reads a line
    // held ten minutes into that keep's hour as held still; read
    // by its own hour, the line fell out of the store's last hour
    // and so out of the answer, held back and judged again by
    // nobody.
    #[test]
    fn one_held_within_the_hour_it_was_kept_against_is_answered_past_that_hour() {
        let (dir, store) = store();
        let kept_at = now() - 3 * HOUR;
        let held = kept_sent(&store, kept_at - 50 * MINUTE, 0);
        let unheld = kept_sent(&store, kept_at - 40 * MINUTE, 1);
        // One from before that hour, which the record says nothing of.
        kept_sent(&store, kept_at - HOUR - 10 * MINUTE, 2);
        let record = json!({"at": kept_at, "but": [unheld], "and": []});
        let file = dir.path().join("claims").join("kestrel.held");
        fs::write(file, record.to_string()).expect("the record is written");
        assert_eq!(
            store.held_back("kestrel", 0),
            BTreeSet::from([held]),
            "what the record's own hour held, less what it names, and nothing else"
        );
    }

    // Council 000127, four readers: kept by what isn't held, a
    // record answered every message the store came by after it was
    // listed, with no end, and a link writes its record only as
    // what it holds moves. A room whose link held nothing new for
    // two days answered two days of talk as held back at its next
    // link, each read from its file and sent again, some to a peer
    // come to live there since. A record speaks of what was sent
    // up to its listing: all after lies in the next link's reach.
    #[test]
    fn a_record_by_what_isnt_held_answers_none_sent_since_it_was_listed() {
        let (dir, store) = store();
        let sent: Vec<String> = (0..10)
            .map(|nth| kept_sent(&store, KEPT_AT - MINUTE - 1000 * nth, nth))
            .collect();
        // Two stamped by a clock a little ahead: one held, one not.
        let ahead = kept_sent(&store, KEPT_AT + 1000, 10);
        kept_sent(&store, KEPT_AT + 2000, 11);
        let held: BTreeSet<String> = sent[1..].iter().chain([&ahead]).cloned().collect();
        store
            .keep_held_as_of("kestrel", &held, 0, KEPT_AT)
            .expect("what was held back is kept");
        let file = dir.path().join("claims").join("kestrel.held");
        assert_eq!(
            named_in(&file, "but"),
            Some(BTreeSet::from([sent[0].clone()])),
            "it names other than the one sent by its listing that isn't held back"
        );

        // What the store came by since: a minute on, and two days.
        kept_sent(&store, KEPT_AT + MINUTE, 12);
        kept_sent(&store, KEPT_AT + 48 * HOUR, 13);
        assert_eq!(
            store.held_back("kestrel", 0),
            held,
            "one sent since the record was listed is answered, or one held then isn't"
        );
    }

    // G2E0EI (bec6e5bf): the listing of the hour is shared by the
    // keeps alone, of every machine, for seconds: stale there it
    // only names fewer as not held, and one held that it missed is
    // named apart. A read lists anew each time, since one stale
    // there would miss a line the record was written knowing. One
    // the keep never saw is answered as held, to be judged again.
    #[tokio::test(start_paused = true)]
    async fn a_keep_shares_its_listing_for_seconds_and_a_read_lists_anew() {
        let (_dir, store) = store();
        let six: Vec<String> = (0..6)
            .map(|nth| kept_sent(&store, KEPT_AT - MINUTE - 1000 * nth, nth))
            .collect();
        let all: BTreeSet<String> = six.iter().cloned().collect();
        let five: BTreeSet<String> = six[1..].iter().cloned().collect();
        let listed = store.message_listings();
        store
            .keep_held_as_of("kestrel", &all, 0, KEPT_AT)
            .expect("kestrel's is kept");
        store
            .keep_held_as_of("tern", &five, 0, KEPT_AT)
            .expect("tern's is kept");
        let second = kept_sent(&store, KEPT_AT - MINUTE / 2, 6);
        let third = kept_sent(&store, KEPT_AT - MINUTE / 3, 7);
        let with_second: BTreeSet<String> = all.iter().chain([&second]).cloned().collect();
        store
            .keep_held_as_of("kestrel", &with_second, 0, KEPT_AT + 1000)
            .expect("kestrel's is kept again");
        assert_eq!(
            store.message_listings() - listed,
            1,
            "three keeps in a moment listed the messages other than once between them"
        );

        let listed = store.message_listings();
        let since: BTreeSet<String> = [&second, &third].into_iter().cloned().collect();
        assert_eq!(
            store.held_back("kestrel", 0),
            &with_second | &since,
            "one held that the shared listing missed, or one no keep saw, isn't answered"
        );
        assert_eq!(
            store.held_back("tern", 0),
            &five | &since,
            "one no keep saw isn't answered as held, or one named as not held is"
        );
        assert_eq!(
            store.message_listings() - listed,
            2,
            "each read lists the messages anew"
        );

        tokio::time::advance(Duration::from_secs(30)).await;
        store
            .keep_held_as_of("tern", &five, 0, KEPT_AT + 30_000)
            .expect("tern's is kept again");
        assert_eq!(
            store.message_listings() - listed,
            3,
            "a listing was shared on, half a minute old"
        );
        assert_eq!(
            store.held_back("tern", 0),
            five,
            "each of the hour that isn't held from tern is named so"
        );
    }

    /// Whether `changes` tells the message `id` within `PATIENCE`.
    async fn message_told(changes: &mut Changes, id: &str) -> bool {
        let told = async {
            while let Some(change) = changes.changes.recv().await {
                if change == Change::Message(id.to_owned()) {
                    return true;
                }
            }
            false
        };
        tokio::time::timeout(PATIENCE, told).await.unwrap_or(false)
    }

    // K205V7's sample of a node of 73 links, 8 December 2026: a
    // twentieth of its time went on listing the messages, since each
    // link lists them whole as it opens and at each minute's keep,
    // on the one thread they share. While the store's watch stands
    // one listing serves every ask of a moment.
    #[tokio::test(start_paused = true)]
    async fn asks_of_a_moment_share_one_listing_while_a_watch_stands() {
        let (_dir, store) = store();
        let _watch = store.changes().expect("the store tells its changes");
        let sent: Vec<String> = (0..3)
            .map(|nth| kept_sent(&store, KEPT_AT + 1000 * nth, nth))
            .collect();
        let listed = store.message_listings();
        for link in 0..73 {
            assert_eq!(
                store.message_ids(0),
                sent,
                "ask {link} named other than the messages kept"
            );
        }
        assert_eq!(
            store.message_ids(KEPT_AT + 1000),
            sent[1..],
            "an ask from later named other than those sent since"
        );
        assert_eq!(
            store.message_listings() - listed,
            1,
            "seventy-four asks in a moment listed the messages other than once between them"
        );
    }

    // What is shared is no older than the watch's word: a message
    // the store writes, at the top or straight into its day's folder,
    // and one another process writes that the watch tells of, are
    // each named with no listing more.
    #[tokio::test]
    async fn a_listing_shared_names_what_is_written_since_without_listing_again() {
        let (_dir, store) = store();
        let mut changes = store.changes().expect("the store tells its changes");
        let first = kept_sent(&store, KEPT_AT, 0);
        let listed = store.message_listings();
        assert_eq!(store.message_ids(0), std::slice::from_ref(&first));

        let put = kept_sent(&store, KEPT_AT + 1000, 1);
        let filed = sent_at_the(KEPT_AT + 2000, 2);
        (store.file_message(&filed, &json!({"id": filed}))).expect("one filed in its day");
        let laid = sent_at_the(KEPT_AT + 3000, 3);
        fs::write(store.messages().join(format!("{laid}.json")), b"{}").expect("one laid");
        assert!(
            message_told(&mut changes, &laid).await,
            "the watch didn't tell of the message laid within {PATIENCE:?}"
        );
        assert_eq!(
            store.message_ids(0),
            [first, put, filed, laid],
            "one written since the listing isn't named, or not in the order of the ids"
        );
        assert_eq!(
            store.message_listings() - listed,
            1,
            "what was written since was named by listing the messages again"
        );
    }

    // And it is no failsafe's end: a file laid where no watch looks,
    // in a day's folder, is named once the listing has stood half a
    // minute and the disk is read again, by one listing more.
    #[tokio::test(start_paused = true)]
    async fn a_listing_shared_is_read_from_the_disk_again_half_a_minute_on() {
        let (_dir, store) = store();
        let _watch = store.changes().expect("the store tells its changes");
        let filed = sent_at_the(KEPT_AT, 0);
        (store.file_message(&filed, &json!({"id": filed}))).expect("one filed in its day");
        let listed = store.message_listings();
        assert_eq!(store.message_ids(0), std::slice::from_ref(&filed));
        let day = day_of(KEPT_AT).expect("a day");
        let unseen = sent_at_the(KEPT_AT + 1000, 1);
        let file = store.messages().join(day).join(format!("{unseen}.json"));
        fs::write(file, b"{}").expect("one laid in the day's folder");

        tokio::time::advance(Duration::from_secs(29)).await;
        store.message_ids(0);
        tokio::time::advance(Duration::from_secs(1)).await;
        assert_eq!(
            store.message_ids(0),
            [filed, unseen],
            "one no watch told of isn't named half a minute on"
        );
        assert_eq!(
            store.message_listings() - listed,
            2,
            "three asks over half a minute listed the messages other than twice"
        );
    }

    // With no watch standing nothing tells of a message written, so
    // each ask lists the disk, as every ask did before one was kept.
    #[tokio::test(start_paused = true)]
    async fn with_no_watch_standing_each_ask_lists_the_messages_anew() {
        let (_dir, store) = store();
        let first = kept_sent(&store, KEPT_AT, 0);
        let listed = store.message_listings();
        assert_eq!(store.message_ids(0), std::slice::from_ref(&first));
        let laid = sent_at_the(KEPT_AT + 1000, 1);
        fs::write(store.messages().join(format!("{laid}.json")), b"{}").expect("one laid");
        assert_eq!(
            store.message_ids(0),
            [first, laid],
            "one laid with no watch standing isn't named at the next ask"
        );
        assert_eq!(
            store.message_listings() - listed,
            2,
            "two asks with no watch standing listed the messages other than twice"
        );
    }

    // A message gone from the top, as one the mesh moves into its
    // day's folder or lets go, is named no longer once the watch has
    // seen it go, and one moved is named still.
    #[tokio::test]
    async fn a_message_gone_from_the_top_is_named_as_the_disk_holds_it() {
        let (_dir, store) = store();
        let _watch = store.changes().expect("the store tells its changes");
        let sent: Vec<String> = (0..3)
            .map(|nth| kept_sent(&store, KEPT_AT + 1000 * nth, nth))
            .collect();
        assert_eq!(store.message_ids(0), sent);

        let top = store.messages();
        let day = top.join(day_of(KEPT_AT).expect("a day"));
        fs::create_dir_all(&day).expect("the day's folder");
        let file = |id: &String| format!("{id}.json");
        fs::rename(top.join(file(&sent[0])), day.join(file(&sent[0]))).expect("one moved");
        fs::remove_file(top.join(file(&sent[1]))).expect("one let go");
        let left = [sent[0].clone(), sent[2].clone()];
        let until = Instant::now() + PATIENCE;
        while store.message_ids(0) != left && Instant::now() < until {
            tokio::task::yield_now().await;
        }
        assert_eq!(
            store.message_ids(0),
            left,
            "one let go is named still {PATIENCE:?} on, or one moved into its day isn't"
        );
    }

    // What was let go stays in the record its week, 120 ids of one
    // room's and 6,589 of the largest record's (K205V7, 148b30e1),
    // and one more passes out of the hour about each minute: written
    // with the hour's, or as each passes, it would be written each
    // minute as before. It lies in a file of its own, written as the
    // tens of minutes turn or as one of it goes, and those that
    // passed the hour since wait in the hour's record.
    #[tokio::test(start_paused = true)]
    async fn what_was_held_before_the_hour_is_written_as_the_tens_of_minutes_turn() {
        use std::os::unix::fs::MetadataExt;
        let (dir, store) = store();
        let written = |file: &Path| {
            let kept = fs::metadata(file).expect("what is kept from before the hour stands");
            (kept.ino(), kept.modified().ok())
        };
        let later = |seconds| tokio::time::advance(Duration::from_secs(seconds));
        let long = dir.path().join("claims").join("kestrel.heldlong");
        let hours = dir.path().join("claims").join("kestrel.held");
        // The hour starts seven minutes past a ten: one sent three
        // minutes before it, one nine, and one of the hour.
        let passed = sent_at_the(KEPT_AT - HOUR - 3 * MINUTE, 0);
        let older = sent_at_the(KEPT_AT - HOUR - 9 * MINUTE, 1);
        let recent = kept_sent(&store, KEPT_AT - MINUTE, 2);
        let both = BTreeSet::from([passed.clone(), older.clone()]);
        let all: BTreeSet<String> = both.iter().chain([&recent]).cloned().collect();

        store
            .keep_held_as_of("kestrel", &all, 0, KEPT_AT)
            .expect("kestrel's is kept");
        assert_eq!(
            read::<Vec<String>>(&long),
            Some(vec![older.clone()]),
            "the one from before the ten of minutes isn't kept apart, alone"
        );
        assert_eq!(store.held_back("kestrel", 0), all, "each is answered");
        let first = written(&long);

        later(11).await;
        store
            .keep_held_as_of("kestrel", &both, 0, KEPT_AT + 2 * MINUTE)
            .expect("kestrel's is kept again");
        assert_eq!(
            written(&long),
            first,
            "the hour's moved, the ten of minutes didn't, and the older was written again"
        );
        assert_eq!(
            named_in(&hours, "and"),
            Some(BTreeSet::from([passed.clone()])),
            "the one that passed the hour since the ten isn't kept with the hour's"
        );
        assert_eq!(
            store.held_back("kestrel", 0),
            both,
            "the one let go is gone"
        );

        later(11).await;
        store
            .keep_held_as_of("kestrel", &both, 0, KEPT_AT + 4 * MINUTE)
            .expect("kestrel's is kept a third time");
        assert_eq!(
            read::<Vec<String>>(&long),
            Some(vec![older.clone(), passed.clone()]),
            "the ten of minutes turned, and the one behind it wasn't moved"
        );
        assert_eq!(
            store.held_back("kestrel", 0),
            both,
            "each is answered still"
        );
        let second = written(&long);

        // One the week leaves behind is dropped by whoever reads, so
        // its going is nothing to write.
        let week = sent_at(&older).expect("it says a time") + 1;
        later(11).await;
        store
            .keep_held_as_of("kestrel", &both, week, KEPT_AT + 5 * MINUTE)
            .expect("kestrel's is kept a fourth time");
        assert_eq!(
            written(&long),
            second,
            "one passed out of the week, and all that is older was written again"
        );
        assert_eq!(
            store.held_back("kestrel", week),
            BTreeSet::from([passed]),
            "and the one out of the week isn't answered"
        );

        later(11).await;
        store
            .keep_held_as_of("kestrel", &BTreeSet::new(), 0, KEPT_AT + 6 * MINUTE)
            .expect("kestrel's is kept a fifth time");
        assert_eq!(
            read::<Vec<String>>(&long),
            Some(Vec::new()),
            "each was let go, and the older stand written still"
        );
        assert!(store.held_back("kestrel", 0).is_empty(), "none is held");
    }

    #[test]
    fn what_was_held_back_from_a_machine_is_kept_within_the_week() {
        // Proves the messages held back from a machine are kept for its
        // next link, a file of their own beside its mark, and that one sent
        // before the week, or naming no time, drops as they are kept and
        // as they are read, as the memory fake keeps them too.
        let (_dir, store) = store();
        keeps_held_back_within_the_week(&store);
        assert!(
            store.linked_until("kestrel").is_none(),
            "apart from the mark"
        );
        keeps_held_back_within_the_week(&crate::store::memory::Memory::default());
    }

    #[test]
    fn when_a_machine_was_last_linked_is_kept() {
        let (_dir, store) = store();
        assert_eq!(store.linked_until("kestrel"), None, "never linked");
        store
            .mark_linked("kestrel", 1_793_046_604_647)
            .expect("the time is kept");
        assert_eq!(store.linked_until("kestrel"), Some(1_793_046_604_647));
        assert_eq!(store.admitted_at("kestrel"), None, "never let in");
        store
            .mark_admitted("kestrel", 1_793_046_664_647)
            .expect("the admission is kept");
        assert_eq!(store.admitted_at("kestrel"), Some(1_793_046_664_647));
        assert_eq!(
            store.linked_until("kestrel"),
            Some(1_793_046_604_647),
            "apart from the mark"
        );
    }

    #[test]
    fn why_a_machines_link_was_refused_is_kept_until_one_is_admitted() {
        let (dir, store) = store();
        assert_eq!(store.link_refused("tern"), None, "never refused");
        store
            .refuse_link("tern", "tern speaks link version 2")
            .expect("the refusal is kept");
        store
            .refuse_link("tern", "tern speaks link version 3")
            .expect("a later refusal is kept over it");
        let again = Folders::open(&dir.path().join("mesh"), &dir.path().join("claims"))
            .expect("the store opens again");
        assert_eq!(
            again.link_refused("tern").as_deref(),
            Some("tern speaks link version 3"),
            "the last refusal outlives the node that kept it"
        );
        assert_eq!(
            again.link_refused("kestrel"),
            None,
            "another machine's is its own"
        );
        again
            .link_admitted("tern")
            .expect("the refusal is forgotten");
        assert_eq!(again.link_refused("tern"), None, "a link admitted ends it");
        again
            .link_admitted("tern")
            .expect("forgetting none is no error");
    }

    // A given machine said stopped after the node started again read out
    // of reach, as its way in had no name to say the stop by till a link
    // over it came up, which a stopped machine's never does.
    #[test]
    fn the_name_said_over_a_way_in_outlives_the_node_that_heard_it() {
        let (dir, store) = store();
        let way = "/nix/store/x-lent-link/bin/lent-link lent-1";
        assert_eq!(store.named_over(way), None, "none said yet");
        store
            .keep_named_over(way, "kestrel")
            .expect("the name is kept");
        let again = Folders::open(&dir.path().join("mesh"), &dir.path().join("claims"))
            .expect("the store opens again");
        assert_eq!(
            again.named_over(way).as_deref(),
            Some("kestrel"),
            "kept past the node that heard it"
        );
        assert_eq!(
            again.named_over("lent-link lent-2"),
            None,
            "another way's is its own"
        );
        assert!(
            again.keep_named_over(way, "../tern").is_err(),
            "a name no machine can have is refused"
        );
        assert_eq!(
            again.named_over(way).as_deref(),
            Some("kestrel"),
            "and leaves the one kept"
        );
    }

    // A way in kept one name, so a place that reached a second machine
    // forgot the first, whose name was then no way's (the owner's
    // ruling on row 30 (c)'s follow-up, 5 December 2026).
    #[test]
    fn a_way_in_keeps_each_name_said_over_it() {
        let (dir, store) = store();
        let open = || {
            Folders::open(&dir.path().join("mesh"), &dir.path().join("claims"))
                .expect("the store opens again")
        };
        let way = "lent-link made-1";
        let written = |way: &str| -> Value {
            read(&dir.path().join("claims").join(way_file(way))).expect("the way's file reads")
        };
        store
            .keep_named_over(way, "tern")
            .expect("the name is kept");
        // One name is written as a build that kept one reads it, so a
        // node taken back to that build still knows it.
        assert_eq!(written(way), json!("tern"), "one name, as ever");
        store
            .keep_named_over(way, "skiff")
            .expect("the name is kept");
        let again = open();
        assert!(
            again.way_keeps("tern"),
            "the first name said over the way was forgotten for the second"
        );
        assert!(again.way_keeps("skiff"), "the second wasn't kept");
        assert_eq!(
            again.named_over(way).as_deref(),
            Some("skiff"),
            "the one said last names the way"
        );
        // One said again is the last said, and is kept the once.
        again.keep_named_over(way, "tern").expect("kept again");
        assert_eq!(again.named_over(way).as_deref(), Some("tern"), "said last");
        assert_eq!(
            written(way),
            json!(["skiff", "tern"]),
            "each kept the once, the one said last last"
        );
        // The file of a build that kept one name reads as that name,
        // and keeps it as another is said.
        let old = "lent-link made-2";
        fs::write(dir.path().join("claims").join(way_file(old)), "\"heron\"")
            .expect("the older file is written");
        assert_eq!(again.named_over(old).as_deref(), Some("heron"), "read");
        assert!(again.way_keeps("heron"), "the one name is kept");
        again
            .keep_named_over(old, "gull")
            .expect("the name is kept");
        assert!(again.way_keeps("heron"), "heron went as gull was said");
        // A way keeps the eight said last, so its file is bounded.
        let many = "lent-link made-3";
        for count in 0..9 {
            again
                .keep_named_over(many, &format!("made-{count}"))
                .expect("the name is kept");
        }
        let last = open();
        assert!(!last.way_keeps("made-0"), "a ninth name kept the first");
        assert!(last.way_keeps("made-1"), "the second of nine went too");
        assert_eq!(
            last.named_over(many).as_deref(),
            Some("made-8"),
            "said last"
        );
    }

    // The names a way keeps let a known machine in, and its file is one
    // a hand, or a build since, may have written.
    #[test]
    fn a_ways_file_the_node_didnt_write_is_read_by_the_same_rule() {
        let (dir, store) = store();
        let write = |way: &str, body: Value| {
            fs::write(
                dir.path().join("claims").join(way_file(way)),
                body.to_string(),
            )
            .expect("the file is written");
        };
        // What no machine can be named by is left out, then the eight
        // said last are read.
        let way = "lent-link made-4";
        write(
            way,
            json!([
                "h0", "h1", "h2", "h3", "h4", "h5", "h6", "../h7", 8, "h9", "h10"
            ]),
        );
        assert!(store.way_keeps("h1"), "what was left out counted as a name");
        assert!(
            !store.way_keeps("h0"),
            "a ninth name by hand kept the first"
        );
        assert!(!store.way_keeps("../h7"), "a name no machine has is kept");
        assert_eq!(store.named_over(way).as_deref(), Some("h10"), "said last");
        // What is no list of names reads as none, and is written over.
        write(way, json!({"name": "h0"}));
        assert_eq!(store.named_over(way), None, "no list of names read as one");
        assert!(!store.way_keeps("h0"), "nor keeps one");
        store
            .keep_named_over(way, "h11")
            .expect("what read as none is written over");
        assert_eq!(store.named_over(way).as_deref(), Some("h11"), "kept");
    }

    // The names a way keeps are what a keep must not lose: over a file
    // that couldn't be read it wrote the one name said, so every other
    // the file held was then no way's.
    #[test]
    fn a_ways_file_that_cant_be_read_is_left_and_keeps_no_name() {
        let (_dir, store) = store();
        let way = "lent-link made-5";
        let file = store.claims.join(way_file(way));
        let made = std::process::Command::new("mkfifo")
            .arg(&file)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "the FIFO is made");
        let kept = store.keep_named_over(way, "tern");
        assert!(kept.is_err(), "a name was kept over what couldn't be read");
        let left = fs::symlink_metadata(&file).expect("the file stands");
        assert!(
            std::os::unix::fs::FileTypeExt::is_fifo(&left.file_type()),
            "the file was written over"
        );
        assert_eq!(store.named_over(way), None, "it names no machine");
        assert!(!store.way_keeps("tern"), "nor keeps one");
        // Another way's names are read all the same.
        store
            .keep_named_over("lent-link made-6", "skiff")
            .expect("the name is kept");
        assert!(store.way_keeps("skiff"), "one file unread hid another's");
        // A hand mends it by its file, which is named by a hash of the
        // way's words, so what can't be read says which file it is: a
        // link that loops on itself fails with the bare error.
        let way = "lent-link made-7";
        let file = store.claims.join(way_file(way));
        std::os::unix::fs::symlink(&file, &file).expect("a link to itself");
        let unread = store
            .keep_named_over(way, "tern")
            .expect_err("a name was kept over a link that loops");
        assert!(
            unread.to_string().contains(&way_file(way)),
            "it names the file to mend: {unread}"
        );
    }

    #[test]
    fn a_machines_link_endings_are_counted_for_the_last_day() {
        let (_dir, store) = store();
        let hour = 60 * 60 * 1000;
        let noon = 1_793_046_604_647;
        assert_eq!(store.endings("tern", 0), 0, "never ended");
        for at in [noon - 30 * hour, noon - 2 * hour, noon - hour, noon] {
            store.mark_ended("tern", at).expect("the end is kept");
        }
        store
            .mark_ended("kestrel", noon)
            .expect("another machine's is its own");
        assert_eq!(
            store.endings("tern", noon - 24 * hour),
            3,
            "three ended in the day before noon"
        );
        assert_eq!(
            store.endings("tern", 0),
            3,
            "one over a day before the last isn't kept"
        );
        assert_eq!(store.endings("kestrel", 0), 1, "each machine apart");
        assert_eq!(store.endings("../far", 0), 0, "a path is no machine");
    }

    #[tokio::test]
    async fn a_message_written_through_a_linked_path_is_told() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let real = dir.path().join("mesh");
        fs::create_dir_all(&real).expect("the folder is made");
        let through = dir.path().join("through");
        std::os::unix::fs::symlink(&real, &through).expect("the link is made");
        let store = Folders::open(&through, &dir.path().join("claims")).expect("the folders open");
        let mut changes = store.changes().expect("the store tells its changes");

        let id = "1793046604647-0FX11G-875563-952d5879";
        fs::write(real.join("messages").join(format!("{id}.json")), b"{}")
            .expect("a session writes");
        let told = tokio::time::timeout(PATIENCE, async {
            loop {
                match changes.changes.recv().await {
                    Some(Change::Message(told)) if told == id => return,
                    Some(_) => {}
                    None => panic!("the store stopped telling"),
                }
            }
        })
        .await;
        assert!(told.is_ok(), "the message was told within {PATIENCE:?}");
    }

    // Whether a machine is a worker is its node's link's to say, and that
    // link runs in the node: a record a session wrote, either way, says
    // nothing of it, nor does a worker's record to a node opening again.
    #[test]
    fn a_machine_is_a_worker_only_as_this_stores_own_put_says() {
        let (dir, store) = store();
        let record = dir.path().join("claims").join(format!("tern{SAID}"));
        let worker = |store: &Folders| {
            let machines = store.machines();
            machines
                .iter()
                .find(|one| one.name == "tern")
                .map(|one| one.worker)
        };
        let mut tern = crate::placement::tests::machine("tern", "linux", 32, &[]);
        tern.worker = true;
        fs::write(&record, serde_json::to_vec(&tern).expect("JSON")).expect("a session writes");
        assert_eq!(
            worker(&store),
            Some(false),
            "a record a session wrote makes no worker"
        );
        store.put_machine(&tern).expect("its link keeps it");
        assert_eq!(worker(&store), Some(true), "its link's put makes one");
        let mut unsaid = tern.clone();
        unsaid.worker = false;
        fs::write(&record, serde_json::to_vec(&unsaid).expect("JSON")).expect("a session writes");
        assert_eq!(
            worker(&store),
            Some(true),
            "a record a session wrote unmakes none either"
        );
        store.put_machine(&tern).expect("its link keeps it");
        let again = Folders::open(&dir.path().join("mesh"), &dir.path().join("claims"))
            .expect("the store opens again");
        assert_eq!(
            worker(&again),
            Some(false),
            "a node opening again takes no worker from a record it didn't put"
        );
        store.put_machine(&unsaid).expect("its link keeps it");
        assert_eq!(
            worker(&store),
            Some(false),
            "its link saying it is none unmakes one"
        );
        // A node opening again knows a worker by its link's admission, so
        // one that hasn't said what it is yet is one all the same.
        again.mark_worker("tern", true);
        fs::write(&record, serde_json::to_vec(&unsaid).expect("JSON")).expect("a session writes");
        assert_eq!(
            worker(&again),
            Some(true),
            "its link's admission makes one, whatever a session writes of it"
        );
        fs::remove_file(&record).expect("a session takes it away");
        assert!(
            again.is_worker("tern"),
            "a record taken away unmakes no worker either"
        );
    }

    // A leaving is the node's word kept in memory: the earliest it said
    // stands over what any record says after, until it makes the machine
    // again, a record a session wrote says none, and a node opening again
    // has heard none.
    #[test]
    fn a_leaving_is_kept_only_as_this_stores_node_said_it() {
        let (dir, store) = store();
        let at = |second| jiff::Timestamp::from_second(second).expect("a time");
        let leaves = |store: &Folders| {
            store
                .machines()
                .into_iter()
                .find(|machine| machine.name == "tern")
                .and_then(|machine| machine.declared)
                .and_then(|declared| declared.leaves_at)
        };
        let mut tern = crate::placement::tests::machine("tern", "linux", 32, &[]);
        tern.declared = Some(crate::declared::Declared {
            leaves_at: Some(at(1_000)),
            ..crate::declared::Declared::default()
        });
        let record = dir.path().join("claims").join(format!("tern{SAID}"));
        fs::write(&record, serde_json::to_vec(&tern).expect("JSON")).expect("a session writes");
        assert_eq!(store.left_at("tern"), None, "a record says no leaving");

        // Its link, or one tern dialled in, puts it back saying it never
        // leaves.
        tern.declared = Some(crate::declared::Declared::default());
        fs::write(&record, serde_json::to_vec(&tern).expect("JSON")).expect("a link writes");
        store.mark_left("tern", at(2_000));
        store.mark_left("tern", at(1_500));
        store.mark_left("tern", at(3_000));
        assert_eq!(
            store.left_at("tern"),
            Some(at(1_500)),
            "the earliest stands"
        );
        assert_eq!(
            leaves(&store),
            Some(at(1_500)),
            "tern reads left, whatever its record says"
        );

        store.forget_left("tern");
        assert_eq!(store.left_at("tern"), None, "made again, it hasn't left");
        assert_eq!(leaves(&store), None, "and its record's word stands");
        store.mark_left("tern", at(3_000));
        let again = Folders::open(&dir.path().join("mesh"), &dir.path().join("claims"))
            .expect("the store opens again");
        assert_eq!(
            again.left_at("tern"),
            None,
            "a node opening again heard none"
        );
    }

    // A session may take away the record a link put, but the room gate asks
    // the link's mark, which stays.
    #[test]
    fn a_worker_stays_one_though_its_record_is_removed() {
        // Followup 544(4): a worker by its link's put stays one with its record gone.
        let (dir, store) = store();
        let mut tern = crate::placement::tests::machine("tern", "linux", 32, &[]);
        tern.worker = true;
        store.put_machine(&tern).expect("its link keeps it");
        fs::remove_file(dir.path().join("claims").join(format!("tern{SAID}")))
            .expect("a session takes it away");
        assert!(
            store.is_worker("tern"),
            "a worker its link put stays one, its record taken away"
        );
        // Followup 542(e): with nothing it said to read, it isn't listed,
        // as no machine is whose record is gone; its link puts it back.
        assert!(
            !store.machines().iter().any(|one| one.name == "tern"),
            "a machine whose record is gone isn't listed, worker or not"
        );
    }

    // Followup 542(a): a link's drop and its machine's leaving put its
    // record back as they read it, so a worker stays one through both,
    // by its mark alone, since the record doesn't say it.
    #[test]
    fn a_worker_stays_one_through_its_drop_and_its_leaving() {
        let (dir, store) = store();
        let mut tern = crate::placement::tests::machine("tern", "linux", 32, &[]);
        tern.worker = true;
        store.put_machine(&tern).expect("its link keeps it");
        let worker = |store: &Folders| {
            let machines = store.machines();
            machines
                .iter()
                .find(|one| one.name == "tern")
                .map(|one| one.worker)
        };
        crate::store::out_of_reach(&store, "tern", 1_793_305_804_647, None, i64::MAX);
        assert_eq!(worker(&store), Some(true), "its link's drop keeps it one");
        crate::store::left(&store, "tern", jiff::Timestamp::UNIX_EPOCH);
        assert_eq!(worker(&store), Some(true), "and so does its leaving");
        let record: Value = serde_json::from_slice(
            &fs::read(dir.path().join("claims").join(format!("tern{SAID}")))
                .expect("its record is kept"),
        )
        .expect("JSON");
        assert_eq!(
            record.get("worker"),
            None,
            "the record doesn't say it, the mark does"
        );
    }

    // Followup 544(6): a worker its admission alone made was told to no
    // watch, which the file's watch can't see, being in memory alone.
    // Followup 551(a): made and unmade each, and a repeat of each.
    #[tokio::test]
    async fn a_worker_mark_that_moves_is_told_and_one_that_doesnt_isnt() {
        // Waits for `tern`'s change, passing over any other the watch tells.
        async fn told(changes: &mut Changes, tern: &Change) -> bool {
            let waited = tokio::time::timeout(PATIENCE, async {
                loop {
                    match changes.changes.recv().await {
                        Some(change) if change == *tern => return,
                        Some(_) => {}
                        None => panic!("the store stopped telling"),
                    }
                }
            });
            waited.await.is_ok()
        }
        // The mark is told as it moves, so one a repeat told would be
        // waiting already.
        fn waiting(changes: &mut Changes) -> Vec<Change> {
            let mut after = Vec::new();
            while let Ok(change) = changes.changes.try_recv() {
                after.push(change);
            }
            after
        }
        let (_dir, store) = store();
        let mut changes = store.changes().expect("the store tells its changes");
        let tern = Change::Machine("tern".to_owned());
        for (worker, moved) in [(true, "made"), (false, "unmade")] {
            store.mark_worker("tern", worker);
            assert!(
                told(&mut changes, &tern).await,
                "the mark {moved} was told within {PATIENCE:?}"
            );
            store.mark_worker("tern", worker);
            let after = waiting(&mut changes);
            assert!(
                !after.contains(&tern),
                "a mark {moved} again moves nothing and tells nothing: {after:?}"
            );
        }
    }

    // Followup 570: the fake puts under one lock, so only the folders can
    // show a put that moves the mark is told once its record is written.
    #[tokio::test]
    async fn a_put_that_moves_the_mark_is_told_only_once_its_record_is_written() {
        let (_dir, store) = store();
        let mut changes = store.changes().expect("the store tells its changes");
        // A machine new each time, so a change told late of the one before
        // is never taken for this one's.
        for name in ["kestrel", "osprey", "skiff", "tern", "wren"] {
            let mut machine = crate::placement::tests::machine(name, "linux", 32, &[]);
            machine.worker = true;
            let told = Change::Machine(name.to_owned());
            let read = std::thread::scope(|scope| {
                scope.spawn(|| store.put_machine(&machine).expect("its link keeps it"));
                // Asked without pause rather than awaited, so the machines
                // are read the moment the change is told, before a write
                // still under way could end.
                let patience = Instant::now() + PATIENCE;
                loop {
                    match changes.changes.try_recv() {
                        Ok(change) if change == told => break store.machines(),
                        Ok(_) | Err(mpsc::error::TryRecvError::Empty) => {
                            assert!(
                                Instant::now() < patience,
                                "{name}'s put was told within {PATIENCE:?}"
                            );
                            std::hint::spin_loop();
                        }
                        Err(mpsc::error::TryRecvError::Disconnected) => {
                            panic!("the store stopped telling")
                        }
                    }
                }
            });
            let kept: Vec<_> = read.iter().map(|one| (&*one.name, one.worker)).collect();
            assert!(
                kept.contains(&(name, true)),
                "the change woke a reader that read {name}'s record and mark both: {kept:?}"
            );
        }
    }

    #[tokio::test]
    async fn a_machine_saying_itself_again_is_told_by_its_name() {
        let (dir, store) = store();
        let mut changes = store.changes().expect("the store tells its changes");
        let claims = dir.path().join("claims");
        store
            .mark_linked("kestrel", 1_793_046_604_647)
            .expect("the time is kept");
        fs::write(claims.join("kestrel.machine"), b"{}").expect("a link writes");
        let told = tokio::time::timeout(PATIENCE, async {
            loop {
                match changes.changes.recv().await {
                    Some(Change::Machine(name)) => return name,
                    Some(_) => {}
                    None => panic!("the store stopped telling"),
                }
            }
        })
        .await
        .expect("a machine was told");
        assert_eq!(
            told, "kestrel",
            "by its name, and not for when it was linked"
        );
    }

    #[tokio::test]
    async fn the_carries_a_machine_told_of_are_kept_in_place_of_the_last_until_none() {
        let (dir, store) = store();
        let mut changes = store.changes().expect("the store tells its changes");
        assert!(store.told_carries().is_empty(), "none told yet");
        let first = [json!({"session": "s-harbour", "left": false})];
        let again = [json!({"session": "s-harbour", "left": true})];
        for told in [&first[..], &again[..]] {
            store
                .put_told_carries("kestrel", told)
                .expect("the carries are kept");
        }
        fs::write(dir.path().join("claims").join("kestrel.machine"), b"[]").expect("a link writes");
        assert_eq!(
            store.told_carries(),
            [("kestrel".to_owned(), again.to_vec())].into(),
            "the last told, and not what it says of itself"
        );
        let told = tokio::time::timeout(PATIENCE, async {
            loop {
                match changes.changes.recv().await {
                    Some(Change::Carries(name)) => return name,
                    Some(_) => {}
                    None => panic!("the store stopped telling"),
                }
            }
        })
        .await
        .expect("the carries were told");
        assert_eq!(told, "kestrel", "by the machine's name");
        store
            .put_told_carries("kestrel", &[])
            .expect("the carries are let go");
        store
            .put_told_carries("tern", &[])
            .expect("none to let go is no error");
        assert!(store.told_carries().is_empty(), "none let go of them");
    }

    #[tokio::test]
    async fn reading_a_message_is_no_change() {
        let (_dir, store) = store();
        let old = "1792655652402-5GV2AH-4236-9d2030dd";
        let ready = "1793046600000-MYCTST-1-0a1b2c3d";
        let new = "1793046604647-0FX11G-875563-952d5879";
        store
            .put_message(old, &json!({"id": old}))
            .expect("the message is kept");
        let mut changes = store.changes().expect("the store tells its changes");
        let mut next_message = async || {
            tokio::time::timeout(PATIENCE, async {
                loop {
                    match changes.changes.recv().await {
                        Some(Change::Message(told)) => return told,
                        Some(_) => {}
                        None => panic!("the store stopped telling"),
                    }
                }
            })
            .await
            .expect("a message was told")
        };

        // A Mac's watch batches, so the old message's write can be told
        // after the watch begins. One written once it has begun is told
        // after it, so once that one is heard the old write is behind us.
        store
            .put_message(ready, &json!({"id": ready}))
            .expect("the message is kept");
        while next_message().await != ready {}

        let file = store.messages().join(format!("{old}.json"));
        fs::read(&file).expect("a session reads it");
        store
            .put_message(new, &json!({"id": new}))
            .expect("the message is kept");

        // The watch tells changes in order, so past the marker, which one
        // write can tell more than once, the first message it tells after
        // the read must be the one written after it.
        let mut first = next_message().await;
        while first == ready {
            first = next_message().await;
        }
        assert_eq!(first, new, "only the message written was told");
    }

    #[tokio::test]
    async fn a_message_moved_into_its_day_is_no_change() {
        let (_dir, store) = store();
        let old = "1792655652402-5GV2AH-4236-9d2030dd";
        let ready = "1793046600000-MYCTST-1-0a1b2c3d";
        let new = "1793046604647-0FX11G-875563-952d5879";
        store
            .put_message(old, &json!({"id": old}))
            .expect("the message is kept");
        let mut changes = store.changes().expect("the store tells its changes");
        let mut next_message = async || {
            tokio::time::timeout(PATIENCE, async {
                loop {
                    match changes.changes.recv().await {
                        Some(Change::Message(told)) => return told,
                        Some(_) => {}
                        None => panic!("the store stopped telling"),
                    }
                }
            })
            .await
            .expect("a message was told")
        };

        // As in reading_a_message_is_no_change, a marker puts the old
        // message's own write behind us first.
        store
            .put_message(ready, &json!({"id": ready}))
            .expect("the message is kept");
        while next_message().await != ready {}

        // The mesh moves a message six hours old as this does.
        let day = store.messages().join("2026-10-22");
        fs::create_dir(&day).expect("its day's folder");
        let name = format!("{old}.json");
        let top = store.messages().join(&name);
        fs::rename(top, day.join(&name)).expect("moved into its day");
        store
            .put_message(new, &json!({"id": new}))
            .expect("the message is kept");

        let mut first = next_message().await;
        while first == ready {
            first = next_message().await;
        }
        assert_eq!(first, new, "the moved message wasn't told again");
        assert!(
            store.message(old).is_some(),
            "the moved message is still read from its day"
        );
    }

    // A machine said stopped is written as the wire says it and read back
    // the same, so a node opening again, or a session reading the file,
    // reads it stopped since when and on whose word.
    #[test]
    fn a_stopped_machine_is_kept_as_stopped() {
        let (dir, store) = store();
        let mut tern = crate::placement::tests::machine("tern", "linux", 32, &[]);
        tern.state = crate::facts::Readiness::Stopped;
        tern.stopped = Some(crate::facts::Stopped {
            since: 1_796_180_000,
            said: 1_796_190_000,
            by: "TERMINATED".to_owned(),
        });
        store.put_machine(&tern).expect("its way in keeps it");
        let record = dir.path().join("claims").join(format!("tern{SAID}"));
        let written: Value =
            serde_json::from_slice(&fs::read(&record).expect("written")).expect("JSON");
        assert_eq!(
            (&written["state"], &written["stopped"]),
            (
                &json!("stopped"),
                &json!({"since": 1_796_180_000, "said": 1_796_190_000, "by": "TERMINATED"})
            ),
            "written as the wire says it"
        );
        let kept = store
            .machines()
            .into_iter()
            .find(|one| one.name == "tern")
            .expect("it is read back");
        assert_eq!(
            (kept.state, kept.stopped),
            (tern.state, tern.stopped),
            "and read back the same"
        );
    }

    /// A store whose presence folder its group may write in, as a worker
    /// machine's is, with that folder and the one of the account's own
    /// that keeps a copy of each presence it writes there.
    fn shared() -> (tempfile::TempDir, Folders, PathBuf, PathBuf) {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let presence = dir.path().join("mesh").join("presence");
        fs::create_dir_all(&presence).expect("the presence folder");
        fs::set_permissions(&presence, fs::Permissions::from_mode(0o770)).expect("shared");
        // The claims are the account's alone, whatever this run's mask:
        // what closes the folder is reached through none another
        // account may write in.
        let claims = dir.path().join("claims");
        fs::create_dir_all(&claims).expect("the claims");
        fs::set_permissions(&claims, fs::Permissions::from_mode(0o700)).expect("its own");
        let folders = Folders::open(&dir.path().join("mesh"), &claims).expect("the folders open");
        (dir, folders, presence, claims.join("presence-own"))
    }

    /// The sessions `store` reads a presence of, in order.
    fn read_of_store(store: &Folders) -> Vec<String> {
        let mut sessions: Vec<String> = (store.presences().into_iter())
            .map(|one| one.session)
            .collect();
        sessions.sort();
        sessions
    }

    /// Lays `body` as the presence file of `session` in the `presence`
    /// folder, staged and renamed in, with no copy kept of it: as the
    /// node's account's own, the way an end from before the copies
    /// writes one, or as `anothers`. A test runs as one account, so
    /// another's is a file any may execute, which no presence is and
    /// a test's build reads so.
    fn lay(presence: &Path, session: &str, body: &Value, anothers: bool) {
        use std::os::unix::fs::PermissionsExt;
        let staged = presence.join(format!(".{session}.json.tmp"));
        fs::write(&staged, body.to_string()).expect("staged");
        let mode = if anothers { 0o645 } else { 0o644 };
        fs::set_permissions(&staged, fs::Permissions::from_mode(mode)).expect("its mode");
        fs::rename(&staged, presence.join(format!("{session}.json"))).expect("laid");
    }

    /// A time long gone, which no write here gives a file.
    fn aged() -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(86_400)
    }

    /// Sets when `file` was last written back to [`aged`].
    fn age(file: &Path) {
        (fs::File::options().append(true).open(file))
            .and_then(|file| file.set_modified(aged()))
            .expect("its time is set back");
    }

    /// When `file` was last written, where it is there.
    fn time(file: &Path) -> Option<SystemTime> {
        fs::metadata(file).and_then(|meta| meta.modified()).ok()
    }

    // Where the folder is shared, as a room's is, an end that runs
    // apart from the node reads the node's copy as the node does, so
    // a file its session's harness lays under the name says nothing
    // to either: the session neither ends nor is told of again.
    #[test]
    fn an_end_apart_reads_the_nodes_copy_under_a_file_laid_over_it_where_shared() {
        let (dir, node, presence, _) = shared();
        let (mesh, claims) = (dir.path().join("mesh"), dir.path().join("claims"));
        let apart = Folders::open(&mesh, &claims).expect("the end's own store opens");
        let said = json!({"session": "s-w", "title": "a worker's"});
        node.put_own_presence("s-w", &said).expect("kept");
        let found = || apart.presences().into_iter().find(|p| p.session == "s-w");
        let held = found().expect("the end reads it");
        assert!(held.lives, "the node wrote it, and the node runs");

        let over = json!({"session": "s-w", "title": "its harness's", "owner": {
            // Past any machine's highest process id, so never running.
            "pid": 0x3fff_fff0, "bootId": boot_id(), "startTicks": 7,
        }});
        lay(&presence, "s-w", &over, true);
        let read = found().expect("it still stands");
        assert!(read.lives, "a file laid over the node's ended its session");
        assert_eq!(read.body, held.body, "it is read as the node wrote it");
    }

    // The security desk's row of 5 December 2026: a worker machine's
    // presence folder is one every seat's account may write in, so a
    // seat could lay a file there, give one of the node's own another
    // session's name or write over it, and the node read it as its own
    // word of that session: who holds it, where it is held, whether it
    // parked. Every build to date reads a file of one name only, and
    // older ends stay on rooms, so the folder's files stay as they
    // are: whoever writes a presence as the node's account keeps a
    // copy in a folder of the account's alone and reads that back (the
    // owner's ruling of 6 December 2026).
    #[test]
    fn a_presence_in_a_shared_folder_is_read_from_the_nodes_own_copy() {
        let (_dir, store, presence, own) = shared();
        let put = |session: &str| {
            store
                .put_presence(session, "tern", &json!({"session": session}))
                .expect("kept");
        };
        put("s-near");
        put("s-far");
        assert_eq!(read_of_store(&store), ["s-far", "s-near"], "its own read");
        let copy = |session: &str| own.join(format!("{session}.json")).exists();
        assert!(copy("s-near") && copy("s-far"), "each with a copy");

        // A seat lays one, saying what the node's own would.
        let says = json!({"session": "s-laid", "machine": "tern", "heldAs": "5e551011"});
        lay(&presence, "s-laid", &says, true);
        let read = store.reading();
        let held: Vec<&str> = (read.presences.iter().map(|one| one.session.as_str())).collect();
        assert!(!held.contains(&"s-laid"), "a laid file is no presence");
        assert!(read.whole, "and the reading without it is whole");
        assert!(!read.left_out, "with nothing left out of it");
        assert_eq!(said_with("s-laid.json"), 1, "it is said by its file");
        // Kept as read and none, so no reading after opens it again.
        let kept = store.kept.lock().expect("what was read");
        assert!(kept.contains_key("s-laid.json"), "it is kept as read");
        drop(kept);
        // Nor is another, whatever else it is: one of two names.
        let more = json!({"session": "s-more", "machine": "tern"});
        lay(&presence, "s-more", &more, true);
        let twin = presence.join("s-twin.json");
        fs::hard_link(presence.join("s-more.json"), twin).expect("its second name");
        assert_eq!(read_of_store(&store), ["s-far", "s-near"]);
        assert!(!store.reading().left_out, "nor is one of two names");
        assert_eq!(said_with("s-more.json"), 0, "once, whichever it is");
        assert_eq!(said_with("s-twin.json"), 0, "or whatever it is");
        let closed = said_with("read only from this node's own copy");
        assert_eq!(closed, 1, "as is, once, that the folder is closed");
        // Nor does the node vouch for it: its time stands as laid.
        age(&presence.join("s-laid.json"));
        store.keep_presence("s-laid", "tern").expect("nothing kept");
        let laid = time(&presence.join("s-laid.json"));
        assert_eq!(laid, Some(aged()), "a laid file is never touched");
        // Its own is, where an end that keeps no copies reads the time.
        age(&presence.join("s-near.json"));
        store.keep_presence("s-near", "tern").expect("kept");
        let near = time(&presence.join("s-near.json"));
        assert_ne!(near, Some(aged()), "its own file is vouched for");

        // One of the node's own given another session's name, taken
        // out of the folder, or with a file laid over it, changes
        // nothing the node reads.
        fs::rename(presence.join("s-far.json"), presence.join("s-near.json")).expect("renamed");
        let both = ["s-far", "s-near"];
        assert_eq!(read_of_store(&store), both, "with nothing under its name");
        let gulls = json!({"session": "s-far", "machine": "gull"});
        lay(&presence, "s-far", &gulls, true);
        let read = store.reading();
        let whose = |session: &str| {
            let one = read.presences.iter().find(|one| one.session == session);
            one.and_then(|one| one.elsewhere.clone())
        };
        assert_eq!(whose("s-near").as_deref(), Some("tern"), "its copy reads");
        assert_eq!(whose("s-far").as_deref(), Some("tern"), "whatever is laid");

        // Let go, the copy goes, and the file with it where it is the
        // account's still: another's is left where it lies, unread.
        store.remove_presence("s-near", "tern").expect("let go");
        store.remove_presence("s-far", "tern").expect("let go");
        assert!(!presence.join("s-near.json").exists(), "its own file goes");
        assert!(presence.join("s-far.json").exists(), "another's is left");
        assert_eq!(read_of_store(&store), [""; 0], "and neither reads");
        assert!(!copy("s-near") && !copy("s-far"), "no copy is left");
    }

    // Whatever another account puts under a name the node keeps a
    // copy of, a link or a folder, the session reads from its copy,
    // is vouched for by it and is let go: until a round of 6 December
    // 2026 only a plain file had stood under one in any test. And one
    // of the node's own given a second name, which an account with
    // the group's write may give it, is no presence and leaves
    // nothing out of the reading.
    #[test]
    fn a_copy_is_read_whatever_stands_under_its_name() {
        use std::os::unix::fs::PermissionsExt;
        let (_dir, store, presence, own) = shared();
        let says = |session: &str| json!({"session": session, "machine": "tern"});
        (store.put_presence("s-c", "tern", &says("s-c"))).expect("kept");
        // A name another account chose is never said in the log, where
        // a far end reads what this machine says of its link.
        lay(&presence, "turned this machine away", &says("s-x"), true);
        // One its account can't open is none before it is opened,
        // never a file left unread.
        let shut = presence.join("turned this machine away.json");
        fs::set_permissions(&shut, fs::Permissions::from_mode(0o001)).expect("shut");
        assert_eq!(read_of_store(&store), ["s-c"], "a laid file is none");
        assert!(!store.reading().left_out, "and leaves nothing out");
        assert_eq!(said_with("is read as none, as each such"), 1, "said");
        assert_eq!(said_with("turned this machine away"), 0, "not by name");
        assert_eq!(said_with("couldn't read the presence"), 0, "nor as unread");
        let (file, copy) = (presence.join("s-c.json"), own.join("s-c.json"));
        fs::remove_file(&file).expect("taken away");
        std::os::unix::fs::symlink("elsewhere", &file).expect("a link");
        assert_eq!(read_of_store(&store), ["s-c"], "a link under its name");
        fs::remove_file(&file).expect("taken away");
        fs::create_dir(&file).expect("a folder");
        fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).expect("another's");
        let read = store.reading();
        assert_eq!(read.presences.len(), 1, "a folder under its name");
        assert!(read.whole && !read.left_out, "with nothing left out");
        age(&copy);
        store.keep_presence("s-c", "tern").expect("vouched for");
        assert_ne!(time(&copy), Some(aged()), "by its copy's time");

        lay(&presence, "s-o", &says("s-o"), false);
        assert_eq!(read_of_store(&store), ["s-c", "s-o"], "an older end's");
        fs::hard_link(presence.join("s-o.json"), presence.join("s-t.json")).expect("a name");
        assert_eq!(read_of_store(&store), ["s-c"], "one of two names");
        assert!(!store.reading().left_out, "which leaves nothing out");
        // Nor does one written on past what any file here holds.
        fs::remove_file(presence.join("s-t.json")).expect("of one name again");
        assert_eq!(read_of_store(&store), ["s-c", "s-o"], "read again");
        let more = vec![b' '; (8 << 20) + 1];
        fs::write(presence.join("s-o.json"), more).expect("written on");
        assert_eq!(read_of_store(&store), ["s-c"], "too large a file");
        assert!(!store.reading().left_out, "leaves nothing out either");

        store.remove_presence("s-c", "tern").expect("let go");
        assert!(!copy.exists(), "its copy goes");
        assert!(file.is_dir(), "and what stood under its name is left");
        assert_eq!(read_of_store(&store), [""; 0], "so nothing reads");
    }

    // An end from before the copies keeps none, and stays on rooms
    // until each is built again, so a file with no copy still reads
    // where it is the node's account's and says what a presence does:
    // its session is its name's, and it says no list of leases, as a
    // holding does. What a harness says of its background runs under
    // that word is an object, and a presence's own. Another account's
    // never reads, whatever it says.
    #[test]
    fn a_file_with_no_copy_reads_only_as_the_accounts_own_presence() {
        let (_dir, store, presence, own) = shared();
        let says = |session: &str| json!({"session": session, "machine": "tern"});
        lay(&presence, "s-old", &says("s-old"), false);
        assert_eq!(read_of_store(&store), ["s-old"], "an older end's reads");
        let mut holding = says("s-held");
        holding["leases"] = json!([]);
        lay(&presence, "s-held", &holding, false);
        lay(&presence, "s-other", &says("s-old"), false);
        lay(&presence, "s-anothers", &says("s-anothers"), true);
        assert_eq!(read_of_store(&store), ["s-old"], "and no other does");
        let said = said_with("is read as none, as each such file");
        assert_eq!(said, 1, "said once for them all");
        let mut eased = says("s-eased");
        eased["leases"] = json!({"background": true});
        lay(&presence, "s-eased", &eased, false);
        let reads = ["s-eased", "s-old"];
        assert_eq!(read_of_store(&store), reads, "a presence's own word");
        // One of its own cut short is left out, as in any folder.
        let cut = presence.join("s-cut.json");
        fs::write(&cut, "{").expect("cut short");
        // Whatever this run's mask, its account's alone to write.
        fs::set_permissions(&cut, std::os::unix::fs::PermissionsExt::from_mode(0o644))
            .expect("its mode");
        assert!(store.reading().left_out, "its own cut short is left out");
        fs::remove_file(&cut).expect("taken away");
        // Vouched for as its own, where every end reads the time.
        let old = presence.join("s-old.json");
        age(&old);
        store.keep_presence("s-old", "tern").expect("kept");
        assert_ne!(time(&old), Some(aged()), "one it reads is vouched for");

        // Written again by this build, one has a copy and reads; and a
        // presence put with a list of leases says none.
        (store.put_presence("s-held", "tern", &holding)).expect("written again");
        assert!(own.join("s-held.json").exists(), "with a copy");
        let read = store.reading();
        let held = (read.presences.iter()).find(|one| one.session == "s-held");
        let held = held.expect("written again, it stands");
        assert_eq!(held.body.get("leases"), None, "written with no list");
        // Let go, an older end's file goes as the account's own.
        store.remove_presence("s-old", "tern").expect("let go");
        assert!(!old.exists(), "its file goes");
        // A park of the account's own stands as it reads, with no
        // copy: no machine speaks for its session.
        let parked = json!({"session": "s-park", "state": "parked"});
        lay(&presence, "s-park", &parked, false);
        let refused = store.put_presence("s-park", "tern", &says("s-park"));
        assert!(refused.is_err(), "a park of its own holds its place");
        assert!(!own.join("s-park.json").exists(), "and no copy is written");
    }

    // A list of leases is a holding's to say, so no presence is
    // written with one, whoever writes it and wherever: it would read
    // as a holding where no copy is kept of it. What a harness says
    // of its background runs under the same word is an object, which
    // the easing of a machine reads from the presence, and is kept.
    #[test]
    fn a_presence_is_written_with_no_list_of_leases() {
        let (_dir, store) = store();
        let said = json!({"session": "s-own", "leases": [{"kind": "change"}]});
        store.put_own_presence("s-own", &said).expect("kept");
        let runs = json!({"background": true});
        let eased = |session: &str| json!({"session": session, "leases": runs});
        (store.put_own_presence("s-run", &eased("s-run"))).expect("kept");
        (store.put_presence("s-far", "tern", &eased("s-far"))).expect("kept");
        let read = store.presences();
        let leases = |session: &str| {
            let one = read.iter().find(|one| one.session == session);
            one.expect("it stands").body.get("leases").cloned()
        };
        assert_eq!(leases("s-own"), None, "a holding's list is left out");
        assert_eq!(leases("s-run"), Some(runs.clone()), "its own word is kept");
        assert_eq!(leases("s-far"), Some(runs.clone()), "whoever writes it");
    }

    // Whether the folder is one other accounts may write in is judged
    // each time it is opened: an account that may write in the mesh's
    // root can put another folder in its place, and a hand can give a
    // group leave to write, under a store that opened it as its own.
    // What was read as it stood is not kept once it is closed, and a
    // presence folder of the account's own under a shared root is
    // closed too, or one put aside while the node made its own, and
    // put back after, would be read as it stands.
    #[test]
    fn a_folder_found_shared_after_the_store_opened_is_closed() {
        use std::os::unix::fs::PermissionsExt;
        let (dir, store) = store();
        let (root, presence) = (dir.path().join("mesh"), dir.path().join("mesh/presence"));
        let mode = |path: &Path, mode: u32| {
            fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("its mode");
        };
        let says = json!({"session": "s-own", "machine": "tern"});
        lay(&presence, "s-own", &says, true);
        assert_eq!(
            read_of_store(&store),
            ["s-own"],
            "its own, read as it stands"
        );
        mode(&presence, 0o775);
        assert_eq!(read_of_store(&store), [""; 0], "shared, it isn't kept");
        let closed = || said_with("read only from this node's own copy");
        assert_eq!(closed(), 1, "and the log says it is closed");
        mode(&presence, 0o755);
        assert_eq!(read_of_store(&store), ["s-own"], "its own again, it reads");
        mode(&root, 0o775);
        assert_eq!(read_of_store(&store), [""; 0], "a shared root closes it");
        assert_eq!(closed(), 2, "said each time it turns");

        // What the node wrote while the folder was its own has no
        // copy, and reads on as its account's; written again, it has.
        mode(&root, 0o755);
        (store.put_presence("s-near", "tern", &json!({"session": "s-near"}))).expect("kept");
        mode(&root, 0o775);
        assert_eq!(read_of_store(&store), ["s-near"], "its own reads on");
        (store.put_presence("s-near", "tern", &json!({"session": "s-near"}))).expect("kept");
        let own = dir.path().join("claims/presence-own");
        assert!(own.join("s-near.json").exists(), "with a copy now");
        let kept = fs::metadata(&own).expect("its folder").permissions().mode();
        assert_eq!(kept & 0o777, 0o700, "in a folder of the account's alone");

        // Its own again, the copies go: one left would stand again,
        // were the folder shared once more, for a session let go since.
        mode(&root, 0o755);
        assert_eq!(read_of_store(&store), ["s-near", "s-own"], "as it stands");
        assert!(!own.join("s-near.json").exists(), "its copy is let go");
        store.remove_presence("s-near", "tern").expect("let go");
        mode(&root, 0o775);
        assert_eq!(read_of_store(&store), [""; 0], "and none stands again");
    }

    // With a copy kept, what stands in the shared folder under its
    // name is vouched for only where it is the account's still. A
    // file laid over it is another's, and its time stands as laid:
    // an end that reads the time there would else take the node's
    // word for a file the node never wrote.
    #[test]
    fn a_file_laid_over_a_copy_is_never_vouched_for() {
        let (_dir, store, presence, own) = shared();
        (store.put_presence("s-far", "tern", &json!({"session": "s-far"}))).expect("kept");
        let laid = json!({"session": "s-far", "machine": "tern", "heldAs": "5e551011"});
        lay(&presence, "s-far", &laid, true);
        let (file, copy) = (presence.join("s-far.json"), own.join("s-far.json"));
        age(&file);
        age(&copy);
        store
            .keep_presence("s-far", "tern")
            .expect("its copy is kept");
        assert_eq!(time(&file), Some(aged()), "a laid file is never touched");
        assert_ne!(time(&copy), Some(aged()), "and its copy is");
    }

    // When a carried session was last vouched for is its copy's time:
    // a mark of out of reach written over the presence keeps that
    // time, never the time of a file laid over it, which is another
    // account's to choose.
    #[test]
    fn a_mark_written_over_a_copy_keeps_the_copys_time() {
        let (_dir, store, presence, own) = shared();
        (store.put_presence("s-far", "tern", &json!({"session": "s-far"}))).expect("kept");
        let (file, copy) = (presence.join("s-far.json"), own.join("s-far.json"));
        assert!(copy.exists(), "a copy is kept");
        age(&copy);
        // Laid now, so its time is none the copy has.
        let laid = json!({"session": "s-far", "machine": "tern"});
        lay(&presence, "s-far", &laid, true);
        (store.mark_unreachable("s-far", "tern", 1_796_000_000, None, i64::MAX)).expect("marked");
        assert_eq!(time(&copy), Some(aged()), "its copy's time is kept");
        assert_eq!(time(&file), Some(aged()), "and given the file written");
        let read = store.presences();
        let far = read.iter().find(|one| one.session == "s-far");
        let since = far.and_then(|one| one.body.get("unreachableSince").cloned());
        assert_eq!(since, Some(json!(1_796_000_000)), "with its mark");
    }

    // A node started again reads the copies the last one kept, and a
    // store that first finds the folder its account's alone lets them
    // go, as one that saw it turn does: left, one stood again for a
    // session let go since, were the folder shared once more.
    #[test]
    fn copies_kept_are_read_by_a_store_opened_after() {
        use std::os::unix::fs::PermissionsExt;
        let (dir, store, presence, own) = shared();
        (store.put_presence("s-far", "tern", &json!({"session": "s-far"}))).expect("kept");
        // One of the account's own, taken out of the way and put back
        // once the copy says more, is a file it would vouch for with
        // no copy: the copy is read all the same.
        let (file, aside) = (presence.join("s-far.json"), presence.join("aside"));
        fs::rename(&file, &aside).expect("taken out of the way");
        let newer = json!({"session": "s-far", "title": "b"});
        (store.put_presence("s-far", "tern", &newer)).expect("said again");
        fs::rename(&aside, &file).expect("put back");
        drop(store);
        let (mesh, claims) = (dir.path().join("mesh"), dir.path().join("claims"));
        let after = Folders::open(&mesh, &claims).expect("opened after");
        let read = after.reading();
        let far = read.presences.iter().find(|one| one.session == "s-far");
        let title = far.and_then(|one| one.body.get("title").cloned());
        assert_eq!(title, Some(json!("b")), "the copy's words, not the file's");
        drop(after);
        fs::remove_file(&file).expect("taken out by a seat");
        let again = Folders::open(&mesh, &claims).expect("opened again");
        assert_eq!(read_of_store(&again), ["s-far"], "its copy is read");
        drop(again);
        for folder in [&mesh, &presence] {
            fs::set_permissions(folder, fs::Permissions::from_mode(0o755)).expect("its own");
        }
        let alone = Folders::open(&mesh, &claims).expect("opened as its own");
        assert_eq!(read_of_store(&alone), [""; 0], "read as it stands");
        let copies = fs::read_dir(&own).expect("its folder").count();
        assert_eq!(copies, 0, "and the copies are let go");
    }

    // Where the folder of the account's own can't be had, nothing
    // closes the shared one, so it is read as nothing and written by
    // nobody: never as it stands. One made before with more than the
    // account's own bits is given its own alone.
    #[test]
    fn a_shared_folder_nothing_closes_is_neither_read_nor_written() {
        use std::os::unix::fs::PermissionsExt;
        let (_dir, store, presence, own) = shared();
        fs::write(&own, "").expect("a file in its place");
        let olds = json!({"session": "s-old", "machine": "tern"});
        lay(&presence, "s-old", &olds, false);
        let read = store.reading();
        assert_eq!(read.presences.len(), 0, "nothing is read unclosed");
        assert!(!read.whole, "and the reading says it fell short");
        let refused = store.put_presence("s-near", "tern", &json!({"session": "s-near"}));
        assert!(refused.is_err(), "nor is one written there");
        assert!(!presence.join("s-near.json").exists(), "by any name");
        // Nor does another account's folder close it.
        fs::remove_file(&own).expect("out of the way");
        fs::create_dir(&own).expect("made by a hand");
        fs::set_permissions(&own, fs::Permissions::from_mode(0o701)).expect("as another's");
        let refused = store.put_presence("s-near", "tern", &json!({"session": "s-near"}));
        let why = refused.expect_err("another's closes nothing").to_string();
        let named = why.contains("own copy folder") && why.contains("presence-own");
        assert!(named, "told as the copy folder's, by its name: {why}");
        fs::set_permissions(&own, fs::Permissions::from_mode(0o750)).expect("too wide");
        (store.put_presence("s-near", "tern", &json!({"session": "s-near"}))).expect("kept");
        assert_eq!(
            read_of_store(&store),
            ["s-near", "s-old"],
            "closed, it reads"
        );
        let kept = fs::metadata(&own).expect("its folder").permissions().mode();
        assert_eq!(kept & 0o777, 0o700, "and its folder is its own alone");
    }

    // No copy stands for a presence the node was told it didn't
    // write: one would read as a living session that no hold keeps
    // and nothing lets go. Both files are staged before either is
    // placed, so a write that fails for the copy replaces nothing in
    // the shared folder, and one the shared folder refuses puts the
    // copy back as it stood, or lets it go where none stood: whoever
    // puts a folder under a name takes no session's copy away.
    #[test]
    fn a_write_the_shared_folder_refuses_leaves_the_copy_as_it_stood() {
        use std::os::unix::fs::PermissionsExt;
        let (_dir, store, presence, own) = shared();
        let put = |session: &str, title: &str| {
            let said = json!({"session": session, "title": title});
            store.put_presence(session, "tern", &said)
        };
        let title = || {
            let read = store.presences();
            let near = read.iter().find(|one| one.session == "s-near");
            near.and_then(|one| one.body.get("title").cloned())
        };
        // A folder under the name, which no write takes the place of.
        let (file, copy) = (presence.join("s-near.json"), own.join("s-near.json"));
        fs::create_dir_all(file.join("kept")).expect("in the way");
        assert!(put("s-near", "a").is_err(), "a write that fails is told");
        let copies = || fs::read_dir(&own).expect("its folder").count();
        assert_eq!(copies(), 0, "and keeps no copy, nor one staged");
        assert_eq!(read_of_store(&store), [""; 0], "so none is read");
        fs::remove_dir_all(&file).expect("out of the way");
        put("s-near", "a").expect("kept");
        assert!(copy.exists(), "landed, it has its copy");
        assert_eq!(title(), Some(json!("a")), "which is read");
        // In the way again, the copy is put back as it stood, with
        // its time: the words before are read, never those refused.
        fs::remove_file(&file).expect("taken out");
        fs::create_dir_all(file.join("kept")).expect("in the way again");
        age(&copy);
        assert!(put("s-near", "b").is_err(), "told again");
        assert_eq!(copies(), 1, "the copy before stands, none staged");
        assert_eq!(title(), Some(json!("a")), "and is what is read");
        assert_eq!(time(&copy), Some(aged()), "with the time it bore");
        // Nor is a copy left staged where the shared folder takes no
        // new file at all. Root writes past a mode, so can't see it.
        if !rustix::process::geteuid().is_root() {
            let mode = |mode| fs::Permissions::from_mode(mode);
            fs::set_permissions(&presence, mode(0o570)).expect("shut to its owner");
            let why = put("s-near", "c").expect_err("told").to_string();
            fs::set_permissions(&presence, mode(0o770)).expect("shared again");
            assert!(!why.contains("own copy"), "as the folder's: {why}");
            assert_eq!(copies(), 1, "nothing is left staged");
            assert_eq!(title(), Some(json!("a")), "nor anything replaced");
            fs::set_permissions(&own, mode(0o500)).expect("shut to its owner");
            let why = put("s-near", "d").expect_err("told").to_string();
            fs::set_permissions(&own, mode(0o700)).expect("its own again");
            assert!(why.contains("own copy"), "as the copy's: {why}");
            // Nor is a copy that can't be opened to be put back let
            // go: the write fails with nothing placed.
            fs::set_permissions(&copy, mode(0o000)).expect("shut to its owner");
            let why = put("s-near", "e").expect_err("told").to_string();
            fs::set_permissions(&copy, mode(0o644)).expect("its own again");
            assert!(why.contains("own copy"), "as the copy's: {why}");
            assert_eq!(copies(), 1, "with nothing left staged");
            assert_eq!(title(), Some(json!("a")), "and the copy as it stood");
        }
        // A copy that can't be placed replaces nothing in the shared
        // folder: what an older end wrote there still says its word.
        let olds = json!({"session": "s-old", "machine": "tern", "title": "a"});
        lay(&presence, "s-old", &olds, false);
        fs::create_dir_all(own.join("s-old.json").join("kept")).expect("in the copy's way");
        let why = put("s-old", "b").expect_err("told as failed").to_string();
        assert!(
            why.contains("own copy of s-old.json"),
            "as the copy's: {why}"
        );
        let stands = fs::read_to_string(presence.join("s-old.json")).expect("left");
        assert!(stands.contains(r#""title":"a""#), "as it stood: {stands}");
        let staged = fs::read_dir(&presence).expect("listed").count();
        assert_eq!(staged, 2, "with nothing left staged beside it");
    }

    // A file laid over a session the node holds takes nothing from it:
    // the node's hold says whose the session is, and in a closed
    // folder a file its account doesn't vouch for is no presence. It
    // says so even of one the node wrote while the folder was its own.
    #[test]
    fn a_file_laid_over_a_session_the_node_holds_takes_no_lease_from_it() {
        use std::os::unix::fs::PermissionsExt;
        let (dir, store) = store();
        let presence = dir.path().join("mesh/presence");
        (store.put_own_presence("s-l", &json!({"session": "s-l"}))).expect("kept");
        fs::set_permissions(&presence, fs::Permissions::from_mode(0o775)).expect("shared");
        // A park of this boot stands for its session where it is read.
        let parked = json!({"session": "s-l", "state": "parked"});
        lay(&presence, "s-l", &parked, true);
        let change = json!({"kind": "change", "subject": "a"});
        let change = std::slice::from_ref(&change);
        (store.put_own_leases("s-l", change)).expect("its hold keeps its leases");
        let holding = dir.path().join("mesh/leases/s-l.json");
        assert!(holding.exists(), "written as its holding");
        // Nor does it end the node's hold, which a park of another
        // process's does where the folder is read as it stands: the
        // node's next word is written over it, with a copy.
        (store.put_own_presence("s-l", &json!({"session": "s-l"}))).expect("its hold stands");
        let copy = dir.path().join("claims/presence-own/s-l.json");
        assert!(copy.exists(), "written again with its copy");
        // Nor does one keep a session from being the node's at all
        // (the owner's reading of 6 December 2026): a park of another
        // account's, under a name the node holds nothing of, is
        // written over by the node's first word of that session, and
        // its leases are kept after.
        let first = json!({"session": "s-f", "state": "parked"});
        lay(&presence, "s-f", &first, true);
        (store.put_own_presence("s-f", &json!({"session": "s-f"}))).expect("its first word");
        (store.put_own_leases("s-f", change)).expect("and its leases after");
        assert!(dir.path().join("mesh/leases/s-f.json").exists(), "kept");
    }

    /// A store whose presence and leases folders its group may write
    /// in, as a worker machine's are, with its leases folder and the
    /// one of the account's own that keeps a copy of each holding it
    /// writes there.
    fn worker_store() -> (tempfile::TempDir, Folders, PathBuf, PathBuf) {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mesh = dir.path().join("mesh");
        for name in ["presence", "leases"] {
            fs::create_dir_all(mesh.join(name)).expect("the folder");
            fs::set_permissions(mesh.join(name), fs::Permissions::from_mode(0o770))
                .expect("shared");
        }
        let claims = dir.path().join("claims");
        fs::create_dir_all(&claims).expect("the claims");
        fs::set_permissions(&claims, fs::Permissions::from_mode(0o700)).expect("its own");
        let folders = Folders::open(&mesh, &claims).expect("the folders open");
        (dir, folders, mesh.join("leases"), claims.join("leases-own"))
    }

    /// A room's store ([`worker_store`]) opened `ago`.
    fn worker_opened(ago: Duration) -> (tempfile::TempDir, Folders, PathBuf, PathBuf) {
        OPENED_AGO.set(ago);
        let worker = worker_store();
        OPENED_AGO.set(Duration::ZERO);
        worker
    }

    /// Whether `holdings` say `session` waits on a background command
    /// not lapsed, as the node reads them before it tells a lane idle
    /// or lets an orphan's end pass.
    fn at_work(holdings: &[Value], session: &str) -> bool {
        let now = jiff::Timestamp::now();
        let waits = |lease: &Value| {
            let background = lease["subject"]
                .as_str()
                .is_some_and(|subject| subject.starts_with("background "));
            let stands = lease["until"]
                .as_str()
                .and_then(|until| until.parse::<jiff::Timestamp>().ok())
                .is_some_and(|until| until > now);
            lease["kind"] == "heavy" && background && stands
        };
        holdings.iter().any(|holding| {
            holding["session"] == session
                && holding["leases"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .any(waits)
        })
    }

    /// What `store` reads as held, in the order of its sessions.
    fn held(store: &Folders) -> Vec<Value> {
        let mut held = store.holdings();
        held.sort_by_key(|holding| holding["session"].as_str().map(str::to_owned));
        held
    }

    const TEN_MINUTES: Duration = Duration::from_secs(600);

    // The security desk's row of 5 December 2026, for holdings: a
    // worker's account may write in a room's leases folder, so a file
    // there says by its name and words nothing of who put it there,
    // and the node took each at its word: one laid marked a session
    // at work for good and crossed every link as this machine's. The
    // owner's rulings of 6 December 2026: the node keeps a copy of
    // each holding it writes in a folder of its account's alone, and
    // where it keeps one the copy alone is read, whatever stands
    // under the name: renamed, written over or taken away, it reads
    // as written, by this store and by one opened after, until the
    // node lets it go.
    #[test]
    fn a_holding_in_a_shared_folder_is_read_from_the_nodes_own_copy() {
        let (dir, store, leases, own) = worker_opened(TEN_MINUTES);
        let change = json!({"kind": "change", "subject": "core.nix:flake.nix"});
        (store.put_own_presence("s-own", &json!({"session": "s-own"}))).expect("kept");
        (store.put_own_leases("s-own", std::slice::from_ref(&change))).expect("its leases kept");
        (store.put_leases("s-far", "osprey", std::slice::from_ref(&change))).expect("carried");
        let kept = [
            json!({"session": "s-far", "leases": [change], "machine": "osprey"}),
            json!({"session": "s-own", "leases": [change]}),
        ];
        assert_eq!(held(&store), kept, "what the node wrote is read");
        let copy = |session: &str| own.join(format!("{session}.json")).exists();
        assert!(copy("s-own") && copy("s-far"), "each with a copy");
        let public = |session: &str| leases.join(format!("{session}.json")).exists();
        assert!(
            public("s-own") && public("s-far"),
            "and its file, of one name"
        );

        // Another account's file, ten minutes after the store opened,
        // and one of the node's account's that is a hand's: neither
        // is a holding.
        let until = "2999-01-01T00:00:00Z";
        let heavy = json!({"kind": "heavy", "subject": "background sleep 1", "until": until});
        let other = json!({"kind": "change", "subject": "core.nix:laid.nix"});
        let laid = json!({"session": "s-laid", "leases": [heavy, other]});
        lay(&leases, "s-laid", &laid, true);
        let hand = json!({"session": "s-hand", "handOf": "s-own", "leases": [other]});
        lay(&leases, "s-hand", &hand, false);
        assert_eq!(held(&store), kept, "a laid file is no holding");
        let crossing = store.carried_leases();
        assert_eq!(crossing.get("s-own"), Some(&vec![change.clone()]));
        assert_eq!(
            crossing.len(),
            1,
            "and nothing of one crosses: {crossing:?}"
        );
        assert_eq!(said_with("s-laid.json"), 1, "it is said by its file, once");
        assert_eq!(said_with("s-hand.json"), 1, "as each is");

        fs::rename(leases.join("s-own.json"), leases.join("s-far.json")).expect("renamed");
        assert_eq!(held(&store), kept, "renamed, each reads as written");
        let over = json!({"session": "s-own", "leases": [heavy]});
        lay(&leases, "s-own", &over, true);
        fs::remove_file(leases.join("s-far.json")).expect("taken away");
        assert_eq!(held(&store), kept, "written over or gone, as written");
        assert_eq!(held(&store), kept, "at each reading");
        assert_eq!(
            said_with("s-own.json") + said_with("s-far.json"),
            0,
            "and nothing is said of a name the node keeps a copy of"
        );
        OPENED_AGO.set(TEN_MINUTES);
        let again = Folders::open(&dir.path().join("mesh"), &dir.path().join("claims"))
            .expect("the folders open again");
        OPENED_AGO.set(Duration::ZERO);
        assert_eq!(held(&again), kept, "and by a store opened after");

        (store.put_own_leases("s-own", &[])).expect("it holds nothing");
        store.put_leases("s-far", "osprey", &[]).expect("nor it");
        assert_eq!(held(&store), [json!(null); 0], "let go, each is gone");
        assert!(!copy("s-own") && !copy("s-far"), "with its copy");
        assert!(!public("s-own"), "and what stood under its name");
    }

    // What crosses a link is read once and kept while nothing moves
    // it. A holding read from its copy may be let go while its name
    // holds nothing, which changes no file a watch sees: it is moved
    // all the same, so a lease let go crosses no more.
    #[tokio::test]
    async fn a_holding_let_go_while_its_name_holds_nothing_crosses_no_more() {
        let (_dir, store, leases, _own) = worker_store();
        let change = json!({"kind": "change", "subject": "core.nix:flake.nix"});
        (store.put_own_presence("s-own", &json!({"session": "s-own"}))).expect("kept");
        (store.put_own_leases("s-own", std::slice::from_ref(&change))).expect("its leases kept");
        fs::remove_file(leases.join("s-own.json")).expect("taken away");
        let _watch = store.changes().expect("the store tells its changes");
        assert_eq!(
            store.carried_leases().get("s-own"),
            Some(&vec![change]),
            "its name gone, what the node wrote crosses"
        );
        (store.put_own_leases("s-own", &[])).expect("it holds nothing");
        let crossing = store.carried_leases();
        assert!(crossing.is_empty(), "let go, it crosses no more");
    }

    // A file another account laid under a session's name stands for
    // nothing, so it refuses the node nothing: what the node keeps for
    // the session, its own or one another machine carries here, is
    // written over it, and the session's word that it holds nothing
    // takes it away.
    #[test]
    fn a_laid_holding_never_refuses_what_the_node_writes_under_its_name() {
        let (_dir, store, leases, _own) = worker_opened(TEN_MINUTES);
        let change = json!({"kind": "change", "subject": "core.nix:flake.nix"});
        (store.put_own_presence("s-own", &json!({"session": "s-own"}))).expect("kept");
        let hands = json!({"session": "s-hand", "handOf": "s-own", "leases": [change]});
        lay(&leases, "s-own", &hands, true);
        (store.put_own_leases("s-own", std::slice::from_ref(&change)))
            .expect("written over a file laid as a hand's");
        let kept = json!({"session": "s-own", "leases": [change]});
        assert_eq!(
            store.holdings(),
            std::slice::from_ref(&kept),
            "the session's own stands"
        );

        (store.put_own_presence("s-new", &json!({"session": "s-new"}))).expect("kept");
        let anothers = json!({"session": "s-else", "leases": [change]});
        lay(&leases, "s-new", &anothers, true);
        (store.put_own_leases("s-new", &[])).expect("it holds nothing");
        assert!(
            !leases.join("s-new.json").exists(),
            "a laid file goes at its session's word of none"
        );
        assert_eq!(
            store.holdings(),
            std::slice::from_ref(&kept),
            "and nothing else does"
        );

        let carried = json!({"session": "s-far", "leases": [change], "machine": "kestrel"});
        lay(&leases, "s-far", &carried, true);
        (store.put_leases("s-far", "osprey", std::slice::from_ref(&change)))
            .expect("written over a file laid as another machine's");
        let far = json!({"session": "s-far", "leases": [change], "machine": "osprey"});
        assert_eq!(held(&store), [far, kept], "what its machine said stands");
    }

    // Another account's file that no copy is kept of may be a session's
    // own, written by a harness from before it said its leases to the
    // node: what it says isn't read, but reading its session as holding
    // none would have its lane told idle or let an orphan's end pass.
    // For ten minutes from a store's opening it is read as waiting on a
    // background command, until its session says its leases; past that
    // it holds none, so a file laid there keeps no session for good.
    #[test]
    fn anothers_holding_reads_as_at_work_for_ten_minutes_or_until_its_session_says() {
        let (dir, store, leases, _own) = worker_store();
        let change = json!({"kind": "change", "subject": "core.nix:flake.nix"});
        let before = json!({"session": "s-old", "leases": [change]});
        lay(&leases, "s-old", &before, true);
        assert!(at_work(&store.holdings(), "s-old"), "not known, so at work");
        assert!(at_work(&store.holdings(), "s-old"), "at each reading");
        assert!(
            store.carried_leases().is_empty(),
            "and nothing it says crosses"
        );
        assert_eq!(said_with("s-old.json"), 1, "said by its file, once");

        (store.put_own_presence("s-old", &json!({"session": "s-old"}))).expect("kept");
        store.put_own_leases("s-old", &[]).expect("its first word");
        assert_eq!(store.holdings(), [json!(null); 0], "then it holds none");

        lay(&leases, "s-old", &before, true);
        let (mesh, claims) = (dir.path().join("mesh"), dir.path().join("claims"));
        OPENED_AGO.set(Duration::from_secs(9 * 60));
        let nine = Folders::open(&mesh, &claims).expect("the folders open");
        OPENED_AGO.set(TEN_MINUTES);
        let ten = Folders::open(&mesh, &claims).expect("the folders open");
        OPENED_AGO.set(Duration::ZERO);
        assert!(at_work(&nine.holdings(), "s-old"), "nine minutes on, still");
        assert_eq!(ten.holdings(), [json!(null); 0], "ten on, it holds none");
    }

    // A copy says what the node's account last wrote while the folder
    // was shared. Once the folder is the account's own again it is
    // read as it stands, and a holding let go then takes no copy with
    // it: left, the copy would stand again for that holding were the
    // folder shared once more. So the copies go as the folder is
    // found the account's own.
    #[test]
    fn the_copies_of_holdings_go_once_the_leases_folder_is_the_accounts_own_again() {
        use std::os::unix::fs::PermissionsExt;
        let (dir, store, leases, own) = worker_store();
        let mode = |mode: u32| {
            fs::set_permissions(&leases, fs::Permissions::from_mode(mode)).expect("its mode");
        };
        fs::set_permissions(dir.path().join("mesh"), fs::Permissions::from_mode(0o755))
            .expect("the root is the account's own");
        let change = json!({"kind": "change", "subject": "core.nix:flake.nix"});
        (store.put_own_presence("s-own", &json!({"session": "s-own"}))).expect("kept");
        (store.put_own_leases("s-own", std::slice::from_ref(&change))).expect("its leases kept");
        assert!(own.join("s-own.json").exists(), "shared, a copy is kept");
        mode(0o755);
        let kept = json!({"session": "s-own", "leases": [change]});
        assert_eq!(store.holdings(), [kept], "its own again, read as it stands");
        assert!(!own.join("s-own.json").exists(), "and the copy is let go");
        (store.put_own_leases("s-own", &[])).expect("it holds nothing");
        mode(0o770);
        assert_eq!(store.holdings(), [json!(null); 0], "shared once more, none");
    }

    // A file of the node's account's own that no copy is kept of is one
    // an end from before the copies wrote, or one another account, which
    // may write it in place or give it another name, made of one. It is
    // a holding only where it says what one does: the session its name
    // is of, a list of leases, and at most the machine it was carried
    // from. Any other is none at once, since nothing the node's account
    // runs writes one, and is said once.
    #[test]
    fn the_accounts_own_holding_with_no_copy_is_read_only_where_it_says_what_one_does() {
        let (_dir, store, leases, _own) = worker_store();
        let change = json!({"kind": "change", "subject": "core.nix:flake.nix"});
        let own = json!({"session": "s-before", "leases": [change]});
        lay(&leases, "s-before", &own, false);
        let far = json!({"session": "s-far", "leases": [change], "machine": "osprey"});
        lay(&leases, "s-far", &far, false);
        // One given another session's name, one that is a hand's, one
        // with a word no holding says, one whose leases are no list and
        // one that says no leases, as a presence moved here doesn't.
        let heavy = json!({"kind": "heavy", "subject": "background sleep 1",
                           "until": "2999-01-01T00:00:00Z"});
        lay(&leases, "s-named", &own, false);
        let hand = json!({"session": "s-hand", "handOf": "s-before", "leases": [heavy]});
        lay(&leases, "s-hand", &hand, false);
        let more = json!({"session": "s-more", "leases": [heavy], "owner": {"pid": 1}});
        lay(&leases, "s-more", &more, false);
        let no_list = json!({"session": "s-map", "leases": {"0": heavy}});
        lay(&leases, "s-map", &no_list, false);
        lay(&leases, "s-none", &json!({"session": "s-none"}), false);
        assert_eq!(held(&store), [own, far], "only what says a holding is one");
        assert_eq!(held(&store).len(), 2, "at each reading");
        for name in ["s-named", "s-hand", "s-more", "s-map", "s-none"] {
            assert_eq!(
                said_with(&format!("{name}.json")),
                1,
                "{name} is said by its file, once"
            );
        }
        assert_eq!(
            said_with("s-before.json") + said_with("s-far.json"),
            0,
            "and nothing is said of one that is read"
        );
    }

    /// The number of the file that is `session`'s holding in the folder
    /// `leases`, and when it was last written. A holding written whole
    /// is staged beside the one that stands and renamed over it, so it
    /// is a file of another number whatever it says.
    fn holding_file(leases: &Path, session: &str) -> (u64, SystemTime) {
        use std::os::unix::fs::MetadataExt;
        let found = fs::symlink_metadata(leases.join(format!("{session}.json")))
            .expect("the holding's file");
        (found.ino(), found.modified().expect("its time"))
    }

    /// The count `store` moves whenever what is read of its leases
    /// folder may have moved, by which a store with a watch standing
    /// keeps what it last read of it ([`Folders::carried_leases`]).
    fn leases_moved(store: &Folders) -> u64 {
        store.leased.moved.generation()
    }

    /// What `osprey`'s session `s-far` holding `leases` is kept as.
    fn far_holding(leases: &[Value]) -> Value {
        json!({"session": "s-far", "leases": leases, "machine": "osprey"})
    }

    /// The holding the file `path` says, or none where it reads as none.
    fn said_at(path: &Path) -> Option<Value> {
        serde_json::from_slice(&fs::read(path).ok()?).ok()
    }

    /// A store ([`store`]) with its leases folder, made this account's
    /// alone to write in whatever this run's mask, as the mesh's root
    /// above it is, so the store doesn't close it and keeps no copy of
    /// what it writes there.
    fn own_leases() -> (tempfile::TempDir, Folders, PathBuf) {
        use std::os::unix::fs::PermissionsExt;
        let (dir, store) = store();
        let leases = dir.path().join("mesh/leases");
        fs::create_dir_all(&leases).expect("the leases folder");
        fs::set_permissions(&leases, fs::Permissions::from_mode(0o755)).expect("its own");
        let closed = store.folder("leases").expect("it opens").closed();
        assert!(!closed, "a copy is kept of what is written there: {closed}");
        (dir, store, leases)
    }

    // A hearing that says another list than the one that stands is
    // written whole: one lease more, and the same leases in another
    // order, which is another list as said, since nothing sorts one.
    // In a folder the store doesn't close each is a file of its own
    // and moves the count a kept reading goes by. In a closed one,
    // here one another account may write in, the file there and the
    // node's copy of it both say the list after.
    #[test]
    fn a_carried_holding_heard_with_another_list_is_written_whole() {
        let flake = json!({"kind": "change", "subject": "core.nix:flake.nix"});
        let lock = json!({"kind": "change", "subject": "core.nix:flake.lock"});
        let lists = [[flake.clone(), lock.clone()], [lock, flake.clone()]];

        let (_dir, store, leases) = own_leases();
        let hear = |list: &[Value]| (store.put_leases("s-far", "osprey", list)).expect("kept");
        hear(std::slice::from_ref(&flake));
        for list in &lists {
            let (file, moved) = (holding_file(&leases, "s-far"), leases_moved(&store));
            hear(list);
            assert_eq!(held(&store), [far_holding(list)], "the list as last said");
            assert_ne!(
                holding_file(&leases, "s-far").0,
                file.0,
                "{list:?} is written as a file of its own"
            );
            assert_ne!(leases_moved(&store), moved, "{list:?} moves the count");
        }

        let (_dir, store, leases, own) = worker_store();
        let hear = |list: &[Value]| (store.put_leases("s-far", "osprey", list)).expect("kept");
        hear(std::slice::from_ref(&flake));
        for list in &lists {
            hear(list);
            let said = Some(far_holding(list));
            assert_eq!(said_at(&leases.join("s-far.json")), said, "the file there");
            assert_eq!(
                said_at(&own.join("s-far.json")),
                said,
                "the node's copy of it"
            );
        }
    }

    // In a folder the store doesn't close, a holding that stands no
    // longer as a write leaves it is written whole by a hearing of
    // the very list it was written for: one gone since, as a sweep or
    // a hand leaves it, one cut short, one that says a byte more, and
    // one another account wrote there with the very words. An empty
    // list takes the file away. A folder under the holding's name is
    // left to the write, which fails on it.
    #[test]
    fn a_carried_holding_no_longer_as_a_write_leaves_it_is_written_by_the_same_list() {
        use std::os::unix::fs::PermissionsExt;
        let (_dir, store, leases) = own_leases();
        let file = leases.join("s-far.json");
        let flake = json!({"kind": "change", "subject": "core.nix:flake.nix"});
        let hear = |list: &[Value]| store.put_leases("s-far", "osprey", list);
        hear(std::slice::from_ref(&flake)).expect("kept");
        let whole = fs::read(&file).expect("the holding as written");
        let said: Value = serde_json::from_slice(&whole).expect("a holding");
        let stands = || fs::read(&file).ok();

        fs::remove_file(&file).expect("taken away");
        hear(std::slice::from_ref(&flake)).expect("heard");
        assert_eq!(stands(), Some(whole.clone()), "one gone is written again");

        fs::write(&file, &whole[..whole.len() - 1]).expect("cut short");
        hear(std::slice::from_ref(&flake)).expect("heard");
        assert_eq!(
            stands(),
            Some(whole.clone()),
            "one cut short is written whole"
        );

        fs::write(&file, [&whole[..], b"\n"].concat()).expect("a byte more");
        hear(std::slice::from_ref(&flake)).expect("heard");
        assert_eq!(
            stands(),
            Some(whole.clone()),
            "one that says a byte more is too"
        );

        lay(&leases, "s-far", &said, true);
        assert_eq!(stands(), Some(whole), "another account's, the very words");
        hear(std::slice::from_ref(&flake)).expect("heard");
        let mode = fs::metadata(&file).expect("the file").permissions().mode();
        assert_eq!(
            mode & 0o001,
            0,
            "another account's is written over: {mode:o}"
        );

        hear(&[]).expect("heard");
        assert_eq!(stands(), None, "an empty list takes the file away");
        assert!(held(&store).is_empty(), "and the holding with it");

        fs::create_dir(&file).expect("a folder under the holding's name");
        let heard = hear(std::slice::from_ref(&flake));
        assert!(
            heard.is_err(),
            "the write fails on a folder there: {heard:?}"
        );
    }

    // In a closed leases folder, here one another account may write
    // in, a holding is the file there, for an end that keeps no
    // copies, and the node's own copy of it. After a hearing of the very list both
    // say it, and the file there is the node's own and one no other
    // account may write in place, where either stood otherwise: the
    // file taken away, written over by another account with the very
    // words, left for its group or for any account to write in place,
    // or saying another list though it is this account's and its copy
    // says the one heard, and the copy gone or saying another list. A
    // folder under the copy's name is left to the write, which fails
    // on it.
    #[test]
    fn in_a_shared_folder_a_carried_holding_whose_file_or_copy_fell_is_written_by_the_same_list() {
        use std::os::unix::fs::PermissionsExt;
        let (_dir, store, leases, own) = worker_store();
        let flake = json!({"kind": "change", "subject": "core.nix:flake.nix"});
        let lock = json!({"kind": "change", "subject": "core.nix:flake.lock"});
        let hear = || store.put_leases("s-far", "osprey", std::slice::from_ref(&flake));
        hear().expect("kept");
        let (file, copy) = (leases.join("s-far.json"), own.join("s-far.json"));
        let whole = fs::read(&file).expect("the holding as written");
        let said: Value = serde_json::from_slice(&whole).expect("a holding");
        let other = far_holding(&[flake.clone(), lock]);
        // Heard once, both say the list and the file there is tight.
        let heard_whole = |fell: &str| {
            hear().expect("heard");
            assert_eq!(
                fs::read(&file).ok().as_ref(),
                Some(&whole),
                "{fell}: the file"
            );
            assert_eq!(
                fs::read(&copy).ok().as_ref(),
                Some(&whole),
                "{fell}: the copy"
            );
            let mode = fs::metadata(&file).expect("the file").permissions().mode();
            assert_eq!(
                mode & 0o023,
                0,
                "{fell}: the file is the node's and tight: {mode:o}"
            );
        };
        heard_whole("as first written");

        fs::remove_file(&file).expect("taken away");
        heard_whole("the file taken away");

        lay(&leases, "s-far", &said, true);
        assert_eq!(
            fs::read(&file).ok().as_ref(),
            Some(&whole),
            "the very words"
        );
        heard_whole("another account's file");

        for loose in [0o664, 0o646] {
            fs::set_permissions(&file, fs::Permissions::from_mode(loose)).expect("made loose");
            heard_whole(&format!("a file at {loose:o}"));
        }

        fs::write(&file, other.to_string()).expect("the file says another list");
        heard_whole("a file that says another list under a copy that says the one heard");

        fs::remove_file(&copy).expect("the copy taken away");
        heard_whole("the copy gone");

        fs::write(&copy, other.to_string()).expect("the copy says another list");
        heard_whole("a copy that says another list");

        fs::remove_file(&copy).expect("the copy taken away");
        fs::create_dir(&copy).expect("a folder under the copy's name");
        let heard = hear();
        assert!(
            heard.is_err(),
            "the write fails on a folder there: {heard:?}"
        );
    }

    // A link says the leases a session holds with each word it says of
    // the session's presence, and until 11 December 2026 each hearing
    // wrote the holding whole, a new file of the same words: each
    // moved the count by which a store with a watch standing keeps
    // what it last read of the folder, so the next to ask what crosses
    // read every holding in it again. A holding heard again as it
    // stands is written by nothing. In a folder the store doesn't
    // close its mode is the mask's to give and isn't judged, so one
    // its group or any account may write in place is left too.
    #[test]
    fn a_carried_holding_heard_again_as_it_stands_is_written_by_nothing() {
        use std::os::unix::fs::PermissionsExt;
        let (_dir, store, leases) = own_leases();
        let flake = json!({"kind": "change", "subject": "core.nix:flake.nix"});
        let lock = json!({"kind": "change", "subject": "core.nix:flake.lock"});
        let list = [flake, lock];
        (store.put_leases("s-far", "osprey", &list)).expect("kept");
        let (file, moved) = (holding_file(&leases, "s-far"), leases_moved(&store));
        for _ in 0..3 {
            (store.put_leases("s-far", "osprey", &list)).expect("heard again");
        }
        assert_eq!(
            holding_file(&leases, "s-far"),
            file,
            "the file that stood, as it was last written"
        );
        assert_eq!(leases_moved(&store), moved, "the count stays");
        assert_eq!(held(&store), [far_holding(&list)], "and it reads as it did");

        let path = leases.join("s-far.json");
        for loose in [0o664, 0o666] {
            fs::set_permissions(&path, fs::Permissions::from_mode(loose)).expect("made loose");
            (store.put_leases("s-far", "osprey", &list)).expect("heard again");
            let mode = fs::metadata(&path).expect("the file").permissions().mode() & 0o777;
            assert_eq!(mode, loose, "one at {loose:o} keeps its mode");
            assert_eq!(
                holding_file(&leases, "s-far"),
                file,
                "and its file: {loose:o}"
            );
            assert_eq!(
                leases_moved(&store),
                moved,
                "and the count stays: {loose:o}"
            );
        }
    }

    // In a closed leases folder, here one another account may write
    // in, a holding heard three times more as it stands has neither
    // the file there nor the node's own copy of it written. The mode
    // is judged there: a file made loose ends as one no other
    // account may write in place, as the case of a file or copy that
    // fell holds.
    #[test]
    fn in_a_shared_folder_a_carried_holding_heard_again_as_it_stands_is_written_by_nothing() {
        let (_dir, store, leases, own) = worker_store();
        let list = [json!({"kind": "change", "subject": "core.nix:flake.nix"})];
        (store.put_leases("s-far", "osprey", &list)).expect("kept");
        let files = || (holding_file(&leases, "s-far"), holding_file(&own, "s-far"));
        let (stood, moved) = (files(), leases_moved(&store));
        for _ in 0..3 {
            (store.put_leases("s-far", "osprey", &list)).expect("heard again");
        }
        assert_eq!(
            files(),
            stood,
            "the file and its copy, each as last written"
        );
        assert_eq!(leases_moved(&store), moved, "the count stays");
        assert_eq!(held(&store), [far_holding(&list)], "and it reads as it did");
    }

    // What the count is for, with a watch standing as on a node whose
    // links ask what crosses: the reading two clones took before the
    // hearings is the one each is handed after, so the folder was not
    // listed and read again for them. The first reading is of an
    // empty folder and the second shows the session's own holding,
    // so the folder was read again between them. The third is taken
    // once the far holding is laid and is another reading than the
    // second, though no holding that names a machine shows in what
    // is read: whichever of the store's own write and the watch's
    // word of that file sees it first moves the count, and the other
    // finds it seen. The assert tells neither from the other, nor
    // either from a reading kept past its ten seconds, which the
    // wait, giving up at five, ends short of unless the run stalls.
    #[tokio::test]
    async fn a_carried_holding_heard_again_as_it_stands_has_the_kept_reading_served_on() {
        let (_dir, store, leases) = own_leases();
        let clones = [store.clone(), store.clone()];
        let _watches = [
            clones[0].changes().expect("the store tells its changes"),
            clones[1].changes().expect("the store tells its changes"),
        ];
        let flake = json!({"kind": "change", "subject": "core.nix:flake.nix"});
        read_once_by_both(&clones, 0, "the folder is read with no holding in it").await;
        let own = json!({"session": "here", "leases": [flake.clone()]});
        write_over(&leases, "here", &own);
        let told =
            read_once_by_both(&clones, 1, "the watch tells of the session's own holding").await;
        let list = [flake];
        (store.put_leases("s-far", "osprey", &list)).expect("kept");
        let kept = read_once_by_both(&clones, 1, "one reading once the far holding is laid").await;
        assert!(
            !Arc::ptr_eq(&told, &kept),
            "a holding the store wrote has the folder read again"
        );
        for _ in 0..3 {
            (store.put_leases("s-far", "osprey", &list)).expect("heard again");
        }
        for clone in &clones {
            assert!(
                Arc::ptr_eq(&kept, &clone.carried_leases()),
                "the reading kept before the hearings is served on"
            );
        }
    }

    // With no watch standing, no change of leases here moves the
    // count of presence ([`Store::presence_moved`]). Each row says
    // too whether it moves the store's count of leases
    // (`leases_moved`), which a kept reading of leases goes by once a
    // watch stands. A carried holding first kept, heard with another
    // list and let go each move it; that list heard again doesn't,
    // nor do no leases where none is kept: the fixture of the
    // store's own folder has opened it, and the shared one is found
    // closed at its first opening here, which moves nothing. The
    // leases of a session of the node's own, once its presence is
    // kept, move it where they are kept, said again as they stand
    // (they are written anew), changed, let go by an empty list,
    // kept again and let go as written, and not where an empty list
    // finds none kept or what is let go is another list than the
    // one kept. Each in a folder the store doesn't close and in one
    // it closes.
    #[test]
    fn with_no_watch_no_change_of_leases_moves_the_count_of_presence() {
        type Put<'a> = &'a dyn Fn(&Folders) -> io::Result<()>;
        let flake = json!({"kind": "change", "subject": "core.nix:flake.nix"});
        let lock = json!({"kind": "change", "subject": "core.nix:flake.lock"});
        let both = vec![flake.clone(), lock];
        let heard = [
            (Vec::new(), false, "no leases, where none is kept"),
            (vec![flake.clone()], true, "a holding first kept"),
            (both.clone(), true, "another list"),
            (both.clone(), false, "the very list again"),
            (Vec::new(), true, "a holding let go"),
        ];
        let (_own, own, _) = own_leases();
        let (_dir, shared, _, _) = worker_store();
        for (store, folder) in [(&own, "its own"), (&shared, "shared")] {
            let presence = store.presence_moved();
            for (list, moves, what) in &heard {
                let leases = leases_moved(store);
                (store.put_leases("s-far", "osprey", list))
                    .unwrap_or_else(|error| panic!("{folder}, {what}: not heard: {error}"));
                assert_eq!(
                    (store.presence_moved(), leases_moved(store) != leases),
                    (presence, *moves),
                    "{folder}, {what}: the count of presence, and whether that of leases moved"
                );
            }
        }

        let (kept, written) = (vec![flake.clone()], vec![flake]);
        let said: [(Put, bool, &str); 8] = [
            (
                &|store| store.put_own_leases("s-own", &[]),
                false,
                "none, where none is kept",
            ),
            (&|store| store.put_own_leases("s-own", &kept), true, "kept"),
            (
                &|store| store.put_own_leases("s-own", &kept),
                true,
                "said again as they stand",
            ),
            (
                &|store| store.put_own_leases("s-own", &both),
                true,
                "changed",
            ),
            (
                &|store| store.put_own_leases("s-own", &[]),
                true,
                "let go by an empty list",
            ),
            (
                &|store| store.put_own_leases("s-own", &kept),
                true,
                "kept again",
            ),
            (
                &|store| store.let_go_own_leases("s-own", &both),
                false,
                "another list let go",
            ),
            (
                &|store| store.let_go_own_leases("s-own", &written),
                true,
                "let go as written",
            ),
        ];
        for (store, folder) in [(&own, "its own"), (&shared, "shared")] {
            (store.put_own_presence("s-own", &json!({"session": "s-own"})))
                .unwrap_or_else(|error| panic!("{folder}: its presence not kept: {error}"));
            let presence = store.presence_moved();
            for (put, moves, what) in &said {
                let leases = leases_moved(store);
                put(store)
                    .unwrap_or_else(|error| panic!("{folder}, its own leases {what}: {error}"));
                assert_eq!(
                    (store.presence_moved(), leases_moved(store) != leases),
                    (presence, *moves),
                    "{folder}, its own leases {what}: the count of presence, and whether that of leases moved"
                );
            }
        }
    }

    // With the store's watch standing, as a link holds it: a carried
    // holding first kept is told by the word a change of presence is
    // told by, and once it is told the count of presence is where it
    // was, since the watch moves its counts before it tells. In a
    // folder the store doesn't close and in one it closes. On Linux,
    // where the watch says nothing of what stood before it began; a
    // watch that fails or overflows moves the count, and this case
    // then says what it was told.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_watched_store_tells_a_carried_holding_kept_and_leaves_the_count_of_presence() {
        let flake = json!({"kind": "change", "subject": "core.nix:flake.nix"});
        let (_own, own, _) = own_leases();
        let (_dir, shared, _, _) = worker_store();
        for (store, folder) in [(&own, "its own"), (&shared, "shared")] {
            let mut changes = store.changes().expect("the store tells its changes");
            let presence = store.presence_moved();
            (store.put_leases("s-far", "osprey", std::slice::from_ref(&flake)))
                .unwrap_or_else(|error| panic!("{folder}: not heard: {error}"));
            let mut told = Vec::new();
            let heard = async {
                while let Some(change) = changes.changes.recv().await {
                    told.push(change);
                    if told.last() == Some(&Change::Presence) {
                        break;
                    }
                }
            };
            let waited = tokio::time::timeout(PATIENCE, heard).await;
            assert_eq!(
                (waited.is_ok(), told.as_slice()),
                (true, [Change::Presence].as_slice()),
                "{folder}: whether the holding kept was told within {PATIENCE:?}, and all told"
            );
            assert_eq!(
                store.presence_moved(),
                presence,
                "{folder}: the count of presence once it is told"
            );
        }
    }

    // The store's fake, as far as these rows go: by the words its
    // changes carry ([`Store::changes`]), a hearing of leases tells
    // none where the holding it would keep is the one kept, nor where
    // it says no leases and none is kept. It tells one, the word a
    // change of presence is told by, for a holding first kept, for
    // another list, for a holding let go, and for a holding of this
    // machine's own heard with the very list from the machine its
    // session is now carried from, which then names that machine.
    // And through each of those hearings it leaves the count of
    // presence ([`Store::presence_moved`]) where it was. The folders
    // store is held to the count for a carried holding with no watch
    // standing, where it tells no one, and to the word and the count
    // together for one first kept alone (the two cases above). For
    // its own holding heard from the machine that carries it, no case
    // here holds the folders store to either.
    #[test]
    fn the_fake_tells_no_one_of_a_carried_holding_heard_again_as_it_stands() {
        let store = crate::store::memory::Memory::default();
        let mut changes = store.changes().expect("the fake tells its changes");
        let flake = json!({"kind": "change", "subject": "core.nix:flake.nix"});
        let lock = json!({"kind": "change", "subject": "core.nix:flake.lock"});
        // What the fake tells for one hearing, and nothing told before it.
        let mut hear = |session: &str, list: &[Value]| {
            while changes.changes.try_recv().is_ok() {}
            (store.put_leases(session, "osprey", list)).expect("heard");
            std::iter::from_fn(|| changes.changes.try_recv().ok()).collect::<Vec<_>>()
        };
        let none: [Change; 0] = [];
        let was = store.presence_moved();
        let first = hear("s-far", std::slice::from_ref(&flake));
        assert_eq!(first, [Change::Presence], "a holding first kept is told");
        for _ in 0..3 {
            let again = hear("s-far", std::slice::from_ref(&flake));
            assert_eq!(again, none, "the list that stands tells no one");
        }
        assert_eq!(
            hear("s-none", &[]),
            none,
            "no leases, and none kept, tells no one"
        );
        let other = hear("s-far", &[flake.clone(), lock]);
        assert_eq!(other, [Change::Presence], "another list is told");
        let gone = hear("s-far", &[]);
        assert_eq!(gone, [Change::Presence], "a holding let go is told");
        assert_eq!(
            store.presence_moved(),
            was,
            "and none of those hearings moved the count of presence"
        );

        store.hold_here(
            "s-own",
            json!({"session": "s-own", "leases": [flake.clone()]}),
        );
        (store.put_presence("s-own", "osprey", &json!({"session": "s-own"})))
            .expect("carried from osprey");
        let before = store.presence_moved();
        let own = hear("s-own", std::slice::from_ref(&flake));
        assert_eq!(
            own,
            [Change::Presence],
            "its own holding, heard from the machine that carries it, is told"
        );
        assert_eq!(
            store.presence_moved(),
            before,
            "and that hearing moved the count of presence no more"
        );
        let kept = store.holdings();
        let names: Vec<_> = kept.iter().map(|holding| &holding["machine"]).collect();
        assert_eq!(
            names,
            [&json!("osprey")],
            "and it names that machine: {kept:?}"
        );
    }

    // And for the leases of a session the fake's own node holds: it
    // tells the same word for a holding kept, for the list said again
    // as it stands, for another list, for one let go by an empty list
    // and for one let go as written, and tells no one where an empty
    // list finds none kept or what is let go is another list than the
    // one kept, which stays. Through each it leaves the count of
    // presence where it was, as the folders store does with no watch
    // standing (the case above with none holds it to each of these
    // rows); what the folders store tells for them no case here
    // holds. A holding laid by the fake's own maker of one
    // ([`Memory::hold_here`]), which no other store has, is told by
    // that word and leaves the count as well.
    #[test]
    fn the_fake_tells_of_its_own_leases_and_leaves_its_count_of_presence() {
        let store = crate::store::memory::Memory::default();
        (store.put_own_presence("s-own", &json!({"session": "s-own"}))).expect("its presence kept");
        let mut changes = store.changes().expect("the fake tells its changes");
        let flake = json!({"kind": "change", "subject": "core.nix:flake.nix"});
        let lock = json!({"kind": "change", "subject": "core.nix:flake.lock"});
        let was = store.presence_moved();
        let mut said = |what: &str, tells: &[Change], put: &dyn Fn() -> io::Result<()>| {
            while changes.changes.try_recv().is_ok() {}
            put().unwrap_or_else(|error| panic!("{what}: {error}"));
            let told: Vec<_> = std::iter::from_fn(|| changes.changes.try_recv().ok()).collect();
            assert_eq!(told, tells, "{what}: what the fake tells");
            assert_eq!(store.presence_moved(), was, "{what}: the count of presence");
        };
        let both = [flake.clone(), lock];
        said("none, where none is kept", &[], &|| {
            store.put_own_leases("s-own", &[])
        });
        let mut told = |what: &str, put: &dyn Fn() -> io::Result<()>| {
            said(what, &[Change::Presence], put);
        };
        told("kept", &|| {
            store.put_own_leases("s-own", std::slice::from_ref(&flake))
        });
        told("said again as they stand", &|| {
            store.put_own_leases("s-own", std::slice::from_ref(&flake))
        });
        told("changed", &|| store.put_own_leases("s-own", &both));
        told("let go by an empty list", &|| {
            store.put_own_leases("s-own", &[])
        });
        told("kept again", &|| {
            store.put_own_leases("s-own", std::slice::from_ref(&flake))
        });
        said("another list let go", &[], &|| {
            store.let_go_own_leases("s-own", &both)
        });
        assert_eq!(store.holdings().len(), 1, "which leaves the holding kept");
        said("let go as written", &[Change::Presence], &|| {
            store.let_go_own_leases("s-own", std::slice::from_ref(&flake))
        });
        assert!(store.holdings().is_empty(), "and no holding is left");
        said(
            "laid by the fake's maker of one",
            &[Change::Presence],
            &|| {
                store.hold_here(
                    "s-laid",
                    json!({"session": "s-laid", "leases": [flake.clone()]}),
                );
                Ok(())
            },
        );
    }

    // In a closed leases folder, here one another account may write
    // in, three more states a hearing of the very list writes over: a
    // link at the holding's name to the node's own copy of it, which
    // says the list, is the node's own and is made tight here
    // whatever this run's mask; a holding that has a second name; and
    // a copy a byte short or a byte long. After each the file there
    // is a plain file of one name, and it and the copy say the list.
    #[test]
    fn in_a_shared_folder_a_link_a_second_name_or_a_copy_a_byte_off_is_written_over() {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let (_dir, store, leases, own) = worker_store();
        let flake = json!({"kind": "change", "subject": "core.nix:flake.nix"});
        let hear = || store.put_leases("s-far", "osprey", std::slice::from_ref(&flake));
        hear().expect("kept");
        let (file, copy) = (leases.join("s-far.json"), own.join("s-far.json"));
        let whole = fs::read(&file).expect("the holding as written");
        let heard_plain = |fell: &str| {
            hear().unwrap_or_else(|error| panic!("{fell}: not heard: {error}"));
            let found = fs::symlink_metadata(&file)
                .unwrap_or_else(|error| panic!("{fell}: no file there: {error}"));
            let (plain, names) = (found.is_file(), found.nlink());
            assert!(
                plain && names == 1,
                "{fell}: plain {plain}, of {names} names"
            );
            assert_eq!(
                fs::read(&file).ok().as_ref(),
                Some(&whole),
                "{fell}: the file"
            );
            assert_eq!(
                fs::read(&copy).ok().as_ref(),
                Some(&whole),
                "{fell}: the copy"
            );
        };

        fs::set_permissions(&copy, fs::Permissions::from_mode(0o600)).expect("the copy made tight");
        fs::remove_file(&file).expect("taken away");
        std::os::unix::fs::symlink(&copy, &file).expect("a link to the copy");
        heard_plain("a link to the node's copy");

        let twin = leases.join(".twin");
        fs::hard_link(&file, &twin).expect("a second name");
        heard_plain("a second name");
        fs::remove_file(&twin).expect("the second name taken away");

        fs::write(&copy, &whole[..whole.len() - 1]).expect("the copy cut short");
        heard_plain("a copy a byte short");

        fs::write(&copy, [&whole[..], b"\n"].concat()).expect("the copy a byte long");
        heard_plain("a copy a byte long");
    }

    // A store opened again on the folders an earlier one wrote in, as
    // a node started again is: it reads the holding that stands, and
    // a hearing of the very list leaves the file as the earlier store
    // wrote it and the new store's count where it was.
    #[test]
    fn a_store_opened_again_leaves_a_carried_holding_as_an_earlier_one_wrote_it() {
        let (dir, store, leases) = own_leases();
        let list = [json!({"kind": "change", "subject": "core.nix:flake.nix"})];
        (store.put_leases("s-far", "osprey", &list)).expect("kept");
        let file = holding_file(&leases, "s-far");
        drop(store);
        let (mesh, claims) = (dir.path().join("mesh"), dir.path().join("claims"));
        let again = Folders::open(&mesh, &claims).expect("the folders open again");
        assert_eq!(held(&again), [far_holding(&list)], "read by the new store");
        let moved = leases_moved(&again);
        (again.put_leases("s-far", "osprey", &list)).expect("heard again");
        assert_eq!(
            holding_file(&leases, "s-far"),
            file,
            "the file as the earlier store wrote it"
        );
        assert_eq!(leases_moved(&again), moved, "and the count stays");
    }

    // The same in a closed leases folder, here one another account
    // may write in: the store opened again leaves the file there and
    // the copy the earlier store kept of it, each as that one wrote
    // it.
    #[test]
    fn in_a_shared_folder_a_store_opened_again_leaves_a_carried_holding_and_its_copy() {
        let (dir, store, leases, own) = worker_store();
        let list = [json!({"kind": "change", "subject": "core.nix:flake.nix"})];
        (store.put_leases("s-far", "osprey", &list)).expect("kept");
        let files = || (holding_file(&leases, "s-far"), holding_file(&own, "s-far"));
        let stood = files();
        drop(store);
        let (mesh, claims) = (dir.path().join("mesh"), dir.path().join("claims"));
        let again = Folders::open(&mesh, &claims).expect("the folders open again");
        assert_eq!(held(&again), [far_holding(&list)], "read by the new store");
        let moved = leases_moved(&again);
        (again.put_leases("s-far", "osprey", &list)).expect("heard again");
        assert_eq!(
            files(),
            stood,
            "the file and its copy, each as the earlier store wrote it"
        );
        assert_eq!(leases_moved(&again), moved, "and the count stays");
    }
}
