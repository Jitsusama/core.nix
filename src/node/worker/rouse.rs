//! A room's parked seat woken for a line that lands on its room.
//!
//! A seat that parks is gone until its hold's wake file is written
//! ([`super::stands`]). On a lasting machine the sender writes it, or
//! the link that carried the line in ([`crate::wake`]), each from the
//! park markers of its own account. On a room neither can: a seat's
//! marker is its own account's and names no wake, the folder of holds
//! is the node's alone, and a line a seat sends on its own room
//! passes no link. So the node, which reads every line that lands
//! here, wakes for it, and only where its sessions run as an account
//! of their own: on any other machine it wakes nothing, and the
//! sender and the link wake as before.
//!
//! A turn is judged as a worker's link judges one
//! ([`crate::wake::worker_gives_turn`]): a question or hold to the
//! seat's own address, or an answer to a line it sent. The hold woken
//! is the one the node's own mark names for that session
//! ([`stands::kept_for`]), its wake file the one the node makes for
//! that hold, so nothing a line or a presence says chooses the file
//! written.
//!
//! A seat may park before it took a line that landed a moment
//! earlier, and the node can't see what a seat took: its harness
//! hears a line, weighs it for some seconds, and only then holds it
//! as handed over, past which no park passes it. So a line that
//! gives a seat a turn is owed to it from when it landed, by this
//! node's own clock, until a judgement of the sessions begun
//! [`TAKEN_WITHIN`] after that still reads the seat running here;
//! where the seat parks with one owed, it is woken. At worst a seat
//! that took the line and parked sooner is started once for nothing.
//! A session read as ended is owed nothing, and one a reading of the
//! presences left out keeps what it is owed until one reads them all.
//!
//! The node wakes at most [`WAKES_A_MINUTE`] seats a minute, whoever
//! sent the lines, the seat owed longest first: a link counts a
//! minute's wakes for each far machine, but a node can't say which
//! link a line came by as it lands. A wake past the count is owed,
//! and made as the count next allows with no new line. A seat woken
//! stays read as parked while its holder waits its turn to start it,
//! so a further line for it in that time is settled as the first
//! was, with no second wake counted ([`WOKEN_FOR`]), until its hold's
//! record says parked no more or the node keeps a new park of it.
//!
//! A line that lands is only queued on the node's own thread. Each
//! look at what is owed reads the folder of holds and the store, so
//! it is made away from that thread, by a judgement of the sessions
//! or by a look of its own ([`Shared::look_apart`]).
//!
//! What was settled, each seat's line that woke it or that it was
//! read running long enough after, is kept beside the holds with a
//! floor: this node's own clock as it last looked, held back to the
//! oldest line still owed. A node started again judges only the lines
//! whose ids say they were sent no more than [`SENT_BEFORE`] before
//! that floor and no more than [`AHEAD_MOST`] after its own clock,
//! and those against what was settled, so it wakes for what landed
//! while none ran and for nothing the one before it settled, however
//! many lines its store holds. A line its watch lost while it ran is
//! judged whenever it was sent, since no node judged it. A seat
//! that ran across the start reads as ended until it presents to
//! this node, so until [`READ_FOR`] after a node has read the lines
//! its store held as it started each line it holds, read then or
//! landed since, stays to be judged, is owed a seat from when the
//! seat is first read, and holds the floor back no further than
//! where the node before left it; past that each is a line as any
//! other.
//!
//! A judgement of the sessions says whether it read every presence
//! while it still holds the sessions it set, and a look takes that
//! word and those sessions under one hold of them: a look that went
//! by a whole reading's word and a short one's sessions would read
//! a seat left out as gone, and drop what it is owed.

mod record;
mod wakes;

use std::cell::OnceCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::{Mutex, MutexGuard, PoisonError, TryLockError};
use std::time::Duration;

use serde_json::Value;
use tokio::time::Instant;

use record::Record;

use super::super::Shared;
use super::stands;
use crate::record::{Intent, Message, Session, State};
use crate::store::folders::sent_at;
use crate::store::{Reading, Store};
use crate::wake::Parked;

/// The most seats a node wakes in a minute for lines that land.
pub(in crate::node) const WAKES_A_MINUTE: usize = crate::wake::WORKER_WAKES;

