//! The store: where a node keeps the mesh's messages, presence and leases
//! on its machine.
//!
//! Today that is the harness mesh's own folders ([`folders`]), so sessions
//! go on reading and writing them unchanged while the node carries them to
//! other machines. The node's own log takes their place later behind the
//! same trait. Shared files, kept by content, get a store of their own when
//! they come; PROTOCOL.md says how.
//!
//! Messages are written once by id, so a store holds the union of what
//! every machine sent. A presence has one writer, the machine its session
//! runs on; a store holds its own machine's and copies of others', and a
//! copy is written and let go only by the one link that holds a claim on
//! its machine. What another machine says it is has that one writer too.
//!
//! Long because [`Store`] is the store's whole interface, each mark a
//! link keeps said once where it is declared, beside the rules that read
//! more than one of them.

mod ends;
mod far;
pub(crate) mod folder;
pub mod folders;
mod held_back;
mod left;
#[cfg(test)]
pub mod memory;
mod reading;
mod tidy;
mod waited;

pub use far::{FarEnds, NOTED_WITHIN};
pub use left::{Ended, Leavings};
pub use tidy::{Tidied, hourly as tidy_hourly};
pub use waited::Waited;

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::Value;
use tokio::sync::mpsc;
use tokio::time::Instant;

use crate::facts::{ArrivalFence, Attended, Machine, Readiness, Stopped};
use crate::link::tally::Tally;

/// Why [`Store::put_own_presence`] refused a presence whose session is
/// another's: carried inside the error, so the node tells that verdict
/// from any other refusal of the same kind, as a folder or a file its
/// account may not write gives.
#[derive(Debug)]
struct Anothers(String);

impl std::fmt::Display for Anothers {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for Anothers {}

/// The refusal of a presence the node would keep as its own, for `why`,
/// which says whose its session is instead.
#[must_use]
pub fn refused_as_anothers(why: String) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, Anothers(why))
}

/// The key a link writes into a message it files
/// ([`Store::file_message`]), true: this machine's own word that the
/// line lies in its day's folder, told to nobody. It is no part of
/// what a line says, so a closed folder weighs no words by it and
/// takes it from no file another account laid.
pub(crate) const FILED: &str = "filed";

/// Why a parked presence stood against the node's own presence of its
/// session ([`Store::put_own_presence`]), as that refusal says after
/// whose the session is: the process it names may be long gone, so
/// each clause that kept the park is said in words of its own.
pub(crate) const PARK_NAMES_NO_WAKE: &str = "its park names no hold that wakes it";
pub(crate) const PARK_NAMES_A_WAKE_SAID_BELOW_NONE: &str =
    "its park names a hold that wakes it, and this presence is said below none";
pub(crate) const PARK_NAMES_ANOTHER_WAKE: &str =
    "its park names another hold than the one this presence is said below";
pub(crate) const PARK_NAMES_NO_PROCESS: &str =
    "its park names no process that wrote it, of which nothing can be asked";
pub(crate) const PARKS_WRITER_NOT_ENDED: &str =
    "the process that wrote its park hasn't ended, or another has its number where no start reads";
pub(crate) const PARK_OVER_A_HELD_PRESENCE: &str =
    "its park was laid over a presence this node held of it";

/// Whether `error` is the refusal of a presence whose session is
/// another's ([`refused_as_anothers`]), and no other refusal.
#[must_use]
pub fn anothers(error: &io::Error) -> bool {
    error
        .get_ref()
        .is_some_and(<dyn std::error::Error + Send + Sync>::is::<Anothers>)
}

/// A session's presence, as the store holds it.
#[derive(Debug, Clone, PartialEq)]
pub struct Presence {
    /// The session's id.
    pub session: String,
    /// The presence as its machine wrote it, shared with every other
    /// reading of it until its file changes, since each pass over the
    /// sessions reads them all and copying each was most of its cost.
    pub body: Arc<Value>,
    /// The machine it runs on, when that is another; `None` is this one.
    pub elsewhere: Option<String>,
    /// Whether it still lives: judged from its process on this machine,
    /// and taken as so for a session elsewhere while a link carries it.
    pub lives: bool,
    /// Since when, in milliseconds since the epoch, no link has reached
    /// the machine it runs on, so whether it lives is unknown; `None` while
    /// a link carries it, and always for this machine's own.
    pub unreachable_since: Option<i64>,
}

/// What becomes of the presence one machine says of a session where
/// another machine's is held of it and one of the two is a stub
/// ([`crate::link::stubs`]): a node's word of a session living through
/// another of its links, naming that machine as `relayedFrom`. Two
/// machines that link each other and one node each hear of the other's
/// sessions twice, from the machine itself and from that node, and the
/// machine's own word is the nearer, whichever came first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stubbed {
    /// It is kept in the held one's place: the own word of the machine
    /// the held stub names.
    Replaces,
    /// It waits behind the held one, with nothing wrong: a stub of a
    /// session the machine it names speaks for itself.
    Waits,
    /// Neither is a stub of the other machine's session, so the two are
    /// judged as any two machines' words of one session are.
    Apart,
}

impl Stubbed {
    /// How `said`, what `machine` says of a session, stands against
    /// `held`, the presence held of it under `whose`. One held under
    /// `machine` itself, or under this machine, is no other machine's,
    /// so the two are apart, as are two stubs.
    pub(crate) fn of(whose: Option<&str>, held: &Value, machine: &str, said: &Value) -> Self {
        let Some(whose) = whose.filter(|whose| *whose != machine) else {
            return Self::Apart;
        };
        match (relayed_from(held), relayed_from(said)) {
            (Some(names), None) if names == machine => Self::Replaces,
            (None, Some(names)) if names == whose => Self::Waits,
            _ => Self::Apart,
        }
    }
}

/// The machine `presence` names its session as living on, where it is a
/// stub.
fn relayed_from(presence: &Value) -> Option<&str> {
    presence
        .get(crate::link::stubs::RELAYED_FROM)
        .and_then(Value::as_str)
}

/// Why a stub isn't kept while the machine it names speaks for its
/// session itself ([`Stubbed::Waits`]).
#[derive(Debug)]
struct Behind(String);

impl std::fmt::Display for Behind {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for Behind {}

/// The refusal of the stub `machine` told of `session` that waits behind
/// the word of `whose`, the machine it names. It is refused as any
/// presence that isn't its teller's to say, so a link holds it to put
/// again, and is told apart by [`waits_behind`].
pub(crate) fn behind(session: &str, machine: &str, whose: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::PermissionDenied,
        Behind(format!(
            "{session:?} is {whose}'s to speak for, so {machine}'s stub of it waits"
        )),
    )
}

/// Whether `refused`, a refusal of [`Store::put_presence`], is of a stub
/// that waits behind its machine's own word: nothing is wrong, so
/// nothing need be said of it.
#[must_use]
pub fn waits_behind(refused: &io::Error) -> bool {
    matches!(refused.get_ref(), Some(inner) if inner.is::<Behind>())
}

/// Every presence a store held at one reading of it, shared by whoever
/// reads the store until presence changes, so the links told of one change
/// read it once between them ([`Store::reading`]).
#[derive(Debug)]
pub struct Reading {
    /// Which reading this is, never another's in this process, so what is
    /// worked out from it can be kept by it and shared as long as it is.
    pub id: u64,
    /// Every presence held, this machine's and others'.
    pub presences: Vec<Presence>,
    /// Whether it holds every presence there was to read. One that
    /// came up short says nothing of the sessions it leaves out: each
    /// may stand as it did. A reading is short where the folder, its
    /// listing or the look at a file failed, or where a file still
    /// there wasn't read for a cause that may pass with nothing about
    /// it changed, such as a want of descriptors. A file gone and one
    /// refused for what it is leave it whole, each read as no presence,
    /// the second until its file changes. So does a file this account
    /// may not open, and one that alone has gone unread for half a
    /// minute: either is read as no presence, and tried again as its
    /// file changes or at the first reading made half a minute on.
    /// Files unread together, and one that can't be looked at, keep
    /// readings short for as long as they stay so.
    pub whole: bool,
    /// Whether a presence file still there was read as none: one this
    /// account may not open, one given up unread, or one that says no
    /// presence, as a file cut short, of two names or too large; not
    /// one whose body reads and says no session's facts, which another
    /// end may write. Whole all the same, such a reading says
    /// nothing of that file's session, so what asks whether any
    /// session names a thing can't take none read for none there.
    /// Only the link's asking whether a session names a machine heeds
    /// it yet.
    pub left_out: bool,
}

impl Reading {
    /// A reading of `presences`, all there were to read, numbered apart
    /// from every other.
    #[must_use]
    pub fn new(presences: Vec<Presence>) -> Self {
        static READ: AtomicU64 = AtomicU64::new(0);
        Self {
            id: READ.fetch_add(1, Ordering::Relaxed),
            presences,
            whole: true,
            left_out: false,
        }
    }

    /// A reading of `presences` that came up short of what there was to
    /// read, numbered as [`Self::new`] numbers one.
    #[must_use]
    pub fn short(presences: Vec<Presence>) -> Self {
        Self {
            whole: false,
            ..Self::new(presences)
        }
    }
}

