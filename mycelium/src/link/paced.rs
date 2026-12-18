//! What of a living session's presence a far end reads, so that a link
//! sends one again soon only when that moves: no oftener than every ten
//! seconds, the latest body going when the time comes. A change of only
//! what no far end reads goes too, but no oftener than every minute, so
//! a far session's `at`, which readers there judge it heard by, lags by
//! at most about a minute. A worker's link sends such a change no oftener
//! than every ten minutes, and a worker's node reads a far `at` older
//! by that wherever it reads one. As it judges whom a line that
//! landed wakes, a session out of reach is read as having left a name
//! to one that ended later, and the words of two that ended are
//! ordered by it, an end said from a machine since out of reach among
//! them. PROTOCOL.md says both, and the ten minutes among the first's
//! known wrongs: no margin is kept for them. The second orders by the
//! `at` a presence said as it said its end, which goes within the
//! pace, so the ten minutes reach it only where a session writes its
//! `at` anew after that. As any node does, a worker's reads a far `at`
//! too in telling a lane lost from one that went on, in how long an
//! end it keeps may be a leaving, and as when a lane went idle that
//! says no other mark; it dates by it, at its first look, a going
//! from before that look, tells of none it dates over a day back,
//! and of one it dates ahead of its own clock only once that clock
//! is ten minutes past the date; it says a session elsewhere runs
//! or is parked only where its `at` is no older than this machine's
//! boot, where the machine says when it booted; and it dates and
//! orders the node's records and health's count of presences left
//! saying they run, which no launcher reads. Each takes the far
//! machine's word for the time. So does a worker's link to a
//! sibling it links, and to either what a session's step, what it
//! has used, the lines it pins, the footer it says, but of a session
//! a viewer there shows ([`Pacing::watches`]), and what it waits
//! on say is unread as its `at` is ([`WORKER_UNREAD`]): on 7 December
//! 2026 a room where nobody
//! worked had 198 of its 460 presence files written whole in 24
//! seconds, about 150 of them for a step, a clock and a usage alone.
//! So a lease that moved may stand there beside an older step, until
//! something else the session says moves.
//!
//! To an end that is no worker, the same words of a held session no
//! terminal is joined to are unread as its `at` is, so they lag by
//! at most about a minute ([`ReadAs::Unjoined`]): nobody shows it,
//! and each machine that links this one pays to hear every step.
//! Its holder's count says so, as this end last read it; a count
//! of none alone does, never a holder that says no count. What it
//! waits on is read whole there, and a terminal that joins moves
//! the count, which goes at once with all that was held back. The
//! model calls its load counts are unread with them ([`CALLS`]),
//! since one is counted as often as a step moves; what the load
//! says it was handed is read, which a far sender weighs a line by.
//!
//! Where that end says which sessions its viewers show
//! ([`Pacing::says_its_view`]), one it names is shown there and is
//! read as a joined one is. One it leaves unnamed is shown nowhere,
//! and what moved of it that nobody reads goes as to a worker, each
//! ten minutes: the far machine pays for every file it is told, and
//! a minute between spares it only about half. Its `at` lags there
//! as at a worker, and that end's node reads it older by that. A
//! session newly named goes as its own pace allows, so a view that
//! opens onto many sends no burst. An end that never said its view
//! keeps the minute, as does one whose last frame ran past the
//! bound: that is dropped whole, so what it shows is not known.
//!
//! A presence is written each time anything in it moves, and most moves
//! are of fields that tick as a session works. Each far reader of another
//! machine's presences decided what is left out of the comparison:
//!
//! - `owner` goes unread, since a far end's store takes it out of each
//!   presence a link writes and puts its machine there instead.
//! - `at` goes unread as a reason to send soon: the node's records and
//!   the launcher take it as when a far session was last heard, which a
//!   minute's lag leaves true enough, and the harness reads it only of
//!   presences with an owner, which far ones lack, and of a starting
//!   session's own last presence, which it takes as its restart within
//!   ten minutes. A node's own store may leave the `at` in a session's
//!   file up to five minutes behind the one it reads out (its
//!   `TICKS_FOR`), which the harness's reading of a restart meets, and
//!   the node's own next run until each machine says its sessions
//!   again. A worker's node reads it too, as said above, older by
//!   the ten minutes and by the five more where it ended holding one
//!   unwritten, each on top of what the far session's own clock
//!   says: nothing holds an `at` to the clock of the node that reads
//!   it. It goes in
//!   each body sent, and at least each minute while it moves, or each
//!   ten minutes to a worker.
//! - Of `usage`, only what the launcher's lists read is compared, as the
//!   networks' `kept::PRESENCE` names it, so a field they come to read is
//!   compared too; the harness reads only its own session's usage.
//! - What a session says under the link's own fields, which never goes.
//!
//! Every other field is read somewhere far, and so is compared: mesh
//! routing reads `addresses`, `groups` and `stops`; the node's session
//! records read `title`, `worksOn`, `state`, `busy`, `step`, `since`,
//! `quest`, `owns`, `wants`, `landings`, `doing`, `events`, `hosted` and
//! `orchestratedBy`; the launcher's lists read `cwd`, `paused`,
//! `questInfo`, `repo`, `shares`, `subjects` and `trees`; carries read
//! `driven`; placement reads `fence`; wakes read `wake`; and the harness's
//! peer list reads `stepDetail` and the rest. A field no reader is known
//! to leave unread is compared, so a new one still goes. What messages
//! are routed by, wakes read, and the fence and quest far authorisation
//! reads go at once rather than on the pace, as leases, the holder and
//! the starter do, since a far end holds back a message from a link by
//! where its peers live, and a narrowed fence must not wait. At once
//! is as the link is told: the store hands a change of presence on by
//! its half-second beat (`store::PRESENCE_BEAT`), a fence's among them.
//!
//! The first change a far end reads after a send that moved the leases
//! goes at once too. A lease may go with the word said before it: the
//! session took it before writing its word, or the leases were read
//! before a kept reading of presence saw the word. The far end then
//! holds the new lease beside the old word, which must not stand for a
//! whole pace.
//!
//! The frames a session's presence goes as are built here too, from
//! what a link last said of it: [`Said::presence`] says a body whole
//! and [`Said::patch`] what moved of one, each beside the leases,
//! holder, starter, holds before and return that were said with it.
//! What its machine's node says a session is stuck on goes beside a
//! whole body alone, as it comes, moves or is taken back, when the
//! session's pace allows: at once where the link has said nothing of
//! it for [`PACE`], as of one stuck, and never twice inside it, so a
//! word that flaps sends no presence whole more often
//! ([`crate::link::presence::told::stuck`]).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, LazyLock};