/// How long a wake counts against [`WAKES_A_MINUTE`].
const COUNTED_FOR: Duration = Duration::from_secs(60);

/// How long after a line landed a seat must still be read running
/// for the line to count as taken: its harness weighs a line it
/// heard for some seconds before it holds it as handed over, and
/// the rest is room for a seat slow to hear it.
const TAKEN_WITHIN: Duration = Duration::from_secs(30);

/// How long a seat woken counts as being started, while its hold's
/// record still says parked and the node kept no new park of it:
/// its holder took the wake and waits its turn to start it.
const WOKEN_FOR: Duration = Duration::from_secs(300);

/// The most lines kept as owed to one seat, the newest: one owed
/// wakes it as well as many, and the newest is the last it can have
/// parked without taking.
const OWED_MOST: usize = 64;

/// The most lines kept to judge again, the last sent: every line in
/// a node's first minutes ([`READ_FOR`]), and after them each kept
/// while readings of the presences come up short or that landed
/// since the last judgement began. That ones sent before them were
/// let go is said once, with how many went then.
const PENDING_MOST: usize = 256;

/// How long after a node has read the lines its store held as it
/// started each line it holds stays to be judged, one it read then
/// and one that landed before or since alike: a seat that ran
/// across that start reads as ended until it presents to this node,
/// which it can't before those lines are read, and a line is judged
/// against it only then.
const READ_FOR: Duration = Duration::from_secs(300);

/// How long before the floor a line a node reads among those its
/// store holds may have been sent and still be judged, in
/// milliseconds: room for a clock that runs behind this one, and for
/// a line long on its way that landed as the node before ended.
const SENT_BEFORE: i64 = 600_000;

/// How far after this node's clock a line it reads among those its
/// store holds may say it was sent and still be judged as it
/// starts, in milliseconds: what a line said here, or laid in a
/// closed folder, may be stamped ahead by. One stamped further
/// ahead would be sent after every floor to come.
const AHEAD_MOST: i64 = 60_000;

/// The furthest back a line still owed holds the floor, in
/// milliseconds, so one that is never settled holds it for an hour
/// and no longer.
const HELD_BACK_MOST: i64 = 3_600_000;

/// A line that landed here and may give a seat a turn, yet to be
/// judged against the sessions.
pub(in crate::node) struct Landed {
    id: String,
    at: Instant,
    /// When its id says it was sent, in milliseconds, or when it
    /// landed where it says no time.
    sent: i64,
    /// The addresses it went to, lower case.
    to: Vec<String>,
    re: Option<String>,
    /// The seats it was judged against, each as it stood then
    /// ([`Seat::key`]), so a look that judges it again, against a
    /// seat the one before didn't hold, judges it against none twice.
    judged: Vec<String>,
}

/// A session of this machine's, as a line is judged against it.
struct Seat {
    session: String,
    addresses: Vec<String>,
    groups: Vec<String>,
    /// Whether its process runs, in a turn or waiting for one.
    runs: bool,
    /// Whether its last word was that it parked, not that it ended.
    parked: bool,
    /// Its session and what it goes by, which a line is judged
    /// against once: a seat that takes up another address is judged
    /// again.
    key: String,
}

impl Seat {
    fn of(session: &Session) -> Self {
        let said = &session.presence;
        let mut addresses = crate::forage::addresses(said.get("addresses").unwrap_or(&Value::Null));
        if !addresses.contains(&session.address) {
            addresses.push(session.address.clone());
        }
        let groups: Vec<String> = (said.get("groups").and_then(Value::as_array).into_iter())
            .flatten()
            .filter_map(|group| group.as_str().map(str::to_owned))
            .collect();
        let parked = said.get("state").and_then(Value::as_str) == Some("parked");
        let key = [session.id.as_str(), &addresses.join(","), &groups.join(",")].join(" ");
        Self {
            key,
            session: session.id.clone(),
            addresses,
            groups,
            runs: matches!(session.state, State::Busy | State::Idle),
            parked: parked && said.get("ended").is_none_or(Value::is_null),
        }
    }

    fn goes_by(&self, address: &str) -> bool {
        (self.addresses.iter()).any(|own| own.eq_ignore_ascii_case(address))
    }
}

/// A line a seat is owed: when it landed here, and when its id says
/// it was sent.
struct Owed {
    id: String,
    at: Instant,
    sent: i64,
}

