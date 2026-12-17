//! What the node's log is told of the records of work trees it
//! doesn't read or doesn't believe, each reason once an hour while
//! it holds: the records are read anew at every run another
//! machine's agent asks, so a fault that stands would else be said
//! at each, and one said once in the node's life would be said never
//! again where it was mended and came back, or where the sessions'
//! account brought it about once on purpose.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use rustix::fs::Mode;

use super::theirs::{HELD_MOST, HOLDERS_MOST, MOST, NAMES_MOST, RECORDS_MOST};

/// The most records whose own fault the log is told by name in
/// [`AGAIN_AFTER`]. Past it, that there are more is said once in as
/// long, and the names told next begin past the last one told and
/// go on from the first, so each of a set that stands is named in
/// its turn.
const NAMED_MOST: usize = 8;

/// How long after the log was told a reason, or a record's name, it
/// is told it again where a judging still finds it so.
const AGAIN_AFTER: Duration = Duration::from_secs(60 * 60);

/// A reason, by what it is said of and its own word.
type Reason = (&'static str, &'static str);

/// What the log was told within [`AGAIN_AFTER`], and when.
struct Once {
    /// The reasons said.
    reasons: BTreeMap<Reason, Instant>,
    /// The records whose own fault was said, each by its name with
    /// when: [`NAMED_MOST`] at most.
    records: BTreeMap<String, Instant>,
    /// The last name said: the names said next begin past it.
    past: Option<String>,
}

impl Once {
    const fn new() -> Self {
        Self {
            reasons: BTreeMap::new(),
            records: BTreeMap::new(),
            past: None,
        }
    }

    /// Which of `faulted`, the records one listing found at fault in
    /// the order of their names, the log is told by name at `now`,
    /// and whether it is told there are more. A name said is
    /// forgotten [`AGAIN_AFTER`] after it was, and the names said
    /// next begin past the last one said and go on from the first.
    fn names<'n>(
        &mut self,
        faulted: impl Iterator<Item = &'n String>,
        now: Instant,
    ) -> (Vec<&'n String>, bool) {
        let kept = |said: &Instant| now.duration_since(*said) < AGAIN_AFTER;
        self.records.retain(|_, said| kept(said));
        let unsaid: Vec<&String> = faulted
            .filter(|name| !self.records.contains_key(*name))
            .collect();
        let past = self.past.as_ref();
        let later = |name: &&String| past.is_none_or(|past| *name > past);
        let from = unsaid.iter().position(later).unwrap_or(0);
        let free = NAMED_MOST - self.records.len();
        let named: Vec<&String> = (unsaid[from..].iter())
            .chain(&unsaid[..from])
            .take(free)
            .copied()
            .collect();
        if let Some(last) = named.last() {
            self.past = Some((*last).clone());
            let said = named.iter().map(|name| ((*name).clone(), now));
            self.records.extend(said);
        }
        let more = unsaid.len() > named.len() && self.due(("records", "more"), now);
        (named, more)
    }

    /// Whether the log is told `reason` at `now`, having been told
    /// it never, or [`AGAIN_AFTER`] or longer ago.
    fn due(&mut self, reason: Reason, now: Instant) -> bool {
        let said = self.reasons.get(&reason);
        let due = said.is_none_or(|at| now.duration_since(*at) >= AGAIN_AFTER);
        if due {
            self.reasons.insert(reason, now);
        }
        due
    }
}

/// The time a reason is said at.
#[cfg(not(test))]
fn now() -> Instant {
    Instant::now()
}

#[cfg(test)]
thread_local! {
    /// How far ahead of the clock a test's thread reads the time.
    static AHEAD: std::cell::Cell<Duration> = const { std::cell::Cell::new(Duration::ZERO) };
}

/// As a process's, ahead by what this thread's test set.
#[cfg(test)]
fn now() -> Instant {
    Instant::now() + AHEAD.get()
}

/// Has this thread read the time `by` later from now on.
#[cfg(test)]
pub(super) fn later(by: Duration) {
    AHEAD.set(AHEAD.get() + by);
}

/// What the log was told, as a process keeps it for its life.
#[cfg(not(test))]
static ONCE: std::sync::Mutex<Once> = std::sync::Mutex::new(Once::new());

#[cfg(test)]
thread_local! {
    /// As a process's, kept by a test's thread for itself, as it
    /// keeps its lines, so no test spends what another counts on.
    static ONCE: RefCell<Once> = const { RefCell::new(Once::new()) };
}

/// What `asked` answers of what the log was told so far, which it may
/// add to.
#[cfg(not(test))]
fn once<T>(asked: impl FnOnce(&mut Once) -> T) -> T {
    asked(
        &mut ONCE
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
    )
}