use serde_json::Value;
use tokio::time::{Duration, Instant};

use crate::link::Frame;
use crate::link::presence::told::made_once::MadeOnce;
use crate::link::presence::told::patch::Moved;
use crate::mesh;
use crate::networks::kept::{self, Kept};
use crate::record::Returning;
use crate::store::Store;
use crate::wire::{Returned, StartedOn, StartedOnSaid};

/// The least time between two sends of one session's presence over a
/// link, when what a far end reads of it has moved.
pub const PACE: Duration = Duration::from_secs(10);

/// The least time between two sends of one session's presence over a
/// link, when only what no far end reads has moved, so its `at` there
/// lags by at most about this.
pub const REFRESH: Duration = Duration::from_secs(60);

/// [`REFRESH`] over a link to a worker, so a far `at` there lags by at
/// most about this, and what that machine's node reads by one (the
/// module's note, above) it reads older by that much more.
pub const WORKER_REFRESH: Duration = Duration::from_secs(10 * 60);

/// The fields of a presence no far reader takes as news.
const UNREAD: [&str; 4] = ["at", "owner", mesh::HELD_AS, mesh::STARTED_BY_AS];

/// How an end reads a session's presence ([`read`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadAs {
    /// All of it but what no far reader takes as news.
    Whole,
    /// As of a held session no terminal is joined to, by an end
    /// that is no worker: without the words it says for a viewer
    /// to draw, which nobody there is shown, and without the model
    /// calls its load counts, which move as often.
    Unjoined,
    /// As an end told as a worker is reads it: without those
    /// words, and of what it waits on only whether there is any.
    Worker,
}