/// What changed in a store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    /// A message landed.
    Message(String),
    /// Some presence changed, or the leases a session holds.
    Presence,
    /// What a linked machine says of itself was said again, by its name.
    Machine(String),
    /// The carries a machine's node ordered were told again, by its
    /// name.
    Carries(String),
    /// Changes may have been missed, so everything should be read again.
    Rescan,
}

/// The leases of each session that another machine can weigh, by session.
pub type Carried = BTreeMap<String, Vec<Value>>;

/// What `holdings` say each of this machine's sessions holds that another
/// machine can weigh, in the order they are kept, a hand's among its
/// session's.
#[must_use]
pub fn carried_in(holdings: &[Value]) -> Carried {
    let mut carried = Carried::new();
    for holding in holdings {
        let Some(session) = holding
            .get("handOf")
            .or_else(|| holding.get("session"))
            .and_then(Value::as_str)
        else {
            continue;
        };
        let leases = crate::mesh::carried_leases(std::slice::from_ref(holding), session);
        if !leases.is_empty() {
            carried
                .entry(session.to_owned())
                .or_default()
                .extend(leases);
        }
    }
    carried
}

/// Whether `holding` reads as `session`'s own on this machine: it
/// names the session, no machine it was carried from and no session
/// it is a hand of.
#[must_use]
pub(crate) fn own_holding(session: &str, holding: &Value) -> bool {
    holding.get("session").and_then(Value::as_str) == Some(session)
        && holding.get("machine").is_none()
        && holding.get("handOf").is_none()
}

/// Why the node writes no holding of `session`'s own over `standing`,
/// if it doesn't: a hand's holding is its hand's to write, counted
/// among its session's, and one naming another session is none of
/// this one's. One carried from another machine gives way.
#[must_use]
pub(crate) fn anothers_holding(session: &str, standing: &Value) -> Option<io::Error> {
    let why = if standing.get("handOf").is_some() {
        "is a hand's"
    } else if standing.get("session").and_then(Value::as_str) != Some(session) {
        "names another session"
    } else {
        return None;
    };
    Some(io::Error::new(
        io::ErrorKind::AlreadyExists,
        format!("the holding that stands for {session} {why}"),
    ))
}

/// The refusal of leases for `session`, whose presence here isn't the
/// node's own.
#[must_use]
pub(crate) fn not_the_nodes(session: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::PermissionDenied,
        format!("the presence of {session} here isn't this node's own"),
    )
}

/// The refusal of leases for `session`, whose presence here the store
/// couldn't open or read for `error`, so that it says nothing of
/// whose the session is.
#[must_use]
pub(crate) fn presence_unread(session: &str, error: &io::Error) -> io::Error {
    io::Error::new(
        error.kind(),
        format!("the presence of {session} here couldn't be read: {error}"),
    )
}

/// A store's changes as they happen, until this is dropped.
pub struct Changes {
    /// Each change, in the order it was seen.
    pub changes: mpsc::UnboundedReceiver<Change>,
    /// Whatever keeps the changes coming, let go when this is. A
    /// store's readers may share it, and it tells on whichever of
    /// them receive, so it may be kept past the changes or let go
    /// before them.
    pub keep: Box<dyn Send>,
    /// Where this reader stands in the beat its changes of presence are
    /// handed on by.
    pub beat: Beat,
}

/// How long after a change of presence is handed on the next is held:
/// a working session writes its presence every few seconds, and on 6
/// December those of some forty woke home's node and each of its links
/// five times a second, each wake judging every session or reading the
/// living ones whole, for most of a core. Half a second leaves a
/// reader two wakes a second for presence alone, and one more with
/// each message that finds a change of presence held. Everything told as a change of
/// presence waits it alike, a session's end, a lease moved and a fence
/// narrowed among them: the store's own reading moves before any is
/// told, so whoever asks reads each at once, and only the node's
/// judgement and a link's word of it follow by up to the beat.
pub const PRESENCE_BEAT: std::time::Duration = std::time::Duration::from_millis(500);

/// Where one reader of a store's changes stands in the beat its changes
/// of presence are handed on by ([`Changes::gathered`]).
#[derive(Debug, Default)]
pub struct Beat {
    /// When a change of presence was last handed on, or a rescan, which
    /// has presence read whole.
    handed: Option<Instant>,
    /// Whether one has come since that is still to be handed on.
    held: bool,
}

impl Beat {
    /// When the change held is handed on, where one is.
    fn due(&self) -> Option<Instant> {
        self.handed
            .filter(|_| self.held)
            .map(|handed| handed + PRESENCE_BEAT)
    }

    /// Puts a change of presence among `gathered` as handed on now, with
    /// whatever was held, and starts the beat again from here.
    fn hand_on(&mut self, gathered: &mut Vec<Change>) {
        (self.handed, self.held) = (Some(Instant::now()), false);
        gathered.push(Change::Presence);
    }

    /// Takes `change`, just told, behind what is `gathered` to hand on
    /// now: once each, in the order told.
    ///
    /// A change of presence is held where one was handed on within the
    /// beat before it, and is read with a rescan gathered ahead of it,
    /// since the reader acts on that after both were told. A rescan
    /// stands for one held and starts the beat as presence does. A
    /// message takes one held ahead of it, as it was told: a far end
    /// takes a worker's word only of a session it holds a presence
    /// for, so no session's word is handed on before its presence.
    /// What a machine says and carries wait on nothing.
    fn gather(&mut self, change: Change, gathered: &mut Vec<Change>) {
        let within = |handed: Instant| handed.elapsed() < PRESENCE_BEAT;
        if gathered.contains(&change) {
            return;
        }
        match change {
            Change::Presence if gathered.contains(&Change::Rescan) => {}
            Change::Presence if self.handed.is_some_and(within) => self.held = true,
            Change::Presence => self.hand_on(gathered),
            Change::Rescan => {
                (self.handed, self.held) = (Some(Instant::now()), false);
                gathered.push(change);
            }
            Change::Message(_) => {
                if self.held {
                    self.hand_on(gathered);
                }
                gathered.push(change);
            }
            Change::Machine(_) | Change::Carries(_) => gathered.push(change),
        }
    }
}

/// How many changes already waiting are taken with the next at most, so a
/// store changing without pause still lets its reader do its other work.
const GATHERED_AT_MOST: usize = 1024;

/// How many names a way in keeps ([`Store::keep_named_over`]): each is
/// a machine it reached, and a place reaches few, so more than these
/// are a place given out again and again, whose oldest names are no
/// longer its machines'. The one that goes is the one said longest
/// ago, which a link that has stood since says no more: where eight
/// others were said over its way meanwhile, a machine still linked
/// is the one forgotten. A machine the node made goes from its way
/// as it is let go ([`Store::forget_named_over`]), so a place made
/// and let go leaves no name, nor a file, behind.
pub const WAY_KEEPS_MOST: usize = 8;

/// The names `kept` under a way in once `machine` is said over it:
/// `machine` last and once, and no more than [`WAY_KEEPS_MOST`], the
/// ones said longest ago going first.
pub(crate) fn said_last(mut kept: Vec<String>, machine: &str) -> Vec<String> {
    kept.retain(|name| name != machine);
    kept.push(machine.to_owned());
    let over = kept.len().saturating_sub(WAY_KEEPS_MOST);
    kept.split_off(over)
}

impl Changes {
    /// The next change and every other already waiting behind it, each
    /// once, in the order each was first seen, but for a change of
    /// presence held; `None` once the store stops telling them. Whoever
    /// acts on a change reads the store as it stands then, so one
    /// telling of a change covers the same change told again behind it:
    /// a node whose thread a slow disk held finds hundreds of presence
    /// changes waiting, and reads its sessions once rather than once
    /// for each.
    ///
    /// A change of presence is handed on at once only where none was in
    /// the [`PRESENCE_BEAT`] before it; one told within that is held and
    /// handed on once as it ends, however many came, so a reader wakes
    /// for presence no oftener than the beat whatever the sessions
    /// write. A message goes as it is told, a change of presence held
    /// ahead of it, and every other change waits on no beat
    /// ([`Beat::gather`]). One held as the store stops telling is the
    /// last told.
    ///
    /// It is cancel safe, as `select!` needs: a change taken while
    /// nothing is yet handed on is a change of presence held, which is
    /// kept in the beat, not in the wait. It waits on a timer where
    /// one is held, so its runtime needs time enabled, and one without
    /// would fail only then.
    pub async fn gathered(&mut self) -> Option<Vec<Change>> {
        let mut gathered = Vec::new();
        while gathered.is_empty() {
            let due = self.beat.due();
            let ends = async {
                match due {
                    Some(due) => tokio::time::sleep_until(due).await,
                    None => std::future::pending().await,
                }
            };
            tokio::select! {
                biased;
                () = ends => self.beat.hand_on(&mut gathered),
                told = self.changes.recv() => match told {
                    Some(change) => self.beat.gather(change, &mut gathered),
                    None if self.beat.held => self.beat.hand_on(&mut gathered),
                    None => return None,
                },
            }
        }
        for _ in 1..GATHERED_AT_MOST {
            let Ok(change) = self.changes.try_recv() else {
                break;
            };
            self.beat.gather(change, &mut gathered);
        }
        Some(gathered)
    }
}