/// What a seat is owed: its lines, oldest first and never none, and
/// when the first landed of those it has been owed without a break,
/// which is its place among the seats to wake whatever lines were
/// let go since.
struct Owing {
    since: Instant,
    lines: VecDeque<Owed>,
}

/// A seat woken: the wake file written for it, when the look that
/// woke it began, and when it was noted woken.
struct Woken {
    wake: String,
    at: Instant,
    noted: Instant,
}

/// How waking one seat went.
enum Woke {
    /// It is woken, or being started already.
    Now,
    /// It waits on the minute's count.
    Left,
    /// Its wake file couldn't be written.
    Unwritten,
}

/// How a node last judged its sessions.
#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Judged {
    /// Not since this node started: a line is judged against none
    /// before.
    #[default]
    Never,
    /// From a reading that held every presence.
    Whole,
    /// From a reading of the presences that came up short, so a
    /// session it holds none of may stand all the same.
    Short,
}

/// What the log was last told, each said once until it mends.
#[derive(Default)]
struct Told {
    /// Whether the log said seats were left past the count.
    left: bool,
    /// The sessions the log said a wake couldn't be written for.
    unwoken: HashSet<String>,
    /// Whether the log said the record couldn't be written.
    unkept: bool,
    /// Whether the log said lines were let go past the most kept to
    /// judge again.
    let_go: bool,
}

/// What a node keeps toward waking its parked seats, which a look
/// holds for as long as it lasts.
#[derive(Default)]
struct Kept {
    /// How the sessions were last judged.
    judged: Judged,
    /// Whether the lines the store held as this node started were
    /// read: the floor stays where the node before left it until
    /// they are.
    read: bool,
    /// Where the node before left the floor, once those lines are
    /// read: no line yet to be judged holds it further back while a
    /// seat that ran across this node's start may yet present.
    started_from: Option<i64>,
    /// When the time ends in which a seat that ran across this
    /// node's start may yet present: [`READ_FOR`] after those lines
    /// were read, and not before they are.
    early_until: Option<Instant>,
    /// The lines to judge again: against a session a short reading
    /// left out, one written since the last judgement began, or one
    /// that ran across this node's start.
    pending: Vec<Landed>,
    /// When the last judgement of the sessions began: a line that
    /// landed since is judged again once one that began after it
    /// ends, since a session written since isn't among the seats.
    began: Option<Instant>,
    /// Each session's lines that give it a turn and that nothing has
    /// shown it took.
    owed: HashMap<String, Owing>,
    /// When each seat woken in the last minute was.
    woke: VecDeque<Instant>,
    /// Each session woken that may still be waiting to start.
    woken: HashMap<String, Woken>,
    /// What is kept beside the holds, read once from its file.
    record: Option<Record>,
    /// What the log was last told.
    told: Told,
}

/// What a node keeps toward waking its parked seats, one for a node:
/// the lines that landed, which its own thread only adds to, apart
/// from what a look holds.
#[derive(Default)]
pub(in crate::node) struct Rousing {
    landed: Mutex<Vec<Landed>>,
    /// The sessions whose park the node kept anew since a look, each
    /// with when its mark was about to be made.
    parked: Mutex<Vec<(String, Instant)>>,
    /// The judgement of the sessions that ended since a look: when
    /// it began, and whether it read every presence.
    judged: Mutex<Option<(Instant, bool)>>,
    kept: Mutex<Kept>,
    /// Whether a look of its own runs, and whether one more was
    /// asked for while it did.
    looks: super::super::Reads,
    /// Whether a task waits to look as the count next allows a wake;
    /// it clears this before it asks the look, so a later wait arms
    /// another. Kept apart from what a look holds, since that task
    /// runs on the node's own thread and must wait on no look.
    timed: AtomicBool,
}

/// What `lock` guards: each change under it is whole.
fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Rousing {
    /// Whether a look of the node's own runs or is asked for.
    #[cfg(test)]
    pub(in crate::node) fn looks(&self) -> bool {
        self.looks.asked().running
    }

    /// Holds the word of the judgement that last ended, as one
    /// that is saying it does, until what this answers is dropped.
    #[cfg(test)]
    pub(in crate::node) fn hold_judged(&self) -> MutexGuard<'_, Option<(Instant, bool)>> {
        held(&self.judged)
    }
}