/// The fields of a presence that tick as its session works and
/// whose words nothing on a worker acts on, beside [`UNREAD`]: what
/// it does this moment, what it has used, the lines it pins above
/// its window, and its footer, the status line it says in parts for
/// a viewer to draw, which moves as its step does and no worker
/// draws but of a session a viewer there shows, whose footer is
/// read as said ([`Pacing::watches`]); and what it says of the code
/// it runs, which
/// every session of a machine moves at once, twice, as an install
/// lands, and which a watch on a worker counts builds by and
/// nothing there acts on (council 000118, F21 and F34). Whether it
/// says each is read, so one a worker
/// comes to be told whole goes on the pace. The harness's list of
/// peers reads `stepDetail` to say how long a step has run, so there
/// a step reads up to a span old. What else only a launcher reads
/// (`interest::LAUNCHER`) moves seldom and is read as said: a
/// worker's node counts a far session `paused` as stuck, and one
/// said alone waited ten minutes to reach a sibling.
const WORKER_UNREAD: [&str; 6] = ["step", "stepDetail", "usage", "strip", FOOTER, "code"];

/// Where a presence's load counts the model calls its session made
/// this hour, and those of them made for others. One is counted at
/// each call, and nothing far acts on either: a sender weighs a
/// line by what the load says its session was handed and by the
/// runs others started.
const CALLS: [&str; 2] = ["/load/now/calls", "/load/now/forOthers"];

/// What a session waits on of its own, of which a worker's node reads
/// only whether there is any, to tell no lane idle that waits: so
/// that is what is read of it there.
const WAITS: &str = "waits";

/// Where a presence's usage says when its session's last model call
/// ended, which a worker's node dates a far lane's idleness by. It
/// moves at each call while a session works, and is read there only
/// of one not at work ([`at_work`]): a turn that came and went inside
/// one pace leaves a session idle as it was last said, and its end
/// must still go, or a lane that just ran is told idle for hours.
const LAST_TURN: &str = super::interest::LAST_TURN;

/// A presence's status line, as the cut for a worker names it.
const FOOTER: &str = super::interest::FOOTER;

/// Whether a presence's `fields` say its session is at work, by
/// `busy` or by `state` alone, as the node takes either
/// (`mesh::session`). One that says neither reads as not at work, so
/// when its last turn ended is read.
fn at_work(fields: &serde_json::Map<String, Value>) -> bool {
    fields.get("busy") == Some(&Value::Bool(true))
        || fields.get("state").and_then(Value::as_str) == Some("busy")
}

/// The fields of a presence a far end routes messages by.
const ROUTED: [&str; 3] = ["addresses", "groups", "stops"];

/// The fields of a presence a link judges what it holds back by: its
/// addresses and groups. Its stops it leaves to the far end, which
/// reads them only as a message reaches it.
const JUDGED: [&str; 2] = ["addresses", "groups"];

/// The fields of a presence a far end acts on as soon as they move,
/// beside those it routes by: what wakes a parked session, and the fence
/// and quest far authorisation reads.
const ACTED_ON: [&str; 3] = ["wake", "fence", "quest"];

/// The fields of a presence a person waits on, or said in it of
/// himself, which go as soon as they move: what the session asks of
/// him (`wants`, the ask standing longest; `wanting`, every want
/// oldest first, with what word it waits on from outside after them);
/// the looks it laid on his list; and what he said in it of himself,
/// as that he left it (`person`). Each is said by one session of
/// what is its own, never by every session of a machine at once, as
/// `code` is at an install, so letting them off the pace lets no herd
/// through.
const WAITED_ON: [&str; 4] = ["wants", "wanting", "looks", "person"];