/// The right to carry one machine's sessions into this store, held by one
/// link at a time and given up when dropped.
pub type Claim = Box<dyn Send>;

/// Where a node keeps the mesh's messages and presence.
pub trait Store: Clone + Send + Sync + 'static {
    /// The ids of the messages held that were sent at or after `since`, in
    /// milliseconds since the epoch, in the order of their ids: an id
    /// starts with when it was sent, so the oldest first while each
    /// stamp holds as many digits, which a reading of a day back leans
    /// on to mark how far it went.
    fn message_ids(&self, since: i64) -> Vec<String>;

    /// The message `id` as it was put: as its sender wrote it, less a
    /// `session` of its own.
    fn message(&self, id: &str) -> Option<Value>;

    /// Keeps the message `id`, unless it is already held; answers whether
    /// it was kept now, so what follows only a message's first arrival
    /// (a wake) never follows it again. A `session` the message says of
    /// itself is left out, in every store: a presence and a holding say
    /// one and no message does, which is how a file is known for one
    /// where its folder says nothing of who wrote it.
    fn put_message(&self, id: &str, body: &Value) -> io::Result<bool>;

    /// Keeps the message `id` as [`Self::put_message`] does, but
    /// straight where one six hours old is moved, its day's folder
    /// by the UTC day its id says, and never where every reader
    /// lists: a line a link brings that is older than any it could
    /// bring. No change is told of it, so nothing that follows a
    /// message's arrival follows it at a watch's word. It is listed
    /// with its day's all the same ([`Self::message_ids`]), so what
    /// reads the store whole knows it by what its body says: the
    /// link that files one writes that into it, no link sends one
    /// on, and its node wakes nobody for one. It answers whether
    /// it was kept now by the looks a put makes, so one filed and
    /// then put, or put and then filed, is one line. One whose id
    /// says no time names no day and is refused.
    fn file_message(&self, id: &str, body: &Value) -> io::Result<bool>;

    /// Tidies the messages held as files, as of `now` in milliseconds
    /// since the epoch, and says what it did ([`tidy`]): each one six
    /// hours old moves out of where every reader lists, a standing
    /// hold and its thread aside, and each a week old goes. A store
    /// that keeps none as files has nothing to tidy. It lists a week
    /// of files, so it is asked away from the node's one thread, and
    /// only by a node that serves workers.
    fn tidy_messages(&self, _now: i64) -> io::Result<Tidied> {
        Ok(Tidied::default())
    }

    /// The kinds of file in the mesh's folder that
    /// [`Store::tidy_messages`] clears, as a harness's sweep does
    /// where no node tidies. A node says them to a session that asks,
    /// and its harness stops sweeping each, so a store names only
    /// what its own tidy clears: one that tidies nothing names none.
    fn tidies(&self) -> &'static [&'static str] {
        &[]
    }

    /// Every presence held, this machine's and others', as one reading,
    /// which a store may share among its readers until presence changes:
    /// never past a write it made itself, nor past a change it was told.
    fn reading(&self) -> Arc<Reading>;

    /// Every presence held, as [`Store::reading`] says, for a caller away
    /// from the node's thread, which may wait for a reading another such
    /// caller is making rather than make one beside it.
    fn reading_away(&self) -> Arc<Reading> {
        self.reading()
    }

    /// A count that moves with each change to presence this store made,
    /// saw or was told of, so what judges a reading made away from the
    /// node's thread can tell whether presence moved while it was made.
    /// A change to the leases a session holds, and to nothing of its
    /// presence, of itself leaves it, though it is told by the word a
    /// change of presence is ([`Change::Presence`]).
    /// A call that finds no presence to let go leaves it where it
    /// was, as [`Self::remove_presence`] of a session `machine`
    /// doesn't carry does, and one that lets a presence go has moved
    /// it by the time it returns, also where it then answers an
    /// error. One that tried and failed may move it though nothing
    /// went, as the folders do for a file they can't remove, and so
    /// may another hand meanwhile. So what reads it on either side of
    /// such a call learns that nothing went where it stayed, and no
    /// more than that something may have where it moved.
    fn presence_moved(&self) -> u64;

    /// Every presence held, this machine's and others', copied from a
    /// [`Store::reading`].
    fn presences(&self) -> Vec<Presence> {
        self.reading().presences.clone()
    }

    /// Claims the right to carry `machine`'s sessions here, or `None` while
    /// another link holds it.
    fn claim(&self, machine: &str) -> io::Result<Option<Claim>>;

    /// The machines whose claim this store, as it was opened, and each
    /// copy of it hold now ([`Self::claim`]). A link holds its machine's
    /// claim while it runs, so these are the machines linked by the
    /// process that opened this store, and never one linked by a link
    /// another process runs over the same folders, as the end of a link
    /// another machine dialled does.
    fn claimed_here(&self) -> BTreeSet<String>;

    /// Asks the link holding `machine`'s claim to let it go, for a newer
    /// link with it, as of now, or a millisecond past the last ask where
    /// that is as late, so each ask's mark is later than the one before.
    fn supersede(&self, machine: &str) -> io::Result<()>;

    /// The mark of the last ask for `machine`'s claim, when a newer link
    /// asked for it in milliseconds since the epoch, if one ever did. An
    /// error of [`io::ErrorKind::InvalidData`] where the mark reads whole
    /// but holds none, which the next ask writes over; any other where it
    /// can't be read, which is never taken for no ask.
    fn superseded(&self, machine: &str) -> io::Result<Option<i64>>;

    /// Asks as [`Store::supersede`] does, by a mark of its own, for a
    /// link whose far end's name no key a hand pinned proves.
    /// A link whose far end's name is proved never reads that mark, so
    /// such an ask ends none of those.
    fn supersede_unproved(&self, machine: &str) -> io::Result<()>;

    /// The mark of the last ask [`Store::supersede_unproved`] made
    /// for `machine`'s claim, read and failing as
    /// [`Store::superseded`] does.
    fn superseded_unproved(&self, machine: &str) -> io::Result<Option<i64>>;

    /// Keeps `machine`'s claim for the links whose far end's name is
    /// proved, from when this is taken until what it gives is
    /// dropped or its process ends: a link that asks as
    /// [`Store::supersede`] does takes it before it asks. Any number
    /// keep it at once. `None` while another looks whether it is
    /// kept, which lasts no longer than that look, so a later try
    /// takes it.
    fn keep_for_proved(&self, machine: &str) -> io::Result<Option<Claim>>;

    /// Whether any link keeps `machine`'s claim so
    /// ([`Store::keep_for_proved`]): looked for by a link whose far
    /// end's name isn't proved, which takes no claim while one does.
    /// A store may say one does while another such link looks, for
    /// no longer than that look.
    fn kept_for_proved(&self, machine: &str) -> io::Result<bool>;

    /// Until when this store was last linked with `machine`, in
    /// milliseconds since the epoch, if it ever was.
    fn linked_until(&self, machine: &str) -> Option<i64>;

    /// Records that this store is linked with `machine` as of `at`.
    fn mark_linked(&self, machine: &str, at: i64) -> io::Result<()>;

    /// Until when every line this machine's own sessions said was sent
    /// to `machine`, which made this one, in milliseconds since the
    /// epoch, if a link ever marked so: where one after it reads its
    /// own back from ([`crate::link`]'s `read_its_own_back`).
    fn told_whole_until(&self, machine: &str) -> Option<i64>;

    /// Records that every line this machine's own sessions said was
    /// sent to `machine` as of `at`.
    fn mark_told_whole(&self, machine: &str, at: i64) -> io::Result<()>;

    /// When a link with `machine` was last let in, in milliseconds since
    /// the epoch, if one ever was.
    fn admitted_at(&self, machine: &str) -> Option<i64>;

    /// Records that a link with `machine` was let in at `at`.
    fn mark_admitted(&self, machine: &str, at: i64) -> io::Result<()>;

    /// When a link with `machine` was last let in on its hello's word
    /// alone, in milliseconds since the epoch, if one ever was: no
    /// key its link came in by proved its name and no dial of this
    /// machine's held it to one, so any end could have said it.
    fn let_in_by_word_at(&self, machine: &str) -> Option<i64>;

    /// Records that the link with `machine` let in at `at` was let in
    /// on its hello's word alone.
    fn mark_let_in_by_word(&self, machine: &str, at: i64) -> io::Result<()>;

    /// Until when a link that runs apart from this machine's node, as
    /// the end of one another machine dialled does, last stood over
    /// what this store holds, in milliseconds since the epoch, if one
    /// ever did ([`Self::mark_apart`]).
    fn apart_until(&self) -> Option<i64>;

    /// Records that a link apart from this machine's node stands over
    /// what this store holds as of `at`. Kept where every store over
    /// the same folders reads it, the node's among them, which reads
    /// nothing else such a link notes but what its end says to it of
    /// how lines fare.
    fn mark_apart(&self, at: i64) -> io::Result<()>;

    /// The ids of the messages held back from `machine`, or let go to it
    /// since without its saying it holds them, kept for the next link to
    /// it ([`Self::keep_held_back`]), less any sent before `since`, in
    /// milliseconds since the epoch.
    fn held_back(&self, machine: &str, since: i64) -> BTreeSet<String>;

    /// Keeps `ids`, the messages held back from `machine` or let go to it
    /// unheld, for the next link to it, less any sent before `since`, so a
    /// message for a peer not there yet, or one sent as a link dropped, is
    /// judged again once a link stands, however long ago it was sent.
    fn keep_held_back(&self, machine: &str, ids: &BTreeSet<String>, since: i64) -> io::Result<()>;

    /// Keeps `waited`, a worker's messages that waited for their
    /// sender's presence as its link ended, for `machine`'s next link,
    /// beside any kept for it already. Links take turns at a
    /// machine's claim and each takes up all that is kept as it
    /// begins, so none is kept as a link ends today: the adding
    /// guards the order links end in, should that change ([`waited`]).
    /// One kept already is kept once, by the time it first came. They
    /// are kept in memory
    /// alone, so a node that stops keeps none ([`waited`]), and by
    /// this store as it was opened and each copy of it: a store
    /// opened again over the same folders finds none of them, so the
    /// next link must run over a copy of the one that kept them, as
    /// every link of a node does.
    fn keep_waited(&self, machine: &str, waited: Vec<Waited>);

    /// Takes what is kept for `machine` ([`Self::keep_waited`]) that
    /// has waited `at_least` so long since it came, or all of it
    /// where none is given. What is taken is kept no more, so each is
    /// judged by one taker.
    fn take_waited(&self, machine: &str, at_least: Option<std::time::Duration>) -> Vec<Waited>;

    /// Notes that the far end of this node's link with `machine` has
    /// the message `id`: `sent` there by that link, or held there
    /// already, as one that came from there or that it listed is.
    /// A machine no link of this node's reaches is noted as sent to
    /// as well, where a worker whose line it is named it as one the
    /// line goes on to by a link of the worker's own.
    /// Kept in memory, and only of a message sent lately, by this
    /// store as it was opened and each copy of it ([`far`]), so a
    /// link another process runs notes nothing its node can read.
    fn note_far_has(&self, machine: &str, id: &str, sent: bool);

    /// The far ends a link noted as having the message `id`
    /// ([`Self::note_far_has`]), none where no link did; or nothing
    /// where what is kept can't say, as more were noted than it
    /// keeps.
    fn far_has(&self, id: &str) -> Option<FarEnds>;

    /// Hands `leavings`, what a link with `machine` left to be
    /// watched once it ended, to the one watch the machine has
    /// ([`left`]), and says whether none runs: the caller then starts
    /// it, or what was handed is never looked at. Kept in memory, by
    /// this store as it was opened and each copy of it, as what
    /// waited is ([`Self::keep_waited`]).
    #[must_use = "where it says no watch runs, the caller starts one"]
    fn hand_left(&self, machine: &str, leavings: Leavings) -> bool;

    /// What links handed `machine`'s watch since it last took. None
    /// once nothing was and the watch `holds` nothing more: the watch
    /// is then over, and what a link next leaves starts another.
    fn left_to_watch(&self, machine: &str, holds: bool) -> Option<Leavings>;

    /// Records that a link with `machine` ended at `at`, in milliseconds
    /// since the epoch, for counting how often it drops.
    fn mark_ended(&self, machine: &str, at: i64) -> io::Result<()>;

    /// How many links with `machine` ended at `since` or later, as
    /// [`Store::mark_ended`] kept them. Only the last day's are kept.
    fn endings(&self, machine: &str, since: i64) -> usize;

    /// Keeps why a link with `machine` was last refused, as its end said
    /// it, over any it kept before, until one is admitted.
    fn refuse_link(&self, machine: &str, why: &str) -> io::Result<()>;

    /// Why a link with `machine` was last refused, if none was admitted
    /// since, as [`Store::refuse_link`] kept it.
    fn link_refused(&self, machine: &str) -> Option<String>;

    /// Forgets why a link with `machine` was refused, once one is admitted.
    fn link_admitted(&self, machine: &str) -> io::Result<()>;

    /// The name this store's node is told the machine that keeps
    /// copies of the quests this machine shares says in its hello;
    /// none where it is told of no such machine. The store holds it
    /// for its process and keeps it nowhere: a node's is given it
    /// from the node's start line, and that of a link that comes
    /// in, a process of its own that never hears that line, from
    /// what its node said as the link asked where the node keeps
    /// its folders. A far end of any way but that machine's own
    /// dial that says the name is refused by it.
    fn copies_named(&self) -> Option<String>;

    /// The name this store's node is told the machine that keeps
    /// copies of the quests shared with this machine says in its
    /// hello, where that machine dials this one and is let in by a
    /// key whose line says it keeps copies; none where it is told
    /// of no such machine. It is held as [`Store::copies_named`]
    /// is, for its process, and kept nowhere. A far end that says
    /// the name is let in by such a link alone, and no record of
    /// its machine is kept.
    fn copies_dials_in(&self) -> Option<String>;

    /// The machines the way in `way` reached, each by the name it said
    /// first over it, the one said last coming last, as
    /// [`Store::keep_named_over`] kept them past the node that heard
    /// them; none where none was. A link is let say a name its store
    /// knows by this, so it decides who is let in, not only what a
    /// stopped way is called, and what was kept that can't be read is
    /// an error rather than none, for the link to refuse by.
    fn reached_over(&self, way: &str) -> io::Result<Vec<String>>;

    /// The name said last first over the way in `way`
    /// ([`Store::reached_over`]); none where none was. Where two of a
    /// node's ways share those words and reach two machines, it is
    /// whichever said hello last, not the one a given dial reaches.
    /// What can't be read names none.
    fn named_over(&self, way: &str) -> Option<String> {
        self.reached_over(way).ok()?.pop()
    }

    /// Keeps `machine` as the name said last first over the way in
    /// `way`, in the way's own words and once among those it keeps, so
    /// a node started again knows which machine it means before any
    /// link over it says, and which it reached before. A way keeps the
    /// [`WAY_KEEPS_MOST`] said last; the one said longest ago goes.
    fn keep_named_over(&self, way: &str, machine: &str) -> io::Result<()>;

    /// Forgets `machine` among the names the way in `way` keeps
    /// ([`Store::keep_named_over`]), as a machine this node made is
    /// let go, so nothing that way reaches after says its name and
    /// is let in as it. The node keeps the name on under words that
    /// are no way in's, since one no way keeps is the first way's to
    /// take. What the way keeps beside it stays, and a way
    /// that keeps none after keeps nothing at all. A way whose names
    /// can't be read is left as it is, which is an error.
    fn forget_named_over(&self, way: &str, machine: &str) -> io::Result<()>;

    /// Whether any way in keeps `machine` among the names said first
    /// over it ([`Store::keep_named_over`]), by the ways whose names
    /// can be read ([`Store::way_kept`]).
    fn way_keeps(&self, machine: &str) -> bool;

    /// Whether any way in keeps `machine`, by one reading of them
    /// all, or why that can't be said: a way read to keep it says so
    /// whatever else can't be read, and where none is, a way whose
    /// names can't be read may keep it, so that is no answer of none.
    /// A store that keeps them where they always read answers as
    /// [`Store::way_keeps`] does.
    fn way_kept(&self, machine: &str) -> io::Result<bool> {
        Ok(self.way_keeps(machine))
    }

    /// Keeps what the link with `machine` has sent since it began, over
    /// what the last link kept.
    fn put_tally(&self, machine: &str, tally: &Tally) -> io::Result<()>;

    /// What the last link with `machine` sent, as it last kept it
    /// ([`Store::put_tally`]), if one did.
    fn tally(&self, machine: &str) -> Option<Tally>;

    /// Keeps the presence of a session that runs on `machine`, another
    /// machine, as that machine wrote it. Refused when the id names this
    /// machine's own session, unless that has ended here, as one carried
    /// to `machine` has, or another machine's. A stub and the word of
    /// the machine it names settle between them ([`Stubbed`]): that
    /// machine's own word is kept in the stub's place, the leases held
    /// with the stub let go, and a stub that word refuses is refused as
    /// one that waits ([`waits_behind`]), the machine in reach or out
    /// of it. What this store reads of the session from then on is
    /// what `machine` said, though the node's own folders leave a word
    /// that moved only its `at`, by under five minutes, out of the
    /// session's file.
    fn put_presence(&self, session: &str, machine: &str, body: &Value) -> io::Result<()>;

    /// Says again that a session `machine` carries still stands, so a copy
    /// no node keeps saying so can be judged gone.
    fn keep_presence(&self, session: &str, machine: &str) -> io::Result<()>;

    /// Keeps the presence of a session that runs on `machine` but marks it
    /// out of reach since `since`, as this running node first saw at
    /// `seen`, unless this run has marked it so already. A mark an earlier
    /// run or node left keeps its `since` and what earlier runs saw, and
    /// gains `seen`, never before its `since`, as nothing is seen gone
    /// before it went. With no `seen`, as a link running apart from the
    /// node marks it, the mark gains none. Carrying it again clears the
    /// mark. What the presence says of a mark already is read against
    /// `at`, the caller's own clock as it calls, as
    /// [`marks_out_of_reach`] says.
    fn mark_unreachable(
        &self,
        session: &str,
        machine: &str,
        since: i64,
        seen: Option<i64>,
        at: i64,
    ) -> io::Result<()>;

    /// Puts away what this run has seen of a session `machine` carries out
    /// of reach, as the node stops at `at`: the time from its `seen` to
    /// `at` joins what earlier runs saw, and it keeps no `seen`, so the time
    /// the node is down isn't seen and the next start gives it a new one. A
    /// session this run hasn't marked is left as it is.
    fn put_away_unreachable(&self, session: &str, machine: &str, at: i64) -> io::Result<()>;

    /// Lets go of the presence of a session that runs on `machine`, and of
    /// the leases it holds, keeping it among those [`Self::gone`]; this
    /// machine's own sessions, and other machines', are never touched.
    /// Leases another machine told of the session stand, as a holding
    /// of this machine's own by its id does, and are no refusal of
    /// its end.
    fn remove_presence(&self, session: &str, machine: &str) -> io::Result<()>;

    /// Keeps `body` as the presence of `session`, a session of this
    /// machine's that the node itself speaks for, as it does for one
    /// present through its worker socket: its owner is the node's own
    /// process, so it stands while the node runs and is judged ended once
    /// the node is gone. Refused where the id names another machine's
    /// session, or one of this machine's another process holds, living,
    /// parked or woken: that refusal alone is [`refused_as_anothers`],
    /// which the node ends its hold of the session on, and with it the
    /// store keeps nothing of what the node said of the session before.
    /// A parked one gives way, though, where the node holds no presence
    /// of the session, the process that wrote the park has ended and
    /// the park's `wake` is the one `body` says; where it stands, the
    /// refusal says which of those kept it. So the `wake` in `body`
    /// decides whose park is written over, and the store takes it as
    /// given: whoever calls this must have taken away any `wake` a
    /// session said and set the node's own word, the hold the process
    /// that connected runs below, or none.
    /// One whose facts don't read is refused as invalid data before
    /// anything is written, and any other refusal is the write's own;
    /// neither says whose the session is, so what was kept before
    /// stands.
    fn put_own_presence(&self, session: &str, body: &Value) -> io::Result<()>;

    /// Lets go of the presence of `session` where the node's own process
    /// owns it, as [`Self::put_own_presence`] wrote it; any other is left.
    fn remove_own_presence(&self, session: &str) -> io::Result<()>;

    /// Each session another machine ran whose presence was let go here in
    /// the last week, as that machine last wrote it and living no more,
    /// so a session that ended there is still known by who ran it. Kept
    /// apart from the mesh's folders, so no session here reads it.
    fn gone(&self) -> Vec<Presence>;

    /// Every holding of leases kept here, as the mesh writes them: one per
    /// session, this machine's and those carried from others. Where
    /// another account may write among them, each is what this store's
    /// account last wrote, whatever stands there now; and another
    /// account's file, which may be a session's own, reads for ten
    /// minutes from the store's opening as that session holding one
    /// heavy lease for a background command, and as none from then.
    fn holdings(&self) -> Vec<Value>;

    /// The leases each of this machine's sessions holds that another
    /// machine can weigh ([`crate::mesh::carried_leases`]), by session,
    /// as the holdings kept say now: what every link sends beside each
    /// presence. A store may read them from disk, and may have one that
    /// asks wait while another's reading is made and take it, so it is
    /// asked away from a thread that must not wait, as a link asks it.
    fn carried_leases(&self) -> Arc<Carried> {
        Arc::new(carried_in(&self.holdings()))
    }

    /// Keeps the leases held by a session that runs on `machine`, another
    /// machine, as that machine said them, or lets them go when there are
    /// none. Refused when the id names a holding of another machine's, or
    /// of this machine's while its session is not one `machine` carries
    /// here.
    fn put_leases(&self, session: &str, machine: &str, leases: &[Value]) -> io::Result<()>;

    /// Keeps `leases` as the whole of what `session` holds, a session of
    /// this machine's that the node itself speaks for, as it does for
    /// one present through its worker socket, or lets its holding go
    /// when there are none. It is kept as a session here writes its
    /// own, naming no machine, since a holding that names one is read as
    /// carried from it and goes no further. One carried from another
    /// machine under the session's id gives way to what the session
    /// holds here, as that machine's presence of it did, and is never
    /// let go for an empty list, which says only that the session
    /// holds nothing here: an empty list takes away only a holding
    /// that reads as the session's own ([`own_holding`]).
    ///
    /// # Errors
    ///
    /// Where the node holds no presence of the session, or the file
    /// over the one it holds stands for a session another process or
    /// machine holds, since it speaks for none of theirs: a file that
    /// doesn't read, or that another wrote and stands for no session,
    /// takes nothing from what the node holds. Or the holding that
    /// stands is a hand's or names another session
    /// ([`anothers_holding`]), or it can't be written.
    fn put_own_leases(&self, session: &str, leases: &[Value]) -> io::Result<()>;

    /// Lets go the holding of `session` where it still reads as its
    /// own with `wrote` for its leases, what the node last kept for
    /// it: the node lets go what it wrote as it lets the session's
    /// presence go, and one written since by another process, or by
    /// a harness that writes its own, is not the node's to take away.
    /// Nothing asks whose the presence is by then, since it is let
    /// go where the session has passed to another too.
    ///
    /// # Errors
    ///
    /// Where the holding can't be read or taken away.
    fn let_go_own_leases(&self, session: &str, wrote: &[Value]) -> io::Result<()>;

    /// Says this machine's process `pid` has ended, since the connection
    /// it held to say it was present closed. A session it owns is judged
    /// ended from now on, until `pid` is present again or no process of
    /// that id is left, so a Mac, where no process can be watched, need not
    /// wait for its next look.
    fn ended(&self, pid: i32);

    /// Says this machine's process `pid` is present, taking back an end
    /// said of it before.
    fn present(&self, pid: i32);

    /// What each other machine last said it is, by name. One is a worker
    /// only where this store last heard so from its node's link since it
    /// opened, by the link's admission ([`Store::mark_worker`]) or its
    /// last put of it, whatever its record says: the records outlive the
    /// node, and a session may write them.
    fn machines(&self) -> Vec<Machine>;

    /// Whether a machine named `machine` said what it is here
    /// ([`Store::put_machine`]), or why that can't be told. It is
    /// asked by the name alone, so a store that keeps each in a file
    /// answers for a record that doesn't read and where its records
    /// can't be listed, both of which [`Store::machines`] leaves out.
    /// A link is let say a name by this, so what can't be told is an
    /// error rather than a machine unknown.
    fn machine_said(&self, machine: &str) -> io::Result<bool> {
        Ok(self.machines().iter().any(|one| one.name == machine))
    }

    /// Keeps what another machine, `machine.name`, says it is, in place of
    /// what it said before.
    fn put_machine(&self, machine: &Machine) -> io::Result<()>;

    /// Takes away the record of what a machine named `machine` said it
    /// is ([`Store::put_machine`]), answering whether one went. The
    /// record alone goes: whether the machine is a worker, that it
    /// left, when its links were let in, and each presence, lease and
    /// carry told that is kept under its name stand as they were, and
    /// are read as those of a machine that said nothing. A name no
    /// record is kept by, and a record not there, answer that none
    /// went. One that went is told as a change of that machine, once
    /// it is gone and never before. Sessions kept here under a name
    /// with no record are let go a day on, where no link holds its
    /// claim ([`let_go_unrecorded`]).
    ///
    /// # Errors
    ///
    /// When a record is there and can't be taken away, naming it.
    fn remove_machine(&self, machine: &str) -> io::Result<bool>;

    /// Keeps whether a link let in with `machine` reached it as a
    /// `worker`, as its way in alone says, so it reads so from now until a
    /// put of it says otherwise, whether or not it has said what it is.
    /// A mark that moves is told as a change of that machine, as a put is,
    /// so a watch of the machines sees it.
    fn mark_worker(&self, machine: &str, worker: bool);

    /// Whether this store last heard from its node's link, since it
    /// opened, that `machine` is a worker ([`Store::machines`]), whether
    /// or not a record of it can be read: a session may take a record away
    /// as well as write one.
    fn is_worker(&self, machine: &str) -> bool;

    /// Keeps that this store's node said `machine` left at `at`
    /// ([`left`]), the earliest such kept, until its node makes a machine
    /// of that name again ([`Store::forget_left`]). Until then the store's
    /// machines read it left ([`held_left`]), whatever its record says
    /// after: a link, the node's own or one the machine dialled in, which
    /// runs as a process of its own, puts the record as its far end
    /// describes itself, but only this store's reading answers the node.
    /// Kept in memory alone, as a worker's mark is, so only the node's
    /// word counts, never a record a session wrote, and a node restart
    /// forgets it. A mark that is new is told as a change of that
    /// machine, so a watch of the machines sees it.
    fn mark_left(&self, machine: &str, at: jiff::Timestamp);

    /// Lets go of this store's node's word that `machine` left
    /// ([`Store::mark_left`]), as it books a machine made again under its
    /// name, so the new machine's own word of itself stands. One let go is
    /// told as a change of that machine.
    fn forget_left(&self, machine: &str);

    /// When this store's node said, since the store opened, that `machine`
    /// left and hasn't made it again since ([`Store::mark_left`]).
    fn left_at(&self, machine: &str) -> Option<jiff::Timestamp>;

    /// The carries each machine's node last told of, by machine: this
    /// machine's own as its node put them, and each other's as its link
    /// heard them.
    fn told_carries(&self) -> BTreeMap<String, Vec<Value>>;

    /// The carries `machine`'s node last told of, none where it told of
    /// none, or why they can't be read, which [`Store::told_carries`]
    /// reads as none told.
    fn told_carries_of(&self, machine: &str) -> io::Result<Vec<Value>>;

    /// Keeps `told`, the carries `machine`'s node ordered, in place of
    /// what it told before; none lets go of them.
    fn put_told_carries(&self, machine: &str, told: &[Value]) -> io::Result<()>;

    /// Starts telling of each change.
    fn changes(&self) -> io::Result<Changes>;
}