fn now_ms() -> i64 {
    jiff::Timestamp::now().as_millisecond()
}

impl Kept {
    fn record(&mut self, held: &Path) -> &mut Record {
        (self.record).get_or_insert_with(|| Record::read(held, now_ms()))
    }

    /// Owes `session` the `line`: the newest [`OWED_MOST`] are kept,
    /// so the line it parks without taking is never the one let go.
    /// One let go is settled, since the seat is woken for a newer
    /// one and a node started after would else owe it again; and it
    /// moves the seat no further back among those to wake.
    fn owe(&mut self, held: &Path, session: &str, line: &Landed, at: Instant) {
        let owing = self
            .owed
            .entry(session.to_owned())
            .or_insert_with(|| Owing {
                since: at,
                lines: VecDeque::new(),
            });
        if owing.lines.iter().any(|one| one.id == line.id) {
            return;
        }
        let let_go = (owing.lines.len() == OWED_MOST)
            .then(|| owing.lines.pop_front())
            .flatten();
        owing.lines.push_back(Owed {
            id: line.id.clone(),
            at,
            sent: line.sent,
        });
        if let Some(let_go) = let_go {
            self.record(held).settle(session, &let_go.id);
        }
    }

    /// Settles what `session` is owed: nothing wakes it for those
    /// lines again, here or in a node started after.
    fn settle(&mut self, held: &Path, session: &str) {
        let lines = self.owed.remove(session).map(|owing| owing.lines);
        let record = self.record(held);
        for line in lines.unwrap_or_default() {
            record.settle(session, &line.id);
        }
    }

    /// Settles each line `session` is owed that landed
    /// [`TAKEN_WITHIN`] or more before `began`, when a judgement
    /// that read it running did: it holds such a line as handed
    /// over, and no park passes it.
    fn settle_taken(&mut self, held: &Path, session: &str, began: Instant) {
        let Some(Owing { since, lines }) = self.owed.remove(session) else {
            return;
        };
        let (taken, lines): (VecDeque<_>, VecDeque<_>) =
            (lines.into_iter()).partition(|line| line.at + TAKEN_WITHIN <= began);
        if !lines.is_empty() {
            let owing = Owing { since, lines };
            self.owed.insert(session.to_owned(), owing);
        }
        let record = self.record(held);
        for line in taken {
            record.settle(session, &line.id);
        }
    }

    /// Whether one more seat may be woken at `now`, counted if so.
    fn allows(&mut self, now: Instant) -> bool {
        while (self.woke.front()).is_some_and(|woke| now.duration_since(*woke) >= COUNTED_FOR) {
            self.woke.pop_front();
        }
        let allowed = self.woke.len() < WAKES_A_MINUTE;
        if allowed {
            self.woke.push_back(now);
        }
        allowed
    }

    /// The floor to keep at `now`, in milliseconds: where the node
    /// before left it until the lines the store held at this start
    /// were read, then now, held back to the oldest line still owed
    /// or yet to be judged, by [`HELD_BACK_MOST`] at most. While
    /// `early`, a line yet to be judged holds it back no further
    /// than where the node before left it, and as far as that
    /// however long ago it is, since those minutes bound it as the
    /// hour bounds the rest: each is kept for a seat that may yet
    /// present, so a node started in that time must read it again,
    /// and it does, reading as far back as this one did, after a
    /// stop of any length. Held back to the line itself, each start
    /// in that time
    /// would read [`SENT_BEFORE`] further back than the last; held
    /// back by none, a second start would pass over a line that
    /// landed more than [`SENT_BEFORE`] before it while no node ran.
    /// A line sent before that floor that this node took all the
    /// same, long on its way or lost by its watch, is so passed
    /// over by a node started in that time.
    fn floor(&mut self, held: &Path, now: i64, early: bool) -> i64 {
        if !self.read {
            return self.record(held).floor;
        }
        let owed = (self.owed.values())
            .flat_map(|owing| &owing.lines)
            .map(|line| line.sent);
        let pending = self.pending.iter().map(|line| line.sent).min();
        let within = |oldest: Option<i64>| {
            let oldest = oldest.unwrap_or(now);
            oldest.min(now).max(now - HELD_BACK_MOST)
        };
        match (self.started_from.filter(|_| early), pending) {
            (Some(from), Some(pending)) => within(owed.min()).min(pending.max(from)),
            _ => within(owed.chain(pending).min()),
        }
    }
}