/// A living session's presence as last sent: its body, what of it far
/// readers read, the leases it holds, the id its holder keeps it by,
/// who started it, as its node names them, and what that node says of
/// its return and of the holds it stood in before.
#[derive(Debug)]
pub struct Said {
    /// Its body, shared with the store's reading of it, so one unchanged
    /// is known by pointer and never read again.
    pub body: Arc<Value>,
    /// What of its body far readers read, judged once for each body.
    pub read: Arc<Value>,
    /// The leases it holds.
    pub leases: Vec<Value>,
    /// The id its holder keeps it by.
    pub held: Option<String>,
    /// Who started it, as its node's book names them.
    pub started_by: Option<String>,
    /// What its holder counts of the terminals joined to it, as it
    /// goes under the link's own field of its body.
    pub joined: Option<Value>,
    /// What its machine's node says of its return after a boot and of
    /// the holds it stood in before, where it says either.
    pub returned: Option<Returned>,
    /// The holds on other machines its node's book names its cell as
    /// starting, newest first, and whether they differ from what this
    /// link last said of it, so the frame that says it bears them.
    pub started_on: (Vec<StartedOn>, bool),
    /// What the node that says it says it is stuck on, where it says
    /// so: this machine's of its own session, and of a stub the
    /// machine its session lives on. It is compared whole with the
    /// one last said at each change of the presence, which stays
    /// cheap by the most a store keeps of one
    /// ([`crate::store::stuck::MOST`]): a head that lifts that bound
    /// pays for it here.
    pub stuck: Option<Arc<Value>>,
    /// Whether its leases moved as it went, so the next change a far end
    /// reads goes at once rather than on the pace.
    leases_moved: bool,
    /// The body its session's presence held when a link last judged
    /// it, sent or not, and which of the link's passes judged it
    /// ([`Self::judged`]).
    judged: Option<(Arc<Value>, u64)>,
}

impl Said {
    /// A presence as it would be sent now, far ends reading `read` of its
    /// `body`.
    #[must_use]
    pub fn of(
        body: Arc<Value>,
        read: Arc<Value>,
        leases: Vec<Value>,
        held: Option<String>,
        started_by: Option<String>,
    ) -> Self {
        Self {
            body,
            read,
            leases,
            held,
            started_by,
            joined: None,
            returned: None,
            started_on: (Vec::new(), false),
            stuck: None,
            leases_moved: false,
            judged: None,
        }
    }

    /// This, its holder counting `joined` of the terminals joined to it.
    #[must_use]
    pub fn joined(mut self, joined: Option<Value>) -> Self {
        self.joined = joined;
        self
    }

    /// This, its machine's node saying `returned` of its return and of
    /// the holds it stood in before.
    #[must_use]
    pub fn returned(mut self, returned: Option<Returned>) -> Self {
        self.returned = returned;
        self
    }

    /// This, its machine's node's book naming its cell as starting
    /// the holds `started_on` on other machines, where `before` is
    /// what the link last said of it: marked as moved where they
    /// differ from those, or where it is the first to go and names
    /// any.
    #[must_use]
    pub fn started_on(mut self, started_on: Vec<StartedOn>, before: Option<&Self>) -> Self {
        let said = before.map_or(&[][..], |before| &before.started_on.0);
        self.started_on = (started_on, false);
        self.started_on.1 = said != self.started_on.0;
        self
    }

    /// What a frame says of the holds its cell started elsewhere:
    /// the list where it moved, and none otherwise.
    fn started_on_as_framed(&self) -> StartedOnSaid {
        StartedOnSaid(self.started_on.1.then(|| self.started_on.0.clone()))
    }