/// Has `machine` read as left at `left`, where its node said so
/// ([`Store::mark_left`]): its `leaves_at` is then no later than that,
/// whatever its record says. One that declared nothing has no `leaves_at`
/// to say it by, so it reads out of reach instead, as [`left`] leaves it,
/// though its link puts it back as one that takes work: a worker whose
/// release failed may link again declaring nothing.
pub(crate) fn held_left(machine: &mut Machine, left: Option<jiff::Timestamp>) {
    let Some(at) = left else {
        return;
    };
    match machine.declared.as_mut() {
        Some(declared) => {
            declared.leaves_at = Some(declared.leaves_at.map_or(at, |own| own.min(at)));
        }
        None => machine.state = Readiness::Unreachable,
    }
}

/// Lets go of every session `machine` carried here but those `kept`.
pub fn let_go(store: &impl Store, machine: &str, kept: impl Fn(&str) -> bool) {
    for presence in store.presences() {
        if presence.elsewhere.as_deref() == Some(machine) && !kept(&presence.session) {
            // Letting go is tidying: a presence left behind is let go when
            // the next link to that machine starts.
            let _ = store.remove_presence(&presence.session, machine);
        }
    }
}

/// How long a session carried from a machine the node keeps no record
/// of stays out of reach before [`let_go_unrecorded`] lets it go, in
/// milliseconds: a day, past a laptop's night asleep.
pub const UNRECORDED_KEPT: i64 = 24 * 60 * 60 * 1000;