impl<S: Store> Shared<S> {
    /// What `line`, landing here at `now`, is kept as until it is
    /// judged against this machine's sessions: none where this
    /// node's sessions run as its own account, since it wakes none
    /// then, or the line could give no session a turn as a worker's
    /// link judges one, being no question, hold or answer.
    pub(in crate::node) fn landed(&self, line: &Message, now: Instant) -> Option<Landed> {
        let shaped =
            matches!(line.intent, Some(Intent::Question | Intent::Hold)) || line.re.is_some();
        (self.starts_apart && shaped).then(|| Landed {
            id: line.id.clone(),
            at: now,
            sent: sent_at(&line.id).unwrap_or_else(now_ms),
            to: (line.groups.iter())
                .filter_map(|group| group.as_str().strip_prefix("peer."))
                .map(str::to_owned)
                .collect(),
            re: line.re.clone(),
            judged: Vec::new(),
        })
    }

    /// Takes `landed`, a line the node now holds, on the node's own
    /// thread: it is queued, and a look is asked away from that
    /// thread, which wakes each parked seat it gives a turn
    /// ([`Self::rouse`]).
    pub(in crate::node) fn rouse_landed(&self, landed: Option<Landed>) {
        if let Some(landed) = landed {
            held(&self.rousing.landed).push(landed);
            self.look_apart();
        }
    }

    /// Takes `landed`, the lines the node read among those its
    /// store holds, away from its own thread. As it starts, only
    /// those sent no more than [`SENT_BEFORE`] before the floor,
    /// since the node before judged every older one that had landed,
    /// and no more than [`AHEAD_MOST`] after now, since one stamped
    /// further ahead would pass that floor at every start for good.
    /// Where no node before left a floor, none of the first it reads
    /// is taken: a store holds every line its room ever took, and
    /// nothing says which of them a node of a build before this one
    /// settled. Read again after its watch lost some, each is one
    /// that landed while this node ran and no node judged, so all
    /// are taken, whenever they were sent.
    pub(in crate::node) fn rouse_read(&self, mut landed: Vec<Landed>) {
        if !self.starts_apart {
            return;
        }
        {
            let mut kept = held(&self.rousing.kept);
            if !std::mem::replace(&mut kept.read, true) {
                let now = now_ms();
                // No seat that ran across this node's start can
                // have presented before now: no client is taken
                // until these lines are read.
                kept.early_until = Some(Instant::now() + READ_FOR);
                let from = kept.record(&self.held).floor;
                kept.started_from = Some(from);
                let record = kept.record(&self.held);
                let since = record.floor.saturating_sub(SENT_BEFORE);
                let (first, read) = (std::mem::take(&mut record.first), landed.len());
                landed.retain(|line| !first && line.sent >= since);
                if first && read > 0 {
                    said!(
                        "no node before this one left what it settled beside its holds, so \
                         this one wakes no seat for the {read} lines its store held as it \
                         started"
                    );
                }
                let sent = landed.len();
                landed.retain(|line| line.sent <= now.saturating_add(AHEAD_MOST));
                if landed.len() < sent {
                    said!(
                        "{} lines the store held as this node started say they were sent \
                         more than a minute after now, so it wakes no seat for them",
                        sent - landed.len()
                    );
                }
            }
            held(&self.rousing.landed).extend(landed);
        }
        self.look_apart();
    }

    /// Takes it that the node now keeps a park of `session` whose
    /// mark it began to make anew at `marked`: a seat woken before
    /// then is being started no more, and one that parked with a
    /// line owed it is woken by a look asked now, not at the next
    /// judgement of the sessions.
    pub(in crate::node) fn rouse_parked(&self, session: &str, marked: Instant) {
        if self.starts_apart {
            held(&self.rousing.parked).push((session.to_owned(), marked));
            self.look_apart();
        }
    }