/// As a process's, of this thread's own.
#[cfg(test)]
fn once<T>(asked: impl FnOnce(&mut Once) -> T) -> T {
    ONCE.with_borrow_mut(asked)
}

/// Whether the log is told `reason` of `subject` now, having been
/// told it never, or [`AGAIN_AFTER`] or longer ago.
fn first(subject: &'static str, reason: &'static str) -> bool {
    let now = now();
    once(|said| said.due((subject, reason), now))
}

/// Whether a folder didn't open for what stands at its name being
/// no folder, as a link there is to an opening that follows none.
fn no_folder(error: &io::Error) -> bool {
    let raw = error.raw_os_error();
    let of = |fault: rustix::io::Errno| raw == Some(fault.raw_os_error());
    of(rustix::io::Errno::NOTDIR) || of(rustix::io::Errno::LOOP)
}

/// `mode`, a folder's, as a line of the log says it.
fn octal(mode: Mode) -> String {
    format!("{:04o}", mode.bits())
}

/// Why nothing in a folder of records names anything: the broker's
/// or pi's.
pub(super) enum Unread {
    /// It didn't open.
    Shut(io::Error),
    /// An account other than the one that owns the broker's records'
    /// folder owns it.
    Anothers,
    /// It opened and couldn't be listed.
    Unlisted(io::Error),
    /// Its group or anyone may write it, by the mode it has.
    Written(Mode),
    /// It lists more than [`NAMES_MOST`] names.
    Names,
    /// It holds more than [`RECORDS_MOST`] records.
    Records,
    /// Its records hold more than [`HELD_MOST`] together.
    Bytes,
}

impl Unread {
    /// The word it is kept by as said: what is no folder apart from
    /// one that didn't open otherwise, each being said in its own
    /// words.
    fn word(&self) -> &'static str {
        match self {
            Self::Shut(error) if no_folder(error) => "no folder",
            Self::Shut(_) => "shut",
            Self::Anothers => "anothers",
            Self::Unlisted(_) => "unlisted",
            Self::Written(_) => "written",
            Self::Names => "names",
            Self::Records => "records",
            Self::Bytes => "bytes",
        }
    }

    /// The reason, as a line of the log says it.
    fn reason(&self) -> String {
        match self {
            Self::Shut(error) if no_folder(error) => {
                format!("it can't be opened with no link followed at its name: {error}")
            }
            Self::Shut(error) => format!("it can't be opened: {error}"),
            Self::Anothers => "an account other than the one that owns the folder of the \
                               work trees' records owns it, so what lies there is not that \
                               account's word"
                .to_owned(),
            Self::Unlisted(error) => format!("it can't be listed: {error}"),
            Self::Written(mode) => format!(
                "its group or anyone may write it, as its mode {} says, so what lies there \
                 is no one account's word",
                octal(*mode)
            ),
            Self::Names => format!("it lists more than {NAMES_MOST} names"),
            Self::Records => format!("it holds more than {RECORDS_MOST} records"),
            Self::Bytes => {
                let most = HELD_MOST >> 20;
                format!("its records hold more than {most} MiB together")
            }
        }
    }
}

/// Why one record names nothing.
pub(super) enum Fault {
    /// It couldn't be opened or read.
    Unread(io::Error),
    /// It holds more than [`MOST`].
    Long,
    /// It is no plain file: a folder, a pipe or the like.
    Unplain,
    /// What it holds is no record.
    Shapeless,
    /// It names more than [`HOLDERS_MOST`] sessions.
    Crowded,
}

impl Fault {
    /// Whether the record went since it was listed, which is no
    /// fault: it records no tree.
    pub(super) fn gone(&self) -> bool {
        matches!(self, Self::Unread(error) if error.kind() == io::ErrorKind::NotFound)
    }

    /// The fault, as a line of the log says it.
    fn clause(&self) -> String {
        match self {
            Self::Unread(error) => error.to_string(),
            Self::Long => format!("holds more than {} MiB", MOST >> 20),
            Self::Unplain => "is no plain file".to_owned(),
            Self::Shapeless => "holds no record the node can read".to_owned(),
            Self::Crowded => format!("names more than {HOLDERS_MOST} sessions"),
        }
    }

    /// What follows of the fault while it stands, as the line says
    /// it: a record naming too many still names its tree, which then
    /// refuses.
    const fn follows(&self) -> &'static str {
        match self {
            Self::Crowded => {
                "Until it names fewer, a run another machine's agent asks in its tree is \
                 refused"
            }
            _ => "Until it is read it names no tree and no session holding one",
        }
    }
}