/// Lets go of each session carried here from a machine the node keeps
/// no record of, out of reach longer than [`UNRECORDED_KEPT`] at `at`,
/// under that machine's claim, answering the machines it let go of. A
/// record goes when something other than the node takes it away, as
/// for rooms long deleted, or as the link of the machine that keeps
/// copies is let in ([`Store::remove_machine`]), and every other
/// link puts it back as it comes up, so with no link and no record
/// nothing would ever say such a
/// session ended: it would read out of reach for good, to every session
/// listing the mesh. A machine whose claim a link holds is being carried,
/// and is left, as is one that can't be claimed.
pub fn let_go_unrecorded(store: &impl Store, at: i64) -> Vec<String> {
    let recorded: BTreeSet<String> = store.machines().into_iter().map(|one| one.name).collect();
    let stale: BTreeSet<(String, String)> = store
        .presences()
        .into_iter()
        .filter(|presence| {
            presence
                .unreachable_since
                .is_some_and(|since| at.saturating_sub(since) > UNRECORDED_KEPT)
        })
        .filter_map(|presence| Some((presence.elsewhere?, presence.session)))
        .filter(|(machine, _)| !recorded.contains(machine))
        .collect();
    let machines: BTreeSet<&String> = stale.iter().map(|(machine, _)| machine).collect();
    machines
        .into_iter()
        .filter(|machine| match store.claim(machine) {
            Ok(Some(_claim)) => {
                let_go(store, machine, |session| {
                    !stale.contains(&((*machine).clone(), session.to_owned()))
                });
                true
            }
            Ok(None) => false,
            Err(error) => {
                said!("couldn't claim {machine} to let go of its sessions out of reach: {error}");
                false
            }
        })
        .cloned()
        .collect()
}