    /// This, the node that says it saying it is `stuck`, or saying
    /// nothing of it.
    #[must_use]
    pub fn stuck(mut self, stuck: Option<Arc<Value>>) -> Self {
        self.stuck = stuck;
        self
    }

    /// The holds its session stood in before and how its return
    /// stands, as its machine's node said them when it went
    /// ([`returns`]), each as a frame carries it: the return without
    /// its node's own sentence, which that node leaves out of its
    /// answer and this end would not pass on had it not.
    ///
    /// [`returns`]: crate::link::presence::told::returns
    fn returned_as_framed(&self) -> (Vec<String>, Option<Box<Returning>>) {
        self.returned.as_ref().map_or((Vec::new(), None), |said| {
            let unsaid = |returning: &Returning| {
                Box::new(Returning {
                    said: None,
                    ..returning.clone()
                })
            };
            (
                said.held_before.clone(),
                said.returning.as_ref().map(unsaid),
            )
        })
    }

    /// The frame that says `body` whole as `session`'s presence,
    /// beside this one's leases, holder, starter, holds before and
    /// return, and what its node says it is stuck on.
    #[must_use]
    pub fn presence(&self, session: String, body: Value) -> Frame {
        let (held_before, returning) = self.returned_as_framed();
        Frame::Presence {
            session,
            body,
            leases: Some(self.leases.clone()),
            held: self.held.clone(),
            stuck: self.stuck.as_deref().cloned(),
            started_by: self.started_by.clone(),
            held_before,
            returning,
            started_on: self.started_on_as_framed(),
        }
    }

    /// The frame that says what `moved` of `session`'s presence
    /// since a link last said it, beside what [`Self::presence`]
    /// says beside a body, but what its node says it is stuck on: a
    /// patch bears no such word and leaves the one last said
    /// standing, so a link sends none where that word moved.
    #[must_use]
    pub fn patch(&self, session: String, moved: Moved) -> Frame {
        let (held_before, returning) = self.returned_as_framed();
        Frame::Patch {
            session,
            set: moved.set,
            unset: moved.unset,
            leases: Some(self.leases.clone()),
            held: self.held.clone(),
            started_by: self.started_by.clone(),
            held_before,
            returning,
            started_on: self.started_on_as_framed(),
        }
    }

    /// Marks that a link judges this by `whole`, its session's
    /// presence as the store holds it, in its pass numbered `pass`.
    pub fn judge(&mut self, whole: &Arc<Value>, pass: u64) {
        self.judged = Some((Arc::clone(whole), pass));
    }

    /// Whether a link judged this by `whole`, the same body and not
    /// one that reads the same, in a pass numbered `pass`: so nothing
    /// it was judged by has moved since, where the link numbers its
    /// passes anew as often as anything else it judges by moves.
    #[must_use]
    pub fn judged(&self, whole: &Arc<Value>, pass: u64) -> bool {
        (self.judged.as_ref()).is_some_and(|(by, at)| *at == pass && Arc::ptr_eq(by, whole))
    }

    /// This, as it goes after `before`: marked as moving the leases where
    /// they differ from those `before` held, or where it is the first to
    /// go and holds any. The mark stays on a send that far ends read the
    /// same as `before`, such as a tick or a newly named holder, since
    /// the word that goes with the leases is still to come.
    #[must_use]
    pub fn going_after(mut self, before: Option<&Self>) -> Self {
        // Gone with this, so a frame made of it again says none.
        self.started_on.1 = false;
        self.leases_moved = before.map_or(!self.leases.is_empty(), |before| {
            before.leases != self.leases
                || (before.leases_moved
                    && (Arc::ptr_eq(&before.read, &self.read) || before.read == self.read))
        });
        self
    }

    /// Whether a far end reads of this what it read of `before`.
    fn reads_as(&self, before: &Self) -> bool {
        Arc::ptr_eq(&before.read, &self.read) || before.read == self.read
    }