    /// Says the word of a judgement of the sessions that began at
    /// `began` and read `reading`: whether it read every presence.
    /// Its caller still holds the sessions it set, and a look takes
    /// this word and those sessions under one hold of them
    /// ([`Self::look_owed`]), so no look pairs one judgement's word
    /// with another's sessions.
    pub(in crate::node) fn rouse_judging(&self, began: Instant, reading: &Reading) {
        if self.starts_apart {
            *held(&self.rousing.judged) = Some((began, stands::read_all(reading)));
        }
    }

    /// Takes it that a judgement of the sessions has ended, its
    /// word said ([`Self::rouse_judging`]), and looks at what its
    /// seats are owed by it ([`Self::look_owed`]): here, unless a look
    /// runs, which is asked for one more that takes it, so no
    /// judgement waits out a look's reads before it is told as
    /// ended.
    pub(in crate::node) fn rouse_judged(&self) {
        if !self.starts_apart {
            return;
        }
        match self.rousing.kept.try_lock() {
            Ok(mut kept) => self.look_owed(&mut kept, Instant::now()),
            Err(TryLockError::Poisoned(kept)) => {
                self.look_owed(&mut kept.into_inner(), Instant::now());
            }
            Err(TryLockError::WouldBlock) => self.look_apart(),
        }
    }