/// Has `machine`, made for work and now let go, leave the realm `at`: it
/// is no longer one of the machines, as one whose `leaves_at` has passed
/// isn't, and every session it carried here is let go, since a machine
/// released is never dialled again. One that declared nothing has no
/// `leaves_at` to say it by, so it stays, out of reach, as any machine a
/// link no longer reaches does ([`held_left`]). Kept first
/// ([`Store::mark_left`]), before its record is read, so the machines read
/// it left from now, whatever a link describing it puts meanwhile or
/// after. Where no link holds the machine's claim, it holds it while it
/// puts back what it read, as the start's sweep does, so no link is let
/// in meanwhile; one a link holds is that link's, let in already. The
/// claim is only tried, never waited on, so a caller may say a leaving
/// under a lock of its own, as a make's end does under the bookings'.
/// Either way, whether it is a worker is put back as its last link said
/// just before.
pub fn left(store: &impl Store, machine: &str, at: jiff::Timestamp) {
    store.mark_left(machine, at);
    let _claim = store.claim(machine).unwrap_or_else(|error| {
        said!("couldn't claim {machine} while saying it has left: {error}");
        None
    });
    put_leaving(store, machine, at);
    let_go(store, machine, |_| false);
}

/// Has `machine` leave the realm `at`, its sessions with it, as [`left`]
/// does, where no link holds its claim, and answers whether it did. It
/// keeps no mark of the node's ([`Store::mark_left`]), so a link that
/// lets the machine in again puts it back as it describes itself: this
/// is for a machine the node was given whose line went, and whose line
/// put back, or start, links it again; one whose provider said it is
/// stopped is said so instead ([`stopped_unheld`]). A link holding its
/// claim is that machine's, let in already, as one it dialled in on is,
/// so the machine is left as that link says.
pub fn left_unheld(store: &impl Store, machine: &str, at: jiff::Timestamp) -> bool {
    match store.claim(machine) {
        Ok(Some(_claim)) => {
            put_leaving(store, machine, at);
            let_go(store, machine, |_| false);
            true
        }
        Ok(None) => false,
        Err(error) => {
            said!("couldn't claim {machine} to say it has left: {error}");
            false
        }
    }
}

/// What saying a machine stopped did with its record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopSaid {
    /// It reads as this now: stopped, or out of reach for one that
    /// declared nothing.
    Reads(Readiness),
    /// A link holds its claim, so it stays as that link says.
    Held,
    /// Its record wasn't there, or couldn't be put back, as the log says.
    Unkept,
}

/// Marks `machine`, one the node was given, stopped since `at` on `by`,
/// its way in's own words, and lets go of its sessions, where no link
/// holds its claim, answering what it did. It stays one of the machines,
/// read as [`Readiness::Stopped`], until a link to it comes up and puts
/// it back as it describes itself, or its way in says anything else of it
/// ([`no_longer_stopped`]). One that declared nothing is put out of reach
/// instead, as [`left_unheld`] puts it. A link holding its claim is that
/// machine's, let in already, so it is left as that link says.
pub fn stopped_unheld(
    store: &impl Store,
    machine: &str,
    at: jiff::Timestamp,
    by: &str,
) -> StopSaid {
    match store.claim(machine) {
        Ok(Some(_claim)) => {
            let said = put_stopped(store, machine, at, by);
            let_go(store, machine, |_| false);
            said
        }
        Ok(None) => StopSaid::Held,
        Err(error) => {
            said!("couldn't claim {machine} to say it is stopped: {error}");
            StopSaid::Unkept
        }
    }
}

/// Marks `machine`, one made for work, stopped since `at` on `by`, as
/// [`stopped_unheld`] does, until its book lets it go or a link to it
/// comes up, and answers what it did. The claim is only tried, as
/// [`left`] tries it, so a make's end may say it under the bookings'
/// lock; one a link holds is that link's, so it is left as the link says.
pub fn stopped(store: &impl Store, machine: &str, at: jiff::Timestamp, by: &str) -> StopSaid {
    // No mark of the node's, unlike a leaving: one kept would read the
    // machine left still once it is started and dialled again.
    let _claim = match store.claim(machine) {
        Ok(Some(claim)) => Some(claim),
        Ok(None) => return StopSaid::Held,
        Err(error) => {
            said!("couldn't claim {machine} while saying it is stopped: {error}");
            None
        }
    };
    let said = put_stopped(store, machine, at, by);
    let_go(store, machine, |_| false);
    said
}