    /// How a link sends this, last having sent `before`.
    #[must_use]
    pub fn after(&self, before: Option<&Self>) -> Going {
        match before {
            None => Going::AtOnce,
            Some(before)
                if before.leases != self.leases
                    || before.held != self.held
                    || before.started_by != self.started_by
                    || before.returned != self.returned
                    || before.started_on.0 != self.started_on.0
                    || before.joined != self.joined
                    || (!Arc::ptr_eq(&before.body, &self.body)
                        && ROUTED
                            .iter()
                            .chain(&ACTED_ON)
                            .chain(&WAITED_ON)
                            .any(|field| before.body.get(field) != self.body.get(field))) =>
            {
                Going::AtOnce
            }
            // Its node's word moved: whole, and on the pace, so one
            // that flaps goes no more often than what it says. Where
            // what a far end reads moved with it, the first since its
            // leases did, that goes at once as it would with no word.
            Some(before) if before.stuck != self.stuck => {
                if before.leases_moved && !self.reads_as(before) {
                    Going::AtOnce
                } else {
                    Going::Paced
                }
            }
            Some(before) if Arc::ptr_eq(&before.body, &self.body) => Going::Not,
            Some(before) if self.reads_as(before) => {
                if before.body == self.body {
                    Going::Not
                } else {
                    Going::Refresh
                }
            }
            Some(before) if before.leases_moved => Going::AtOnce,
            Some(_) => Going::Paced,
        }
    }
}

/// How a session's presence goes over a link.
#[derive(Debug, PartialEq, Eq)]
pub enum Going {
    /// Now, since it is new, or its leases, holder or starter moved, or
    /// what its node says of its return or of the holds it stood in
    /// before, or what a far end routes messages by, wakes it by or
    /// authorises by, or what a person waits on of it or said in it of
    /// himself, or it is the first change read since its leases moved.
    AtOnce,
    /// When its pace allows, since only what it says moved, or what
    /// its node says it is stuck on.
    Paced,
    /// When a minute since it last went allows, or ten minutes to a
    /// worker and of a session shown nowhere, since only what no far
    /// end reads moved, or what nobody there is shown
    /// ([`ReadAs::Unjoined`]).
    Refresh,
    /// Not at all, since nothing moved.
    Not,
}

impl Going {
    /// How long after the last send this may go, over a link to a worker
    /// where `worker` says so.
    #[must_use]
    pub const fn after(&self, worker: bool) -> Duration {
        match self {
            Self::AtOnce | Self::Not => Duration::ZERO,
            Self::Paced => PACE,
            Self::Refresh if worker => WORKER_REFRESH,
            Self::Refresh => REFRESH,
        }
    }
}

/// What of a presence's `body` far readers read: all but its unread
/// fields, and of its usage only what the launcher's lists show. Read
/// otherwise than whole ([`ReadAs`]), what its step, its usage, the
/// lines it pins and its footer say is unread too, but for when the
/// last turn of one not at work ended; as a worker reads it, of
/// what it waits on only whether there is any; and of one nobody
/// is joined to, the calls its load counts are unread too.
#[must_use]
pub fn read(body: &Value, read_as: ReadAs) -> Value {
    let mut read = body.clone();
    if let Some(fields) = read.as_object_mut() {
        for name in UNREAD {
            fields.remove(name);
        }
        if read_as != ReadAs::Whole {
            let ended = (!at_work(fields))
                .then(|| fields.get("usage")?.pointer(LAST_TURN).cloned())
                .flatten();
            for name in WORKER_UNREAD {
                if let Some(said) = fields.get_mut(name) {
                    *said = Value::Null;
                }
            }
            if let (Some(ended), Some(usage)) = (ended, fields.get_mut("usage")) {
                *usage = ended;
            }
            if read_as == ReadAs::Worker
                && let Some(waits) = fields.get_mut(WAITS)
            {
                *waits = Value::Bool(waits.as_array().is_some_and(|waits| !waits.is_empty()));
            }
        } else if let Some(usage) = fields.get_mut("usage") {
            let shown = kept::pruned(usage, usage_read());
            *usage = shown;
        }
    }
    if read_as == ReadAs::Unjoined {
        for counted in CALLS {
            if let Some(calls) = read.pointer_mut(counted) {
                *calls = Value::Null;
            }
        }
    }
    read
}