/// The machine and the folders a line names.
pub(super) struct Of<'a> {
    /// The machine whose node judges.
    pub(super) machine: &'a str,
    /// The folder the records lie in, as the node was told it.
    pub(super) records: &'a Path,
    /// The root the trees are cut under, as the node was told it.
    pub(super) root: &'a Path,
    /// The folder pi's records of its sessions lie in, likewise.
    pub(super) sessions: &'a Path,
    /// The records one listing found at fault, each by its name.
    pub(super) faulted: RefCell<BTreeMap<String, Fault>>,
}

impl Of<'_> {
    /// Tells the log, once a reason, that no record in the records'
    /// folder names anything, `why`, and what a run meets meanwhile.
    pub(super) fn unread(&self, why: &Unread) {
        if !first("records", why.word()) {
            return;
        }
        let (machine, records, root) = (self.machine, self.records.display(), self.root.display());
        said!(
            "{machine}'s node reads no record of a work tree under {records}: {}. While that \
             holds, a run another machine's agent asks in a tree the node can find under \
             {root} is refused, and any other is judged as in no work tree. That is for \
             whoever keeps {machine} to mend",
            why.reason()
        );
    }

    /// Tells the log, once a reason, that the root binds no tree,
    /// `why`: its group or anyone may write it, or it didn't open.
    pub(super) fn unrooted(&self, why: &Unread) {
        if !first("root", why.word()) {
            return;
        }
        let (machine, root) = (self.machine, self.root.display());
        let reason = match why {
            Unread::Written(mode) => format!(
                "its group or anyone may write it, as its mode {} says",
                octal(*mode)
            ),
            other => other.reason(),
        };
        said!(
            "{machine}'s node finds no work tree by {root}: {reason}. While that holds, a \
             run another machine's agent asks is found in a work tree only where a record \
             names it. That is for whoever keeps {machine} to mend"
        );
    }

    /// Tells the log, once a reason, that no record of pi's names a
    /// session's quest, `why`, and what a run meets meanwhile.
    pub(super) fn unquested(&self, why: &Unread) {
        if !first("sessions", why.word()) {
            return;
        }
        let (machine, sessions) = (self.machine, self.sessions.display());
        said!(
            "{machine}'s node reads no session's hypha under {sessions}: {}. While that \
             holds, each session holding a work tree reads as working no hypha, and a run \
             another machine's agent asks in such a tree is refused. That is for whoever \
             keeps {machine} to mend",
            why.reason()
        );
    }

    /// Keeps the record `name`'s own `fault`, for the log to be told
    /// once the listing is over ([`Self::listed`]).
    pub(super) fn record(&self, name: &str, fault: Fault) {
        self.faulted.borrow_mut().insert(name.to_owned(), fault);
    }

    /// A listing of the records is over: tells the log of each
    /// record it found at fault, beginning past the last name it
    /// told and going on from the first, once a name in
    /// [`AGAIN_AFTER`], [`NAMED_MOST`] names at most in as long, and
    /// then once in as long that there are more.
    pub(super) fn listed(&self) {
        let faulted = self.faulted.take();
        let now = now();
        let (named, more) = once(|said| said.names(faulted.keys(), now));
        let (machine, records) = (self.machine, self.records.display());
        for name in named {
            let fault = &faulted[name];
            said!(
                "{machine}'s node can't read the record {name:?} of a work tree under \
                 {records}: {}. {}. That is for whoever keeps {machine} to mend",
                fault.clause(),
                fault.follows()
            );
        }
        if more {
            said!(
                "{machine}'s node can't read more of the records of work trees under \
                 {records} than the eight it has named, and names no more of them within \
                 the hour. Until each is read it names no tree and no session holding one. \
                 That is for whoever keeps {machine} to mend"
            );
        }
    }

    /// Tells the log, of each bound a listing passed half of and
    /// once in [`AGAIN_AFTER`] for each: it listed `names`, of which
    /// `records` are records, holding `held` bytes together, which
    /// are said in whole MiB.
    pub(super) fn half(&self, names: usize, records: usize, held: u64) {
        let mebibytes = |bytes: u64| usize::try_from(bytes.div_ceil(1 << 20)).unwrap_or(usize::MAX);
        let counted = [
            (records, RECORDS_MOST, "records"),
            (names, NAMES_MOST, "names"),
            (mebibytes(held), mebibytes(HELD_MOST), "MiB"),
        ];
        let (machine, folder, root) = (self.machine, self.records.display(), self.root.display());
        for (count, most, kind) in counted {
            if count <= most / 2 || !first("half", kind) {
                continue;
            }
            said!(
                "{folder}, where {machine}'s node reads the records of work trees, holds \
                 more than half of what the node reads there ({count} of {most} {kind}). \
                 Past {most} it reads none, and a run another machine's agent asks in a \
                 work tree under {root} is refused. That is for whoever keeps {machine} \
                 to mend"
            );
        }
    }
}