/// Puts `machine`'s record back as stopped since `at` on `by`, or since
/// it first read stopped where it already does, so a word said again, as
/// by a restart or a links file changed, doesn't move when it stopped,
/// and a worker as its last link said; one that declared nothing is put
/// out of reach instead, as [`put_leaving`] puts it. Answers what it
/// reads as now.
fn put_stopped(store: &impl Store, machine: &str, at: jiff::Timestamp, by: &str) -> StopSaid {
    let Some(mut said) = store.machines().into_iter().find(|one| one.name == machine) else {
        return StopSaid::Unkept;
    };
    if said.declared.is_some() {
        let since = said
            .stopped
            .as_ref()
            .filter(|_| said.state == Readiness::Stopped)
            .map_or(at.as_second(), |stopped| stopped.since);
        said.state = Readiness::Stopped;
        said.stopped = Some(Stopped {
            since,
            said: at.as_second(),
            by: by.to_owned(),
        });
    } else if said.state == Readiness::Unreachable {
        return StopSaid::Reads(Readiness::Unreachable);
    } else {
        said.state = Readiness::Unreachable;
    }
    said.worker = store.is_worker(machine);
    match store.put_machine(&said) {
        Ok(()) => StopSaid::Reads(said.state),
        Err(error) => {
            said!("couldn't say {machine} is stopped: {error}");
            StopSaid::Unkept
        }
    }
}

/// Puts `machine` out of reach where it reads stopped and no link holds
/// its claim, as once its way in says anything of it but that it is
/// stopped: one that turns this machine away, or whose dial fails for any
/// other reason, is no longer known to be stopped, and read so it would
/// read as well for good. A link holding its claim says what it is; a
/// claim that fails is said, since the stop then stands unproven.
pub fn no_longer_stopped(store: &impl Store, machine: &str) {
    let _claim = match store.claim(machine) {
        Ok(Some(claim)) => claim,
        Ok(None) => return,
        Err(error) => {
            said!("couldn't claim {machine} to say it is no longer known to be stopped: {error}");
            return;
        }
    };
    let Some(mut said) = store
        .machines()
        .into_iter()
        .find(|one| one.name == machine && one.state == Readiness::Stopped)
    else {
        return;
    };
    said.state = Readiness::Unreachable;
    said.stopped = None;
    if let Err(error) = store.put_machine(&said) {
        said!("couldn't say {machine} is no longer known to be stopped: {error}");
    }
}

/// Puts `machine`'s record back as leaving at `at`, or at the sooner
/// leaving it says, and a worker as its last link said; one that
/// declared nothing has no `leaves_at` to say it by, so it is put out
/// of reach instead.
fn put_leaving(store: &impl Store, machine: &str, at: jiff::Timestamp) {
    let Some(mut said) = store.machines().into_iter().find(|one| one.name == machine) else {
        return;
    };
    match said.declared.as_mut() {
        Some(declared) => {
            declared.leaves_at = Some(declared.leaves_at.map_or(at, |leaves| leaves.min(at)));
        }
        None if said.state == Readiness::Unreachable => return,
        None => said.state = Readiness::Unreachable,
    }
    said.worker = store.is_worker(machine);
    if let Err(error) = store.put_machine(&said) {
        said!("couldn't say {machine} has left: {error}");
    }
}

/// How far ahead of its caller's clock a mark out of reach may read
/// and stand: a day. A clock set back between a true mark and the
/// next marking makes the mark read ahead, by the step less the time
/// since the mark was made; up to a day ahead it stands as it is, so
/// no step that small moves a true mark.
///
/// One further ahead is dated anew, from the since handed or from a
/// day ahead of the clock, whichever is later. Where a sweep hands
/// the machine's last link, which the node keeps in a folder of its
/// own, and that link reads later than a day ahead, the mark is
/// dated from the link, as it was, and a seen beside it is written
/// as that date, as it was. The day ahead keeps a mark laid by hand
/// far ahead from holding for good: where what is handed is no
/// later, it comes to be a day old ([`UNRECORDED_KEPT`]) within two
/// days of the marking that meets it.
///
/// KNOWN WRONG: a true mark that reads more than a day ahead, as
/// one does only under a clock more than a day back, handed a since
/// earlier than its own, as a sweep's clock is where no last link
/// is kept, is dated a day ahead of that clock, and once the clock
/// is put right it is let go early. The node does not read the
/// clock's step itself.
///
/// What the day costs: a since or a seen up to a day ahead stands,
/// whether a clock set back left it so, or one that ran ahead and
/// was put right, or a hand. While a since reads ahead its session
/// is counted where it was and holds no stub; while a seen reads
/// ahead nothing is added to the time its machine was seen gone,
/// so its lane and its names are held for that much longer.
pub const MARK_AHEAD: i64 = 24 * 60 * 60 * 1000;

/// Marks `fields`, what a carried presence says, out of reach since
/// `since` as seen at `seen`, by the caller's clock `at`, and says
/// whether it changed them ([`Store::mark_unreachable`]).
///
/// A since the presence says, no more than [`MARK_AHEAD`] past
/// `at`, is the mark's own and is left as it is. A seen beside it
/// is held to that bound where `seen` is given, and left as it is
/// where none is, as a link running apart from its node gives none
/// and leaves the seeing to the node. With no seen beside it, the
/// mark gains `seen` where one is given, no earlier than its since,
/// and is left where none is. Nothing else is changed: a mark that
/// stands whole is this run's or a killed run's, whose time down
/// counts as seen.
///
/// A since further ahead is dated anew: from `since` or from
/// [`MARK_AHEAD`] past `at`, whichever is later. A seen beside it
/// is written as that date, as one given is where it is no later,
/// since nothing was seen before the mark's own date.
///
/// With no since there is no mark of a store's, a seen alone being
/// what no store writes, since the two are written together. One
/// is made from `since` as given, with `seen` no earlier than it
/// where one is given and no seen where none is, and what earlier
/// runs saw (`unreachableSeenFor`) is taken away with the mark
/// that was none.
pub(crate) fn marks_out_of_reach(
    fields: &mut serde_json::Map<String, Value>,
    since: i64,
    seen: Option<i64>,
    at: i64,
) -> bool {
    let most = at.saturating_add(MARK_AHEAD);
    let laid = |word: &str| fields.get(word).and_then(Value::as_i64);
    let stood = (laid("unreachableSince"), laid("unreachableSeen"));
    let (since, seen) = match stood {
        (Some(stood), had) if stood <= most => {
            let held = if seen.is_some() {
                had.map(|had| had.min(most))
            } else {
                had
            };
            (stood, held.or(seen.map(|seen| seen.max(stood))))
        }
        (Some(_), had) => {
            let since = since.max(most);
            let beside = had.map(|_| since);
            (since, beside.or(seen.map(|seen| seen.max(since))))
        }
        (None, _) => {
            fields.remove("unreachableSeenFor");
            (since, seen.map(|seen| seen.max(since)))
        }
    };
    if (Some(since), seen) == stood {
        return false;
    }
    fields.insert("unreachableSince".to_owned(), Value::from(since));
    match seen {
        Some(seen) => fields.insert("unreachableSeen".to_owned(), Value::from(seen)),
        None => fields.remove("unreachableSeen"),
    };
    true
}

/// Marks every session `machine` carried here out of reach since `since`,
/// as this running node saw at `seen`, if it runs to see it: a link that
/// drops says nothing of whether they still run, so they stay until a link
/// to that machine comes back and says which do. `at` is the caller's
/// clock as it calls, which each mark already there is read against.
pub fn out_of_reach(store: &impl Store, machine: &str, since: i64, seen: Option<i64>, at: i64) {
    let _unwritten = out_of_reach_unwritten(store, machine, since, seen, at);
}

/// As [`out_of_reach`], answering whether the machine's record was
/// to be written and couldn't be, which is said. A reader of its
/// records after can't tell that from a mark written onto a record
/// unready already, which reads as it did too (council 000034: F1,
/// F8, F17, F21).
#[must_use]
pub fn out_of_reach_unwritten(
    store: &impl Store,
    machine: &str,
    since: i64,
    seen: Option<i64>,
    at: i64,
) -> bool {
    let mut unwritten = false;
    // What it said it is stays, as of when a link last carried it.
    // One said stopped stays so: a link dropping says nothing new of it.
    if let Some(mut said) = store.machines().into_iter().find(|one| one.name == machine)
        && said.state == Readiness::Ready
    {
        said.state = Readiness::Unreachable;
        // But the machines its links stood with, which it named as of
        // then: no link says them now, and they would read as
        // standing for as long as it stayed out of reach.
        said.stands.clear();
        if let Err(error) = store.put_machine(&said) {
            said!("couldn't mark {machine} out of reach: {error}");
            unwritten = true;
        }
    }
    for presence in store.presences() {
        if presence.elsewhere.as_deref() == Some(machine)
            && let Err(error) = store.mark_unreachable(&presence.session, machine, since, seen, at)
        {
            said!("couldn't mark {} out of reach: {error}", presence.session);
        }
    }
    unwritten
}