/// What of `body` a link judges the messages it holds back by: its
/// addresses and groups, each null where it says none.
#[must_use]
pub fn routed(body: &Value) -> Value {
    Value::Array(
        JUDGED
            .iter()
            .map(|field| body.get(field).cloned().unwrap_or(Value::Null))
            .collect(),
    )
}

/// What the launcher's lists read of a presence's usage, as the
/// networks' `kept::PRESENCE` names it.
fn usage_read() -> &'static Kept {
    match kept::PRESENCE {
        Kept::Only(fields) => fields
            .iter()
            .find(|(name, _)| *name == "usage")
            .map_or(&Kept::Whole, |(_, usage)| usage),
        Kept::Whole => &Kept::Whole,
    }
}

/// What far ends read of each body, read as a [`ReadAs`] says and
/// with its footer as said or not, kept once for the links that
/// read it so ([`MadeOnce`]).
static READ_ONCE: LazyLock<MadeOnce<(ReadAs, bool)>> = LazyLock::new(MadeOnce::default);

/// When a link last sent each session's presence, the sessions it holds
/// back until their pace allows, and what it last read of each body.
#[derive(Debug, Default)]
pub struct Pacing {
    /// When each session's presence last went.
    sent: BTreeMap<String, Instant>,
    /// When each session held back may go.
    held: BTreeMap<String, Instant>,
    /// The body each session's read was last judged from, that read,
    /// and how it was judged as read.
    reads: BTreeMap<String, (Arc<Value>, Arc<Value>, ReadAs)>,
    /// Each session a viewer on the far end's machine shows, as
    /// that end last named them.
    watched: BTreeSet<String>,
    /// Whether what the far end's viewers show is known: it said
    /// so, and its last frame of them was taken.
    says_view: bool,
}

impl Pacing {
    /// What far ends read of `session`'s `body`, read as `read_as`
    /// says ([`read`]): the read last judged while the body is the
    /// same one and read the same way, else judged again. A worker
    /// whose viewers show the session reads its footer as said, so
    /// one that moves alone goes on the pace. A read another link
    /// made of this body read so, where one holds it, is the read.
    pub fn read(&mut self, session: &str, body: &Arc<Value>, read_as: ReadAs) -> Arc<Value> {
        #[cfg(test)]
        super::built::one("judged");
        match self.reads.get(session) {
            Some((last, read, last_as)) if Arc::ptr_eq(last, body) && *last_as == read_as => {
                Arc::clone(read)
            }
            _ => {
                // One the far end's viewers show is drawn there, whoever is joined here.
                let named = self.watched.contains(session);
                let shown = named && read_as == ReadAs::Unjoined;
                let how = if shown { ReadAs::Whole } else { read_as };
                let how = (how, read_as == ReadAs::Worker && named);
                let read = READ_ONCE.of(body, how).unwrap_or_else(|| {
                    let mut read = read(body, how.0);
                    if how.1
                        && let (Some(footer), Some(fields)) =
                            (body.get(FOOTER), read.as_object_mut())
                    {
                        fields.insert(FOOTER.to_owned(), footer.clone());
                    }
                    let read = Arc::new(read);
                    READ_ONCE.keep(body, how, &read);
                    read
                });
                let judged = (Arc::clone(body), Arc::clone(&read), read_as);
                self.reads.insert(session.to_owned(), judged);
                read
            }
        }
    }