    /// Looks at what its seats are owed ([`Self::rouse`]) away from
    /// the thread that asks: one look runs at a time, and any number
    /// asked while it does become one more after it. Where no
    /// runtime runs to make it apart, it is made here.
    pub(in crate::node) fn look_apart(&self) {
        if !self.starts_apart {
            return;
        }
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return self.rouse(Instant::now());
        };
        if !self.rousing.looks.begin() {
            return;
        }
        let shared = self.clone();
        runtime.spawn_blocking(move || {
            // Ended where it panics too, so the next ask looks again.
            let looking = super::super::Reading(&shared.rousing.looks);
            loop {
                shared.rouse(Instant::now());
                if !looking.0.again() {
                    break;
                }
            }
        });
    }

    /// Looks, at `now`, at what its seats are owed ([`Self::look_owed`]),
    /// waiting for a look that runs. It reads the folder of holds
    /// and the store, so no caller is the node's own thread. A node
    /// whose sessions run as its own account looks at nothing and
    /// keeps nothing.
    pub(in crate::node) fn rouse(&self, now: Instant) {
        if self.starts_apart {
            self.look_owed(&mut held(&self.rousing.kept), now);
        }
    }

    /// Looks, at `now`, at what its seats are owed: judges each line
    /// that landed against the sessions of this machine, settles
    /// what a seat ran on long enough to take, where a judgement of
    /// the sessions ended since the last look, and wakes each parked
    /// seat still owed one, as far as the minute's count allows.
    fn look_owed(&self, kept: &mut Kept, now: Instant) {
        // Until the lines its store held at its start are read, and
        // then for as long as a seat that ran across that start may
        // take to present again.
        let early = kept.early_until.is_none_or(|until| now < until);
        for (session, marked) in held(&self.rousing.parked).drain(..) {
            // One woken since its mark was begun was woken from this
            // very park, by a look that ran before the node's thread
            // told of it, and is being started still.
            if (kept.woken.get(&session)).is_some_and(|woken| woken.noted <= marked) {
                kept.woken.remove(&session);
            }
        }
        // The word of the judgement that last ended and the
        // sessions it set, under one hold of them: a judgement
        // says its word before it lets them go.
        let (judged, seats) = {
            let inner = self.lock();
            let judged = held(&self.rousing.judged).take();
            let seats: Vec<Seat> = (inner.state.each_session())
                .filter(|session| session.machine == self.machine)
                .map(Seat::of)
                .collect();
            (judged, seats)
        };
        if let Some((began, whole)) = judged {
            kept.judged = if whole { Judged::Whole } else { Judged::Short };
            kept.began = Some(began);
        }
        if kept.judged == Judged::Never {
            return;
        }
        let mut landed = std::mem::take(&mut kept.pending);
        landed.append(&mut held(&self.rousing.landed));
        self.owe(kept, &mut landed, &seats, early.then_some(now));
        // Judged again at a later look: each that a short reading
        // may have left a seat out for, each that landed since
        // the last judgement began, which a session written since
        // is no seat for yet, and every one while a seat that ran
        // across this node's start may yet present.
        let (short, began) = (kept.judged == Judged::Short, kept.began);
        landed.retain(|line| early || short || began.is_none_or(|began| line.at > began));
        let over = landed.len().saturating_sub(PENDING_MOST);
        if over > 0 {
            // The first sent go, wherever each stood: one read of
            // the store as this node started lands behind those
            // that landed while it was read.
            landed.sort_by_key(|line| line.sent);
        }
        kept.pending = landed.split_off(over);
        if over > 0 && !std::mem::replace(&mut kept.told.let_go, true) {
            said!(
                "let {over} lines go that were yet to be judged against a seat, the first \
                 sent of more than the {PENDING_MOST} this node keeps for that, so a seat \
                 one was for and no judgement had read isn't woken for it; it says so this \
                 once, however many more go"
            );
        }
        if let Some((began, _)) = judged {
            for seat in seats.iter().filter(|seat| seat.runs) {
                kept.settle_taken(&self.held, &seat.session, began);
            }
        }
        // A session read as ended is owed nothing, and one with no
        // presence here is no seat to wake, unless the reading that
        // holds none of it came up short.
        let short = kept.judged == Judged::Short;
        kept.owed.retain(|session, _| {
            let seat = seats.iter().find(|seat| seat.session == *session);
            seat.map_or(short, |seat| seat.runs || seat.parked)
        });
        let left = self.wake_owed(kept, now);
        self.say_left(kept, left);
        self.keep_settled(kept, early);
    }

    /// Keeps each of `landed` as owed to each of `seats` it gives a
    /// turn, one that runs or parked: its body, and the line it
    /// answers, are read once and only for a seat it names or
    /// answers. Each line notes the seats it was judged against, so
    /// a later look judges it against the rest and no seat twice.
    /// Each is owed from when it landed, or from `early`, when this
    /// look began, where a seat that ran across this node's start
    /// may yet present: such a seat's harness can first have heard
    /// a line once the seat presented here. Nothing tells such a
    /// seat from one here all along that a short reading left out,
    /// so in that time each seat first judged against a line is
    /// owed it from the look, and one that took the line before may
    /// be started once for nothing.
    fn owe(&self, kept: &mut Kept, landed: &mut [Landed], seats: &[Seat], early: Option<Instant>) {
        for line in landed {
            let (re, answered, body) = (line.re.clone(), OnceCell::new(), OnceCell::new());
            let earlier = |id: &str| {
                if re.as_deref() == Some(id) {
                    answered.get_or_init(|| self.store.message(id)).clone()
                } else {
                    self.store.message(id)
                }
            };
            for seat in seats.iter().filter(|seat| seat.runs || seat.parked) {
                if line.judged.contains(&seat.key) {
                    continue;
                }
                line.judged.push(seat.key.clone());
                let answers = || {
                    let answered = re.as_deref().and_then(earlier)?;
                    Some(seat.goes_by(answered.get("from")?.as_str()?))
                };
                let named = line.to.iter().any(|to| seat.goes_by(to));
                if !named && answers() != Some(true) {
                    continue;
                }
                let Some(body) = body.get_or_init(|| self.store.message(&line.id)) else {
                    break;
                };
                let as_parked = Parked {
                    session: seat.session.clone(),
                    addresses: seat.addresses.clone(),
                    wake: std::path::PathBuf::new(),
                };
                let gives = crate::wake::worker_gives_turn(body, &as_parked, &seat.groups, earlier);
                if gives && !kept.record(&self.held).knows(&seat.session, &line.id) {
                    let at = early.unwrap_or(line.at);
                    kept.owe(&self.held, &seat.session, line, at);
                }
            }
        }
    }

    /// Keeps beside the holds what this look settled and its floor,
    /// in one write; that it couldn't is said once until it can.
    /// While `early`, a line yet to be judged holds that floor
    /// back no further than where the node before left it
    /// ([`Kept::floor`]).
    fn keep_settled(&self, kept: &mut Kept, early: bool) {
        let floor = kept.floor(&self.held, now_ms(), early);
        match kept.record(&self.held).keep(&self.held, floor) {
            Ok(()) => kept.told.unkept = false,
            Err(error) => {
                if !std::mem::replace(&mut kept.told.unkept, true) {
                    said!(
                        "what this node settled for its seats isn't kept beside its holds, \
                         so a node started after may wake a seat for a line again: {error}"
                    );
                }
            }
        }
    }
}