/// Puts `machine`'s record back as ready, where it reads out of reach, as
/// a link is let in with it: the link carries it whether or not its node
/// says what it is again. Rooms 4, 5 and 7 were linked on 2 December, a
/// line from each one's node heard, while they read out of reach for over
/// an hour, since their nodes had stopped measuring and so said nothing
/// of their machines over a new link. One that says what it is still
/// replaces the record as it always did. Until it does, for as long as
/// its node stays silent, the record says neither who works there nor
/// that it keeps the fence an arrival declares: what was said before
/// the link dropped may be another run's, and a link's end measuring
/// alone says neither, so a carry there is judged as to a node that
/// doesn't tell, and a session it would have taken stays where it
/// runs. The rest it said is kept, though as old: what it declares,
/// without which no carry lands there at all, and whether it fences
/// held starts, which an end measuring alone says by its build
/// whatever its node does.
///
/// It answers whether a word was dropped so, for the link to log once
/// it knows the node stays silent ([`unsaid_still`]): let in, a link
/// has yet to hear anything, and a node that runs says both again
/// within the moment, so a line said here was said of every link made
/// again (round 000057).
pub fn reached(store: &impl Store, machine: &str) -> Revived {
    let Some(mut said) = store.machines().into_iter().find(|one| one.name == machine) else {
        return Revived::Whole;
    };
    if said.state != Readiness::Unreachable {
        return Revived::Whole;
    }
    let told = said.attended != Attended::Untold || said.arrival_fence.is_as_declared();
    said.state = Readiness::Ready;
    said.attended = Attended::Untold;
    said.arrival_fence = ArrivalFence::Strict;
    // What it ran for the rooms beside it is its node's word alone
    // too, and counted from that node's start.
    said.beside = None;
    // So is which machine made it, which names it a room beside one
    // made by the same: a node that stays silent begins no lane, so
    // none is asked of it on a word from before its link dropped.
    said.made_by = None;
    // And the machines its own links stood with, as of its last word
    // before the drop: its link's end says them anew with its
    // machine, and until it does none is known to stand.
    said.stands.clear();
    match store.put_machine(&said) {
        Ok(()) if told => Revived::Unsaid,
        Ok(()) => Revived::Whole,
        Err(error) => {
            said!("couldn't mark {machine} reached: {error}");
            Revived::Whole
        }
    }
}

/// What [`reached`] made of a machine's record as its link was let in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[must_use]
pub enum Revived {
    /// Left with every word it said: it stood ready, had said neither
    /// word its node alone says, or isn't kept at all.
    #[default]
    Whole,
    /// Put back as ready with a word of its node's dropped, unsaid
    /// until that node says its machine again.
    Unsaid,
}

/// Logs that `machine`, put back as ready with a word of its node's
/// dropped ([`reached`]), still says neither, where it does: the
/// refusal a carry there then gets names only a node too old to say.
/// Asked at its link's first keep, a minute on, by when a node that
/// answered as the link opened has said its machine, or as the link
/// ends where that comes first.
pub fn unsaid_still(store: &impl Store, machine: &str) {
    let silent = store.machines().into_iter().any(|one| {
        one.name == machine
            && one.attended == Attended::Untold
            && !one.arrival_fence.is_as_declared()
    });
    if silent {
        said!(
            "{machine} is back in reach: who works there, and whether it keeps the fence an \
             arrival declares, go unsaid until its node says its machine again"
        );
    }
}

/// Marks `machine`'s link ended and its sessions out of reach as of `at`,
/// as this running node sees it, for a link the node ended before it
/// could mark itself left, so long as no other link holds `machine`'s
/// claim, whose link it is to mark, and `machine` still stands ready:
/// one out of reach, as a link ended between its dials leaves it, had
/// its ending marked as it dropped.
pub fn ended_unmarked(store: &impl Store, machine: &str, at: i64) {
    match store.claim(machine) {
        Ok(Some(_claim)) => {
            let stood = store
                .machines()
                .iter()
                .any(|one| one.name == machine && one.state == Readiness::Ready);
            if !stood {
                return;
            }
            if let Err(error) = store.mark_ended(machine, at) {
                said!("couldn't mark {machine}'s link ended: {error}");
            }
            out_of_reach(store, machine, at, Some(at), at);
        }
        Ok(None) => {}
        Err(error) => said!("couldn't claim {machine} to mark it out of reach: {error}"),
    }
}

/// When this store last stood linked with `machine`, if it ever did: the
/// link's mark ([`Store::linked_until`]), or when a link was last let in
/// where that is later. A new link keeps the mark where the last left
/// it, maybe days back, until its catch-up has stood, so the next link
/// reaches as far; a node stopped or killed before then would otherwise
/// read the machine as out of reach since those days.
pub fn last_linked(store: &impl Store, machine: &str) -> Option<i64> {
    let until = store.linked_until(machine);
    let admitted = store.admitted_at(machine);
    until.max(admitted)
}

/// Marks out of reach the sessions of every machine no link carries now,
/// as left behind by a link or node that ended without saying so, since
/// that machine was last linked, and seen so from `seen`, when this run of
/// the node began, or from the drop where that is later: it saw none of
/// the time it was down. A mark an earlier run left keeps what that run
/// saw, so a node restarted again and again doesn't see a machine gone
/// afresh each time. A machine whose claim fails is said and passed over
/// for the rest, and the first failure returned after them, naming its
/// machine; one a link claims is left to it, and said where it has marks,
/// since those then keep no sight of this run's.
pub fn out_of_reach_of_unclaimed(store: &impl Store, seen: i64) -> io::Result<()> {
    sweep_unclaimed(store, seen, |_, _| {})
}

/// [`out_of_reach_of_unclaimed`], handing each claim it made to `keep`
/// with its machine once that machine is marked, so whoever goes on to
/// change its marks needn't claim it again; dropped, it is let go.
fn sweep_unclaimed(
    store: &impl Store,
    seen: i64,
    mut keep: impl FnMut(String, Claim),
) -> io::Result<()> {
    let now = jiff::Timestamp::now().as_millisecond();
    let mut machines: Vec<String> = store
        .presences()
        .into_iter()
        .filter_map(|p| p.elsewhere)
        .chain(store.machines().into_iter().map(|one| one.name))
        .collect();
    machines.sort_unstable();
    machines.dedup();
    let marked: BTreeSet<String> = store
        .presences()
        .into_iter()
        .filter(|presence| presence.unreachable_since.is_some())
        .filter_map(|presence| presence.elsewhere)
        .collect();
    let mut failed = None;
    for machine in machines {
        match store.claim(&machine) {
            Ok(Some(claim)) => {
                let since = last_linked(store, &machine).unwrap_or(now);
                out_of_reach(store, &machine, since, Some(seen), now);
                keep(machine, claim);
            }
            Ok(None) if marked.contains(&machine) => {
                said!("left {machine}'s marks out of reach to the link that claims it");
            }
            Ok(None) => {}
            Err(error) => {
                said!("couldn't claim {machine} to mark it out of reach: {error}");
                failed.get_or_insert_with(|| {
                    io::Error::new(error.kind(), format!("couldn't claim {machine}: {error}"))
                });
            }
        }
    }
    failed.map_or(Ok(()), Err)
}

/// What a node that `began` this run does with its marks out of reach as
/// it stops at `at`: marks the sessions of every machine no link carries,
/// seen from when it began or the drop, whichever is later, as a link
/// running apart from the node leaves its drops unseen, then puts away
/// what this run saw of each, so the time it is down isn't counted as
/// seen. In that order, since a mark put away and then swept would be
/// seen at the next start from this run. The put-away runs whatever the
/// sweep returns, and a sweep that fails is said after it. A node killed
/// before it gets here leaves its marks as they stand.
///
/// Each machine the sweep claims stays claimed through its put-away.
/// Claimed again, its lock could still be held, by a link that claimed
/// it between, or by a child this node forked that has the lock's file
/// until it runs its program, and the sight would be left.
pub fn stop_seeing_out_of_reach(store: &impl Store, began: i64, at: i64) -> io::Result<()> {
    let mut held = BTreeMap::new();
    let swept = sweep_unclaimed(store, began, |machine, claim| {
        held.insert(machine, claim);
    });
    put_away_out_of_reach(store, at, &mut held);
    swept
}

/// Puts away what this run has seen of each session out of reach, as the
/// node stops at `at`, under its machine's claim, as every mark is made.
/// A machine a link running apart from the node claims is being carried,
/// so its marks are that link's to clear as it carries each session, and
/// are left; one that can't be claimed is left too. Either is said, since
/// a mark left so keeps this run's sight, and the time the node is down
/// then counts as seen. A machine already claimed in `held` is put away
/// under that claim, never claimed again.
fn put_away_out_of_reach(store: &impl Store, at: i64, held: &mut BTreeMap<String, Claim>) {
    let mut marked: Vec<(String, String)> = store
        .presences()
        .into_iter()
        .filter(|presence| presence.unreachable_since.is_some())
        .filter_map(|presence| Some((presence.elsewhere?, presence.session)))
        .collect();
    marked.sort_unstable();
    for each in marked.chunk_by(|one, other| one.0 == other.0) {
        let machine = &each[0].0;
        let claim = match held.remove(machine) {
            Some(claim) => Ok(Some(claim)),
            None => store.claim(machine),
        };
        match claim {
            Ok(Some(_claim)) => {
                for (_, session) in each {
                    if let Err(error) = store.put_away_unreachable(session, machine, at) {
                        said!("couldn't put away {session}'s time out of reach: {error}");
                    }
                }
            }
            Ok(None) => said!(
                "left {} of {machine}'s sessions out of reach to the link that claims it",
                each.len()
            ),
            Err(error) => {
                said!("couldn't claim {machine} to put its time out of reach away: {error}");
            }
        }
    }
}

#[cfg(test)]
mod tests;