    /// Whether `session`'s presence may go at `now`, as long after
    /// it last went as `going` asks of an end told `lightly` or
    /// not, and as it asks of a worker where nobody is shown the
    /// session ([`Self::unseen`]); when it may not, it is held back
    /// until it may.
    pub fn allows(&mut self, session: &str, now: Instant, going: &Going, lightly: bool) -> bool {
        let pace = going.after(lightly || self.unseen(session));
        match self.sent.get(session) {
            Some(last) if now < *last + pace => {
                self.held.insert(session.to_owned(), *last + pace);
                false
            }
            _ => true,
        }
    }

    /// Marks `session`'s presence sent at `now`.
    pub fn sent(&mut self, session: &str, now: Instant) {
        self.sent.insert(session.to_owned(), now);
        self.held.remove(session);
    }

    /// Forgets when each session's presence last went, so what moved
    /// of any goes at the next pass and waits out no pace.
    pub fn unsent(&mut self) {
        self.sent.clear();
        self.held.clear();
    }

    /// Lets go of `session` held back, since it has nothing new to send.
    pub fn settled(&mut self, session: &str) {
        self.held.remove(session);
    }

    /// Forgets `session`, which ended.
    pub fn ended(&mut self, session: &str) {
        self.sent.remove(session);
        self.held.remove(session);
        self.reads.remove(session);
    }

    /// Holds `session` as one a viewer on the far end's machine
    /// shows, or, `shown` no more, as one none there shows, and
    /// judges what is read of it again when next it is read.
    pub fn watches(&mut self, session: &str, shown: bool) {
        if shown {
            self.watched.insert(session.to_owned());
        } else {
            self.watched.remove(session);
        }
        self.reads.remove(session);
    }

    /// Holds whether what the far end's viewers show is `known`, as
    /// each frame naming them is heard: known where the frame is
    /// taken, and no more where it ran past the bound. Each session
    /// held back then waits no longer than the minute, since one
    /// held for ten may stand on a screen there.
    pub fn says_its_view(&mut self, known: bool) {
        if self.says_view && !known {
            for (session, due) in &mut self.held {
                let sent = self.sent.get(session).copied().unwrap_or(*due);
                *due = (*due).min(sent + REFRESH);
            }
        }
        self.says_view = known;
    }

    /// Whether nobody is shown `session`: no terminal is joined to
    /// its hold, as it was last read, and the far end, which says
    /// what its viewers show, names it not.
    fn unseen(&self, session: &str) -> bool {
        self.says_view
            && !self.watched.contains(session)
            && matches!(self.reads.get(session), Some((_, _, ReadAs::Unjoined)))
    }

    /// Each session held back whose time has come by `now`, to be
    /// judged again though nothing of it moved.
    #[must_use]
    pub fn due_by(&self, now: Instant) -> Vec<String> {
        let due = self.held.iter().filter(|(_, at)| **at <= now);
        due.map(|(session, _)| session.clone()).collect()
    }

    /// When the first session held back may go, if any is.
    #[must_use]
    pub fn due(&self) -> Option<Instant> {
        self.held.values().min().copied()
    }
}

impl<S: Store> super::End<S> {
    /// How the other end reads the presence of a session `held` in
    /// a hold here, or in none, where `lightly` says whether it is
    /// told as a worker is: unjoined only where its holder, as last
    /// read, counts no terminal joined, and whole where it says no
    /// count, so a count nobody could read slows nothing.
    pub(super) fn read_as(&self, lightly: bool, held: Option<&str>) -> ReadAs {
        let joined = held
            .and_then(|held| self.joined.get(held)?.get("joined"))
            .and_then(Value::as_u64);
        match (lightly, joined) {
            (true, _) => ReadAs::Worker,
            (false, Some(0)) => ReadAs::Unjoined,
            (false, _) => ReadAs::Whole,
        }
    }
}

/// Waits until `due`, or for ever when nothing is.
pub async fn until(due: Option<Instant>) {
    match due {
        Some(due) => tokio::time::sleep_until(due).await,
        None => std::future::pending().await,
    }
}

#[cfg(test)]
mod tests;
