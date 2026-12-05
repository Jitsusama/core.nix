//! A link: two machines' stores kept as one, over any byte stream.
//!
//! Both ends run the same code. Each says who it is ([`membership`]), then
//! which messages it holds; each then sends the other what it lacks, and
//! from there every new message as it lands, and each minute whatever the
//! other still lacks, in case its watch missed one. Messages are written
//! once by id, so holding the union of both ends is always right and
//! nothing needs agreeing. What is said to a machine's own group stays on that machine.
//! Each end also sends its own living sessions' presence, which the other
//! keeps until the session ends or the link drops, since only a session's
//! own machine can say whether it lives; one link at a time carries a
//! machine's sessions into a store, by the store's claim.
//!
//! Each end also says what its machine is, as its node would measure it,
//! when the link starts and again each minute, and keeps what the other
//! end says of its own machine, which turns out of reach when the link
//! drops. Only an end whose hello says it knows of this hears it. A
//! leaving its node said ([`store::left`]) stands, whatever the other end
//! says of its machine after, since the store reads the machine left
//! ([`store::held_left`]).
//!
//! Each end also carries starts ([`starts`]): its node asks the other
//! machine to start a session held, and the other end hands it to its own
//! node, whose answer comes back. Only an end whose hello says it carries
//! them is asked.
//!
//! Each end also carries steers ([`steers`]): its node asks the other
//! machine to put what the person says into a session's inbox there, and
//! the other end writes it, then carries back each line the session adds
//! to the talk it opens. Only an end whose hello says it carries them is
//! asked.
//!
//! Each end reads in a task of its own, so two ends sending a week of
//! messages at once never wait on each other.
//!
//! Where a machine shares quests, its end also carries their files
//! ([`crate::share::exchange`]), looking for changes every second. An end
//! that shares none says nothing of them, so it links with an end too old
//! to know of sharing.
//!
//! An end whose machine leaves (`leaves_at`) tells an end that can release
//! it, once no session runs there any more, that it has handed over
//! ([`crate::handover::handed_over`]), having said all it holds; the link
//! then ends with [`Ending::HandedOver`] if the other end holds all of it,
//! for that end's node to release the machine.
//!
//! How an end is reached is [`dial`]'s, and which ends to reach is
//! [`discovery`]'s.

pub mod carried;
mod declared_heard;
pub mod dial;
pub mod discovery;
pub mod hands;
mod held_once;
mod interest;
pub mod membership;
mod outbox;
mod paced;
mod patch;
pub mod refused;
mod runs;
pub mod share_pace;
mod started;
pub mod starts;
pub mod steers;
pub(crate) mod stubs;
mod takeover;
pub mod tally;
mod usable;
mod waiting;

use std::cell::Cell;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;
use std::fmt;
use std::io;
use std::marker::PhantomData;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::sync::{mpsc, oneshot, watch};

use crate::carry::kept;
use crate::facts::{self, Machine, Readiness};
use crate::forage;
use crate::gate::Gates;
use crate::group::Group;
use crate::handover;
use crate::hold;
use crate::lend::lender::{self, Lender};
use crate::lend::{BACKLOG, Hands, Lend, Lent};
use crate::mesh;
use crate::own_health;
use crate::record::Intent;
use crate::share::exchange::{Exchange, Places, Say};
use crate::stimuli;
use crate::store::{self, Change, Claim, Reading, Store};
use crate::wire::{Draft, Ran, Reply, Response, Run, Start, Started};
use dial::Connection;
use membership::{Hello, Membership};
use runs::{RunSaid, RunningHere};
use starts::{Ask, Asked, Asking, Starting};
use steers::{Following, Replies};
use tally::Counted;

/// How far back a link reaches for messages at most: the mesh's own week,
/// so a link never hands back a message the other end has already let go.
const REACH: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// How long, by when it was sent, a message held back from the other end
/// stays held and kept for the next link: an hour. A worker's link holds
/// back nearly every message, about 25,000 a day on a busy machine, so a
/// week of them made a record of megabytes rewritten at every message,
/// and every first presence there judged them all again from disk. A
/// peer that comes there within the hour still gets its messages.
const HELD_FOR: Duration = Duration::from_secs(60 * 60);

/// How often this end says again that the sessions it carried here still
/// stand, so a copy nothing keeps saying so can be judged gone, and says
/// again what its machine is, whose room changes by the minute.
pub(crate) const KEEP_EVERY: Duration = Duration::from_secs(60);

/// How long a link waits on an end that says its machine each minute
/// before taking it as gone: three of its minutes, so a late one or two
/// don't end it.
pub(crate) const SILENT_AFTER: Duration = Duration::from_secs(3 * 60);

/// How often this end looks for changes in the quests it shares.
const LOOK_EVERY: Duration = Duration::from_secs(1);

/// How long a home node holds a worker's word that a session ended,
/// or a Have of its that doesn't name one it had, before carrying it
/// out, for the session's return ([`End::ending`]). Two measures size
/// it, both of 4 December 2026. A worker's node that reads its own
/// fenced session as ended says it again within a second: 170 returns
/// in eleven minutes, the longest 670 ms. And a worker's node replaced
/// as it runs has no session until each says its presence again, 12 to
/// 14 s on: a session tries its socket again 1, 3, 7, 15 and 31 s
/// after it went and every 30 s from then, and the socket was gone
/// 6 s. So a node back within 15 s is covered however its word came:
/// its sessions have said their presence again by 15 s after they
/// went. One gone longer is covered only where its link dropped with
/// it and it had said no end of the session before: the session is
/// then first held by its next link's Have, the hold counts from
/// there, and the sessions' next try is at most 16 s off for a node
/// back within 31 s. An end the node said before its link dropped is
/// counted from that word whatever links come, so it is covered for
/// a node back within 15 s alone. Past those its sessions go at 20 s
/// and come back at their next try, which the log says with the time
/// where the link that carried the end out also hears the return
/// ([`End::returned`]); an end carried out with no link standing is
/// said as it goes ([`settle_left`]), and its return is a new
/// session's presence to the next link. And a session that truly
/// ended reads as living that much longer. It is the least an end is
/// held: one is carried out at the first look after, up to
/// [`LOOK_EVERY`] on.
const ENDS_AFTER: Duration = Duration::from_secs(20);

/// How long a worker's presence of a session that stands through
/// another worker waits for that one's end, as a session carried from
/// one to the other does ([`End::moving`]): as long as an end is
/// held and as long again and a few looks more, counted from its
/// first word, since this link can't see when the other worker's
/// link began to hold that end. So a session that comes up on the
/// second worker up to 24 s before the first says it ended is kept.
/// Past it the one that stands is no end being held, and the presence
/// is let go as it was before any waited.
const MOVES_WITHIN: Duration = Duration::from_secs(45);

/// The most sessions whose words wait so, or waited their time out,
/// that a link remembers at once.
const MOST_MOVING: usize = 64;

/// How long this end remembers an end it held and carried out, to say
/// how long after it the session returned ([`End::ended`]): a return
/// past the hold is the measure that says the hold is too short. It
/// is this link's memory alone, so a return over a later link isn't
/// said so. It is also how long after its link ended an end that
/// link left is given up ([`settle_left`]).
const RETURN_WATCHED: Duration = Duration::from_secs(10 * 60);

/// How many ends carried out are remembered so at once.
const MOST_ENDED: usize = 64;

/// The most sessions a link holds a worker's own word of what reaches
/// them for ([`End::spoke`]): a worker says what it likes, and each is
/// held for the life of the link or until it says the session ended. One
/// past these is reached by what was kept of its presence alone.
const MOST_SPOKEN: usize = 1024;

/// How many readings a pass over a worker's unkept words makes, while
/// presence moves as each is made, before it leaves them to the next.
const SETTLING_READS: usize = 3;

/// The most looks a pass that gave up waits before the next tries again:
/// each give-up in a row doubles the wait, from two looks to this, so
/// presence that keeps moving costs a worker's link a few readings each
/// eight seconds rather than each second.
const UNSETTLED_LOOKS_MOST: u32 = 8;

/// How many give-ups in a row are said in the log once: about an hour's
/// at the longest wait, so one that never settles is said again hourly.
const UNSETTLED_SAID_EVERY: u32 = 450;

/// One line on a link.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Frame {
    /// Who this end is; always first.
    Hello(Hello),
    /// The ids of every message this end holds within reach, and of its
    /// machine's living sessions.
    Have {
        /// Their ids.
        messages: Vec<String>,
        /// The living sessions' ids; an end older than this names none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        living: Option<Vec<String>>,
    },
    /// A message, as its sender wrote it.
    Message {
        /// Its id.
        id: String,
        /// The message.
        body: Value,
    },
    /// A living session of this end's machine, as its presence says.
    Presence {
        /// Its id.
        session: String,
        /// The presence.
        body: Value,
        /// The change leases it holds that the other machine can weigh; an
        /// end older than this names none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        leases: Option<Vec<Value>>,
        /// The id a holder on this end's machine keeps it by, if one does.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        held: Option<String>,
        /// The cell this end's node's book says started it, if the book
        /// names one; an end older than this names none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        started_by: Option<String>,
    },
    /// A living session of this end's machine, as what moved of its
    /// presence since this link last said it ([`patch`]), with its leases,
    /// holder and starter as a presence says them. Sent only to an end
    /// that said it takes `patches`, and only of a session it was said.
    Patch {
        /// Its id.
        session: String,
        /// The fields of its body new or changed, as they now stand.
        #[serde(default, skip_serializing_if = "serde_json::Map::is_empty")]
        set: serde_json::Map<String, Value>,
        /// The fields of its body gone.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        unset: Vec<String>,
        /// The change leases it holds that the other machine can weigh.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        leases: Option<Vec<Value>>,
        /// The id a holder on this end's machine keeps it by, if one does.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        held: Option<String>,
        /// The cell this end's node's book says started it, if it names one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        started_by: Option<String>,
    },
    /// A session of this end's machine has ended.
    Ended {
        /// Its id.
        session: String,
    },
    /// Something said about shared quests.
    Share(Say),
    /// What this end's machine is, as measured as it was sent.
    Machine(Box<Machine>),
    /// Start a session held on the other end's machine.
    Start {
        /// Which ask, so its answer finds it.
        ask: u64,
        /// What to start.
        start: Start,
    },
    /// Put a steer into a session's inbox on the other end's machine.
    Steer {
        /// Which ask, so its answer finds it.
        ask: u64,
        /// The session's address.
        address: String,
        /// What is said, in the harness's own shape.
        steer: Value,
        /// Whether this end's node saw who asked and found them the
        /// person's own; an end older than this never says so.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        checked: bool,
    },
    /// Update the other end's machine to its configuration's main.
    Update {
        /// Which ask, so its answer finds it.
        ask: u64,
    },
    /// Have the other end's machine take a signed build
    /// ([`crate::take`]).
    Take {
        /// Which ask, so its answer finds it.
        ask: u64,
        /// The machine whose node was asked it by a client of its own,
        /// which the other end takes it from only where its key proved
        /// that machine is this end's, so none handed on over a second
        /// link is taken.
        from: String,
        /// Which build it is.
        kind: crate::take::Kind,
        /// Its store path.
        path: PathBuf,
    },
    /// Carry a quest's sessions off the other end's machine, as the
    /// person asked on this one.
    Carry {
        /// Which ask, so its answer finds it.
        ask: u64,
        /// The quest, by its id.
        quest: String,
        /// The machine it goes to.
        to: String,
        /// Whether this end's node saw the person's own login ask, which
        /// the other end carries nothing without.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        checked: bool,
    },
    /// End a session held on the other end's machine for good, as this
    /// end's node judged who asked.
    End {
        /// Which ask, so its answer finds it.
        ask: u64,
        /// The session's held id there.
        held: String,
        /// Who asked, as this end's node judged them.
        by: hold::end::Asker,
    },
    /// The talks this end follows and how much of each it has, so the
    /// other end carries on with those whose sessions run there.
    Follow {
        /// The talks.
        talks: Vec<crate::steer::Talk>,
    },
    /// Lines a session on this end's machine added to a talk.
    Replies(Replies),
    /// Run a command on the other end's machine, if this end's key proved
    /// which machine asks.
    Run {
        /// Which ask, so what it says finds it.
        ask: u64,
        /// What to run.
        run: Run,
    },
    /// What a run asked of this end's machine says as it goes, its end
    /// last.
    Ran {
        /// Which ask.
        ask: u64,
        /// What it says.
        ran: Ran,
    },
    /// The asker of a run or a lend has taken a piece of what it says, so
    /// one more may be sent.
    Taken {
        /// Which ask.
        ask: u64,
    },
    /// The asker of a run has let go of it, so it is stopped.
    Unrun {
        /// Which ask.
        ask: u64,
    },
    /// Make a model call with the other end's machine's credentials, if
    /// this end's machine is a worker of it.
    Lend {
        /// Which ask, so what it answers finds it.
        ask: u64,
        /// The call.
        lend: Lend,
    },
    /// What a lend asked of this end's machine answers as it comes, its
    /// end last.
    Lent {
        /// Which ask.
        ask: u64,
        /// A piece of its answer.
        lent: Lent,
    },
    /// The asker of a lend has let go of it, so it is let go.
    Unlend {
        /// Which ask.
        ask: u64,
    },
    /// What this end's machine hands the other's, a machine it lends to,
    /// to lend its own sessions from, its key with it, in place of all it
    /// handed before ([`hands`]). Sent only to an end that said it
    /// `hands`, as the link comes up and again every [`hands::EVERY`].
    Hands(Hands),
    /// The other end's machine's answer to an ask, a start's or a steer's.
    Started {
        /// Which ask.
        ask: u64,
        /// Its node's answer.
        reply: Reply,
    },
    /// This end's machine, which leaves, has handed over: no session runs
    /// there now, and all it holds of the quests it shares has been said.
    /// Sent only to an end that said it `releases`.
    HandedOver,
    /// The carries this end's machine's node ordered within the last
    /// day, newest first, as [`kept::told`] says each, so the person sees
    /// them from the other end's machine too. Sent only where both ends
    /// said they `shows`, and never on a link that `releases` a machine,
    /// whose lent machine's person is not the person's own.
    Carries {
        /// The carries, at most [`kept::MOST_TOLD`].
        carries: Vec<Value>,
    },
}

/// How a link ended without failing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    /// The other end left, or this end ended a link that must begin
    /// again ([`Homed`]).
    Left,
    /// The other end's machine handed over, and this end holds all it
    /// said, so the machine may be released.
    HandedOver,
}

/// The exchange of what `places` shares between this end, which said
/// `here`, and the other, which said `there`. A worker is sent and served
/// only the quests it was given, and nothing it says of any quest is
/// taken.
///
/// Any other end may be a worker too until it says what its machine is,
/// which it does first of all when both ends take facts, so nothing above
/// the quests shared crosses before then. An end that takes none can
/// declare nothing, so it is never sent a quest above, and this node logs
/// so unless the link is a worker's, which is never sent one whatever its
/// node.
fn exchange_with(places: Places, here: &Hello, there: &Hello, worker: bool) -> Exchange {
    let exchange = Exchange::new(places, here.machine.clone(), there.machine.clone());
    let mut exchange = if worker {
        exchange.for_worker()
    } else {
        exchange
    };
    exchange.withhold_above(true);
    if !there.facts && !worker {
        said!(
            "{} takes no facts, so it is sent none of the quests above those shared; \
             update its node to carry them",
            there.machine
        );
    }
    exchange
}

/// Whom an end carries quests with, by what each machine declares of
/// itself, whichever end dialled. A machine that is a worker, as a room
/// is, carries them only with an end that has declared itself none, as
/// the machine it works for does: rooms link with one another, and each
/// served the others every quest it held, so a quest given to one room
/// spread to them all. A machine that is no worker carries them with
/// every end, each given only what is shared with it: an end that
/// declares itself a worker, or has yet to declare anything, is served
/// as a worker is ([`Exchange::for_worker`]), so a room that dials its
/// home takes no more through it than the home gave it.
///
/// The other end's word for what it is decides nothing else, since a
/// worker is one by its way in alone. Here it is bounded: a link is let
/// in by a key, and an end saying falsely that it is no worker is heard
/// as the worker's home is, so it reads the quests that worker shares
/// and writes into them.
///
/// Nothing is kept of what the other end says of quests while none is
/// carried with it. A link that comes to carry them after that, or whose
/// ends come to carry them otherwise than they began, ends instead, and
/// is made again: each end then says all it shares anew, where an ask
/// let go is never asked again and a file said once is said again only
/// as it changes.
///
/// A lasting end waits on nothing where the link is a worker's by its
/// way in ([`Connection::worker`]), as a maker's link to a room is: that
/// end is served what it was given from the link's opening, as that way
/// in served it before this rule, whatever it has yet to declare, and
/// nothing it comes to declare moves that. A new room's node is often
/// slow to answer as its first link opens, and the quests given to it
/// would else wait a keep on it.
///
/// Two ends are known by more than what they declare. The end that said
/// in its hello that it releases this machine made it, so a worker
/// shares with it though it declares nothing, as a home with no
/// declaration written does. And an end whose own node has yet to
/// answer says nothing of a quest for its first keep ([`KEEP_EVERY`]),
/// while a lasting end waits on it: a node that is only slow as the
/// link opens answers at that keep, and both then begin as it says,
/// with nothing let go and no link ended. Past that keep the end speaks
/// of its quests undeclared, and is served as a worker from its first
/// word of one. It waits no longer either once the other end speaks of
/// a quest, as an end on a build before this rule does as the link
/// opens: let go, that word ended the link at the keep, and again at
/// each keep after while the node stayed silent.
/// What the way this end reached the other by makes of that end.
#[derive(Clone, Copy, Debug)]
enum Reached {
    /// Nothing: it is what it declares.
    AsItDeclares,
    /// A worker ([`Connection::worker`]), as a maker reaches a room.
    AsAWorker,
}

impl Reached {
    /// By a way in that makes the other end a `worker`, or doesn't.
    const fn by(worker: bool) -> Self {
        if worker {
            Self::AsAWorker
        } else {
            Self::AsItDeclares
        }
    }
}

/// How many of the other end's sessions an end keeps
/// ([`End::past_few`]).
#[derive(Clone, Copy, Debug)]
enum Keeps {
    /// Every one it is told: its way in makes the other end its worker
    /// or releases it.
    Every,
    /// No more than [`stubs::MOST_FROM`] where both ends are workers
    /// ([`Homed::keeps_few`]), with none left out yet.
    Few,
    /// The same, the log having heard of one left out.
    FewSaid,
}

impl Keeps {
    /// By a way in that makes the other end this machine's `own`, its
    /// worker or one it releases, or doesn't.
    const fn of(own: bool) -> Self {
        if own { Self::Every } else { Self::Few }
    }
}

/// Whether what an earlier link left of the other end's sessions is
/// counted against what this end keeps of them ([`End::count_left`]).
#[derive(Clone, Copy, Debug)]
enum Earlier {
    /// Not yet: no Have has settled it, and the store wasn't read.
    Uncounted,
    /// By the link's Have, or read from the store the once.
    Counted,
}

#[derive(Debug)]
struct Homed {
    here: Here,
    there: There,
    course: Course,
    /// Whether the other end said in its hello that it releases this
    /// machine, as only the end that made it does.
    made: bool,
    /// What the way in makes of the other end.
    reached: Reached,
    /// What this end was when the log last heard why it carries nothing.
    told: Option<Here>,
    /// Whether the log has heard that this end keeps its handover back.
    held_said: bool,
    /// Whether the log has heard that the other end's handover proves
    /// nothing here, which an older end says at every keep.
    unheard_said: bool,
}

/// What this end's own machine is, as this end last said it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Here {
    /// No node stands behind this end, as behind none a node or
    /// `mycelium link` runs, only a test's: it isn't judged, and carries
    /// what it was given with every end.
    Unjudged,
    /// Its node has yet to answer, no keep has gone by since the link
    /// opened and the other end has said nothing of a quest: it says
    /// nothing of one until either does.
    Asking,
    /// It has yet to say, as while its node is too slow to answer, and is
    /// taken for a worker until it does.
    Unsaid,
    /// It declares itself a worker ([`crate::declared::Declared::is_worker`]),
    /// or did when it last declared anything: a declaration that can't be
    /// read makes no worker a lasting machine.
    Worker,
    /// It declares itself no worker, or has declared nothing at all.
    Lasting,
}

impl Here {
    /// What an end is as its link opens, with a node `behind` it or
    /// not, linked with the end that `made` its machine or with
    /// another. A made machine's end waits on no keep: it shares with a
    /// maker that declares no worker, or nothing, whatever its own node
    /// comes to say.
    const fn opening(behind: bool, made: bool) -> Self {
        match (behind, made) {
            (false, _) => Self::Unjudged,
            (true, true) => Self::Unsaid,
            (true, false) => Self::Asking,
        }
    }

    /// What the log calls it.
    const fn word(self) -> &'static str {
        match self {
            Self::Unjudged => "not judged",
            Self::Asking => "waiting on its node",
            Self::Unsaid => "undeclared",
            Self::Worker => "a worker",
            Self::Lasting => "no worker",
        }
    }
}

/// What the other end's machine is taken for, by its own word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum There {
    /// It has yet to say its machine, which an end that takes facts does
    /// as the link opens.
    Unheard,
    /// It said its machine and never what that declares, as an end whose
    /// node is too slow to answer does, and nothing of a quest: it is
    /// waited on.
    Awaited,
    /// It went on to speak of a quest, still declaring nothing, and is
    /// served as a worker until it declares itself.
    Unsaid,
    /// It declared itself a worker when it last declared anything: a
    /// declaration that reads as nothing after that makes it no more.
    Worker,
    /// It declares itself no worker, and that stands
    /// ([`declared_heard::DeclaredHeard`]).
    Lasting,
    /// It declares nothing that stands and was no worker by its last
    /// word: its node answered so, what it declared lapsed, or it takes
    /// no facts and so can say nothing.
    Nothing,
}

impl There {
    /// What the other end is as the link opens: one that takes `facts`
    /// has yet to say its machine, and one that takes none never will.
    const fn opening(facts: bool) -> Self {
        if facts { Self::Unheard } else { Self::Nothing }
    }

    /// What the log calls it.
    const fn word(self) -> &'static str {
        match self {
            Self::Unheard => "unheard",
            Self::Awaited => "waited on",
            Self::Unsaid => "undeclared",
            Self::Worker => "a worker",
            Self::Lasting => "no worker",
            Self::Nothing => "declaring nothing",
        }
    }
}

/// How an end carries quests with the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Carrying {
    /// As the link was made: every quest shared, or on a worker's link
    /// only those given.
    AsMade,
    /// As with a worker, whatever the link's way in.
    AsWorker,
}

/// Where a link stands in carrying quests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Course {
    /// This end shares no quest at all.
    Idle,
    /// It carries none with the other end yet, and has `let_go` of
    /// something that end said of one, or of nothing.
    Waiting { let_go: bool },
    /// It carries them.
    Carrying(Carrying),
    /// What it would carry moved, so the link ends.
    Over,
}

/// What [`Homed::settle`] moved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rehomed {
    /// The link began to carry quests.
    Began(Carrying),
    /// It would begin now, and let go of what it would have to hear.
    Again,
    /// It would carry them otherwise than as it began, which is given,
    /// or no longer.
    Moved(Carrying),
}

impl Homed {
    /// An end that has said and heard nothing yet, which `shares` quests
    /// or none, `here` and `there` as each end opens, with an other end
    /// that `made` this machine by its hello or didn't, and that this
    /// end `reached` as a worker by its way in or didn't.
    fn new(shares: bool, here: Here, there: There, made: bool, reached: Reached) -> Self {
        Self {
            here,
            there,
            course: if shares {
                Course::Waiting { let_go: false }
            } else {
                Course::Idle
            },
            made,
            reached,
            told: None,
            held_said: false,
            unheard_said: false,
        }
    }

    /// Keeps what this end's `machine` is, as it is said: through its
    /// node's silence, what it was before, and a worker through a
    /// declaration that reads as nothing too, since one that can't be
    /// read does.
    fn said(&mut self, machine: &Machine) {
        self.here = match (self.here, &machine.declared) {
            (Here::Unjudged, _) => Here::Unjudged,
            (_, Some(declared)) if declared.is_worker() => Here::Worker,
            (_, Some(_)) => Here::Lasting,
            (Here::Asking | Here::Unsaid, None) if machine.declares_nothing => Here::Lasting,
            (here, None) => here,
        };
    }

    /// Marks that a keep has gone by, or that the other end spoke of a
    /// quest, so an end whose node has yet to answer waits on it no
    /// longer, and says whether that moved it.
    fn kept(&mut self) -> bool {
        let waited = self.here == Here::Asking;
        if waited {
            self.here = Here::Unsaid;
        }
        waited
    }

    /// Marks that the other end spoke of a quest, so one waited on is
    /// waited on no longer, nor is this end's own node, and says whether
    /// that moved either.
    fn spoke(&mut self) -> bool {
        let waited = self.there == There::Awaited;
        if waited {
            self.there = There::Unsaid;
        }
        waited | self.kept()
    }

    /// Keeps what the other end is taken to `declare` now, which stands
    /// through a short silence of its node's and goes after it, or at
    /// once where its node answered that it declares `nothing`. A worker
    /// stays one through either, as this end's own machine does
    /// ([`Self::said`]): a room whose declaration reads as nothing for
    /// one keep would otherwise be shared with as the person's own.
    fn heard(&mut self, declared: Option<&crate::declared::Declared>, nothing: bool) {
        self.there = match (declared, self.there) {
            (Some(declared), _) if declared.is_worker() => There::Worker,
            (Some(_), _) => There::Lasting,
            (None, There::Worker) => There::Worker,
            (None, _) if nothing => There::Nothing,
            (None, There::Unheard) => There::Awaited,
            (None, There::Lasting) => There::Nothing,
            (None, there) => there,
        };
    }

    /// How this end would carry quests with the other now, if it would.
    const fn now(&self) -> Option<Carrying> {
        match (self.here, self.there) {
            (Here::Unjudged, _)
            | (Here::Lasting, There::Lasting | There::Nothing)
            | (Here::Unsaid | Here::Worker, There::Lasting) => Some(Carrying::AsMade),
            (Here::Lasting, _) if matches!(self.reached, Reached::AsAWorker) => {
                Some(Carrying::AsMade)
            }
            (Here::Unsaid | Here::Worker, There::Nothing) if self.made => Some(Carrying::AsMade),
            (Here::Lasting, There::Worker | There::Unsaid) => Some(Carrying::AsWorker),
            (Here::Lasting, There::Unheard | There::Awaited)
            | (Here::Asking | Here::Unsaid | Here::Worker, _) => None,
        }
    }

    /// Moves the link's course to what either end last said, and says
    /// what moved.
    fn settle(&mut self) -> Option<Rehomed> {
        let (course, settled) = match (self.course, self.now()) {
            (Course::Waiting { let_go: false }, Some(carrying)) => {
                (Course::Carrying(carrying), Rehomed::Began(carrying))
            }
            (Course::Waiting { let_go: true }, Some(_)) => (Course::Over, Rehomed::Again),
            (Course::Carrying(began), now) if now != Some(began) => {
                (Course::Over, Rehomed::Moved(began))
            }
            _ => return None,
        };
        self.course = course;
        Some(settled)
    }

    /// Whether this end shares quests and carries none with the other
    /// now, so nothing is said or heard of one.
    const fn apart(&self) -> bool {
        matches!(self.course, Course::Waiting { .. } | Course::Over)
    }

    /// Whether this end tells the other of no more than
    /// [`stubs::MOST_FROM`] of its machine's sessions: it declares itself
    /// a worker, and the other end did too, or has yet to say its
    /// machine, which an end that takes facts does as the link opens.
    /// Never so the end that made this machine, which is its home
    /// whatever it declares, and is told every session.
    const fn tells_few(&self) -> bool {
        !self.made
            && matches!(
                (self.here, self.there),
                (Here::Worker, There::Unheard | There::Worker)
            )
    }

    /// Whether this end keeps no more than [`stubs::MOST_FROM`] of the
    /// other end's sessions, whatever it tells: both declare themselves
    /// workers, and the other end didn't make this machine. An end that
    /// keeps to this protocol tells no more ([`Self::tells_few`]), so
    /// only one that doesn't is held to it here.
    const fn keeps_few(&self) -> bool {
        !self.made && matches!((self.here, self.there), (Here::Worker, There::Worker))
    }

    /// Whether the other end has yet to say its machine, so that nothing
    /// it says goes ahead of that word ([`next_unheard`]), or has yet
    /// to say what it declares while this end refuses what it asks
    /// ([`Self::refuses_asks`]): a steer said after the facts that
    /// declare it would otherwise pass them and be refused.
    const fn unheard(&self) -> bool {
        matches!(self.there, There::Unheard) || self.refuses_asks()
    }

    /// Whether what the other end says is weighed as a worker's word,
    /// whatever its way in: it didn't make this machine and declared
    /// itself a worker, where this machine declares itself one or its
    /// node has yet to say what it declares; or it has yet to say its
    /// machine, where this machine declares itself a worker. An end
    /// that takes facts says its machine as the link opens, ahead of
    /// anything it asks, so the machine a worker works for is refused
    /// nothing for that; one that asks first is some other worker, or a
    /// build no room links with.
    ///
    /// A lasting machine weighs a worker by its way in alone, so one
    /// that costs money and is the person's own still asks of it.
    const fn hears_a_worker(&self) -> bool {
        !self.made
            && matches!(
                (self.here, self.there),
                (Here::Asking | Here::Unsaid | Here::Worker, There::Worker)
                    | (Here::Worker, There::Unheard)
            )
    }

    /// Whether what the other end asks is refused while its words are
    /// taken as a peer's: this machine declares itself a worker, and
    /// the other end, which didn't make it, said its machine and has
    /// yet to say what that declares, whether or not it went on to
    /// speak of a quest. It may be a worker whose node is slow to
    /// answer, and a room that links its siblings is asked nothing by
    /// them. The machine a worker works for made it, so it is refused
    /// nothing by this; a lasting machine that didn't is refused until
    /// it declares itself, a minute's keep at most where its node
    /// answers.
    const fn refuses_asks(&self) -> bool {
        !self.made
            && matches!(
                (self.here, self.there),
                (Here::Worker, There::Awaited | There::Unsaid)
            )
    }

    /// Marks that this end keeps its handover back, and says whether the
    /// log has yet to hear so.
    const fn keeps_back(&mut self) -> bool {
        !std::mem::replace(&mut self.held_said, true)
    }

    /// Marks that the other end's handover went unheard, and says
    /// whether the log has yet to hear so.
    const fn unheard_said(&mut self) -> bool {
        !std::mem::replace(&mut self.unheard_said, true)
    }

    /// Whether the link ends, to be made again.
    const fn over(&self) -> bool {
        matches!(self.course, Course::Over)
    }

    /// Marks that something the other end said of a quest was let go,
    /// and says whether it is the first on this link.
    fn lets_go(&mut self) -> bool {
        let first = self.course == Course::Waiting { let_go: false };
        if first {
            self.course = Course::Waiting { let_go: true };
        }
        first
    }

    /// Why this end carries no quest with `other`, where the log hasn't
    /// heard so since this end last said what it is. Nothing while the
    /// other end has yet to say its machine, which is no time at all.
    fn apart_said(&mut self, other: &str) -> Option<String> {
        let waits = matches!(self.course, Course::Waiting { .. }) && self.there != There::Unheard;
        if !waits || self.told == Some(self.here) {
            return None;
        }
        self.told = Some(self.here);
        Some(match self.here {
            Here::Asking => format!(
                "this machine's node has yet to say what it declares, so its end says nothing \
                 of a quest to {other} until it does, {other} speaks of one, or a keep of {}s \
                 has gone by",
                KEEP_EVERY.as_secs()
            ),
            Here::Unsaid => format!(
                "this machine's node has yet to say what it declares, so its end shares no \
                 quest with {other}, which hasn't declared itself no worker, until it does"
            ),
            Here::Lasting => format!(
                "{other} said its machine with nothing declared, as an end whose node has yet \
                 to answer does, so no quest is shared with it until it declares itself or \
                 speaks of one"
            ),
            _ => format!(
                "this machine declares itself a worker, and {other} hasn't declared itself no \
                 worker, so no quest is shared with it"
            ),
        })
    }

    /// What the log is told as the link ends for carrying quests with
    /// `other` otherwise than it `began`: how it carried them, how it
    /// would now, and what each end was last taken for, so a link that
    /// keeps ending says why in one line.
    fn moved_said(&self, began: Carrying, other: &str) -> String {
        let carried = |carrying| match carrying {
            Some(Carrying::AsMade) => "as the link was made",
            Some(Carrying::AsWorker) => "as with a worker",
            None => "with nobody",
        };
        format!(
            "quests were shared with {other} {}, and would be shared {} now that this machine \
             is {} and {other} is {}, so the link ends to begin again",
            carried(Some(began)),
            carried(self.now()),
            self.here.word(),
            self.there.word()
        )
    }

    /// What the log is told as the link begins `carrying` quests with
    /// `other`, where it is other than a lasting machine sharing as it
    /// was made to.
    fn began_said(&self, carrying: Carrying, other: &str) -> Option<String> {
        let here = match self.here {
            Here::Unsaid => "whose node has yet to say what this machine declares",
            _ => "a worker's",
        };
        match (self.here, self.there, carrying) {
            (Here::Unsaid | Here::Worker, There::Lasting, _) => Some(format!(
                "{other} declares itself no worker, so this end, {here}, shares its quests \
                 with it"
            )),
            (Here::Unsaid | Here::Worker, ..) => Some(format!(
                "{other} declares nothing and said in its hello that it releases this \
                 machine, as the end that made it does, so this end, {here}, shares its \
                 quests with it"
            )),
            (_, There::Unsaid, Carrying::AsWorker) => Some(format!(
                "{other} spoke of a quest having said nothing of what its machine declares, \
                 as an end whose node doesn't answer does, so until that node answers it is \
                 shared only the quests given to it, and of what it says of one only what \
                 it was given to write is taken, as with a worker, though no quest it names \
                 is taken up as one it began"
            )),
            (_, _, Carrying::AsWorker) => Some(format!(
                "{other} declares itself a worker, so it is shared only the quests given to \
                 it, and of what it says of one only what it was given to write is taken, a \
                 quest it began among them"
            )),
            (_, _, Carrying::AsMade) => None,
        }
    }
}

/// What the log is told of `say`, the first thing `other` said of a
/// quest while this end carried none with it.
fn unheard_share(other: &str, say: &Say) -> String {
    let what = match say {
        Say::Shares { .. } => "said which quests it shares",
        Say::Holds { .. } => "said what it holds of a quest",
        Say::Want { .. } => "asked for a file",
        Say::Piece { .. } | Say::File { .. } => "sent a file",
    };
    format!(
        "{other} {what}, which is let go with all it says of quests while none is shared \
         with it; a link that comes to share them ends to begin again, so each is said anew"
    )
}

/// Runs this end of a link until the other end leaves, then marks every
/// session it carried here out of reach. With `shares`, it carries the
/// files of the quests this machine shares too, and with `starting`, it
/// carries starts. Its files go at the pace this process's links were
/// given, if one was ([`share_pace::given`]).
pub async fn run(
    store: impl Store,
    membership: &impl Membership,
    connection: Connection,
    shares: Option<Places>,
    starting: Option<Starting>,
) -> io::Result<Ending> {
    let pace = share_pace::given();
    run_paced(store, membership, connection, (shares, pace), starting).await
}

/// Runs this end of a link as [`run`] does, sending the files of the
/// quests it shares at the pace given with them, or as fast as the link
/// takes them where none is.
#[expect(
    clippy::too_many_lines,
    reason = "an end's state is built in one literal, each field beside where it comes from"
)]
async fn run_paced(
    store: impl Store,
    membership: &impl Membership,
    connection: Connection,
    (shares, pace): (Option<Places>, Option<Arc<share_pace::Pace>>),
    starting: Option<Starting>,
) -> io::Result<Ending> {
    let Connection {
        reading,
        writing,
        keep: _keep,
        releases,
        worker,
        named,
        way,
        hello_within,
        ..
    } = connection;
    let mut changes = store.changes()?;
    let mut writing = Counted::new(writing, now());
    let arrived = Arc::new(AtomicI64::new(now()));
    let skipped_shares = Arc::new(AtomicBool::new(false));
    let (mut frames, _reader) =
        read_frames(reading, Arc::clone(&arrived), Arc::clone(&skipped_shares));

    let other = greet(
        &mut writing,
        &mut frames,
        (&store, membership),
        releases,
        hello_within,
    )
    .await
    .map_err(turned_away)?;
    pinned(&store, named.as_deref(), way.as_deref(), &other.machine).map_err(turned_away)?;
    if worker {
        let workers = store.clone();
        writing.reaches_worker(&other.machine, move |machine| workers.is_worker(machine));
    }
    know_how_it_runs(starting.as_ref(), &other.machine);
    let (claim, asked_before) = takeover::claimed(&store, &other.machine)
        .await
        .map_err(turned_away)?;
    let reach = reach_start(&store, &other.machine);
    // What the last link held back or let go is judged again, however long
    // ago that link was: it kept what it held within the hour of its
    // sending, and what it let go within the week ([`End::keep_held_back`]).
    let held_back = HeldBack::of(
        store
            .held_back(&other.machine, now() - millis(REACH))
            .into_iter()
            .collect(),
    );
    // As it stood before admission, which marks a machine never linked
    // as of now. Admission comes before `asked_of`: the room gate reads
    // the worker mark it sets as soon as the node can ask anything of
    // the machine, so a worker's first asks would otherwise be judged as
    // a peer's.
    let began = admitted(&store, &other.machine, worker)?;
    store::reached(&store, &other.machine);
    let (handed_on, handed) = watch::channel(None);
    let (mut asked, _reaching) = asked_of(starting.as_ref(), &other.machine, handed).await;
    let (answering, mut answered) = mpsc::unbounded_channel();
    let (runs, mut run_said) = Runs::new();
    let (starters, mut learned) = started::Starters::new();
    let inboxes = starting.as_ref().map(|starting| starting.steers.clone());
    let gates = gates_of(starting.as_ref());
    // A worker's alone: only its link lets a message wait, and what is
    // taken is labelled by the link that takes it, so a link of the
    // same name that is no worker's leaves what waited to lapse.
    let taken_up = if worker {
        waited_before(&store, &other.machine)
    } else {
        waiting::Waiting::default()
    };
    let mut end = End {
        store,
        here: membership.hello().machine,
        realm: membership.hello().realm,
        proven: membership.proves(),
        worker,
        shows: membership.hello().shows && other.shows && !releases && !other.releases && !worker,
        handover: Handover::new(other.releases, skipped_shares),
        // Two ends that both take facts each say their machine every
        // minute, so either hearing nothing for longer knows the other
        // is gone.
        hearing: Hearing::from_now(membership.hello().facts && other.facts, began),
        arrived,
        following: inboxes.clone().map(Following::new),
        awaited_follow: None,
        inboxes,
        parked: parked_of(starting.as_ref()),
        worker_wakes: VecDeque::new(),
        held: starting.as_ref().map(|starting| starting.held.clone()),
        unstubbed: starting
            .as_ref()
            .is_some_and(|starting| starting.relays)
            .then(HashSet::new),
        untold: HashSet::new(),
        unended: BTreeSet::new(),
        health: health_of(starting.as_ref()),
        declared: declared_of(starting.as_ref()),
        heard_declared: declared_heard::DeclaredHeard::default(),
        homed: Homed::new(
            shares.is_some(),
            Here::opening(starting.is_some(), other.releases),
            There::opening(membership.hello().facts && other.facts),
            other.releases,
            Reached::by(worker),
        ),
        lender: lends_to(starting.as_ref(), worker || releases),
        housed: if matches!(
            starting
                .as_ref()
                .and_then(|starting| starting.asking.as_ref()),
            Some(Asking::Dialled)
        ) {
            Housed::ApartFromItsNode
        } else {
            Housed::InItsNode
        },
        node: starting.map(|starting| starting.node),
        handed_on,
        starters,
        answering,
        asks: HashMap::new(),
        runs,
        next_ask: 0,
        exchange: shares.map(|places| {
            let exchange = exchange_with(places, &membership.hello(), &other, worker);
            if worker {
                exchange.gating(gates.clone())
            } else {
                exchange
            }
        }),
        gates,
        outbox: outbox::Outbox::new(pace, &other.machine),
        other: other.machine.clone(),
        said: other,
        reach,
        has: HashSet::new(),
        held_back,
        routes: HashMap::new(),
        spoken: HashMap::new(),
        sent: BTreeMap::new(),
        heard_bodies: patch::Heard::default(),
        pacing: paced::Pacing::default(),
        cuts: interest::Cuts::default(),
        carried: HashSet::new(),
        unkept: BTreeMap::new(),
        waiting: taken_up,
        ending: BTreeMap::new(),
        lived: HashSet::new(),
        keeps: Keeps::of(worker || releases),
        earlier: Earlier::Uncounted,
        unnamed: Unnamed::default(),
        moving: BTreeMap::new(),
        longest_return: None,
        ended: VecDeque::new(),
        stripped: BTreeMap::new(),
        renamed: BTreeMap::new(),
        told_refused: HashSet::new(),
        told_by_id: VecDeque::new(),
        opened: now(),
        unproven: BTreeSet::new(),
        unsettled: 0,
        unsettled_next: tokio::time::Instant::now(),
        unjudged: 0,
        unjudged_next: tokio::time::Instant::now(),
        refusals: Refusals::default(),
        _claim: claim,
    };

    // A link that fails as it opens leaves as one failing later does,
    // keeping again what it took up of what waited, which it hasn't
    // judged and the store no longer keeps.
    if let Err(error) = end.open(&mut writing).await {
        end.keep_tally(&writing.tally);
        let waited = end.leave_waiting();
        let result = end.leave(Err(error));
        end.watch_left(Vec::new(), waited);
        return result;
    }
    let _handing = handing_through(&end.lender, &end.said).map(|lender| {
        hands::Handing::start(
            Arc::clone(lender),
            end.other.clone(),
            end.runs.saying.clone(),
            end.worker,
        )
    });

    let (mut keeping, mut looking) = paces();
    let mut queued = VecDeque::new();
    let (store, other_machine) = (end.store.clone(), end.other.clone());
    let carrying = async {
        loop {
            let step = tokio::select! {
                frame = pull(&mut queued, &mut frames, end.homed.unheard()) => match frame {
                    Some(Ok(frame)) => end.hear(frame, &mut writing).await,
                    Some(Err(error)) => Err(error),
                    None => break Ok(Ending::Left),
                },
                _ = keeping.tick() => end.keep(&mut writing).await,
                Some(ask) = next(&mut asked) => end.ask(ask, &mut writing).await,
                Some((ask, reply)) = answered.recv() => {
                    end.answered(ask, reply, &mut writing).await
                }
                Some(said) = run_said.recv() => end.run_said(said, &mut writing).await,
                Some(found) = learned.recv() => end.learned(found, &mut writing).await,
                _ = looking.tick() => end.look(&mut writing).await,
                () = paced::until(end.pacing.due()) => end.send_presence(&mut writing).await,
                () = own_health::moved(&mut end.health.told) => {
                    end.send_machine(&mut writing).await
                }
                next = end.outbox.next() => match next {
                    Ok(outbox::Next::Goes(frame)) => send(&mut writing, &frame).await,
                    Ok(outbox::Next::Read(wanted)) => end.read(wanted, &mut writing).await,
                    Err(error) => Err(error),
                },
                gathered = changes.gathered() => match gathered {
                    Some(gathered) => end.changed_all(gathered, &mut writing).await,
                    None => break Ok(Ending::Left),
                },
            };
            if let Err(error) = step {
                break Err(error);
            }
            if end.handover.done {
                break Ok(Ending::HandedOver);
            }
            if end.homed.over() {
                break Ok(Ending::Left);
            }
        }
    };
    // Raced whole, so a link held in a write that never goes through
    // still lets its claim go to a newer one at once.
    let result = tokio::select! {
        result = carrying => result,
        () = takeover::superseded(&store, &other_machine, asked_before) => Err(io::Error::new(
            io::ErrorKind::ConnectionAborted,
            format!("a newer link with {other_machine} took over"),
        )),
    };
    end.keep_tally(&writing.tally);
    end.keep_held_back();
    let waited = end.leave_waiting();
    let held = end.leave_held();
    let result = end.leave(result);
    end.watch_left(held, waited);
    result
}

/// The messages of `machine`'s that waited for a presence as its last
/// link ended, taken up to be judged by this one as its presences
/// come and at each look, each by the time it first came, and said.
/// A link takes them up holding the machine's claim, so one link
/// judges each.
fn waited_before(store: &impl Store, machine: &str) -> waiting::Waiting {
    let mut waiting = waiting::Waiting::default();
    // More than one link holds are kept only where a link ended with
    // some still kept, which none does as links take turns today:
    // the oldest then go, said, as when too many wait on one link.
    let let_go: Vec<String> = (store.take_waited(machine, None).into_iter())
        .filter_map(|(came, id, body)| waiting.hold(came, id, body))
        .map(|id| cut(&id))
        .collect();
    let ids: Vec<String> = waiting.ids().iter().map(|id| cut(id)).collect();
    if !ids.is_empty() {
        said!(
            "the link with {machine} takes up {} of its messages that waited for a presence \
             as its last link ended: {}",
            ids.len(),
            ids.join(", ")
        );
    }
    if !let_go.is_empty() {
        said!(
            "{} more of {machine}'s messages waited as its links ended than the {} a link \
             holds, so the oldest aren't taken up: {}",
            let_go.len(),
            waiting::MOST,
            let_go.join(", ")
        );
    }
    waiting
}

/// When a link keeps what it said, a minute on since the start has just
/// said all of it, and when it looks at what it carries.
fn paces() -> (tokio::time::Interval, tokio::time::Interval) {
    let keeping = tokio::time::interval_at(tokio::time::Instant::now() + KEEP_EVERY, KEEP_EVERY);
    // A look that ran long is followed a whole look later, never by the
    // looks it missed back to back.
    let mut looking = tokio::time::interval(LOOK_EVERY);
    looking.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    (keeping, looking)
}

/// The next of what `asked` holds, or never when there is none.
async fn next<T>(asked: &mut Option<mpsc::UnboundedReceiver<T>>) -> Option<T> {
    match asked {
        Some(asked) => asked.recv().await,
        None => std::future::pending().await,
    }
}

/// How many of the other end's frames waiting are looked through at
/// once, for newer facts and for frames that go ahead of shares, so a
/// long queue still lets the link's other work in between.
const FRAMES_LOOKED_THROUGH: usize = 1024;

/// The other end's next frame, from `queued` and what waits in `frames`,
/// taken as [`next_waiting`] takes it, or as [`next_unheard`] does
/// while that end is `unheard`: it has yet to say its machine, or
/// what it declares while what it asks is refused
/// ([`Homed::unheard`]), for the whole of a link whose other end
/// never declares. It is cancel safe, as `select!`
/// needs: nothing is taken from `frames` but in the wait for its next,
/// and what is taken is kept in `queued` until it is pulled.
async fn pull(
    queued: &mut VecDeque<io::Result<Frame>>,
    frames: &mut mpsc::UnboundedReceiver<io::Result<Frame>>,
    unheard: bool,
) -> Option<io::Result<Frame>> {
    if queued.is_empty() {
        queued.push_back(frames.recv().await?);
    }
    while queued.len() < FRAMES_LOOKED_THROUGH
        && !queued.back().is_some_and(Result::is_err)
        && let Ok(frame) = frames.try_recv()
    {
        queued.push_back(frame);
    }
    if unheard {
        next_unheard(queued)
    } else {
        next_waiting(queued)
    }
}

/// The next of the frames `queued` by an end that has yet to say its
/// machine: as [`next_waiting`] takes it, by the one list of what goes
/// ahead of shares ([`heard_ahead`]), but that nothing goes ahead of
/// facts. An end says its machine after its Have and before its
/// sessions, and what that machine declares decides how all it says
/// after is weighed ([`Homed::hears_a_worker`]). Its sessions and its
/// words went ahead of those facts wherever they were read in one
/// breath with them, so a lasting machine that linked a worker it
/// never made was heard as a worker until they were taken: a session
/// it relayed was dropped, and a steer was refused.
fn next_unheard(queued: &mut VecDeque<io::Result<Frame>>) -> Option<io::Result<Frame>> {
    let unshared = queued
        .iter()
        .position(|frame| !matches!(frame, Ok(Frame::Share(_))));
    let at = match unshared {
        Some(at) if queued[at].as_ref().is_ok_and(heard_ahead) => at,
        _ => 0,
    };
    queued.remove(at)
}

/// The next of the frames `queued`, in the order they came, but for two
/// things. A frame that waits only behind shares and facts goes ahead of
/// them, if it is [`heard_ahead`]: each share is an act on the disk, which
/// took seconds apiece on a machine at load 247 on 2026-11-26, and a
/// cloud machine pulling scratch said hundreds, so a start's answer and
/// the machine's sessions waited behind them for many minutes, and the
/// starts there were given up on although they ran. Facts are passed
/// too, since the other end says them every minute, so an answer would
/// otherwise wait behind every share said before the latest. Shares and
/// facts keep their order between them, and what is not heard ahead its
/// place behind them; only the first frame that is neither is looked
/// at, so those keep the order they were said in too. And where
/// facts are taken, the newest waiting before the next share or
/// handover are taken in their place and the older left out: facts are
/// said whole every time, so a link whose node fell behind, as one did
/// by 49 minutes on 2026-11-21, catches up on what its machine is now
/// rather than on what it was. Facts said after a share or a handover
/// wait for it, since what a machine declares decides which shares are
/// heard, and the handover lets the machine go once the shares before
/// it are.
fn next_waiting(queued: &mut VecDeque<io::Result<Frame>>) -> Option<io::Result<Frame>> {
    let unshared = queued
        .iter()
        .position(|frame| !matches!(frame, Ok(Frame::Share(_) | Frame::Machine(_))));
    let at = match unshared {
        Some(at) if queued[at].as_ref().is_ok_and(heard_ahead) => at,
        _ => 0,
    };
    let next = queued.remove(at)?;
    if !matches!(next, Ok(Frame::Machine(_))) {
        return Some(next);
    }
    let waited_on = queued
        .iter()
        .position(|frame| matches!(frame, Ok(Frame::Share(_) | Frame::HandedOver)))
        .unwrap_or(queued.len());
    let newest = queued
        .range(..waited_on)
        .rposition(|frame| matches!(frame, Ok(Frame::Machine(_))));
    let next = match newest {
        Some(newest) => queued.remove(newest).unwrap_or(next),
        None => next,
    };
    // The older facts before what is waited on go, and those after it
    // wait. Where the newest was taken, what is waited on moved up a
    // place, and it is no facts, so the bound needs no moving.
    let mut at = 0;
    queued.retain(|frame| {
        let kept = at >= waited_on || !matches!(frame, Ok(Frame::Machine(_)));
        at += 1;
        kept
    });
    Some(next)
}

/// Whether `frame`, the first waiting that is neither a share nor
/// facts, is heard ahead of the shares and facts before it: whatever
/// reads nothing a share brings. Every frame is named, so one added
/// later is weighed here.
///
/// What the other end says of its sessions and its answers go ahead
/// ([`jumps_shares`]), and so does what it asks, but for a start, a
/// carry and a run. Until 5 December 2026 every ask kept its place, so
/// a steer the person typed to a session on a machine taking a quest's
/// scratch waited behind every share said before it. A steer, an end,
/// an update or a take, a lend and what a machine hands another, and
/// what stops a run or a lend find nothing in a share, nor do the
/// talks the other end follows and the carries it tells of.
///
/// A start keeps its place, since a carried session's start must find
/// the shares said before it written, and a carry, which hands a quest
/// on as this end then holds it. A run does too, whether it names a
/// quest or not: the node judges it by the ledger of its quest and of
/// each quest whose sessions hold the tree it runs in, and a share of
/// any kind may write those, the word of what the other end holds, its
/// ask for a file, and the first file written of a record kept aside.
/// The end that sends lets a run pass a file ([`outbox`]), since
/// holding it there would send the file's bytes ahead of their pace;
/// waiting for a share already here costs none. So does a handover,
/// said once its shares are, the word of what the other end has, a
/// second hello, and a frame that couldn't be read, so a link ends
/// where it broke.
///
/// What keeps its place holds what was said after it, so a steer said
/// after a run or a start still waits for the shares before that one.
const fn heard_ahead(frame: &Frame) -> bool {
    match frame {
        Frame::Message { .. }
        | Frame::Presence { .. }
        | Frame::Patch { .. }
        | Frame::Ended { .. }
        | Frame::Replies(_)
        | Frame::Ran { .. }
        | Frame::Taken { .. }
        | Frame::Lent { .. }
        | Frame::Started { .. }
        | Frame::Steer { .. }
        | Frame::Update { .. }
        | Frame::Take { .. }
        | Frame::End { .. }
        | Frame::Unrun { .. }
        | Frame::Lend { .. }
        | Frame::Unlend { .. }
        | Frame::Hands(_)
        | Frame::Follow { .. }
        | Frame::Carries { .. } => true,
        Frame::Hello(_)
        | Frame::Have { .. }
        | Frame::Share(_)
        | Frame::Machine(_)
        | Frame::Start { .. }
        | Frame::Carry { .. }
        | Frame::Run { .. }
        | Frame::HandedOver => false,
    }
}

/// Whether `frame` asks something of the end that hears it: a start, a
/// steer, an update, a build to take, a carry, an end, a run, or its
/// talks to follow. What stops a run or a lend asks nothing new, and a
/// lend is answered by this machine's lender, which knows the other end
/// by its link.
const fn asks(frame: &Frame) -> bool {
    matches!(
        frame,
        Frame::Start { .. }
            | Frame::Steer { .. }
            | Frame::Update { .. }
            | Frame::Take { .. }
            | Frame::Carry { .. }
            | Frame::End { .. }
            | Frame::Run { .. }
            | Frame::Follow { .. }
    )
}

/// Whether `frame` is what an end says of its sessions or its answer to
/// what the other end asked, none of which a share or the facts said
/// before can be waiting for: as it is said it is sent at once, never
/// kept behind the shares that wait ([`End::say`]), and as it is heard
/// it goes ahead of those before it ([`heard_ahead`]). A message may
/// land before a quest file said ahead of it, which a reader takes as
/// written apart in time, as it is.
const fn jumps_shares(frame: &Frame) -> bool {
    matches!(
        frame,
        Frame::Message { .. }
            | Frame::Presence { .. }
            | Frame::Patch { .. }
            | Frame::Ended { .. }
            | Frame::Replies(_)
            | Frame::Ran { .. }
            | Frame::Taken { .. }
            | Frame::Lent { .. }
            | Frame::Started { .. }
    )
}

/// The task reading a link's frames, stopped when this end of the link is,
/// so the stream it reads is let go with the rest of the link.
struct Reader(tokio::task::JoinHandle<()>);

impl Drop for Reader {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Reads the other end's frames in a task of their own, until it leaves or
/// sends a line that isn't one, keeping in `arrived` when the last came:
/// the other end is heard as its words arrive, not only once the link's
/// own work reaches them, which may be held minutes behind a quest it
/// shares. A frame after the hello of a kind this end doesn't know is
/// skipped ([`unread`]), said once a link for each of the first
/// [`SKIPS_SAID`] kinds, and a skipped share is kept in `skipped_shares`,
/// since it may have named a file this end then never hears of.
fn read_frames(
    reading: Box<dyn AsyncRead + Unpin + Send>,
    arrived: Arc<AtomicI64>,
    skipped_shares: Arc<AtomicBool>,
) -> (mpsc::UnboundedReceiver<io::Result<Frame>>, Reader) {
    let (sender, frames) = mpsc::unbounded_channel();
    let task = tokio::spawn(async move {
        let mut lines = BufReader::new(reading).lines();
        // The machine the first frame named, once one has been read: the
        // hello's own word, before the link admits it.
        let mut greeted: Option<String> = None;
        let mut skipped = Skipped::default();
        loop {
            let line = lines.next_line().await;
            arrived.fetch_max(now(), Ordering::Relaxed);
            let frame = match line {
                Ok(Some(line)) => match serde_json::from_str(&line) {
                    Ok(frame) => Ok(frame),
                    // Before the first frame is read, nothing is skipped.
                    Err(error) => match greeted.as_deref().zip(unread(&line)) {
                        Some((machine, unread)) => {
                            if let Unread::Share(_) = unread {
                                // Set before the next frame is sent on, so
                                // the link reads it by then.
                                skipped_shares.store(true, Ordering::Relaxed);
                            }
                            if let Some(said) = say_skipped(machine, &unread, &mut skipped) {
                                said!("{said}");
                            }
                            continue;
                        }
                        None => Err(io::Error::new(io::ErrorKind::InvalidData, error)),
                    },
                },
                Ok(None) => return,
                Err(error) => Err(error),
            };
            if greeted.is_none() {
                greeted = Some(match &frame {
                    Ok(Frame::Hello(hello)) => hello.machine.clone(),
                    _ => "the other end".to_owned(),
                });
            }
            let failed = frame.is_err();
            if sender.send(frame).is_err() || failed {
                return;
            }
        }
    });
    (frames, Reader(task))
}

/// How many kinds of skipped frame a link says, each once: past them a
/// link says only that there are more, so an end sending ever new kinds
/// grows neither this end's memory nor its log.
const SKIPS_SAID: usize = 8;

/// How much of the other end's word, a kind or its machine's name, a
/// skip says and keeps.
const WORD_SHOWN: usize = 40;

/// The kinds of frame a link has skipped, each cut to [`WORD_SHOWN`], and
/// whether it has said that there are more than it keeps.
#[derive(Default)]
struct Skipped {
    kinds: HashSet<String>,
    more: bool,
}

/// What to log of `machine` sending `unread`, which this end skips: a line
/// the first time a link meets its kind, and one more past
/// [`SKIPS_SAID`] kinds, that there are others. The kind and the machine
/// are the other end's words, so they are cut short and quoted, their
/// marks escaped, and can't write a line of their own into the log.
fn say_skipped(machine: &str, unread: &Unread, skipped: &mut Skipped) -> Option<String> {
    let kind = cut(&unread.to_string());
    if skipped.more || skipped.kinds.contains(&kind) {
        return None;
    }
    let machine = cut(machine);
    if skipped.kinds.len() == SKIPS_SAID {
        skipped.more = true;
        return Some(format!(
            "{machine:?} sent more kinds of frame this node can't read, skipped unsaid"
        ));
    }
    let said = format!(
        "{machine:?} sent a frame of a kind this node doesn't know, {kind:?}, so it skips \
         each it sends; update this node to read them"
    );
    skipped.kinds.insert(kind);
    Some(said)
}

/// The names what waits of a worker's is judged by before it is judged
/// whole, each in lower case, as one reading of presence has them
/// ([`End::named`]).
#[derive(Default)]
struct Named {
    /// Every name a session of the worker's, or one standing
    /// elsewhere, answers to: a message signed with none of them has
    /// no presence to be judged by, so it waits on.
    any: HashSet<String>,
    /// Each name a session standing elsewhere answers to, with that
    /// session and the machine it lives through, none where here.
    elsewhere: HashMap<String, (String, Option<String>)>,
    /// Each name a session of the worker's is kept without, as one
    /// elsewhere holds it ([`End::stripped`]).
    without: HashSet<String>,
}

impl Named {
    /// Whether `name`, which one that waits is signed with, is a
    /// session's elsewhere while none of the worker's is yet kept
    /// without it. Refused now, its words would go no further and
    /// nobody would be told, since only a session kept without the
    /// name is ([`End::tell_refused`]); and which comes first, a look
    /// or the worker's presence listing the name, is chance. So it
    /// waits on for that presence as it would for its own, within its
    /// time.
    fn untold(&self, name: &str) -> bool {
        self.elsewhere.contains_key(name) && !self.without.contains(name)
    }
}

/// The first [`WORD_SHOWN`] characters of `word`.
fn cut(word: &str) -> String {
    word.chars().take(WORD_SHOWN).collect()
}

/// A waiting message's `id` as a line says it: whole where the mesh
/// could have written it ([`quoted`]), so a search finds each line of
/// its story, and otherwise cut as any word another end says is, and
/// said to be cut, so two that begin alike aren't read as one.
fn id_said(id: &str) -> String {
    if quoted(id) {
        id.to_owned()
    } else {
        format!("{} (cut from {} bytes)", cut(id), id.len())
    }
}

/// A frame this end can't read but the link can carry on past, by its
/// kind.
#[derive(Debug, PartialEq, Eq)]
enum Unread {
    /// A frame of a kind this end doesn't know.
    Frame(String),
    /// A share of a kind this end doesn't know.
    Share(String),
}

impl fmt::Display for Unread {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Frame(kind) => f.write_str(kind),
            Self::Share(kind) => write!(f, "Share {kind}"),
        }
    }
}

/// What `line` is, where it is a frame this end can't read but the link
/// can carry on past: a frame, from an end newer than this one, of a kind
/// this end doesn't know, or a share of a kind it doesn't (PROTOCOL.md, A
/// Link). None for a line that isn't a frame at all, and for a frame of a
/// kind this end knows whose body it can't read, which may be one an ask
/// waits on: either ends the link.
fn unread(line: &str) -> Option<Unread> {
    let frame = serde_json::from_str::<Variant<IgnoredAny>>(line).ok()?;
    if !kinds::<Frame>().contains(&frame.kind.as_str()) {
        return Some(Unread::Frame(frame.kind));
    }
    if frame.kind != "Share" {
        return None;
    }
    let share = serde_json::from_str::<Variant<Variant<IgnoredAny>>>(line)
        .ok()?
        .body?;
    (!kinds::<Say>().contains(&share.kind.as_str())).then_some(Unread::Share(share.kind))
}

/// A value as serde writes an enum's variant, read without the enum: its
/// kind, from a bare string or an object of exactly one key, and the body
/// an object holds. A key said twice is refused, where a map would keep
/// only the last, so a share of a known kind can't hide behind another.
struct Variant<B> {
    kind: String,
    body: Option<B>,
}

impl<'de, B: Deserialize<'de>> Deserialize<'de> for Variant<B> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(VariantVisitor(PhantomData))
    }
}

struct VariantVisitor<B>(PhantomData<B>);

impl<'de, B: Deserialize<'de>> serde::de::Visitor<'de> for VariantVisitor<B> {
    type Value = Variant<B>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an enum's variant")
    }

    fn visit_str<E: serde::de::Error>(self, kind: &str) -> Result<Self::Value, E> {
        Ok(Variant {
            kind: kind.to_owned(),
            body: None,
        })
    }

    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let Some((kind, body)) = map.next_entry::<String, B>()? else {
            return Err(serde::de::Error::custom("a variant names its kind"));
        };
        if map.next_key::<IgnoredAny>()?.is_some() {
            return Err(serde::de::Error::custom("a variant names one kind"));
        }
        Ok(Variant {
            kind,
            body: Some(body),
        })
    }
}

/// The variants of enum `T` by the names it reads them by, as its own
/// derive hands them to a deserializer, so the list can't drift from the
/// enum.
fn kinds<T: for<'de> Deserialize<'de>>() -> &'static [&'static str] {
    let named = Cell::new(&[][..]);
    let _ = T::deserialize(Kinds(&named));
    named.get()
}

/// A deserializer that reads nothing, keeping the variants an enum asks
/// it for ([`kinds`]).
struct Kinds<'a>(&'a Cell<&'static [&'static str]>);

impl<'de> serde::Deserializer<'de> for Kinds<'_> {
    type Error = serde::de::value::Error;

    fn deserialize_any<V: serde::de::Visitor<'de>>(self, _: V) -> Result<V::Value, Self::Error> {
        Err(serde::de::Error::custom("only an enum's variants are read"))
    }

    fn deserialize_enum<V: serde::de::Visitor<'de>>(
        self,
        _: &'static str,
        variants: &'static [&'static str],
        _: V,
    ) -> Result<V::Value, Self::Error> {
        self.0.set(variants);
        Err(serde::de::Error::custom("only its variants are read"))
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf
        option unit unit_struct newtype_struct seq tuple tuple_struct map struct identifier
        ignored_any
    }
}

/// Tells the node's asks how a command runs on `machine`, as this dial
/// that reached it says, even when a link that machine dialled holds it
/// and carries the starts.
fn know_how_it_runs(starting: Option<&Starting>, machine: &str) {
    if let Some(Asking::Kept(asks, there)) = starting.and_then(|s| s.asking.as_ref()) {
        asks.know(machine, there.clone());
    }
}

/// How long a link `machine` dialled waits for its node to take the asks
/// of `machine` ([`asked_of`]): far past the moment a node at hand takes,
/// so only a node stalled for longer has its facts go on first.
const ASKS_TAKEN_WITHIN: Duration = Duration::from_secs(5);

/// The starts this machine's node asks of `machine`, taken for this link
/// until what it answers is dropped, when the link carries the node's
/// starts: in the node's own process for a link it keeps, and over its
/// socket for one `machine` dialled. None otherwise.
///
/// A link `machine` dialled waits, up to [`ASKS_TAKEN_WITHIN`], for its
/// node to take the asks before the link goes on to say `machine`'s
/// facts, since those mark it ready: a start placed there in between
/// would otherwise find no link reaching it. A node that can't be reached
/// ends the wait at once, and is asked again as [`carried::from_node`]
/// says, while the link carries on.
///
/// What `machine` hands this one, as `handed` says it last, goes to the
/// node the way its asks come: over the node's socket from the node's own
/// process, for a link it keeps, and over the connection carrying its
/// asks, for one `machine` dialled. The node takes it from nowhere else.
async fn asked_of(
    starting: Option<&Starting>,
    machine: &str,
    handed: watch::Receiver<Option<Hands>>,
) -> (Option<mpsc::UnboundedReceiver<Ask>>, Option<Box<dyn Send>>) {
    let Some(starting) = starting else {
        return (None, None);
    };
    match &starting.asking {
        Some(Asking::Kept(asks, there)) => {
            let (asked, reaching) = asks.reach(machine, there.clone());
            let handing = hands::to_node(starting.node.clone(), machine, handed);
            (Some(asked), Some(Box::new((reaching, handing))))
        }
        Some(Asking::Dialled) => {
            let (asked, carrying, taken) =
                carried::from_node(starting.node.clone(), machine, handed);
            match tokio::time::timeout(ASKS_TAKEN_WITHIN, taken).await {
                Ok(Ok(())) => {}
                Ok(Err(_)) => said!(
                    "mycelium: the asking of the node for {machine} ended before the node took \
                     its asks; its facts go on, and a start there finds no link"
                ),
                Err(_) => said!(
                    "mycelium: the node hasn't taken its asks of {machine} through this link \
                     yet; its facts go on, and a start there may find no link until it does"
                ),
            }
            (Some(asked), Some(Box::new(carrying)))
        }
        None => (None, None),
    }
}

/// Where this machine's facts are read from: the node's own measure, for a
/// link it keeps, so both say the machine alike; the sources it was given,
/// for a link given those alone; the node itself, for a link another
/// machine dialled; the account's own for a link with no node behind it,
/// which says only facts.
fn declared_of(starting: Option<&Starting>) -> Declaring {
    match starting {
        None => Declaring::Sources(Box::new(facts::Sources::here())),
        Some(Starting {
            measure: Some(measure),
            ..
        }) => Declaring::Measured(measure.clone()),
        Some(Starting {
            sources: Some(sources),
            ..
        }) => Declaring::Sources(Box::new(sources.clone())),
        Some(Starting {
            sources: None,
            node,
            ..
        }) => Declaring::Node(node.clone()),
    }
}

/// How long an end of a link waits for its node to say what it measures
/// this machine to be. The node answers from a few small files, so one
/// slower than this is stuck, and the end says what it measures itself.
const MEASURED_WITHIN: Duration = Duration::from_secs(5);

/// What the node on `node` measures this machine to be, or none where no
/// node answers there in time, as while it restarts.
async fn measured_by(node: &std::path::Path) -> Option<Machine> {
    let asked = async {
        let (reading, mut writing) = tokio::net::UnixStream::connect(node)
            .await
            .ok()?
            .into_split();
        let mut ask = serde_json::to_vec(&crate::wire::Request::Machine).ok()?;
        ask.push(b'\n');
        writing.write_all(&ask).await.ok()?;
        let line = BufReader::new(reading).lines().next_line().await.ok()??;
        match serde_json::from_str::<Reply>(&line).ok()? {
            Ok(Response::Machine(machine)) => Some(*machine),
            _ => None,
        }
    };
    tokio::time::timeout(MEASURED_WITHIN, asked)
        .await
        .ok()
        .flatten()
}

/// Where an end of a link measures its machine and what it declares.
enum Declaring {
    /// Measured here from these sources alone, as a link with no node
    /// behind it is.
    Sources(Box<facts::Sources>),
    /// As the node keeping the link measures it, each fact it folds in
    /// among them.
    Measured(starts::Measure),
    /// From the node on this socket, asked for what it measures this
    /// machine to be, as a link another machine dialled does, since it
    /// runs apart from the node and is started by whatever SSH runs.
    Node(PathBuf),
}

/// Where this machine's parked sessions' markers are, and when it booted,
/// for an end that carries starts. None otherwise.
fn parked_of(starting: Option<&Starting>) -> Option<(PathBuf, Option<i64>)> {
    starting.map(|starting| (starting.parked.clone(), crate::node::standing::began()))
}

/// This machine's own health as a link says it, when the link carries
/// what this machine is: the node's own, for a link it keeps, or watched
/// over its socket, for one another machine dialled, which runs apart.
/// None otherwise.
fn health_of(starting: Option<&Starting>) -> OwnHealth {
    let (told, watching) =
        match starting.map(|starting| (starting, &starting.health, &starting.asking)) {
            Some((_, Some(health), _)) => (Some(health.clone()), None),
            Some((starting, None, Some(Asking::Dialled))) => {
                let (health, watching) = own_health::from_node(starting.node.clone());
                (Some(health), Some(watching))
            }
            _ => (None, None),
        };
    OwnHealth {
        told,
        _watching: watching,
    }
}

/// The lender this end hands the other its lend through, if any: only
/// one it lends through, and only to an end whose `said` hello takes
/// what is handed, since an older end would refuse each frame of it.
fn handing_through<'a>(lending: &'a Lending, said: &Hello) -> Option<&'a Arc<Lender>> {
    match lending {
        Lending::By(lender) if said.hands => Some(lender),
        _ => None,
    }
}

/// What this machine lends the other end, as `starting` says; none where
/// the link carries no starts, so every lend it asks is refused.
fn lends_to(starting: Option<&Starting>, borrows: bool) -> Lending {
    match starting.and_then(|starting| starting.lender.clone()) {
        _ if !borrows => Lending::NotToIt,
        Some(lender) => Lending::By(lender),
        None => Lending::Nothing,
    }
}

/// What this end lends the other machine: through its lender, where the
/// other end is a worker of this machine or one its way in releases, a
/// machine its node made, such as one made for the person; nothing,
/// where this machine lends nothing; or nothing to it, where it is
/// neither.
enum Lending {
    By(Arc<Lender>),
    Nothing,
    NotToIt,
}

/// The gates this machine answers its workers, if its node names any.
fn gates_of(starting: Option<&Starting>) -> Option<Arc<Gates>> {
    starting.and_then(|starting| starting.gates.clone())
}

/// Holds the other end to the name its way in pinned, `named`, if it pins
/// one, pinning the first it says where none was yet, so a machine dialled
/// as one can't say hello as another; one that does is refused, and why is
/// kept in `store`. A name pinned now is kept in `store` under `way`, what
/// names the way in past this node, so a node started again can say a
/// stop of its machine by name before any link over it comes up.
fn pinned(
    store: &impl Store,
    named: Option<&OnceLock<String>>,
    way: Option<&str>,
    said: &str,
) -> io::Result<()> {
    let Some(named) = named else {
        return Ok(());
    };
    let mut now = false;
    let pinned = named.get_or_init(|| {
        now = true;
        said.to_owned()
    });
    if pinned == said {
        if let Some(way) = way.filter(|_| now)
            && store.named_over(way).as_deref() != Some(said)
            && let Err(error) = store.keep_named_over(way, said)
        {
            said!("{said} isn't kept as the machine {way} reaches: {error}");
        }
        return Ok(());
    }
    let why = format!("{pinned} said hello as {said}, which its way in doesn't reach");
    if let Err(error) = store.refuse_link(pinned, &why) {
        said!("why {pinned} was refused isn't kept: {error}");
    }
    Err(refusal(why))
}

/// Keeps that this store is linked with `machine`, as of now where it
/// never was, and forgets why a link with it was last refused. A mark
/// already kept stays where it is, since the link's first keep, or its
/// end, keeps it where the link began until its catch-up has stood
/// ([`Hearing::linked_until`]), and a node killed before either leaves
/// it there too, so the next link still reaches back that far. When it
/// was let in is kept apart, as when the machine was last linked
/// ([`store::last_linked`]). Whether its machine is a `worker` is kept
/// from now, either way, by this end's way in alone, so what it says of
/// itself, or leaves unsaid, decides nothing, and no earlier link's
/// mark outlives it. Answers the mark as it stood before, none for a
/// machine never linked.
fn admitted(store: &impl Store, machine: &str, worker: bool) -> io::Result<Option<i64>> {
    store.mark_worker(machine, worker);
    let before = store.linked_until(machine);
    let at = now();
    if before.is_none() {
        store.mark_linked(machine, at)?;
    }
    store.mark_admitted(machine, at)?;
    if let Err(error) = store.link_admitted(machine) {
        said!("{machine} linked, but its last refusal stands: {error}");
    }
    Ok(before)
}

/// Says this end's hello, saying whether its way in `releases` the other
/// end's machine, and hears and admits the other end's, waiting on it no
/// longer than `within`, if that says how long. Why one is refused is kept
/// in `store`, for health to say while no link reaches its machine.
async fn greet(
    writing: &mut Counted<impl AsyncWrite + Unpin>,
    frames: &mut mpsc::UnboundedReceiver<io::Result<Frame>>,
    (store, membership): (&impl Store, &impl Membership),
    releases: bool,
    within: Option<Duration>,
) -> io::Result<Hello> {
    let ours = Hello {
        releases,
        ..membership.hello()
    };
    if let Err(error) = send(writing, &Frame::Hello(ours)).await {
        // An end whose hello is already here was reached, though it
        // closed before taking ours, so what its way in says next may be
        // the far machine's own words.
        return Err(match frames.try_recv() {
            Ok(Ok(Frame::Hello(_))) => error,
            _ => unheard_write(error),
        });
    }
    let other = hello(frames, within).await?;
    if let Err(why) = membership.admit(&other) {
        if let Err(error) = store.refuse_link(&other.machine, &why) {
            said!("why {} was refused isn't kept: {error}", other.machine);
        }
        // One that said hello runs, so it isn't stopped, and its refusal
        // is said as any other's is.
        store::no_longer_stopped(store, &other.machine);
        return Err(refusal(why));
    }
    Ok(other)
}

/// What an end that said `said` in its hello is too old to do of what is
/// `asked`, if it is: it carries only what it said it carries, a
/// reopening only where its node judges one too, and a run saying who
/// asked it (`asked_by`) only where its node runs that through a shell
/// reading no profile, since an older one drops who asked and runs it as
/// any agent's, through the login shell.
fn cannot_carry(asked: &Asked, said: &Hello) -> Option<&'static str> {
    let (carries, cannot) = match asked {
        Asked::Start(_) => (said.starts, "start sessions"),
        Asked::Reopen(_) => (said.starts && said.reopens, "judge a reopening"),
        Asked::Steer(_) => (said.steers, "carry steers"),
        Asked::Update => (said.updates, "be asked to update"),
        Asked::Take(_) => (said.takes, "be asked to take a build"),
        Asked::Run(run, _) if run.asked_by.is_some() => (
            said.runs && said.plain_runs,
            "run the person's command without its home's profile and tools",
        ),
        Asked::Run(..) => (said.runs, "run commands"),
        Asked::Lend(..) => (said.lends, "lend model calls"),
        Asked::Carry { .. } => (said.carries, "carry sessions"),
        Asked::End {
            by: hold::end::Asker::Starter(_),
            ..
        } => (said.ends && said.ends_starts, "end a start for its starter"),
        Asked::End {
            by: hold::end::Asker::Orphaned(_),
            ..
        } => (
            said.ends && said.ends_starts && said.ends_orphans,
            "end a start for its ended starter's orchestrator",
        ),
        Asked::End { .. } => (said.ends, "end held sessions"),
    };
    (!carries).then_some(cannot)
}

/// The other end's hello, which must come first, and within `within` if
/// it says how long.
async fn hello(
    frames: &mut mpsc::UnboundedReceiver<io::Result<Frame>>,
    within: Option<Duration>,
) -> io::Result<Hello> {
    let first = match within {
        Some(within) => tokio::time::timeout(within, frames.recv())
            .await
            .map_err(|_| {
                io::Error::new(
                    io::ErrorKind::TimedOut,
                    Unanswered(format!("the other end said nothing within {within:?}")),
                )
            })?,
        None => frames.recv().await,
    };
    match first {
        Some(Ok(Frame::Hello(other))) => Ok(other),
        Some(Ok(_)) => Err(refusal("the other end didn't say hello first".to_owned())),
        Some(Err(error)) => Err(error),
        // Why is the dial's to say, as SSH does on its own error output: a
        // machine it can't find, a key refused, or no mycelium there.
        None => Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            ClosedUnheard("the other end closed before saying hello".to_owned()),
        )),
    }
}

/// The other end closed before it said hello, so no link came up, in
/// the words that say how.
#[derive(Debug)]
struct ClosedUnheard(String);

impl fmt::Display for ClosedUnheard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ClosedUnheard {}

/// The other end said nothing within the time it has to say hello, so no
/// link came up, in the words that say how long.
#[derive(Debug)]
struct Unanswered(String);

impl fmt::Display for Unanswered {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Unanswered {}

/// The link was turned away as it began, before it stood: its hello was
/// refused, said another machine than its way in reaches, or its claim
/// to the machine wasn't had, in the words that say which.
#[derive(Debug)]
struct TurnedAway(String);

impl fmt::Display for TurnedAway {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for TurnedAway {}

/// `error`, which ended a link as it began, marked as ending it before
/// it stood ([`never_stood`]); one that says no link came up at all
/// ([`never_up`]) says so already and is left as it is.
fn turned_away(error: io::Error) -> io::Error {
    if never_up(&error) {
        return error;
    }
    io::Error::new(error.kind(), TurnedAway(error.to_string()))
}

/// Our hello, written to an end that closed before it was taken, which
/// is a way in that ended before any link came up, as a provider's that
/// says its machine is gone and exits may.
fn unheard_write(error: io::Error) -> io::Error {
    if matches!(
        error.kind(),
        io::ErrorKind::BrokenPipe | io::ErrorKind::ConnectionReset
    ) {
        let words = format!("the other end closed before our hello was taken: {error}");
        io::Error::new(error.kind(), ClosedUnheard(words))
    } else {
        error
    }
}

/// What a link's failure, `error`, says, each control and format character
/// escaped as [`crate::declared::controls_escaped`] does. It can quote the
/// other end's words, as the exchange's error naming a file it sent does,
/// so a line saying it can't be started or turned by them.
#[must_use]
pub fn failure_said(error: &io::Error) -> String {
    crate::declared::controls_escaped(&error.to_string())
}

/// Whether a link ended in `error` because the other end closed before
/// it said hello, so no link ever came up. Only then is what the way in
/// said its own, as a provider says before it dials, rather than what a
/// machine it reached said once there.
#[must_use]
pub fn closed_unheard(error: &io::Error) -> bool {
    error
        .get_ref()
        .is_some_and(<dyn std::error::Error + Send + Sync>::is::<ClosedUnheard>)
}

/// Whether a link ended in `error` before it came up: the other end
/// closed before it said hello, or said nothing within its time to.
#[must_use]
pub fn never_up(error: &io::Error) -> bool {
    closed_unheard(error)
        || error
            .get_ref()
            .is_some_and(<dyn std::error::Error + Send + Sync>::is::<Unanswered>)
}

/// Whether a link ended in `error` before it stood: none came up
/// ([`never_up`]), or the other end answered and the link was turned
/// away as it began, its hello refused or its machine not the one its
/// way in reaches. A link that stood and then failed isn't one.
#[must_use]
pub fn never_stood(error: &io::Error) -> bool {
    never_up(error)
        || error
            .get_ref()
            .is_some_and(<dyn std::error::Error + Send + Sync>::is::<TurnedAway>)
}

/// A living session's presence as last sent, judged by what of it far
/// readers read, and the starter compared too, so a presence goes again
/// once its node names one.
type Sent = paced::Said;

/// This machine's living sessions by id, each with its presence and the id
/// a holder here keeps it by, if one does.
type Living = BTreeMap<String, (Arc<Value>, Option<String>)>;

/// Where an end runs, which says whether its node sees the link drop.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Housed {
    /// In its node, as a link the node keeps, so the node sees the drop as
    /// it is.
    InItsNode,
    /// Apart from its node, as a link another machine dialled, in a
    /// process SSH started, which may run on while the node is stopped.
    ApartFromItsNode,
}

/// This end of a link, and what it knows of the other.
struct End<S> {
    store: S,
    /// This end's machine.
    here: String,
    /// The realm the link is in, which hears what this end's machine
    /// declares of it alone.
    realm: String,
    /// Whether the other end is proven to be its machine, so may ask this
    /// one to update.
    proven: bool,
    /// Whether the other end is a worker, which asks nothing of this
    /// machine and speaks only for its own sessions ([`Connection::worker`]).
    worker: bool,
    /// Whether the two ends tell each other of the carries their nodes
    /// ordered: both said they do, neither releases the other, and the
    /// other isn't a worker, since quest ids and reasons aren't work.
    shows: bool,
    /// Where either machine's handover stands.
    handover: Handover,
    /// When this end last heard the other, and whether it should have.
    hearing: Hearing,
    /// When the other end's last frame arrived, as the task reading them
    /// keeps it ([`read_frames`]).
    arrived: Arc<AtomicI64>,
    /// This machine's sessions' steer inboxes, if this end carries steers.
    inboxes: Option<PathBuf>,
    /// Where the harness keeps this machine's parked sessions' markers,
    /// for an end its node keeps or a machine dialled, so a message
    /// carried in wakes the parked sessions it gives a turn
    /// ([`crate::wake`]); and when this machine booted, before which a
    /// marker names a holder that is gone.
    parked: Option<(PathBuf, Option<i64>)>,
    /// When, in milliseconds since the epoch, each session this end woke in
    /// the last minute was woken, kept only for a worker's link, which
    /// wakes at most [`crate::wake::WORKER_WAKES`] a minute.
    worker_wakes: VecDeque<i64>,
    /// The talks this end carries back to the other.
    following: Option<Following>,
    /// The talks the other end asked to follow while what it asks was
    /// refused, kept until it says what it declares
    /// ([`Self::follow_awaited`]).
    awaited_follow: Option<Vec<crate::steer::Talk>>,
    /// Where this end runs, in its node or apart from it.
    housed: Housed,
    /// This machine's node's socket, which starts asked of it go to.
    node: Option<PathBuf>,
    /// What the other end handed this machine last, which goes to its
    /// node as [`asked_of`] says.
    handed_on: watch::Sender<Option<Hands>>,
    /// What answers the lends the other end asks of this machine: a
    /// worker, or a machine this end's way in releases
    /// ([`Connection::releases`]), which a provider's program reaches and
    /// this machine pays for, though its node made it for the person.
    lender: Lending,
    /// The gates this machine answers for the workers it names, which
    /// are the one start a worker may ask of it ([`crate::gate`]).
    gates: Option<Arc<Gates>>,
    /// Who started this machine's held sessions, as its node's book says,
    /// said beside their presences.
    starters: started::Starters,
    /// Where the answers to starts asked of this machine go, to be sent.
    answering: mpsc::UnboundedSender<(u64, Reply)>,
    /// Starts asked of the other machine and not yet answered.
    asks: HashMap<u64, oneshot::Sender<Reply>>,
    /// The runs and lends this end carries, either way.
    runs: Runs,
    next_ask: u64,
    other: String,
    /// What the other end said of itself in its hello: what it hears of
    /// and carries.
    said: Hello,
    reach: i64,
    has: HashSet<String>,
    /// The messages held back from the other end, and those let go or
    /// aged out of it.
    held_back: HeldBack,
    /// What each session the other end sent says messages reach it by,
    /// as it last said, so the messages held back are judged again only
    /// when that moves.
    routes: HashMap<String, Value>,
    /// What each session of its own a worker sent says it is reached by
    /// ([`usable::Reached`]), as it last said and before any of it was
    /// judged, so a message for a peer no presence names goes to the
    /// worker whose session says that address, whatever was kept of its
    /// presence. No more than [`MOST_SPOKEN`] sessions' are held.
    spoken: HashMap<String, usable::Reached>,
    /// Each living session's presence and leases, as last sent.
    sent: BTreeMap<String, Sent>,
    /// Each living session's presence as last heard, so a patch the other
    /// end sends of one is made whole.
    heard_bodies: patch::Heard,
    /// When each session's presence last went, and those held back
    /// until their pace allows.
    pacing: paced::Pacing,
    /// What a worker reads of each session's presence, as last cut
    /// ([`interest`]); none is cut for an end that isn't a worker.
    cuts: interest::Cuts,
    /// The realm's folder of held sessions on this machine, if this end
    /// says which hold its sessions.
    held: Option<PathBuf>,
    /// The sessions whose presence this link put in the store and no
    /// end of theirs has taken out since: what this link remembers of
    /// its own puts, not what the store keeps through the machine,
    /// which an earlier link's puts are part of too
    /// ([`Self::kept_through`]).
    carried: HashSet<String>,
    /// The presences the other end sent that the store refused, each
    /// with its leases, by session: one that still lives here, carried
    /// there before it ended here, or one a third machine's record still
    /// holds, carried from there. The other end says a presence only as
    /// it changes, so each is put again as the sessions the store holds
    /// move, and stands once the record standing for it has gone.
    unkept: BTreeMap<String, (Value, Option<Vec<Value>>)>,
    /// A worker's messages whose senders held no presence through it as
    /// they came, each judged again as its presences come and at each
    /// look, and let go once it has waited long enough ([`waiting`]).
    waiting: waiting::Waiting,
    /// The sessions a worker said ended, or had and left out of a Have,
    /// that this end, a home node's, hasn't yet let go ([`HeldEnd`]). A
    /// worker's node on an older build reads its own fenced session as
    /// ended for a moment and says it again, and one replaced as it
    /// runs opens its link with no session to name until each says its
    /// presence again; an end carried out at once had every machine
    /// see the session go and come back. So each is held
    /// [`ENDS_AFTER`], and dropped where the session returns first
    /// ([`Self::returned`]); it is carried out at the first look after,
    /// though not while a word of its session waits to be judged
    /// ([`Self::unkept`]), which settles it. One that can't be carried
    /// out is tried again, ever less often. Those held as the link
    /// ends outlive it ([`Self::leave_held`]). Only a session the
    /// store keeps through this machine's link is here
    /// ([`Self::kept_through`]), so a worker can't fill it.
    ending: BTreeMap<String, HeldEnd>,
    /// The sessions the store kept through this machine as its Have
    /// came, which the Have named as living: ones an earlier link
    /// left, whose end is one to hold though this link has put no
    /// presence of them yet ([`Self::kept_through`]). Every other the
    /// store kept then has its end held from the Have, or at any end
    /// but a home node's is let go as the Have comes. They count
    /// against what a worker keeps of another worker's
    /// ([`Self::past_few`]).
    lived: HashSet<String>,
    /// How many of the other end's sessions this end keeps, and whether
    /// the log has heard of one left out ([`Self::past_few`]).
    keeps: Keeps,
    /// Whether what an earlier link left in the store through the other
    /// end's machine is counted among `lived`: its Have settles that,
    /// and a link that opens with none counts it once
    /// ([`Self::count_left`]).
    earlier: Earlier,
    /// How the sessions a Have left unnamed have fared since, said in
    /// one line once the last of them is settled
    /// ([`Self::unnamed_settled`]).
    unnamed: Unnamed,
    /// The sessions a worker spoke for while each stood through
    /// another worker ([`Moving`]): its word waits among the unkept
    /// for that one's end, no longer than [`MOVES_WITHIN`], and one
    /// that waited its time out is remembered, so saying it again
    /// starts no new wait. At most [`MOST_MOVING`].
    moving: BTreeMap<String, Moving>,
    /// The longest a session a worker said had ended took to return,
    /// said as it grows, so the log holds the measure the hold is sized
    /// by without a line for every return.
    longest_return: Option<Duration>,
    /// The sessions whose held end this end carried out as its time
    /// came, within [`RETURN_WATCHED`], the latest [`MOST_ENDED`] of
    /// them, each with when its end first came: a presence of one kept
    /// after says how long the session took to return, and how far
    /// past the hold that was.
    ended: VecDeque<(String, tokio::time::Instant)>,
    /// The names each of a worker's sessions was kept without, as another
    /// session holds them ([`kept_named`]), by session: a word it signs
    /// with one is refused, so the session is told ([`Self::tell_refused`]).
    stripped: BTreeMap<String, Vec<String>>,
    /// The presence each of those sessions last said, whole, so it is
    /// judged again as the sessions here move, and a name it was kept
    /// without comes back to it once no other session holds that name
    /// ([`Self::names_back`]): the other end says it again only as it
    /// changes, and an idle session doesn't.
    renamed: BTreeMap<String, Frame>,
    /// Each session told its words signed with a name went no further,
    /// with that name, so what it said before the link opened is told
    /// once for as long as the link stands ([`Self::tell_refused`]).
    told_refused: HashSet<(String, String)>,
    /// Each telling this link wrote by a word's id in the last minute,
    /// with when: a word said again within it is told once, and no more
    /// than [`TOLD_A_MINUTE`] are written so.
    told_by_id: VecDeque<(i64, String)>,
    /// When this link opened, in milliseconds of the wall clock, which
    /// tells a worker's word said since from one its catch-up brings.
    opened: i64,
    /// Each session the other end wasn't told of as a stub and the log
    /// was told why, so it is said once for as long as the link stands;
    /// none where this end's node is another's worker, so tells no link
    /// of the sessions living through its others ([`stubs`]).
    unstubbed: Option<HashSet<String>>,
    /// Each of this machine's sessions the other end, a worker as this
    /// one is, isn't told of now, being past the most it is told
    /// ([`Self::fewer`]), so the log hears of each once while it is.
    untold: HashSet<String>,
    /// Those of them this link never told, left out while the other end
    /// had yet to say its machine: each is said ended once that end is
    /// heard to be a worker ([`Self::retell`]), and never where it
    /// isn't one, which is told them instead.
    unended: BTreeSet<String>,
    /// The unkept a worker said while what judges them couldn't be read:
    /// each gets in only once the carries told say this machine's node
    /// carried its session to the other end, and is dropped where they
    /// say it didn't, since judged later, against what stands then, a
    /// session that has ended here would let any worker take its name.
    unproven: BTreeSet<String>,
    /// How many passes over a worker's unkept presences in a row left
    /// them as presence moved through each reading: while any did, each
    /// look puts them again, as the move may have told this end nothing.
    unsettled: u32,
    /// When a look next puts them again while [`Self::unsettled`] says a
    /// pass gave up, later the more passes in a row did.
    unsettled_next: tokio::time::Instant,
    /// How many passes in a row kept a worker's unkept because the carries
    /// told couldn't be read: while any did, looks put them again, as a
    /// read that fails and then passes changes no file.
    unjudged: u32,
    /// When a look next puts them again while [`Self::unjudged`] says a
    /// pass couldn't judge them.
    unjudged_next: tokio::time::Instant,
    /// The presences the other end sent that the store refused as not
    /// its to say, and that the log was told of.
    refusals: Refusals,
    exchange: Option<Exchange>,
    /// What this end has still to say of the quests it shares, each
    /// waiting on the pace its node's links send files at; an end given
    /// no pace keeps nothing there.
    outbox: outbox::Outbox,
    /// This machine's own health, as its node keeps it, which a word
    /// moving has said again at once rather than with the next minute's
    /// keep.
    health: OwnHealth,
    /// Where this machine, and what its configuration declares, are
    /// measured from.
    declared: Declaring,
    /// What the other machine last declared, kept through a short silence
    /// about it.
    heard_declared: declared_heard::DeclaredHeard,
    /// Whether this end carries quests with the other now.
    homed: Homed,
    _claim: Claim,
}

/// What a link holds back from the other end, and what it let go or set
/// aside of that, kept for the next link ([`End::keep_held_back`]).
#[derive(Debug, Default)]
struct HeldBack {
    /// The messages within reach held back from the other end, since no
    /// peer they are for lives there, until one does or a Have asks for
    /// them. A message from there answering one has it judged again at
    /// once.
    ids: HashSet<String>,
    /// The messages held back and then let go on this link, which stay
    /// in the record kept for the next link until a Have there says the
    /// far end holds them, since one sent as this link drops may never
    /// have reached it.
    released: HashSet<String>,
    /// The messages held back past [`HELD_FOR`], which this link judges
    /// no more, so each minute's catch-up neither reads them again nor
    /// holds them back again.
    aged: HashSet<String>,
    /// Whether what is held back moved since its record was last kept,
    /// which is kept each minute and as the link ends, not at each hold.
    changed: bool,
    /// Whether all that is held back was judged again since the frame
    /// now being taken came, so one frame has it judged once.
    judged: bool,
}

impl HeldBack {
    /// What the last link kept as held back, `ids`, held back again.
    fn of(ids: HashSet<String>) -> Self {
        Self {
            ids,
            ..Self::default()
        }
    }
}

/// The sessions whose presence the store refused as not the other end's
/// to say, and that the log was told of. The other end says a presence
/// again at each change of its session, so a refusal that stands would
/// otherwise be said at every change; each is said once, until its
/// presence is kept or the other end says it ended. A stub that waits
/// behind the word of the machine it names ([`store::waits_behind`]) is
/// never said: a node tells a machine of each session living through
/// its other links, whether or not that session's machine links this
/// one itself, so nothing is wrong. One that waited and is then refused
/// outright, its session come to be held under a third machine, is said
/// as any other is.
#[derive(Default)]
struct Refusals(HashSet<String>);

impl Refusals {
    /// Whether `put`, of `session`'s presence, is one to tell the log of:
    /// any refusal but a stub's that waits, which never is, and one as
    /// not the other end's to say, which is told only the first time.
    fn first(&mut self, session: &str, put: &io::Result<()>) -> bool {
        match put {
            Err(error) if store::waits_behind(error) => false,
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                self.0.insert(session.to_owned())
            }
            _ => true,
        }
    }

    /// Forgets that `session` was refused, as its presence was kept or
    /// has ended, so a later refusal is told again.
    fn forget(&mut self, session: &str) {
        self.0.remove(session);
    }
}

/// This machine's own health as an end of a link says it.
struct OwnHealth {
    /// The health, if this end says it.
    told: Option<own_health::Told>,
    /// The watch of the node's health, for an end that runs apart from it.
    _watching: Option<own_health::Watching>,
}

/// The runs and lends an end carries: those it asked of the other
/// machine, and those the other end asked of this one. Both number their
/// asks from one count, so a [`Frame::Taken`] names one or the other.
struct Runs {
    /// Where what each run asked of the other machine says goes, by ask.
    asked: HashMap<u64, mpsc::UnboundedSender<Ran>>,
    /// Each run the other end asked of this machine, by its ask.
    here: HashMap<u64, RunningHere>,
    /// Where what each lend asked of the other machine answers goes, by
    /// ask.
    borrowed: HashMap<u64, mpsc::UnboundedSender<Lent>>,
    /// Each lend the other end asked of this machine, by its ask.
    lending: HashMap<u64, RunningHere>,
    /// Where runs and lends tell the link's loop what to send.
    saying: mpsc::UnboundedSender<RunSaid>,
}

impl Runs {
    /// None yet, and where what runs tell the link's loop comes out.
    fn new() -> (Self, mpsc::UnboundedReceiver<RunSaid>) {
        let (saying, said) = mpsc::unbounded_channel();
        let runs = Self {
            asked: HashMap::new(),
            here: HashMap::new(),
            borrowed: HashMap::new(),
            lending: HashMap::new(),
            saying,
        };
        (runs, said)
    }

    /// Hands what the run asked as `ask` of the other machine said on to
    /// its asker, letting go of it once it ends.
    fn ran(&mut self, ask: u64, ran: Ran) {
        let ends = ran.ends();
        // A run its asker let go of has nobody to hear it.
        if let Some(asker) = self.asked.get(&ask) {
            let _ = asker.send(ran);
        }
        if ends {
            self.asked.remove(&ask);
        }
    }

    /// Hands what the lend asked as `ask` of the other machine answered on
    /// to its asker, letting go of it once it ends.
    fn lent(&mut self, ask: u64, lent: Lent) {
        let ends = lent.ends();
        // A lend its asker let go of has nobody to hear it.
        if let Some(asker) = self.borrowed.get(&ask) {
            let _ = asker.send(lent);
        }
        if ends {
            self.borrowed.remove(&ask);
        }
    }

    /// The frame that sends what the lend the other end asked as `ask`
    /// answered, and what to do once it is written. One that ends is let
    /// go of here, but its entry, whose stop tells its hand to let the
    /// answer go, is kept with what is told until the frame is written:
    /// dropped now, it would let the answer go while still queued, and the
    /// node's stop, which waits on that, would end the link before the
    /// write.
    fn lending_said(
        &mut self,
        ask: u64,
        lent: Lent,
        told: Option<oneshot::Sender<()>>,
    ) -> (Frame, Wrote) {
        let ended = if lent.ends() {
            self.lending.remove(&ask)
        } else {
            None
        };
        (Frame::Lent { ask, lent }, Wrote { told, ended })
    }

    /// Lets the run or lend asked as `ask` of this machine send one more
    /// piece, widening its window by one the other end took; a lend's never
    /// past [`BACKLOG`], so a worker saying it took what it was never sent
    /// holds back no more of the lender's answer.
    fn taken(&self, ask: u64) {
        if let Some(running) = self.here.get(&ask) {
            running.window.add_permits(1);
        } else if let Some(lending) = self.lending.get(&ask)
            && lending.window.available_permits() < BACKLOG
        {
            lending.window.add_permits(1);
        }
    }
}

/// What is held of a lend's answer until the link's loop has written
/// its frame: what tells its hand so, and, for the piece that ends it,
/// the entry whose stop would tell its hand to let the answer go sooner.
/// Dropped unwritten, both go untold, as the loop does with what it
/// still queued when it ends.
struct Wrote {
    told: Option<oneshot::Sender<()>>,
    ended: Option<RunningHere>,
}

impl Wrote {
    /// Tells the lend's hand its frame was written, and only then lets
    /// go of its entry.
    fn wrote(self) {
        let Self { told, ended } = self;
        if let Some(told) = told {
            let _ = told.send(());
        }
        drop(ended);
    }
}

/// How many times an end saying it has handed over, for a machine that
/// declares it stays, is heard between each time that is said: about an
/// hour of it, as an end says so at each minute's machine.
const KEPT_SAID_EVERY: u64 = 60;

/// Where a machine's handover stands, at one end of a link.
#[derive(Debug, Default)]
struct Handover {
    /// Whether the other end can release this end's machine, and so is
    /// told when it has handed over.
    releases: bool,
    /// When this end's machine leaves, as it last declared.
    leaves: Option<jiff::Timestamp>,
    /// Whether work, a session or a held program, has run on this end's
    /// machine since the link came.
    ran: bool,
    /// Whether the other end's machine has handed over, with this end
    /// holding all it said.
    done: bool,
    /// When the other end's machine leaves, as it last declared, which
    /// its word that it has handed over is judged by.
    other_leaves: Option<jiff::Timestamp>,
    /// How many times over this link the other end said it has handed
    /// over though its machine declares it stays, so that is said only
    /// every [`KEPT_SAID_EVERY`]th time.
    kept_heard: u64,
    /// Whether this end skipped a share of a kind it doesn't know, which
    /// may have named a file it then never heard of.
    skipped_shares: Arc<AtomicBool>,
}

impl Handover {
    /// A handover not begun, at an end whose other end can release it
    /// where `releases` says, and whose reading marks `skipped_shares`.
    fn new(releases: bool, skipped_shares: Arc<AtomicBool>) -> Self {
        Self {
            releases,
            skipped_shares,
            ..Self::default()
        }
    }
}

impl<S: Store> End<S> {
    /// Marks the link left as it ends, however it ended, and its machine
    /// out of reach, and gives back how it ended.
    fn leave(&self, result: io::Result<Ending>) -> io::Result<Ending> {
        let left = left_now();
        // Had the link died outright, the last minute's mark would stand.
        let _ = self
            .store
            .mark_linked(&self.other, self.hearing.linked_until());
        // A handover is the link's work done, so only a drop counts as one.
        if !matches!(result, Ok(Ending::HandedOver)) {
            let _ = self.store.mark_ended(&self.other, left);
        }
        // A link the node keeps drops as the node runs, so it sees the
        // drop as it is. One running apart may drop while the node is
        // stopped, so it marks when the link went and leaves the seeing
        // to the node: its next start, or its easing, which times a mark
        // it hasn't seen from the drop.
        let seen = (self.housed == Housed::InItsNode).then_some(left);
        store::out_of_reach(&self.store, &self.other, left, seen);
        result
    }

    /// Says what opens a link, once the hellos are said: the Have, then
    /// this end's machine, the carries its node ordered, its sessions and
    /// the talks it follows.
    async fn open(&mut self, writing: &mut Counted<impl AsyncWrite + Unpin>) -> io::Result<()> {
        let messages = self.store.message_ids(self.reach);
        let living = Some(self.living().await?.into_keys().collect());
        send(writing, &Frame::Have { messages, living }).await?;
        self.send_machine(writing).await?;
        self.send_carries(writing).await?;
        self.send_presence(writing).await?;
        self.send_follow(writing).await
    }

    /// Tells the other end of each of what changed in the store, in turn,
    /// until one can't be told.
    async fn changed_all(
        &mut self,
        gathered: Vec<Change>,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        for change in gathered {
            self.changed(change, writing).await?;
        }
        Ok(())
    }

    /// Tells the other end of what changed in the store that is this
    /// end's to tell.
    async fn changed(
        &mut self,
        change: Change,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        match change {
            Change::Message(id) => self.send_messages(vec![id], writing, true).await,
            Change::Presence => {
                self.names_back(writing).await?;
                self.put_unkept().await;
                self.send_presence(writing).await
            }
            Change::Rescan => self.catch_up(writing).await,
            // A machine's facts and carries cross only from that machine
            // itself, and this end measures its own facts as it sends them.
            // A word held back owes a carry, so it is judged again as the
            // carries change.
            Change::Carries(machine) if machine == self.here => {
                self.put_unkept().await;
                self.send_carries(writing).await
            }
            Change::Machine(_) | Change::Carries(_) => Ok(()),
        }
    }

    /// Tells the other end of the carries this end's machine's node
    /// ordered, if the two ends tell each other so.
    async fn send_carries(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        if !self.shows {
            return Ok(());
        }
        let carries = self
            .store
            .told_carries()
            .remove(&self.here)
            .unwrap_or_default();
        send(writing, &Frame::Carries { carries }).await
    }

    /// Keeps the carries the other end's machine's node ordered, which
    /// only that end tells of: refused where the two ends never agreed to
    /// tell them, or where they are more than a machine may tell at once.
    fn keep_carries(&self, carries: &[Value]) {
        let record = format!("{}'s carries", self.other);
        if !self.shows {
            self.kept(
                &record,
                Err(refusal(format!(
                    "{} told of its carries where this link doesn't show them",
                    self.other
                ))),
            );
            return;
        }
        if let Err(why) = kept::fits(carries) {
            self.kept(&record, Err(refusal(why)));
            return;
        }
        self.kept(&record, self.store.put_told_carries(&self.other, carries));
    }

    /// Keeps a message the other end sent, unless its body names another
    /// id or it speaks as a receptor, which only its own machine's node
    /// does.
    async fn hear_message(&mut self, id: &str, body: &Value) {
        self.has.insert(id.to_owned());
        let as_receptor = body
            .get("from")
            .and_then(Value::as_str)
            .is_some_and(stimuli::speaks_as_receptor);
        let refused = if as_receptor {
            "only its own machine's node speaks as a receptor"
        } else if body.get("id").and_then(Value::as_str) == Some(id) {
            let kept = self.store.put_message(id, body);
            // A message carried again, as after a link drops, woke its
            // sessions when it first came.
            if matches!(kept, Ok(true)) {
                self.wake_parked(id, body).await;
            }
            return self.kept(id, kept.map(drop));
        } else {
            "its body names another id"
        };
        self.kept(id, Err(io::Error::new(io::ErrorKind::InvalidData, refused)));
    }

    /// Wakes each session parked on this machine that the message `id`,
    /// carried in saying `body`, gives a turn, as its sender would have
    /// on its own machine: no sender here sees this machine's markers. A
    /// worker's link wakes only for a session's own, and only so many a
    /// minute ([`crate::wake`]).
    async fn wake_parked(&mut self, id: &str, body: &Value) {
        let Some((park, booted)) = self.parked.clone() else {
            return;
        };
        let reading = match self.reading().await {
            Ok(reading) => reading,
            Err(error) => {
                said!("woke none parked for {id} from {}: {error}", self.other);
                return;
            }
        };
        let at = now();
        while self
            .worker_wakes
            .front()
            .is_some_and(|woke| at - woke >= 60_000)
        {
            self.worker_wakes.pop_front();
        }
        let room = self
            .hears_a_worker()
            .then(|| crate::wake::WORKER_WAKES.saturating_sub(self.worker_wakes.len()));
        let (woken, left) = crate::wake::wake_for(
            &park,
            booted,
            id,
            body,
            &reading.presences,
            |earlier| self.store.message(earlier),
            room,
        );
        for session in woken {
            if self.hears_a_worker() {
                self.worker_wakes.push_back(at);
            }
            said!("woke {session}, parked, for {id} from {}", self.other);
        }
        if left > 0 {
            said!(
                "left {left} parked for {id} from {}, past a worker's wakes a minute",
                self.other
            );
        }
    }

    /// Takes `frame` as [`Self::take`] does, a patch weighed as the
    /// presence it stands for, made whole ([`patch::Heard`]). One that
    /// can't be made whole ends the link as a line unread does, since
    /// the two ends no longer agree on its session: the redial begins
    /// afresh and sends every presence whole, rather than leave that
    /// one as it last stood here.
    async fn hear(
        &mut self,
        frame: Frame,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        match self.heard_bodies.whole(frame) {
            Ok(frame) => self.take(frame, writing).await,
            Err(why) => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{} sent {why}", self.other),
            )),
        }
    }

    async fn take(
        &mut self,
        frame: Frame,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        self.hearing.heard = now();
        let spoke = self.hears_a_worker() && self.spoke(&frame);
        self.held_back.judged = false;
        self.take_as_judged(frame, writing).await?;
        // What a worker's session says it is reached by stands however
        // its presence was taken, as said, without a name, or not at
        // all, so what was held back for it goes now; where taking the
        // presence judged it already, with that word counted, it isn't
        // judged twice for the one frame.
        let unjudged = !std::mem::take(&mut self.held_back.judged);
        self.send_held_back(spoke && unjudged, writing).await
    }

    /// Takes what the other end has: the `messages` it holds and the
    /// sessions `living` there, where it names them. What an earlier
    /// link to that machine left out of reach is settled now: those
    /// still living come again as presences, and the rest have ended.
    /// An end that names none can't say, so all go, and the living come
    /// again. A worker's at its home node go only after a while, as one
    /// it said had ended does, and what its living sessions said before
    /// they were reached by still counts ([`Self::spoke_before`]).
    async fn take_have(
        &mut self,
        messages: Vec<String>,
        living: Option<Vec<String>>,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let living: HashSet<String> = living.into_iter().flatten().collect();
        self.earlier = Earlier::Counted;
        if self.holds_ends() {
            self.hold_unnamed(&living);
        } else {
            self.let_go_unnamed(&living);
        }
        if self.hears_a_worker() {
            self.spoke_before(&living);
        }
        self.has.extend(messages);
        self.catch_up(writing).await
    }

    /// Takes `frame` as this end judges it: a worker's is refused where
    /// it may not say it, and any other is taken as said.
    async fn take_as_judged(
        &mut self,
        frame: Frame,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        if let Some(refused) = self.refused_as_a_worker(&frame).await {
            return self.take_refused(frame, refused, writing).await;
        }
        match frame {
            Frame::Hello(_) => return Err(refusal("the other end said hello twice".to_owned())),
            Frame::Have { messages, living } => self.take_have(messages, living, writing).await?,
            Frame::Message { id, body } => self.take_message(&id, body, writing).await?,
            presence @ Frame::Presence { .. } => self.take_presence(presence, writing).await?,
            // Made whole as it was heard ([`Self::hear`]), so none comes.
            Frame::Patch { .. } => {}
            Frame::Ended { session } if self.holds_ends() && self.kept_through(&session) => {
                // A word of it from before its end that couldn't be
                // kept goes as the end is held, so no look puts it
                // inside the hold.
                self.unkept.remove(&session);
                self.moving.remove(&session);
                self.spoken.remove(&session);
                // Nor does the presence it last said whole come back as
                // a name it was kept without comes free
                // ([`Self::names_back`]): that word is from before its
                // end, and kept again it would read as its return.
                self.renamed.remove(&session);
                // Counted from the first, so saying it again holds it
                // no longer.
                (self.ending.entry(session)).or_insert_with(|| HeldEnd::now(false));
            }
            Frame::Ended { session } => self.hear_ended(&session)?,
            // What is said of a quest is let go while none is carried
            // with the other end, an ask among it, so this arm stands
            // ahead of the paced one.
            Frame::Share(say) if self.apart_at_a_share() => {
                if self.homed.lets_go() {
                    said!("{}", unheard_share(&self.other, &say));
                }
            }
            // A paced end reads a file asked for in its turn, not as it
            // is asked ([`Self::read`]).
            Frame::Share(Say::Want { quest, file, at }) if self.outbox.paced() => {
                self.outbox.ask(outbox::Wanted { quest, file, at });
            }
            Frame::Share(say) => {
                self.share(move |exchange| exchange.hear(say), writing)
                    .await?;
            }
            Frame::Machine(said) => self.hear_machine(*said, writing).await?,
            Frame::Carries { carries } => self.keep_carries(&carries),
            Frame::Start { ask, start } if self.hears_a_worker() => {
                self.answer_gate(ask, &start);
            }
            Frame::Start { ask, start } => self.answer(ask, start),
            Frame::Steer {
                ask,
                address,
                steer,
                checked,
            } => {
                let reply = self.steered(&address, &steer, checked);
                send(writing, &Frame::Started { ask, reply }).await?;
            }
            renews @ (Frame::Update { .. } | Frame::Take { .. }) => self.renew(renews),
            Frame::Run { ask, run } => self.run_here(ask, run),
            Frame::Ran { ask, ran } => self.runs.ran(ask, ran),
            Frame::Taken { ask } => self.runs.taken(ask),
            // Dropping it stops it.
            Frame::Unrun { ask } => drop(self.runs.here.remove(&ask)),
            Frame::Lend { ask, lend } => self.lend_here(ask, lend),
            Frame::Lent { ask, lent } => self.runs.lent(ask, lent),
            // Dropping it lets the lender's answer go.
            Frame::Unlend { ask } => drop(self.runs.lending.remove(&ask)),
            // A lend carries a key, so it is taken only from a machine its
            // key proved, never one whose hello merely names the machine
            // this one borrows from.
            Frame::Hands(_) if !self.proven => said!(
                "mycelium: {} handed this machine a lend over a link its key didn't prove, \
                 which is dropped",
                self.other
            ),
            Frame::Hands(_) if self.node.is_none() => said!(
                "mycelium: {} handed this machine a lend, which no node here takes",
                self.other
            ),
            Frame::Hands(handed) => {
                self.handed_on.send_replace(Some(handed));
            }
            Frame::Carry {
                ask,
                quest,
                to,
                checked,
            } => self.carry(ask, (quest, to), checked),
            Frame::End { ask, held, by } => self.end(ask, held, &by),
            Frame::Follow { talks } => {
                if let Some(following) = self.following.as_mut() {
                    following.follow(talks);
                }
            }
            Frame::Replies(replies) => {
                if let Some(inboxes) = &self.inboxes {
                    self.kept(&replies.id, steers::keep(inboxes, &replies));
                }
            }
            Frame::HandedOver => self.heard_handed_over(),
            Frame::Started { ask, reply } => self.started(ask, reply),
        }
        Ok(())
    }

    /// Hands the other end's `reply` to `ask` to its asker; one that has
    /// given up on it is answered to nobody.
    fn started(&mut self, ask: u64, reply: Reply) {
        if let Some(answer) = self.asks.remove(&ask) {
            let _ = answer.send(reply);
        }
    }

    /// Why the other end may not say `frame`, if it may not: its words
    /// are weighed as a worker's ([`Self::hears_a_worker`]), or it has
    /// yet to say what it declares and `frame` asks something of a
    /// worker ([`Homed::refuses_asks`]), which is refused as a
    /// worker's ask is while all else it says is taken.
    async fn refused_as_a_worker(&mut self, frame: &Frame) -> Option<Refused> {
        if self.hears_a_worker() || (self.homed.refuses_asks() && asks(frame)) {
            self.refused_of_worker(frame).await
        } else {
            None
        }
    }

    /// What the other end is refused as: a worker, or one whose asks
    /// alone are refused ([`Homed::refuses_asks`]), by its name and
    /// until when, so whoever asked there knows to ask again.
    fn refused_as(&self) -> String {
        if self.hears_a_worker() {
            "a worker".to_owned()
        } else {
            format!("{} until it says what it declares", self.other)
        }
    }

    /// Why a worker may not say `frame`, if it may not: it is asked and
    /// asks nothing back, and speaks only for its own sessions
    /// ([`Self::hears_a_worker`]). Every frame is named, so one added
    /// later is weighed here rather than let through.
    async fn refused_of_worker(&mut self, frame: &Frame) -> Option<Refused> {
        // Its own, as a reading is awaited below with this end lent out.
        let other = &self.other.clone();
        match frame {
            // The one start a worker may ask, a gate, is judged as it's
            // answered ([`Self::answer_gate`]). Only a worker's goes to
            // the gate: one from an end yet to say what it declares
            // would be answered as a peer's whole start.
            Frame::Start { .. } if self.gates.is_some() && self.hears_a_worker() => None,
            Frame::Start { ask, .. } => Some(self.refused(*ask, "starts nothing for")),
            Frame::Steer { ask, .. } => Some(self.refused(*ask, "takes no steers from")),
            Frame::Update { ask } => Some(self.refused(*ask, "updates nothing for")),
            Frame::Take { ask, .. } => Some(self.refused(*ask, "takes no build for")),
            Frame::Carry { ask, .. } => Some(self.refused(*ask, "carries nothing for")),
            Frame::End { ask, .. } => Some(self.refused(*ask, "ends nothing for")),
            Frame::Run { ask, .. } => Some(Refused::Answered(Box::new(Frame::Ran {
                ask: *ask,
                ran: Ran::Failed(format!(
                    "{} runs nothing for {}",
                    self.here,
                    self.refused_as()
                )),
            }))),
            // Following a talk here would read what this machine's
            // sessions say in it. An end says its talks once, as the
            // link opens, so those of one yet to say what it declares
            // wait for that word ([`Self::follow_awaited`]) rather
            // than go unfollowed for as long as the link stands.
            Frame::Follow { talks } if !self.hears_a_worker() => {
                self.awaited_follow = Some(talks.clone());
                Some(Refused::Dropped(format!(
                    "{other} asked to follow talks here, which waits until it says what it \
                     declares"
                )))
            }
            Frame::Follow { .. } => Some(Refused::Dropped(format!(
                "{other}, a worker, asked to follow talks here"
            ))),
            // Only a home node tells of another machine's session, so a
            // worker's presence marked as one is a word it can't say.
            Frame::Presence { session, body, .. } if body.get(stubs::RELAYED_FROM).is_some() => {
                Some(Refused::Dropped(format!(
                    "{other} told of {session} as relayed from another machine, which a worker \
                     can't"
                )))
            }
            Frame::Presence { session, body, .. } if !speaks_for(body, other) => {
                Some(Refused::Dropped(format!(
                    "{other} spoke for {session}, a session of another machine's, which a worker can't"
                )))
            }
            // An idle session says its presence once, so one that can't
            // be judged is held back to judge again. It owes a carry
            // like any word held back, so it is dropped where the
            // carries told say this node never carried its session to it,
            // as is one held only because the reading failed to finish.
            Frame::Presence { session, .. } => match self.reading().await {
                Ok(reading) => self.presence_judged(frame, &reading),
                Err(error) => Some(unjudged(other, session, &error)),
            },
            Frame::Replies(replies) if !self.carries(&replies.address) => {
                Some(Refused::Dropped(format!(
                    "{other} replied in a talk of {}, which isn't a session of its own",
                    replies.address
                )))
            }
            Frame::Message { id, body } => match self.reading().await {
                Ok(reading) => self
                    .message_refused(id, body, &reading.presences)
                    .map(Refused::from),
                Err(error) => Some(unread_presences(other, id, &error)),
            },
            // Quest ids and reasons aren't work.
            Frame::Carries { .. } => Some(Refused::Dropped(format!(
                "{other}, a worker, told of carries, which aren't work"
            ))),
            // A worker borrows from this machine; it lends it nothing.
            Frame::Hands(_) => Some(Refused::Dropped(format!(
                "{other}, a worker, handed this machine a lend, which only its maker hands"
            ))),
            Frame::Hello(_)
            | Frame::Have { .. }
            // Made whole before a frame is weighed ([`patch::Heard`]), so
            // one is weighed as a presence.
            | Frame::Patch { .. }
            | Frame::Ended { .. }
            | Frame::Share(_)
            | Frame::Machine(_)
            | Frame::Replies(_)
            | Frame::HandedOver
            | Frame::Started { .. }
            // What a run this machine asked of the worker says, and how a
            // run the worker asked here, which is refused, is let go.
            | Frame::Ran { .. }
            | Frame::Taken { .. }
            | Frame::Unrun { .. }
            // A worker's lend is answered by this machine's lender, which
            // knows the worker by this link, never by what the lend says;
            // a lend this machine asked of the worker answers nothing.
            | Frame::Lend { .. }
            | Frame::Lent { .. }
            | Frame::Unlend { .. } => None,
        }
    }

    /// Tells each of the worker's sessions kept without `from`, a name a
    /// session elsewhere answers to, that words `id` signed with it went
    /// no further. Any of them may have said them, as a message names no
    /// session, so none is told it did. Each still hears what is sent to
    /// its own address, so it learns why nothing it signs so is answered,
    /// rather than its askers and itself waiting on words that can't
    /// come.
    ///
    /// Each word sent since the link opened is told, by the time its id
    /// opens with: a send there reads as sent, so a lane told of the
    /// first alone took every one after for heard. What it sent before
    /// comes all at once as the link catches up, so that is told once for
    /// each name while the link stands, which says all it signs so goes
    /// nowhere. The time is the worker's clock against this machine's: a
    /// worker's running behind tells it once for the name, as before, and
    /// one running ahead tells each word its catch-up brings.
    ///
    /// A worker says what it likes, and each telling is a finding written
    /// here, so they are bounded: sessions heard by one address are told
    /// there once, a word said again within a minute is told by its id
    /// once, one whose id isn't as the mesh writes ids is never told by
    /// it, and a link writes no more than [`TOLD_A_MINUTE`] tellings by
    /// id a minute, the oldest forgotten, as a worker's wakes are. Only a
    /// telling the store kept counts, toward that and as told, so a word
    /// nobody is told of spends nothing. Answers with how many tellings
    /// were written, and why any weren't by the word's id, for the log.
    fn tell_refused(
        &mut self,
        id: &str,
        from: &str,
        presences: &[store::Presence],
    ) -> (usize, Option<&'static str>) {
        let at = now();
        while (self.told_by_id.front()).is_some_and(|(told, _)| at - told >= 60_000) {
            self.told_by_id.pop_front();
        }
        let mut for_name = if !store::folders::sent_since(id, self.opened) {
            Some("it was sent before this link opened")
        } else if !quoted(id) {
            Some("its id isn't one the mesh writes")
        } else if self.told_by_id.iter().any(|(_, told)| told == id) {
            Some("it was told by its id already")
        } else {
            None
        };
        let (mut reached, mut told) = (BTreeSet::new(), 0);
        for to in refused_to(&self.stripped, presences, &self.other, from) {
            if !reached.insert(to.to_ascii_uppercase()) {
                continue;
            }
            let name = (to.clone(), from.to_ascii_uppercase());
            let first = !self.told_refused.contains(&name);
            if for_name.is_none() && self.told_by_id.len() >= TOLD_A_MINUTE {
                for_name = Some("this link wrote all the tellings by id it may in a minute");
            }
            if !(first || for_name.is_none()) {
                continue;
            }
            let Some(draft) = refusal_told(&self.here, &self.other, id, from, &to) else {
                continue;
            };
            let (finding, said) = mesh::written(&draft, std::process::id());
            let put = self.store.put_message(&finding, &said).map(drop);
            if put.is_ok() {
                told += 1;
                self.told_refused.insert(name);
                if for_name.is_none() {
                    self.told_by_id.push_back((at, id.to_owned()));
                }
            }
            self.kept(&finding, put);
        }
        (told, for_name)
    }

    /// The answer refusing a worker's `ask`: this machine `does` nothing
    /// for it, such as "starts nothing for".
    fn refused(&self, ask: u64, does: &str) -> Refused {
        Refused::Answered(Box::new(Frame::Started {
            ask,
            reply: Err(format!("{} {does} {}", self.here, self.refused_as())),
        }))
    }

    /// Why a worker's message `id` isn't taken, if it isn't: one this
    /// machine already holds isn't written over, and is said only where
    /// its words differ from what is held, since the worker's own words
    /// again write over nothing, as when it says again over a new link
    /// one that waited here and was taken since. The words are the same
    /// where what the store reads back equals the whole message as this
    /// machine would keep it, labelled the worker's, so no words another
    /// said go unsaid; were the store to read a number back changed, the
    /// two would differ and the older line be said. Nothing that steers this
    /// machine's sessions is taken ([`mesh::steers`]), and only a session
    /// the worker holds a presence for now speaks through it, so it can put
    /// no words in the mouth of a session another machine holds, nor say
    /// what no session said. One from a session of the worker's own
    /// between its presences waits for the next ([`waiting`]), and is
    /// taken only once it stands; one signed with a name a session
    /// elsewhere answers to, between its presences or not, is refused
    /// as it comes. One that waited already and is found so since may
    /// wait on, to be refused here once somebody can be told
    /// ([`Named::untold`]).
    fn message_refused(
        &mut self,
        id: &str,
        body: &Value,
        presences: &[store::Presence],
    ) -> Option<Untaken> {
        let other = &self.other;
        if let Some(held) = self.store.message(id) {
            if held == said_on_worker(body.clone(), other) {
                return Some(Untaken::Held);
            }
            return Some(Untaken::Dropped(format!(
                "{other} said {id} again, which a worker can't write over"
            )));
        }
        if let Some(steers) = mesh::steers(body, |earlier| self.store.message(earlier)) {
            return Some(Untaken::Dropped(format!(
                "{other} said {id}, {steers}, which a worker can't say here"
            )));
        }
        let Some(from) = body.get("from").and_then(Value::as_str) else {
            return Some(Untaken::Dropped(format!(
                "{other} said {id} from no session, which a worker can't"
            )));
        };
        // What the worker's own node refuses its sessions, judged
        // again here: that node may be older than the rule, or not
        // what it says it is.
        if let Some((target, why)) = mesh::goes_beyond_a_worker(body) {
            return Some(Untaken::Dropped(format!(
                "{other} said {id} to {}, {why}",
                cut(&target)
            )));
        }
        if mesh::withdraws_anothers(body) {
            return Some(Untaken::Dropped(format!(
                "{other} said {id} as {from}, withdrawing a message {from} didn't say, \
                 which a worker can't"
            )));
        }
        let (its_own, taken) = self.speaks_as(from, presences);
        if taken {
            let (told, for_name) = self.tell_refused(id, from, presences);
            let how = for_name.map_or_else(String::new, |why| {
                format!(", each other only once for the name, since {why}")
            });
            let why = format!(
                "{} said {id} as {from}, which a session living elsewhere answers to, so a \
                 worker can't; {told} of its sessions' addresses were told of it{how}",
                self.other
            );
            return Some(Untaken::Dropped(why));
        }
        (!its_own).then_some(Untaken::Waits)
    }

    /// Whether a session the worker holds a presence for now answers to
    /// `from`, and whether one standing elsewhere does. A sender is named
    /// by an address its presence lists, as the mesh writes it, or by
    /// its id. A stub another node told of a session as living on the
    /// worker's machine is neither ([`stub_naming`]): a worker's words
    /// come ahead of its presences as a link opens, so one signed with
    /// that session's name waits for the worker's own word of it, which
    /// takes the stub's place.
    fn speaks_as(&self, from: &str, presences: &[store::Presence]) -> (bool, bool) {
        let (mut its_own, mut taken) = (false, false);
        for presence in presences {
            if !answers_to(presence, from) {
                continue;
            }
            if presence.elsewhere.as_deref() == Some(self.other.as_str()) {
                its_own = true;
            } else if stands(presence) && !stub_naming(presence, &self.other) {
                taken = true;
            }
        }
        (its_own, taken)
    }

    /// Why a worker's message `id`, signed `from`, waits, by no more
    /// of its sender than is shown of any word another end says, and
    /// by its id as [`id_said`] says one: a worker says what it likes,
    /// and one that waits may be large.
    fn without_presence(&self, id: &str, from: &str) -> String {
        format!(
            "{} said {} as {}, which holds no presence through it",
            self.other,
            id_said(id),
            cut(from)
        )
    }

    /// Why a worker's message `id`, signed `from`, that waited its
    /// time out isn't taken, where `session`, living through `machine`
    /// or here, answers to that name: it waited on for a session of
    /// the worker's kept without the name, to tell, and none came.
    /// Said so, since its sender's presence may well stand. It says
    /// who holds the name as its time is found up, the first such the
    /// reading lists, which isn't to say that one held it all along.
    fn taken_since(&self, id: &str, from: &str, session: &str, machine: Option<&str>) -> String {
        format!(
            "{} said {} as {}, which {} {} answers to now, and no session of its was \
             kept without that name within {} s of it",
            self.other,
            id_said(id),
            cut(from),
            cut(session),
            machine.map_or_else(
                || "here".to_owned(),
                |machine| format!("through {}", cut(machine))
            ),
            waiting::WAITS_FOR.as_secs()
        )
    }

    /// Keeps a worker's messages that still wait as its link ends for
    /// its next link, and says which, so what is read of the link
    /// tells one that waited and was taken from one that wasn't. The
    /// worker's next link says again only what is within its reach, a
    /// minute before this one was last heard ([`reach_start`]), so one
    /// that waited longer would be lost with time still to wait. Each
    /// keeps the time it came, and one no link comes for within its
    /// own time is let go and said by the machine's watch
    /// ([`settle_left`]), which is handed when each came, as given
    /// here ([`Self::watch_left`]).
    fn leave_waiting(&mut self) -> Vec<tokio::time::Instant> {
        let waited = self.waiting.take();
        if waited.is_empty() {
            return Vec::new();
        }
        let came: Vec<tokio::time::Instant> = waited.iter().map(|(came, _, _)| *came).collect();
        let ids: Vec<String> = waited.iter().map(|(_, id, _)| cut(id)).collect();
        said!(
            "the link with {} ended with {} of its messages waiting for a presence, which \
             are kept for its next link until {} s from when each was said: {}",
            self.other,
            ids.len(),
            waiting::WAITS_FOR.as_secs(),
            ids.join(", ")
        );
        self.store.keep_waited(&self.other, waited);
        came
    }

    /// Holds again a worker's message `id`, which came at `came` and
    /// was judged again, until its sender holds a presence through it,
    /// and says the oldest let go for it where too many wait.
    fn wait_on(&mut self, came: tokio::time::Instant, id: String, body: Value) {
        let let_go = self.waiting.hold(came, id, body);
        self.let_go_said(let_go);
    }

    /// Says `let_go`, the oldest of a worker's messages that waited, let
    /// go for one more where too many wait.
    fn let_go_said(&self, let_go: Option<String>) {
        if let Some(let_go) = let_go {
            said!(
                "{}",
                refusal_said(
                    &format!(
                        "{} said {let_go}, which waited for its sender's presence behind {} more",
                        self.other,
                        waiting::MOST
                    ),
                    "so it isn't taken"
                )
            );
        }
    }

    /// Judges again each of a worker's messages that wait for their
    /// sender's presence: one whose sender holds one now is taken as it
    /// would have been, and said, one refused for another reason is let
    /// go as that says, and one still without waits on, until
    /// [`waiting::WAITS_FOR`] has passed since it came. One whose name
    /// a session elsewhere has taken since waits on too, while nobody
    /// could be told of its refusal ([`Named::untold`]); it is never
    /// taken while the name is, only refused once somebody can be, or
    /// let go at its time.
    ///
    /// It runs at each of the worker's presences and at each look, on
    /// the thread every link shares, and nearly every one judged still
    /// waits. So one that waits on is judged by its name alone, against
    /// the names gathered once a reading ([`Named`]), which reads
    /// nothing, and only one a presence of the worker's names, and
    /// that somebody can be told of, is judged whole, by what a message
    /// just said is ([`Self::message_refused`]), which reads the store.
    ///
    /// Each stays among those waiting until it is judged, so a link cut
    /// short as one is taken still names the rest as it ends
    /// ([`Self::leave_waiting`]).
    async fn take_waiting(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        if self.waiting.is_empty() {
            return Ok(());
        }
        let mut moved = self.store.presence_moved();
        // Where presence can't be read they wait for the next look.
        let Ok(mut reading) = self.reading().await else {
            return Ok(());
        };
        let mut named = self.named(&reading.presences);
        let now = tokio::time::Instant::now();
        for id in self.waiting.ids() {
            // Taking one waits on this machine and on the worker, and
            // presence may move as it does: each is judged by a reading
            // made since presence last moved, as a message just said is.
            let now_moved = self.store.presence_moved();
            if now_moved != moved {
                moved = now_moved;
                let Ok(again) = self.reading().await else {
                    return Ok(());
                };
                named = self.named(&again.presences);
                reading = again;
            }
            let Some((came, id, body)) = self.waiting.let_go(&id) else {
                continue;
            };
            let from = body.get("from").and_then(Value::as_str);
            let name = from.map(str::to_ascii_lowercase);
            // Its time is up whoever stands now, so the bound holds
            // though a presence comes before the look that would let
            // it go.
            if !waiting::waits_on(came, now) {
                let from = from.unwrap_or("no session");
                let why = match name.as_ref().and_then(|name| named.elsewhere.get(name)) {
                    Some((session, machine)) => {
                        self.taken_since(&id, from, session, machine.as_deref())
                    }
                    None => format!(
                        "{} within {} s of it",
                        self.without_presence(&id, from),
                        waiting::WAITS_FOR.as_secs()
                    ),
                };
                said!("{}", refusal_said(&why, "so it isn't taken"));
                continue;
            }
            if name.is_some_and(|name| !named.any.contains(&name) || named.untold(&name)) {
                self.wait_on(came, id, body);
                continue;
            }
            match self.message_refused(&id, &body, &reading.presences) {
                None => {
                    said!(
                        "{} said {id}, which waited {} ms for its sender's presence, \
                         which stands now",
                        self.other,
                        now.saturating_duration_since(came).as_millis()
                    );
                    self.take_message(&id, body, writing).await?;
                }
                Some(Untaken::Waits) => self.wait_on(came, id, body),
                // This machine came to hold its words as it waited, as
                // when it was said again and taken while a reading failed:
                // said, since each that waited says how its wait ended.
                Some(Untaken::Held) => said!(
                    "{} said {id}, which waited {} ms for its sender's presence and is \
                     held already in these words, so it waits no more",
                    self.other,
                    now.saturating_duration_since(came).as_millis()
                ),
                Some(Untaken::Dropped(why)) => {
                    said!("{}", refusal_said(&why, "so it isn't taken"));
                }
            }
        }
        Ok(())
    }

    /// The names one that waits is judged by, by `presences`
    /// ([`Named`]). Gathered once a reading, so judging what waits
    /// costs a lookup or two each rather than every presence's names
    /// each. A stub of a session on the worker's machine gives none
    /// ([`stub_naming`]), as in [`Self::speaks_as`].
    fn named(&self, presences: &[store::Presence]) -> Named {
        let mut named = Named::default();
        for presence in presences {
            let its = presence.elsewhere.as_deref() == Some(self.other.as_str());
            if !its && (!stands(presence) || stub_naming(presence, &self.other)) {
                continue;
            }
            let answers = (names(&presence.session, &presence.body).into_iter())
                .map(|name| name.to_ascii_lowercase());
            if its {
                let without = self.stripped.get(&presence.session);
                (named.without)
                    .extend((without.into_iter().flatten()).map(|name| name.to_ascii_lowercase()));
                named.any.extend(answers);
                continue;
            }
            for name in answers {
                (named.elsewhere.entry(name.clone()))
                    .or_insert_with(|| (presence.session.clone(), presence.elsewhere.clone()));
                named.any.insert(name);
            }
        }
        named
    }

    /// The names a worker's presence of `session`, saying `body`, shares
    /// with a session living or parked here or through another link: its
    /// id or any address it answers to. A worker writes its
    /// presence as it likes, so one taking a living session's name would
    /// let it send as that session, and only the label on its words would
    /// tell them apart; a parked one is woken by what is sent it, so its
    /// name is as taken.
    ///
    /// A session still living or woken here under the same id that this
    /// machine's node carried to the worker's machine has come up there
    /// before it ends here, so it isn't taken: the store holds the worker's presence
    /// back until it ends here, and an idle one says it only once, so
    /// dropping it would lose it. Any other worker saying that id would
    /// take the session's name the moment it ended here, so it is taken.
    /// A stub another node told of that very session as living on the
    /// worker's machine ([`stub_naming`]) is that node's word of it, no
    /// other session, so it takes no name either: the store keeps the
    /// worker's own word in the stub's place
    /// ([`store::Store::put_presence`]).
    /// It is judged by `standing`, the presences the store holds, and
    /// `carried`, whether this node carried a session to it, and can't
    /// be where `carried` can't say.
    fn taken_names(
        &self,
        standing: &[store::Presence],
        session: &str,
        body: &Value,
        carried: impl Fn(&str) -> io::Result<bool>,
    ) -> io::Result<Vec<String>> {
        let its = names(session, body);
        let mut taken: Vec<String> = Vec::new();
        for presence in standing.iter().filter(|presence| {
            stands(presence) && presence.elsewhere.as_deref() != Some(self.other.as_str())
        }) {
            if presence.session == session
                && (presence.lives || woken_here(presence))
                && presence.elsewhere.is_none()
                && carried(session)?
            {
                continue;
            }
            if presence.session == session && stub_naming(presence, &self.other) {
                continue;
            }
            for name in names(&presence.session, &presence.body) {
                let named = |of: &[String]| of.iter().any(|said| said.eq_ignore_ascii_case(&name));
                if named(&its) && !named(&taken) {
                    taken.push(name);
                }
            }
        }
        Ok(taken)
    }

    /// The other worker `session` stands through by `standing`, where
    /// it does: a session carried from one worker to another stands
    /// so until its end where it was is carried out, which a home node
    /// holds a while ([`Self::ending`]). One standing through a
    /// machine that is no worker is a peer's own, which no worker
    /// speaks for, so it is none.
    fn moving_from(&self, standing: &[store::Presence], session: &str) -> Option<String> {
        standing.iter().find_map(|presence| {
            let machine = presence.elsewhere.as_deref()?;
            (stands(presence)
                && presence.session == session
                && machine != self.other
                && self.store.is_worker(machine))
            .then(|| machine.to_owned())
        })
    }

    /// Whether `session`'s word, which the worker said while the
    /// session stood through `machine`, another worker, still waits
    /// for that one's end: it does for [`MOVES_WITHIN`] from the first
    /// such word. Past that it is let go by the one asking, and
    /// remembered as spent while the session stands so, so the worker
    /// saying it again starts no new wait and no new line.
    fn moves_still(&mut self, session: &str, machine: &str) -> Moves {
        let stood = self.moving.get(session);
        if stood.is_some_and(|moving| moving.machine != machine) {
            // It stands through another worker now, which is a new move.
            self.moving.remove(session);
        }
        if !self.moving.contains_key(session) && self.moving.len() >= MOST_MOVING {
            // The oldest that waited its time out makes room, said so
            // or not, and where every one still waits this one doesn't.
            let spent = (self.moving.iter())
                .filter(|(_, moving)| moving.spent || moving.came.elapsed() >= MOVES_WITHIN)
                .min_by_key(|(_, moving)| moving.came)
                .map(|(session, _)| session.clone());
            let Some(spent) = spent else {
                return Moves::Full;
            };
            self.moving.remove(&spent);
        }
        let moving = (self.moving.entry(session.to_owned())).or_insert_with(|| Moving {
            came: tokio::time::Instant::now(),
            machine: machine.to_owned(),
            spent: false,
        });
        if moving.spent {
            return Moves::Spent;
        }
        if moving.came.elapsed() < MOVES_WITHIN {
            return Moves::Waits;
        }
        moving.spent = true;
        Moves::Over
    }

    /// Holds back `frame`, a worker's presence that can't be judged yet,
    /// among the unkept to judge again. An idle session says it once, so
    /// looks put it again rather than waiting on a change. One `unproven`
    /// is put only once the carries told say this node carried its
    /// session to the worker.
    fn hold_back(&mut self, frame: Frame, unproven: bool) {
        let Frame::Presence {
            session,
            body,
            leases,
            held,
            started_by,
        } = frame
        else {
            return;
        };
        // What it said before is no longer its word, so it never comes back
        // over this ([`Self::names_back`]).
        self.renamed.remove(&session);
        let body = self.stamped(body, held, started_by);
        // One held back for another reason owes no proof an earlier
        // word of its session did.
        if unproven {
            self.unproven.insert(session.clone());
        } else {
            self.unproven.remove(&session);
        }
        self.unkept.insert(session, (body, leases));
        if self.unjudged == 0 {
            self.unjudged = 1;
            self.unjudged_next = tokio::time::Instant::now() + LOOK_EVERY * looks_after(1);
        }
    }

    /// Whether this machine's node carried `session` to the other end's
    /// machine within the last day, as the carries it told of say, or why
    /// they can't be read. Those are kept in the store before the carry's
    /// start is asked, and stand through a link that drops, as an end's
    /// own word of the starts it asked wouldn't.
    fn carried_to_it(&self, session: &str) -> io::Result<bool> {
        carried_in(
            &self.store.told_carries_of(&self.here),
            &self.other,
            session,
        )
    }

    /// Whether `address` is a session of the other end's own that this
    /// link carries here.
    fn carries(&self, address: &str) -> bool {
        self.carried
            .iter()
            .any(|session| session.eq_ignore_ascii_case(address))
    }

    /// Asks the other machine to start what this machine's node placed
    /// there, or answers why it can't be asked ([`cannot_carry`]).
    async fn ask(
        &mut self,
        ask: Ask,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        if let Some(cannot) = cannot_carry(&ask.asked, &self.said) {
            // The asker may have given up; then nobody hears it.
            let _ = ask.answer.send(Err(format!(
                "{}'s mycelium is too old to {cannot}",
                self.other
            )));
            return Ok(());
        }
        let id = self.next_ask;
        self.next_ask += 1;
        if let Asked::Run(run, asker) = ask.asked {
            self.runs
                .asked
                .insert(id, self.follow(id, asker, RunSaid::Unrun(id)));
            // The asker may have given up; then the run is let go.
            let _ = ask.answer.send(Ok(Response::Running {
                machine: self.other.clone(),
            }));
            return self.say(Frame::Run { ask: id, run }, writing).await;
        }
        if let Asked::Lend(lend, asker) = ask.asked {
            self.runs
                .borrowed
                .insert(id, self.follow(id, asker, RunSaid::Unlend(id)));
            // A lend is under way as a run is; the asker may have given up.
            let _ = ask.answer.send(Ok(Response::Running {
                machine: self.other.clone(),
            }));
            return self.say(Frame::Lend { ask: id, lend }, writing).await;
        }
        self.asks.insert(id, ask.answer);
        let frame = match ask.asked {
            Asked::Start(start) | Asked::Reopen(start) => Frame::Start { ask: id, start },
            Asked::Steer(steer) => Frame::Steer {
                ask: id,
                address: steer.address,
                steer: Value::Object(steer.body),
                checked: steer.checked,
            },
            Asked::Update => Frame::Update { ask: id },
            Asked::Take(take) => Frame::Take {
                ask: id,
                from: self.here.clone(),
                kind: take.kind,
                path: take.path,
            },
            Asked::Carry { quest, to, checked } => Frame::Carry {
                ask: id,
                quest,
                to,
                checked,
            },
            Asked::End { held, by } => Frame::End { ask: id, held, by },
            Asked::Run(..) => unreachable!("a run is sent above"),
            Asked::Lend(..) => unreachable!("a lend is sent above"),
        };
        self.say(frame, writing).await
    }

    /// Says `frame` in its turn: at once, or, where a file said before it
    /// still waits on the pace, once that has gone, as the link's loop
    /// sends what its outbox keeps. What this end asks of the other goes
    /// this way. A start or a carry keeps its place, since a carried
    /// session's start must find the shares said before it written;
    /// until 4 December 2026 an ask went ahead of a file waiting on its
    /// pace. The file goes with such an ask then, not after its pace,
    /// which is asked of its bytes as it goes. Any other ask needs no
    /// file, and goes ahead of the shares that wait, behind only the
    /// asks said before it ([`outbox`]); a run follows the first word
    /// of what this end holds of its quest, where that still waits.
    /// What this end says of its sessions, and its answers
    /// ([`jumps_shares`]), are sent, not said.
    async fn say(
        &mut self,
        frame: Frame,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        if self.outbox.keeps(&frame) {
            self.outbox.keep(frame);
            return Ok(());
        }
        send(writing, &frame).await
    }

    /// Reads a file the other end asked for, now that all said before it
    /// has gone, and says it: as it stands now, and only if this end
    /// still shares it with the other, as the exchange judges any ask.
    async fn read(
        &mut self,
        wanted: outbox::Wanted,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let outbox::Wanted { quest, file, at } = wanted;
        let want = Say::Want { quest, file, at };
        self.share(move |exchange| exchange.hear(want), writing)
            .await
    }

    /// Hands what the run or lend asked of the other machine as `ask`
    /// says on to `asker`, telling the other end each time a piece is
    /// taken, so it sends one more, and once `asker` lets go, with
    /// `let_go`, so it stops. Answers where the link puts what it says.
    fn follow<T: Piece>(
        &self,
        ask: u64,
        asker: mpsc::Sender<T>,
        let_go: RunSaid,
    ) -> mpsc::UnboundedSender<T> {
        let (said, mut saying) = mpsc::unbounded_channel::<T>();
        let (loop_, other) = (self.runs.saying.clone(), self.other.clone());
        tokio::spawn(async move {
            loop {
                let piece = tokio::select! {
                    piece = saying.recv() => piece.or_else(|| T::dropped(&other)),
                    () = asker.closed() => break,
                };
                // Dropping `asker` tells it the link went.
                let Some(piece) = piece else { return };
                let ends = piece.last();
                if asker.send(piece).await.is_err() {
                    break;
                }
                if ends {
                    return;
                }
                // The link outlives what it carries, or nobody needs this.
                let _ = loop_.send(RunSaid::Taken(ask));
            }
            let _ = loop_.send(let_go);
        });
        said
    }

    /// Hands a lend the other end asks of this machine to its lender, only
    /// when the other end is a worker of this machine or a machine its
    /// node made, such as one made for the person, and this machine lends.
    /// The lender knows the machine by this link's other end, and holds it
    /// to the same budgets as a worker.
    fn lend_here(&mut self, ask: u64, lend: Lend) {
        let lender = match &self.lender {
            Lending::By(lender) => Ok(lender.clone()),
            Lending::Nothing => Err(format!("{} lends nothing", self.here)),
            Lending::NotToIt => Err(format!(
                "{} lends only to its workers and the machines it made, and {} is neither",
                self.here, self.other
            )),
        };
        let lender = match lender {
            Ok(lender) => lender,
            Err(why) => {
                said!("{} asked {} to lend, refused: {why}", self.other, self.here);
                let refused = Lent::Refused { status: 403, why };
                // The link outlives this call, so its loop is there to send it.
                let _ = self.runs.saying.send(RunSaid::Lent(ask, refused, None));
                return;
            }
        };
        let window = Arc::new(tokio::sync::Semaphore::new(BACKLOG));
        let (stop, stopped) = oneshot::channel();
        self.runs.lending.insert(
            ask,
            RunningHere {
                window: window.clone(),
                _stop: stop,
            },
        );
        let answers = lender::answer(&lender, &self.other, lend);
        tokio::spawn(hand_lent(
            ask,
            answers,
            self.runs.saying.clone(),
            (window, stopped),
        ));
    }

    /// Hands a run the other end asks of this machine to its node, only
    /// when the other end is proven to be its machine, as for an update.
    fn run_here(&mut self, ask: u64, run: Run) {
        let run = arrived(run, &self.other);
        let node = if self.proven {
            self.node
                .clone()
                .ok_or_else(|| format!("{} runs nothing over this link", self.here))
        } else {
            Err(format!(
                "{} runs only what is asked over a link its key proved, which this one isn't",
                self.here
            ))
        };
        let node = match node {
            Ok(node) => node,
            Err(why) => {
                said!("{} asked {} to run, refused: {why}", self.other, self.here);
                // The link outlives this call, so its loop is there to send it.
                let _ = self.runs.saying.send(RunSaid::Ran(ask, Ran::Failed(why)));
                return;
            }
        };
        let window = Arc::new(tokio::sync::Semaphore::new(runs::RUN_WINDOW));
        let (stop, stopped) = oneshot::channel();
        self.runs.here.insert(
            ask,
            RunningHere {
                window: window.clone(),
                _stop: stop,
            },
        );
        self.handover.ran = true;
        tokio::spawn(runs::run(
            (node, self.here.clone()),
            run,
            (ask, self.runs.saying.clone()),
            window,
            stopped,
        ));
    }

    /// Sends the other end the answer to a start it asked of this machine.
    async fn answered(
        &mut self,
        ask: u64,
        reply: Reply,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        // Work started here has reached this machine, however soon it
        // ends: a minute's keep may never see it running.
        self.handover.ran |= matches!(reply, Ok(Response::Started(_)));
        send(writing, &Frame::Started { ask, reply }).await
    }

    /// Sends the other end what a run said.
    async fn run_said(
        &mut self,
        said: RunSaid,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let mut wrote = None;
        let frame = match said {
            RunSaid::Ran(ask, ran) => {
                if ran.ends() {
                    self.runs.here.remove(&ask);
                }
                Frame::Ran { ask, ran }
            }
            RunSaid::Taken(ask) => Frame::Taken { ask },
            RunSaid::Unrun(ask) => {
                self.runs.asked.remove(&ask);
                Frame::Unrun { ask }
            }
            RunSaid::Lent(ask, lent, told) => {
                let (frame, held) = self.runs.lending_said(ask, lent, told);
                wrote = Some(held);
                frame
            }
            RunSaid::Unlend(ask) => {
                self.runs.borrowed.remove(&ask);
                Frame::Unlend { ask }
            }
            RunSaid::Hands(handed) => Frame::Hands(handed),
        };
        // What stops a run or a lend follows the ask that began it,
        // which may still wait behind a start or a carry.
        let sent = if jumps_shares(&frame) {
            send(writing, &frame).await
        } else {
            self.say(frame, writing).await
        };
        // Told only once it went through: one that didn't, or that a stop
        // dropped still queued, lets its sender go untold.
        if sent.is_ok()
            && let Some(wrote) = wrote
        {
            wrote.wrote();
        }
        sent
    }

    /// Lets go of `session`, which the other end said has ended there: its
    /// presence, any word of it held back to put again, and its refusal,
    /// so one said of it later is said again.
    ///
    /// The store is asked first, so an end it can't carry out leaves
    /// what the link holds of the session as it was for the next try
    /// ([`Self::end_one`]): its replies still followed, its presence
    /// still kept fresh.
    ///
    /// A wait of its word for another worker's end ([`Self::moving`])
    /// is remembered on: the end of a session this link never kept is
    /// the worker's to say as often as it likes, and forgetting the
    /// wait here would let it say an end and its presence again, turn
    /// about, and wait on another worker's id for good.
    fn hear_ended(&mut self, session: &str) -> io::Result<()> {
        self.store.remove_presence(session, &self.other)?;
        self.carried.remove(session);
        self.lived.remove(session);
        self.routes.remove(session);
        self.spoken.remove(session);
        self.unkept.remove(session);
        self.unproven.remove(session);
        self.stripped.remove(session);
        self.renamed.remove(session);
        self.refusals.forget(session);
        Ok(())
    }

    /// Whether the other end is asked and asks nothing back, and has
    /// its words kept as a worker's: it is one by its way in
    /// ([`Connection::worker`]), or both machines declare themselves
    /// workers ([`Homed::hears_a_worker`]), as two rooms that link each
    /// other do. A room let another room in as it lets in a peer, and
    /// took of it all a peer may ask: a start, a steer, a run, an end,
    /// a word that holds its sessions, a word said as any session's.
    ///
    /// Only what is taken goes by it. What this end sends the other
    /// goes by [`Self::sends_to_a_worker`], and how it holds that end's
    /// sessions through a drop still goes by the way in.
    const fn hears_a_worker(&self) -> bool {
        self.worker || self.homed.hears_a_worker()
    }

    /// Whether what this end sends the other is judged as a send to a
    /// worker is ([`usable`]): the other is one by its way in, or both
    /// machines declare themselves workers and this one's count of
    /// sessions holds ([`Homed::tells_few`]), as between two rooms that
    /// link each other. A worker keeps only its own sessions' messages
    /// and passes none on, so one for a group none of its sessions
    /// hears, or for a peer none of them says it is, is of no use
    /// there, and a room that links its siblings sent each of them
    /// every such line it held.
    const fn sends_to_a_worker(&self) -> bool {
        self.worker || self.homed.tells_few()
    }

    /// Whether this end holds an end the other says before carrying it
    /// out ([`Self::ending`]): a home node's end of a worker's link. A
    /// worker's own node, and a link between peers, carry each out as it
    /// comes.
    fn holds_ends(&self) -> bool {
        self.worker && self.unstubbed.is_some()
    }

    /// Whether the store keeps `session` through this machine's link,
    /// so its end is one to hold: one this link put ([`Self::carried`]),
    /// one whose end is held already, or one an earlier link to the
    /// machine left that this link's Have named as living
    /// ([`Self::lived`]). A session living here, carried to the
    /// worker, is none of them.
    ///
    /// The store is read for none of it, since a worker says an end
    /// as often as it likes and a read is of every presence, on the
    /// thread all links share: what the store kept through the machine
    /// as the link began is settled by its Have, which names it or has
    /// its end held. A worker that sends no Have, as none does, has
    /// the end of a session an earlier link left carried out as it
    /// comes.
    fn kept_through(&self, session: &str) -> bool {
        self.carried.contains(session)
            || self.ending.contains_key(session)
            || self.lived.contains(session)
    }

    /// Takes a worker's Have at a home node: each session the store
    /// keeps through its machine that the Have doesn't name as living
    /// has its end held, where any other end lets it go at once, and a
    /// held end of one it does name is taken back, where this link
    /// holds it: an end an earlier link left to its watch
    /// ([`Self::watch_left`]) is taken back only by the session's
    /// presence, kept. A worker's node
    /// replaced as it runs opens its link naming none, and its
    /// sessions say their presence again seconds later. Each is held
    /// from this Have, not from when its link dropped, so a node gone
    /// a while still has its sessions' next try inside the hold.
    fn hold_unnamed(&mut self, living: &HashSet<String>) {
        let back: Vec<String> = (self.ending.keys())
            .filter(|session| living.contains(*session))
            .cloned()
            .collect();
        for session in back {
            self.returned(&session);
        }
        for presence in self.store.presences() {
            if presence.elsewhere.as_deref() != Some(self.other.as_str()) {
                continue;
            }
            if living.contains(&presence.session) {
                self.lived.insert(presence.session);
            } else {
                (self.ending.entry(presence.session)).or_insert_with(|| HeldEnd::now(true));
            }
        }
    }

    /// Takes a Have at any end but a home node's of a worker's link:
    /// each session the store keeps through the other end's machine
    /// that the Have doesn't name as living is let go at once, and the
    /// rest are remembered as an earlier link's ([`Self::lived`]).
    fn let_go_unnamed(&mut self, living: &HashSet<String>) {
        for presence in self.store.presences() {
            if presence.elsewhere.as_deref() != Some(self.other.as_str()) {
                continue;
            }
            if living.contains(&presence.session) {
                self.lived.insert(presence.session);
            } else {
                // Letting go is tidying: a presence left behind is let
                // go when the next link to that machine starts.
                let _ = self.store.remove_presence(&presence.session, &self.other);
                self.carried.remove(&presence.session);
                self.lived.remove(&presence.session);
            }
        }
    }

    /// Says which ends are held as the link ends, and gives them, each
    /// with when it is due, for a watch that outlives the link
    /// ([`Self::watch_left`]). Carried out here, a worker's node
    /// replaced as it runs would lose every session it had said ended
    /// a moment before; forgotten here, a worker that never links
    /// again would keep each for good.
    fn leave_held(&mut self) -> Vec<(String, tokio::time::Instant)> {
        let ending = std::mem::take(&mut self.ending);
        // Those a Have left out that are still held go to the watch
        // with the rest, so the one line of them says so here.
        let handed = ending.values().filter(|held| held.unnamed).count();
        let held: Vec<(String, tokio::time::Instant)> = (ending.into_iter())
            .map(|(session, held)| (session, held.came + ENDS_AFTER))
            .collect();
        self.unnamed_settled(handed);
        if held.is_empty() {
            return held;
        }
        let sessions: Vec<&str> = held.iter().map(|(session, _)| session.as_str()).collect();
        said!(
            "the link with {} ended holding the end of {} of its sessions, each carried \
             out as its time comes unless it has said its presence again or a link with \
             {} stands then: {}",
            self.other,
            held.len(),
            self.other,
            crate::declared::controls_escaped(&sessions.join(", "))
        );
        held
    }

    /// Hands the ends `held` as the link ended, and when each message
    /// it left `waited` came, to the one watch its machine has, which
    /// outlives the link ([`settle_left`]), and starts that watch
    /// where none runs. It is handed once the link has marked its
    /// machine's sessions out of reach ([`Self::leave`]): each end goes
    /// with the mark its session then reads, which stands until the
    /// session's presence is kept again, so the watch can tell one
    /// that returned over a later link, and went out of reach again
    /// as that link dropped, from one that never did. One the store
    /// couldn't mark reads as returned, and is left to the worker's
    /// next Have. One a later link's Have named as living, whose
    /// presence that link never kept, reads as one that never
    /// returned.
    fn watch_left(
        &self,
        held: Vec<(String, tokio::time::Instant)>,
        waited: Vec<tokio::time::Instant>,
    ) {
        let mut ended = Vec::new();
        if !held.is_empty() {
            let link_ended = tokio::time::Instant::now();
            let marks: HashMap<String, i64> = (self.store.presences().into_iter())
                .filter(|presence| presence.elsewhere.as_deref() == Some(self.other.as_str()))
                .filter_map(|presence| Some((presence.session, presence.unreachable_since?)))
                .collect();
            ended.extend(held.into_iter().filter_map(|(session, due)| {
                let mark = *marks.get(&session)?;
                Some(store::Ended {
                    session,
                    due,
                    mark,
                    link_ended,
                })
            }));
        }
        let leavings = store::Leavings { ended, waited };
        if leavings.is_empty() || !self.store.hand_left(&self.other, leavings) {
            return;
        }
        drop(tokio::spawn(settle_left(
            self.store.clone(),
            self.other.clone(),
        )));
    }

    /// Drops the end held for `session`, which stands again: the store
    /// kept a presence of it the other end said since
    /// ([`Self::keep_presence`]), or a Have names it as living while
    /// this link holds its end. It
    /// stands as if no end had been said, and how long it took is said
    /// where no return on this link took longer; one a Have left
    /// unnamed is counted for the one line said of them all
    /// ([`Self::unnamed_settled`]). A presence refused, or held back
    /// to judge again, is no return until it is kept. Where the end
    /// was carried out already as its time came, by this link, the
    /// session went and came back for every machine told, and the log
    /// says how long its return took and how far past the hold that
    /// was: the measure the hold is sized by. One carried out with no
    /// link standing is said as it goes ([`settle_left`]), and its
    /// return reads to the next link as a new session's presence.
    fn returned(&mut self, session: &str) {
        if let Some(held) = self.ending.remove(session) {
            let took = held.came.elapsed();
            if held.unnamed {
                self.unnamed.back += 1;
                self.unnamed.longest = self.unnamed.longest.max(took);
                self.unnamed_settled(0);
            } else if self.longest_return.is_none_or(|longest| took > longest) {
                self.longest_return = Some(took);
                said!(
                    "{} said {} ended and said it again {} ms on, the longest it has \
                     taken a session to return over this link, so it stands",
                    self.other,
                    crate::declared::controls_escaped(session),
                    took.as_millis()
                );
            }
            return;
        }
        let Some(at) = (self.ended.iter()).position(|(ended, _)| ended == session) else {
            return;
        };
        if let Some((_, came)) = self.ended.remove(at)
            && came.elapsed() < RETURN_WATCHED
        {
            let took = came.elapsed();
            said!(
                "{} said {} ended, or left it out of a Have, and said it again {} ms on, \
                 after its end was carried out, so it went and came back: {} ms past the \
                 {} s an end is held",
                self.other,
                crate::declared::controls_escaped(session),
                took.as_millis(),
                took.saturating_sub(ENDS_AFTER).as_millis(),
                ENDS_AFTER.as_secs()
            );
        }
    }

    /// Says how the sessions a Have left unnamed fared, in one line,
    /// once the end of none is held still: a node replaced as it runs
    /// leaves out every session it has, and a line for each return
    /// would be one for each of them. As the link ends it is said of
    /// those settled by then, with how many were `handed` on still
    /// held ([`Self::leave_held`]).
    fn unnamed_settled(&mut self, handed: usize) {
        if self.ending.values().any(|held| held.unnamed) {
            return;
        }
        let Unnamed {
            back,
            longest,
            went,
        } = std::mem::take(&mut self.unnamed);
        if back + went == 0 {
            // None settled on this link: the line of the ends held as
            // it ends says all there is.
            return;
        }
        let still = if handed > 0 {
            format!(", and {handed} were still held as the link ended")
        } else {
            String::new()
        };
        said!(
            "{}'s Have left out {} sessions it had: {back} said their presence again, \
             the last {} ms on, so they stand, and {went} were let go{still}",
            self.other,
            back + went + handed,
            longest.as_millis()
        );
    }

    /// Carries out each end held past [`ENDS_AFTER`] whose next try is
    /// due, as it would have been as it came. One whose session has a
    /// word waiting to be judged is left: that word, kept, is its
    /// return, and refused for good carries the end out
    /// ([`Self::put_unkept`]).
    fn end_held(&mut self) {
        let now = tokio::time::Instant::now();
        let due: Vec<String> = (self.ending.iter())
            .filter(|(session, held)| {
                held.came.elapsed() >= ENDS_AFTER
                    && now >= held.next
                    && !self.unkept.contains_key(*session)
            })
            .map(|(session, _)| session.clone())
            .collect();
        for session in due {
            self.end_one(&session);
        }
    }

    /// Carries out the end held for `session`, whose time has come,
    /// and remembers it a while, for its session's return
    /// ([`Self::ended`]). One that can't be carried out stays held and
    /// is tried again ever less often, as the unkept are
    /// ([`looks_after`]), since each try writes to the store; that is
    /// said at the first, and once more when a later try carries it
    /// out.
    fn end_one(&mut self, session: &str) {
        let Some(held) = self.ending.get(session).copied() else {
            return;
        };
        match self.hear_ended(session) {
            Ok(()) => {
                self.ending.remove(session);
                if held.tries > 0 {
                    said!(
                        "let go of {}, which {} said ended, at try {}",
                        crate::declared::controls_escaped(session),
                        self.other,
                        held.tries + 1
                    );
                }
                (self.ended)
                    .retain(|(ended, at)| ended != session && at.elapsed() < RETURN_WATCHED);
                if self.ended.len() >= MOST_ENDED {
                    self.ended.pop_front();
                }
                self.ended.push_back((session.to_owned(), held.came));
                if held.unnamed {
                    self.unnamed.went += 1;
                    self.unnamed_settled(0);
                }
            }
            Err(error) => {
                if held.tries == 0 {
                    said!(
                        "couldn't let go of {}, which {} said ended, so looks try again, \
                         ever less often: {error}",
                        crate::declared::controls_escaped(session),
                        self.other
                    );
                }
                let tries = held.tries.saturating_add(1);
                let next = tokio::time::Instant::now() + LOOK_EVERY * looks_after(tries);
                let again = HeldEnd {
                    tries,
                    next,
                    ..held
                };
                self.ending.insert(session.to_owned(), again);
            }
        }
    }

    /// Takes `frame`, which a worker said, as `refused` says of it.
    async fn take_refused(
        &mut self,
        frame: Frame,
        refused: Refused,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        match refused {
            Refused::Answered(answer) => send(writing, &answer).await,
            Refused::Dropped(why) => {
                said!("{}", refusal_said(&why, "so it isn't taken"));
                Ok(())
            }
            Refused::Unsaid => Ok(()),
            Refused::Renamed(presence, why) => {
                self.keep_renamed(frame, &why);
                self.take_presence(*presence, writing).await
            }
            Refused::HeldBack(why) => {
                said!(
                    "{}",
                    refusal_said(&why, "so it is held back until it can be judged")
                );
                // One of a session whose end is held is the worker's
                // own already, so its return owes no proof that this
                // node carried it there.
                let own = matches!(&frame, Frame::Presence { session, .. }
                    if self.ending.contains_key(session));
                self.hold_back(frame, !own);
                Ok(())
            }
            Refused::Moving(why) => {
                said!(
                    "{}",
                    refusal_said(&why, "so it is held back until that one ends")
                );
                self.hold_back(frame, false);
                Ok(())
            }
            Refused::Waits => {
                // One said again as it waits is the one that waits.
                let Frame::Message { id, body } = frame else {
                    return Ok(());
                };
                if self.waiting.waits(&id) {
                    return Ok(());
                }
                let from = (body.get("from").and_then(Value::as_str)).unwrap_or("no session");
                // A worker says what it likes, so what this end holds
                // for it is bounded by size as well as count: one that
                // may not wait is let go, as each was before any
                // waited, and said by no more of it than is shown of
                // any word another end says.
                match (self.waiting).wait(tokio::time::Instant::now(), &id, &body) {
                    Ok(let_go) => {
                        let why = self.without_presence(&id, from);
                        said!("{}", refusal_said(&why, "so it waits for one"));
                        self.let_go_said(let_go);
                    }
                    Err(unfit) => {
                        let why = self.without_presence(&id, from);
                        said!(
                            "{}",
                            refusal_said(&format!("{why}, and {unfit}"), "so it isn't taken")
                        );
                    }
                }
                Ok(())
            }
        }
    }

    /// What refuses `frame`, a worker's presence, by `reading`: each name a
    /// session standing elsewhere answers to is taken off it, and which
    /// were is kept for as long as it stands ([`Self::stripped`]).
    fn presence_judged(&mut self, frame: &Frame, reading: &Reading) -> Option<Refused> {
        let Frame::Presence { session, body, .. } = frame else {
            return None;
        };
        let taken = match self.taken_names(&reading.presences, session, body, |session| {
            self.carried_to_it(session)
        }) {
            Ok(taken) => taken,
            Err(error) => return Some(unjudged(&self.other, session, &error)),
        };
        // Its id is taken by that very session, standing through
        // another worker: dropped, it would never be seen, since an
        // idle session says its presence once. It waits only so long,
        // so a worker can't sit on another's id for good.
        if taken.iter().any(|name| name.eq_ignore_ascii_case(session))
            && let Some(machine) = self.moving_from(&reading.presences, session)
        {
            let why = format!(
                "{} spoke for {session}, which stands through {machine}",
                self.other
            );
            let moves = self.moves_still(session, &machine);
            if matches!(moves, Moves::Waits) {
                return Some(Refused::Moving(why));
            }
            self.unkept.remove(session);
            return Some(match moves.why_not() {
                Some(why_not) => Refused::Dropped(format!("{why} {why_not}")),
                None => Refused::Unsaid,
            });
        }
        // It stands through no other worker now, so no wait of its
        // is remembered.
        self.moving.remove(session);
        self.stripped.remove(session);
        self.renamed.remove(session);
        if !taken.is_empty() {
            self.stripped.insert(session.clone(), taken.clone());
        }
        kept_named(&self.other, frame, &taken)
    }

    /// Says `why` `frame`, a worker's presence, is kept by its id without
    /// a name, and keeps it as it said it where a name another session
    /// holds was taken off it, to judge again as the sessions here move
    /// ([`Self::names_back`]).
    fn keep_renamed(&mut self, frame: Frame, why: &str) {
        said!(
            "{}",
            refusal_said(why, "so it is kept by its id without it")
        );
        if let Frame::Presence { session, .. } = &frame
            && self.stripped.contains_key(session)
        {
            let session = session.clone();
            self.renamed.insert(session, frame);
        }
    }

    /// Takes again, as if the other end had said it anew, the last whole
    /// presence of each session kept without a name another session held,
    /// where one of those names is held by none now, as once that session
    /// ends. The other end says a presence again only as it changes, so
    /// without this an idle lane stripped of its quest's code would never
    /// answer to it, though nobody else did. What it last said is judged
    /// as ever, by the same settled reading, so a name still taken stays
    /// off it.
    async fn names_back(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        if self.renamed.is_empty() {
            return Ok(());
        }
        let Some(reading) = self.settled_presence().await else {
            return Ok(());
        };
        let mut back = Vec::new();
        for (session, frame) in &self.renamed {
            let Frame::Presence { body, .. } = frame else {
                continue;
            };
            let Ok(taken) = self.taken_names(&reading.presences, session, body, |session| {
                self.carried_to_it(session)
            }) else {
                continue;
            };
            let freed = self
                .stripped
                .get(session)
                .is_some_and(|stripped| stripped.iter().any(|name| !taken.contains(name)));
            if freed {
                back.push(session.clone());
            }
        }
        for session in back {
            let Some(frame) = self.renamed.remove(&session) else {
                continue;
            };
            said!(
                "{} spoke for {} as a name another session held, which none does now, \
                 so it is judged again",
                self.other,
                crate::declared::controls_escaped(&session)
            );
            match self.presence_judged(&frame, &reading) {
                Some(refused) => self.take_refused(frame, refused, writing).await?,
                None => self.take_presence(frame, writing).await?,
            }
        }
        Ok(())
    }

    /// A reading presence didn't move through, to give a name back by, or
    /// none where it can't be read or keeps moving: a session here parking
    /// as it is made must never have its name given to a worker's lane
    /// ([`Self::settled_reading`]). None waits for no look, as a move
    /// brings another pass; a reading that fails is said where it fails.
    async fn settled_presence(&mut self) -> Option<Arc<Reading>> {
        for _ in 0..SETTLING_READS {
            let moved = self.store.presence_moved();
            let reading = self.reading().await.ok()?;
            if self.store.presence_moved() == moved {
                return Some(reading);
            }
        }
        None
    }

    /// Whether `session`, which the other end tells, is one more than
    /// this end keeps of another worker's ([`Homed::keeps_few`]): the
    /// store keeps [`stubs::MOST_FROM`] through that machine already,
    /// those this link put and those an earlier one left
    /// ([`Self::count_left`]), `session` is none of them, and its id
    /// comes after theirs. One whose id comes before the last kept
    /// takes that one's place: a worker that links again tells by ids
    /// alone and ends what it now leaves out only once it hears this
    /// end is a worker ([`Self::fewer`]), so the new one comes ahead of
    /// that end, and left out it would stay unseen here until its
    /// presence next changed.
    ///
    /// Never so of a machine this end's way in makes its worker or
    /// releases, whose every session its maker keeps whatever either
    /// declares. One left out is said once a link, is kept when it is
    /// told again with room, and what it says it is reached by counts
    /// all the same ([`Self::spoke`]).
    fn past_few(&mut self, session: &str) -> bool {
        if matches!(self.keeps, Keeps::Every) || !self.homed.keeps_few() {
            return false;
        }
        self.count_left();
        if self.carried.contains(session)
            || self.lived.contains(session)
            || self.carried.union(&self.lived).count() < stubs::MOST_FROM
        {
            return false;
        }
        let last = self.carried.union(&self.lived).max().cloned();
        if let Some(last) = last.filter(|last| session < last.as_str())
            && self.let_go_kept(&last).is_ok()
        {
            return false;
        }
        if matches!(
            std::mem::replace(&mut self.keeps, Keeps::FewSaid),
            Keeps::Few
        ) {
            said!(
                "{}, a worker, told more than the {} of its sessions another worker keeps: \
                 {} and each past them is left out, and kept if told again once one ends",
                self.other,
                stubs::MOST_FROM,
                crate::declared::controls_escaped(session)
            );
        }
        true
    }

    /// Lets go `session`, one kept of the other end's past what a
    /// worker keeps of another worker's, as its end would
    /// ([`Self::hear_ended`]), but for what it says it is reached by,
    /// which counts while it lives there ([`Self::spoke`]).
    fn let_go_kept(&mut self, session: &str) -> io::Result<()> {
        let spoke = self.spoken.remove(session);
        let gone = self.hear_ended(session);
        if let Some(spoke) = spoke {
            self.spoken.insert(session.to_owned(), spoke);
        }
        gone
    }

    /// Counts among `lived` each session the store keeps through the
    /// other end's machine, once, on a link whose Have hasn't settled
    /// them ([`Self::take_have`]): an end that opens with no Have was
    /// else kept [`stubs::MOST_FROM`] more at every link made again.
    /// The store is read the once, never as each presence comes, since
    /// a read is of every presence.
    fn count_left(&mut self) {
        if matches!(
            std::mem::replace(&mut self.earlier, Earlier::Counted),
            Earlier::Counted
        ) {
            return;
        }
        for presence in self.store.presences() {
            if presence.elsewhere.as_deref() == Some(self.other.as_str()) {
                self.lived.insert(presence.session);
            }
        }
    }

    /// Lets go what this end keeps of the other's sessions past
    /// [`stubs::MOST_FROM`] once both are heard to be workers
    /// ([`Homed::keeps_few`]): what was told before either said so, or
    /// an earlier link left, was kept whole, as a lasting machine's is.
    /// The first by id stay, and one let go is kept if told again with
    /// room. What each says it is reached by counts all the same
    /// ([`Self::spoke`]).
    fn keep_few(&mut self) -> io::Result<()> {
        if matches!(self.keeps, Keeps::Every) || !self.homed.keeps_few() {
            return Ok(());
        }
        self.count_left();
        let mut kept: Vec<String> = self.carried.union(&self.lived).cloned().collect();
        if kept.len() <= stubs::MOST_FROM {
            return Ok(());
        }
        kept.sort();
        let past = kept.split_off(stubs::MOST_FROM);
        said!(
            "{}, a worker, had {} of its sessions kept here past the {} another worker \
             keeps, and each is let go, and kept if told again once one ends",
            self.other,
            past.len(),
            stubs::MOST_FROM
        );
        for session in past {
            self.let_go_kept(&session)?;
        }
        Ok(())
    }

    /// Keeps the presence the other end sent of `session`, with the leases
    /// it holds and the id the link holds it by, unless it is one more
    /// than a worker keeps of another worker's ([`Self::past_few`]).
    fn hear_presence(
        &mut self,
        session: &str,
        body: Value,
        leases: Option<Vec<Value>>,
        held: Option<String>,
        started_by: Option<String>,
    ) {
        if self.past_few(session) {
            return;
        }
        self.unproven.remove(session);
        let body = self.stamped(body, held, started_by);
        let put = self.keep_presence(session, body, leases);
        if self.refusals.first(session, &put) {
            self.kept(session, put);
        }
    }

    /// `body`, a presence the other end sent, with the held id and the
    /// starter the link heard of it in place of any it says of itself.
    fn stamped(&self, mut body: Value, held: Option<String>, started_by: Option<String>) -> Value {
        // A starter means something only for a hold, and a worker's node is
        // whoever runs on the machine lent, so its word is no book's.
        let started_by = started_by
            .filter(|by| held.is_some() && !self.hears_a_worker() && forage::is_address(by));
        // The held id and the starter are the link's to say, never the
        // presence's.
        if let Some(fields) = body.as_object_mut() {
            fields.remove(mesh::HELD_AS);
            fields.remove(mesh::STARTED_BY_AS);
            // A stub says no `at`, so one told with it is kept without:
            // with a time and an address it would read here as a session
            // of the machine that relayed it.
            if fields.contains_key(stubs::RELAYED_FROM) {
                fields.remove("at");
            }
            if let Some(held) = held {
                fields.insert(mesh::HELD_AS.to_owned(), Value::String(held));
            }
            // Only an address is a cell's, so nothing longer is kept.
            if let Some(started_by) = started_by {
                fields.insert(mesh::STARTED_BY_AS.to_owned(), Value::String(started_by));
            }
        }
        body
    }

    /// Keeps `body`, an unkept presence of `session` as the other end said
    /// it, to judge again as the sessions here move, as it is kept without
    /// `taken`, as [`Self::keep_renamed`] keeps one taken at once: without
    /// it, a lane held back and then kept without its quest's code would
    /// never answer to it again. Its held id is said again as it was,
    /// since the link stamped it in ([`Self::stamped`]).
    fn unkept_renamed(
        &mut self,
        session: &str,
        body: Value,
        leases: Option<Vec<Value>>,
        taken: Vec<String>,
    ) {
        let held = body
            .get(mesh::HELD_AS)
            .and_then(Value::as_str)
            .map(str::to_owned);
        self.stripped.insert(session.to_owned(), taken);
        self.renamed.insert(
            session.to_owned(),
            Frame::Presence {
                session: session.to_owned(),
                body,
                leases,
                held,
                started_by: None,
            },
        );
    }

    /// Keeps `body`, the presence the other end sent of `session`, with
    /// `leases`, or holds it among the unkept to put again when the store
    /// refuses it for a session another record stands for: this
    /// machine's own, carried there while it still lives here, or a third
    /// machine's, carried from there before that machine's word of its
    /// end came, or said by that machine itself where the other end's is
    /// a stub of it. Each goes once its record does, and the other end
    /// won't say it again unless it changes, so dropping it would leave
    /// the session unseen here.
    fn keep_presence(
        &mut self,
        session: &str,
        body: Value,
        leases: Option<Vec<Value>>,
    ) -> io::Result<()> {
        let put = self.store.put_presence(session, &self.other, &body);
        match &put {
            Ok(()) => {
                self.unkept.remove(session);
                self.refusals.forget(session);
                self.carried.insert(session.to_owned());
                self.moving.remove(session);
                // Kept, it stands again, so an end held for it is none.
                self.returned(session);
                if let Some(leases) = leases {
                    self.kept(
                        session,
                        self.store.put_leases(session, &self.other, &leases),
                    );
                }
            }
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                self.unkept.insert(session.to_owned(), (body, leases));
            }
            Err(_) => {
                self.unkept.remove(session);
            }
        }
        put
    }

    /// Keeps `kept`, the unkept presence of `session` as judged, with
    /// `leases`. Where `named` says it was kept without names taken here,
    /// why and the whole word, that is said once it lands, and the whole
    /// word kept to give them back as they come free
    /// ([`Self::unkept_renamed`]). One the store still refuses is held
    /// among the unkept whole, so the next pass judges every name it said
    /// again: held stripped, a second name taken would leave the first
    /// out of the word kept, and it would never come back.
    fn keep_unkept(
        &mut self,
        session: String,
        kept: Value,
        leases: Option<Vec<Value>>,
        named: Option<(String, Value, Vec<String>)>,
    ) {
        if self.past_few(&session) {
            return;
        }
        let stub = kept.get(stubs::RELAYED_FROM).is_some();
        match self.keep_presence(&session, kept, leases.clone()) {
            Ok(()) => {
                if let Some((why, whole, taken)) = named {
                    said!("{}, and it is kept by its id without it", why);
                    self.unkept_renamed(&session, whole, leases, taken);
                }
            }
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                // A stub that waited was never said, so one refused
                // outright since is, once, as it would have been.
                let put = Err(error);
                if stub && self.refusals.first(&session, &put) {
                    self.kept(&session, put);
                }
                if let Some((_, whole, _)) = named {
                    self.unkept.insert(session, (whole, leases));
                }
            }
            Err(error) => self.kept(&session, Err(error)),
        }
    }

    /// Leaves the unkept for a later look when the reading gave up. The
    /// reading said so as it gave up; carries unread with it are said
    /// here, as often as words left unjudged are. Its own back-off grows
    /// too, so a reading that gives up isn't made again at every other
    /// look.
    fn reading_gave_up(&mut self, told: &io::Result<Vec<Value>>) {
        if let Err(error) = told
            && self.unjudged.is_multiple_of(UNSETTLED_SAID_EVERY)
        {
            said!(
                "couldn't read the carries this machine's node told of either, so {}'s \
                 unkept wait for the next look: {error}",
                self.other
            );
        }
        self.unjudged = self.unjudged.saturating_add(1);
        self.unjudged_next = tokio::time::Instant::now() + LOOK_EVERY * looks_after(self.unjudged);
    }

    /// Puts each unkept presence again, since the sessions the store
    /// holds moved and the record refusing one may have gone. One still refused was
    /// said in the log when it first came, so it isn't said again.
    ///
    /// A worker's is judged again first, as one it said while its session
    /// lived here may since have parked here rather than ended, whose name
    /// stays taken.
    async fn put_unkept(&mut self) {
        if self.unkept.is_empty() {
            if self.unsettled > 0 {
                said!(
                    "{}'s unkept were taken otherwise, {} passes on",
                    self.other,
                    self.unsettled
                );
            }
            self.unsettled = 0;
            self.unjudged = 0;
            return;
        }
        // The carries come before the reading, so no read waits between
        // the reading and the judgment it settles. That narrows the time a
        // session can park unseen to the reading's own, which settling
        // makes again where presence moved; it doesn't close it.
        let judged = self.hears_a_worker();
        let told = told_carries(judged.then(|| (self.store.clone(), self.here.clone()))).await;
        let standing = if judged {
            let Some(standing) = self.settled_reading().await else {
                self.reading_gave_up(&told);
                return;
            };
            Some(standing)
        } else {
            None
        };
        let other = self.other.clone();
        let carried = |session: &str| carried_in(&told, &other, session);
        let mut unjudged = None;
        for (session, (body, leases)) in std::mem::take(&mut self.unkept) {
            if self.unproven.contains(&session) {
                match carried(&session) {
                    Ok(true) => {
                        self.unproven.remove(&session);
                    }
                    Ok(false) => {
                        self.unproven.remove(&session);
                        said!(
                            "{} spoke for {}, which this machine's node didn't carry \
                             to it, and it isn't taken",
                            self.other,
                            crate::declared::controls_escaped(&session)
                        );
                        continue;
                    }
                    Err(error) => {
                        unjudged.get_or_insert(error);
                        self.unkept.insert(session, (body, leases));
                        continue;
                    }
                }
            }
            let taken = match &standing {
                Some(standing) => self.taken_names(&standing.presences, &session, &body, carried),
                None => Ok(Vec::new()),
            };
            let taken = match taken {
                Ok(taken) => taken,
                Err(error) => {
                    unjudged.get_or_insert(error);
                    self.unkept.insert(session, (body, leases));
                    continue;
                }
            };
            let why = || {
                format!(
                    "{} spoke for {} as {}, which a session parked here or living elsewhere \
                     answers to, so a worker can't",
                    other,
                    crate::declared::controls_escaped(&session),
                    crate::declared::controls_escaped(&taken.join(", "))
                )
            };
            let judged = standing.is_some().then_some(taken.as_slice());
            let Some(kept) = kept_again(&session, &body, judged) else {
                let from = (standing.as_ref())
                    .and_then(|standing| self.moving_from(&standing.presences, &session));
                if !self.waits_to_move(&session, (body, leases), from) {
                    said!("{}, and it isn't taken", why());
                }
                continue;
            };
            let named = if taken.is_empty() {
                None
            } else {
                Some((why(), body, taken))
            };
            self.keep_unkept(session, kept, leases, named);
        }
        self.passed(unjudged);
    }

    /// Settles `session`'s unkept `word`, whose own id is taken, where
    /// it stands through `from`, another worker, still: it waits on
    /// for that one's end, only so long, and is then let go and said.
    /// That is no pass failed, so none is counted. Where it stands
    /// through none, nothing is done and the answer is false, for the
    /// one asking to say why it isn't taken.
    fn waits_to_move(
        &mut self,
        session: &str,
        word: (Value, Option<Vec<Value>>),
        from: Option<String>,
    ) -> bool {
        let Some(machine) = from else {
            self.moving.remove(session);
            return false;
        };
        let moves = self.moves_still(session, &machine);
        if matches!(moves, Moves::Waits) {
            self.unkept.insert(session.to_owned(), word);
        } else if let Some(why_not) = moves.why_not() {
            said!(
                "{} spoke for {}, which stands through {machine} {why_not}, and it isn't \
                 taken",
                self.other,
                crate::declared::controls_escaped(session)
            );
        }
        true
    }

    /// Counts a pass over a worker's unkept words that left some as
    /// they were for `unjudged`, saying so once a run and hourly after,
    /// and sets when a look next puts them; a pass that left none
    /// starts the count again.
    fn passed(&mut self, unjudged: Option<io::Error>) {
        let Some(error) = unjudged else {
            self.unjudged = 0;
            return;
        };
        if self.unjudged.is_multiple_of(UNSETTLED_SAID_EVERY) {
            said!(
                "kept {}'s unkept as they were, {} passes in a row; looks put them \
                 again: {error}",
                self.other,
                self.unjudged + 1
            );
        }
        self.unjudged = self.unjudged.saturating_add(1);
        self.unjudged_next = tokio::time::Instant::now() + LOOK_EVERY * looks_after(self.unjudged);
    }

    /// A reading to judge a worker's unkept words by, or none, said in the
    /// log, where it can't be read. It is made away from the node's thread,
    /// so presence may move while it is, as a session here parking, whose
    /// name a worker's word must then never take: one made as presence
    /// moved is made again, and where presence keeps moving, none is
    /// taken, and the words wait for the next look, or the pass the next
    /// change brings, whichever comes first.
    async fn settled_reading(&mut self) -> Option<Arc<Reading>> {
        for _ in 0..SETTLING_READS {
            let moved = self.store.presence_moved();
            match self.reading().await {
                Ok(reading) if self.store.presence_moved() == moved => {
                    if self.unsettled > 0 {
                        said!(
                            "put {}'s unkept again once presence settled, {} passes on",
                            self.other,
                            self.unsettled
                        );
                    }
                    self.unsettled = 0;
                    return Some(reading);
                }
                Ok(_) => {}
                Err(error) => {
                    said!("kept {}'s unkept as they were: {error}", self.other);
                    return None;
                }
            }
        }
        // Said once a run, and again hourly while it never settles, as a
        // busy machine may give up at each try.
        if self.unsettled.is_multiple_of(UNSETTLED_SAID_EVERY) {
            said!(
                "kept {}'s unkept as they were, as presence moved through each of \
                 {SETTLING_READS} readings, {} passes in a row; looks put them again \
                 until it settles",
                self.other,
                self.unsettled + 1
            );
        }
        self.unsettled = self.unsettled.saturating_add(1);
        self.unsettled_next =
            tokio::time::Instant::now() + LOOK_EVERY * looks_after(self.unsettled);
        None
    }

    /// Tells an end that carries steers which talks this end follows, so
    /// it carries on with those whose sessions run on its machine.
    async fn send_follow(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let Some(inboxes) = self.inboxes.clone().filter(|_| self.said.steers) else {
            return Ok(());
        };
        let mut talks = tokio::task::spawn_blocking(move || crate::steer::open_talks(&inboxes))
            .await
            .map_err(io::Error::other)?;
        // A worker hears only of its own sessions' talks, never which talks
        // this machine's sessions have open.
        if self.worker {
            talks.retain(|talk| self.carries(&talk.address));
        }
        if talks.is_empty() {
            return Ok(());
        }
        send(writing, &Frame::Follow { talks }).await
    }

    /// Looks for changes in the quests shared and the talks followed,
    /// away from the link's own work, and sends what it finds.
    async fn look(&mut self, writing: &mut Counted<impl AsyncWrite + Unpin>) -> io::Result<()> {
        let now = tokio::time::Instant::now();
        // A word that waits for another worker's end is put at each
        // look, for the little while it waits.
        (self.moving).retain(|session, moving| moving.spent || self.unkept.contains_key(session));
        if (self.unsettled > 0 && now >= self.unsettled_next)
            || (self.unjudged > 0 && now >= self.unjudged_next)
            || self.moving.values().any(|moving| !moving.spent)
        {
            self.put_unkept().await;
        }
        self.end_held();
        self.take_waiting(writing).await?;
        self.share(Exchange::look, writing).await?;
        let Some(mut following) = self.following.take() else {
            return Ok(());
        };
        let (following, carried) = tokio::task::spawn_blocking(move || {
            let carried = following.look();
            (following, carried)
        })
        .await
        .map_err(io::Error::other)?;
        self.following = Some(following);
        for replies in carried {
            send(writing, &Frame::Replies(replies)).await?;
        }
        Ok(())
    }

    /// Hands a start the other end asks of this machine to its node, away
    /// from the link's own work, since starting waits on the holder. Its
    /// mark as the person's carry passes only where the other end is
    /// proven to be its machine, since the node reads the carry's cell as
    /// that machine's word.
    fn answer(&self, ask: u64, mut start: Start) {
        start.carries &= self.proven;
        let answering = self.answering.clone();
        let Some(node) = self.node.clone() else {
            let refused = Err(format!("{} starts nothing over this link", self.here));
            // The link outlives this call, so its loop is there to send it.
            let _ = answering.send((ask, refused));
            return;
        };
        let (named, proven) = ((self.here.clone(), self.other.clone()), self.proven);
        tokio::spawn(async move {
            let reply = starts::answer(node, named, start, proven).await;
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }

    /// Answers the one start a worker may ask, a gate or a lend this
    /// machine names it for ([`Gates::admit`]) of a quest given to it:
    /// run here by the gate's own path, with its quest and commit or id
    /// alone, a lend told the worker's name too, and answered as started,
    /// since the result crosses back as a file of the quest. How the run
    /// ended is said here, never to the worker. Any other start is
    /// refused, and why is said both here and to the worker.
    fn answer_gate(&self, ask: u64, start: &Start) {
        let worker = self.other.clone();
        let admitted = self
            .gates
            .as_ref()
            .ok_or(crate::gate::Refused::Unlisted)
            .and_then(|gates| gates.admit(&worker, start))
            .and_then(|answer| {
                let given = self
                    .exchange
                    .as_ref()
                    .is_some_and(|exchange| exchange.gives(answer.quest()));
                // Refused, the answer's place is freed as it drops.
                if given {
                    Ok(answer)
                } else {
                    Err(crate::gate::Refused::NotGiven)
                }
            });
        let reply = match admitted {
            Err(why) => {
                said!("gate: refused a start from {worker}, a worker: {why}");
                Err(format!(
                    "{} starts nothing for a worker but a gate or lend it answers: {why}",
                    self.here
                ))
            }
            Ok(answer) => match answer.command().spawn() {
                Err(error) => {
                    let noun = answer.act().noun();
                    said!("gate: couldn't start {worker}'s {noun}: {error}");
                    Err(format!("{} couldn't start the {noun}", self.here))
                }
                Ok(running) => {
                    said!(
                        "gate: answering {worker}'s {} of {} in {}",
                        answer.act().noun(),
                        answer.id(),
                        answer.quest()
                    );
                    let started = Started {
                        machine: self.here.clone(),
                        held: format!("{}-{}", answer.act().noun(), &answer.id()[..12]),
                        folder: PathBuf::new(),
                        attach: Vec::new(),
                    };
                    // Its place is held until it ends, at the latest at
                    // its limit.
                    tokio::spawn(async move {
                        let ended =
                            crate::gate::ended(running, crate::gate::LIMIT, crate::gate::GRACE)
                                .await;
                        said!(
                            "gate: {}'s {} of {} in {} ended: {ended}",
                            answer.worker(),
                            answer.act().noun(),
                            answer.id(),
                            answer.quest(),
                        );
                    });
                    Ok(Response::Started(started))
                }
            },
        };
        // The link outlives this call, so its loop is there to send it.
        let _ = self.answering.send((ask, reply));
    }

    /// Delivers a steer the other end carries to the session it names here,
    /// saying it reached this machine, where this end carries steers.
    fn steered(&mut self, address: &str, steer: &Value, checked: bool) -> Result<Response, String> {
        let here = self.here.clone();
        match self.following.as_mut() {
            Some(following) => {
                following
                    .deliver(address, steer, checked)
                    .map(|()| Response::Steered {
                        machine: here,
                        by: None,
                        carries_on: false,
                        carries_with: false,
                    })
            }
            None => Err(format!("{here} carries no steers over this link")),
        }
    }

    /// Has this machine renew what it runs as the other end asks in
    /// `frame`: rebuild itself ([`Self::update`]) or take a build
    /// ([`Self::take_build`]). Any other frame asks neither.
    fn renew(&self, frame: Frame) {
        match frame {
            Frame::Update { ask } => self.update(ask),
            Frame::Take {
                ask,
                from,
                kind,
                path,
            } => self.take_build(ask, &from, crate::take::Take { kind, path }),
            _ => {}
        }
    }

    /// Hands an update the other end asks of this machine to its node, away
    /// from the link's own work, since it takes minutes: only when the
    /// other end is proven to be its machine, so nobody else may ask.
    fn update(&self, ask: u64) {
        let answering = self.answering.clone();
        let refused = if self.proven {
            self.node
                .clone()
                .ok_or_else(|| format!("{} updates over no link", self.here))
        } else {
            Err(format!(
                "{} updates only when asked over a link its key proved, which this one isn't",
                self.here
            ))
        };
        let node = match refused {
            Ok(node) => node,
            Err(why) => {
                said!(
                    "{} asked {} to update, refused: {why}",
                    self.other,
                    self.here
                );
                // The link outlives this call, so its loop is there to send it.
                let _ = answering.send((ask, Err(why)));
                return;
            }
        };
        said!("{} asked {} to update", self.other, self.here);
        let here = self.here.clone();
        tokio::spawn(async move {
            let reply = starts::update(node, here).await;
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }

    /// Hands a take the other end asks of this machine to its node, away
    /// from the link's own work, since fetching a build takes minutes. A
    /// take has a new build run here, so it is handed on only when the
    /// other end is proven to be its machine and says its own node was
    /// asked it: one it hands on for a third machine, over a second link,
    /// is refused. So is a path spelled as no store path is, before this
    /// end says anything of it: the machine that dialled this end reads
    /// its log for words that say it was turned away, so the log says
    /// why a take was refused in words of its own, never the asker's.
    fn take_build(&self, ask: u64, from: &str, take: crate::take::Take) {
        use crate::take::told::handed;
        let answering = self.answering.clone();
        let between = (self.other.as_str(), self.here.as_str());
        let refused = if let Err(why) = crate::take::spelled(&take.path) {
            Err(("its path is spelled as no store path is", why))
        } else if !self.proven {
            Err((
                "no key proved this link",
                format!(
                    "{} takes a build only when asked over a link its key proved, which \
                     this one isn't",
                    self.here
                ),
            ))
        } else if from != self.other {
            Err((
                "it was handed on for another machine",
                format!(
                    "{} takes a build only from the machine whose node was asked it, and {} \
                     handed on one asked of {from}'s",
                    self.here, self.other
                ),
            ))
        } else {
            self.node.clone().ok_or_else(|| {
                (
                    "this end has no node",
                    format!("{} takes builds over no link", self.here),
                )
            })
        };
        let node = match refused {
            Ok(node) => node,
            Err((said, why)) => {
                said!("{}", handed(between, &take, Some(said)));
                // The link outlives this call, so its loop is there to send it.
                let _ = answering.send((ask, Err(why)));
                return;
            }
        };
        said!("{}", handed(between, &take, None));
        let between = (self.here.clone(), self.other.clone());
        tokio::spawn(async move {
            let reply = starts::take(node, between, take).await;
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }

    /// Carries `quest`'s sessions off this machine to `to` as the other
    /// end asks for the person, away from the link's own work, since it
    /// waits minutes for them to end: only when the other end is proven
    /// to be its machine and its node `checked` the person asked, so no
    /// agent there carries a session here, and never as anyone but the
    /// person.
    fn carry(&self, ask: u64, (quest, to): (String, String), checked: bool) {
        let answering = self.answering.clone();
        let hands = if !self.proven {
            Err(format!(
                "{} carries a session only when asked over a link its key proved, which \
                 this one isn't",
                self.here
            ))
        } else if !checked {
            Err(format!(
                "{} didn't say it saw the person ask, so {} carries none of {quest}'s \
                 sessions for it",
                self.other, self.here
            ))
        } else {
            self.node
                .clone()
                .zip(
                    self.exchange
                        .as_ref()
                        .map(|exchange| exchange.places().clone()),
                )
                .ok_or_else(|| format!("{} carries no sessions over this link", self.here))
        };
        let (node, places) = match hands {
            Ok(hands) => hands,
            Err(why) => {
                let (asked, outcome) = (
                    format!("carry {quest} to {to}"),
                    format!(", refused: {why}"),
                );
                said!("{}", asked_said(&self.other, &self.here, &asked, &outcome));
                // The link outlives this call, so its loop is there to send it.
                let _ = answering.send((ask, Err(why)));
                return;
            }
        };
        let asked = format!("carry {quest} to {to}");
        said!(
            "{}",
            asked_said(&self.other, &self.here, &asked, ", for the person")
        );
        let here = self.here.clone();
        tokio::spawn(async move {
            let reply = starts::carry(node, places, here, (quest, to)).await;
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }

    /// Ends the session held here as `held` for good, as the other end
    /// asks for `by`, away from the link's own work, since the session has
    /// a grace to save what it holds: only when the other end is proven
    /// to be its machine, as for a carry, and only for the person.
    fn end(&self, ask: u64, held: String, by: &hold::end::Asker) {
        match by {
            hold::end::Asker::Starter(cell) => return self.end_start(ask, held, cell, None),
            hold::end::Asker::Orphaned(orphaned) => {
                let cell = orphaned.starter.clone();
                return self.end_start(ask, held, &cell, Some(orphaned.clone()));
            }
            hold::end::Asker::Person | hold::end::Asker::Session(_) => {}
        }
        let answering = self.answering.clone();
        let folder = if self.proven {
            self.held
                .clone()
                .ok_or_else(|| format!("{} ends no held sessions over this link", self.here))
        } else {
            Err(format!(
                "{} ends a held session only when asked over a link its key proved, which \
                 this one isn't",
                self.here
            ))
        };
        // A session's end is proved only where both run, by that node's
        // record of orchestrations, so across a link only the person's is.
        let may = folder.and_then(|folder| match by {
            hold::end::Asker::Person => Ok(folder),
            hold::end::Asker::Orphaned(hold::end::Orphaned { ender: address, .. })
            | hold::end::Asker::Session(address)
            | hold::end::Asker::Starter(address) => Err(format!(
                "{} ends a held session over a link only for the person, not for {address}, \
                 whose orchestration is proved only where both run",
                self.here
            )),
        });
        let folder = match may {
            Ok(folder) => folder,
            Err(why) => {
                let (asked, outcome) =
                    (format!("end {held}"), format!(" for {by}, refused: {why}"));
                said!("{}", asked_said(&self.other, &self.here, &asked, &outcome));
                // The link outlives this call, so its loop is there to send it.
                let _ = answering.send((ask, Err(why)));
                return;
            }
        };
        let (asked, outcome) = (format!("end {held}"), format!(", for {by}"));
        said!("{}", asked_said(&self.other, &self.here, &asked, &outcome));
        let here = self.here.clone();
        tokio::spawn(async move {
            let id = held.clone();
            let ended =
                tokio::task::spawn_blocking(move || hold::end::end(&folder, &id, hold::end::GRACE))
                    .await;
            let reply = match ended {
                Ok(Ok(ending)) => Ok(Response::Ended {
                    machine: here,
                    held,
                    ending,
                }),
                Ok(Err(error)) => Err(format!("{held} didn't end on {here}: {error}")),
                Err(error) => Err(format!("its end stopped: {error}")),
            };
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }

    /// Hands the end the other end asks of the session held here as
    /// `held`, for `cell`, whose start it is by the other end's book, to
    /// this machine's node, away from the link's own work: only when the
    /// other end is proven to be its machine, since the node ends it only
    /// where it booked that start as relayed from there.
    fn end_start(&self, ask: u64, held: String, cell: &str, orphaned: Option<hold::end::Orphaned>) {
        let node = match (self.proven, self.node.clone()) {
            (true, Some(node)) => Ok(node),
            (true, None) => Err(format!(
                "{} ends no held sessions over this link",
                self.here
            )),
            (false, _) => Err(format!(
                "{} ends a start for its starter only when asked over a link its key \
                 proved, which this one isn't",
                self.here
            )),
        };
        let answering = self.answering.clone();
        let node = match node {
            Ok(node) => node,
            Err(why) => {
                said!(
                    "{} asked {} to end {held:?} for its starter {cell:?}, refused: {why}",
                    self.other,
                    self.here
                );
                // The link outlives this call, so its loop is there to send it.
                let _ = answering.send((ask, Err(why)));
                return;
            }
        };
        let (from, cell) = (self.other.clone(), cell.to_owned());
        tokio::spawn(async move {
            let reply = starts::end_start(node, from, held, (cell, orphaned)).await;
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }

    /// Keeps what the other end says its machine is
    /// ([`Self::keep_machine`]), and tells it this machine's sessions
    /// anew where that moved how many of them it is told
    /// ([`Self::retell`]).
    async fn hear_machine(
        &mut self,
        said: Machine,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let few = self.homed.tells_few();
        self.keep_machine(said);
        self.keep_few()?;
        self.follow_awaited();
        self.retell(few, writing).await
    }

    /// Follows the talks the other end asked to while what it asks was
    /// refused ([`Homed::refuses_asks`]), once it has said what it
    /// declares and isn't heard as a worker. A worker's are let go, as
    /// they are refused where it says them declared.
    fn follow_awaited(&mut self) {
        if self.homed.refuses_asks() {
            return;
        }
        let Some(talks) = self.awaited_follow.take() else {
            return;
        };
        if !self.hears_a_worker()
            && let Some(following) = self.following.as_mut()
        {
            following.follow(talks);
        }
    }

    /// Keeps what the other end says its machine is, which only it can
    /// say: a machine named otherwise is refused, and it is ready while
    /// this link carries it, whatever it claims. A worker is withheld the
    /// quests above those shared with it, and so is a machine that declares
    /// nothing of itself, as a node does for a while as it restarts, even
    /// while what it last declared stands in for nothing.
    fn keep_machine(&mut self, mut said: Machine) {
        if said.name != self.other {
            self.kept(
                &said.name,
                Err(refusal(format!("{} spoke for another machine", self.other))),
            );
            return;
        }
        said.state = Readiness::Ready;
        // Stopped is said by this node's way in to it, never by the
        // machine, and a link up says it isn't.
        said.stopped = None;
        // Whether it is a worker is this end's to say: a worker saying it
        // isn't one, or a peer saying it is, changes nothing.
        said.worker = self.worker;
        // So is whom it is held for, by the node placing work.
        said.held_for = facts::HeldFor::AsBooked;
        // A node restarting, or too slow to answer its end, has it say its
        // machine with nothing declared; what the machine last declared
        // stands for a while, so a carry isn't refused for ground the
        // machine still stands on. A node that answered declaring nothing
        // is taken at its word at once.
        let said_nothing = std::mem::take(&mut said.declares_nothing);
        said.declared = self.heard_declared.heard(
            &self.other,
            (said.declared.take(), said_nothing),
            tokio::time::Instant::now(),
        );
        if let Some(exchange) = self.exchange.as_mut() {
            exchange.withhold_above(declared_heard::withheld_above(
                said.declared.as_ref(),
                self.heard_declared.standing_in(),
            ));
        }
        // An end that takes no facts says none either; one that said some
        // all the same is taken for no more than it said it was.
        if self.said.facts {
            self.homed.heard(said.declared.as_ref(), said_nothing);
            self.rehome();
        }
        self.handover.other_leaves = said
            .declared
            .as_ref()
            .and_then(|declared| declared.leaves_at);
        self.kept(&said.name, self.store.put_machine(&said));
    }

    /// Whether this end carries no quest with the other as it hears
    /// something said of one: an end waited on for what it declares is
    /// waited on no longer once it speaks of a quest, and is served as
    /// a worker from that word on ([`Homed`]).
    fn apart_at_a_share(&mut self) -> bool {
        if self.homed.spoke() {
            self.rehome();
        }
        self.homed.apart()
    }

    /// Settles whom this end carries quests with, once either end has
    /// said what its machine is, and tells the log what moved: that it
    /// begins, otherwise than a lasting machine does with its like; why
    /// it carries none, once for each thing this end says it is; and
    /// that the link ends to begin again ([`Homed`]).
    fn rehome(&mut self) {
        let said = match self.homed.settle() {
            Some(Rehomed::Began(carrying)) => {
                // Served as a worker in what is shared alone: the gates
                // a worker's way in is given, and what a worker may not
                // ask ([`Self::refused_of_worker`]), go by the way in.
                // One that never said it is a worker begins no quest:
                // that would mark for good what a slow node misled.
                if carrying == Carrying::AsWorker {
                    let served = if self.homed.there == There::Worker {
                        Exchange::for_worker
                    } else {
                        Exchange::for_worker_undeclared
                    };
                    self.exchange = self.exchange.take().map(served);
                }
                self.homed.began_said(carrying, &self.other)
            }
            Some(Rehomed::Again) => Some(format!(
                "{} may be shared quests with now, and what it said of them before was let \
                 go, so the link ends to begin again and hear it",
                self.other
            )),
            Some(Rehomed::Moved(began)) => Some(self.homed.moved_said(began, &self.other)),
            None => self.homed.apart_said(&self.other),
        };
        if let Some(said) = said {
            said!("{said}");
        }
    }

    /// Says what this end's machine is, measured now, to an end that hears
    /// it, and keeps whether it is a worker for an end that doesn't.
    /// Measuring reads a few files, or runs `sysctl` on a Mac, so it runs
    /// away from the link's own work.
    async fn send_machine(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let (here, realm) = (self.here.clone(), self.realm.clone());
        let sources = match &self.declared {
            Declaring::Sources(sources) => (**sources).clone(),
            Declaring::Measured(measure) => {
                let measure = measure.clone();
                let mut machine = tokio::task::spawn_blocking(move || measure())
                    .await
                    .map_err(io::Error::other)?;
                // The node reads its own file, so a machine declaring
                // nothing truly does, as one a node answers for.
                machine.declares_nothing = machine.declared.is_none();
                return self.say_machine(machine, writing).await;
            }
            Declaring::Node(node) => match measured_by(node).await {
                // The node answered, so a machine declaring nothing truly
                // does, and the far end mustn't keep what it declared.
                Some(mut machine) => {
                    machine.declares_nothing = machine.declared.is_none();
                    return self.say_machine(machine, writing).await;
                }
                // Nothing the account's files declare is said for it:
                // anything running as the account could have written them.
                None => facts::Sources {
                    declared: None,
                    ..facts::Sources::here()
                },
            },
        };
        // A file read here answers at once, so a machine whose file declares
        // nothing, or can't be read, truly declares nothing; only a node too
        // slow to answer leaves the far end keeping what it last declared.
        let read_its_file = sources.declared.is_some();
        let machine = tokio::task::spawn_blocking(move || {
            let mut machine = facts::measure_in(&here, &realm, &sources);
            machine.declares_nothing = read_its_file && machine.declared.is_none();
            machine
        })
        .await
        .map_err(io::Error::other)?;
        self.say_machine(machine, writing).await
    }

    /// Says `machine`, this end's own, with the health this end watches,
    /// to an end that takes facts.
    async fn say_machine(
        &mut self,
        mut machine: Machine,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let few = self.homed.tells_few();
        self.homed.said(&machine);
        self.keep_few()?;
        self.rehome();
        self.retell(few, writing).await?;
        if !self.said.facts {
            return Ok(());
        }
        machine.health = self
            .health
            .told
            .as_ref()
            .and_then(|health| health.borrow().clone());
        if let Some(held) = self.held.as_deref() {
            machine.holds = Some(hold::running(held));
        }
        self.handover.leaves = machine
            .declared
            .as_ref()
            .and_then(|declared| declared.leaves_at);
        send(writing, &Frame::Machine(Box::new(machine))).await
    }

    /// Offers the other end whatever it still lacks, then says again that
    /// what this link carried here stands, and what this end's machine is
    /// now, and whether it has handed over.
    async fn keep(&mut self, writing: &mut Counted<impl AsyncWrite + Unpin>) -> io::Result<()> {
        self.hearing.arrived(self.arrived.load(Ordering::Relaxed));
        if self.hearing.gone(now()) {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!("{} has said nothing for {SILENT_AFTER:?}", self.other),
            ));
        }
        // A message is sent as the store's watch tells of it, and a watch
        // can miss one and say nothing: a Mac's messages stopped crossing
        // for 38 minutes on 22 November while its link stood. The mark
        // below is where the next link begins its offer, so what was
        // missed is offered first, or it would never cross.
        self.catch_up(writing).await?;
        self.keep_carried()?;
        self.keep_held_back();
        // A starter the node named none for is asked about again here too,
        // so one booked late still crosses while no presence changes.
        let living = self.living().await?;
        self.ask_starters(&living);
        self.send_machine(writing).await?;
        // A node that hasn't answered by this keep is waited on no more.
        if self.homed.kept() {
            self.rehome();
        }
        self.hand_over(writing).await?;
        self.keep_tally(&writing.tally);
        Ok(())
    }

    /// Asks this machine's node, away from the link's loop, who started
    /// those of the `living` sessions held here that are due an ask.
    fn ask_starters(&mut self, living: &BTreeMap<String, (Arc<Value>, Option<String>)>) {
        if let Some(node) = self.node.as_deref() {
            let held: Vec<&str> = living
                .values()
                .filter_map(|(_, held)| held.as_deref())
                .collect();
            self.starters.ask(node, &held);
        }
    }

    /// Keeps what an ask of this machine's node found of who started its
    /// held sessions, telling once of each way it couldn't say until it
    /// says again, and sends the presences whose starter it named.
    async fn learned(
        &mut self,
        found: started::Learned,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        match self.starters.learned(found, tokio::time::Instant::now()) {
            Some(started::Told::Unasked(why)) => said!(
                "who started {}'s held sessions goes unsaid to {} until its node says: {why}",
                self.here,
                self.other
            ),
            Some(started::Told::Again) => said!(
                "who started {}'s held sessions is said to {} again, as its node says",
                self.here,
                self.other
            ),
            None => {}
        }
        self.send_presence(writing).await
    }

    /// Tells an end that can release this machine that it has handed over
    /// (`handover::handed_over`), once it has, saying first all it holds
    /// of the quests it shares.
    async fn hand_over(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        if !self.handover.releases {
            return Ok(());
        }
        // The holds as they stand now, not as a reading of presence kept:
        // a held build writes no presence, so its hold moves no reading,
        // and one kept from before it would let this machine go while it
        // runs. Its sessions are matched to these same holds, so none is
        // counted twice; a hold newer than the reading counts on its own.
        let (store, holder) = (self.store.clone(), self.held.clone());
        let (reading, held) = tokio::task::spawn_blocking(move || {
            let held = holder.as_deref().map(hold::held).unwrap_or_default();
            (store.reading_away(), held)
        })
        .await
        .map_err(io::Error::other)?;
        let held_as: Vec<Option<String>> = self
            .living_in(&reading, &held)
            .into_values()
            .map(|(_, id)| id)
            .collect();
        let running = handover::running(&held_as, &held);
        self.handover.ran |= running > 0;
        let Handover { leaves, ran, .. } = self.handover;
        if !handover::handed_over(leaves, jiff::Timestamp::now(), ran, running) {
            return Ok(());
        }
        // An end this one carries no quest with has been handed nothing,
        // and would let the machine go on its word.
        if self.homed.apart() {
            if self.homed.keeps_back() {
                said!(
                    "{} isn't told this machine has handed over: no quest is shared with it, \
                     so it has been handed nothing, and would let the machine go",
                    self.other
                );
            }
            return Ok(());
        }
        self.share(Exchange::look, writing).await?;
        // Said only once every share before it has gone: while some still
        // wait on the pace, a later keep says it.
        if !self.outbox.is_empty() {
            return Ok(());
        }
        send(writing, &Frame::HandedOver).await
    }

    /// Takes the other end's word that its machine has handed over, if that
    /// machine last declared it leaves ([`handover::leaving`]) and this end
    /// holds all it said: frames cross in the order they are said, so
    /// every file it holds has been heard of, and asked for if wanted.
    fn heard_handed_over(&mut self) {
        // An older end says it has handed over for a machine kept for
        // good too, and one whose leaving went unheard may say anything,
        // so this end lets go only of a machine it heard declare one.
        let Some(leaves) = handover::leaving(self.handover.other_leaves) else {
            if self.handover.kept_heard.is_multiple_of(KEPT_SAID_EVERY) {
                let declares = self
                    .handover
                    .other_leaves
                    .map_or_else(|| "no leaving".to_owned(), |at| format!("it stays ({at})"));
                said!(
                    "{} says it has handed over, but it declares {declares}, so it isn't let go: \
                     an older node hands over a machine kept for good too, and it stays held \
                     until its maker declares a leaving",
                    self.other
                );
            }
            self.handover.kept_heard += 1;
            return;
        };
        self.handover.kept_heard = 0;
        // Frames cross in the order they are said only to an end that
        // hears them: one that carries no quest with the other let go of
        // all it said it holds, so its word proves nothing here.
        if self.homed.apart() {
            if self.homed.unheard_said() {
                said!(
                    "{} says it has handed over, but no quest is shared with it, so nothing it \
                     holds was heard and it isn't let go",
                    self.other
                );
            }
            return;
        }
        let (lacking, quests) = self
            .exchange
            .as_ref()
            .map_or((0, Vec::new()), Exchange::waiting_on);
        if self.handover.skipped_shares.load(Ordering::Relaxed) {
            said!(
                "{} has handed over, but sent shares of a kind this node can't read, so it can't \
                 tell its files all reached this machine; update this node to read them",
                self.other
            );
        } else if lacking == 0 {
            said!(
                "{} has handed over: it declares it leaves at {leaves}, and no work runs there \
                 now after some ran or its handover began",
                self.other
            );
            self.handover.done = true;
        } else {
            said!(
                "{} has handed over, but {lacking} of its files aren't taken here yet, of {}",
                self.other,
                quests.join(", ")
            );
        }
    }

    /// Has the exchange act on the disk, away from the link's own work,
    /// and sends what it says. A quest that fails to share is told of and
    /// tried again at the next look, rather than ending the link, which
    /// would only meet it again at every redial. An end that carries no
    /// quest with the other now ([`Homed`]) neither looks nor hears.
    async fn share(
        &mut self,
        act: impl FnOnce(&mut Exchange) -> io::Result<Vec<Say>> + Send + 'static,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        if self.homed.apart() {
            return Ok(());
        }
        let Some(mut exchange) = self.exchange.take() else {
            return Ok(());
        };
        let mut acting = tokio::task::spawn_blocking(move || {
            let says = act(&mut exchange);
            (exchange, says)
        });
        // The link says its machine each minute the act takes, as it would
        // at each keep, so the other end doesn't take it as gone. Acts
        // over many large ledgers took minutes on a busy machine, and on
        // 23 November its link to a Mac dropped twice for silence while
        // its share went on.
        let mut keeping =
            tokio::time::interval_at(tokio::time::Instant::now() + KEEP_EVERY, KEEP_EVERY);
        let (mut exchange, says) = loop {
            tokio::select! {
                acted = &mut acting => break acted.map_err(io::Error::other)?,
                _ = keeping.tick() => self.send_machine(writing).await?,
            }
        };
        // Written here, a finding reaches this machine's sessions and, as
        // any message does, the other's.
        for draft in exchange.findings() {
            let (id, body) = mesh::written(&draft, std::process::id());
            self.kept(&id, self.store.put_message(&id, &body).map(drop));
        }
        self.exchange = Some(exchange);
        match says {
            // What this end says it is moved whom it shares with while
            // it acted, so nothing more is said.
            Ok(_) if self.homed.apart() => {}
            Ok(says) => {
                // What the pace has wait, and what was said after it, is
                // kept for the link's loop to send as the pace lets it,
                // so the link's other work goes on meanwhile.
                for say in says {
                    self.say(Frame::Share(say), writing).await?;
                }
            }
            Err(error) => said!(
                "sharing quests with {}: {}",
                self.other,
                failure_said(&error)
            ),
        }
        Ok(())
    }

    /// Keeps what this link has sent so far in the store, for health to
    /// say ([`tally`]).
    fn keep_tally(&self, tally: &tally::Tally) {
        if let Err(error) = self.store.put_tally(&self.other, tally) {
            said!("what was sent to {} isn't kept: {error}", self.other);
        }
    }

    /// Tells of a record the store refused. One bad record is the other
    /// end's to fix, so the link carries on with the rest rather than
    /// ending, which would only meet the same record at every redial.
    /// The record's name and the store's refusal, which may quote it, are
    /// the other end's words, so each is said escaped.
    fn kept(&self, record: &str, put: io::Result<()>) {
        if let Err(error) = put {
            said!("{}", kept_refused(record, &self.other, &error));
        }
    }

    /// Sends every message within reach the other end lacks, and what the
    /// last link held back that it can use now, and this machine's living
    /// sessions, once each unkept presence is put again, as a watch that
    /// missed a session ending here tells no presence change, only a
    /// rescan or the next keep. What the other end can't use is held back
    /// as ever, so a link opening again after a drop holds back again, as
    /// its Have is answered, what the last held back, until the first
    /// presences there, or a later minute's catch-up, judge it.
    async fn catch_up(&mut self, writing: &mut Counted<impl AsyncWrite + Unpin>) -> io::Result<()> {
        self.put_unkept().await;
        let ids = self.reached_or_held();
        self.send_messages(ids, writing, true).await?;
        self.hearing.caught_up.get_or_insert_with(now);
        self.send_presence(writing).await
    }

    /// Sends the messages among `ids` the other end doesn't hold yet,
    /// except those that stay on this machine and, when `judged`, those
    /// it can't use, which are held back until it can.
    async fn send_messages(
        &mut self,
        ids: Vec<String>,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
        judged: bool,
    ) -> io::Result<()> {
        let mut lives = None;
        // What is held moves the record as it moves, so a send that fails
        // after it still leaves it to be kept as the link ends.
        for id in ids {
            if self.held_back.aged.contains(&id) {
                continue;
            }
            if self.has.contains(&id) {
                // The far end holds it, so it is held back no more.
                self.held_back.changed |= self.held_back.ids.remove(&id);
                continue;
            }
            let Some(body) = self.store.message(&id) else {
                continue;
            };
            if mesh::stays_here(&body, |earlier| self.store.message(earlier)) {
                self.has.insert(id);
                continue;
            }
            if judged {
                let lives = lives.get_or_insert_with(|| {
                    let worker = self.sends_to_a_worker();
                    usable::Lives::of(&self.store.presences(), &self.other, worker, now())
                        .hearing(self.spoken.values())
                });
                if !lives.use_for(&body, |earlier| self.store.message(earlier)) {
                    self.held_back.changed |= self.held_back.ids.insert(id);
                    continue;
                }
            }
            if self.held_back.ids.remove(&id) {
                self.held_back.released.insert(id.clone());
            }
            self.has.insert(id.clone());
            send(writing, &Frame::Message { id, body }).await?;
        }
        Ok(())
    }

    /// The messages a catch-up judges: those within reach, and those the
    /// last link held back from before it, however long ago they were
    /// sent, and nothing else older. What is held back waits on where
    /// its peers live, which moves with no word from the other end, as
    /// when a machine has been out of reach long enough to count no more.
    fn reached_or_held(&self) -> Vec<String> {
        let mut ids = self.store.message_ids(self.reach);
        let within: HashSet<&String> = ids.iter().collect();
        let kept: Vec<String> = self
            .held_back
            .ids
            .iter()
            .filter(|id| !within.contains(id))
            .cloned()
            .collect();
        ids.extend(kept);
        ids
    }

    /// Sends the messages held back from the other end that it can use
    /// now, once a presence of a session there arrived that `moved` what
    /// messages reach it by: its first, or one whose addresses or groups
    /// moved.
    async fn send_held_back(
        &mut self,
        moved: bool,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        if !moved || self.held_back.ids.is_empty() {
            return Ok(());
        }
        self.held_back.judged = true;
        let held: Vec<String> = self.held_back.ids.iter().cloned().collect();
        self.send_messages(held, writing, true).await
    }

    /// Notes what `frame`, a presence a worker said of a session of its
    /// own, says that session is reached by, and answers whether that
    /// moved: its first, or one naming other addresses. It is noted as
    /// said, before the presence is judged, since a session whose
    /// presence is kept without a name, held back or not taken hears its
    /// address on its machine all the same. Anything else, and a session
    /// past [`MOST_SPOKEN`], is left alone.
    fn spoke(&mut self, frame: &Frame) -> bool {
        let Frame::Presence { session, body, .. } = frame else {
            return false;
        };
        if body.get(stubs::RELAYED_FROM).is_some() || !speaks_for(body, &self.other) {
            return false;
        }
        let said = usable::Reached::said(session, body);
        match self.spoken.get(session) {
            Some(before) if *before == said => return false,
            None if self.spoken.len() >= MOST_SPOKEN => return false,
            _ => {}
        }
        self.spoken.insert(session.clone(), said);
        true
    }

    /// Counts as said, for each session the far end's Have says still
    /// lives, what its presence kept here from an earlier link says it
    /// is reached by. A worker out of reach ten minutes has its
    /// presences counted as gone until each is said again, so what was
    /// sent to its sessions meanwhile would wait for them, and one over
    /// an hour old could be set aside at the minute's keep before they
    /// came, never to be sent; counted so, it goes as the link catches
    /// up. No more than [`MOST_SPOKEN`] are counted.
    fn spoke_before(&mut self, living: &HashSet<String>) {
        for presence in self.store.presences() {
            if self.spoken.len() >= MOST_SPOKEN {
                return;
            }
            if presence.elsewhere.as_deref() == Some(self.other.as_str())
                && living.contains(&presence.session)
            {
                let said = usable::Reached::said(&presence.session, &presence.body);
                self.spoken.entry(presence.session).or_insert(said);
            }
        }
    }

    /// Takes `presence`, a session's the other end sent, and sends the
    /// messages held back that it now reaches when it moved what messages
    /// reach that session by. Anything but a presence it leaves alone.
    async fn take_presence(
        &mut self,
        presence: Frame,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let Frame::Presence {
            session,
            body,
            leases,
            held,
            started_by,
        } = presence
        else {
            return Ok(());
        };
        let session = session.as_str();
        let routed = paced::routed(&body);
        let moved = self.routes.get(session) != Some(&routed);
        if moved {
            self.routes.insert(session.to_owned(), routed);
        }
        self.hear_presence(session, body, leases, held, started_by);
        self.take_waiting(writing).await?;
        self.send_held_back(moved, writing).await
    }

    /// Takes a message from the other end, and judges again what it
    /// answers if that was held back, sending it once a peer there can use
    /// it: an answer proves the far end saw the message, not that the
    /// peer it names is there.
    async fn take_message(
        &mut self,
        id: &str,
        body: Value,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let answered = body.get("re").and_then(Value::as_str).map(str::to_owned);
        if self.hears_a_worker() {
            self.hear_message(id, &said_on_worker(body, &self.other))
                .await;
        } else {
            self.hear_message(id, &body).await;
        }
        match answered {
            Some(answered) if self.held_back.ids.contains(&answered) => {
                self.send_messages(vec![answered], writing, true).await
            }
            _ => Ok(()),
        }
    }

    /// Sends what changed in this machine's living sessions since last
    /// sent, each to a worker only as far as it reads it ([`interest`]).
    async fn send_presence(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let (reading, mut living, carried) = self.read_living(Store::carried_leases).await?;
        let interest = self
            .worker
            .then(|| interest::Interest::of(&reading, &self.other));
        self.handover.ran |= !living.is_empty();
        let unsaid = self.fewer(&mut living);
        let stubbed = self.stubs_into(&reading, &mut living);
        let ended: Vec<String> = self
            .sent
            .keys()
            .filter(|session| !living.contains_key(*session))
            .cloned()
            .chain(unsaid)
            .collect();
        if !ended.is_empty() {
            self.send_last_held(&ended, interest.as_ref(), writing)
                .await?;
        }
        for session in ended {
            self.sent.remove(&session);
            self.pacing.ended(&session);
            self.cuts.ended(&session);
            send(writing, &Frame::Ended { session }).await?;
        }
        self.ask_starters(&living);
        let now = tokio::time::Instant::now();
        for (session, (body, held)) in living {
            // A stub is cut to who its session is already.
            let stub = stubbed.contains(&session);
            let body = match &interest {
                Some(interest) if !stub => self.cuts.of(&session, &body, interest.wants(&body)),
                _ => body,
            };
            let started_by = held
                .as_deref()
                .and_then(|held| self.starters.of(held))
                .map(str::to_owned);
            let read = self.pacing.read(&session, &body);
            let leases = if stub {
                Vec::new()
            } else {
                carried.get(&session).cloned().unwrap_or_default()
            };
            let said = Sent::of(body, read, leases, held, started_by);
            // A session new, or whose leases, holder or starter moved,
            // goes at once; one whose far read moved goes when its pace
            // allows, and one that only ticked when a minute does, or ten
            // to a worker, which acts on no far `at`, each as it then
            // reads; one the same as sent goes not.
            match said.after(self.sent.get(&session)) {
                paced::Going::Not => {
                    self.pacing.settled(&session);
                    continue;
                }
                going if !self.pacing.allows(&session, now, going.after(self.worker)) => {
                    continue;
                }
                _ => {}
            }
            let body = unclaimed(&said.body);
            // To an end that takes patches, a session it was said goes as
            // what moved of it since ([`patch`]).
            let moved = self
                .sent
                .get(&session)
                .filter(|_| self.said.patches)
                .and_then(|before| patch::between(&unclaimed(&before.body), &body));
            let frame = match moved {
                Some(moved) => Frame::Patch {
                    session: session.clone(),
                    set: moved.set,
                    unset: moved.unset,
                    leases: Some(said.leases.clone()),
                    held: said.held.clone(),
                    started_by: said.started_by.clone(),
                },
                None => Frame::Presence {
                    session: session.clone(),
                    body,
                    leases: Some(said.leases.clone()),
                    held: said.held.clone(),
                    started_by: said.started_by.clone(),
                },
            };
            send(writing, &frame).await?;
            self.pacing.sent(&session, now);
            let said = said.going_after(self.sent.get(&session));
            self.sent.insert(session, said);
        }
        Ok(())
    }

    /// Leaves in `living`, this machine's sessions, no more than
    /// [`stubs::MOST_FROM`] where both ends declare themselves workers
    /// ([`Homed::tells_few`]), as a home tells a room no more of another
    /// room's: those the other end was told before keep their place, so
    /// one new can't end a living session there, the rest go in the
    /// order of their ids, and each left out is named to the log once
    /// while it is. One told before and left out now ends at the other
    /// end, as one that ended here does.
    ///
    /// What is given back is each newly left out that this link never
    /// told, to be said ended once as well: a link before this one may
    /// have told it, and the Have that opened this one named it as
    /// living, so the other end keeps it, out of reach, until it hears
    /// its end. While the other end has yet to say its machine none is
    /// given back: it may be a lasting machine, which is told every
    /// session once it says so, and an end said meanwhile had it let go
    /// a living session and its leases at every link made again. They
    /// wait in `unended` for that end to be heard a worker. One that
    /// ends here as it waits is given back at once, whatever the other
    /// end is: its end is true, and the Have named it as living.
    fn fewer(&mut self, living: &mut Living) -> Vec<String> {
        let mut unsaid: Vec<String> = (self.unended.iter())
            .filter(|session| !living.contains_key(*session))
            .cloned()
            .collect();
        if !self.homed.tells_few() || living.len() <= stubs::MOST_FROM {
            self.untold.clear();
            self.unended.clear();
            return unsaid;
        }
        let mut told: Vec<(bool, String)> = living
            .keys()
            .map(|session| (!self.sent.contains_key(session), session.clone()))
            .collect();
        told.sort();
        let untold: HashSet<String> = told
            .split_off(stubs::MOST_FROM)
            .into_iter()
            .map(|(_, session)| session)
            .collect();
        for session in &untold {
            living.remove(session);
            if !self.untold.contains(session) {
                said!(
                    "{} isn't told of {}, living here: a worker tells another of {} of its \
                     sessions",
                    self.other,
                    crate::declared::controls_escaped(session),
                    stubs::MOST_FROM
                );
                if self.sent.contains_key(session) {
                    continue;
                }
                if self.homed.unheard() {
                    self.unended.insert(session.clone());
                } else {
                    unsaid.push(session.clone());
                }
            }
        }
        self.unended.retain(|session| untold.contains(session));
        self.untold = untold;
        unsaid
    }

    /// Tells the other end this machine's sessions anew where what it is
    /// told of them moved with what either end is: those left out when it
    /// was told `few` go now that it isn't, and those past the most end
    /// there now that it is. Those left out while it had yet to say
    /// its machine, which this link never told, are said ended once it
    /// is heard to be a worker ([`Self::fewer`]). What was held back
    /// from it as from a
    /// worker ([`Self::sends_to_a_worker`]) is judged again as well
    /// once it isn't one, rather than at the next minute's keep, and
    /// what a keep set aside of it past [`HELD_FOR`] with it: a lasting
    /// machine whose first `Machine` came after this end's first keep
    /// would otherwise go without every such line over an hour old for
    /// as long as the link stood.
    async fn retell(
        &mut self,
        few: bool,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let moved = few != self.homed.tells_few();
        if moved && (!self.untold.is_empty() || self.sent.len() > stubs::MOST_FROM) {
            self.send_presence(writing).await?;
        }
        if self.homed.tells_few() && !self.homed.unheard() {
            for session in std::mem::take(&mut self.unended) {
                send(writing, &Frame::Ended { session }).await?;
            }
        }
        if moved && few && !self.sends_to_a_worker() {
            let aged = std::mem::take(&mut self.held_back.aged);
            self.held_back.ids.extend(aged);
        }
        self.send_held_back(moved && few, writing).await
    }

    /// Puts into `living` a stub of each session living through another
    /// link, where that link or this one is a worker's and this end's
    /// node is nobody's worker ([`stubs`]), and answers which went in. Why one is left out is said
    /// once for as long as the link stands.
    fn stubs_into(&mut self, reading: &Reading, living: &mut Living) -> HashSet<String> {
        if self.unstubbed.is_none() {
            return HashSet::new();
        }
        let told = stubs::told_of(
            reading,
            &self.other,
            self.worker,
            |machine| self.store.is_worker(machine),
            |session| self.sent.contains_key(session),
        );
        for (session, why) in told.unsaid {
            if self
                .unstubbed
                .as_mut()
                .is_some_and(|unstubbed| unstubbed.insert(session))
            {
                said!(
                    "{} isn't told of a session living elsewhere: {}",
                    self.other,
                    crate::declared::controls_escaped(&why)
                );
            }
        }
        let stubbed = told.stubs.keys().cloned().collect();
        living.extend(
            told.stubs
                .into_iter()
                .map(|(session, stub)| (session, (stub, None))),
        );
        stubbed
    }

    /// Sends, of the sessions `ended` here, each last body the pace still
    /// held back, so the far end keeps the gone record as the session
    /// last read rather than as it was last sent: to a worker, cut as
    /// far as it reads it, as [`Self::send_presence`] sends each.
    async fn send_last_held(
        &mut self,
        ended: &[String],
        interest: Option<&interest::Interest>,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        for presence in self.store.presences() {
            if presence.elsewhere.is_some()
                || !ended.contains(&presence.session)
                || !self.sent.contains_key(&presence.session)
            {
                continue;
            }
            let body = match interest {
                Some(interest) => self.cuts.of(
                    &presence.session,
                    &presence.body,
                    interest.wants(&presence.body),
                ),
                None => Arc::clone(&presence.body),
            };
            let Some(said) = self.sent.get(&presence.session) else {
                continue;
            };
            if *said.body == *body {
                continue;
            }
            let last = Frame::Presence {
                session: presence.session,
                body: unclaimed(&body),
                leases: Some(said.leases.clone()),
                held: said.held.clone(),
                started_by: said.started_by.clone(),
            };
            send(writing, &last).await?;
        }
        Ok(())
    }

    /// This machine's living sessions, as their presences say, with the id
    /// a holder here keeps each by, if one does. To an end that keeps a
    /// parked session as parked, those parked this boot count too: each
    /// is started again for what is sent to it, so its address stands on
    /// every machine, not only this one, while it waits.
    async fn living(&mut self) -> io::Result<Living> {
        Ok(self.read_living(|_| ()).await?.1)
    }

    /// This machine's living sessions, as [`Self::living`] says, with the
    /// reading they were read from, for what else is judged by it, and
    /// what `first` reads of the store before it.
    async fn read_living<T: Send + 'static>(
        &mut self,
        first: impl FnOnce(&S) -> T + Send + 'static,
    ) -> io::Result<(Arc<Reading>, Living, T)> {
        // One reading of presence, and of holds, shared by every link told
        // of the same change, read away from the node's one thread, as is
        // what `first` reads, such as the leases held, a folder of their own.
        // Read first, a lease moved between the two reads is left for the
        // next pass, its own change's, which sends it at once with a body
        // as new as it. Read after, a lease went with a body older than
        // it wherever presence was read afresh.
        let (store, holder) = (self.store.clone(), self.held.clone());
        let (reading, held, read_first) = tokio::task::spawn_blocking(move || {
            let read_first = first(&store);
            let reading = store.reading_away();
            let held = holder
                .as_deref()
                .map(|dir| held_once::held(dir, &reading))
                .unwrap_or_default();
            (reading, held, read_first)
        })
        .await
        .map_err(io::Error::other)?;
        let living = self.living_in(&reading, &held);
        Ok((reading, living, read_first))
    }

    /// Every presence held, read away from the node's one thread, which
    /// the node's loop and every link share: a reading a change has moved
    /// reads the presence folder, which waited on the disk for seconds on
    /// 29 November, and every link and the loop waited with it.
    async fn reading(&mut self) -> io::Result<Arc<Reading>> {
        let store = self.store.clone();
        tokio::task::spawn_blocking(move || store.reading_away())
            .await
            .map_err(io::Error::other)
    }

    /// This machine's living sessions as `reading` says them, as
    /// [`Self::living`] says, each with the id one of `held` keeps it by.
    fn living_in(&self, reading: &Reading, held: &[hold::Held]) -> Living {
        let boot = store::folders::boot_id();
        reading
            .presences
            .iter()
            .filter(|presence| {
                presence.elsewhere.is_none()
                    && (presence.lives
                        || woken_here(presence)
                        || (self.said.parks && parked_in(&presence.body, boot.as_deref())))
            })
            .map(|presence| {
                let id = mesh::held_by(presence, held).map(|one| one.id.clone());
                (presence.session.clone(), (Arc::clone(&presence.body), id))
            })
            .collect()
    }

    /// Says again that every session this link carried here still stands,
    /// and marks the link as standing until the other end was last heard.
    fn keep_carried(&self) -> io::Result<()> {
        for session in &self.carried {
            if let Err(error) = self.store.keep_presence(session, &self.other) {
                said!("couldn't keep {session} from {}: {error}", self.other);
            }
        }
        self.store
            .mark_linked(&self.other, self.hearing.linked_until())
    }

    /// Keeps the messages held back from the other end for the next link
    /// to it, so one whose peer comes there later is still judged again
    /// once a link stands, while the mark stays the last word heard. One
    /// held past [`HELD_FOR`] is set aside here, judged no more on this
    /// link and left out of the record at its next writing. Those let go
    /// on this link are kept with them within the week, since the far end
    /// may not hold what was sent as the link dropped, however late in its
    /// hour it went; the next link takes each off once its Have says the
    /// far end holds it. The record is written only when what is held or
    /// let go moved, each minute and as the link ends, so a node killed
    /// outright loses at most a minute's holds.
    fn keep_held_back(&mut self) {
        let held_since = now() - millis(HELD_FOR);
        let held = &mut self.held_back;
        let aged: Vec<String> = held
            .ids
            .iter()
            .filter(|id| !store::folders::sent_since(id, held_since))
            .cloned()
            .collect();
        for id in aged {
            held.ids.remove(&id);
            held.aged.insert(id);
        }
        let since = now() - millis(REACH);
        held.released
            .retain(|id| store::folders::sent_since(id, since));
        if !held.changed {
            return;
        }
        let ids: BTreeSet<String> = held.ids.iter().chain(&held.released).cloned().collect();
        match self.store.keep_held_back(&self.other, &ids, since) {
            Ok(()) => self.held_back.changed = false,
            Err(error) => said!(
                "couldn't keep what was held back from {}: {error}",
                self.other
            ),
        }
    }
}

/// What a worker's `what` is refused with where the presences held, which
/// say whose it may be, couldn't be read: dropped, never let through on
/// a reading that isn't there.
fn unread_presences(other: &str, what: &str, error: &io::Error) -> Refused {
    Refused::Dropped(format!(
        "{other} said {what}, which a worker can't while the presences held go unread: {error}"
    ))
}

/// How many looks a pass that is the `passes`th in a row to leave a
/// worker's unkept waits before the next: two, doubling each time, to
/// [`UNSETTLED_LOOKS_MOST`].
fn looks_after(passes: u32) -> u32 {
    1_u32
        .checked_shl(passes)
        .unwrap_or(u32::MAX)
        .min(UNSETTLED_LOOKS_MOST)
}

/// What a worker's presence of `session` is refused with where what
/// judges whose name it takes couldn't be read: held back, to be judged
/// again as the sessions here move.
fn unjudged(other: &str, session: &str, error: &io::Error) -> Refused {
    Refused::HeldBack(format!(
        "{other} spoke for {session}, which can't be judged while what says whose \
         name it takes goes unread: {error}"
    ))
}

/// The carries the node of `machine` told, read once from `store` to
/// judge every word, away from the node's thread, as the reading is; only
/// a worker's needs them, so none given reads none. It takes its own
/// copies rather than the link's end, which isn't shared between threads.
async fn told_carries<S: Store>(read: Option<(S, String)>) -> io::Result<Vec<Value>> {
    let Some((store, machine)) = read else {
        return Ok(Vec::new());
    };
    tokio::task::spawn_blocking(move || store.told_carries_of(&machine))
        .await
        .unwrap_or_else(|error| Err(io::Error::other(error)))
}

/// Whether `told`, the carries this machine's node told of, carried
/// `session` to `other`, or why they couldn't be read, said again for
/// each word judged by the one read.
fn carried_in(told: &io::Result<Vec<Value>>, other: &str, session: &str) -> io::Result<bool> {
    match told {
        Ok(told) => Ok(told.iter().any(|carry| {
            carry.get("session").and_then(Value::as_str) == Some(session)
                && carry.get("to").and_then(Value::as_str) == Some(other)
        })),
        Err(error) => Err(io::Error::new(error.kind(), error.to_string())),
    }
}

/// Whether `presence` stands for a session: one living, or one parked this
/// boot, here or, as its machine says, on another, or one its pi host
/// here woke ([`woken_here`]).
fn stands(presence: &store::Presence) -> bool {
    let boot = store::folders::boot_id();
    presence.lives || parked_in(&presence.body, boot.as_deref()) || woken_here(presence)
}

/// Whether `presence` is of a session a pi host here woke whose pi hasn't
/// named itself yet, as the store judges one it keeps from another
/// machine's word ([`store::folders::woken`]). Only this machine's are:
/// one mirrored from a machine out of reach doesn't live either, and would
/// otherwise be judged against this machine's boot.
fn woken_here(presence: &store::Presence) -> bool {
    presence.elsewhere.is_none()
        && store::folders::woken(
            &presence.body,
            store::folders::boot_id().as_deref(),
            store::folders::boot_began(),
        )
}

/// Whether `presence` is a stub another node told of a session as
/// living on `machine`: held under that node, as the store reads a stub
/// a machine's own word may take the place of
/// ([`store::Store::put_presence`]), and naming `machine`. A session
/// of this machine's own that says the field is no stub.
fn stub_naming(presence: &store::Presence, machine: &str) -> bool {
    presence.elsewhere.is_some()
        && presence
            .body
            .get(stubs::RELAYED_FROM)
            .and_then(Value::as_str)
            == Some(machine)
}

/// A session's presence `body` as it goes over a link: what it says of
/// itself under the link's own fields never goes, so no hearer, however
/// old, keeps it as the link's word.
fn unclaimed(body: &Value) -> Value {
    let mut body = body.clone();
    if let Some(fields) = body.as_object_mut() {
        fields.remove(mesh::HELD_AS);
        fields.remove(mesh::STARTED_BY_AS);
    }
    body
}

/// Whether a presence saying `body` was parked in this machine's `boot`,
/// for its holder to start again. A park of an earlier boot has no holder
/// left to start it; where the machine names no boot, or the presence
/// none, any park is taken as this boot's, as a carry takes it.
fn parked_in(body: &Value, boot: Option<&str>) -> bool {
    body.get("state").and_then(Value::as_str) == Some("parked")
        && match (boot, body.pointer("/owner/bootId").and_then(Value::as_str)) {
            (Some(boot), Some(began)) => boot == began,
            _ => true,
        }
}

/// Writes `frame` as a line, ending the link when the other end takes none
/// of it for [`SILENT_AFTER`]. A write that never goes through would hold
/// the link past every keep that judges silence: a cloud machine's end of
/// a link went on holding its claim on a node restarted at 18:48 on 25
/// November, so the node's new link was refused there for minutes.
/// Each line written is counted by its frame's kind, and by whose it was
/// and which quest's ([`tally`]).
async fn send(writing: &mut Counted<impl AsyncWrite + Unpin>, frame: &Frame) -> io::Result<()> {
    let mut line = serde_json::to_vec(frame).map_err(io::Error::other)?;
    line.push(b'\n');
    let written = async {
        writing.writing.write_all(&line).await?;
        writing.writing.flush().await
    };
    tokio::time::timeout(SILENT_AFTER, written)
        .await
        .unwrap_or_else(|_| {
            Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!("the other end took nothing for {SILENT_AFTER:?}"),
            ))
        })?;
    writing.count(frame, line.len());
    Ok(())
}

/// How far back a link to `machine` reaches for messages, in milliseconds
/// since the epoch: to when this end last heard `machine` over a link
/// ([`Hearing::linked_until`]), a minute early for what was in flight when
/// it was last heard, and never past the mesh's week.
/// Messages from before two machines were ever linked never cross, since
/// every session hearing them on the other machine would take a week of
/// talk it was never part of as new.
fn reach_start(store: &impl Store, machine: &str) -> i64 {
    let now = now();
    let week = now.saturating_sub(millis(REACH));
    store
        .linked_until(machine)
        .map_or(now, |until| until.saturating_sub(millis(KEEP_EVERY)))
        .max(week)
}

fn now() -> i64 {
    jiff::Timestamp::now().as_millisecond()
}

/// When this end last heard the other end, and whether the other says
/// its machine each minute, so that hearing nothing for longer means it
/// is gone.
struct Hearing {
    /// Whether the other end says its machine each minute.
    watched: bool,
    /// When this end last heard the other say anything, in milliseconds
    /// of the wall clock.
    heard: i64,
    /// The mark the link began from, which its reach was read from, if
    /// the machines were linked before.
    began: Option<i64>,
    /// When this end first sent the other what it lacked of its reach.
    caught_up: Option<i64>,
}

impl Hearing {
    /// Hearing from now, `watched` or not, for a link begun from the mark
    /// `began`.
    fn from_now(watched: bool, began: Option<i64>) -> Self {
        Self {
            watched,
            heard: now(),
            began,
            caught_up: None,
        }
    }

    /// Takes the other end as heard at `at`, when one of its frames
    /// arrived, if that is later than this end last took one.
    fn arrived(&mut self, at: i64) {
        self.heard = self.heard.max(at);
    }

    /// Whether the other end is gone by `now`.
    fn gone(&self, now: i64) -> bool {
        self.watched && silent(self.heard, now)
    }

    /// Until when the link is known to have stood, to mark as the next
    /// link's reach for messages: when the other end was last heard, not
    /// now. A link whose other end went silent stands for minutes before
    /// it is judged gone, and what this end sent in them was written into
    /// a connection that carried nothing. Marked now, the next link would
    /// reach back only to a minute before the end. On 22 November,
    /// messages sent a minute before a Mac left the network didn't cross
    /// once it came back, which, read from the source, this explains.
    /// Marked at the last word heard, they are offered again; what the
    /// other end already holds it mostly names in its Have, and a message
    /// that comes twice is kept once.
    ///
    /// The mark moves past the one the link began from only once the
    /// other end has been heard a keep after this end caught it up, so a
    /// link that drops again before its catch-up could cross leaves the
    /// next one reaching as far back as it did. Hearing the other end is
    /// no proof that what this end wrote arrived, only that the link stood
    /// a minute past it, which the minute's slack in the reach covers.
    fn linked_until(&self) -> i64 {
        let stood = self
            .caught_up
            .is_some_and(|at| self.heard >= at.saturating_add(millis(KEEP_EVERY)));
        match self.began {
            Some(began) if !stood => began.min(self.heard),
            _ => self.heard,
        }
    }
}

/// Whether an end last heard at `heard` has said nothing too long by
/// `now`, both in milliseconds of the wall clock. The wall clock, since it
/// runs on while a machine sleeps: a link thawed after its machine slept
/// learns at its first keep that the other end is long gone, and ends, so
/// the machine takes the new link its dialler has been trying.
fn silent(heard: i64, now: i64) -> bool {
    now.saturating_sub(heard) >= millis(SILENT_AFTER)
}

fn millis(duration: Duration) -> i64 {
    i64::try_from(duration.as_millis()).unwrap_or(i64::MAX)
}

/// What a session `session`, whose presence says `body`, answers to: the
/// addresses its presence lists and its own id.
fn names(session: &str, body: &Value) -> Vec<String> {
    let mut names = forage::addresses(body.get("addresses").unwrap_or(&Value::Null));
    names.push(session.to_owned());
    names
}

/// What becomes of a worker's presence `frame` once `taken`, the names
/// of its that a session living elsewhere answers to, are judged: taken
/// as it is where it lists only addresses judged and none taken, dropped
/// where its own id is taken, and otherwise taken by its id with only
/// the addresses judged and not taken ([`without_names`]).
/// A quest's code is the address of every session started on it, so two
/// lanes of one quest on two rooms each say it: the later is still kept
/// and reached by its id, and speaks as no name another holds.
fn kept_named(other: &str, frame: &Frame, taken: &[String]) -> Option<Refused> {
    let Frame::Presence { session, body, .. } = frame else {
        return None;
    };
    let why = if taken.is_empty() {
        format!("{other} spoke for {session} with addresses no session is judged by")
    } else {
        format!(
            "{other} spoke for {session} as {}, which a session living elsewhere answers to",
            taken.join(", ")
        )
    };
    let Some(kept) = without_names(session, body, taken) else {
        return Some(Refused::Dropped(format!("{why}, so a worker can't")));
    };
    if kept == *body {
        return None;
    }
    let mut frame = frame.clone();
    if let Frame::Presence { body, .. } = &mut frame {
        *body = kept;
    }
    Some(Refused::Renamed(Box::new(frame), why))
}

/// The most tellings by a word's id one link writes a minute
/// ([`End::tell_refused`]): as many as words may wait on a link at
/// once. A lane told at its own address signs with the name no more, so
/// only one that doesn't yield, or a worker saying what it likes,
/// reaches it, and what it signs so past it is told once for the name.
const TOLD_A_MINUTE: usize = waiting::MOST;

/// The address of each session living through the worker `other` that
/// was kept without `from` ([`End::stripped`]): its session's own where
/// it still lists it, else the first it still lists, or its id.
fn refused_to(
    stripped: &BTreeMap<String, Vec<String>>,
    presences: &[store::Presence],
    other: &str,
    from: &str,
) -> Vec<String> {
    presences
        .iter()
        .filter(|presence| presence.elsewhere.as_deref() == Some(other))
        .filter(|presence| {
            stripped
                .get(&presence.session)
                .is_some_and(|taken| taken.iter().any(|name| name.eq_ignore_ascii_case(from)))
        })
        .filter_map(|presence| {
            let names = names(&presence.session, &presence.body);
            let (id, listed) = names.split_last()?;
            let own = sessions_own(id);
            (listed.iter().find(|name| name.eq_ignore_ascii_case(&own)))
                .or_else(|| listed.first())
                .or(Some(id))
                .cloned()
        })
        .collect()
}

/// The address a session `session` always has, as its harness mints it:
/// the last eight characters of its id, dashes aside, since an id begins
/// with its start time. A lane gives up a name another session holds only on
/// a word sent to this address alone, and its presence lists it last,
/// after each quest it was on before.
fn sessions_own(session: &str) -> String {
    let plain: Vec<char> = session.chars().filter(|one| *one != '-').collect();
    plain[plain.len().saturating_sub(8)..].iter().collect()
}

/// The finding `here`'s node tells `to`, a session living on the worker
/// `other` and kept without `from`, that words `id` from there signed
/// `from` were refused, since a session elsewhere answers to `from`; none
/// where `to` names no peer. It names none of them as the sender, since
/// a message names no session. The id is the worker's own word, so it is
/// quoted only where it is shaped as the mesh writes ids.
fn refusal_told(here: &str, other: &str, id: &str, from: &str, to: &str) -> Option<Draft> {
    let group = Group::new(format!("peer.{}", to.to_ascii_lowercase())).ok()?;
    let id = if quoted(id) {
        id
    } else {
        "with an id the mesh doesn't write"
    };
    Some(Draft {
        from: format!("mycelium@{}", here.replace('-', "_")),
        groups: vec![group],
        intent: Some(Intent::Finding),
        text: format!(
            "Words {id} from {other} were signed as {from}, which a session on another \
             machine answers to, so {here} took them no further. If they were yours, you \
             are still heard as {to}, but nothing you sign {from} reaches anyone until you \
             sign as {to}: say what you meant again that way, or tell whoever waits on you \
             that you can't answer."
        ),
        // Not as an answer: the words refused may ask something, which
        // stays unanswered.
        re: None,
        realm: None,
        proposes: false,
    })
}

/// The longest message id a refusal quotes: the mesh's own, its time,
/// sender, process and tail, is under 64.
const ID_MOST: usize = 96;

/// Whether a refusal quotes the message id `id`, a worker's own word:
/// only one shaped as the mesh writes ids, which alone is told by its
/// id and kept as told.
fn quoted(id: &str) -> bool {
    id.len() <= ID_MOST && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// What an unkept presence of `session`, saying `body`, is put again as:
/// a worker's, judged with `taken` the names of its another session
/// holds, is kept as [`without_names`] keeps it, and any other end's as
/// it said it, since only a worker's addresses are judged and a realm
/// machine's are routed by as it lists them.
fn kept_again(session: &str, body: &Value, taken: Option<&[String]>) -> Option<Value> {
    match taken {
        Some(taken) => without_names(session, body, taken),
        None => Some(body.clone()),
    }
}

/// `body`, a presence of `session`, listing only the addresses [`names`]
/// judged, less each `taken` names, or none where `session`'s own id is
/// taken, since a worker holding a living session's id would be heard as
/// that session. What is kept lists exactly what was judged, so routing,
/// speaking and listing read one list: an entry past those judged, or one
/// no address is spelled as, is never heard as another session's.
fn without_names(session: &str, body: &Value, taken: &[String]) -> Option<Value> {
    let is_taken = |name: &str| taken.iter().any(|taken| taken.eq_ignore_ascii_case(name));
    if is_taken(session) {
        return None;
    }
    let mut body = body.clone();
    if let Some(addresses) = body.get_mut("addresses") {
        *addresses = forage::addresses(addresses)
            .into_iter()
            .filter(|address| !is_taken(address.as_str()))
            .map(Value::String)
            .collect();
    }
    Some(body)
}

/// Whether `presence`'s session answers to `name`, as [`names`] says.
fn answers_to(presence: &store::Presence, name: &str) -> bool {
    names(&presence.session, &presence.body)
        .iter()
        .any(|its| its.eq_ignore_ascii_case(name))
}

/// Whether a presence a worker said speaks only for a session of its own
/// machine, `worker`: one that names no machine, or names that one.
fn speaks_for(body: &Value, worker: &str) -> bool {
    body.get(store::folders::MACHINE)
        .is_none_or(|machine| machine.as_str() == Some(worker))
}

/// A worker's message `body` as this machine keeps it: labelled by the
/// link's own name for the worker, `worker`, never by anything the
/// worker says, so every session reading it reads it as a worker's word.
/// Its text opens with where it was said, and `worker` names the machine.
fn said_on_worker(mut body: Value, worker: &str) -> Value {
    if let Some(said) = body.as_object_mut() {
        if let Some(Value::String(text)) = said.get_mut("text") {
            *text = format!("[said on {worker}, a worker machine] {text}");
        }
        said.insert("worker".to_owned(), Value::String(worker.to_owned()));
    }
    body
}

/// The line saying a worker's frame was refused for `why`, then `then`,
/// with each control and format character in it escaped, as
/// [`crate::declared::controls_escaped`] does, since `why` holds what the
/// worker said: its words can't start a line of their own or turn the rest.
fn refusal_said(why: &str, then: &str) -> String {
    format!("{}, {then}", crate::declared::controls_escaped(why))
}

/// The line saying `other` asked `here` to do what `asked` says, and what
/// came of it, in `outcome`: a carry's quest and machine, a held session's
/// id and who asked, and the refusal quoting them are all the other end's
/// words, so the line is said escaped as in [`refusal_said`].
fn asked_said(other: &str, here: &str, asked: &str, outcome: &str) -> String {
    crate::declared::controls_escaped(&format!("{other} asked {here} to {asked}{outcome}"))
}

/// The line saying the store refused `record` from `other` with `error`,
/// the record's name and the error escaped as in [`refusal_said`].
fn kept_refused(record: &str, other: &str, error: &io::Error) -> String {
    format!(
        "refused {} from {other}: {}",
        crate::declared::controls_escaped(record),
        crate::declared::controls_escaped(&error.to_string())
    )
}

/// Settles what the links with `machine`, a worker, left as they
/// ended, one watch for them all ([`End::watch_left`]): the ends they
/// held ([`End::leave_held`]), each carried out as its time comes,
/// so an end outlives the link that held it, and the messages they
/// kept for the next link ([`End::leave_waiting`]), each let go as
/// its own time comes where no link took it up. What a link leaves
/// while this runs is handed to it, taken up within a look, and it
/// is over once it holds nothing and nothing was handed; so a machine
/// has one of these however many of its links ended, where one a
/// link each read the same store at every look.
///
/// An end whose session has said its presence again by its time, or
/// that a link carried out, is settled already: the store keeps it
/// without the mark it read as its link ended, or not at all. One
/// handed again for a session held already is taken up as that end
/// or in its place ([`Left::take_up`]). A link's
/// claim on the machine is taken for the moment each is let go, which
/// a link opening then waits out. While a link with the machine
/// stands, the rest are left to it, since its Have holds again each
/// session it doesn't name, and are looked at again each
/// [`LOOK_EVERY`], reading nothing; so an end is carried out at the
/// first moment past its time that no link with its machine stands,
/// where no link held it its whole time. Those let go are said in
/// one line as they go, since no link stands to remember them for
/// their return ([`End::returned`]). One the store can't let go is
/// tried again ever less often, as a link tries its own
/// ([`End::end_one`]), and named the first time it is refused.
/// Where the store refuses the machine's claim none is tried, the
/// claim is asked for again a look on, and that is said at the
/// first of a run of refusals.
/// It runs with the node: one that stops leaves these as any session
/// of a machine out of reach, for the worker's next Have.
/// [`RETURN_WATCHED`] after its link ended it gives up on each end
/// that still stands as that link left it, saying which: a link
/// stood at each look since, or the store let none go.
async fn settle_left<S: Store>(store: S, machine: String) {
    let mut held: Vec<Left> = Vec::new();
    // When each message that waited is let go, each time once.
    let mut lapses: BTreeSet<tokio::time::Instant> = BTreeSet::new();
    // No look at the ends before this, a look on from the last.
    let mut looks_from = tokio::time::Instant::now();
    let mut claim_refused = false;
    loop {
        let holds = !(held.is_empty() && lapses.is_empty());
        let Some(handed) = store.left_to_watch(&machine, holds) else {
            return;
        };
        for ended in handed.ended {
            Left::take_up(&mut held, ended);
        }
        lapses.extend((handed.waited.into_iter()).map(|came| came + waiting::WAITS_FOR));
        let now = tokio::time::Instant::now();
        if lapses.first().is_some_and(|lapse| *lapse <= now) {
            lapses.retain(|lapse| *lapse > now);
            waiting::let_go_lapsed(&store, &machine);
        }
        // Every end whose time has come is looked at in the one look,
        // and no look begins within a look of the last one's end, so
        // the machine's claim is asked for once a look however far
        // apart the ends fell due, and a store slower than a look is
        // never asked back to back. An end is carried out within a
        // look of its time, or of when its link handed it where that
        // came later: nothing wakes this as a link hands it more.
        if now >= looks_from && held.iter().any(|left| left.next() <= now) {
            let (due, later): (Vec<_>, Vec<_>) =
                (held.into_iter()).partition(|left| left.next() <= now);
            let settled = look_at_left(&store, &machine, due, now).await;
            claim_refused = settled.said(&machine, claim_refused);
            held = later;
            held.extend(settled.left);
            looks_from = tokio::time::Instant::now() + LOOK_EVERY;
        }
        let now = tokio::time::Instant::now();
        let next = (held.iter().map(|left| left.next().max(looks_from)))
            .chain(lapses.first().copied())
            .min();
        // No later than a look on, so what a link hands meanwhile is
        // taken up then; with nothing held, at once, to end or go on.
        if let Some(next) = next {
            tokio::time::sleep_until(next.min(now + LOOK_EVERY)).await;
        }
    }
}

/// Looks at `due`, the ends links with `machine` left whose time has
/// come as of `now`, off the thread the links share
/// ([`let_go_left`]).
async fn look_at_left<S: Store>(
    store: &S,
    machine: &str,
    due: Vec<Left>,
    now: tokio::time::Instant,
) -> Settled {
    let tried = sessions_said(&due);
    let (reading, of) = (store.clone(), machine.to_owned());
    let settled = tokio::task::spawn_blocking(move || let_go_left(&reading, &of, due, now));
    settled.await.unwrap_or_else(|error| {
        said!(
            "lost track of the sessions {machine} said ended before its link did, \
             which its next link's Have settles: {error}: {tried}"
        );
        Settled::default()
    })
}

/// The sessions of `left`, as a line names them.
fn sessions_said(left: &[Left]) -> String {
    let sessions: Vec<&str> = left.iter().map(|left| left.session.as_str()).collect();
    crate::declared::controls_escaped(&sessions.join(", "))
}

/// An end a link held as it ended ([`End::watch_left`]).
struct Left {
    /// The session it is of.
    session: String,
    /// When it is carried out, or next tried.
    due: tokio::time::Instant,
    /// When its session went out of reach as the link ended, as the
    /// store marks it until its presence is kept again.
    mark: i64,
    /// How many times the store has refused to let it go.
    tries: u32,
    /// When it is given up, [`RETURN_WATCHED`] after its link ended.
    gives_up: tokio::time::Instant,
}

impl Left {
    /// The end `ended`, as its link handed it, not yet tried.
    fn of(ended: store::Ended) -> Self {
        Self {
            session: ended.session,
            due: ended.due,
            mark: ended.mark,
            tries: 0,
            gives_up: ended.link_ended + RETURN_WATCHED,
        }
    }

    /// Takes up `ended` among `held`. One held already for its
    /// session, with the mark it reads, is the same end, which a
    /// later link held again from its Have: it stays due as it first
    /// was, since an end is counted from the worker's word whatever
    /// links come, and is given up by the later link's time. One
    /// held with another mark is an end the session has returned
    /// from since, so the newer takes its place.
    fn take_up(held: &mut Vec<Self>, ended: store::Ended) {
        let new = Self::of(ended);
        match held.iter_mut().find(|left| left.session == new.session) {
            Some(same) if same.mark == new.mark => {
                same.due = same.due.min(new.due);
                same.gives_up = same.gives_up.max(new.gives_up);
            }
            Some(older) => *older = new,
            None => held.push(new),
        }
    }

    /// When it is next looked at: as it is due, or as it is given up.
    fn next(&self) -> tokio::time::Instant {
        self.due.min(self.gives_up)
    }
}

/// What a look at the ends links left came to ([`let_go_left`]).
#[derive(Default)]
struct Settled {
    /// Those still to settle, each with when it is next looked at.
    left: Vec<Left>,
    /// The sessions let go.
    gone: Vec<String>,
    /// The sessions given up, which still stand as their link left
    /// them.
    given_up: Vec<String>,
    /// The sessions the store refused to let go at this look that
    /// it hadn't refused before.
    refused: Vec<String>,
    /// Why it refused the first of those.
    why: String,
    /// Why the store refused the machine's claim, where it did, so
    /// none was tried.
    claim_refused: Option<String>,
}

impl Settled {
    /// Says what the look came to for `machine`'s sessions, and
    /// whether the store refused the machine's claim, having
    /// `refused` it at the look before. A refusal to let an end go is
    /// said the first time that end meets one, since one watch holds
    /// the ends of many links and one end's trouble is not
    /// another's: those first refused at one look are named in one
    /// line, with why the first was. A refusal of the claim is said
    /// in its own words, at the first of a run of them, since the
    /// claim is asked for again at each look and no end is tried.
    fn said(&self, machine: &str, refused: bool) -> bool {
        if !self.gone.is_empty() {
            said!(
                "let go of {} sessions {machine} said ended before its link did, as their \
                 time came with no link with it standing: {}",
                self.gone.len(),
                crate::declared::controls_escaped(&self.gone.join(", "))
            );
        }
        if !self.refused.is_empty() {
            said!(
                "couldn't let go of {}, which {machine} said ended before its link did, so \
                 each is tried again, ever less often: {}",
                crate::declared::controls_escaped(&self.refused.join(", ")),
                self.why
            );
        }
        if let Some(error) = self.claim_refused.as_ref().filter(|_| !refused) {
            said!(
                "couldn't take {machine}'s claim to let go of the sessions it said ended \
                 before its link did, so none is tried and it is asked for again at each \
                 look: {error}"
            );
        }
        if !self.given_up.is_empty() {
            said!(
                "gave up letting go of {} sessions {machine} said ended before its \
                 link did, with a link standing or the store refusing at each look \
                 since, which its next link's Have settles: {}",
                self.given_up.len(),
                crate::declared::controls_escaped(&self.given_up.join(", "))
            );
        }
        self.claim_refused.is_some()
    }
}

/// When a link leaves, as [`now`] but never the same millisecond
/// twice in one node, so the mark a session out of reach reads tells
/// one link's leaving from the next ([`End::watch_left`]).
fn left_now() -> i64 {
    static LAST: std::sync::Mutex<i64> = std::sync::Mutex::new(i64::MIN);
    let mut last = LAST
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    *last = now().max(last.saturating_add(1));
    *last
}

/// Lets go of each of `sessions` that still stands out of reach
/// through `machine` as its link left it, where no link with it
/// stands ([`settle_left`]), as of `now`. While one stands, or the
/// store refuses the machine's claim, none is tried: nothing is
/// read and each is looked at again a look on, unless one of them is
/// given up at this look: which still stand so is then read, to say
/// those given up and no other.
fn let_go_left<S: Store>(
    store: &S,
    machine: &str,
    sessions: Vec<Left>,
    now: tokio::time::Instant,
) -> Settled {
    let again = |left: Left, looks: u32| Left {
        due: now + LOOK_EVERY * looks,
        ..left
    };
    let over = |left: &Left| left.gives_up <= now;
    let mut settled = Settled::default();
    // A link holds its machine's claim for as long as it runs.
    let claim = store.claim(machine).unwrap_or_else(|error| {
        settled.claim_refused = Some(error.to_string());
        None
    });
    if claim.is_none() && !sessions.iter().any(over) {
        settled.left = (sessions.into_iter()).map(|left| again(left, 1)).collect();
        return settled;
    }
    let marks: HashMap<String, i64> = (store.presences().into_iter())
        .filter(|presence| presence.elsewhere.as_deref() == Some(machine))
        .filter_map(|presence| Some((presence.session, presence.unreachable_since?)))
        .collect();
    for left in sessions {
        if marks.get(&left.session) != Some(&left.mark) {
            continue;
        }
        let last = over(&left);
        if claim.is_none() {
            // A link stands, which holds it again from its Have, or
            // the claim was refused.
            if last {
                settled.given_up.push(left.session);
            } else {
                settled.left.push(again(left, 1));
            }
            continue;
        }
        match store.remove_presence(&left.session, machine) {
            Ok(()) => settled.gone.push(left.session),
            Err(error) => {
                if left.tries == 0 {
                    if settled.refused.is_empty() {
                        settled.why = error.to_string();
                    }
                    settled.refused.push(left.session.clone());
                }
                if last {
                    settled.given_up.push(left.session);
                } else {
                    let tries = left.tries.saturating_add(1);
                    (settled.left).push(again(Left { tries, ..left }, looks_after(tries)));
                }
            }
        }
    }
    settled
}

/// An end a home node holds for a worker's session ([`End::ending`]).
#[derive(Clone, Copy)]
struct HeldEnd {
    /// When it first came, which its hold is counted from.
    came: tokio::time::Instant,
    /// How many times carrying it out has failed.
    tries: u32,
    /// When it is next tried, once its hold is over.
    next: tokio::time::Instant,
    /// Whether the worker said no end of it: its Have left it unnamed.
    unnamed: bool,
}

impl HeldEnd {
    /// One that came now, the worker's own word, or its Have leaving
    /// the session `unnamed`.
    fn now(unnamed: bool) -> Self {
        let came = tokio::time::Instant::now();
        Self {
            came,
            tries: 0,
            next: came,
            unnamed,
        }
    }
}

/// How the sessions a worker's Have left unnamed fared ([`End::unnamed`]).
#[derive(Default)]
struct Unnamed {
    /// How many said their presence again inside the hold.
    back: usize,
    /// The longest one of those took.
    longest: Duration,
    /// How many had their end carried out.
    went: usize,
}

/// A worker's word of a session that stands through another worker
/// ([`End::moving`]).
struct Moving {
    /// When the worker first spoke for it so.
    came: tokio::time::Instant,
    /// The worker it stood through then.
    machine: String,
    /// Whether it waited its time out and was let go.
    spent: bool,
}

/// Whether a worker's word of a session that stands through another
/// worker still waits for that one's end ([`End::moves_still`]).
enum Moves {
    /// It waits on.
    Waits,
    /// Its time is up as of now.
    Over,
    /// Its time was up before, and said then.
    Spent,
    /// As many wait as a link remembers, so it never waited.
    Full,
}

impl Moves {
    /// Why the word isn't taken, to say, where it is to be said.
    fn why_not(&self) -> Option<String> {
        match self {
            Self::Waits | Self::Spent => None,
            Self::Over => Some(format!(
                "still, {} s after it first did",
                MOVES_WITHIN.as_secs()
            )),
            Self::Full => Some(format!(
                "while {MOST_MOVING} more of its words wait on sessions that do"
            )),
        }
    }
}

/// Why a worker's frame isn't taken.
enum Refused {
    /// An ask, answered with why.
    Answered(Box<Frame>),
    /// Anything else, let go and said here.
    Dropped(String),
    /// A presence let go that was said to be as it first was, or a
    /// message this machine holds already in the words said, so saying
    /// it again fills no log.
    Unsaid,
    /// A presence that can't be judged yet, kept among the unkept to be
    /// judged again, and said here.
    HeldBack(String),
    /// A presence of a session that stands through another machine's
    /// link, as one carried between machines does until its end where
    /// it was is carried out: kept among the unkept to be judged again,
    /// and said here.
    Moving(String),
    /// A message whose sender holds no presence through the worker now,
    /// kept to be judged again as one comes ([`waiting`]), and said here.
    Waits,
    /// A presence taken as this one, without the names it shares with a
    /// session living elsewhere, and said here.
    Renamed(Box<Frame>, String),
}

/// Why a worker's message isn't taken as it is judged: the three ways
/// one is refused, so what judges one again answers each and can meet
/// no other.
enum Untaken {
    /// Let go, and said.
    Dropped(String),
    /// Let go: this machine holds it already, in these words as the
    /// worker's. Unsaid as it comes, and said of one that waited and
    /// is judged again with its sender's presence standing.
    Held,
    /// Its sender holds no presence through the worker now, so it waits
    /// for one ([`waiting`]).
    Waits,
}

impl From<Untaken> for Refused {
    fn from(untaken: Untaken) -> Self {
        match untaken {
            Untaken::Dropped(why) => Self::Dropped(why),
            Untaken::Held => Self::Unsaid,
            Untaken::Waits => Self::Waits,
        }
    }
}

fn refusal(reason: String) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, reason)
}

/// A piece of what a run or a lend asked of the other machine says, as
/// the link hands it on.
trait Piece: Send + 'static {
    /// Whether nothing follows it.
    fn last(&self) -> bool;
    /// What its asker hears where the link to `other` drops first, or
    /// none where its asker is better left to see what it was handed end
    /// and judge for itself what that means.
    fn dropped(other: &str) -> Option<Self>
    where
        Self: Sized;
}

impl Piece for Ran {
    fn last(&self) -> bool {
        self.ends()
    }

    fn dropped(other: &str) -> Option<Self> {
        Some(Self::Failed(format!(
            "the link to {other} dropped before the run ended"
        )))
    }
}

impl Piece for Lent {
    fn last(&self) -> bool {
        self.ends()
    }

    /// None, so the node asking sees the lend end with nothing said and
    /// may ask it again, where the lender lets it go with its link, once
    /// nothing of it has reached pi.
    fn dropped(_: &str) -> Option<Self> {
        None
    }
}

/// Sends the other end each piece this machine's lender `answers` for its
/// lend `ask`, through the link's loop at `saying`, one more each time the
/// other end takes one, as its `window` allows. The other end letting go,
/// which drops `stopped`'s sender, lets the lender's answer go. The
/// answer is held until the loop has written its last piece, not only
/// queued it, since the lender counts the lend in flight until it is let
/// go, and a node's stop, which ends the loop with what is queued, waits
/// on that count.
async fn hand_lent(
    ask: u64,
    mut answers: mpsc::Receiver<Lent>,
    saying: mpsc::UnboundedSender<RunSaid>,
    (window, mut stopped): (Arc<tokio::sync::Semaphore>, oneshot::Receiver<()>),
) {
    loop {
        let permit = tokio::select! {
            permit = window.acquire() => permit,
            _ = &mut stopped => return,
        };
        // The window is never closed, so this only guards.
        let Ok(permit) = permit else { return };
        let lent = tokio::select! {
            lent = answers.recv() => lent,
            _ = &mut stopped => return,
        };
        // The lender always ends with its last piece, so one gone sooner
        // failed, and its asker is told so rather than left waiting.
        let lent = lent.unwrap_or_else(|| Lent::Refused {
            status: 502,
            why: "the lender ended before its answer did".to_owned(),
        });
        permit.forget();
        if !lent.ends() {
            if saying.send(RunSaid::Lent(ask, lent, None)).is_err() {
                return;
            }
            continue;
        }
        let (written, wrote) = oneshot::channel();
        if saying.send(RunSaid::Lent(ask, lent, Some(written))).is_ok() {
            tokio::select! {
                _ = wrote => {}
                _ = &mut stopped => {}
            }
        }
        return;
    }
}

/// `run`, asked over the link from `from`, as this end hands it to its
/// node: one that doesn't say who asks is taken as a strictly fenced
/// agent's, and the machine it came from is the one at the other end,
/// whatever it says.
fn arrived(mut run: Run, from: &str) -> Run {
    run.by
        .get_or_insert(crate::wire::By::Agent(crate::declared::Kind::Strict));
    run.from = Some(from.to_owned());
    run
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use tokio::io::{DuplexStream, ReadHalf, WriteHalf};

    use super::*;
    use crate::declared::Kind;
    use crate::link::membership::{Proven, Realm, VERSION};
    use crate::steer;
    use crate::store::memory::Memory;
    use crate::wire::By;

    #[test]
    fn a_runs_quest_crosses_the_link_as_its_node_said_it() {
        let mut said: Run = serde_json::from_value(json!({
            "work": {"needs": [], "prefers": [], "tolerates": [], "may_wait": false},
            "command": ["true"]
        }))
        .expect("a run as its node says it");
        said.by = Some(By::Agent(Kind::Strict));
        said.quest = Some("QEST-20261201-HARBOR".to_owned());
        let line =
            serde_json::to_string(&Frame::Run { ask: 1, run: said }).expect("a frame writes");
        let Frame::Run { run, .. } = serde_json::from_str::<Frame>(&line).expect("a frame reads")
        else {
            panic!("a run: {line}");
        };
        assert_eq!(
            arrived(run, "tern").quest.as_deref(),
            Some("QEST-20261201-HARBOR"),
            "the other end hands its node the quest the asking node proved: {line}"
        );
    }

    #[test]
    fn a_run_from_another_machine_that_doesnt_say_who_asks_runs_strictly_fenced() {
        let said: Run = serde_json::from_value(json!({
            "work": {"needs": [], "prefers": [], "tolerates": [], "may_wait": false},
            "command": ["true"],
            "from": "tern"
        }))
        .expect("a run as an older node says it");
        let run = arrived(said.clone(), "skiff");
        assert_eq!(run.by, Some(By::Agent(Kind::Strict)));
        assert_eq!(
            run.from.as_deref(),
            Some("skiff"),
            "it came from the machine at the other end"
        );
        let person = arrived(
            Run {
                by: Some(By::Person),
                ..said.clone()
            },
            "skiff",
        );
        assert_eq!(
            person.by,
            Some(By::Person),
            "as the asking machine judged it"
        );
        let recast = arrived(
            Run {
                by: Some(By::Agent(Kind::Fence)),
                asked_by: Some(By::Person),
                ..said
            },
            "skiff",
        );
        assert_eq!(
            recast.asked_by,
            Some(By::Person),
            "the person's run its node sent as an agent's still says who asked"
        );
    }

    // Followup 507(b): a recast run's asker crosses the link as its node
    // said it, so the room runs it reading no profile.
    #[test]
    fn a_recast_runs_asker_crosses_a_link_as_said() {
        let said: Run = serde_json::from_value(json!({
            "work": {"needs": [], "prefers": [], "tolerates": [], "may_wait": false},
            "command": ["true"],
            "by": {"Agent": "fence"},
            "asked_by": "Person"
        }))
        .expect("a recast run as a node says it");
        assert_eq!(
            (said.by, said.asked_by),
            (Some(By::Agent(Kind::Fence)), Some(By::Person)),
            "both read as PROTOCOL.md writes them"
        );
        let frame = Frame::Run { ask: 7, run: said };
        let written = serde_json::to_string(&frame).expect("a frame writes");
        assert!(written.contains(r#""asked_by":"Person""#), "{written}");
        assert_eq!(
            serde_json::from_str::<Frame>(&written).expect("a frame reads"),
            frame,
            "and the far end reads it back whole"
        );
    }

    /// How long a test waits for a link to carry something before failing.
    /// Each waits on what it waits for, so this only bounds how long a
    /// failure takes to say so; a narrow pipe's backlog, carried a few
    /// bytes a write in a debug build, took past 5 s on a loaded machine.
    const PATIENCE: Duration = Duration::from_secs(30);

    /// A machine of the work realm, as [`Realm`] but taking no patches, so
    /// a test reading a link's own lines reads each presence whole; a test
    /// of patches says it takes them ([`patching`]), and two ends a test
    /// runs take them as nodes do ([`sharing_end`]).
    #[derive(Debug, Clone)]
    struct Whole(Realm);

    impl Membership for Whole {
        fn hello(&self) -> Hello {
            Hello {
                patches: false,
                ..self.0.hello()
            }
        }

        fn admit(&self, other: &Hello) -> Result<(), String> {
            self.0.admit(other)
        }
    }

    fn realm(machine: &str) -> Whole {
        Whole(Realm {
            name: "work".to_owned(),
            machine: machine.to_owned(),
        })
    }

    /// `machine` of the work realm as a node runs it, taking patches.
    fn member(machine: &str) -> Realm {
        Realm {
            name: "work".to_owned(),
            machine: machine.to_owned(),
        }
    }

    /// What `machine` of the work realm says, taking patches.
    fn patching(machine: &str) -> Hello {
        member(machine).hello()
    }

    /// Skiff's end of a link run over a pipe, on `store`, its connection
    /// as `shaped` makes it, sharing `shares`, and the far end's halves of
    /// the pipe.
    fn skiff_over(
        store: Memory,
        shaped: impl FnOnce(Connection) -> Connection + Send + 'static,
        shares: Option<Places>,
    ) -> (
        tokio::task::JoinHandle<io::Result<Ending>>,
        ReadHalf<DuplexStream>,
        WriteHalf<DuplexStream>,
    ) {
        let (near, far) = tokio::io::duplex(1 << 16);
        let (reading, writing) = tokio::io::split(near);
        let skiff_end = tokio::spawn(async move {
            run(
                store,
                &realm("skiff"),
                shaped(connection(reading, writing)),
                shares,
                None,
            )
            .await
        });
        let (far_reading, far_writing) = tokio::io::split(far);
        (skiff_end, far_reading, far_writing)
    }

    fn connection(reading: ReadHalf<DuplexStream>, writing: WriteHalf<DuplexStream>) -> Connection {
        Connection {
            reading: Box::new(reading),
            writing: Box::new(writing),
            keep: Box::new(()),
            said: None,
            releases: false,
            worker: false,
            hello_within: Some(dial::HELLO_WITHIN),
            named: None,
            way: None,
        }
    }

    /// The other end's hello, said `after` this long, as a provider's
    /// program says it once it has made the machine; the end's sender is
    /// kept until then, so the wait is never ended by its closing.
    fn said_after(after: Duration) -> mpsc::UnboundedReceiver<io::Result<Frame>> {
        let (sender, frames) = mpsc::unbounded_channel();
        tokio::spawn(async move {
            tokio::time::sleep(after).await;
            let _ = sender.send(Ok(Frame::Hello(realm("kestrel").hello())));
            // Held, so the hello is read before the end seems to close.
            tokio::time::sleep(after).await;
        });
        frames
    }

    // KP0L6A (2026-11-21): a node fell 49 minutes behind the facts a
    // Mac sent it, so a link takes only the newest of those waiting.
    // Our council on #482: what is said of sessions needs no facts, so
    // it goes ahead of them.
    #[tokio::test]
    async fn a_link_behind_takes_only_the_newest_facts() {
        let (sender, mut frames) = mpsc::unbounded_channel();
        // Measured once, since each measuring reads the clock and the disk.
        let tern = facts::measure("tern", &facts::Sources::nowhere());
        let facts = |cores: u32| {
            let mut machine = tern.clone();
            machine.cpu.cores = Some(cores);
            Ok(Frame::Machine(Box::new(machine)))
        };
        let ended = |session: &str| {
            Ok(Frame::Ended {
                session: session.to_owned(),
            })
        };
        for frame in [facts(1), ended("a"), facts(2), facts(3), ended("b")] {
            sender.send(frame).expect("sent");
        }
        let mut queued = VecDeque::new();
        let mut heard = Vec::new();
        for _ in 0..3 {
            heard.push(
                pull(&mut queued, &mut frames, false)
                    .await
                    .expect("a frame")
                    .expect("read"),
            );
        }
        assert_eq!(
            heard,
            [ended("a"), ended("b"), facts(3)]
                .map(|frame: io::Result<Frame>| frame.expect("a frame")),
            "what is said of sessions goes ahead of facts, in its order; of the facts, only \
             the newest are taken"
        );
        sender.send(facts(4)).expect("sent");
        assert_eq!(
            pull(&mut queued, &mut frames, false)
                .await
                .expect("a frame")
                .expect("read"),
            facts(4).expect("a frame"),
            "facts nothing newer waits behind are taken as they come"
        );
    }

    // On 2026-11-26 starts asked of a cloud machine ran there, but their
    // answers waited behind hundreds of shares, each an act on a loaded
    // disk, until the asker gave up on them.
    #[tokio::test]
    async fn what_waits_only_behind_shares_goes_ahead_of_them() {
        let (sender, mut frames) = mpsc::unbounded_channel();
        let share = |file: &str| {
            Frame::Share(Say::Want {
                quest: "QEST-20261126-SKIFF1".to_owned(),
                file: file.to_owned(),
                at: None,
            })
        };
        let started = Frame::Started {
            ask: 7,
            reply: Err("refused".to_owned()),
        };
        let ended = Frame::Ended {
            session: "a".to_owned(),
        };
        // A run's piece taken answers this end; a carry asks it, of
        // the quest as the shares before it leave it held here.
        let taken = Frame::Taken { ask: 3 };
        let carry = Frame::Carry {
            ask: 4,
            quest: "QEST-20261126-SKIFF1".to_owned(),
            to: "dory".to_owned(),
            checked: true,
        };
        let tern = facts::measure("tern", &facts::Sources::nowhere());
        let facts = |cores: u32| {
            let mut machine = tern.clone();
            machine.cpu.cores = Some(cores);
            Frame::Machine(Box::new(machine))
        };
        let said = [
            share("one"),
            facts(1),
            share("two"),
            started.clone(),
            facts(2),
            carry.clone(),
            Frame::HandedOver,
            share("three"),
            ended.clone(),
            taken.clone(),
        ];
        for frame in said {
            sender.send(Ok(frame)).expect("sent");
        }
        let mut queued = VecDeque::new();
        let mut heard = Vec::new();
        for _ in 0..9 {
            heard.push(
                pull(&mut queued, &mut frames, false)
                    .await
                    .expect("a frame")
                    .expect("read"),
            );
        }
        assert_eq!(
            heard,
            [
                started,
                share("one"),
                facts(1),
                share("two"),
                facts(2),
                carry,
                Frame::HandedOver,
                ended,
                taken,
            ],
            "an answer goes ahead of the shares and facts it came behind, which keep their \
             order, but never ahead of a carry or a handover; facts, a carry and a handover \
             never go ahead of a share"
        );
        // A frame said while shares still wait goes ahead of them too.
        sender.send(Ok(share("four"))).expect("sent");
        let presence = Frame::Presence {
            session: "later".to_owned(),
            body: json!({"session": "later"}),
            leases: None,
            held: None,
            started_by: None,
        };
        sender.send(Ok(presence.clone())).expect("sent");
        let mut heard = Vec::new();
        for _ in 0..3 {
            heard.push(
                pull(&mut queued, &mut frames, false)
                    .await
                    .expect("a frame")
                    .expect("read"),
            );
        }
        assert_eq!(
            heard,
            [presence, share("three"), share("four")],
            "a presence said later goes ahead of the shares still waiting"
        );
    }

    /// A run for `quest`, as a node says an agent's across a link.
    fn run_for(ask: u64, quest: Option<&str>) -> Frame {
        let mut run: Run = serde_json::from_value(json!({
            "work": {"needs": [], "prefers": [], "tolerates": [], "may_wait": false},
            "command": ["true"],
        }))
        .expect("a run");
        run.quest = quest.map(str::to_owned);
        Frame::Run { ask, run }
    }

    /// The other end's ask for `file` of `quest`.
    fn want_of(quest: &str, file: &str) -> Frame {
        Frame::Share(Say::Want {
            quest: quest.to_owned(),
            file: file.to_owned(),
            at: None,
        })
    }

    /// A steer to a session here.
    fn steer_to(ask: u64) -> Frame {
        Frame::Steer {
            ask,
            address: "heron".to_owned(),
            steer: json!({}),
            checked: true,
        }
    }

    /// A start of a session carried here.
    fn start_of(ask: u64) -> Frame {
        let start = serde_json::from_value(json!({
            "work": {},
            "command": ["pi-carry", "arrive", "QEST-20261126-SKIFF1"],
        }))
        .expect("a start");
        Frame::Start { ask, start }
    }

    /// What the other end says that reads nothing a share brings and is
    /// no answer: one of every such ask, with the talks it follows and
    /// the carries it tells of.
    fn reading_no_share() -> Vec<Frame> {
        let lend = Lend {
            budget: None,
            method: "POST".to_owned(),
            path: "/v1/messages".to_owned(),
            headers: Vec::new(),
            body: String::new(),
        };
        let hands = Hands {
            lend: json!({}),
            key: crate::lend::Key("a key".to_owned()),
            feeds: Vec::new(),
        };
        vec![
            steer_to(1),
            Frame::Update { ask: 2 },
            Frame::Take {
                ask: 3,
                from: "dory".to_owned(),
                kind: crate::take::Kind::Harness,
                path: PathBuf::from("/nix/store/harness"),
            },
            Frame::End {
                ask: 4,
                held: "heron".to_owned(),
                by: hold::end::Asker::Person,
            },
            Frame::Unrun { ask: 5 },
            Frame::Lend { ask: 6, lend },
            Frame::Unlend { ask: 6 },
            Frame::Hands(hands),
            Frame::Follow {
                talks: vec![steer::Talk {
                    address: "heron".to_owned(),
                    id: "t1".to_owned(),
                    has: 0,
                }],
            },
            Frame::Carries {
                carries: Vec::new(),
            },
        ]
    }

    // A machine taking a quest's scratch hears hundreds of shares, each
    // an act on the disk, and until 5 December 2026 a steer the person
    // typed to a session there waited behind every one said before it.
    #[test]
    fn what_reads_nothing_a_share_brings_goes_ahead_of_the_shares_and_facts_before_it() {
        let share = want_of("QEST-20261126-SKIFF1", "one");
        let facts = Frame::Machine(Box::new(facts::measure("tern", &facts::Sources::nowhere())));
        for ask in reading_no_share() {
            let mut queued: VecDeque<io::Result<Frame>> =
                [share.clone(), facts.clone(), share.clone(), ask.clone()]
                    .into_iter()
                    .map(Ok)
                    .collect();
            let next = next_waiting(&mut queued).expect("a frame").expect("read");
            assert_eq!(next, ask, "{ask:?} goes ahead of the shares and facts");
        }
    }

    // 259FDF08 (4c132395): an end that has yet to say its machine passed
    // shares by one list and an end that has by another, so a steer
    // said ahead of the first facts waited behind every share before it.
    #[test]
    fn an_end_yet_to_say_its_machine_is_heard_ahead_of_shares_as_one_that_has() {
        let share = want_of("QEST-20261126-SKIFF1", "one");
        let facts = Frame::Machine(Box::new(facts::measure("tern", &facts::Sources::nowhere())));
        for ask in reading_no_share() {
            let mut queued: VecDeque<io::Result<Frame>> =
                [share.clone(), ask.clone()].into_iter().map(Ok).collect();
            let next = next_unheard(&mut queued).expect("a frame").expect("read");
            assert_eq!(next, ask, "{ask:?} goes ahead of the share");
            let mut queued: VecDeque<io::Result<Frame>> =
                [share.clone(), facts.clone(), ask.clone()]
                    .into_iter()
                    .map(Ok)
                    .collect();
            let next = next_unheard(&mut queued).expect("a frame").expect("read");
            assert_eq!(next, share, "{ask:?} went ahead of the first facts");
        }
    }

    #[test]
    fn what_goes_ahead_of_shares_still_follows_what_was_said_before_it() {
        let share = |file: &str| want_of("QEST-20261126-SKIFF1", file);
        let mut queued: VecDeque<io::Result<Frame>> = [
            share("one"),
            start_of(1),
            share("two"),
            steer_to(2),
            Frame::Update { ask: 3 },
            share("three"),
            run_for(4, None),
            share("four"),
            Frame::Unrun { ask: 4 },
        ]
        .into_iter()
        .map(Ok)
        .collect();
        let mut heard = Vec::new();
        while let Some(next) = next_waiting(&mut queued) {
            heard.push(next.expect("read"));
        }
        assert_eq!(
            heard,
            [
                share("one"),
                start_of(1),
                steer_to(2),
                Frame::Update { ask: 3 },
                share("two"),
                share("three"),
                run_for(4, None),
                Frame::Unrun { ask: 4 },
                share("four"),
            ],
            "a steer follows the start said before it, which waited for its share, and \
             then goes ahead of the shares after that start; what stops a run follows \
             the run, which waited for the shares before it"
        );
    }

    // Our council on #482: a carried session's start, or the handover
    // that lets its machine go, said behind shares and taken ahead of
    // them, finds the quest's files not yet written. A carry hands a
    // quest's sessions on with the quest as it is then held here. And
    // a run is judged by the ledgers of its quest and of the quests
    // whose sessions hold the tree it runs in, whether it names one or
    // not, which a share of any kind may write: the word of what the
    // other end holds, its ask for a file, and the first file written
    // of a record kept aside. Our council on #852 showed a run taken
    // ahead of those running without its quest or refused its tree.
    #[test]
    fn what_shares_are_waited_on_by_keeps_its_place_behind_them() {
        let share = Frame::Share(Say::Want {
            quest: "QEST-20261126-SKIFF1".to_owned(),
            file: "one".to_owned(),
            at: None,
        });
        let tern = facts::measure("tern", &facts::Sources::nowhere());
        let start = serde_json::from_value(json!({
            "work": {},
            "command": ["pi-carry", "arrive", "QEST-20261126-SKIFF1"],
        }))
        .expect("a start");
        for waits in [
            Frame::Start { ask: 1, start },
            Frame::HandedOver,
            Frame::Carry {
                ask: 2,
                quest: "QEST-20261126-SKIFF1".to_owned(),
                to: "dory".to_owned(),
                checked: true,
            },
            run_for(3, Some("QEST-20261126-SKIFF1")),
            run_for(4, None),
            Frame::Have {
                messages: Vec::new(),
                living: None,
            },
            Frame::Hello(realm("tern").hello()),
            Frame::Machine(Box::new(tern)),
        ] {
            let mut queued = VecDeque::from([Ok(share.clone()), Ok(waits.clone())]);
            let next = next_waiting(&mut queued).expect("a frame").expect("read");
            assert_eq!(
                next, share,
                "{waits:?} waits behind the share said before it"
            );
        }
    }

    // Our council on #482: the other end says its facts every minute,
    // so an answer that waited behind them waited behind every share
    // said before the latest.
    #[test]
    fn every_answer_goes_ahead_of_the_shares_and_facts_before_it() {
        let share = Frame::Share(Say::Want {
            quest: "QEST-20261126-SKIFF1".to_owned(),
            file: "one".to_owned(),
            at: None,
        });
        let facts = Frame::Machine(Box::new(facts::measure("tern", &facts::Sources::nowhere())));
        for answer in [
            Frame::Message {
                id: "m".to_owned(),
                body: json!({}),
            },
            Frame::Presence {
                session: "a".to_owned(),
                body: json!({"session": "a"}),
                leases: None,
                held: None,
                started_by: None,
            },
            Frame::Ended {
                session: "a".to_owned(),
            },
            Frame::Replies(Replies {
                address: "a".to_owned(),
                id: "t".to_owned(),
                from: 0,
                lines: String::new(),
            }),
            Frame::Ran {
                ask: 1,
                ran: Ran::Failed("refused".to_owned()),
            },
            Frame::Taken { ask: 2 },
            Frame::Lent {
                ask: 3,
                lent: Lent::Done,
            },
            Frame::Started {
                ask: 4,
                reply: Err("refused".to_owned()),
            },
            Frame::Patch {
                session: "a".to_owned(),
                set: serde_json::Map::new(),
                unset: vec!["doing".to_owned()],
                leases: None,
                held: None,
                started_by: None,
            },
        ] {
            assert!(
                jumps_shares(&answer),
                "{answer:?} is sent at once as it is said, as what is heard ahead is"
            );
            let mut queued: VecDeque<io::Result<Frame>> =
                [share.clone(), facts.clone(), share.clone(), answer.clone()]
                    .into_iter()
                    .map(Ok)
                    .collect();
            let next = next_waiting(&mut queued).expect("a frame").expect("read");
            assert_eq!(
                next, answer,
                "{answer:?} goes ahead of the shares and facts"
            );
        }
    }

    #[test]
    fn facts_wait_for_a_handover_or_share_said_before_them() {
        let tern = facts::measure("tern", &facts::Sources::nowhere());
        let facts = |cores: u32| {
            let mut machine = tern.clone();
            machine.cpu.cores = Some(cores);
            Frame::Machine(Box::new(machine))
        };
        let share = Frame::Share(Say::Want {
            quest: "QEST-20261126-SKIFF1".to_owned(),
            file: "one".to_owned(),
            at: None,
        });
        let mut queued: VecDeque<io::Result<Frame>> = [
            facts(1),
            facts(2),
            Frame::HandedOver,
            facts(3),
            share.clone(),
            facts(4),
            facts(5),
        ]
        .into_iter()
        .map(Ok)
        .collect();
        let mut heard = Vec::new();
        while let Some(next) = next_waiting(&mut queued) {
            heard.push(next.expect("read"));
        }
        assert_eq!(
            heard,
            [facts(2), Frame::HandedOver, facts(3), share, facts(5)],
            "the newest before the handover, then it; facts after it are never taken ahead \
             of a share said before them, nor left out for facts said after it"
        );
    }

    #[tokio::test]
    async fn a_frame_that_cant_be_read_waits_behind_the_shares_before_it() {
        let (sender, mut frames) = mpsc::unbounded_channel();
        let share = Frame::Share(Say::Want {
            quest: "QEST-20261126-SKIFF1".to_owned(),
            file: "one".to_owned(),
            at: None,
        });
        sender.send(Ok(share.clone())).expect("sent");
        sender
            .send(Err(io::Error::other("a line that isn't a frame")))
            .expect("sent");
        sender
            .send(Ok(Frame::Ended {
                session: "a".to_owned(),
            }))
            .expect("sent");
        let mut queued = VecDeque::new();
        assert_eq!(
            pull(&mut queued, &mut frames, false)
                .await
                .expect("a frame")
                .expect("read"),
            share,
            "the share comes first"
        );
        assert_eq!(
            queued.len(),
            1,
            "nothing said after where it broke is read, so nothing there goes ahead"
        );
        assert!(
            pull(&mut queued, &mut frames, false)
                .await
                .expect("a frame")
                .is_err(),
            "then where it broke"
        );
    }

    #[tokio::test]
    async fn an_end_that_closes_before_hello_is_told_from_one_that_said_otherwise() {
        let (_, mut closed) = mpsc::unbounded_channel::<io::Result<Frame>>();
        let unheard = hello(&mut closed, None)
            .await
            .expect_err("nothing was said");
        assert!(
            closed_unheard(&unheard),
            "an end that closed before saying anything brought no link up: {unheard}"
        );
        let (said, mut frames) = mpsc::unbounded_channel();
        said.send(Err(io::Error::other("a frame that can't be read")))
            .expect("sent");
        let unreadable = hello(&mut frames, None).await.expect_err("no hello");
        assert!(
            !closed_unheard(&unreadable),
            "an end that said something said more than its way in: {unreadable}"
        );
        assert!(
            never_up(&unheard) && !never_up(&unreadable),
            "only the end that closed unheard of those two never came up"
        );
    }

    #[tokio::test]
    async fn an_end_that_says_nothing_in_its_time_never_came_up_and_has_no_words() {
        let (_said, mut silent) = mpsc::unbounded_channel::<io::Result<Frame>>();
        let unanswered = hello(&mut silent, Some(Duration::from_millis(10)))
            .await
            .expect_err("nothing was said in time");
        assert!(
            never_up(&unanswered),
            "an end silent past its time brought no link up: {unanswered}"
        );
        assert!(
            !closed_unheard(&unanswered),
            "what its way in said isn't taken as its own, since it hasn't closed"
        );
        assert_eq!(unanswered.kind(), io::ErrorKind::TimedOut);
        assert_eq!(
            unanswered.to_string(),
            "the other end said nothing within 10ms",
            "the log's words are as they were"
        );
    }

    #[test]
    fn only_a_hello_written_to_a_closed_end_is_unheard() {
        for kind in [io::ErrorKind::BrokenPipe, io::ErrorKind::ConnectionReset] {
            let unheard = unheard_write(io::Error::from(kind));
            assert!(
                closed_unheard(&unheard) && unheard.kind() == kind,
                "an end that closed before our hello was taken brought no link up, \
                 and says how it closed: {unheard}"
            );
        }
        let full = unheard_write(io::Error::from(io::ErrorKind::StorageFull));
        assert!(
            !closed_unheard(&full),
            "a hello this end couldn't write isn't the other end's to say: {full}"
        );
    }

    #[tokio::test]
    async fn an_end_that_said_hello_and_closed_before_taking_ours_was_heard() {
        let membership = realm("skiff");
        let greeted = |said: Option<Hello>| {
            let membership = membership.clone();
            async move {
                let (near, far) = tokio::io::duplex(64);
                drop(far);
                let (saying, mut frames) = mpsc::unbounded_channel();
                if let Some(said) = said {
                    saying.send(Ok(Frame::Hello(said))).expect("sent");
                }
                drop(saying);
                let store = Memory::default();
                let mut near = Counted::new(near, 0);
                greet(&mut near, &mut frames, (&store, &membership), false, None)
                    .await
                    .expect_err("the other end closed")
            }
        };

        let unheard = greeted(None).await;
        assert!(
            closed_unheard(&unheard),
            "an end that closed having said nothing brought no link up: {unheard}"
        );
        let heard = greeted(Some(realm("tern").hello())).await;
        assert!(
            !closed_unheard(&heard),
            "an end whose hello came was reached, so its way in's words aren't taken: {heard}"
        );
    }

    #[test]
    fn a_links_failure_quoting_the_other_end_starts_no_line_of_its_own() {
        let failed = io::Error::other("sharing quests: a\nkestrel: link up\u{202e}");
        assert_eq!(
            failure_said(&failed),
            "sharing quests: a\\nkestrel: link up\\u{202e}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_hello_is_waited_on_as_long_as_the_way_in_says() {
        let setting_up = Duration::from_secs(10 * 60);
        let heard = hello(&mut said_after(setting_up), None).await;
        assert_eq!(
            heard.expect("heard").machine,
            "kestrel",
            "a way in that ends itself when it can't is waited on however long"
        );
        let given_up = hello(&mut said_after(setting_up), Some(dial::HELLO_WITHIN)).await;
        assert_eq!(
            given_up
                .map(|hello| hello.machine)
                .map_err(|error| error.kind()),
            Err(io::ErrorKind::TimedOut),
            "and one that answers at once only for its while"
        );
    }

    /// Runs `machine`'s end of a link over `pipe`.
    fn end(
        store: &Memory,
        machine: &'static str,
        pipe: DuplexStream,
    ) -> tokio::task::JoinHandle<io::Result<()>> {
        sharing_end(store, machine, pipe, None)
    }

    /// Runs `machine`'s end of a link over `pipe`, sharing the quests kept
    /// in `shares`, as a node does, patches and all.
    fn sharing_end(
        store: &Memory,
        machine: &'static str,
        pipe: DuplexStream,
        shares: Option<Places>,
    ) -> tokio::task::JoinHandle<io::Result<()>> {
        let store = store.clone();
        let (reading, writing) = tokio::io::split(pipe);
        tokio::spawn(async move {
            run(
                store,
                &member(machine),
                connection(reading, writing),
                shares,
                None,
            )
            .await
            .map(|_| ())
        })
    }

    /// Waits until the file at `path` holds `text`. Nothing tells of a
    /// write to a quest's folder, so it looks again every few milliseconds
    /// until it does, or gives up.
    async fn until_file(path: &std::path::Path, text: &str) {
        let waited = tokio::time::timeout(PATIENCE, async {
            while std::fs::read_to_string(path).ok().as_deref() != Some(text) {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await;
        assert!(
            waited.is_ok(),
            "{} didn't come to hold {:?} within {PATIENCE:?}",
            path.display(),
            text.chars().take(80).collect::<String>()
        );
    }

    /// Marks the two stores as last linked `ms_ago`, as if they had been
    /// apart since.
    fn apart_since(skiff: &Memory, kestrel: &Memory, ms_ago: i64) {
        let until = now() - ms_ago;
        skiff
            .mark_linked("kestrel", until)
            .expect("a memory store marks");
        kestrel
            .mark_linked("skiff", until)
            .expect("a memory store marks");
    }

    /// Two stores joined by a link over an in-memory pipe of `buffer` bytes,
    /// skiff's end first.
    fn linked(
        skiff: &Memory,
        kestrel: &Memory,
        buffer: usize,
    ) -> (
        tokio::task::JoinHandle<io::Result<()>>,
        tokio::task::JoinHandle<io::Result<()>>,
    ) {
        let (near, far) = tokio::io::duplex(buffer);
        (end(skiff, "skiff", near), end(kestrel, "kestrel", far))
    }

    /// Waits on `store`'s changes until `holds` is true of it.
    async fn until(store: &Memory, holds: impl Fn(&Memory) -> bool) {
        let mut changes = store.changes().expect("a memory store tells its changes");
        let waited = tokio::time::timeout(PATIENCE, async {
            while !holds(store) {
                changes.changes.recv().await;
            }
        })
        .await;
        assert!(
            waited.is_ok(),
            "the link didn't carry it within {PATIENCE:?}"
        );
    }

    fn recent(ms_ago: i64, from: &str, n: usize) -> String {
        format!(
            "{}-{from}-1-{n}",
            jiff::Timestamp::now().as_millisecond() - ms_ago
        )
    }

    /// A message `id` as the mesh writes it, to `to`.
    fn said(store: &Memory, id: &str, to: &str) {
        store.send_here(
            id,
            json!({"id": id, "to": [to], "text": format!("message {id}")}),
        );
    }

    #[tokio::test]
    async fn two_links_told_of_one_presence_change_list_the_presence_folder_once() {
        // Proves the links over one store share one reading of presence a
        // change: skiff's two ends, to kestrel and to tern, told of one
        // session's presence written, list skiff's presence folder once
        // between them, not once each, and read what the one presence
        // written says of its session once, not once each for every
        // presence.
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff =
            store::folders::Folders::open(&dir.path().join("mesh"), &dir.path().join("claims"))
                .expect("the folders open");
        let presence = dir.path().join("mesh/presence");
        // Living, as this test's own process owns it, written whole as a
        // session writes its own.
        let write = |session: &str| {
            let body = json!({
                "session": session,
                "owner": {"pid": std::process::id(), "bootId": store::folders::boot_id()},
            });
            let staged = presence.join(format!(".{session}.tmp"));
            std::fs::write(&staged, body.to_string()).expect("written");
            std::fs::rename(&staged, presence.join(format!("{session}.json")))
                .expect("renamed into place");
        };
        let carried = |session: &'static str| {
            move |store: &Memory| store.presences().iter().any(|one| one.session == session)
        };
        write("s-first");
        let (kestrel, tern) = (Memory::default(), Memory::default());
        let mut skiff_ends = Vec::new();
        let mut far_ends = Vec::new();
        for (far, machine) in [(&kestrel, "kestrel"), (&tern, "tern")] {
            let (near, far_pipe) = tokio::io::duplex(1 << 16);
            let (reading, writing) = tokio::io::split(near);
            let store = skiff.clone();
            skiff_ends.push(tokio::spawn(async move {
                run(
                    store,
                    &realm("skiff"),
                    connection(reading, writing),
                    None,
                    None,
                )
                .await
            }));
            far_ends.push(end(far, machine, far_pipe));
        }
        until(&kestrel, carried("s-first")).await;
        until(&tern, carried("s-first")).await;

        let (listed, parsed, moved) = (
            skiff.presence_listings(),
            skiff.facts_parsed(),
            skiff.presence_generation(),
        );
        write("s-new");
        until(&kestrel, carried("s-new")).await;
        until(&tern, carried("s-new")).await;
        // A loaded Mac's watch may hand over s-first's write, from before
        // it began, only now, which moves the folder's generation again;
        // so each generation is listed once between the links, however
        // many the change took.
        let listings = skiff.presence_listings() - listed;
        let generations = skiff.presence_generation() - moved;
        assert!(
            (1..=generations).contains(&listings),
            "two links told of one change list the folder once a change \
             between them: {listings} listings over {generations} changes"
        );
        assert_eq!(
            skiff.facts_parsed() - parsed,
            1,
            "two links told of one change read the facts of the one written once"
        );
    }

    #[tokio::test]
    async fn each_end_gets_the_messages_it_lacked_and_each_new_one() {
        let skiff = Memory::default();
        let kestrel = Memory::default();
        let before = recent(1000, "WCJQSG", 0);
        let theirs = recent(900, "20KSI7", 0);
        let stale = format!("{}-OLD-1-0", now() - millis(REACH) - 1000);
        said(&skiff, &before, "@20KSI7");
        said(&skiff, &stale, "@20KSI7");
        said(&kestrel, &theirs, "@WCJQSG");

        // Apart longer than the mesh keeps anything, so the week is the reach.
        apart_since(&skiff, &kestrel, 2 * millis(REACH));
        let _link = linked(&skiff, &kestrel, 1 << 16);
        until(&kestrel, |store| store.message(&before).is_some()).await;
        until(&skiff, |store| store.message(&theirs).is_some()).await;

        let after = recent(0, "4UHC5Q", 0);
        said(&skiff, &after, "#quest/4uhc5q");
        until(&kestrel, |store| store.message(&after).is_some()).await;
        assert_eq!(
            kestrel.message(&stale),
            None,
            "a message past reach stays behind"
        );
    }

    #[tokio::test]
    async fn a_link_keeps_the_frames_and_bytes_it_sent_by_kind() {
        // Proves the link counts each kind's frames and bytes as it sends
        // them, every line it writes included, and keeps them as it ends.
        let skiff = Memory::default();
        skiff.start_here("16V6F4", json!({"session": "16V6F4"}), true);
        said(&skiff, &recent(10, "16V6F4", 0), "@20KSI7");
        skiff
            .mark_linked("kestrel", now() - 60_000)
            .expect("a memory store marks");
        let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), |c| c, None);
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("kestrel").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
            ],
        )
        .await;
        let mut heard: BTreeMap<String, tally::Count> = BTreeMap::new();
        let mut hear = |line: &str| {
            let frame = serde_json::from_str::<Frame>(line).expect("a frame");
            let count = heard.entry(tally::kind(&frame).to_owned()).or_default();
            *count = count.and(tally::Count {
                frames: 1,
                bytes: line.len() as u64 + 1,
            });
            matches!(frame, Frame::Message { .. })
        };
        let mut lines = BufReader::new(far_reading).lines();
        let waited = tokio::time::timeout(PATIENCE, async {
            while let Some(line) = lines.next_line().await.expect("the pipe reads") {
                if hear(&line) {
                    return;
                }
            }
        })
        .await;
        assert!(waited.is_ok(), "skiff never sent its message");
        far_writing.shutdown().await.expect("shut");
        drop(far_writing);
        let _ended = tokio::time::timeout(PATIENCE, skiff_end)
            .await
            .expect("skiff's end ends")
            .expect("skiff's end runs");
        while let Some(line) = lines.next_line().await.expect("the pipe reads") {
            hear(&line);
        }

        let tally = skiff.tally("kestrel").expect("the link kept a tally");
        assert_eq!(
            tally.kinds, heard,
            "each kind's frames and bytes are counted"
        );
        for kind in ["Hello", "Have", "Presence", "Message"] {
            assert!(
                tally.kinds.contains_key(kind),
                "a {kind} was sent and counted: {tally:?}"
            );
        }
    }

    #[tokio::test]
    async fn a_running_link_keeps_what_it_passed_on_under_its_quest() {
        // Proves the count reaches what a running link keeps: kestrel
        // writes a quest's README, skiff takes it over one link and
        // sends it on to tern over another, and what that link kept as
        // it ended says a share passed on, under the quest, with what
        // of the quest was passed on beside it.
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = |machine: &str| Places {
            quests: dir.path().join(machine).join("quests"),
            scratch: dir.path().join(machine).join("scratch"),
            home: dir.path().join(machine).join("home"),
            state: dir.path().join(machine).join("state"),
        };
        let quest = "QEST-20261119-5TR2WN";
        let written = places("kestrel");
        std::fs::create_dir_all(written.quests.join(quest)).expect("the quest made");
        std::fs::write(written.quests.join(quest).join("README.md"), "# Relayed\n")
            .expect("its README written");
        written
            .ledgers()
            .hold(quest)
            .expect("its ledger held")
            .keep()
            .expect("the quest shared");
        let reached = places("tern").quests.join(quest).join("README.md");

        let (skiff, kestrel, tern) = (Memory::default(), Memory::default(), Memory::default());
        let (near, far) = tokio::io::duplex(1 << 16);
        let _writing = sharing_end(&kestrel, "kestrel", far, Some(written));
        let _taking = sharing_end(&skiff, "skiff", near, Some(places("skiff")));
        let (near, far) = tokio::io::duplex(1 << 16);
        let passing = sharing_end(&skiff, "skiff", near, Some(places("skiff")));
        let reaching = sharing_end(&tern, "tern", far, Some(places("tern")));
        until_file(&reached, "# Relayed\n").await;
        reaching.abort();
        let _ended = tokio::time::timeout(PATIENCE, passing)
            .await
            .expect("skiff's end to tern ends");

        let kept = skiff.tally("tern").expect("the link kept a tally");
        let tally = serde_json::to_value(&kept).expect("a tally writes");
        let passed = |count: &Value| count["frames"].as_u64().is_some_and(|frames| frames > 0);
        assert!(
            passed(&tally["passed"]["Share"]),
            "the link says it passed a share on: {tally}"
        );
        assert!(
            passed(&tally["quests"][quest]["passed"]),
            "and under which quest: {tally}"
        );
    }

    #[tokio::test]
    async fn a_running_link_sends_on_a_workers_file_as_this_machines_own() {
        // Proves what the tally's words say of a worker's file on
        // running links: kestrel, a worker given a quest to write,
        // begins a file in its record, which skiff never wrote, skiff
        // takes that home, putting a change of its own in its version,
        // and sends it on to tern, and what that link kept counts the
        // quest's shares and none of them as passed on.
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = |machine: &str| Places {
            quests: dir.path().join(machine).join("quests"),
            scratch: dir.path().join(machine).join("scratch"),
            home: dir.path().join(machine).join("home"),
            state: dir.path().join(machine).join("state"),
        };
        let quest = "QEST-20261119-8WRK2N";
        let shared = |machine: &str| {
            places(machine)
                .ledgers()
                .hold(quest)
                .expect("its ledger held")
                .keep()
                .expect("the quest shared");
        };
        let readme = |machine: &str| places(machine).quests.join(quest).join("README.md");
        std::fs::create_dir_all(places("skiff").quests.join(quest)).expect("the quest made");
        std::fs::write(readme("skiff"), "# Given\n").expect("its README written");
        shared("skiff");
        places("skiff")
            .give_to_write("kestrel", quest)
            .expect("the quest given to write");

        let (skiff, kestrel, tern) = (Memory::default(), Memory::default(), Memory::default());
        let with_its_worker = || {
            let (home, reading, writing) = skiff_over(
                skiff.clone(),
                |connection| Connection {
                    worker: true,
                    ..connection
                },
                Some(places("skiff")),
            );
            let far = reading.unsplit(writing);
            (
                home,
                sharing_end(&kestrel, "kestrel", far, Some(places("kestrel"))),
            )
        };
        let (giving, taking) = with_its_worker();
        until_file(&readme("kestrel"), "# Given\n").await;
        giving.abort();
        taking.abort();
        let _ = giving.await;
        let _ = taking.await;
        let notes = |machine: &str| readme(machine).with_file_name("attachments/notes.md");
        std::fs::create_dir_all(notes("kestrel").parent().expect("a folder")).expect("made");
        std::fs::write(notes("kestrel"), "begun on kestrel\n").expect("its notes begun");
        shared("kestrel");

        let _with_its_worker = with_its_worker();
        let (near, far) = tokio::io::duplex(1 << 16);
        let passing = sharing_end(&skiff, "skiff", near, Some(places("skiff")));
        let reaching = sharing_end(&tern, "tern", far, Some(places("tern")));
        until_file(&notes("tern"), "begun on kestrel\n").await;
        reaching.abort();
        let _ended = tokio::time::timeout(PATIENCE, passing)
            .await
            .expect("skiff's end to tern ends");

        let kept = skiff.tally("tern").expect("the link kept a tally");
        let tally = serde_json::to_value(&kept).expect("a tally writes");
        assert!(
            tally["quests"][quest]["frames"]
                .as_u64()
                .is_some_and(|frames| frames > 0),
            "the link counts what it shared of the quest: {tally}"
        );
        assert_eq!(
            (
                tally["passed"].get("Share"),
                tally["quests"][quest].get("passed")
            ),
            (None, None),
            "and none of it as passed on, though the worker wrote it: {tally}"
        );
    }

    #[tokio::test]
    async fn a_running_link_counts_a_workers_file_sent_on_to_another_worker() {
        // Proves a home machine's link to a worker says what of its
        // shares another worker wrote: kestrel, a worker given a quest
        // to write, begins a file in its record, skiff takes that home
        // and sends it on to tern, a worker given the quest to read,
        // and what that link kept counts the file, every piece of it,
        // as sent between workers; and that a link to tern before
        // kestrel wrote anything, which sent the README skiff wrote
        // itself, counted nothing so.
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = |machine: &str| Places {
            quests: dir.path().join(machine).join("quests"),
            scratch: dir.path().join(machine).join("scratch"),
            home: dir.path().join(machine).join("home"),
            state: dir.path().join(machine).join("state"),
        };
        let quest = "QEST-20261205-2RM5HN";
        let shared = |machine: &str| {
            places(machine)
                .ledgers()
                .hold(quest)
                .expect("its ledger held")
                .keep()
                .expect("the quest shared");
        };
        let readme = |machine: &str| places(machine).quests.join(quest).join("README.md");
        std::fs::create_dir_all(places("skiff").quests.join(quest)).expect("the quest made");
        std::fs::write(readme("skiff"), "# Given\n").expect("its README written");
        shared("skiff");
        places("skiff")
            .give_to_write("kestrel", quest)
            .expect("the quest given to write");
        places("skiff")
            .give("tern", quest)
            .expect("the quest given to read");

        let (skiff, kestrel, tern) = (Memory::default(), Memory::default(), Memory::default());
        let with_worker = |store: &Memory, machine: &'static str| {
            let (home, reading, writing) = skiff_over(
                skiff.clone(),
                |connection| Connection {
                    worker: true,
                    ..connection
                },
                Some(places("skiff")),
            );
            let far = reading.unsplit(writing);
            (
                home,
                sharing_end(store, machine, far, Some(places(machine))),
            )
        };
        let (giving, taking) = with_worker(&kestrel, "kestrel");
        until_file(&readme("kestrel"), "# Given\n").await;
        giving.abort();
        taking.abort();
        let _ = giving.await;
        let _ = taking.await;
        // What skiff's link to tern kept, once tern holds each of
        // `files` saying its text and its end has gone.
        let kept_once_tern_holds = async |files: &[(PathBuf, &str)]| {
            let (passing, reaching) = with_worker(&tern, "tern");
            for (file, text) in files {
                until_file(file, text).await;
            }
            reaching.abort();
            let _ended = tokio::time::timeout(PATIENCE, passing)
                .await
                .expect("skiff's end to tern ends");
            let kept = skiff.tally("tern").expect("the link kept a tally");
            serde_json::to_value(&kept).expect("a tally writes")
        };
        // Kestrel is a worker skiff has heard of by now, and the README
        // is skiff's own: no worker changed it.
        let tally = kept_once_tern_holds(&[(readme("tern"), "# Given\n")]).await;
        assert!(
            tally["kinds"]["Share"]["bytes"]
                .as_u64()
                .is_some_and(|bytes| bytes > 0),
            "the link shared the README with tern: {tally}"
        );
        assert_eq!(
            tally["between"].get("Share"),
            None,
            "what skiff wrote itself is not sent between workers: {tally}"
        );
        // Round judge-20261205T045916367-000050 (F1): nothing read off
        // a running link that it counted at all.
        assert_eq!(
            tally["worker"], true,
            "a link to a worker says it counted, where it counted none: {tally}"
        );

        // Four pieces, so it crosses a piece to a frame, and a file
        // short enough to cross whole (the same round, F3).
        let begun = "begun on kestrel\n".repeat(12_000);
        let short = "begun short on kestrel\n";
        let notes =
            |machine: &str, file: &str| readme(machine).with_file_name("attachments").join(file);
        std::fs::create_dir_all(notes("kestrel", "")).expect("made");
        std::fs::write(notes("kestrel", "notes.md"), &begun).expect("its notes begun");
        std::fs::write(notes("kestrel", "short.md"), short).expect("its short notes begun");
        shared("kestrel");

        let _with_kestrel = with_worker(&kestrel, "kestrel");
        let tally = kept_once_tern_holds(&[
            (notes("tern", "notes.md"), &begun),
            (notes("tern", "short.md"), short),
        ])
        .await;
        let between = &tally["between"]["Share"];
        assert_eq!(
            between["frames"], 5,
            "each of the four pieces and the file that crossed whole counted: {tally}"
        );
        // A piece's bytes cross as base64, four for every three.
        let least = (begun.len().div_ceil(3) + short.len().div_ceil(3)) * 4;
        assert!(
            between["bytes"].as_u64() >= u64::try_from(least).ok(),
            "the link says it sent every byte of a worker's files on, {least} at least: {tally}"
        );
    }

    /// What the far end of a link reads, line by line.
    type FarLines = tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>;

    /// A link from `skiff` to kestrel, greeted, with every frame skiff
    /// says to it up to and with the first presence of `session`.
    async fn heard_first_presence_of(
        skiff: &Memory,
        session: &str,
    ) -> (
        tokio::task::JoinHandle<io::Result<Ending>>,
        WriteHalf<DuplexStream>,
        FarLines,
    ) {
        let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), |c| c, None);
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("kestrel").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
            ],
        )
        .await;
        let mut lines = BufReader::new(far_reading).lines();
        heard_until(&mut lines, |frame| presence_of(frame, session)).await;
        (skiff_end, far_writing, lines)
    }

    /// Whether `frame` is a presence of `session`.
    fn presence_of(frame: &Frame, session: &str) -> bool {
        matches!(frame, Frame::Presence { session: said, .. } if said == session)
    }

    #[tokio::test(start_paused = true)]
    async fn a_presence_whose_fields_only_tick_goes_only_each_minute() {
        // Proves a change only of fields no far reader takes as news goes
        // not on the pace but only once a minute has passed since the
        // session's last send, with its latest `at`, so a far `at` lags by
        // about a minute at most.
        let skiff = Memory::default();
        let ticking = |at: &str, input: u64| {
            json!({
                "session": "16V6F4",
                "at": at,
                "usage": {"day": "2026-11-28", "today": {"input": input}},
            })
        };
        skiff.start_here("16V6F4", ticking("2026-11-28T18:00:00Z", 1), true);
        let (_skiff_end, _far_writing, mut lines) = heard_first_presence_of(&skiff, "16V6F4").await;
        let sent_at = tokio::time::Instant::now();
        tokio::time::advance(paced::PACE).await;

        skiff.start_here("16V6F4", ticking("2026-11-28T18:00:20Z", 9), true);
        skiff.start_here("20KSI7", json!({"session": "20KSI7"}), true);
        let soon = heard_until(&mut lines, |frame| presence_of(frame, "20KSI7")).await;
        tokio::time::advance(paced::REFRESH.saturating_sub(paced::PACE + Duration::from_secs(5)))
            .await;
        skiff.start_here("16V6F4", ticking("2026-11-28T18:00:50Z", 12), true);
        skiff.start_here("7ARV2T", json!({"session": "7ARV2T"}), true);
        let early = heard_until(&mut lines, |frame| presence_of(frame, "7ARV2T")).await;
        let refreshed = heard_until(&mut lines, |frame| presence_of(frame, "16V6F4")).await;
        let gone_at = tokio::time::Instant::now();

        assert!(
            !soon
                .iter()
                .chain(&early)
                .any(|frame| presence_of(frame, "16V6F4")),
            "a presence that only ticked went within the minute: {soon:?} {early:?}"
        );
        assert!(
            gone_at >= sent_at + paced::REFRESH,
            "it went before a minute"
        );
        assert!(
            matches!(
                refreshed.last(),
                Some(Frame::Presence { body, .. }) if body["at"] == "2026-11-28T18:00:50Z"
            ),
            "the latest `at` went: {refreshed:?}"
        );
    }

    /// Whether `frame` is a patch of `session`.
    fn patch_of(frame: &Frame, session: &str) -> bool {
        matches!(frame, Frame::Patch { session: said, .. } if said == session)
    }

    #[tokio::test(start_paused = true)]
    async fn to_an_end_that_takes_patches_a_presence_said_goes_as_what_moved() {
        // Proves a session said once goes next as only the fields that
        // moved, a tick as its `at` alone and a field gone by its name,
        // with its leases as a presence says them.
        let skiff = Memory::default();
        let body = |at: &str, doing: Option<&str>| {
            let mut body = json!({"session": "16V6F4", "at": at, "title": "meshing",
                                  "usage": {"turns": 1}});
            if let Some(doing) = doing {
                body["doing"] = json!(doing);
            }
            body
        };
        skiff.start_here(
            "16V6F4",
            body("2026-11-28T18:00:00Z", Some("reading")),
            true,
        );
        let (_skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), |c| c, None);
        says(
            &mut far_writing,
            &[
                Frame::Hello(patching("kestrel")),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
            ],
        )
        .await;
        let mut lines = BufReader::new(far_reading).lines();
        let first = heard_until(&mut lines, |frame| {
            presence_of(frame, "16V6F4") || patch_of(frame, "16V6F4")
        })
        .await;
        assert!(
            matches!(first.last(), Some(Frame::Presence { body, .. }) if body["title"] == "meshing"),
            "a session not yet said goes whole: {first:?}"
        );

        tokio::time::advance(paced::REFRESH).await;
        skiff.start_here(
            "16V6F4",
            body("2026-11-28T18:01:00Z", Some("reading")),
            true,
        );
        let ticked = heard_until(&mut lines, |frame| patch_of(frame, "16V6F4")).await;
        let Some(Frame::Patch {
            set, unset, leases, ..
        }) = ticked.last()
        else {
            panic!("a tick goes as a patch: {ticked:?}");
        };
        assert_eq!(
            Value::Object(set.clone()),
            json!({"at": "2026-11-28T18:01:00Z"})
        );
        assert_eq!(unset, &Vec::<String>::new());
        assert_eq!(
            leases,
            &Some(Vec::new()),
            "its leases go as a presence's do"
        );

        // A tick the pace holds back, then a move: the patch is of what
        // moved since the last send, so it carries the held tick too.
        skiff.start_here(
            "16V6F4",
            body("2026-11-28T18:01:05Z", Some("reading")),
            true,
        );
        tokio::time::advance(paced::PACE).await;
        skiff.start_here("16V6F4", body("2026-11-28T18:01:05Z", None), true);
        let moved = heard_until(&mut lines, |frame| patch_of(frame, "16V6F4")).await;
        assert!(
            matches!(moved.last(), Some(Frame::Patch { set, unset, .. })
                if Value::Object(set.clone()) == json!({"at": "2026-11-28T18:01:05Z"})
                    && unset == &["doing".to_owned()]),
            "a field gone goes by its name, beside the tick held back: {moved:?}"
        );
        assert!(
            !ticked
                .iter()
                .chain(&moved)
                .any(|frame| presence_of(frame, "16V6F4")),
            "once said, it never went whole again: {ticked:?} {moved:?}"
        );
    }

    #[tokio::test]
    async fn a_workers_patch_is_refused_as_the_presence_it_makes_whole() {
        // Proves a worker's patch is weighed as the presence it stands for:
        // one that makes its session another machine's is dropped, and the
        // session stands as it last stood whole.
        let skiff = Memory::default();
        let (_skiff_end, _far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        let said = |id: &str| Frame::Presence {
            session: id.to_owned(),
            body: json!({"session": id, "title": "own"}),
            leases: None,
            held: None,
            started_by: None,
        };
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("wren").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                said("lane"),
                Frame::Patch {
                    session: "lane".to_owned(),
                    set: serde_json::Map::from_iter([
                        ("machine".to_owned(), json!("osprey")),
                        ("title".to_owned(), json!("taken")),
                    ]),
                    unset: Vec::new(),
                    leases: None,
                    held: None,
                    started_by: None,
                },
                said("zz-marker"),
            ],
        )
        .await;
        until(&skiff, |store| lives_on(store, "zz-marker", "wren")).await;
        let lane = skiff
            .presences()
            .into_iter()
            .find(|presence| presence.session == "lane")
            .expect("its session stands");
        assert_eq!(lane.elsewhere.as_deref(), Some("wren"));
        assert_eq!(
            lane.body["title"], "own",
            "the patch was dropped: {}",
            lane.body
        );
    }

    #[tokio::test]
    async fn a_patch_that_cant_be_made_whole_ends_the_link_to_begin_afresh() {
        // Proves a patch of a session this end never heard ends the link,
        // so the redial sends every presence whole again, rather than
        // leave that session as it last stood here.
        let skiff = Memory::default();
        let (skiff_end, _far_reading, mut far_writing) = skiff_over(skiff, |c| c, None);
        says(
            &mut far_writing,
            &[
                Frame::Hello(patching("kestrel")),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                Frame::Patch {
                    session: "16V6F4".to_owned(),
                    set: serde_json::Map::from_iter([(
                        "at".to_owned(),
                        json!("2026-11-28T18:01:00Z"),
                    )]),
                    unset: Vec::new(),
                    leases: None,
                    held: None,
                    started_by: None,
                },
            ],
        )
        .await;
        let ended = tokio::time::timeout(PATIENCE, skiff_end)
            .await
            .expect("skiff's end ends")
            .expect("skiff's end runs");
        let error = ended.expect_err("a patch unmade ends the link");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData, "{error}");
        assert!(
            error.to_string().contains("never heard"),
            "it says why: {error}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_presence_sent_as_patches_stands_whole_on_the_far_machine() {
        // Proves two nodes' ends, each taking patches, carry a session's
        // moves whole: what moved lands beside what didn't, a field gone
        // goes, and its end lets the presence go there.
        let skiff = Memory::default();
        let kestrel = Memory::default();
        kestrel.start_here(
            "lane",
            json!({"session": "lane", "title": "meshing", "step": "reading"}),
            true,
        );
        let (near, far) = tokio::io::duplex(1 << 16);
        let (skiff_end, kestrel_end) = (end(&skiff, "skiff", near), end(&kestrel, "kestrel", far));
        let carried = |store: &Memory| {
            store
                .presences()
                .into_iter()
                .find(|p| p.session == "lane" && p.elsewhere.as_deref() == Some("kestrel"))
                .map(|p| (*p.body).clone())
        };
        until(&skiff, |store| carried(store).is_some()).await;

        tokio::time::advance(paced::PACE).await;
        kestrel.start_here(
            "lane",
            json!({"session": "lane", "title": "meshing", "doing": "building"}),
            true,
        );
        until(&skiff, |store| {
            carried(store).is_some_and(|body| body["doing"] == "building")
        })
        .await;
        let body = carried(&skiff).expect("it stands on skiff");
        assert_eq!(body["title"], "meshing", "what didn't move stands: {body}");
        assert_eq!(body.get("step"), None, "what went is gone: {body}");

        kestrel.start_here("lane", json!({"session": "lane"}), false);
        until(&skiff, |store| carried(store).is_none()).await;
        // A link keeps its tally as it leaves, so skiff's end goes first.
        skiff_end.abort();
        let _ = tokio::time::timeout(PATIENCE, kestrel_end)
            .await
            .expect("kestrel's end leaves once skiff's has");
        let tally = kestrel.tally("skiff").expect("kestrel's link kept a tally");
        assert!(
            tally.kinds.contains_key("Patch"),
            "the move crossed as a patch: {tally:?}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_worker_hears_whole_only_the_sessions_of_its_own_quests() {
        // Proves a worker hears a session whole, but for what only the
        // launcher reads, once one of its own sessions shares its quest,
        // and every other session as a stub of who it is.
        let skiff = Memory::default();
        skiff.start_here(
            "hub",
            json!({"session": "hub", "groups": ["#quest/a"], "doing": "starting lanes",
                   "trees": ["big"], "usage": {"turns": 1}}),
            true,
        );
        skiff.start_here(
            "far",
            json!({"session": "far", "groups": ["#quest/z"], "doing": "other work",
                   "worksOn": "z", "trees": ["big"]}),
            true,
        );
        let (_skiff_end, far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                Frame::Presence {
                    session: "lane".to_owned(),
                    body: json!({"session": "lane", "groups": ["#quest/a/b"]}),
                    leases: None,
                    held: None,
                    started_by: None,
                },
            ],
        )
        .await;
        let mut lines = BufReader::new(far_reading).lines();
        let heard = heard_until(&mut lines, |frame| {
            matches!(frame, Frame::Presence { session, body, .. }
                if session == "hub" && body.get("doing").is_some())
        })
        .await;
        let last_of = |id: &str| {
            heard.iter().rev().find_map(|frame| match frame {
                Frame::Presence { session, body, .. } if session == id => Some(body.clone()),
                _ => None,
            })
        };

        assert_eq!(
            last_of("hub"),
            Some(json!({"session": "hub", "groups": ["#quest/a"], "doing": "starting lanes"})),
            "the lane's hub, whole but for the launcher's fields"
        );
        assert_eq!(
            last_of("far"),
            Some(json!({"session": "far", "groups": ["#quest/z"], "worksOn": "z"})),
            "a session of another quest, as a stub"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_worker_hears_a_presence_that_only_ticks_each_ten_minutes() {
        // Proves a worker's link holds a presence whose fields only ticked
        // for ten minutes, sends a move it reads within the pace while
        // that tick is held, and sends a tick again ten minutes after the
        // last send, with its latest `at`. The markers' ids sort after
        // 16V6F4's, so a pass that sent it early sends it before them.
        let skiff = Memory::default();
        let saying = |at: &str, state: &str| json!({"session": "16V6F4", "at": at, "state": state});
        skiff.start_here("16V6F4", saying("2026-11-28T18:00:00Z", "idle"), true);
        let (_skiff_end, far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
            ],
        )
        .await;
        let mut lines = BufReader::new(far_reading).lines();
        heard_until(&mut lines, |frame| presence_of(frame, "16V6F4")).await;
        let first_at = tokio::time::Instant::now();

        skiff.start_here("16V6F4", saying("2026-11-28T18:00:02Z", "idle"), true);
        skiff.start_here("7ARV2T", json!({"session": "7ARV2T"}), true);
        let ticked = heard_until(&mut lines, |frame| presence_of(frame, "7ARV2T")).await;
        tokio::time::advance(paced::PACE / 2).await;
        skiff.start_here("16V6F4", saying("2026-11-28T18:00:05Z", "busy"), true);
        let moved = heard_until(&mut lines, |frame| presence_of(frame, "16V6F4")).await;
        let sent_at = tokio::time::Instant::now();
        skiff.start_here("16V6F4", saying("2026-11-28T18:00:30Z", "busy"), true);
        tokio::time::advance(paced::WORKER_REFRESH.saturating_sub(paced::PACE)).await;
        skiff.start_here("20KSI7", json!({"session": "20KSI7"}), true);
        let early = heard_until(&mut lines, |frame| presence_of(frame, "20KSI7")).await;
        let refreshed = heard_until(&mut lines, |frame| presence_of(frame, "16V6F4")).await;
        let gone_at = tokio::time::Instant::now();

        assert!(
            !ticked
                .iter()
                .chain(&early)
                .any(|frame| presence_of(frame, "16V6F4")),
            "a presence that only ticked went to a worker early: {ticked:?} {early:?}"
        );
        assert!(
            matches!(
                moved.last(),
                Some(Frame::Presence { body, .. })
                    if body["at"] == "2026-11-28T18:00:05Z" && body["state"] == "busy"
            ),
            "the move went with the latest `at`: {moved:?}"
        );
        assert!(
            sent_at >= first_at + paced::PACE && sent_at < first_at + paced::PACE * 2,
            "the move went on the pace, not with the held tick"
        );
        assert!(
            gone_at >= sent_at + paced::WORKER_REFRESH
                && gone_at < sent_at + paced::WORKER_REFRESH + paced::PACE,
            "the tick went ten minutes after the move"
        );
        assert!(
            matches!(
                refreshed.last(),
                Some(Frame::Presence { body, .. }) if body["at"] == "2026-11-28T18:00:30Z"
            ),
            "the latest `at` went: {refreshed:?}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_moved_lease_goes_within_the_pace() {
        // Proves a session whose leases moved goes again at once, within
        // the pace of its last send, though nothing in its body moved.
        let skiff = Memory::default();
        skiff.start_here("16V6F4", json!({"session": "16V6F4"}), true);
        let (_skiff_end, _far_writing, mut lines) = heard_first_presence_of(&skiff, "16V6F4").await;
        let sent_at = tokio::time::Instant::now();

        skiff.hold_here(
            "16V6F4",
            json!({"session": "16V6F4", "leases": [{"kind": "change", "subject": "a"}]}),
        );
        let heard = heard_until(&mut lines, |frame| presence_of(frame, "16V6F4")).await;
        let gone_at = tokio::time::Instant::now();

        assert!(gone_at < sent_at + paced::PACE, "it waited on the pace");
        assert!(
            matches!(
                heard.last(),
                Some(Frame::Presence { leases: Some(leases), .. }) if leases.len() == 1
            ),
            "the moved lease went: {heard:?}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_word_said_after_a_moved_lease_goes_within_the_pace() {
        // Proves the first word a session says once its moved leases went
        // goes at once, and the word after that on the pace. A lease taken
        // before its word is written, or read before a kept reading has
        // seen the word, goes with the word before; the new word must not
        // then wait ten seconds while the lease stands beside the old.
        let skiff = Memory::default();
        let step = |step: &str| json!({"session": "16V6F4", "step": step});
        skiff.start_here("16V6F4", step("reading"), true);
        let (_skiff_end, _far_writing, mut lines) = heard_first_presence_of(&skiff, "16V6F4").await;
        skiff.hold_here(
            "16V6F4",
            json!({"session": "16V6F4", "leases": [{"kind": "change", "subject": "a"}]}),
        );
        heard_until(&mut lines, |frame| presence_of(frame, "16V6F4")).await;
        let leased_at = tokio::time::Instant::now();

        skiff.start_here("16V6F4", step("editing"), true);
        let said = heard_until(&mut lines, |frame| presence_of(frame, "16V6F4")).await;
        let said_at = tokio::time::Instant::now();
        skiff.start_here("16V6F4", step("testing"), true);
        heard_until(&mut lines, |frame| presence_of(frame, "16V6F4")).await;
        let next_at = tokio::time::Instant::now();

        assert!(
            said_at < leased_at + paced::PACE,
            "the word after the lease waited on the pace"
        );
        assert!(
            matches!(said.last(), Some(Frame::Presence { body, .. }) if body["step"] == "editing"),
            "the word said after the lease went: {said:?}"
        );
        assert!(
            next_at >= said_at + paced::PACE,
            "the word after that went before its pace"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_moved_group_goes_within_the_pace() {
        // Proves a session that joined a group goes again at once, within
        // the pace of its last send, since far ends route messages by its
        // groups.
        let skiff = Memory::default();
        skiff.start_here("16V6F4", json!({"session": "16V6F4"}), true);
        let (_skiff_end, _far_writing, mut lines) = heard_first_presence_of(&skiff, "16V6F4").await;
        let sent_at = tokio::time::Instant::now();

        let grouped = json!({"session": "16V6F4", "groups": ["#harbour"]});
        skiff.start_here("16V6F4", grouped, true);
        let heard = heard_until(&mut lines, |frame| presence_of(frame, "16V6F4")).await;
        let gone_at = tokio::time::Instant::now();

        assert!(gone_at < sent_at + paced::PACE, "it waited on the pace");
        assert!(
            matches!(
                heard.last(),
                Some(Frame::Presence { body, .. }) if body["groups"] == json!(["#harbour"])
            ),
            "the moved group went: {heard:?}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_read_change_within_its_pace_goes_once_as_it_last_reads() {
        // Proves a change of a field a far end reads, ten seconds after the
        // session's last send, goes once, when the clock passes them, with
        // the latest body: two steps said in between go as the last.
        let skiff = Memory::default();
        let step = |step: &str| json!({"session": "16V6F4", "step": step});
        skiff.start_here("16V6F4", step("reading"), true);
        let (_skiff_end, _far_writing, mut lines) = heard_first_presence_of(&skiff, "16V6F4").await;
        let sent_at = tokio::time::Instant::now();

        skiff.start_here("16V6F4", step("editing"), true);
        skiff.start_here("16V6F4", step("testing"), true);
        skiff.start_here("20KSI7", json!({"session": "20KSI7"}), true);
        let early = heard_until(&mut lines, |frame| presence_of(frame, "20KSI7")).await;
        let held = heard_until(&mut lines, |frame| presence_of(frame, "16V6F4")).await;
        let gone_at = tokio::time::Instant::now();
        skiff.start_here("7ARV2T", json!({"session": "7ARV2T"}), true);
        let after = heard_until(&mut lines, |frame| presence_of(frame, "7ARV2T")).await;

        assert!(
            !early.iter().any(|frame| presence_of(frame, "16V6F4")),
            "a change went before its pace allowed: {early:?}"
        );
        assert!(
            gone_at >= sent_at + paced::PACE,
            "it went before ten seconds"
        );
        assert!(
            gone_at < sent_at + KEEP_EVERY,
            "it waited for a keep rather than its pace"
        );
        assert!(
            matches!(held.last(), Some(Frame::Presence { body, .. }) if body["step"] == "testing"),
            "the latest body went: {held:?}"
        );
        assert!(
            !after.iter().any(|frame| presence_of(frame, "16V6F4")),
            "it went more than once: {after:?}"
        );
    }

    /// What a home node, nobody's worker, starts each link it keeps with,
    /// its folders under `dir`: it tells the far end of the sessions
    /// living through its others.
    fn relaying(dir: &std::path::Path) -> Starting {
        Starting {
            node: dir.join("node.sock"),
            held: dir.join("held"),
            asking: None,
            steers: dir.join("steer"),
            parked: dir.join("parked"),
            health: None,
            sources: Some(facts::Sources::declaring(dir.join("home.json"))),
            measure: None,
            lender: None,
            gates: None,
            relays: true,
        }
    }

    /// Skiff, a home node, linked over a pipe with `far`, the store of
    /// `machine`, a `worker` or not, each end run as a node runs it:
    /// skiff's first.
    fn home_linked(
        skiff: &Memory,
        far: &Memory,
        machine: &'static str,
        worker: bool,
        dir: &std::path::Path,
    ) -> (
        tokio::task::JoinHandle<io::Result<Ending>>,
        tokio::task::JoinHandle<io::Result<()>>,
    ) {
        let (store, starting) = (skiff.clone(), relaying(dir));
        let (near, pipe) = tokio::io::duplex(1 << 16);
        let (reading, writing) = tokio::io::split(near);
        let skiff_end = tokio::spawn(async move {
            let connection = Connection {
                worker,
                ..connection(reading, writing)
            };
            run(store, &member("skiff"), connection, None, Some(starting)).await
        });
        (skiff_end, end(far, machine, pipe))
    }

    #[tokio::test]
    async fn a_workers_session_reaches_a_peers_through_the_home_node() {
        // Proves a worker linked only with the home node comes to hold a
        // session living on a peer linked only with that node as a
        // presence the mesh reads, so its harness takes a send to it, and
        // that what the worker's session then says to its address lands
        // on the peer. On 4 December a room's lane was refused a send to
        // a laptop's session, whose stub the room held all along.
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, kestrel, tern) = (Memory::default(), Memory::default(), Memory::default());
        kestrel.start_here(
            "kest01",
            json!({"session": "kest01", "addresses": ["K1K1K1"], "groups": []}),
            true,
        );
        tern.start_here(
            "tern01",
            json!({
                "session": "tern01",
                "addresses": ["T1T1T1"],
                "groups": ["#quest/q1"],
                "state": "idle",
            }),
            true,
        );
        let _to_kestrel = home_linked(&skiff, &kestrel, "kestrel", true, dir.path());
        let _to_tern = home_linked(&skiff, &tern, "tern", false, dir.path());
        let of = |store: &Memory, session: &str| {
            store
                .presences()
                .into_iter()
                .find(|presence| presence.session == session)
        };

        until(&kestrel, |store| of(store, "tern01").is_some()).await;
        let told = of(&kestrel, "tern01").expect("the peer's session, told");
        // The home node takes a worker's words only from a session it
        // holds a presence of through that worker.
        until(&skiff, |store| of(store, "kest01").is_some()).await;
        let id = recent(0, "K1K1K1", 1);
        kestrel.send_here(
            &id,
            json!({"id": id, "from": "K1K1K1", "to": ["@T1T1T1"], "text": "to a peer"}),
        );
        until(&tern, |store| store.message(&id).is_some()).await;

        assert!(
            stubs::read_by_the_mesh(&told.body),
            "the mesh reads the peer's session as nobody: {}",
            told.body
        );
    }

    #[tokio::test]
    async fn a_workers_session_reaches_another_workers_through_the_home_node() {
        // Proves a worker linked only with the home node comes to hold a
        // session living on another worker linked only with that node,
        // as a presence the mesh reads that names the machine it lives
        // on, and that what its own session then says to that address
        // lands on the other worker, and the answer back on it. On 4
        // December a seat on one room was refused each send to a seat on
        // another: the home node told neither room of the other's.
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, kestrel, wren) = (Memory::default(), Memory::default(), Memory::default());
        kestrel.start_here(
            "kest01",
            json!({"session": "kest01", "addresses": ["K1K1K1"], "groups": []}),
            true,
        );
        wren.start_here(
            "wren01",
            json!({"session": "wren01", "addresses": ["W1W1W1"], "groups": []}),
            true,
        );
        let _to_kestrel = home_linked(&skiff, &kestrel, "kestrel", true, dir.path());
        let _to_wren = home_linked(&skiff, &wren, "wren", true, dir.path());
        let of = |store: &Memory, session: &str| {
            store
                .presences()
                .into_iter()
                .find(|presence| presence.session == session)
        };

        until(&kestrel, |store| of(store, "wren01").is_some()).await;
        until(&wren, |store| of(store, "kest01").is_some()).await;
        let told = of(&kestrel, "wren01").expect("the other worker's session, told");
        let asked = recent(0, "K1K1K1", 1);
        kestrel.send_here(
            &asked,
            json!({"id": asked, "from": "K1K1K1", "to": ["@W1W1W1"], "text": "to a room"}),
        );
        until(&wren, |store| store.message(&asked).is_some()).await;
        let answered = recent(0, "W1W1W1", 2);
        wren.send_here(
            &answered,
            json!({
                "id": answered,
                "from": "W1W1W1",
                "to": ["@K1K1K1"],
                "re": asked,
                "text": "and back",
            }),
        );
        until(&kestrel, |store| store.message(&answered).is_some()).await;

        // Our round on it (F4, F12, F22): each word is kept at home as
        // its worker's, judged there as any is, and the stub names the
        // address the send went to.
        for (id, worker) in [(&asked, "kestrel"), (&answered, "wren")] {
            let kept = skiff.message(id).expect("kept at home");
            assert_eq!(
                kept["worker"].as_str(),
                Some(worker),
                "a word between workers isn't kept at home as its worker's: {kept}"
            );
        }
        assert_eq!(
            told.body["addresses"],
            json!(["W1W1W1"]),
            "the stub doesn't carry the session's address: {}",
            told.body
        );
        assert!(
            stubs::read_by_the_mesh(&told.body),
            "the mesh reads the other worker's session as nobody: {}",
            told.body
        );
        assert_eq!(
            told.body[stubs::RELAYED_FROM],
            "wren",
            "it says which machine the session lives on: {}",
            told.body
        );
    }

    #[tokio::test]
    async fn a_home_end_counts_what_it_sends_a_worker_for_another_worker() {
        // Proves a home machine's links say what of their bytes went
        // between two workers: skiff tells kestrel, a worker, of a
        // session living on wren, another worker, and of one living on
        // tern, a peer, and sends it a message said on wren; only the
        // other worker's session and its message count as between
        // workers, and nothing skiff sends the peer does.
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, kestrel, wren, tern) = (
            Memory::default(),
            Memory::default(),
            Memory::default(),
            Memory::default(),
        );
        kestrel.start_here(
            "kest01",
            json!({"session": "kest01", "addresses": ["K1K1K1"], "groups": []}),
            true,
        );
        wren.start_here(
            "wren01",
            json!({"session": "wren01", "addresses": ["W1W1W1"], "groups": []}),
            true,
        );
        tern.start_here(
            "tern01",
            json!({"session": "tern01", "addresses": ["T1T1T1"], "groups": []}),
            true,
        );
        let (to_kestrel, kestrel_end) = home_linked(&skiff, &kestrel, "kestrel", true, dir.path());
        let _to_wren = home_linked(&skiff, &wren, "wren", true, dir.path());
        let (to_tern, tern_end) = home_linked(&skiff, &tern, "tern", false, dir.path());
        let holds = |store: &Memory, session: &str| {
            store
                .presences()
                .iter()
                .any(|presence| presence.session == session)
        };
        until(&kestrel, |store| {
            holds(store, "wren01") && holds(store, "tern01")
        })
        .await;
        until(&tern, |store| {
            holds(store, "wren01") && holds(store, "kest01")
        })
        .await;
        let said = recent(0, "W1W1W1", 1);
        wren.send_here(
            &said,
            json!({"id": said, "from": "W1W1W1", "to": ["@K1K1K1"], "text": "to a room"}),
        );
        until(&kestrel, |store| store.message(&said).is_some()).await;
        // What moves of the other worker's session goes between
        // workers as its stub did: its fence, which a link sends as
        // soon as it moves.
        wren.start_here(
            "wren01",
            json!({
                "session": "wren01",
                "addresses": ["W1W1W1"],
                "groups": [],
                "fence": "strict",
            }),
            true,
        );
        until(&kestrel, |store| {
            store
                .presences()
                .iter()
                .any(|presence| presence.session == "wren01" && presence.body["fence"] == "strict")
        })
        .await;

        kestrel_end.abort();
        tern_end.abort();
        for ended in [to_kestrel, to_tern] {
            let _ended = tokio::time::timeout(PATIENCE, ended)
                .await
                .expect("skiff's end ends");
        }
        let kept = |machine: &str| {
            let kept = skiff.tally(machine).expect("the link kept a tally");
            serde_json::to_value(&kept).expect("a tally writes")
        };
        let bytes = |count: &Value| count["bytes"].as_u64().unwrap_or_default();
        let to_kestrel = kept("kestrel");
        assert!(
            bytes(&to_kestrel["between"]["Presence"]) > 0,
            "the other worker's session counts as between workers: {to_kestrel}"
        );
        assert!(
            bytes(&to_kestrel["between"]["Presence"]) < bytes(&to_kestrel["passed"]["Presence"]),
            "and the peer's session, passed on too, does not: {to_kestrel}"
        );
        assert_eq!(
            to_kestrel["between"]["Message"]["frames"], 1,
            "the message said on the other worker counts as between workers: {to_kestrel}"
        );
        assert!(
            bytes(&to_kestrel["between"]["Patch"]) > 0,
            "what moved of that session counts with it: {to_kestrel}"
        );
        let to_tern = kept("tern");
        assert!(
            bytes(&to_tern["passed"]["Presence"]) > 0 && to_tern.get("between").is_none(),
            "what goes to a peer is passed on, and never between workers: {to_tern}"
        );
        assert!(
            to_kestrel["worker"] == true && to_tern.get("worker").is_none(),
            "only a worker's link says it counted: {to_kestrel} {to_tern}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_home_end_counts_a_session_between_workers_only_while_a_worker_has_it() {
        // Proves what moves of a session counts as between workers by
        // whose the session is as each change goes, not whose it was
        // first: skiff tells kestrel, a worker, of a session living on
        // wren, another worker, which then stands as tern's, a peer's,
        // as wren's once more, and at last as skiff's own, its fence
        // moving each time. Only the fence that moved while a worker
        // had it, and its coming back to one, count. Round
        // judge-20261205T045916367-000050 (F2) found nothing that
        // followed a session past its first presence. A link says
        // whose a session has become only as it next looks over what
        // it holds, ten seconds on, so the clock here is the test's.
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, kestrel) = (Memory::default(), Memory::default());
        skiff.mark_worker("wren", true);
        let body = |fence: &str| json!({"session": "wren01", "addresses": ["W1W1W1"], "groups": [], "fence": fence});
        let told = |fence: &'static str, from: Option<&'static str>| {
            until(&kestrel, move |store| {
                store.presences().iter().any(|presence| {
                    presence.session == "wren01"
                        && presence.body["fence"] == fence
                        && presence
                            .body
                            .get(stubs::RELAYED_FROM)
                            .and_then(Value::as_str)
                            == from
                })
            })
        };
        skiff.start_elsewhere("wren01", "wren", body("none"));
        let (to_kestrel, kestrel_end) = home_linked(&skiff, &kestrel, "kestrel", true, dir.path());
        told("none", Some("wren")).await;
        skiff.start_elsewhere("wren01", "wren", body("strict"));
        told("strict", Some("wren")).await;
        // To a peer, and a fence moved while the peer has it.
        skiff.start_elsewhere("wren01", "tern", body("strict"));
        told("strict", Some("tern")).await;
        skiff.start_elsewhere("wren01", "tern", body("none"));
        told("none", Some("tern")).await;
        // Back to the worker, then skiff's own, and a fence moved then.
        skiff.start_elsewhere("wren01", "wren", body("none"));
        told("none", Some("wren")).await;
        skiff.start_here("wren01", body("none"), true);
        told("none", None).await;
        skiff.start_here("wren01", body("strict"), true);
        told("strict", None).await;

        kestrel_end.abort();
        let _ended = tokio::time::timeout(PATIENCE, to_kestrel)
            .await
            .expect("skiff's end ends");
        let kept = skiff.tally("kestrel").expect("the link kept a tally");
        let kept = serde_json::to_value(&kept).expect("a tally writes");
        let frames = |counts: &Value| {
            ["Presence", "Patch"]
                .map(|kind| counts[kind]["frames"].as_u64().unwrap_or_default())
                .iter()
                .sum::<u64>()
        };
        assert_eq!(
            (frames(&kept["kinds"]), frames(&kept["between"])),
            (7, 3),
            "of the seven times the session was told, three were of a worker's: {kept}"
        );
    }

    #[tokio::test]
    async fn a_home_end_counts_as_between_workers_only_what_another_worker_wrote() {
        // Proves, frame by frame, what a home machine's link to a
        // worker counts as sent between workers. Skiff tells kestrel,
        // a worker, of two sessions living on wren, another worker,
        // and two on tern, a peer; one of each then moves its fence
        // and the other ends; and skiff sends kestrel a message said
        // on wren and one said on kestrel itself. All of it is passed
        // on, and only wren's half counts as between workers: nothing
        // of a peer's, and nothing kestrel is sent of its own.
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        skiff.mark_worker("wren", true);
        let living = |session: &str, fence: &str| json!({"session": session, "addresses": [], "groups": [], "fence": fence});
        let sessions = [
            ("wren01", "wren"),
            ("wren02", "wren"),
            ("tern01", "tern"),
            ("tern02", "tern"),
        ];
        for (session, machine) in sessions {
            skiff
                .put_presence(session, machine, &living(session, "none"))
                .expect("the session kept");
        }
        let (skiff_end, far_reading, mut far_writing) = home_over(skiff.clone(), true, dir.path());
        says(
            &mut far_writing,
            &[
                // Taking patches, as a node does, so what moves of a
                // session goes as a patch.
                Frame::Hello(patching("kestrel")),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
            ],
        )
        .await;
        let mut lines = BufReader::new(far_reading).lines();
        // Every frame up to the last of `wanted` that `named` names.
        let heard_all =
            async |lines: &mut FarLines, wanted: &[&str], named: fn(&Frame) -> Option<&str>| {
                let left = std::cell::RefCell::new(wanted.to_vec());
                heard_until(lines, |frame| {
                    if let Some(name) = named(frame) {
                        left.borrow_mut().retain(|wanted| *wanted != name);
                    }
                    left.borrow().is_empty()
                })
                .await
            };
        heard_all(
            &mut lines,
            &["wren01", "wren02", "tern01", "tern02"],
            |frame| match frame {
                Frame::Presence { session, .. } => Some(session),
                _ => None,
            },
        )
        .await;

        for (session, machine) in [("wren01", "wren"), ("tern01", "tern")] {
            skiff
                .put_presence(session, machine, &living(session, "strict"))
                .expect("its fence moved");
        }
        heard_all(&mut lines, &["wren01", "tern01"], |frame| match frame {
            Frame::Patch { session, .. } => Some(session),
            _ => None,
        })
        .await;
        for (session, machine) in [("wren02", "wren"), ("tern02", "tern")] {
            skiff
                .remove_presence(session, machine)
                .expect("the session gone");
        }
        heard_all(&mut lines, &["wren02", "tern02"], |frame| match frame {
            Frame::Ended { session } => Some(session),
            _ => None,
        })
        .await;
        let said_on = [recent(0, "W1W1W1", 0), recent(0, "K1K1K1", 1)];
        for (id, worker) in said_on.iter().zip(["wren", "kestrel"]) {
            skiff.send_here(id, json!({"id": id, "text": "a word", "worker": worker}));
        }
        for id in &said_on {
            heard_until(&mut lines, |frame| message_of(frame, id)).await;
        }

        drop((lines, far_writing));
        let _ended = tokio::time::timeout(PATIENCE, skiff_end)
            .await
            .expect("skiff's end ends");
        let kept = skiff.tally("kestrel").expect("the link kept a tally");
        let tally = serde_json::to_value(&kept).expect("a tally writes");
        for (kind, passed, between) in [
            ("Presence", 4, 2),
            ("Patch", 2, 1),
            ("Ended", 2, 1),
            ("Message", 2, 1),
        ] {
            assert_eq!(
                (
                    &tally["passed"][kind]["frames"],
                    &tally["between"][kind]["frames"]
                ),
                (&json!(passed), &json!(between)),
                "of the {kind} frames passed on, only the other worker's count as between \
                 workers: {tally}"
            );
        }
    }

    /// Skiff's end of a link as a home node keeps it, which tells the far
    /// end, a `worker` or not, of the sessions living through its others.
    fn home_over(
        store: Memory,
        worker: bool,
        dir: &std::path::Path,
    ) -> (
        tokio::task::JoinHandle<io::Result<Ending>>,
        ReadHalf<DuplexStream>,
        WriteHalf<DuplexStream>,
    ) {
        let starting = relaying(dir);
        let (near, far) = tokio::io::duplex(1 << 16);
        let (reading, writing) = tokio::io::split(near);
        let skiff_end = tokio::spawn(async move {
            let connection = Connection {
                worker,
                ..connection(reading, writing)
            };
            run(store, &realm("skiff"), connection, None, Some(starting)).await
        });
        let (far_reading, far_writing) = tokio::io::split(far);
        (skiff_end, far_reading, far_writing)
    }

    #[tokio::test]
    async fn a_home_end_tells_a_peer_of_a_workers_session_until_it_ends() {
        // Proves a home node's link to a peer carries a stub of a session
        // living on a worker, cut to who it is and holding no lease, and
        // none of one living on another peer; and that the stub ends as
        // its session does.
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        skiff.mark_worker("wren", true);
        let lane = json!({
            "session": "wren01",
            "addresses": ["W1W1W1"],
            "groups": ["#quest/q1"],
            "prompt": "what it was asked",
            "title": "a lane",
        });
        skiff
            .put_presence("wren01", "wren", &lane)
            .expect("wren's session kept");
        let peer = json!({"session": "tern01", "addresses": ["T1T1T1"]});
        skiff
            .put_presence("tern01", "tern", &peer)
            .expect("tern's session kept");
        let (_skiff_end, far_reading, mut far_writing) =
            home_over(skiff.clone(), false, dir.path());
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("kestrel").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
            ],
        )
        .await;
        let mut lines = BufReader::new(far_reading).lines();

        let mut heard = heard_until(&mut lines, |frame| presence_of(frame, "wren01")).await;
        let Some(Frame::Presence { body, leases, .. }) = heard.last() else {
            panic!("no stub: {heard:?}");
        };
        assert_eq!(
            *body,
            json!({
                "session": "wren01",
                "addresses": ["W1W1W1"],
                "groups": [],
                "relayedFrom": "wren",
                "title": "a lane",
            }),
            "the stub says who it is and nothing else"
        );
        assert_eq!(leases.as_deref(), Some(&[][..]), "and holds no lease");
        skiff
            .remove_presence("wren01", "wren")
            .expect("wren's session gone");
        heard.extend(
            heard_until(
                &mut lines,
                |frame| matches!(frame, Frame::Ended { session } if session == "wren01"),
            )
            .await,
        );
        assert!(
            !heard.iter().any(|frame| presence_of(frame, "tern01")),
            "a peer hears nothing of another peer's: {heard:?}"
        );
    }

    #[tokio::test]
    async fn a_worker_tells_of_no_session_as_relayed_from_another_machine() {
        // Proves only a home node tells of another machine's session: a
        // worker's presence marked as relayed is dropped, though it names
        // no machine, while its own is kept.
        let skiff = Memory::default();
        let (_skiff_end, _far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                Frame::Presence {
                    session: "relay1".to_owned(),
                    body: json!({"session": "relay1", "relayedFrom": "osprey"}),
                    leases: None,
                    held: None,
                    started_by: None,
                },
                present("own001"),
            ],
        )
        .await;

        let kept = |store: &Memory, session: &str| {
            store
                .presences()
                .iter()
                .any(|presence| presence.session == session)
        };
        until(&skiff, |store| kept(store, "own001")).await;
        assert!(
            !kept(&skiff, "relay1"),
            "a worker's word of a session relayed from elsewhere isn't taken"
        );
    }

    // A stub says no `at`. One told with it was kept with it: a number,
    // as a node of an older build copies one, or a time as a harness
    // writes it, with which a stub that says an address reads at the
    // node it lands on as a session of the relaying machine.
    #[tokio::test]
    async fn a_stub_told_with_a_time_is_kept_without_one() {
        let skiff = Memory::default();
        let (_skiff_end, _far_reading, mut far_writing) =
            skiff_over(skiff.clone(), |connection| connection, None);
        let told = |session: &str, body: Value| Frame::Presence {
            session: session.to_owned(),
            body,
            leases: Some(Vec::new()),
            held: None,
            started_by: None,
        };
        let stub = |session: &str, addresses: &[&str], at: Value| {
            json!({
                "session": session, "addresses": addresses, "groups": [],
                "relayedFrom": "tern", "at": at,
            })
        };
        let written = json!("2026-12-05T02:00:00Z");
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("kestrel").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                told("tern01", stub("tern01", &[], json!(1))),
                told("tern02", stub("tern02", &["T2T2T2"], written.clone())),
                told("kes001", json!({"session": "kes001", "at": 2})),
            ],
        )
        .await;
        until(&skiff, |store| lives_on(store, "kes001", "kestrel")).await;

        let held = |session: &str| {
            let presences = skiff.presences();
            let held = presences.iter().find(|held| held.session == session);
            held.map_or_else(|| panic!("{session} isn't kept"), Clone::clone)
        };
        for session in ["tern01", "tern02"] {
            let stub = held(session).body;
            assert_eq!(stub["relayedFrom"], "tern", "the stub is kept: {stub}");
            assert_eq!(stub.get("at"), None, "and says no time: {stub}");
        }
        assert_eq!(
            held("kes001").body["at"],
            2,
            "a machine's own word of its session keeps its time"
        );
        // What the time would have made of the stub that says an address.
        let stub = held("tern02");
        assert!(
            mesh::session(&stub, "skiff").is_none(),
            "a stub reads as a session here"
        );
        let mut timed = stub;
        Arc::make_mut(&mut timed.body)["at"] = written;
        assert_eq!(
            mesh::session(&timed, "skiff").map(|session| session.machine),
            Some("kestrel".to_owned()),
            "kept with its time, it would read as a session of the machine that relayed it"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn an_end_and_a_new_session_go_at_once() {
        // Proves a new session and one that ended go within the pace of
        // a presence just sent, without the clock moving on.
        let skiff = Memory::default();
        skiff.start_here("16V6F4", json!({"session": "16V6F4"}), true);
        let (_skiff_end, _far_writing, mut lines) = heard_first_presence_of(&skiff, "16V6F4").await;
        let sent_at = tokio::time::Instant::now();

        skiff.start_here("20KSI7", json!({"session": "20KSI7"}), true);
        heard_until(&mut lines, |frame| presence_of(frame, "20KSI7")).await;
        skiff.start_here("16V6F4", json!({"session": "16V6F4"}), false);
        heard_until(
            &mut lines,
            |frame| matches!(frame, Frame::Ended { session } if session == "16V6F4"),
        )
        .await;

        assert!(
            tokio::time::Instant::now() < sent_at + paced::PACE,
            "a new session or an end waited on the pace"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn an_end_sends_first_the_body_the_pace_held() {
        // Proves a session that ends while the pace holds its last change
        // sends that body before its end, so the far end's gone record
        // keeps the step it last read rather than the one before.
        let skiff = Memory::default();
        skiff.start_here("16V6F4", json!({"session": "16V6F4", "step": "a"}), true);
        let (_skiff_end, _far_writing, mut lines) = heard_first_presence_of(&skiff, "16V6F4").await;
        skiff.start_here("16V6F4", json!({"session": "16V6F4", "step": "b"}), true);
        skiff.start_here("16V6F4", json!({"session": "16V6F4", "step": "b"}), false);
        let heard = heard_until(
            &mut lines,
            |frame| matches!(frame, Frame::Ended { session } if session == "16V6F4"),
        )
        .await;

        assert!(
            matches!(
                heard.iter().rev().nth(1),
                Some(Frame::Presence { session, body, .. })
                    if session == "16V6F4" && body["step"] == "b"
            ),
            "the held body didn't go before the end: {heard:?}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn an_end_sends_a_worker_only_the_cut_it_reads() {
        // Proves a session a worker hears as a stub that ends, changed
        // only in what the stub cuts away, goes to that worker as its
        // end alone, not as its whole body before the end.
        let skiff = Memory::default();
        let far = |doing: &str| json!({"session": "far", "groups": ["#quest/z"], "doing": doing});
        skiff.start_here("far", far("other work"), true);
        let (_skiff_end, far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
            ],
        )
        .await;
        let mut lines = BufReader::new(far_reading).lines();
        let first = heard_until(&mut lines, |frame| presence_of(frame, "far")).await;
        assert!(
            matches!(first.last(), Some(Frame::Presence { body, .. }) if body.get("doing").is_none()),
            "the worker heard the session as a stub first: {first:?}"
        );
        skiff.start_here("far", far("more work"), true);
        skiff.start_here("far", far("more work"), false);
        let heard = heard_until(
            &mut lines,
            |frame| matches!(frame, Frame::Ended { session } if session == "far"),
        )
        .await;

        assert!(
            !heard.iter().any(
                |frame| matches!(frame, Frame::Presence { body, .. } if body.get("doing").is_some())
            ),
            "the worker heard the whole body before the end: {heard:?}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn an_end_sends_a_worker_the_stub_it_moved_to() {
        // Proves a session a worker hears as a stub, whose stub moves just
        // before it ends, goes to that worker as the moved stub, cut as
        // the worker reads it, not as its whole body.
        let skiff = Memory::default();
        let far = |title: &str| json!({"session": "far", "groups": ["#quest/z"], "title": title, "doing": "work"});
        skiff.start_here("far", far("Harbour"), true);
        let (_skiff_end, far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
            ],
        )
        .await;
        let mut lines = BufReader::new(far_reading).lines();
        heard_until(&mut lines, |frame| presence_of(frame, "far")).await;
        skiff.start_here("far", far("Quay"), true);
        skiff.start_here("far", far("Quay"), false);
        let heard = heard_until(
            &mut lines,
            |frame| matches!(frame, Frame::Ended { session } if session == "far"),
        )
        .await;

        let presences: Vec<&Value> = heard
            .iter()
            .filter_map(|frame| match frame {
                Frame::Presence { body, .. } => Some(body),
                _ => None,
            })
            .collect();
        assert!(
            presences.iter().any(|body| body["title"] == "Quay"),
            "the worker never heard the stub move: {heard:?}"
        );
        assert!(
            presences.iter().all(|body| body.get("doing").is_none()),
            "the worker heard the whole body before the end: {heard:?}"
        );
    }

    /// Whether `frame` is the message `id`.
    fn message_of(frame: &Frame, id: &str) -> bool {
        matches!(frame, Frame::Message { id: said, .. } if said == id)
    }

    /// A skiff, its end of a link, and what the far end writes and reads.
    type SkiffLinked = (
        Memory,
        tokio::task::JoinHandle<io::Result<Ending>>,
        WriteHalf<DuplexStream>,
        FarLines,
    );

    /// A skiff with a session of its own, which knows a session of osprey
    /// with the address 20KSI7, linked to kestrel, which has none.
    async fn skiff_knowing_osprey() -> SkiffLinked {
        let skiff = Memory::default();
        skiff.start_here("16V6F4", json!({"session": "16V6F4"}), true);
        skiff
            .put_presence(
                "osprey-1",
                "osprey",
                &json!({"session": "osprey-1", "addresses": ["20KSI7"]}),
            )
            .expect("a memory store puts");
        skiff
            .mark_linked("kestrel", now() - 60_000)
            .expect("a memory store marks");
        let (skiff_end, far_writing, lines) = heard_first_presence_of(&skiff, "16V6F4").await;
        (skiff, skiff_end, far_writing, lines)
    }

    #[tokio::test]
    async fn a_message_for_a_peer_elsewhere_waits_for_its_first_presence_there() {
        // Proves a message for a peer on another machine doesn't go to a
        // link whose far end lacks it, and goes once that peer's first
        // presence arrives over that link.
        let (skiff, _skiff_end, mut far_writing, mut lines) = skiff_knowing_osprey().await;
        let held = recent(0, "16V6F4", 0);
        said(&skiff, &held, "@20KSI7");
        let unknown = recent(0, "16V6F4", 1);
        said(&skiff, &unknown, "@CIJMZQ");
        let early = heard_until(&mut lines, |frame| message_of(frame, &unknown)).await;
        says(
            &mut far_writing,
            &[Frame::Presence {
                session: "kestrel-1".to_owned(),
                body: json!({"session": "kestrel-1", "addresses": ["20KSI7"]}),
                leases: None,
                held: None,
                started_by: None,
            }],
        )
        .await;
        heard_until(&mut lines, |frame| message_of(frame, &held)).await;

        assert!(
            !early.iter().any(|frame| message_of(frame, &held)),
            "a message for osprey's peer went to kestrel: {early:?}"
        );
    }

    #[tokio::test]
    async fn a_message_held_back_goes_once_a_far_session_takes_its_address() {
        // Proves a message held back goes, before the minute's judging,
        // once a session already there says again with the address it is
        // for, not only with a session's first presence.
        let (skiff, _skiff_end, mut far_writing, mut lines) = skiff_knowing_osprey().await;
        let kestrel = |addresses: Value| Frame::Presence {
            session: "kestrel-1".to_owned(),
            body: json!({"session": "kestrel-1", "addresses": addresses}),
            leases: None,
            held: None,
            started_by: None,
        };
        says(&mut far_writing, &[kestrel(json!(["7ARV2T"]))]).await;
        let held = recent(0, "16V6F4", 0);
        said(&skiff, &held, "@20KSI7");
        let unknown = recent(0, "16V6F4", 1);
        said(&skiff, &unknown, "@CIJMZQ");
        let early = heard_until(&mut lines, |frame| message_of(frame, &unknown)).await;
        says(&mut far_writing, &[kestrel(json!(["7ARV2T", "20KSI7"]))]).await;
        heard_until(&mut lines, |frame| message_of(frame, &held)).await;

        assert!(
            !early.iter().any(|frame| message_of(frame, &held)),
            "a message for osprey's peer went to kestrel: {early:?}"
        );
    }

    #[tokio::test]
    async fn a_reply_naming_a_message_held_back_goes_only_once_its_peer_is_there() {
        // Proves a reply from the far end that names a message held back
        // from it still has that message judged: it goes there once its
        // peer's presence comes, never with the reply alone.
        let (skiff, _skiff_end, mut far_writing, mut lines) = skiff_knowing_osprey().await;
        let held = recent(0, "16V6F4", 0);
        said(&skiff, &held, "@20KSI7");
        let judged = recent(0, "16V6F4", 1);
        said(&skiff, &judged, "@CIJMZQ");
        let mut early = heard_until(&mut lines, |frame| message_of(frame, &judged)).await;
        let reply = recent(0, "7ARV2T", 0);
        says(
            &mut far_writing,
            &[Frame::Message {
                id: reply.clone(),
                body: json!({"id": reply, "to": ["@16V6F4"], "re": held, "text": "seen"}),
            }],
        )
        .await;
        until(&skiff, |store| store.message(&reply).is_some()).await;
        let marker = recent(0, "16V6F4", 2);
        said(&skiff, &marker, "@CIJMZQ");
        early.extend(heard_until(&mut lines, |frame| message_of(frame, &marker)).await);
        says(
            &mut far_writing,
            &[Frame::Presence {
                session: "kestrel-1".to_owned(),
                body: json!({"session": "kestrel-1", "addresses": ["20KSI7"]}),
                leases: None,
                held: None,
                started_by: None,
            }],
        )
        .await;
        heard_until(&mut lines, |frame| message_of(frame, &held)).await;

        assert!(
            !early.iter().any(|frame| message_of(frame, &held)),
            "a reply sent kestrel a message for osprey's peer: {early:?}"
        );
    }

    #[tokio::test]
    async fn a_message_whose_addressing_cant_be_judged_goes_everywhere() {
        // Proves a message sent to no target a link can judge, or to none
        // at all, goes to a far end with no peer it names.
        let (skiff, _skiff_end, _far_writing, mut lines) = skiff_knowing_osprey().await;
        let unjudged = recent(0, "16V6F4", 0);
        skiff.send_here(
            &unjudged,
            json!({"id": unjudged, "to": ["@20KSI7", "person"], "text": "who"}),
        );
        let unnamed = recent(0, "16V6F4", 1);
        skiff.send_here(&unnamed, json!({"id": unnamed, "text": "no one named"}));

        heard_until(&mut lines, |frame| message_of(frame, &unjudged)).await;
        heard_until(&mut lines, |frame| message_of(frame, &unnamed)).await;
    }

    #[tokio::test]
    async fn a_message_held_back_stays_in_reach_of_the_next_link() {
        // Proves a message held back from a link that drops stays within
        // the next link's reach, though older than the last word heard,
        // and goes there once its peer's first presence arrives, not with
        // the catch-up its Have asks.
        let (skiff, skiff_end, far_writing, mut lines) = skiff_knowing_osprey().await;
        let held = recent(180_000, "16V6F4", 0);
        said(&skiff, &held, "@20KSI7");
        let marker = recent(0, "16V6F4", 1);
        said(&skiff, &marker, "@CIJMZQ");
        let first = heard_until(&mut lines, |frame| message_of(frame, &marker)).await;
        drop((far_writing, lines));
        let _ = skiff_end.await;

        let (_again, mut far_writing, mut lines) = heard_first_presence_of(&skiff, "16V6F4").await;
        let later = recent(0, "16V6F4", 2);
        said(&skiff, &later, "@CIJMZQ");
        let early = heard_until(&mut lines, |frame| message_of(frame, &later)).await;
        says(
            &mut far_writing,
            &[Frame::Presence {
                session: "kestrel-1".to_owned(),
                body: json!({"session": "kestrel-1", "addresses": ["20KSI7"]}),
                leases: None,
                held: None,
                started_by: None,
            }],
        )
        .await;
        heard_until(&mut lines, |frame| message_of(frame, &held)).await;

        assert!(
            !first
                .iter()
                .chain(&early)
                .any(|frame| message_of(frame, &held)),
            "the message went before its peer's presence: {first:?} {early:?}"
        );
    }

    #[tokio::test]
    async fn a_message_held_back_leaves_the_mark_at_the_last_word_heard() {
        // Proves a message held back for good, its peer living on another
        // machine, doesn't pull the link's mark back to when it was sent,
        // so the link never reads as down since then.
        let (skiff, skiff_end, far_writing, mut lines) = skiff_knowing_osprey().await;
        let held = recent(1_800_000, "16V6F4", 0);
        said(&skiff, &held, "@20KSI7");
        let marker = recent(0, "16V6F4", 1);
        said(&skiff, &marker, "@CIJMZQ");
        let heard = heard_until(&mut lines, |frame| message_of(frame, &marker)).await;
        drop((far_writing, lines));
        let _ = skiff_end.await;

        assert!(
            !heard.iter().any(|frame| message_of(frame, &held)),
            "the message is held back: {heard:?}"
        );
        let mark = skiff.linked_until("kestrel").expect("the link is marked");
        assert!(
            mark > now() - 600_000,
            "the mark stays at the last word heard, not half an hour back: {mark}"
        );
    }

    #[tokio::test]
    async fn a_message_held_back_past_the_hour_is_kept_no_more() {
        // Proves a message held back that was sent over an hour ago is let
        // go as the link keeps what it holds, so a worker's link, which
        // holds back nearly every message, keeps an hour's, not a week's,
        // while one held within the hour stays kept for the next link.
        let (skiff, skiff_end, far_writing, mut lines) = skiff_knowing_osprey().await;
        let old = recent(2 * 3_600_000, "16V6F4", 0);
        said(&skiff, &old, "@20KSI7");
        let held = recent(1_800_000, "16V6F4", 1);
        said(&skiff, &held, "@20KSI7");
        let marker = recent(0, "16V6F4", 2);
        said(&skiff, &marker, "@CIJMZQ");
        let heard = heard_until(&mut lines, |frame| message_of(frame, &marker)).await;
        drop((far_writing, lines));
        let _ = skiff_end.await;

        assert!(
            !heard
                .iter()
                .any(|frame| message_of(frame, &old) || message_of(frame, &held)),
            "both are held back: {heard:?}"
        );
        let kept = skiff.held_back("kestrel", 0);
        assert!(
            kept.contains(&held) && !kept.contains(&old),
            "only the one within the hour is kept: {kept:?}"
        );
    }

    #[tokio::test]
    async fn a_redial_judges_again_what_was_held_back_and_resends_nothing_else() {
        // Proves a link dialled again judges the messages the last one held
        // back, however long ago they were sent, sending each once its
        // peer's first presence comes, and resends nothing else the far
        // end's Have leaves out from before the last word heard.
        let (skiff, skiff_end, far_writing, mut lines) = skiff_knowing_osprey().await;
        let held = recent(1_800_000, "16V6F4", 0);
        said(&skiff, &held, "@20KSI7");
        let usable = recent(1_800_000, "16V6F4", 1);
        said(&skiff, &usable, "@CIJMZQ");
        heard_until(&mut lines, |frame| message_of(frame, &usable)).await;
        drop((far_writing, lines));
        let _ = skiff_end.await;

        let (_again, mut far_writing, mut lines) = heard_first_presence_of(&skiff, "16V6F4").await;
        let later = recent(0, "16V6F4", 2);
        said(&skiff, &later, "@CIJMZQ");
        let early = heard_until(&mut lines, |frame| message_of(frame, &later)).await;
        says(
            &mut far_writing,
            &[Frame::Presence {
                session: "kestrel-1".to_owned(),
                body: json!({"session": "kestrel-1", "addresses": ["20KSI7"]}),
                leases: None,
                held: None,
                started_by: None,
            }],
        )
        .await;
        let after = heard_until(&mut lines, |frame| message_of(frame, &held)).await;

        assert!(
            !early.iter().any(|frame| message_of(frame, &held)),
            "the held message waits for its peer: {early:?}"
        );
        assert!(
            !early
                .iter()
                .chain(&after)
                .any(|frame| message_of(frame, &usable)),
            "and the one sent before isn't sent again: {early:?} {after:?}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_minute_judges_again_what_the_last_link_held_back() {
        // Proves a message the last link held back, sent before this
        // link's reach, is judged again with the minute's catch-up, not
        // only as the Have is answered or a presence there moves: once
        // its peer's machine has been out of reach ten minutes it goes
        // where it may be carried on, though nothing of kestrel's moved.
        let (skiff, skiff_end, far_writing, mut lines) = skiff_knowing_osprey().await;
        let held = recent(180_000, "16V6F4", 0);
        said(&skiff, &held, "@20KSI7");
        let marker = recent(0, "16V6F4", 1);
        said(&skiff, &marker, "@CIJMZQ");
        heard_until(&mut lines, |frame| message_of(frame, &marker)).await;
        drop((far_writing, lines));
        let _ = skiff_end.await;

        let (_again, _far_writing, mut lines) = heard_first_presence_of(&skiff, "16V6F4").await;
        let later = recent(0, "16V6F4", 2);
        said(&skiff, &later, "@CIJMZQ");
        let mut early = heard_until(&mut lines, |frame| message_of(frame, &later)).await;
        // A minute while osprey still counts judges it and holds it back
        // again; the minute says skiff's machine once it has caught up.
        tokio::time::advance(KEEP_EVERY).await;
        early.extend(heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await);
        let gone_since = now() - usable::UNREACHED_STILL_COUNTS;
        store::out_of_reach(&skiff, "osprey", gone_since, None);
        tokio::time::advance(KEEP_EVERY).await;
        heard_until(&mut lines, |frame| message_of(frame, &held)).await;

        assert!(
            !early.iter().any(|frame| message_of(frame, &held)),
            "the message waits while its peer's machine counts: {early:?}"
        );
    }

    #[tokio::test]
    async fn a_message_let_go_is_kept_until_a_have_says_the_far_end_holds_it() {
        // Proves a message held back, then let go as its peer's presence
        // comes, is still judged again by the next link, though sent long
        // before the last word heard, since the link that sent it dropped
        // and the far end's Have doesn't list it, even beside a later hold
        // the record keeps, and though it was sent over an hour ago; and
        // that a Have listing it takes it off what is kept.
        let (skiff, skiff_end, mut far_writing, mut lines) = skiff_knowing_osprey().await;
        skiff
            .put_presence(
                "tern-1",
                "tern",
                &json!({"session": "tern-1", "addresses": ["2AF2DH"]}),
            )
            .expect("a memory store puts");
        let kestrel = Frame::Presence {
            session: "kestrel-1".to_owned(),
            body: json!({"session": "kestrel-1", "addresses": ["20KSI7"]}),
            leases: None,
            held: None,
            started_by: None,
        };
        let held = recent(5_400_000, "16V6F4", 0);
        said(&skiff, &held, "@20KSI7");
        let marker = recent(0, "16V6F4", 1);
        said(&skiff, &marker, "@CIJMZQ");
        heard_until(&mut lines, |frame| message_of(frame, &marker)).await;
        says(&mut far_writing, std::slice::from_ref(&kestrel)).await;
        heard_until(&mut lines, |frame| message_of(frame, &held)).await;
        let for_tern = recent(0, "16V6F4", 2);
        said(&skiff, &for_tern, "@2AF2DH");
        let rewritten = recent(0, "16V6F4", 3);
        said(&skiff, &rewritten, "@CIJMZQ");
        heard_until(&mut lines, |frame| message_of(frame, &rewritten)).await;
        drop((far_writing, lines));
        let _ = skiff_end.await;
        let kept = skiff.held_back("kestrel", 0);
        assert!(
            kept.contains(&for_tern) && kept.contains(&held),
            "the link's end keeps the later hold and the one let go: {kept:?}"
        );

        let linked = |have: Vec<String>, last: Option<Frame>| {
            let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), |c| c, None);
            async move {
                let greeting = [
                    Frame::Hello(realm("kestrel").hello()),
                    Frame::Have {
                        messages: have,
                        living: Some(Vec::new()),
                    },
                ];
                says(&mut far_writing, &greeting).await;
                says(&mut far_writing, last.as_slice()).await;
                (skiff_end, far_writing, BufReader::new(far_reading).lines())
            }
        };
        let (again, far_writing, mut lines) = linked(Vec::new(), Some(kestrel)).await;
        heard_until(&mut lines, |frame| message_of(frame, &held)).await;
        drop((far_writing, lines));
        let _ = again.await;
        assert!(
            skiff.held_back("kestrel", 0).contains(&held),
            "what the far end never said it holds stays kept"
        );

        let (held_now, far_writing, mut lines) = linked(vec![held.clone()], None).await;
        let after = recent(0, "16V6F4", 4);
        said(&skiff, &after, "@CIJMZQ");
        let heard = heard_until(&mut lines, |frame| message_of(frame, &after)).await;
        drop((far_writing, lines));
        let _ = held_now.await;
        assert!(
            !heard.iter().any(|frame| message_of(frame, &held)),
            "a message the far end holds isn't sent again: {heard:?}"
        );
        assert!(
            !skiff.held_back("kestrel", 0).contains(&held),
            "and is kept no more once its Have lists it"
        );
    }

    #[tokio::test]
    async fn a_have_gets_no_message_held_back() {
        // Proves a message held back from a link stays held back when the
        // far end's Have doesn't list it, since no peer it is for lives
        // there, and goes once one does.
        let (skiff, _skiff_end, mut far_writing, mut lines) = skiff_knowing_osprey().await;
        let held = recent(0, "16V6F4", 0);
        said(&skiff, &held, "@20KSI7");
        let unknown = recent(0, "16V6F4", 1);
        said(&skiff, &unknown, "@CIJMZQ");
        let early = heard_until(&mut lines, |frame| message_of(frame, &unknown)).await;
        // Only the Have's catch-up sends a message no watch told of, so
        // hearing it shows the catch-up passed over the one held back.
        let missed = recent(0, "16V6F4", 2);
        skiff.miss(
            &missed,
            json!({"id": missed, "to": ["@CIJMZQ"], "text": "missed"}),
        );
        says(
            &mut far_writing,
            &[Frame::Have {
                messages: vec![unknown.clone()],
                living: Some(Vec::new()),
            }],
        )
        .await;
        let asked = heard_until(&mut lines, |frame| message_of(frame, &missed)).await;
        says(
            &mut far_writing,
            &[Frame::Presence {
                session: "kestrel-1".to_owned(),
                body: json!({"session": "kestrel-1", "addresses": ["20KSI7"]}),
                leases: None,
                held: None,
                started_by: None,
            }],
        )
        .await;
        heard_until(&mut lines, |frame| message_of(frame, &held)).await;

        assert!(
            !early
                .iter()
                .chain(&asked)
                .any(|frame| message_of(frame, &held)),
            "the message went before its peer's presence: {early:?} {asked:?}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_message_no_watch_told_of_crosses_at_the_next_keep() {
        let skiff = Memory::default();
        let kestrel = Memory::default();
        apart_since(&skiff, &kestrel, 60_000);
        let _link = linked(&skiff, &kestrel, 1 << 16);
        let heard = recent(0, "WCJQSG", 0);
        said(&skiff, &heard, "@20KSI7");
        until(&kestrel, |store| store.message(&heard).is_some()).await;

        let missed = recent(0, "E1EV6B", 0);
        let body = json!({"id": missed, "to": ["@CIJMZQ"], "text": "missed"});
        skiff.miss(&missed, body);
        let mut changes = kestrel.changes().expect("a memory store tells its changes");
        let waited = tokio::time::timeout(2 * KEEP_EVERY, async {
            while kestrel.message(&missed).is_none() {
                changes.changes.recv().await;
            }
        })
        .await;
        assert!(
            waited.is_ok(),
            "a message the watch never told of didn't cross at the next keep"
        );
    }

    #[tokio::test]
    async fn what_is_said_to_the_machine_stays_on_it() {
        let skiff = Memory::default();
        let kestrel = Memory::default();
        let hold = recent(30, "16V6F4", 0);
        let ended = recent(20, "16V6F4", 1);
        let next = recent(10, "WCJQSG", 0);
        said(&skiff, &hold, "#all");
        let answer = json!({"id": ended, "to": ["@16V6F4"], "re": hold, "text": "parked"});
        skiff.send_here(&ended, answer);
        said(&skiff, &next, "@20KSI7");

        apart_since(&skiff, &kestrel, 60_000);
        let _link = linked(&skiff, &kestrel, 1 << 16);
        until(&kestrel, |store| store.message(&next).is_some()).await;
        assert_eq!(
            kestrel.message(&hold),
            None,
            "a hold to the machine stays on it"
        );
        assert_eq!(kestrel.message(&ended), None, "and so do its answers");
    }

    #[tokio::test]
    async fn two_ends_with_a_week_each_catch_up_through_a_narrow_pipe() {
        let skiff = Memory::default();
        let kestrel = Memory::default();
        let many = 2000;
        for n in 0..many {
            said(&skiff, &recent(5000, "WCJQSG", n), "@20KSI7");
            said(&kestrel, &recent(5000, "20KSI7", n), "@WCJQSG");
        }
        // A pipe narrower than one message, so neither end can write its
        // backlog without the other reading.
        apart_since(&skiff, &kestrel, 60_000);
        let _link = linked(&skiff, &kestrel, 64);
        until(&skiff, |store| store.message_ids(0).len() == 2 * many).await;
        until(&kestrel, |store| store.message_ids(0).len() == 2 * many).await;
    }

    #[tokio::test]
    async fn a_first_link_carries_only_what_is_said_from_then_on() {
        let skiff = Memory::default();
        let kestrel = Memory::default();
        let before = recent(1000, "WCJQSG", 0);
        said(&skiff, &before, "#repo/walgit-rs");

        skiff.start_here("launcher", json!({"session": "launcher"}), true);
        let _link = linked(&skiff, &kestrel, 1 << 16);
        // The launcher arriving says the link stands.
        until(&kestrel, |store| !store.presences().is_empty()).await;
        let after = recent(0, "WCJQSG", 1);
        said(&skiff, &after, "#repo/walgit-rs");
        until(&kestrel, |store| store.message(&after).is_some()).await;
        assert_eq!(
            kestrel.message(&before),
            None,
            "talk from before the machines linked stays"
        );
    }

    #[tokio::test]
    async fn a_living_session_is_carried_let_go_when_it_ends_and_unreachable_once_the_link_drops() {
        let skiff = Memory::default();
        let kestrel = Memory::default();
        kestrel.start_here("walgit", json!({"session": "walgit"}), true);
        kestrel.start_here("gone", json!({"session": "gone"}), false);

        let (near, _far) = linked(&skiff, &kestrel, 1 << 16);
        until(&skiff, |store| !store.presences().is_empty()).await;
        let carried = skiff.presences();
        assert_eq!(
            carried.len(),
            1,
            "only the living session is carried: {carried:?}"
        );
        assert_eq!(carried[0].elsewhere.as_deref(), Some("kestrel"));

        kestrel.start_here("walgit", json!({"session": "walgit"}), false);
        until(&skiff, |store| store.presences().is_empty()).await;

        skiff.start_here("launcher", json!({"session": "launcher"}), true);
        until(&kestrel, |store| {
            store.presences().iter().any(|p| p.elsewhere.is_some())
        })
        .await;
        // Stopping skiff's end closes its half of the pipe, so the Mac's
        // end sees the link drop, and keeps what skiff carried out of
        // reach rather than gone.
        near.abort();
        until(&kestrel, |store| {
            store
                .presences()
                .iter()
                .any(|p| p.session == "launcher" && p.unreachable_since.is_some())
        })
        .await;
    }

    #[tokio::test]
    async fn a_session_carried_to_the_other_machine_stands_where_it_runs_on_both() {
        let skiff = Memory::default();
        let kestrel = Memory::default();
        // Carried from skiff, it ended there and runs on the Mac.
        skiff.start_here("moved", json!({"session": "moved"}), false);
        kestrel.start_here("moved", json!({"session": "moved"}), true);
        skiff.hold_here("moved", json!({"session": "moved", "leases": []}));
        kestrel.hold_here(
            "moved",
            json!({"session": "moved", "leases": [{"kind": "change", "subject": "a"}]}),
        );

        let _link = linked(&skiff, &kestrel, 1 << 16);
        until(&skiff, |store| {
            store
                .presences()
                .iter()
                .any(|p| p.elsewhere.as_deref() == Some("kestrel") && p.lives)
        })
        .await;
        until(&skiff, |store| {
            store
                .holdings()
                .iter()
                .any(|holding| holding["machine"] == "kestrel")
        })
        .await;
        let mac = kestrel.presences();
        assert!(
            matches!(mac.as_slice(), [one] if one.elsewhere.is_none() && one.lives),
            "the Mac keeps its own, its end on skiff never carried back: {mac:?}"
        );
    }

    /// Whether `store` holds kestrel's session `moved` holding a lease on
    /// `subject`.
    fn leased(store: &Memory, subject: &str) -> bool {
        store.holdings().iter().any(|holding| {
            holding["session"] == "moved"
                && holding["machine"] == "kestrel"
                && holding["leases"][0]["subject"] == subject
        })
    }

    // Read before its session, a lease that moves while the Mac reads goes
    // with what the session says as new as it: read after, it went with an
    // older word, and the newer one waited on its pace.
    #[tokio::test]
    async fn a_lease_moved_while_its_session_is_read_goes_with_no_older_word() {
        let skiff = Memory::default();
        let kestrel = Memory::default();
        kestrel.start_here("moved", json!({"session": "moved", "says": "before"}), true);
        kestrel.hold_here(
            "moved",
            json!({"session": "moved", "leases": [{"kind": "change", "subject": "a"}]}),
        );
        let _link = linked(&skiff, &kestrel, 1 << 16);
        until(&skiff, |store| leased(store, "a")).await;

        // The next read of the holdings waits while the session says more
        // and takes another lease, as a session here does between reads.
        let (begun, begins) = std::sync::mpsc::channel();
        let reads = kestrel.hold_holdings(begun);
        let moving = kestrel.clone();
        let moved = std::thread::spawn(move || {
            begins.recv().expect("the link reads the holdings");
            moving.miss_start("moved", json!({"session": "moved", "says": "after"}), true);
            moving.hold_here(
                "moved",
                json!({"session": "moved", "leases": [{"kind": "change", "subject": "b"}]}),
            );
            drop(reads);
        });
        kestrel.start_here("zz-next", json!({"session": "zz-next"}), true);
        // Kept before its leases, the word skiff holds once the lease is
        // here is the one it came with.
        until(&skiff, |store| {
            let leased = leased(store, "b");
            if leased {
                let says: Vec<Value> = store
                    .presences()
                    .iter()
                    .filter(|p| p.session == "moved")
                    .map(|p| p.body["says"].clone())
                    .collect();
                assert_eq!(
                    says,
                    vec![json!("after")],
                    "the lease taken after the session said more goes with what it said"
                );
            }
            leased
        })
        .await;
        moved.join().expect("the session moved");
    }

    #[tokio::test]
    async fn a_session_heard_running_there_while_it_lives_here_stands_there_once_it_ends_here() {
        let skiff = Memory::default();
        let kestrel = Memory::default();
        // Carried from skiff, it came up on the Mac before it ended here,
        // and the Mac says it only once, as nothing of it changes after.
        skiff.start_here("moved", json!({"session": "moved"}), true);
        kestrel.start_here("moved", json!({"session": "moved"}), true);
        kestrel.start_here("zz-after", json!({"session": "zz-after"}), true);

        let _link = linked(&skiff, &kestrel, 1 << 16);
        // The Mac's sessions go in order, so once the later one is here,
        // skiff has heard the moved one and kept its own.
        until(&skiff, |store| {
            store.presences().iter().any(|p| p.session == "zz-after")
        })
        .await;
        skiff.start_here("moved", json!({"session": "moved"}), false);
        until(&skiff, |store| {
            store.presences().iter().any(|p| {
                p.session == "moved" && p.elsewhere.as_deref() == Some("kestrel") && p.lives
            })
        })
        .await;
    }

    #[test]
    fn a_presence_refused_as_not_the_other_ends_is_told_once_until_kept_or_ended() {
        let denied = || -> io::Result<()> { Err(io::Error::from(io::ErrorKind::PermissionDenied)) };
        let invalid = || -> io::Result<()> { Err(io::Error::from(io::ErrorKind::InvalidData)) };
        let mut refusals = Refusals::default();
        assert!(refusals.first("moved", &denied()), "told the first time");
        assert!(
            !refusals.first("moved", &denied()),
            "and not at the next change"
        );
        assert!(
            refusals.first("dozing", &denied()),
            "another session's told apart"
        );
        assert!(
            refusals.first("moved", &invalid()) && refusals.first("moved", &invalid()),
            "any other refusal told each time"
        );
        refusals.forget("moved");
        assert!(
            refusals.first("moved", &denied()),
            "told again once it was kept or ended"
        );
    }

    /// What kestrel tells skiff of `session`, living on tern through
    /// another of kestrel's links: a stub, which holds no lease and
    /// says so.
    fn stub_of_terns(session: &str) -> Frame {
        Frame::Presence {
            session: session.to_owned(),
            body: json!({
                "session": session, "addresses": [], "groups": [], "relayedFrom": "tern",
            }),
            leases: Some(Vec::new()),
            held: None,
            started_by: None,
        }
    }

    /// What `machine` says as its link with skiff opens, then `said`.
    fn opens_saying(machine: &str, said: Vec<Frame>) -> Vec<Frame> {
        opening(machine).into_iter().chain(said).collect()
    }

    // A home tells a room of each session living through its other links,
    // and a sibling room that links this one says its own first. Each such
    // stub was refused in the log as not home's to say, once a session at
    // every link open: 2,628 lines on one room, of nothing wrong. A node
    // keeps its records in folders, so the refusal those give is the one
    // that must be told apart, as well as the one the tests' store gives.
    #[test]
    fn a_stub_behind_its_machines_own_word_is_told_to_no_log() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let folders =
            store::folders::Folders::open(&dir.path().join("mesh"), &dir.path().join("claims"))
                .expect("the folders open");
        stub_behind_its_machines_word_is_unsaid(&folders);
        stub_behind_its_machines_word_is_unsaid(&Memory::default());
    }

    /// Keeps tern's own word of its session in `skiff`, then puts
    /// kestrel's stubs of it, and checks which refusal a link says.
    fn stub_behind_its_machines_word_is_unsaid(skiff: &impl Store) {
        skiff
            .put_presence("tern01", "tern", &json!({"session": "tern01"}))
            .expect("tern's own word is kept");
        let stub = |relayed: &str| json!({"session": "tern01", "addresses": [], "groups": [], "relayedFrom": relayed});
        let denied = |put: &io::Result<()>| {
            put.as_ref()
                .is_err_and(|error| error.kind() == io::ErrorKind::PermissionDenied)
        };
        let behind = skiff.put_presence("tern01", "kestrel", &stub("tern"));
        assert!(
            denied(&behind),
            "it isn't kept, and is held to put again: {behind:?}"
        );
        let mut refusals = Refusals::default();
        assert!(
            !refusals.first("tern01", &behind),
            "nothing is wrong, so nothing is said: {behind:?}"
        );
        let anothers = skiff.put_presence("tern01", "kestrel", &stub("osprey"));
        assert!(
            denied(&anothers),
            "a stub naming another machine took tern's session: {anothers:?}"
        );
        assert!(
            refusals.first("tern01", &anothers),
            "a stub naming another machine than the one that speaks for it is said"
        );
    }

    // A stub that waited was never said, and a refusal is said only as a
    // presence first comes. One refused outright since, its session's
    // record come to be one no stub waits behind, must be said then.
    #[tokio::test]
    async fn a_stub_that_waited_and_is_then_refused_outright_is_said_once() {
        let skiff = Memory::default();
        skiff
            .put_presence("tern01", "tern", &json!({"session": "tern01"}))
            .expect("tern's own word is kept");
        let (_skiff_end, _far_reading, mut far_writing) =
            skiff_over(skiff.clone(), |connection| connection, None);
        let said = opens_saying("kestrel", vec![stub_of_terns("tern01"), present("kest01")]);
        says(&mut far_writing, &said).await;
        until(&skiff, |store| lives_on(store, "kest01", "kestrel")).await;
        let refused = "refused tern01 from kestrel";
        assert_eq!(
            said_times(refused),
            0,
            "the stub waits behind tern's own word, with nothing wrong: {:?}",
            crate::lines::said()
        );

        // tern comes to tell of the session as another machine's, so
        // kestrel's stub of it as tern's waits behind no word of tern's.
        let relayed = json!({
            "session": "tern01", "addresses": [], "groups": [], "relayedFrom": "osprey",
        });
        skiff
            .put_presence("tern01", "tern", &relayed)
            .expect("tern's word of it now");
        let said = said_holding(refused).await;
        assert!(said.contains("kestrel"), "the log says whose it is: {said}");
        says(&mut far_writing, &[present("kest02")]).await;
        until(&skiff, |store| lives_on(store, "kest02", "kestrel")).await;
        assert_eq!(said_times(refused), 1, "and says it once");
    }

    // Held back behind tern's own word, kestrel's stub of tern's session
    // is the one way left to it once tern's word is let go: it lands
    // then, and nothing was said of its wait.
    #[tokio::test]
    async fn a_stub_held_behind_its_machines_own_word_lands_once_that_word_is_let_go() {
        let skiff = Memory::default();
        let own = json!({"session": "tern01", "title": "tern's own"});
        skiff
            .put_presence("tern01", "tern", &own)
            .expect("tern's own word is kept");
        let (_skiff_end, _far_reading, mut far_writing) =
            skiff_over(skiff.clone(), |connection| connection, None);
        let said = opens_saying("kestrel", vec![stub_of_terns("tern01"), present("kest01")]);
        says(&mut far_writing, &said).await;
        until(&skiff, |store| lives_on(store, "kest01", "kestrel")).await;
        assert!(
            lives_on(&skiff, "tern01", "tern"),
            "tern's own word stands while it is held"
        );

        // Out of reach, tern's word still stands, and the stub waits.
        skiff
            .mark_unreachable("tern01", "tern", 1_000, None)
            .expect("marked out of reach");
        says(&mut far_writing, &[present("kest02")]).await;
        until(&skiff, |store| lives_on(store, "kest02", "kestrel")).await;
        assert!(
            lives_on(&skiff, "tern01", "tern"),
            "a stub took the place of a word out of reach"
        );

        skiff
            .remove_presence("tern01", "tern")
            .expect("tern's word is let go");
        until(&skiff, |store| lives_on(store, "tern01", "kestrel")).await;
        assert_eq!(
            said_times("refused"),
            0,
            "a stub that waits, and holds no lease and says so, is refused nothing: {:?}",
            crate::lines::said()
        );
    }

    // Two rooms that link each other are each a worker to the other, and
    // a worker may speak for no name a session living elsewhere answers
    // to. Home's stub of a room's session answers to that session's id
    // and address, so the room's own word of it was dropped as taken.
    #[tokio::test]
    async fn a_worker_speaks_for_its_session_over_a_stub_that_names_its_machine() {
        let skiff = Memory::default();
        let stub = |session: &str, address: &str, relayed: &str| {
            json!({
                "session": session, "addresses": [address], "groups": [],
                "relayedFrom": relayed,
            })
        };
        skiff
            .put_presence("wren01", "kestrel", &stub("wren01", "W1W1W1", "wren"))
            .expect("kestrel's stub of wren's session is kept");
        skiff
            .put_presence("wren02", "kestrel", &stub("wren02", "W2W2W2", "osprey"))
            .expect("kestrel's stub of osprey's session is kept");
        // Another session a stub says is wren's, whose address a session
        // of another id says, and one of skiff's own that says the
        // field of itself, which makes it no stub.
        skiff
            .put_presence("wren04", "kestrel", &stub("wren04", "W4W4W4", "wren"))
            .expect("kestrel's stub of another of wren's sessions is kept");
        skiff.start_here("wren03", stub("wren03", "W3W3W3", "wren"), true);
        let (_skiff_end, _far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        let own = |session: &str, address: &str| Frame::Presence {
            session: session.to_owned(),
            body: json!({"session": session, "addresses": [address], "groups": []}),
            leases: None,
            held: None,
            started_by: None,
        };
        let said = vec![
            own("wren02", "W2W2W2"),
            own("wren03", "W3W3W3"),
            own("wren05", "W4W4W4"),
            own("wren01", "W1W1W1"),
            own("zz-marker", "ZZZZZZ"),
        ];
        says(&mut far_writing, &opens_saying("wren", said)).await;
        until(&skiff, |store| lives_on(store, "zz-marker", "wren")).await;
        assert!(
            lives_on(&skiff, "wren01", "wren"),
            "wren speaks for the session a stub says is wren's: {:?}",
            crate::lines::said()
        );
        let held = skiff.presences();
        let held = held.iter().find(|presence| presence.session == "wren01");
        let held = held.map(|presence| (*presence.body).clone());
        assert_eq!(
            held,
            Some(json!({"session": "wren01", "addresses": ["W1W1W1"], "groups": []})),
            "as wren said it, its address with it"
        );
        assert!(
            lives_on(&skiff, "wren02", "kestrel"),
            "a worker took a session a stub says is another machine's"
        );
        // Each of those is dropped by the link as a name taken, never
        // put to the store to wait there for the name to come free.
        for taken in ["wren02", "wren03"] {
            assert_eq!(
                said_times(&format!("wren spoke for {taken} as")),
                1,
                "a worker's word of {taken} is dropped as a name taken: {:?}",
                crate::lines::said()
            );
            assert_eq!(
                said_times(&format!("refused {taken} from wren")),
                0,
                "a worker's word of {taken} reached the store"
            );
        }
        let held = skiff.presences();
        let held = held.iter().find(|presence| presence.session == "wren05");
        assert_eq!(
            held.map(|presence| presence.body["addresses"].clone()),
            Some(json!([])),
            "a stub of another session of wren's still holds its address"
        );
    }

    // A worker's words come ahead of its presences as a link opens. One
    // signed by a session home's stub names as the worker's was dropped
    // for good, as signed with a name a session living elsewhere
    // answers to, a moment before that session's own word took the
    // stub's place.
    #[tokio::test(start_paused = true)]
    async fn a_workers_word_waits_for_its_presence_over_a_stub_that_names_its_machine() {
        let skiff = Memory::default();
        let stub = json!({
            "session": "wren01", "addresses": ["W1W1W1"], "groups": [], "relayedFrom": "wren",
        });
        skiff
            .put_presence("wren01", "kestrel", &stub)
            .expect("kestrel's stub of wren's session is kept");
        let (_skiff_end, _far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        let word = recent(0, "W1W1W1", 1);
        let own = Frame::Presence {
            session: "wren01".to_owned(),
            body: json!({"session": "wren01", "addresses": ["W1W1W1"], "groups": []}),
            leases: None,
            held: None,
            started_by: None,
        };
        let said = vec![signed(&word, "W1W1W1"), own];
        says(&mut far_writing, &opens_saying("wren", said)).await;
        until(&skiff, |store| store.message(&word).is_some()).await;
        assert!(
            lives_on(&skiff, "wren01", "wren"),
            "wren's own word took the stub's place"
        );
        assert_eq!(
            said_times("which a session living elsewhere answers to"),
            0,
            "a stub of wren's own session took its name: {:?}",
            crate::lines::said()
        );
    }

    // The other order: kestrel's stub of tern's session stood first, so
    // tern's own word of it, said over the link tern keeps with skiff,
    // was refused as not tern's to say, and its leases with it.
    #[tokio::test]
    async fn a_machines_own_word_takes_the_place_of_the_stub_told_of_its_session() {
        let skiff = Memory::default();
        let stub = json!({
            "session": "tern01", "addresses": [], "groups": [], "relayedFrom": "tern",
        });
        skiff
            .put_presence("tern01", "kestrel", &stub)
            .expect("kestrel's stub is kept");
        let (_skiff_end, _far_reading, mut far_writing) =
            skiff_over(skiff.clone(), |connection| connection, None);
        let own = Frame::Presence {
            session: "tern01".to_owned(),
            body: json!({"session": "tern01", "addresses": [], "groups": []}),
            leases: Some(vec![json!({"name": "tests"})]),
            held: None,
            started_by: None,
        };
        says(&mut far_writing, &opens_saying("tern", vec![own])).await;
        until(&skiff, |store| lives_on(store, "tern01", "tern")).await;
        until(&skiff, |store| {
            let held = store.holdings();
            held.iter()
                .any(|one| one["session"] == json!("tern01") && one["machine"] == json!("tern"))
        })
        .await;
        let held = skiff.presences();
        let held = held.iter().find(|presence| presence.session == "tern01");
        assert_eq!(
            held.and_then(|presence| presence.body.get("relayedFrom")),
            None,
            "no stub is left of it"
        );
        assert_eq!(
            said_times("refused"),
            0,
            "tern's own word of its session was refused: {:?}",
            crate::lines::said()
        );
    }

    /// Whether `store` holds `session` as living on `machine`.
    fn lives_on(store: &Memory, session: &str, machine: &str) -> bool {
        store
            .presences()
            .iter()
            .any(|p| p.session == session && p.elsewhere.as_deref() == Some(machine) && p.lives)
    }

    /// Whether `store` holds `session` at all.
    fn holds(store: &Memory, session: &str) -> bool {
        store.presences().iter().any(|p| p.session == session)
    }

    #[tokio::test]
    async fn a_session_heard_there_that_ends_there_first_never_stands_there_once_it_ends_here() {
        let skiff = Memory::default();
        let kestrel = Memory::default();
        // Carried from skiff, it came up on the Mac before it ended here,
        // then ended on the Mac before it did here.
        skiff.start_here("moved", json!({"session": "moved"}), true);
        kestrel.start_here("moved", json!({"session": "moved"}), true);
        kestrel.start_here("zz-after", json!({"session": "zz-after"}), true);

        let _link = linked(&skiff, &kestrel, 1 << 16);
        until(&skiff, |store| holds(store, "zz-after")).await;
        // An end says what ended before what lives, so once the later one
        // is here, skiff has heard the moved one end on the Mac.
        kestrel.start_here("moved", json!({"session": "moved"}), false);
        kestrel.start_here("zz-later", json!({"session": "zz-later"}), true);
        until(&skiff, |store| holds(store, "zz-later")).await;
        // Skiff puts what it holds unkept before it tells what changed, so
        // once the Mac hears the later one, skiff has put them.
        skiff.start_here("moved", json!({"session": "moved"}), false);
        skiff.start_here("zz-here", json!({"session": "zz-here"}), true);
        until(&kestrel, |store| holds(store, "zz-here")).await;
        assert!(
            !lives_on(&skiff, "moved", "kestrel"),
            "what the Mac said of it before it ended there is put nowhere: {:?}",
            skiff.presences()
        );
    }

    // Our Mac round on #600 (F26, F36): a refused presence was put again
    // only at a presence change, so one whose session's end here a watch
    // missed waited past the rescan that found it.
    #[tokio::test]
    async fn a_presence_refused_is_put_again_once_a_rescan_finds_its_session_ended_here() {
        let skiff = Memory::default();
        let kestrel = Memory::default();
        skiff.start_here("moved", json!({"session": "moved"}), true);
        kestrel.start_here("moved", json!({"session": "moved"}), true);
        kestrel.start_here("zz-after", json!({"session": "zz-after"}), true);

        let _link = linked(&skiff, &kestrel, 1 << 16);
        until(&skiff, |store| holds(store, "zz-after")).await;
        skiff.miss_start("moved", json!({"session": "moved"}), false);
        skiff.overflow();
        until(&skiff, |store| lives_on(store, "moved", "kestrel")).await;
    }

    // Our Mac round on #600 (F35): nothing proved a held presence's
    // leases are put with it once its session ends here.
    #[tokio::test]
    async fn a_presence_held_to_put_again_is_put_with_its_leases() {
        let skiff = Memory::default();
        let kestrel = Memory::default();
        skiff.start_here("moved", json!({"session": "moved"}), true);
        kestrel.start_here("moved", json!({"session": "moved"}), true);
        kestrel.hold_here(
            "moved",
            json!({"session": "moved", "leases": [{"kind": "change", "subject": "a"}]}),
        );
        kestrel.start_here("zz-after", json!({"session": "zz-after"}), true);

        let _link = linked(&skiff, &kestrel, 1 << 16);
        until(&skiff, |store| holds(store, "zz-after")).await;
        skiff.start_here("moved", json!({"session": "moved"}), false);
        until(&skiff, |store| lives_on(store, "moved", "kestrel")).await;
        let leases: Vec<Value> = skiff
            .holdings()
            .iter()
            .filter(|holding| holding["machine"] == "kestrel")
            .flat_map(|holding| holding["leases"].as_array().cloned().unwrap_or_default())
            .collect();
        assert_eq!(
            leases,
            [json!({"kind": "change", "subject": "a"})],
            "the leases it was said with are put with it"
        );
    }

    #[tokio::test]
    async fn a_presence_refused_for_another_reason_drops_the_one_kept_before() {
        let skiff = Memory::default();
        let kestrel = Memory::default();
        skiff.start_here("moved", json!({"session": "moved"}), true);
        kestrel.start_here("moved", json!({"session": "moved"}), true);
        kestrel.start_here("zz-after", json!({"session": "zz-after"}), true);

        let _link = linked(&skiff, &kestrel, 1 << 16);
        until(&skiff, |store| holds(store, "zz-after")).await;
        // The Mac says it again naming another session, which no store
        // takes, so what it said before is no longer its word. A change
        // of what it says alone waits on its pace, while a new session
        // goes at once. The later one starts after astray, and one link's
        // passes run in turn, so once it is here every reading the Mac
        // makes after holds the session astray.
        kestrel.start_here("moved", json!({"session": "astray"}), true);
        kestrel.start_here("zz-later", json!({"session": "zz-later"}), true);
        until(&skiff, |store| holds(store, "zz-later")).await;
        // A lease moved then sends it at once, before the last one, and
        // as astray, since no reading since holds it otherwise. Moved in
        // the same breath as what it says, a reading made before both
        // could go with the lease read after it, and the old word with it.
        kestrel.hold_here(
            "moved",
            json!({"session": "moved", "leases": [{"kind": "change", "subject": "astray"}]}),
        );
        kestrel.start_here("zz-last", json!({"session": "zz-last"}), true);
        until(&skiff, |store| holds(store, "zz-last")).await;
        skiff.start_here("moved", json!({"session": "moved"}), false);
        skiff.start_here("zz-here", json!({"session": "zz-here"}), true);
        until(&kestrel, |store| holds(store, "zz-here")).await;
        assert!(
            !lives_on(&skiff, "moved", "kestrel"),
            "the refused one is dropped, not kept, so the earlier word isn't put: {:?}",
            skiff.presences()
        );
    }

    #[tokio::test]
    async fn a_third_machines_session_refused_stands_once_its_record_goes() {
        let skiff = Memory::default();
        let kestrel = Memory::default();
        skiff
            .put_presence("roamer", "tern", &json!({"session": "roamer"}))
            .expect("skiff holds tern's session");
        kestrel.start_here("roamer", json!({"session": "roamer"}), true);
        kestrel.start_here("zz-after", json!({"session": "zz-after"}), true);

        let _link = linked(&skiff, &kestrel, 1 << 16);
        until(&skiff, |store| holds(store, "zz-after")).await;
        assert!(
            !lives_on(&skiff, "roamer", "kestrel"),
            "tern's record still stands for it: {:?}",
            skiff.presences()
        );
        // Tern's record goes, as tern's word of a session carried from
        // there to kestrel does; kestrel says roamer no more, as it
        // hasn't changed, so only the word kept here can stand for it.
        skiff
            .remove_presence("roamer", "tern")
            .expect("tern's record goes");
        skiff.start_here("zz-here", json!({"session": "zz-here"}), true);
        until(&skiff, |store| lives_on(store, "roamer", "kestrel")).await;
    }

    #[tokio::test]
    async fn each_end_says_what_its_machine_is_which_stays_out_of_reach_once_the_link_drops() {
        let skiff = Memory::default();
        let kestrel = Memory::default();
        kestrel.start_here("walgit", json!({"session": "walgit"}), true);

        let (_near, far) = linked(&skiff, &kestrel, 1 << 16);
        // A machine says what it is before its sessions, but a presence
        // waiting behind that word is heard ahead of it (`next_waiting`),
        // so the word is waited for too: under load the presence was
        // carried first and this read no machine (5 December 2026).
        until(&skiff, |store| {
            !store.presences().is_empty() && !store.machines().is_empty()
        })
        .await;
        let said = skiff.machines();
        assert_eq!(
            said.iter()
                .map(|one| (one.name.as_str(), one.state))
                .collect::<Vec<_>>(),
            [("kestrel", Readiness::Ready)],
            "the far machine is kept as ready while linked"
        );
        assert_eq!(
            said[0].arch,
            std::env::consts::ARCH,
            "as it measured itself"
        );

        far.abort();
        until(&skiff, |store| {
            store
                .presences()
                .iter()
                .all(|p| p.unreachable_since.is_some())
        })
        .await;
        assert_eq!(
            skiff
                .machines()
                .iter()
                .map(|one| (one.name.as_str(), one.state))
                .collect::<Vec<_>>(),
            [("kestrel", Readiness::Unreachable)],
            "what it said stays, as of when the link last carried it"
        );
        let carried = skiff.presences();
        assert!(
            !carried.is_empty()
                && carried
                    .iter()
                    .all(|p| p.body["unreachableSeen"] == json!(p.unreachable_since)),
            "an end not apart from its node sees the drop as it is: {carried:?}"
        );
        assert_eq!(skiff.endings("kestrel", 0), 1, "and the drop is counted");
    }

    #[tokio::test]
    async fn a_word_of_its_machines_own_health_moving_is_said_at_once() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let kestrel = Memory::default();
        let slot = own_health::Slot::new(None);
        let (near, far) = tokio::io::duplex(1 << 16);
        let _near = end(&skiff, "skiff", near);
        let starting = Starting {
            node: dir.path().join("node.sock"),
            held: dir.path().join("held"),
            asking: None,
            steers: dir.path().join("steer"),
            parked: dir.path().join("parked"),
            health: Some(slot.subscribe()),
            sources: Some(facts::Sources::declaring(dir.path().join("declared.json"))),
            measure: None,
            lender: None,
            gates: None,
            relays: false,
        };
        let (reading, writing) = tokio::io::split(far);
        let kestrel_end = kestrel.clone();
        let _far = tokio::spawn(async move {
            run(
                kestrel_end,
                &realm("kestrel"),
                connection(reading, writing),
                None,
                Some(starting),
            )
            .await
            .map(|_| ())
        });
        until(&skiff, |store| !store.machines().is_empty()).await;
        assert_eq!(skiff.machines()[0].health, None, "unknown until said");

        let health = own_health::Health {
            health: "watch".to_owned(),
            parts: BTreeMap::from([("code".to_owned(), "watch".to_owned())]),
        };
        slot.send_replace(Some(health.clone()));
        // Far sooner than the minute's keep, which would say it anyway.
        until(&skiff, |store| {
            store.machines()[0].health.as_ref() == Some(&health)
        })
        .await;
    }

    #[tokio::test]
    async fn a_dialled_end_says_what_its_node_measures_its_machine_to_be() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let declared = dir.path().join("declared.json");
        std::fs::write(
            &declared,
            r#"{"reach": [], "outlives": [], "costs_money": false,
                "taints": [{"key": "node-says", "effect": "never", "why": "its node's file"}]}"#,
        )
        .expect("the node's declaration is written");
        let node = dir.path().join("node.sock");
        let _node = measuring_node(&node, &declared);
        let skiff = dialled_by_kestrel(dir.path(), node);

        until(&skiff, |store| {
            store.machines().first().is_some_and(|kestrel| {
                kestrel
                    .declared
                    .as_ref()
                    .is_some_and(|said| said.taints.iter().any(|taint| taint.key == "node-says"))
            })
        })
        .await;
    }

    #[tokio::test]
    async fn a_dialled_end_whose_node_doesnt_answer_says_only_what_it_measures() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = dialled_by_kestrel(dir.path(), dir.path().join("node.sock"));

        until(&skiff, |store| !store.machines().is_empty()).await;
        assert!(
            skiff.machines()[0].declared.is_none(),
            "with no node to ask, nothing kestrel declares is said"
        );
    }

    /// A link skiff dialled takes kestrel's node's asks of skiff only once
    /// the node says it carries them, and `run` says kestrel's facts only
    /// after, so the node never reads skiff ready, and places a start
    /// there, with no link to ask it through.
    #[tokio::test]
    async fn a_dialled_link_takes_its_asks_once_its_node_carries_them() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let path = dir.path().join("node.sock");
        let listener = tokio::net::UnixListener::bind(&path).expect("the node binds");
        let starting = dialled_starting(dir.path(), path);
        let asking = asked_of(Some(&starting), "skiff", watch::channel(None).1);
        tokio::pin!(asking);
        assert!(
            still_waiting(&mut asking).await,
            "the asks aren't taken before the node is called"
        );
        let (stream, _) = tokio::time::timeout(PATIENCE, listener.accept())
            .await
            .expect("the link asks its node in time")
            .expect("the node takes the link's call");
        let (reading, mut writing) = stream.into_split();
        let mut node = BufReader::new(reading).lines();
        let first = node.next_line().await.expect("it asks").expect("a line");
        assert!(first.contains("Carry"), "the link asks to carry: {first}");
        assert!(
            still_waiting(&mut asking).await,
            "the asks aren't taken before the node says it carries them"
        );
        let answered = tokio::time::Instant::now();
        let carrying = serde_json::to_string(&Reply::Ok(Response::Carrying)).expect("a reply");
        writing
            .write_all(format!("{carrying}\n").as_bytes())
            .await
            .expect("the node answers");
        let (asked, carrying) = tokio::time::timeout(PATIENCE, &mut asking)
            .await
            .expect("the asks are taken in time");
        assert!(
            answered.elapsed() < ASKS_TAKEN_WITHIN,
            "taken as the node says it carries them, not at the end of the wait"
        );
        assert!(
            asked.is_some() && carrying.is_some(),
            "the link carries the asks"
        );
    }

    /// Whether `asking` is still waiting, polled once without waiting on it.
    async fn still_waiting(asking: &mut std::pin::Pin<&mut impl Future>) -> bool {
        let polled = tokio::time::timeout(Duration::ZERO, asking).await;
        polled.is_err()
    }

    /// A link whose node isn't there to call goes on at once, rather than
    /// waiting out [`ASKS_TAKEN_WITHIN`] for a node that can't take them.
    #[tokio::test]
    async fn a_dialled_link_whose_node_isnt_there_goes_on_at_once() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let starting = dialled_starting(dir.path(), dir.path().join("node.sock"));
        let began = tokio::time::Instant::now();
        let asking = asked_of(Some(&starting), "skiff", watch::channel(None).1);
        let (asked, carrying) = tokio::time::timeout(PATIENCE, asking)
            .await
            .expect("the link goes on in time");
        assert!(
            began.elapsed() < ASKS_TAKEN_WITHIN,
            "no node to call ends the wait at once"
        );
        assert!(
            asked.is_some() && carrying.is_some(),
            "the link still carries the asks, and asks its node again"
        );
    }

    // Followup 544(9): the room gate reads the worker mark as soon as the
    // node can ask anything of a machine, so the link's admission marks it
    // before the link offers the node its asks.
    #[tokio::test]
    async fn a_link_marks_its_worker_before_its_node_can_ask_of_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let path = dir.path().join("node.sock");
        let listener = tokio::net::UnixListener::bind(&path).expect("the node binds");
        let (skiff, kestrel) = (Memory::default(), Memory::default());
        let (near, far) = tokio::io::duplex(1 << 16);
        let _near_end = end(&skiff, "skiff", near);
        let starting = dialled_starting(dir.path(), path);
        let (reading, writing) = tokio::io::split(far);
        let kept = kestrel.clone();
        let _far_end = tokio::spawn(async move {
            run(
                kept,
                &realm("kestrel"),
                Connection {
                    worker: true,
                    ..connection(reading, writing)
                },
                None,
                Some(starting),
            )
            .await
        });
        let (called, _) = tokio::time::timeout(PATIENCE, listener.accept())
            .await
            .expect("the link calls its node in time")
            .expect("the node takes the call");
        let mut node = BufReader::new(called).lines();
        let first = tokio::time::timeout(PATIENCE, node.next_line())
            .await
            .expect("the link asks its node in time")
            .expect("it asks")
            .expect("a line");
        assert!(first.contains("Carry"), "the link asks to carry: {first}");
        assert!(
            kestrel.is_worker("skiff"),
            "skiff is marked a worker before kestrel's node can ask anything of it"
        );
    }

    // Our council, on #408's fix-forward (2026-11-24): a link another
    // machine dialled runs apart from the node and may drop while it is
    // stopped, so its drop must not be marked as seen.
    #[tokio::test]
    async fn a_dialled_end_marks_its_drop_unseen_for_its_node_to_see() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, kestrel) = (Memory::default(), Memory::default());
        skiff.start_here("walgit", json!({"session": "walgit"}), true);
        let (near, far) = tokio::io::duplex(1 << 16);
        let near_end = end(&skiff, "skiff", near);
        let starting = dialled_starting(dir.path(), dir.path().join("node.sock"));
        let (reading, writing) = tokio::io::split(far);
        let kestrel_end = kestrel.clone();
        let _far = tokio::spawn(async move {
            run(
                kestrel_end,
                &realm("kestrel"),
                connection(reading, writing),
                None,
                Some(starting),
            )
            .await
            .map(|_| ())
        });
        until(&kestrel, |store| !store.presences().is_empty()).await;

        near_end.abort();
        until(&kestrel, |store| {
            store
                .presences()
                .iter()
                .all(|p| p.unreachable_since.is_some())
        })
        .await;
        let carried = kestrel.presences();
        assert!(
            !carried.is_empty()
                && carried
                    .iter()
                    .all(|p| p.body.get("unreachableSeen").is_none()),
            "marked when the link went, and left for the node to see: {carried:?}"
        );
    }

    /// How kestrel's end starts on a link skiff dialled, apart from
    /// kestrel's node on `node`, as SSH starts it.
    fn dialled_starting(dir: &std::path::Path, node: PathBuf) -> Starting {
        Starting {
            node,
            held: dir.join("held"),
            asking: Some(Asking::Dialled),
            steers: dir.join("steer"),
            parked: dir.join("parked"),
            health: None,
            sources: None,
            measure: None,
            lender: None,
            gates: None,
            relays: false,
        }
    }

    /// Skiff's store, hearing kestrel's end of a link skiff dialled, which
    /// runs apart from kestrel's node on `node`, as SSH starts it.
    fn dialled_by_kestrel(dir: &std::path::Path, node: PathBuf) -> Memory {
        let skiff = Memory::default();
        let (near, far) = tokio::io::duplex(1 << 16);
        let near_end = end(&skiff, "skiff", near);
        let starting = dialled_starting(dir, node);
        let (reading, writing) = tokio::io::split(far);
        tokio::spawn(async move {
            let _near_end = near_end;
            run(
                Memory::default(),
                &realm("kestrel"),
                connection(reading, writing),
                None,
                Some(starting),
            )
            .await
            .map(|_| ())
        });
        skiff
    }

    /// A node on `socket` that answers only what it measures its machine
    /// to be, reading what that declares from `declared`, and hangs up on
    /// any other ask.
    fn measuring_node(
        socket: &std::path::Path,
        declared: &std::path::Path,
    ) -> tokio::task::JoinHandle<()> {
        let listener = tokio::net::UnixListener::bind(socket).expect("the node listens");
        let declared = declared.to_owned();
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let (reading, mut writing) = stream.into_split();
                let Ok(Some(line)) = BufReader::new(reading).lines().next_line().await else {
                    continue;
                };
                if serde_json::from_str::<crate::wire::Request>(&line).ok()
                    != Some(crate::wire::Request::Machine)
                {
                    continue;
                }
                let sources = facts::Sources {
                    declared: Some(declared.clone()),
                    ..facts::Sources::nowhere()
                };
                let measured = facts::measure_in("kestrel", "work", &sources);
                let reply: Reply = Ok(Response::Machine(Box::new(measured)));
                let mut said = serde_json::to_vec(&reply).expect("a reply");
                said.push(b'\n');
                writing.write_all(&said).await.expect("the node answers");
            }
        })
    }

    // Our council on the reopen rule (2026-11-19): an end too old to
    // judge a reopening takes one as any start, on looser ground.
    #[test]
    fn a_reopening_is_asked_only_of_an_end_whose_node_judges_one() {
        let start = || Start {
            title: None,
            owner: None,
            work: crate::placement::Work {
                needs: Vec::new(),
                prefers: Vec::new(),
                tolerates: Vec::new(),
                may_wait: false,
                lasts: None,
                fence: None,
            },
            folder: None,
            strict: false,
            command: vec!["pi".to_owned(), "--session".to_owned(), "s-gone".to_owned()],
            may_cost: false,
            carries: false,
            once: None,
            zone: None,
        };
        let newer = realm("kestrel").hello();
        let older = Hello {
            reopens: false,
            ..realm("kestrel").hello()
        };
        assert_eq!(cannot_carry(&Asked::Reopen(start()), &newer), None);
        assert_eq!(
            cannot_carry(&Asked::Reopen(start()), &older),
            Some("judge a reopening"),
            "an end that doesn't say it judges one is asked none"
        );
        assert_eq!(
            cannot_carry(&Asked::Start(start()), &older),
            None,
            "it is still asked any other start"
        );
        let startless = Hello {
            starts: false,
            ..realm("kestrel").hello()
        };
        assert_eq!(
            cannot_carry(&Asked::Reopen(start()), &startless),
            Some("judge a reopening"),
            "an end whose node starts no sessions is asked no reopening, whatever it judges"
        );
        assert!(
            serde_json::from_value::<Hello>(
                json!({"machine": "tern", "realm": "work", "version": VERSION})
            )
            .is_ok_and(|said| !said.reopens),
            "an end whose hello doesn't say it judges none"
        );
    }

    // Followups 506 and 532: an end older than `asked_by` drops it and
    // runs the person's run through the login shell, profile and all, as
    // an agent's, so the person's run sent as an agent's is asked only of
    // an end whose node reads it.
    #[test]
    fn the_persons_run_sent_as_an_agents_is_asked_only_of_an_end_that_reads_who_asked() {
        let run = |asked_by| {
            let (ran, _) = mpsc::channel(1);
            let said: Run = serde_json::from_value(json!({
                "work": {"needs": [], "prefers": [], "tolerates": [], "may_wait": false},
                "command": ["true"],
                "by": {"Agent": "fence"}
            }))
            .expect("a run as a node says it");
            Asked::Run(Run { asked_by, ..said }, ran)
        };
        let older = Hello {
            plain_runs: false,
            ..realm("kestrel").hello()
        };
        let person = Some(By::Person);
        assert_eq!(cannot_carry(&run(person), &realm("kestrel").hello()), None);
        assert_eq!(
            cannot_carry(&run(person), &older),
            Some("run the person's command without its home's profile and tools"),
            "an end that doesn't say it reads who asked is asked none, so the person's \
             command never runs there as an agent's unsaid"
        );
        assert_eq!(
            cannot_carry(&run(None), &older),
            None,
            "it is still asked any other run"
        );
        let runless = Hello {
            runs: false,
            ..realm("kestrel").hello()
        };
        assert_eq!(
            cannot_carry(&run(person), &runless),
            Some("run the person's command without its home's profile and tools"),
            "nor of an end that runs nothing, whatever it reads"
        );
        assert!(
            serde_json::from_value::<Hello>(
                json!({"machine": "tern", "realm": "work", "version": VERSION})
            )
            .is_ok_and(|said| !said.plain_runs),
            "an end whose hello doesn't say it reads who asked"
        );
    }

    // An end older than a starter's end can't read who asks one, so it
    // would end the link that asked: it is asked only the person's.
    #[test]
    fn a_starters_end_is_asked_only_of_an_end_that_takes_one() {
        let end = |by| Asked::End {
            held: "h-1".to_owned(),
            by,
        };
        let starter = || hold::end::Asker::Starter("OSPREY".to_owned());
        let older = Hello {
            ends_starts: false,
            ..realm("kestrel").hello()
        };
        assert_eq!(
            cannot_carry(&end(starter()), &realm("kestrel").hello()),
            None
        );
        assert_eq!(
            cannot_carry(&end(starter()), &older),
            Some("end a start for its starter")
        );
        assert_eq!(cannot_carry(&end(hold::end::Asker::Person), &older), None);
        let endless = Hello {
            ends: false,
            ..realm("kestrel").hello()
        };
        assert_eq!(
            cannot_carry(&end(starter()), &endless),
            Some("end a start for its starter")
        );
        assert!(
            serde_json::from_value::<Hello>(
                json!({"machine": "tern", "realm": "work", "version": VERSION})
            )
            .is_ok_and(|said| !said.ends_starts),
            "an end whose hello doesn't say it takes none"
        );
    }

    // KP0L6A (3043a61a): an ended starter's end, passed to its
    // orchestrator, is asked only of an end that reads who it passed to,
    // since an older one would take it as the starter's own.
    #[test]
    fn an_orphans_end_is_asked_only_of_an_end_that_takes_one() {
        let end = Asked::End {
            held: "h-1".to_owned(),
            by: hold::end::Asker::Orphaned(hold::end::Orphaned {
                starter: "OSPREY".to_owned(),
                ender: "WCJQSG".to_owned(),
                hypha: "QEST-20261120-OSPREY".to_owned(),
                tree: hold::end::Tree::Pushed,
            }),
        };
        assert_eq!(cannot_carry(&end, &realm("kestrel").hello()), None);
        let older = Hello {
            ends_orphans: false,
            ..realm("kestrel").hello()
        };
        assert_eq!(
            cannot_carry(&end, &older),
            Some("end a start for its ended starter's orchestrator")
        );
        assert!(
            serde_json::from_value::<Hello>(
                json!({"machine": "tern", "realm": "work", "version": VERSION})
            )
            .is_ok_and(|said| !said.ends_orphans),
            "an end whose hello doesn't say it takes none"
        );
    }

    /// The presence of `session`, held unless `held` says not, as a far
    /// end says it with `started_by`, the presence itself naming a starter
    /// of its own.
    fn started(session: &str, held: bool, started_by: Option<&str>) -> Frame {
        Frame::Presence {
            session: session.to_owned(),
            body: json!({"session": session, mesh::STARTED_BY_AS: "FORGED"}),
            leases: None,
            held: held.then(|| format!("held-{session}")),
            started_by: started_by.map(str::to_owned),
        }
    }

    /// The starter `store` keeps beside the presence of `session`.
    fn starter_kept(store: &Memory, session: &str) -> Value {
        store
            .presences()
            .into_iter()
            .find(|presence| presence.session == session)
            .map(|presence| presence.body[mesh::STARTED_BY_AS].clone())
            .expect("its presence is kept")
    }

    // A session's starter is the far end's to say beside its presence, as
    // its node's book names it, so a presence naming one of its own is
    // never believed, and the far end's word is kept only as an address,
    // and only for a hold.
    #[tokio::test]
    async fn a_starter_is_kept_as_the_far_end_says_it_never_as_the_presence_does() {
        let skiff = Memory::default();
        let (near, far) = tokio::io::duplex(1 << 16);
        let _skiff_end = end(&skiff, "skiff", near);
        let (_far_reading, mut far_writing) = tokio::io::split(far);
        let longest = "A".repeat(32);
        let longer = "A".repeat(33);
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("kestrel").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(
                        [
                            "booked", "unbooked", "spaced", "longest", "longer", "unheld",
                        ]
                        .map(str::to_owned)
                        .to_vec(),
                    ),
                },
                started("booked", true, Some("OAR001")),
                started("unbooked", true, None),
                started("spaced", true, Some("not an address")),
                started("longest", true, Some(&longest)),
                started("longer", true, Some(&longer)),
                started("unheld", false, Some("OAR001")),
            ],
        )
        .await;
        until(&skiff, |store| store.presences().len() == 6).await;
        let said = |session: &str| starter_kept(&skiff, session);
        assert_eq!(said("booked"), json!("OAR001"), "the far end's starter");
        assert_eq!(said("unbooked"), Value::Null, "none, not the presence's");
        assert_eq!(said("spaced"), Value::Null, "none, as it is no address");
        assert_eq!(
            said("longest"),
            json!(longest),
            "an address as long as one goes"
        );
        assert_eq!(
            said("longer"),
            Value::Null,
            "none, as it is longer than an address"
        );
        assert_eq!(
            said("unheld"),
            Value::Null,
            "none for a session nothing holds"
        );
    }

    #[tokio::test]
    async fn a_worker_names_no_starter() {
        let skiff = Memory::default();
        let (_skiff_end, _far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(vec!["lent".to_owned()]),
                },
                started("lent", true, Some("OAR001")),
            ],
        )
        .await;
        until(&skiff, |store| !store.presences().is_empty()).await;
        assert_eq!(
            starter_kept(&skiff, "lent"),
            Value::Null,
            "whoever runs on a lent machine runs its node, so its book is nobody's word"
        );
    }

    /// What a stand-in node says of who started a held session, as the
    /// test lets it.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Naming {
        /// It takes the ask and waits to be let answer.
        Waiting,
        /// It names no starter, as before its book's line is written.
        Nobody,
        /// It names OAR001.
        Named,
    }

    /// A node on `node` saying of who started `5e551011` as `naming` says,
    /// and telling `holding` of each such ask as it takes it. The end asks
    /// its node other things too, as what it measures the machine to be,
    /// each over a connection of its own, so the node takes every one and
    /// refuses all but who started what.
    fn naming_node(
        node: &std::path::Path,
        naming: watch::Receiver<Naming>,
        holding: mpsc::UnboundedSender<()>,
    ) {
        let listener = tokio::net::UnixListener::bind(node).expect("the node listens");
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let mut naming = naming.clone();
                let holding = holding.clone();
                tokio::spawn(async move {
                    let (reading, mut writing) = stream.into_split();
                    let Ok(Some(line)) = BufReader::new(reading).lines().next_line().await else {
                        return;
                    };
                    let asked = serde_json::from_str::<crate::wire::Request>(&line);
                    let reply: Reply = if matches!(asked, Ok(crate::wire::Request::StartedBy(_))) {
                        // The test hears of it whether or not it waits.
                        let _ = holding.send(());
                        let said = naming
                            .wait_for(|naming| *naming != Naming::Waiting)
                            .await
                            .map_or(Naming::Nobody, |naming| *naming);
                        Ok(Response::StartedBy(if said == Naming::Named {
                            BTreeMap::from([("5e551011".to_owned(), "OAR001".to_owned())])
                        } else {
                            BTreeMap::new()
                        }))
                    } else {
                        Err(format!("not a request this node answers: {line}"))
                    };
                    let mut said = serde_json::to_vec(&reply).expect("a reply");
                    said.push(b'\n');
                    let _ = writing.write_all(&said).await;
                });
            }
        });
    }

    /// Skiff's store, and both ends of a link between it and kestrel, whose
    /// node on `node` holds `0e50` as `5e551011`.
    fn holding_kestrel(
        dir: &std::path::Path,
        node: PathBuf,
    ) -> (Memory, [tokio::task::JoinHandle<io::Result<()>>; 2]) {
        let kestrel = Memory::default();
        let held = dir.join("held");
        std::fs::create_dir(&held).expect("the held folder");
        let holds = hold::Held {
            id: "5e551011".to_owned(),
            command: vec!["pi".to_owned()],
            folder: dir.to_owned(),
            holder: std::process::id(),
            pid: 4242,
            parked: false,
            since: "2026-11-22T06:00:00Z".to_owned(),
            windows: Vec::new(),
        };
        std::fs::write(
            held.join("5e551011.json"),
            serde_json::to_vec(&holds).expect("a record"),
        )
        .expect("the hold is kept");
        std::fs::write(held.join("5e551011.sock"), "").expect("its socket stands");
        kestrel.start_here(
            "0e50",
            json!({"session": "0e50", "owner": {"pid": 4242}}),
            true,
        );
        let skiff = Memory::default();
        let (near, far) = tokio::io::duplex(1 << 16);
        let near = end(&skiff, "skiff", near);
        let starting = Starting {
            node,
            held,
            asking: None,
            steers: dir.join("steer"),
            parked: dir.join("parked"),
            health: None,
            sources: None,
            measure: None,
            lender: None,
            gates: None,
            relays: false,
        };
        let (reading, writing) = tokio::io::split(far);
        let far = tokio::spawn(async move {
            run(
                kestrel,
                &realm("kestrel"),
                connection(reading, writing),
                None,
                Some(starting),
            )
            .await
            .map(|_| ())
        });
        (skiff, [near, far])
    }

    /// Whether `store` keeps OAR001 as the starter of `0e50`.
    fn named(store: &Memory) -> bool {
        store
            .presences()
            .iter()
            .any(|presence| presence.body[mesh::STARTED_BY_AS] == "OAR001")
    }

    // A node slow to say who started a held session holds back nothing on
    // the link: its presence goes while the ask is out, and again with the
    // starter once the node names one. On a paused clock, time moves only
    // while nothing can run, so a link holding the presence back for the
    // ask would wait out the whole of its answering time, and one that
    // doesn't waits none.
    #[tokio::test(start_paused = true)]
    async fn a_held_sessions_presence_goes_before_its_node_names_its_starter_and_again_after() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let node = dir.path().join("node.sock");
        let (naming, named_as) = watch::channel(Naming::Waiting);
        let (holding, mut held) = mpsc::unbounded_channel();
        naming_node(&node, named_as, holding);
        let (skiff, _ends) = holding_kestrel(dir.path(), node);

        held.recv().await.expect("the node hears the ask");
        let asked_at = tokio::time::Instant::now();
        until(&skiff, |store| !store.presences().is_empty()).await;
        assert!(
            asked_at.elapsed() < started::ANSWERED_WITHIN,
            "the presence goes while the ask is out, not once it is given up on"
        );
        assert_eq!(
            starter_kept(&skiff, "0e50"),
            Value::Null,
            "and before the node has said"
        );
        naming.send(Naming::Named).expect("the node is let answer");
        until(&skiff, named).await;
    }

    // A starter booked after the node's first answer is said by the next
    // minute's keep, though nothing of the presence changes to ask again.
    #[tokio::test(start_paused = true)]
    async fn a_starter_booked_after_the_first_ask_is_said_by_the_next_keep() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let node = dir.path().join("node.sock");
        let (naming, named_as) = watch::channel(Naming::Nobody);
        let (holding, mut held) = mpsc::unbounded_channel();
        naming_node(&node, named_as, holding);
        let (skiff, _ends) = holding_kestrel(dir.path(), node);

        held.recv().await.expect("the node hears the first ask");
        until(&skiff, |store| !store.presences().is_empty()).await;
        assert_eq!(
            starter_kept(&skiff, "0e50"),
            Value::Null,
            "the book names none yet"
        );
        naming
            .send(Naming::Named)
            .expect("the book's line is written");
        let mut changes = skiff.changes().expect("a memory store tells its changes");
        // Two keeps, so an ask a keep's answer outran is asked again.
        tokio::time::timeout(2 * KEEP_EVERY + PATIENCE, async {
            while !named(&skiff) {
                changes.changes.recv().await;
            }
        })
        .await
        .expect("the next keep asks again and says the starter");
    }

    #[tokio::test]
    async fn an_older_end_hears_nothing_of_machines_and_none_speaks_for_another() {
        let skiff = Memory::default();
        skiff.start_here("launcher", json!({"session": "launcher"}), true);
        let (near, far) = tokio::io::duplex(1 << 16);
        let _skiff_end = end(&skiff, "skiff", near);
        let (far_reading, mut far_writing) = tokio::io::split(far);

        let older = Hello {
            facts: false,
            starts: false,
            steers: false,
            ..realm("kestrel").hello()
        };
        send(&mut Counted::new(&mut far_writing, 0), &Frame::Hello(older))
            .await
            .expect("the far end says hello");
        let mut lines = BufReader::new(far_reading).lines();
        let heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Presence { .. })).await;
        assert!(
            !heard.iter().any(|frame| matches!(frame, Frame::Machine(_))),
            "an end that doesn't say it knows of machines hears none: {heard:?}"
        );

        let mut tern = facts::measure("tern", &facts::Sources::nowhere());
        tern.state = Readiness::Ready;
        says(
            &mut far_writing,
            &[
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(vec!["walgit".to_owned()]),
                },
                Frame::Machine(Box::new(tern)),
                present("walgit"),
            ],
        )
        .await;
        until(&skiff, |store| {
            store.presences().iter().any(|p| p.session == "walgit")
        })
        .await;
        assert!(
            skiff.machines().is_empty(),
            "kestrel can't say what tern is"
        );
    }

    /// What skiff's end says of its sessions to an end saying `parks` in
    /// its hello, while one runs, one is parked this boot, one was parked
    /// in an earlier boot and one has ended, and its pi host woke one this
    /// boot, one in an earlier boot, one that has since ended, one parked
    /// again, one whose pi has named itself and since gone, and two
    /// naming no boot, woken since this boot began and before it: each
    /// presence it sends, up to the running one, which sorts last.
    async fn presences_said(parks: bool) -> Vec<String> {
        let skiff = Memory::default();
        let boot = store::folders::boot_id().unwrap_or_default();
        let parked = |session: &str, boot: &str| {
            json!({"session": session, "state": "parked",
                   "owner": {"pid": 1, "bootId": boot}})
        };
        skiff.start_here("parked", parked("parked", &boot), false);
        skiff.start_here("rebooted", parked("rebooted", "an-earlier-boot"), false);
        skiff.start_here("ended", json!({"session": "ended", "state": "idle"}), false);
        skiff.start_here("running", json!({"session": "running"}), true);
        // As a host writes a session it woke, before its pi names itself:
        // no owner, no wake, listening, when it woke, and the boot it was
        // parked in, as parked.ts's wokenPresence does.
        let now = jiff::Timestamp::now().to_string();
        let woken = |session: &str, boot: &str| {
            json!({"session": session, "state": "listening", "boot": boot, "at": now,
                   "hosted": {"host": "lent", "conversation": session}})
        };
        let changed = |session: &str, field: &str, value: Value| {
            let mut body = woken(session, &boot);
            body[field] = value;
            skiff.start_here(session, body, false);
        };
        skiff.start_here("hosted-woken", woken("hosted-woken", &boot), false);
        let rebooted = woken("hosted-rebooted", "an-earlier-boot");
        skiff.start_here("hosted-rebooted", rebooted, false);
        changed("hosted-ended", "ended", json!("2026-12-01T05:00:00Z"));
        changed("hosted-parked", "state", json!("parked"));
        changed("hosted-owned", "owner", json!({"pid": 1, "bootId": boot}));
        let unbooted = |session: &str, at: &str| {
            let mut body = woken(session, &boot);
            if let Some(fields) = body.as_object_mut() {
                fields.remove("boot");
            }
            body["at"] = json!(at);
            skiff.start_here(session, body, false);
        };
        unbooted("hosted-unbooted", &now);
        unbooted("hosted-stale", "2000-01-01T00:00:00Z");
        let (near, far) = tokio::io::duplex(1 << 16);
        let _skiff_end = end(&skiff, "skiff", near);
        let (far_reading, mut far_writing) = tokio::io::split(far);
        let hello = Hello {
            parks,
            ..realm("tern").hello()
        };
        says(
            &mut far_writing,
            &[
                Frame::Hello(hello),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
            ],
        )
        .await;
        let mut lines = BufReader::new(far_reading).lines();
        heard_until(
            &mut lines,
            |frame| matches!(frame, Frame::Presence { session, .. } if session == "running"),
        )
        .await
        .into_iter()
        .filter_map(|frame| match frame {
            Frame::Presence { session, .. } => Some(session),
            _ => None,
        })
        .collect()
    }

    #[tokio::test]
    async fn a_session_parked_or_woken_this_boot_stands_for_an_end_that_keeps_it() {
        assert_eq!(
            presences_said(true).await,
            [
                "hosted-parked",
                "hosted-unbooted",
                "hosted-woken",
                "parked",
                "running"
            ],
            "a session parked to be woken for what is sent it is still there to send to, \
             and so is one its host woke whose pi hasn't named itself yet, though one \
             parked or woken before the machine restarted, or ended, is not"
        );
        assert_eq!(
            presences_said(false).await,
            ["hosted-unbooted", "hosted-woken", "running"],
            "an older end, which would take a parked session as running, hears only those that \
             run, a woken one among them"
        );
    }

    /// The carries skiff's node ordered, as it tells them.
    fn skiffs_carries(why: &str) -> Vec<Value> {
        vec![json!({
            "at": "2026-11-16T08:00:00Z", "by": "WCJQSG", "session": "s-harbour",
            "from": "skiff", "to": "tern", "why": why, "left": false,
        })]
    }

    #[tokio::test]
    async fn a_nodes_carries_cross_to_each_machine_it_links_and_no_further() {
        let (skiff, kestrel) = (Memory::default(), Memory::default());
        for (machine, why) in [
            ("skiff", "it needs the camera"),
            ("tern", "heard from tern"),
        ] {
            skiff
                .put_told_carries(machine, &skiffs_carries(why))
                .expect("the carries are kept");
        }
        let (near, far) = tokio::io::duplex(1 << 16);
        let _near = end(&skiff, "skiff", near);
        let _far = end(&kestrel, "kestrel", far);
        until(&kestrel, |store| {
            store.told_carries().get("skiff") == Some(&skiffs_carries("it needs the camera"))
        })
        .await;

        skiff
            .put_told_carries("skiff", &skiffs_carries("it needs the lens"))
            .expect("the carries are kept");
        until(&kestrel, |store| {
            store.told_carries().get("skiff") == Some(&skiffs_carries("it needs the lens"))
        })
        .await;
        skiff
            .put_told_carries("skiff", &[])
            .expect("the carries are let go");
        until(&kestrel, |store| store.told_carries().is_empty()).await;
        assert_eq!(
            skiff.told_carries().keys().collect::<Vec<_>>(),
            ["tern"],
            "tern's, which skiff only heard, never went on, and kestrel told of none back"
        );
    }

    /// A link no carries cross: whether skiff's end releases, the far end
    /// releases and the far end is a worker; whether the far end says it
    /// shows them; what it tells; and what the link is.
    type Unshown = ((bool, bool, bool), bool, Vec<Value>, &'static str);

    /// The links no carries cross.
    fn unshown_links() -> Vec<Unshown> {
        let many: Vec<Value> = (0..=kept::MOST_TOLD)
            .flat_map(|_| skiffs_carries("one too many"))
            .collect();
        vec![
            (
                (false, false, false),
                false,
                skiffs_carries("older"),
                "an older end",
            ),
            (
                (true, false, false),
                true,
                skiffs_carries("lent"),
                "a link releasing a lent machine",
            ),
            (
                (false, true, false),
                true,
                skiffs_carries("lent"),
                "a lent machine's link",
            ),
            (
                (false, false, true),
                true,
                skiffs_carries("a worker"),
                "a worker's link",
            ),
            (
                (false, false, false),
                true,
                many,
                "an end telling of too many",
            ),
        ]
    }

    #[tokio::test]
    async fn no_carries_cross_unless_both_ends_show_them_and_neither_is_lent_or_a_worker() {
        for ((releases, far_releases, worker), shows, told, said) in unshown_links() {
            let skiff = Memory::default();
            skiff.start_here("launcher", json!({"session": "launcher"}), true);
            skiff
                .put_told_carries("skiff", &skiffs_carries("it needs the camera"))
                .expect("the carries are kept");
            let (near, far) = tokio::io::duplex(1 << 20);
            let store = skiff.clone();
            let _skiff_end = tokio::spawn(async move {
                let (reading, writing) = tokio::io::split(near);
                let connection = Connection {
                    releases,
                    worker,
                    ..connection(reading, writing)
                };
                run(store, &realm("skiff"), connection, None, None).await
            });
            let (far_reading, mut far_writing) = tokio::io::split(far);
            let hello = Hello {
                shows,
                releases: far_releases,
                ..realm("kestrel").hello()
            };
            send(&mut Counted::new(&mut far_writing, 0), &Frame::Hello(hello))
                .await
                .expect("the far end says hello");
            let mut lines = BufReader::new(far_reading).lines();
            let heard =
                heard_until(&mut lines, |frame| matches!(frame, Frame::Presence { .. })).await;
            let crossed = heard
                .iter()
                .any(|frame| matches!(frame, Frame::Carries { .. }));
            assert_eq!(crossed, said.ends_with("too many"), "{said}: {heard:?}");

            says(
                &mut far_writing,
                &[
                    Frame::Have {
                        messages: Vec::new(),
                        living: Some(vec!["walgit".to_owned()]),
                    },
                    Frame::Carries { carries: told },
                    present("walgit"),
                ],
            )
            .await;
            until(&skiff, |store| {
                store.presences().iter().any(|p| p.session == "walgit")
            })
            .await;
            assert_eq!(
                skiff.told_carries().keys().collect::<Vec<_>>(),
                ["skiff"],
                "{said}: what kestrel told is refused, and the link carries on"
            );
        }
    }

    #[tokio::test]
    async fn a_sessions_changes_are_carried_with_it_and_go_when_it_ends() {
        let skiff = Memory::default();
        let kestrel = Memory::default();
        let change = |subject: &str| {
            json!({"kind": "change", "subject": subject, "since": "s",
                   "until": "2999-01-01T00:00:00.000Z"})
        };
        let leases_of = |store: &Memory| -> Vec<Value> {
            store
                .holdings()
                .iter()
                .filter(|holding| holding["machine"] == "kestrel")
                .flat_map(|holding| holding["leases"].as_array().cloned().unwrap_or_default())
                .collect()
        };
        kestrel.start_here("walgit", json!({"session": "walgit"}), true);
        kestrel.hold_here(
            "walgit",
            json!({"session": "walgit", "leases": [change("core.nix:flake.nix")]}),
        );

        let _link = linked(&skiff, &kestrel, 1 << 16);
        until(&skiff, |store| leases_of(store).len() == 1).await;
        assert_eq!(
            leases_of(&skiff)[0]["subject"],
            "core.nix:flake.nix",
            "the Mac session's change is held here, marked as the Mac's"
        );

        kestrel.hold_here("walgit", json!({"session": "walgit", "leases": []}));
        until(&skiff, |store| leases_of(store).is_empty()).await;

        kestrel.hold_here(
            "walgit",
            json!({"session": "walgit", "leases": [change("mycelium:src/mesh.rs")]}),
        );
        until(&skiff, |store| leases_of(store).len() == 1).await;
        kestrel.start_here("walgit", json!({"session": "walgit"}), false);
        until(&skiff, |store| store.holdings().is_empty()).await;
    }

    #[tokio::test]
    async fn what_a_session_landed_crosses_with_its_presence() {
        let skiff = Memory::default();
        let kestrel = Memory::default();
        let landings = json!([{"at": "2026-11-01T13:58:00Z", "ref": "shop/world#2351158",
            "what": "a provider makes machines", "person": "the swarm borrows a machine"}]);
        kestrel.start_here(
            "walgit",
            json!({"session": "walgit", "addresses": ["NTQHL6"],
                   "at": "2026-11-01T14:00:00Z", "landings": landings}),
            true,
        );

        let _link = linked(&skiff, &kestrel, 1 << 16);
        until(&skiff, |store| !store.presences().is_empty()).await;
        let carried =
            mesh::session(&skiff.presences()[0], "skiff").expect("the Mac session reads here");
        assert_eq!(
            serde_json::to_value(&carried.landings).expect("landings write"),
            landings,
            "the Mac session's landings read here as it said them"
        );
    }

    #[tokio::test]
    async fn a_link_coming_back_says_which_sessions_out_of_reach_still_run() {
        let skiff = Memory::default();
        let kestrel = Memory::default();
        skiff.start_here("launcher", json!({"session": "launcher"}), true);
        skiff.start_here("done", json!({"session": "done"}), true);
        let (near, far) = linked(&skiff, &kestrel, 1 << 16);
        until(&kestrel, |store| store.presences().len() == 2).await;
        near.abort();
        far.await
            .expect("the Mac's end runs to its end")
            .expect("a dropped link ends quietly");
        assert!(
            kestrel
                .presences()
                .iter()
                .all(|p| p.unreachable_since.is_some()),
            "both are out of reach: {:?}",
            kestrel.presences()
        );

        skiff.start_here("done", json!({"session": "done"}), false);
        let _back = linked(&skiff, &kestrel, 1 << 16);
        until(&kestrel, |store| {
            matches!(
                store.presences().as_slice(),
                [one] if one.session == "launcher" && one.unreachable_since.is_none()
            )
        })
        .await;
    }

    #[tokio::test]
    async fn an_end_that_names_no_living_sessions_has_every_one_out_of_reach_let_go() {
        let skiff = Memory::default();
        skiff
            .put_presence("walgit", "kestrel", &json!({"session": "walgit"}))
            .expect("a copy is kept");
        store::out_of_reach(&skiff, "kestrel", now(), Some(now()));
        let (near, far) = tokio::io::duplex(1 << 16);
        let _skiff_end = end(&skiff, "skiff", near);
        let (_far_reading, mut far_writing) = tokio::io::split(far);
        // As an end older than naming its living sessions says it.
        for line in [
            serde_json::to_string(&Frame::Hello(realm("kestrel").hello())).expect("a frame"),
            r#"{"Have":{"messages":[]}}"#.to_owned(),
        ] {
            far_writing
                .write_all(format!("{line}\n").as_bytes())
                .await
                .expect("the far end sends");
        }
        until(&skiff, |store| store.presences().is_empty()).await;
    }

    #[tokio::test]
    async fn a_machine_out_of_reach_is_ready_once_linked_though_it_says_nothing_of_itself() {
        let skiff = Memory::default();
        let mut kept = facts::measure("kestrel", &facts::Sources::nowhere());
        kept.state = Readiness::Unreachable;
        skiff.put_machine(&kept).expect("a record from before");
        let (near, far) = tokio::io::duplex(1 << 16);
        let _skiff_end = end(&skiff, "skiff", near);
        let (_far_reading, mut far_writing) = tokio::io::split(far);
        // As a node that has stopped measuring says it: its hello alone.
        let hello =
            serde_json::to_string(&Frame::Hello(realm("kestrel").hello())).expect("a frame");
        far_writing
            .write_all(format!("{hello}\n").as_bytes())
            .await
            .expect("the far end sends");
        until(&skiff, |store| {
            store
                .machines()
                .iter()
                .any(|one| one.name == "kestrel" && one.state == Readiness::Ready)
        })
        .await;
    }

    #[tokio::test]
    async fn a_newer_link_to_a_machine_already_linked_takes_over_from_the_older() {
        let skiff = Memory::default();
        let kestrel = Memory::default();
        kestrel.start_here("walgit", json!({"session": "walgit"}), true);
        let (first, _first_far) = linked(&skiff, &kestrel, 1 << 16);
        until(&skiff, |store| !store.presences().is_empty()).await;

        let _second = linked(&skiff, &kestrel, 1 << 16);
        // Asked to let go, the older end ends within a look, so one still
        // running past the patience never was, and fails here rather than
        // holding the run.
        let ended = tokio::time::timeout(PATIENCE, first)
            .await
            .expect("the first link's end lets its claim go in time")
            .expect("the first link's end runs to its end");
        // Kestrel's older end is taken over too, and closes its stream,
        // so skiff's may hear it leave before it sees the newer claim.
        assert!(
            ended.as_ref().map_or_else(
                |why| why
                    .to_string()
                    .contains("a newer link with kestrel took over"),
                |()| true
            ),
            "the older end lets its claim go, as one whose other end is gone: {ended:?}"
        );
        until(&skiff, |store| {
            matches!(
                store.presences().as_slice(),
                [one] if one.session == "walgit" && one.unreachable_since.is_none()
            )
        })
        .await;
    }

    #[tokio::test(start_paused = true)]
    async fn a_write_the_other_end_never_takes_ends_the_link() {
        let (mut near, _far) = tokio::io::duplex(8);
        let sent = send(
            &mut Counted::new(&mut near, 0),
            &Frame::Hello(realm("kestrel").hello()),
        )
        .await;
        assert!(
            sent.as_ref()
                .is_err_and(|why| why.kind() == io::ErrorKind::TimedOut),
            "a link held in a write ends as one silent would: {sent:?}"
        );
    }

    #[tokio::test]
    async fn another_realm_is_refused_before_anything_crosses() {
        let skiff = Memory::default();
        said(&skiff, &recent(0, "WCJQSG", 0), "@20KSI7");
        skiff.start_here("launcher", json!({"session": "launcher"}), true);
        let (near, far) = tokio::io::duplex(1 << 16);
        let skiff_end = end(&skiff, "skiff", near);

        let (far_reading, mut far_writing) = tokio::io::split(far);
        let personal = Hello {
            machine: "tern".to_owned(),
            realm: "personal".to_owned(),
            version: VERSION,
            facts: true,
            starts: true,
            steers: true,
            releases: false,
            updates: true,
            runs: true,
            carries: true,
            shows: true,
            ends: true,
            ends_starts: true,
            ends_orphans: true,
            reopens: true,
            lends: true,
            parks: true,
            plain_runs: true,
            hands: true,
            patches: false,
            takes: true,
        };
        send(
            &mut Counted::new(&mut far_writing, 0),
            &Frame::Hello(personal),
        )
        .await
        .expect("the far end says hello");
        let refused = skiff_end.await.expect("skiff's end runs to its end");
        assert!(refused.is_err(), "skiff refuses the personal realm");

        let mut heard = Vec::new();
        let mut lines = BufReader::new(far_reading).lines();
        while let Some(line) = lines.next_line().await.expect("the pipe reads") {
            heard.push(serde_json::from_str::<Frame>(&line).expect("a frame"));
        }
        assert!(
            matches!(heard.as_slice(), [Frame::Hello(_)]),
            "only skiff's hello crossed: {heard:?}"
        );
    }

    #[tokio::test]
    async fn a_carry_is_taken_only_as_the_asking_node_saw_the_person_ask_it() {
        let (near, far) = tokio::io::duplex(1 << 16);
        let (reading, writing) = tokio::io::split(near);
        let proven = Proven {
            by: realm("skiff"),
            far: "kestrel".to_owned(),
        };
        let skiff = Memory::default();
        let skiff_end = tokio::spawn(async move {
            run(skiff, &proven, connection(reading, writing), None, None).await
        });
        let (far_reading, mut far_writing) = tokio::io::split(far);
        send(
            &mut Counted::new(&mut far_writing, 0),
            &Frame::Hello(realm("kestrel").hello()),
        )
        .await
        .expect("the far end says hello");
        let mut lines = BufReader::new(far_reading).lines();
        let mut answer = async |ask: u64, checked: bool| {
            let carry = Frame::Carry {
                ask,
                quest: "QEST-20261115-HARBOR".to_owned(),
                to: "kestrel".to_owned(),
                checked,
            };
            send(&mut Counted::new(&mut far_writing, 0), &carry)
                .await
                .expect("it asks");
            loop {
                let line = lines.next_line().await.expect("the pipe reads");
                let line = line.expect("skiff answers before it ends");
                if let Frame::Started {
                    ask: answered,
                    reply,
                } = serde_json::from_str(&line).expect("a frame")
                    && answered == ask
                {
                    return reply;
                }
            }
        };
        assert_eq!(
            tokio::time::timeout(PATIENCE, answer(1, false))
                .await
                .expect("in time"),
            Err(
                "kestrel didn't say it saw the person ask, so skiff carries none of \
                 QEST-20261115-HARBOR's sessions for it"
                    .to_owned()
            ),
            "a carry its asking node didn't vouch for as the person's is refused"
        );
        assert_eq!(
            tokio::time::timeout(PATIENCE, answer(2, true))
                .await
                .expect("in time"),
            Err("skiff carries no sessions over this link".to_owned()),
            "one it vouched for goes on to what this end can carry"
        );
        drop(far_writing);
        skiff_end.abort();
    }

    /// A node on `socket` that passes each request it is asked on to what
    /// it returns, and answers each that it starts nothing.
    fn keeping_node(
        socket: &std::path::Path,
    ) -> (
        tokio::task::JoinHandle<()>,
        mpsc::UnboundedReceiver<crate::wire::Request>,
    ) {
        let listener = tokio::net::UnixListener::bind(socket).expect("the node listens");
        let (asked, heard) = mpsc::unbounded_channel();
        let node = tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let (reading, mut writing) = stream.into_split();
                let Ok(Some(line)) = BufReader::new(reading).lines().next_line().await else {
                    continue;
                };
                if let Ok(request) = serde_json::from_str(&line) {
                    let _ = asked.send(request);
                }
                let reply: Reply = Err("it starts nothing".to_owned());
                let mut said = serde_json::to_vec(&reply).expect("a reply");
                said.push(b'\n');
                writing.write_all(&said).await.expect("the node answers");
            }
        });
        (node, heard)
    }

    #[tokio::test]
    async fn a_node_that_went_before_answering_a_take_of_mycelium_is_said_to_restart() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("work.sock");
        let listener = tokio::net::UnixListener::bind(&socket).expect("the node listens");
        let node = tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                // It hears the ask, then goes before it answers.
                let _ = BufReader::new(stream).lines().next_line().await;
            }
        });
        let asked = |node: &std::path::Path, kind| {
            let take = crate::take::Take {
                kind,
                path: "/nix/store/abc-build".into(),
            };
            let between = ("kestrel".to_owned(), "tern".to_owned());
            starts::take(node.to_owned(), between, take)
        };
        let said = asked(&socket, crate::take::Kind::Mycelium).await;
        assert!(
            matches!(&said, Ok(Response::Taken(taken))
                if taken["ended"] == "restarting" && taken["path"] == "/nix/store/abc-build"),
            "a node taking mycelium stops to restart, so its end answers for it: {said:?}"
        );
        let said = asked(&socket, crate::take::Kind::Harness).await;
        assert!(
            said.as_ref()
                .is_err_and(|why| why.starts_with("its node didn't answer the take: ")),
            "a harness restarts no node, so one that went is said to have: {said:?}"
        );
        let nowhere = dir.path().join("gone.sock");
        let said = asked(&nowhere, crate::take::Kind::Mycelium).await;
        assert!(
            said.as_ref()
                .is_err_and(|why| why.starts_with("its node didn't answer the take: ")),
            "a machine whose node was never asked restarts on nothing: {said:?}"
        );
        node.abort();
    }

    /// The start kestrel asks skiff's end of a link, marked as the
    /// person's carry, as skiff's node is handed it, the end judging
    /// kestrel by `membership`, with whether the end says its key proved
    /// kestrel.
    async fn a_carry_as_handed_on(membership: impl Membership + 'static) -> (Start, bool) {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("node.sock");
        let (_node, mut heard) = keeping_node(&socket);
        let (near, far) = tokio::io::duplex(1 << 16);
        let (reading, writing) = tokio::io::split(near);
        let starting = Starting {
            node: socket,
            held: dir.path().join("held"),
            asking: None,
            steers: dir.path().join("steer"),
            parked: dir.path().join("parked"),
            health: None,
            sources: None,
            measure: None,
            lender: None,
            gates: None,
            relays: false,
        };
        let skiff_end = tokio::spawn(async move {
            run(
                Memory::default(),
                &membership,
                connection(reading, writing),
                None,
                Some(starting),
            )
            .await
            .map(|_| ())
        });
        let (_far_reading, mut far_writing) = tokio::io::split(far);
        let start: Start =
            serde_json::from_value(json!({"work": {}, "command": ["pi"], "carries": true}))
                .expect("a start");
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("kestrel").hello()),
                Frame::Start { ask: 1, start },
            ],
        )
        .await;
        // The end asks its node what this machine is too, which isn't
        // what this is about.
        let relayed = async {
            loop {
                match heard.recv().await {
                    Some(crate::wire::Request::Relayed {
                        from,
                        start,
                        proven,
                    }) => break (from, start, proven),
                    Some(_) => {}
                    None => panic!("its node is asked to start it"),
                }
            }
        };
        let (from, start, proven) = tokio::time::timeout(PATIENCE, relayed)
            .await
            .expect("its node is asked in time");
        skiff_end.abort();
        assert_eq!(from, "kestrel", "from the machine that asked");
        (start, proven)
    }

    /// The end of h-1 kestrel asks skiff's end of a link for its starter
    /// OSPREY, the end judging kestrel by `membership`: what skiff's end
    /// answers, and the starter's end skiff's node is asked, if any.
    async fn a_starters_end_as_handed_on(
        membership: impl Membership + 'static,
    ) -> (Reply, Option<crate::wire::Request>) {
        let by = hold::end::Asker::Starter("OSPREY".to_owned());
        an_end_as_handed_on(membership, by).await
    }

    /// As [`a_starters_end_as_handed_on`], kestrel asking it for `by`.
    async fn an_end_as_handed_on(
        membership: impl Membership + 'static,
        by: hold::end::Asker,
    ) -> (Reply, Option<crate::wire::Request>) {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("node.sock");
        let (_node, mut heard) = keeping_node(&socket);
        let (near, far) = tokio::io::duplex(1 << 16);
        let (reading, writing) = tokio::io::split(near);
        let starting = Starting {
            node: socket,
            held: dir.path().join("held"),
            asking: None,
            steers: dir.path().join("steer"),
            parked: dir.path().join("parked"),
            health: None,
            sources: None,
            measure: None,
            lender: None,
            gates: None,
            relays: false,
        };
        let skiff_end = tokio::spawn(async move {
            run(
                Memory::default(),
                &membership,
                connection(reading, writing),
                None,
                Some(starting),
            )
            .await
            .map(|_| ())
        });
        let (far_reading, mut far_writing) = tokio::io::split(far);
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("kestrel").hello()),
                Frame::End {
                    ask: 1,
                    held: "h-1".to_owned(),
                    by,
                },
            ],
        )
        .await;
        let mut lines = BufReader::new(far_reading).lines();
        let answered = async {
            loop {
                let line = lines.next_line().await.expect("the pipe reads");
                let line = line.expect("skiff answers");
                if let Ok(Frame::Started { ask: 1, reply }) = serde_json::from_str(&line) {
                    break reply;
                }
            }
        };
        let reply = tokio::time::timeout(PATIENCE, answered)
            .await
            .expect("skiff answers in time");
        skiff_end.abort();
        // The end asks its node what this machine is too, which isn't
        // what this is about.
        let mut ended = None;
        while let Ok(request) = heard.try_recv() {
            if let crate::wire::Request::EndStart { .. } | crate::wire::Request::EndOrphan { .. } =
                request
            {
                ended = Some(request);
            }
        }
        (reply, ended)
    }

    // Council F12 on #609: an ended starter's end passed to its
    // orchestrator goes to the node as the starter's end does, carrying
    // who it passed to and the word on its tree, so the node bars it.
    #[tokio::test]
    async fn an_orphans_end_goes_to_the_node_with_who_it_passed_to() {
        let orphaned = hold::end::Orphaned {
            starter: "OSPREY".to_owned(),
            ender: "WCJQSG".to_owned(),
            hypha: "QEST-20261120-OSPREY".to_owned(),
            tree: hold::end::Tree::Clean,
        };
        let proven = Proven {
            by: realm("skiff"),
            far: "kestrel".to_owned(),
        };
        let by = hold::end::Asker::Orphaned(orphaned.clone());
        let (reply, ended) = an_end_as_handed_on(proven, by).await;
        assert_eq!(
            reply,
            Err("it starts nothing".to_owned()),
            "the node's answer"
        );
        assert_eq!(
            ended,
            Some(crate::wire::Request::EndOrphan {
                held: "h-1".to_owned(),
                from: "kestrel".to_owned(),
                orphaned: orphaned.clone(),
            })
        );
        let by = hold::end::Asker::Orphaned(orphaned);
        let (reply, ended) = an_end_as_handed_on(realm("skiff"), by).await;
        assert!(
            reply.is_err_and(|why| why.contains("only when asked over a link its key proved")),
            "an unproven end is refused"
        );
        assert_eq!(ended, None, "its node is never asked");
    }

    // Only the node judges a starter's end, by its own book of starts, and
    // only where the link proved the machine asking, whose name it takes.
    #[tokio::test]
    async fn a_starters_end_goes_to_the_node_only_over_a_link_proven_to_be_its_machine() {
        let proven = Proven {
            by: realm("skiff"),
            far: "kestrel".to_owned(),
        };
        let (reply, ended) = a_starters_end_as_handed_on(proven).await;
        assert_eq!(
            reply,
            Err("it starts nothing".to_owned()),
            "the node's answer"
        );
        assert_eq!(
            ended,
            Some(crate::wire::Request::EndStart {
                held: "h-1".to_owned(),
                from: "kestrel".to_owned(),
                cell: "OSPREY".to_owned(),
            })
        );
        let (reply, ended) = a_starters_end_as_handed_on(realm("skiff")).await;
        assert_eq!(
            reply,
            Err(
                "skiff ends a start for its starter only when asked over a link its key \
                 proved, which this one isn't"
                    .to_owned()
            )
        );
        assert_eq!(ended, None, "its node is never asked");
    }

    #[tokio::test]
    async fn a_carrys_mark_passes_only_over_a_link_proven_to_be_its_machine() {
        let proven = Proven {
            by: realm("skiff"),
            far: "kestrel".to_owned(),
        };
        assert_eq!(
            a_carry_as_handed_on(proven).await,
            (a_carry(true), true),
            "a proven end passes the mark on, and says its key proved the machine"
        );
        assert_eq!(
            a_carry_as_handed_on(realm("skiff")).await,
            (a_carry(false), false),
            "one whose other end is unproven clears it, and says no key proved it"
        );
    }

    /// The path of a build of mycelium, spelled as a store path is.
    fn a_build() -> String {
        format!("/nix/store/{}-mycelium", "a".repeat(32))
    }

    /// A take of a build of mycelium, as tern asks it as 1, saying whose
    /// node was asked it as `from`.
    fn a_take(from: &str) -> Frame {
        a_take_of(from, &a_build())
    }

    /// A take of mycelium at `path`, as tern asks it as 1, saying whose
    /// node was asked it as `from`.
    fn a_take_of(from: &str, path: &str) -> Frame {
        Frame::Take {
            ask: 1,
            from: from.to_owned(),
            kind: crate::take::Kind::Mycelium,
            path: path.into(),
        }
    }

    /// The `take` tern asks kestrel's end of a link, the end judging tern
    /// by `membership`: what kestrel's end answers, and the take
    /// kestrel's node is asked, if any.
    async fn a_take_as_handed_on(
        membership: impl Membership + 'static,
        take: Frame,
    ) -> (Reply, Option<crate::wire::Request>) {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("node.sock");
        let (_node, mut heard) = keeping_node(&socket);
        let (near, far) = tokio::io::duplex(1 << 16);
        let (reading, writing) = tokio::io::split(near);
        let starting = Starting {
            node: socket,
            held: dir.path().join("held"),
            asking: None,
            steers: dir.path().join("steer"),
            parked: dir.path().join("parked"),
            health: None,
            sources: None,
            measure: None,
            lender: None,
            gates: None,
            relays: false,
        };
        let kestrel_end = tokio::spawn(async move {
            run(
                Memory::default(),
                &membership,
                connection(reading, writing),
                None,
                Some(starting),
            )
            .await
            .map(|_| ())
        });
        let (far_reading, mut far_writing) = tokio::io::split(far);
        says(
            &mut far_writing,
            &[Frame::Hello(realm("tern").hello()), take],
        )
        .await;
        let mut lines = BufReader::new(far_reading).lines();
        let answered = async {
            loop {
                let line = lines.next_line().await.expect("the pipe reads");
                let line = line.expect("kestrel answers");
                if let Ok(Frame::Started { ask: 1, reply }) = serde_json::from_str(&line) {
                    break reply;
                }
            }
        };
        let reply = tokio::time::timeout(PATIENCE, answered)
            .await
            .expect("kestrel answers in time");
        kestrel_end.abort();
        // The end asks its node what this machine is too, which isn't
        // what this is about.
        let mut taken = None;
        while let Ok(request) = heard.try_recv() {
            if let crate::wire::Request::Take { .. } = request {
                taken = Some(request);
            }
        }
        (reply, taken)
    }

    // A take lets a link's key cause a new build to run on a machine, so
    // only the machine the key proved asks it, of this machine itself.
    #[tokio::test]
    async fn a_take_goes_to_the_node_only_from_the_machine_its_key_proved_asked() {
        let proven = || Proven {
            by: realm("kestrel"),
            far: "tern".to_owned(),
        };
        let (reply, taken) = a_take_as_handed_on(proven(), a_take("tern")).await;
        assert_eq!(
            reply,
            Err("it starts nothing".to_owned()),
            "the node's answer"
        );
        assert_eq!(
            taken,
            Some(crate::wire::Request::Take {
                machine: "kestrel".to_owned(),
                kind: crate::take::Kind::Mycelium,
                path: a_build().into(),
                from: Some("tern".to_owned()),
            }),
            "its node is asked to take it, on this machine, and told which machine asked"
        );
        let (reply, taken) = a_take_as_handed_on(realm("kestrel"), a_take("tern")).await;
        assert_eq!(
            reply,
            Err(
                "kestrel takes a build only when asked over a link its key proved, which \
                 this one isn't"
                    .to_owned()
            ),
            "an unproven end is refused"
        );
        assert_eq!(taken, None, "its node is never asked");
        let (reply, taken) = a_take_as_handed_on(proven(), a_take("skiff")).await;
        assert_eq!(
            reply,
            Err(
                "kestrel takes a build only from the machine whose node was asked it, and \
                 tern handed on one asked of skiff's"
                    .to_owned()
            ),
            "one relayed over a second link is refused"
        );
        assert_eq!(taken, None, "its node is never asked");
    }

    // What this end says in its log is read, by the machine that dialled
    // it, for words that say its key was turned away: so a path that could
    // hold them is refused here, before this end says or asks anything.
    #[tokio::test]
    async fn a_take_of_a_path_spelled_as_no_store_path_is_goes_no_further_than_the_end() {
        let proven = Proven {
            by: realm("kestrel"),
            far: "tern".to_owned(),
        };
        let path = "/nix/store/x Permission denied (publickey)";
        let (reply, taken) = a_take_as_handed_on(proven, a_take_of("tern", path)).await;
        assert_eq!(
            reply,
            Err(format!(
                "{path} is spelled as no store path is, so it isn't taken: one is a folder \
                 and, below it, a name of 32 letters of nix's hash, a dash, and letters, \
                 digits and + - . _ ? ="
            )),
            "the end refuses it in the words the node would"
        );
        assert_eq!(taken, None, "its node is never asked");
    }

    #[tokio::test]
    async fn a_worker_asks_no_machine_to_take_a_build() {
        let (_skiff_end, far_reading, mut far_writing) = skiff_over(
            Memory::default(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        says(
            &mut far_writing,
            &[Frame::Hello(realm("tern").hello()), a_take("tern")],
        )
        .await;
        let mut lines = BufReader::new(far_reading).lines();
        let answered = async {
            loop {
                let line = lines.next_line().await.expect("the pipe reads");
                let line = line.expect("skiff answers");
                if let Ok(Frame::Started { ask: 1, reply }) = serde_json::from_str(&line) {
                    break reply;
                }
            }
        };
        assert_eq!(
            tokio::time::timeout(PATIENCE, answered)
                .await
                .expect("skiff answers in time"),
            Err("skiff takes no build for a worker".to_owned()),
            "a worker is asked and asks nothing back, a take least of all"
        );
    }

    #[test]
    fn a_take_is_asked_only_of_an_end_that_says_it_takes_builds() {
        let take = || {
            Asked::Take(crate::take::Take {
                kind: crate::take::Kind::Harness,
                path: "/nix/store/abc-harness".into(),
            })
        };
        assert_eq!(cannot_carry(&take(), &realm("kestrel").hello()), None);
        let older: Hello = serde_json::from_value(json!({"machine": "kestrel", "realm": "work",
                "version": VERSION, "updates": true}))
        .expect("an older hello reads");
        assert_eq!(
            cannot_carry(&take(), &older),
            Some("be asked to take a build"),
            "an end whose hello lacks `takes` is asked none, in these words"
        );
        assert_eq!(
            cannot_carry(&Asked::Update, &older),
            None,
            "it is still asked to update"
        );
    }

    /// kestrel's start as skiff's node is handed it, pinned there, its
    /// carry's mark kept as `carries` says.
    fn a_carry(carries: bool) -> Start {
        let mut start: Start =
            serde_json::from_value(json!({"work": {}, "command": ["pi"]})).expect("a start");
        start
            .work
            .needs
            .push(crate::placement::Need::Machine("skiff".to_owned()));
        start.may_cost = false;
        start.carries = carries;
        start
    }

    // A machine said stopped that said hello, refused for its version,
    // read stopped still, so the refusal that wants a look was never said.
    #[tokio::test]
    async fn a_machine_refused_for_its_version_is_kept_as_why_until_it_links() {
        let skiff = Memory::default();
        skiff
            .put_machine(&Machine {
                state: Readiness::Stopped,
                stopped: Some(facts::Stopped {
                    since: 1_796_180_000,
                    said: 1_796_180_000,
                    by: "kestrel is TERMINATED".to_owned(),
                }),
                declared: Some(crate::declared::Declared::default()),
                ..facts::measure("kestrel", &facts::Sources::nowhere())
            })
            .expect("kestrel is kept stopped");
        let (near, far) = tokio::io::duplex(1 << 16);
        let skiff_end = end(&skiff, "skiff", near);
        let (_far_reading, mut far_writing) = tokio::io::split(far);
        let newer = Hello {
            version: VERSION + 1,
            ..realm("kestrel").hello()
        };
        send(&mut Counted::new(&mut far_writing, 0), &Frame::Hello(newer))
            .await
            .expect("the far end says hello");
        let refused = skiff_end.await.expect("skiff's end runs to its end");
        let why = refused
            .expect_err("skiff refuses another version")
            .to_string();
        assert_eq!(
            skiff.link_refused("kestrel"),
            Some(why),
            "the store keeps why, as the link said it"
        );
        let kestrel = skiff
            .machines()
            .into_iter()
            .find(|one| one.name == "kestrel")
            .expect("kestrel stays among the machines");
        assert_eq!(
            (kestrel.state, kestrel.stopped),
            (Readiness::Unreachable, None),
            "one that said hello runs, so it is no longer stopped"
        );

        let kestrel = Memory::default();
        kestrel.start_here("walgit", json!({"session": "walgit"}), true);
        let _linked = linked(&skiff, &kestrel, 1 << 16);
        // Its sessions cross only once the link is admitted.
        until(&skiff, |store| !store.presences().is_empty()).await;
        assert_eq!(
            skiff.link_refused("kestrel"),
            None,
            "a link admitted ends the refusal"
        );
    }

    #[tokio::test]
    async fn a_record_the_store_refuses_is_skipped_and_the_link_carries_on() {
        let skiff = Memory::default();
        let (near, far) = tokio::io::duplex(1 << 16);
        let _skiff_end = end(&skiff, "skiff", near);
        let (_far_reading, mut far_writing) = tokio::io::split(far);

        let good = recent(0, "20KSI7", 0);
        let frames = [
            Frame::Hello(realm("kestrel").hello()),
            Frame::Message {
                id: "../escape".to_owned(),
                body: json!({"id": "../escape"}),
            },
            Frame::Message {
                id: recent(0, "20KSI7", 1),
                body: json!({"id": "another"}),
            },
            Frame::Presence {
                session: "launcher".to_owned(),
                body: json!({"session": "not-launcher"}),
                leases: None,
                held: None,
                started_by: None,
            },
            Frame::Message {
                id: good.clone(),
                body: json!({"id": good, "to": ["@WCJQSG"]}),
            },
        ];
        says(&mut far_writing, &frames).await;
        until(&skiff, |store| store.message(&good).is_some()).await;
        assert_eq!(
            skiff.message_ids(0),
            [good],
            "only the good message was kept"
        );
        assert!(
            skiff.presences().is_empty(),
            "the presence naming another session was refused"
        );
    }

    #[tokio::test]
    async fn a_shared_quests_record_is_carried_both_ways() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = |machine: &str| Places {
            quests: dir.path().join(machine).join("quests"),
            scratch: dir.path().join(machine).join("scratch"),
            home: dir.path().join(machine).join("home"),
            state: dir.path().join(machine).join("state"),
        };
        let (here, there) = (places("skiff"), places("kestrel"));
        let quest = "QEST-20261013-4UHC5Q";
        let ours = here.quests.join(quest).join("README.md");
        let theirs = there.quests.join(quest).join("README.md");
        std::fs::create_dir_all(here.quests.join(quest)).expect("the quest made");
        std::fs::write(&ours, "# Shared\n").expect("its README written");
        here.ledgers()
            .hold(quest)
            .expect("its ledger held")
            .keep()
            .expect("the quest shared");

        let (skiff, kestrel) = (Memory::default(), Memory::default());
        let (near, far) = tokio::io::duplex(1 << 16);
        let _near = sharing_end(&skiff, "skiff", near, Some(here));
        let _far = sharing_end(&kestrel, "kestrel", far, Some(there));

        until_file(&theirs, "# Shared\n").await;
        std::fs::write(&theirs, "# Changed there\n").expect("changed on the far end");
        until_file(&ours, "# Changed there\n").await;
    }

    #[test]
    fn what_was_sent_into_a_silent_link_is_within_the_next_links_reach() {
        let store = Memory::default();
        let minute = millis(KEEP_EVERY);
        let began = now() - 30 * minute;
        let hearing = Hearing {
            watched: true,
            heard: now() - 3 * minute,
            began: Some(began),
            caught_up: Some(began + minute),
        };
        store
            .mark_linked("kestrel", hearing.linked_until())
            .expect("a memory store marks");
        let reach = reach_start(&store, "kestrel");
        assert_eq!(
            reach,
            hearing.heard - minute,
            "a message sent after the other end went quiet, or the minute before, which may \
             not have crossed, is offered again, and no earlier"
        );

        let dropped_again = Hearing {
            heard: now(),
            began: Some(hearing.linked_until()),
            caught_up: Some(now()),
            ..hearing
        };
        assert_eq!(
            dropped_again.linked_until(),
            hearing.heard,
            "a link dropped before its catch-up stood a keep leaves the mark it began from"
        );
        let never_caught_up = Hearing {
            caught_up: None,
            ..dropped_again
        };
        assert_eq!(
            never_caught_up.linked_until(),
            hearing.heard,
            "and so does one that never caught up"
        );
        let first = Hearing {
            began: None,
            ..never_caught_up
        };
        assert_eq!(
            first.linked_until(),
            first.heard,
            "the first link two machines ever had reaches from when it was last heard"
        );
    }

    #[test]
    fn a_link_admitted_keeps_the_mark_its_reach_comes_from() {
        let store = Memory::default();
        admitted(&store, "kestrel", false).expect("a memory store admits");
        let first = store
            .linked_until("kestrel")
            .expect("a first link is marked");
        assert!(
            (0..millis(KEEP_EVERY)).contains(&(now() - first)),
            "a machine never linked is marked as of now"
        );
        let days_ago = now() - 2 * millis(REACH) / 7;
        store
            .mark_linked("kestrel", days_ago)
            .expect("a memory store marks");
        admitted(&store, "kestrel", false).expect("a memory store admits");
        assert_eq!(
            store.linked_until("kestrel"),
            Some(days_ago),
            "a link admitted leaves the mark it reaches from, so a node killed before its \
             first keep loses nothing"
        );
    }

    // A worker's link is one by its way in, from its admission, so a
    // worker that never says what its machine is still reads as a
    // worker, though a record kept from before says it is none.
    #[tokio::test]
    async fn a_worker_saying_nothing_of_its_machine_is_one_from_its_admission() {
        let skiff = Memory::default();
        let mut kept = crate::placement::tests::machine("tern", "linux", 32, &[]);
        kept.worker = false;
        skiff.put_machine(&kept).expect("a record from before");
        let (_skiff_end, _far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        says(&mut far_writing, &[Frame::Hello(realm("tern").hello())]).await;
        // The mark that moves is told, so this waits on the change.
        until(&skiff, |store| {
            store
                .machines()
                .iter()
                .any(|machine| machine.name == "tern" && machine.worker)
        })
        .await;
    }

    /// Each link's admission says whether its machine is a worker, either
    /// way, so an earlier link's mark doesn't outlive a later one's.
    #[test]
    fn an_admission_says_a_worker_either_way() {
        let store = Memory::default();
        store.mark_worker("kestrel", true);
        admitted(&store, "kestrel", false).expect("a memory store admits");
        assert!(
            !store.is_worker("kestrel"),
            "one let in as none is none, whatever an earlier link said"
        );
        admitted(&store, "kestrel", true).expect("a memory store admits");
        assert!(store.is_worker("kestrel"), "one let in as a worker is one");
    }

    #[test]
    fn an_end_silent_three_minutes_is_gone_however_long_its_machine_slept() {
        let heard = 1_793_250_000_000;
        let minute = millis(KEEP_EVERY);
        assert!(
            !silent(heard, heard + 3 * minute - 1),
            "a minute or two late isn't gone"
        );
        assert!(
            silent(heard, heard + 3 * minute),
            "three minutes with nothing said is"
        );
        assert!(
            silent(heard, heard + 45 * minute),
            "and so is an end last heard before its machine slept"
        );
    }

    /// An end whose frames kept arriving while this end's work was held
    /// behind a long share isn't gone, though none of them was taken yet;
    /// one whose last frame arrived three minutes ago is.
    #[test]
    fn an_end_whose_frames_arrived_while_the_link_was_busy_is_not_gone() {
        let minute = millis(KEEP_EVERY);
        let mut hearing = Hearing::from_now(true, None);
        let taken = hearing.heard;
        hearing.arrived(taken + 3 * minute);
        assert!(
            !hearing.gone(taken + 4 * minute),
            "a frame arrived a minute ago"
        );
        hearing.arrived(taken);
        assert_eq!(
            hearing.heard,
            taken + 3 * minute,
            "an older arrival takes nothing back"
        );
        assert!(
            hearing.gone(taken + 6 * minute),
            "nothing has arrived for three minutes"
        );
    }

    /// The task reading frames keeps when each arrived, before the link's
    /// own work takes it.
    #[tokio::test]
    async fn the_reader_keeps_when_each_frame_arrived() {
        let (far, near) = tokio::io::duplex(1024);
        let (_, mut writing) = tokio::io::split(far);
        let arrived = Arc::new(AtomicI64::new(0));
        let (mut frames, _reader) =
            read_frames(Box::new(near), Arc::clone(&arrived), Arc::default());
        let before = now();
        writing
            .write_all(b"{\"Ended\":{\"session\":\"s1\"}}\n")
            .await
            .expect("written");
        let frame = frames.recv().await.expect("a frame");
        assert!(frame.is_ok(), "{frame:?}");
        assert!(
            arrived.load(Ordering::Relaxed) >= before,
            "its arrival is kept"
        );
    }

    /// What `read_frames` gives for `lines`, each frame or the kind of error
    /// that ended the reading.
    async fn read_lines(lines: &[&str]) -> Vec<Result<Frame, io::ErrorKind>> {
        read_lines_skipping(lines).await.0
    }

    /// What `read_frames` gives for `lines`, as [`read_lines`], and whether
    /// it skipped a share.
    async fn read_lines_skipping(lines: &[&str]) -> (Vec<Result<Frame, io::ErrorKind>>, bool) {
        let (far, near) = tokio::io::duplex(8192);
        let (_, mut writing) = tokio::io::split(far);
        let skipped_shares = Arc::new(AtomicBool::new(false));
        let (mut frames, _reader) = read_frames(
            Box::new(near),
            Arc::new(AtomicI64::new(0)),
            Arc::clone(&skipped_shares),
        );
        writing
            .write_all(format!("{}\n", lines.join("\n")).as_bytes())
            .await
            .expect("written");
        drop(writing);
        let mut heard = Vec::new();
        while let Some(frame) = frames.recv().await {
            heard.push(frame.map_err(|error| error.kind()));
        }
        (heard, skipped_shares.load(Ordering::Relaxed))
    }

    fn ended(session: &str) -> Frame {
        Frame::Ended {
            session: session.to_owned(),
        }
    }

    /// A frame of a kind this end knows whose body it can't read ends the
    /// reading, as it did before kinds were skipped: it may be the answer an
    /// ask waits on with no time limit, or a piece whose window slot would
    /// never come back, and only the link's drop answers those. So does a
    /// second hello this end can't read, JSON of no frame's shape, and a
    /// kind said twice, which a map would fold into the last.
    #[tokio::test]
    async fn the_reader_ends_at_a_known_kind_it_cant_read() {
        for bad in [
            "{\"Ended\":{\"session\":7}}",
            "{\"Started\":{\"reply\":{\"Ok\":\"Zzz\"}}}",
            "{\"Hello\":{}}",
            "{\"Share\":{\"Holds\":{\"quest\":1}}}",
            "{\"Share\":7}",
            "\"Share\"",
            "[\"Ended\",\"s2\"]",
            "{\"Ended\":{\"session\":\"s2\"},\"Left\":null}",
            "{\"Share\":{\"Want\":\"bad\"},\"Share\":{\"Zzz\":1}}",
            "{\"Share\":{\"Want\":\"bad\",\"Zzz\":1}}",
            "{\"Zzz\":1,\"Zzz\":2}",
        ] {
            let ended_by = [
                "{\"Ended\":{\"session\":\"s1\"}}",
                bad,
                "{\"Ended\":{\"session\":\"s3\"}}",
            ];
            assert_eq!(
                read_lines(&ended_by).await,
                [Ok(ended("s1")), Err(io::ErrorKind::InvalidData)],
                "{bad} ends the reading, and nothing after it is read"
            );
        }
    }

    /// The kinds the reader checks a frame against are the enums' own, so
    /// a variant added later is known without a list to keep.
    #[test]
    fn the_kinds_known_are_the_enums_own() {
        let frames = kinds::<Frame>();
        for kind in ["Hello", "Share", "Ended", "Started", "HandedOver"] {
            assert!(frames.contains(&kind), "{kind} is a frame: {frames:?}");
        }
        assert!(kinds::<Say>().contains(&"Holds"), "Holds is a share");
        assert!(!frames.contains(&"Holds"), "and not a frame");
    }

    /// Each skipped kind is said once a link, and past [`SKIPS_SAID`] kinds
    /// only once more that there are others, so the log and the kinds kept
    /// stay bounded however many an end sends, an empty kind among them.
    #[test]
    fn the_kinds_skipped_are_said_a_bounded_number_of_times() {
        let mut skipped = Skipped::default();
        let mut said = Vec::new();
        for kind in std::iter::once(String::new()).chain((0..40).map(|kind| format!("G{kind}"))) {
            let unread = Unread::Frame(kind);
            said.extend(say_skipped("tern", &unread, &mut skipped));
            said.extend(say_skipped("tern", &unread, &mut skipped));
        }
        assert_eq!(
            said.len(),
            SKIPS_SAID + 1,
            "the first kinds and the word for more: {said:?}"
        );
        assert!(said[SKIPS_SAID].contains("more kinds"), "{said:?}");
        assert_eq!(
            skipped.kinds.len(),
            SKIPS_SAID,
            "only the kinds said are kept"
        );
        assert!(skipped.kinds.contains("") && !skipped.kinds.contains("G39"));
    }

    /// A skip says the other end's words cut short and quoted, so a long or
    /// marked kind or machine can't fill the log or write a line of its own,
    /// and keeps only what it said.
    #[test]
    fn a_skip_says_the_other_ends_words_cut_and_quoted() {
        let mut skipped = Skipped::default();
        let long = format!("{}\nforged line", "k".repeat(60));
        let said = say_skipped(&"m".repeat(60), &Unread::Share(long), &mut skipped)
            .expect("a new kind is said");
        assert!(
            said.starts_with(&format!("{:?} sent", "m".repeat(WORD_SHOWN))),
            "{said}"
        );
        assert!(!said.contains('\n') && !said.contains("forged"), "{said}");
        let kept = skipped.kinds.iter().next().expect("one kind kept");
        assert_eq!(kept.chars().count(), WORD_SHOWN, "{kept}");
    }

    /// After the hello, a frame of a kind this end doesn't know, or a share
    /// of a kind it doesn't, is skipped and the frames after it are read,
    /// as an end newer than this one may send them; a line that isn't JSON
    /// still ends the reading, as does any unread first line.
    #[tokio::test]
    async fn the_reader_skips_a_frame_it_cant_read_after_the_hello() {
        let hello = serde_json::to_string(&Frame::Hello(realm("tern").hello())).expect("a hello");
        let lines = [
            hello.as_str(),
            "{\"Gossip\":{\"about\":\"what is next\"}}",
            "\"Wave\"",
            "{\"\":1}",
            "{\"Ended\":{\"session\":\"s2\"}}",
            "not a frame",
            "{\"Ended\":{\"session\":\"s3\"}}",
        ];
        let (heard, skipped_shares) = read_lines_skipping(&lines).await;
        assert!(matches!(heard[0], Ok(Frame::Hello(_))), "{heard:?}");
        assert_eq!(
            heard[1..],
            [Ok(ended("s2")), Err(io::ErrorKind::InvalidData)],
            "the three it can't read are skipped, and reading ends at the line that isn't one"
        );
        assert!(!skipped_shares, "none of them was a share");
        let shares = [
            "{\"Ended\":{\"session\":\"s1\"}}",
            "{\"Share\":{\"Murmur\":{\"quest\":\"q\"}}}",
            "{\"Share\":\"Hum\"}",
            "{\"Ended\":{\"session\":\"s2\"}}",
        ];
        assert_eq!(
            read_lines_skipping(&shares).await,
            (vec![Ok(ended("s1")), Ok(ended("s2"))], true),
            "shares of kinds it doesn't know are skipped, and kept as skipped"
        );
        assert_eq!(
            read_lines(&["{\"Gossip\":{}}", "{\"Ended\":{\"session\":\"s1\"}}"]).await,
            [Err(io::ErrorKind::InvalidData)],
            "a first line it can't read ends it, and nothing after it is read"
        );
    }

    #[tokio::test]
    async fn a_link_that_can_release_ends_once_the_other_machine_hands_over() {
        let (ended, skiff) = handed_over_after(&[lent_leaving(Some(in_an_hour()))], &[]).await;
        assert_eq!(
            ended.expect("the link doesn't fail"),
            Ending::HandedOver,
            "holding all the other machine said, it may be released"
        );
        assert_eq!(skiff.endings("lent", 0), 0, "a handover is no drop");
    }

    /// An end of an older build says it has handed over for a machine
    /// kept for good too, so its word is judged by what its machine last
    /// declared: one that declares it stays, or declares no leaving, or
    /// whose leaving went unheard, is never let go on it, and one that
    /// declared it stays and then a leaving is.
    #[tokio::test]
    async fn a_handover_from_a_machine_that_stays_doesnt_release() {
        let one_second_short = handover::KEPT_FROM - jiff::SignedDuration::from_secs(1);
        let (kept, leaving) = (
            lent_leaving(Some(handover::KEPT_FROM)),
            lent_leaving(Some(one_second_short)),
        );
        for said in [vec![leaving.clone()], vec![kept.clone(), leaving.clone()]] {
            let (ended, _) = handed_over_after(&said, &[]).await;
            assert!(
                matches!(ended, Ok(Ending::HandedOver)),
                "one last leaving a second before the kept mark leaves: {ended:?}"
            );
        }
        let staying = [
            vec![kept.clone()],
            vec![lent_leaving(Some(jiff::Timestamp::MAX))],
            vec![lent_leaving(None)],
            Vec::new(),
            vec![leaving, kept],
        ];
        for said in staying {
            let (ended, _) = handed_over_after(&said, &[]).await;
            assert!(
                matches!(ended, Ok(Ending::Left)),
                "one last saying {said:?} isn't let go, but left: {ended:?}"
            );
        }
    }

    /// A share this end skipped may have named a file it then never heard
    /// of, so a handover after one isn't taken as holding all the other
    /// machine said.
    #[tokio::test]
    async fn a_handover_after_a_skipped_share_doesnt_release() {
        let skipped = ["{\"Share\":{\"Murmur\":{\"quest\":\"q\"}}}"];
        let (ended, _) = handed_over_after(&[lent_leaving(Some(in_an_hour()))], &skipped).await;
        assert!(
            !matches!(ended, Ok(Ending::HandedOver)),
            "the link ends as the other end leaves, not as handed over: {ended:?}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_hold_taken_with_no_presence_written_keeps_a_leaving_machine_from_handing_over() {
        // Proves a hold taken on skiff, a machine about to leave, after its
        // link to an end that can release it has read presence, and with
        // no presence written since, still counts as work running there:
        // the minute's keeps say skiff's machine, never that it handed over.
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff =
            store::folders::Folders::open(&dir.path().join("mesh"), &dir.path().join("claims"))
                .expect("the folders open");
        let held = dir.path().join("held");
        std::fs::create_dir(&held).expect("the held folder");
        let declared = dir.path().join("declared.json");
        let leaving = crate::declared::Declared {
            leaves_at: Some(jiff::Timestamp::now() + jiff::SignedDuration::from_mins(5)),
            ..declares(false)
        };
        std::fs::write(
            &declared,
            serde_json::to_vec(&leaving).expect("a declaration"),
        )
        .expect("what skiff declares is written");
        let starting = Starting {
            node: dir.path().join("node.sock"),
            held: held.clone(),
            asking: None,
            steers: dir.path().join("steer"),
            parked: dir.path().join("parked"),
            health: None,
            sources: Some(facts::Sources::declaring(declared)),
            measure: None,
            lender: None,
            gates: None,
            relays: false,
        };
        let (near, far) = tokio::io::duplex(1 << 16);
        let (reading, writing) = tokio::io::split(near);
        let _skiff_end = tokio::spawn(async move {
            run(
                skiff,
                &realm("skiff"),
                connection(reading, writing),
                None,
                Some(starting),
            )
            .await
        });
        let (far_reading, mut far_writing) = tokio::io::split(far);
        says(
            &mut far_writing,
            &[
                Frame::Hello(Hello {
                    releases: true,
                    ..realm("lent").hello()
                }),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
            ],
        )
        .await;
        let mut lines = BufReader::new(far_reading).lines();
        let machine = |frame: &Frame| matches!(frame, Frame::Machine(_));
        // Skiff's Have, from its reading of presence, then its machine.
        heard_until(&mut lines, machine).await;

        let build = hold::Held {
            id: "b0117d".to_owned(),
            command: vec!["nix".to_owned(), "build".to_owned()],
            folder: dir.path().to_owned(),
            holder: std::process::id(),
            pid: 4242,
            parked: false,
            since: "2026-11-29T06:00:00Z".to_owned(),
            windows: Vec::new(),
        };
        std::fs::write(
            held.join("b0117d.json"),
            serde_json::to_vec(&build).expect("a record"),
        )
        .expect("the hold is kept");
        std::fs::write(held.join("b0117d.sock"), "").expect("its socket stands");
        // Two keeps, each of which hands over if nothing runs; the far end
        // stays open, so the wait ends only as its time runs out.
        let mut said = Vec::new();
        let _ = tokio::time::timeout(2 * KEEP_EVERY + PATIENCE, async {
            while let Some(line) = lines.next_line().await.expect("the pipe reads") {
                said.push(serde_json::from_str::<Frame>(&line).expect("a frame"));
            }
        })
        .await;
        assert!(
            said.iter().filter(|frame| machine(frame)).count() >= 2,
            "skiff's end kept twice, saying its machine each time: {said:?}"
        );
        assert!(
            !said.iter().any(|frame| matches!(frame, Frame::HandedOver)),
            "two keeps on, skiff hasn't handed over while the build runs: {said:?}"
        );
    }

    /// An hour from now.
    fn in_an_hour() -> jiff::Timestamp {
        jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1)
    }

    /// What lent says of itself, declaring it leaves at `leaves_at`.
    fn lent_leaving(leaves_at: Option<jiff::Timestamp>) -> Frame {
        let mut lent = facts::measure("lent", &facts::Sources::nowhere());
        lent.declared = Some(crate::declared::Declared {
            leaves_at,
            ..declares(true)
        });
        Frame::Machine(Box::new(lent))
    }

    /// How a link that can release ends when the other machine says its
    /// hello and what it has, then `said`, such as what it declares of
    /// its leaving, then the lines `before`, then that it has handed over,
    /// and leaves; and the store at this end.
    async fn handed_over_after(said: &[Frame], before: &[&str]) -> (io::Result<Ending>, Memory) {
        let skiff = Memory::default();
        let store = skiff.clone();
        let (skiff_end, far_reading, mut far_writing) = skiff_over(
            store,
            |connection| Connection {
                releases: true,
                ..connection
            },
            None,
        );
        let mut lines = BufReader::new(far_reading).lines();
        let first = lines
            .next_line()
            .await
            .expect("the pipe reads")
            .expect("skiff says hello");
        let Ok(Frame::Hello(hello)) = serde_json::from_str::<Frame>(&first) else {
            panic!("skiff's first line is its hello: {first}");
        };
        assert!(hello.releases, "an end that can release says so");

        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("lent").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
            ],
        )
        .await;
        says(&mut far_writing, said).await;
        for line in before {
            far_writing
                .write_all(format!("{line}\n").as_bytes())
                .await
                .expect("written");
        }
        says(&mut far_writing, &[Frame::HandedOver]).await;
        // Its reading half still holds the pipe open, so only a shutdown
        // says it has left.
        far_writing.shutdown().await.expect("shut");
        drop(far_writing);
        let ended = tokio::time::timeout(PATIENCE, skiff_end)
            .await
            .expect("skiff's end ends")
            .expect("skiff's end runs");
        (ended, skiff)
    }

    /// What a worker, tern, says to the machine that dialled it: its hello,
    /// an ask for a file of `quest`, a presence of its own and one naming
    /// the dialler's, the message `message`, then a start, a steer, an
    /// update, a run, a carry and an end the person asks, as 1 to 6.
    fn a_workers_frames(quest: &str, message: &str) -> Vec<Frame> {
        let start: Start =
            serde_json::from_value(json!({"work": {}, "command": ["pi"]})).expect("a start");
        let presence = |session: &str, body: Value| Frame::Presence {
            session: session.to_owned(),
            body,
            leases: None,
            held: None,
            started_by: None,
        };
        vec![
            Frame::Hello(realm("tern").hello()),
            Frame::Have {
                messages: Vec::new(),
                living: Some(Vec::new()),
            },
            Frame::Share(Say::Want {
                quest: quest.to_owned(),
                file: "README.md".to_owned(),
                at: None,
            }),
            presence("sak9fz", json!({"session": "sak9fz"})),
            presence("walgit", json!({"session": "walgit", "machine": "skiff"})),
            Frame::Message {
                id: message.to_owned(),
                body: json!({"id": message, "from": "SAK9FZ", "to": ["@WCJQSG"],
                             "text": "done"}),
            },
            Frame::Start { ask: 1, start },
            Frame::Steer {
                ask: 2,
                address: "wcjqsg".to_owned(),
                steer: json!({"text": "stop", "from": "joel", "id": "t1"}),
                checked: true,
            },
            Frame::Update { ask: 3 },
            Frame::Run {
                ask: 4,
                run: serde_json::from_value(json!({"work": {}, "command": ["true"]}))
                    .expect("a run"),
            },
            Frame::Carry {
                ask: 5,
                quest: quest.to_owned(),
                to: "tern".to_owned(),
                checked: true,
            },
            Frame::End {
                ask: 6,
                held: "01J".to_owned(),
                by: hold::end::Asker::Person,
            },
        ]
    }

    #[tokio::test]
    async fn a_worker_is_asked_and_asks_nothing_back() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let here = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let quest = "QEST-20261013-4UHC5Q";
        std::fs::create_dir_all(here.quests.join(quest)).expect("the quest made");
        std::fs::write(here.quests.join(quest).join("README.md"), "# Ours\n")
            .expect("its README written");
        here.ledgers()
            .hold(quest)
            .expect("its ledger held")
            .keep()
            .expect("the quest shared");

        let skiff = Memory::default();
        let store = skiff.clone();
        let (_skiff_end, far_reading, mut far_writing) = skiff_over(
            store,
            |connection| Connection {
                worker: true,
                ..connection
            },
            Some(here),
        );
        let mut lines = BufReader::new(far_reading).lines();

        let message = recent(0, "SAK9FZ", 0);
        says(&mut far_writing, &a_workers_frames(quest, &message)).await;

        let mut answers = BTreeMap::new();
        let mut ran = None;
        let mut said = Vec::new();
        tokio::time::timeout(PATIENCE, async {
            while answers.len() < 5 || ran.is_none() {
                let line = lines
                    .next_line()
                    .await
                    .expect("the pipe reads")
                    .expect("skiff answers");
                match serde_json::from_str::<Frame>(&line).expect("a frame") {
                    Frame::Started { ask, reply } => {
                        answers.insert(ask, reply);
                    }
                    Frame::Ran { ask, ran: said } => ran = Some((ask, said)),
                    other => said.push(other),
                }
            }
        })
        .await
        .expect("skiff answers each ask");

        assert_eq!(
            answers,
            BTreeMap::from([
                (1, Err("skiff starts nothing for a worker".to_owned())),
                (2, Err("skiff takes no steers from a worker".to_owned())),
                (3, Err("skiff updates nothing for a worker".to_owned())),
                (5, Err("skiff carries nothing for a worker".to_owned())),
                (6, Err("skiff ends nothing for a worker".to_owned())),
            ]),
            "a worker can't start, steer, update, carry or end anything on the machine that \
             dialled it, even said as the person"
        );
        assert_eq!(
            ran,
            Some((4, Ran::Failed("skiff runs nothing for a worker".to_owned()))),
            "nor run anything there"
        );
        assert!(
            !said.iter().any(|frame| matches!(frame, Frame::Share(_))
                && serde_json::to_string(frame).is_ok_and(|json| json.contains(quest))),
            "nor is a quest skiff shares and didn't give it said or sent to it: {said:?}"
        );
        until(&skiff, |store| {
            store.message(&message).is_some()
                && store.presences().iter().any(|p| p.session == "sak9fz")
        })
        .await;
        assert!(
            !skiff.presences().iter().any(|p| p.session == "walgit"),
            "its messages and its own sessions cross, but not a presence naming another machine"
        );
    }

    #[tokio::test]
    async fn a_peer_link_cant_say_a_message_as_a_receptor() {
        let skiff = Memory::default();
        let store = skiff.clone();
        let (near, far) = tokio::io::duplex(1 << 16);
        let (reading, writing) = tokio::io::split(near);
        let _skiff_end = tokio::spawn(async move {
            run(
                store,
                &realm("skiff"),
                connection(reading, writing),
                None,
                None,
            )
            .await
        });
        let (_far_reading, mut far_writing) = tokio::io::split(far);

        let (forged, theirs, ours) = (
            recent(0, "github@tern", 0),
            recent(0, "github@skiff", 1),
            recent(0, "OSPR01", 2),
        );
        let message = |id: &str, from: &str| Frame::Message {
            id: id.to_owned(),
            body: json!({"id": id, "from": from, "to": ["#outside/github"],
                         "intent": "fyi", "text": "github: 9 asked of you, up from 1; 9 today"}),
        };
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                message(&forged, "github@tern"),
                message(&theirs, "github@skiff"),
                message(&ours, "OSPR01"),
            ],
        )
        .await;

        until(&skiff, |store| store.message(&ours).is_some()).await;
        assert!(
            skiff.message(&forged).is_none() && skiff.message(&theirs).is_none(),
            "a link said a message as a receptor, its own machine's or this one's"
        );
    }

    #[tokio::test]
    #[expect(
        clippy::too_many_lines,
        reason = "each of a worker's messages is refused or carried for its own reason"
    )]
    async fn a_worker_puts_no_words_in_another_machines_session_nor_rewrites_a_message() {
        let skiff = Memory::default();
        skiff
            .put_presence("ospr01", "osprey", &json!({"session": "ospr01"}))
            .expect("osprey's session kept");
        let held = recent(0, "WCJQSG", 0);
        skiff.send_here(
            &held,
            json!({"id": held, "to": ["@SAK9FZ"], "text": "ours"}),
        );
        let store = skiff.clone();
        let (_skiff_end, _far_reading, mut far_writing) = skiff_over(
            store,
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );

        let (posing, own) = (recent(0, "OSPR01", 1), recent(0, "SAK9FZ", 2));
        let (between, nobodys) = (recent(0, "WCJQSG", 3), recent(0, "SAK9FZ", 4));
        let message = |id: &str, from: &str, text: &str| Frame::Message {
            id: id.to_owned(),
            body: json!({"id": id, "from": from, "to": ["@WCJQSG"], "text": text}),
        };
        // What its own session says to steer skiff's sessions, each with
        // the fields of `said`.
        let machines = recent(0, "WCJQSG", 5);
        skiff.send_here(
            &machines,
            json!({"id": machines, "to": ["#machine"], "intent": "hold", "text": "a reboot"}),
        );
        let steering = |id: &str, said: Value| {
            let mut body = json!({"id": id, "from": "SAK9FZ", "to": ["@WCJQSG"], "text": "go"});
            if let (Some(body), Value::Object(said)) = (body.as_object_mut(), said) {
                body.extend(said);
            }
            Frame::Message {
                id: id.to_owned(),
                body,
            }
        };
        let (holding, pivoting) = (recent(0, "SAK9FZ", 6), recent(0, "SAK9FZ", 7));
        let (ending, to_all) = (recent(0, "SAK9FZ", 8), recent(0, "SAK9FZ", 9));
        let answering = recent(0, "SAK9FZ", 10);
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                present("sak9fz"),
                message(&posing, "OSPR01", "osprey says so"),
                message(&between, "WCJQSG", "skiff's own, between presences"),
                Frame::Message {
                    id: nobodys.clone(),
                    body: json!({"id": nobodys, "to": ["@WCJQSG"], "text": "nobody"}),
                },
                message(&held, "SAK9FZ", "theirs"),
                steering(&holding, json!({"intent": "hold"})),
                steering(&pivoting, json!({"intent": "pivot"})),
                steering(
                    &ending,
                    json!({"intent": "fyi", "re": held, "endsHold": true}),
                ),
                steering(&to_all, json!({"intent": "fyi", "to": ["#machine"]})),
                steering(&answering, json!({"intent": "fyi", "re": machines})),
                message(&own, "SAK9FZ", "done"),
            ],
        )
        .await;

        until(&skiff, |store| store.message(&own).is_some()).await;
        assert!(
            skiff.message(&posing).is_none(),
            "a message from a session osprey holds isn't the worker's to say"
        );
        // One from a session it holds no presence for only waits, and
        // that it is never taken is proven where its time runs out
        // (`one_waits_only_so_long_for_its_presence_and_at_each_look`).
        assert!(
            skiff.message(&between).is_none() && skiff.message(&nobodys).is_none(),
            "nor one from a session it holds no presence for, nor one from no session"
        );
        for (id, what) in [
            (&holding, "a hold"),
            (&pivoting, "a pivot"),
            (&ending, "the end of a hold"),
            (&to_all, "anything to the whole machine"),
            (&answering, "nor an answer to what was"),
        ] {
            assert!(
                skiff.message(id).is_none(),
                "its own session can't steer skiff's: {what}"
            );
        }
        let kept = skiff.message(&own).expect("its own session's message kept");
        assert_eq!(
            (kept["text"].as_str(), kept["worker"].as_str()),
            (Some("[said on tern, a worker machine] done"), Some("tern")),
            "a worker's own message is kept labelled as the worker's word, by the link's name"
        );
        assert_eq!(
            skiff
                .message(&held)
                .and_then(|body| body["text"].as_str().map(str::to_owned)),
            Some("ours".to_owned()),
            "nor is a message skiff holds written over"
        );
    }

    // The owner's ruling on the change that kept what waited past its
    // link: a worker says again, over its next link, one it sent in
    // the minute before it was last heard, and where that one had
    // waited here and was taken meanwhile, the log said "a worker can't
    // write over" of a message nothing tried to change. Its own words
    // again are let go unsaid, and other words under an id held are
    // refused and said as before.
    #[tokio::test]
    async fn a_workers_own_words_again_are_let_go_unsaid() {
        let skiff = Memory::default();
        let (_skiff_end, _far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        let (waited, kept) = (recent(0, "SAK9FZ", 1), recent(0, "SAK9FZ", 2));
        let (reworded, turned) = (recent(0, "SAK9FZ", 3), recent(0, "SAK9FZ", 4));
        let (ours, last) = (recent(0, "WCJQSG", 5), recent(0, "SAK9FZ", 6));
        let body = |id: &str, to: &str, text: &str| json!({"id": id, "from": "SAK9FZ", "to": [to], "text": text});
        let message = |id: &str, body: &Value| Frame::Message {
            id: id.to_owned(),
            body: body.clone(),
        };
        // What a session of skiff's own said, which no worker's label is on.
        let own = json!({"id": ours, "from": "WCJQSG", "to": ["@SAK9FZ"], "text": "ours"});
        skiff.send_here(&ours, own.clone());
        says(&mut far_writing, &opening("tern")).await;
        // One waits for its sender's presence and is taken as it comes;
        // the rest are taken as they are said.
        let first = [
            (&waited, body(&waited, "@WCJQSG", "done")),
            (&kept, body(&kept, "@WCJQSG", "and more")),
            (&reworded, body(&reworded, "@WCJQSG", "go")),
            (&turned, body(&turned, "@WCJQSG", "go")),
        ];
        says(&mut far_writing, &[message(&waited, &first[0].1)]).await;
        said_holding(&format!("said {waited} as SAK9FZ")).await;
        says(&mut far_writing, &[present("sak9fz")]).await;
        for (id, body) in &first[1..] {
            says(&mut far_writing, &[message(id, body)]).await;
        }
        until(&skiff, |store| {
            first.iter().all(|(id, _)| store.message(id).is_some())
        })
        .await;

        // Said again: two in the words held, then words that differ in
        // their text, in where they go and in whose they are, since the
        // words of skiff's own session are no worker's to say again. The
        // last is new, so all before it are judged once it is held.
        let again = [
            message(&waited, &first[0].1),
            message(&kept, &first[1].1),
            message(&reworded, &body(&reworded, "@WCJQSG", "or other words")),
            message(&turned, &body(&turned, "@HBZALA", "go")),
            message(&ours, &own),
            message(&last, &body(&last, "@WCJQSG", "last")),
        ];
        says(&mut far_writing, &again).await;
        until(&skiff, |store| store.message(&last).is_some()).await;
        let refused = "which a worker can't write over";
        let said = crate::lines::said().into_iter();
        let said: Vec<String> = said.filter(|line| line.contains(refused)).collect();
        let named = |id: &String| said.iter().filter(|line| line.contains(id)).count();
        assert!(
            said.len() == 3
                && [&reworded, &turned, &ours]
                    .into_iter()
                    .all(|id| named(id) == 1),
            "only other words under an id held are said, each once: {said:?}"
        );
        // The store keeps the first under an id by itself, so this pins
        // what the link leans on; what the link says pins the link.
        let held: Vec<Option<Value>> = first.iter().map(|(id, _)| skiff.message(id)).collect();
        let labelled = first
            .iter()
            .map(|(_, body)| said_on_worker(body.clone(), "tern"));
        let labelled: Vec<Option<Value>> = labelled.map(Some).collect();
        assert_eq!(
            (held, skiff.message(&ours)),
            (labelled, Some(own)),
            "and each stands whole as it was first kept"
        );
    }

    // Our round on #885 (F18): one that waits leaves a line
    // however its wait ends, and the one found held in the words said
    // left none, with no test reaching it.
    #[tokio::test]
    async fn one_that_waited_and_is_held_since_in_its_words_is_said_to_wait_no_more() {
        let skiff = Memory::default();
        let (skiff_end, far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        let (waits, after) = (recent(0, "SAK9FZ", 1), recent(0, "SAK9FZ", 2));
        let body =
            |id: &str| json!({"id": id, "from": "SAK9FZ", "to": ["@WCJQSG"], "text": "done"});
        let message = |id: &str| Frame::Message {
            id: id.to_owned(),
            body: body(id),
        };
        says(&mut far_writing, &opening("tern")).await;
        says(&mut far_writing, &[message(&waits)]).await;
        said_holding(&format!("said {waits} as SAK9FZ")).await;
        // As it waits, skiff comes to hold its words as the worker's.
        skiff.send_here(&waits, said_on_worker(body(&waits), "tern"));
        says(&mut far_writing, &[present("sak9fz"), message(&after)]).await;
        until(&skiff, |store| store.message(&after).is_some()).await;
        drop((far_reading, far_writing));
        let _ = skiff_end.await;

        let said = crate::lines::said();
        let of = |words: &str| {
            let lines = said.iter().filter(|line| line.contains(&waits));
            lines.filter(|line| line.contains(words)).count()
        };
        let ends = [
            of("is held already in these words, so it waits no more"),
            of("can't write over"),
            of("which stands now"),
        ];
        let left = "of its messages waiting for a presence";
        assert!(
            ends == [1, 0, 0] && !said.iter().any(|line| line.contains(left)),
            "how the wait of one held since in its words ended: {said:?}"
        );
    }

    // Our round on #885 (F20): the words are the same where what
    // the store reads back equals the message as labelled, and the fake
    // hands back the very value it was given. The folders a node opens
    // write one out and read it back, its numbers and nesting with it.
    #[tokio::test]
    async fn a_workers_own_words_again_go_unsaid_over_the_folders_a_node_opens() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff =
            store::folders::Folders::open(&dir.path().join("mesh"), &dir.path().join("claims"))
                .expect("the folders open");
        let (near, far) = tokio::io::duplex(1 << 16);
        let (reading, writing) = tokio::io::split(near);
        let store = skiff.clone();
        let _skiff_end = tokio::spawn(async move {
            let worker = Connection {
                worker: true,
                ..connection(reading, writing)
            };
            run(store, &realm("skiff"), worker, None, None).await
        });
        let (_far_reading, mut far_writing) = tokio::io::split(far);
        let (kept, reworded) = (recent(0, "SAK9FZ", 1), recent(0, "SAK9FZ", 2));
        let last = recent(0, "SAK9FZ", 3);
        let message = |id: &str, text: &str| Frame::Message {
            id: id.to_owned(),
            body: json!({
                "id": id, "from": "SAK9FZ", "to": ["@WCJQSG"], "text": text,
                "detail": {"share": 0.1, "parts": [1, 2.5, -3, null, "l\u{e0}"], "most": u64::MAX},
                "hard": [0.1 + 0.2, f64::MAX, 5e-324, 31.245_270_191_439_438, 1.0e23],
            }),
        };
        let held = |id: String| {
            let skiff = skiff.clone();
            async move {
                let taken = tokio::time::timeout(PATIENCE, async {
                    while skiff.message(&id).is_none() {
                        tokio::time::sleep(Duration::from_millis(20)).await;
                    }
                });
                assert!(taken.await.is_ok(), "{id} was never taken over the folders");
            }
        };
        says(&mut far_writing, &opening("tern")).await;
        let first = [
            present("sak9fz"),
            message(&kept, "done"),
            message(&reworded, "go"),
        ];
        says(&mut far_writing, &first).await;
        held(reworded.clone()).await;
        let again = [
            message(&kept, "done"),
            message(&reworded, "or other words"),
            message(&last, "last"),
        ];
        says(&mut far_writing, &again).await;
        held(last.clone()).await;
        let refused = "which a worker can't write over";
        let said = crate::lines::said().into_iter();
        let said: Vec<String> = said.filter(|line| line.contains(refused)).collect();
        assert!(
            said.len() == 1 && said[0].contains(&reworded),
            "over the folders too, only other words under an id held are said: {said:?}"
        );
    }

    // A worker's node read a fenced session as ended for the moment
    // between its harness's write of its presence and the node's own,
    // said so, and said the session again at its next reading. A message
    // of that session's judged in between named a sender with no presence
    // through the worker, and was let go for good: 126 of them in 14
    // minutes on 4 December 2026, and a worker says one once to a link.
    #[tokio::test]
    async fn a_workers_message_between_its_sessions_presences_waits_for_the_next() {
        let skiff = Memory::default();
        let (_skiff_end, _far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        let (before, between) = (recent(0, "SAK9FZ", 1), recent(0, "SAK9FZ", 2));
        let (nobodys, after) = (recent(0, "NOBODY", 3), recent(0, "SAK9FZ", 4));
        let message = |id: &str, from: &str| Frame::Message {
            id: id.to_owned(),
            body: json!({"id": id, "from": from, "to": ["@WCJQSG"], "text": "done"}),
        };
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                present("sak9fz"),
                message(&before, "SAK9FZ"),
                Frame::Ended {
                    session: "sak9fz".to_owned(),
                },
                message(&between, "SAK9FZ"),
                message(&nobodys, "NOBODY"),
                present("sak9fz"),
                message(&after, "SAK9FZ"),
            ],
        )
        .await;

        // Our round on #789 (F32): waited on by itself, it was taken at
        // the next look as well, so its presence's coming went unpinned.
        until(&skiff, |store| store.message(&after).is_some()).await;
        let kept = skiff
            .message(&between)
            .expect("one that waited is taken as its presence comes, ahead of its session's next");
        assert_eq!(
            (kept["text"].as_str(), kept["worker"].as_str()),
            (Some("[said on tern, a worker machine] done"), Some("tern")),
            "one that waited is kept as any of a worker's is"
        );
        assert!(
            skiff.message(&before).is_some(),
            "one said while its session stood is kept as it came"
        );
        assert!(
            skiff.message(&nobodys).is_none(),
            "one whose sender holds no presence still isn't taken"
        );
    }

    /// A link from skiff to tern, a worker last heard a minute ago, that
    /// has said its hello and an empty Have, and what skiff says over it
    /// once skiff has said its machine.
    async fn skiff_linked_to_a_worker(
        skiff: &Memory,
    ) -> (
        tokio::task::JoinHandle<io::Result<Ending>>,
        WriteHalf<DuplexStream>,
        FarLines,
    ) {
        skiff
            .mark_linked("tern", now() - 60_000)
            .expect("a memory store marks");
        let (skiff_end, far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
            ],
        )
        .await;
        let mut lines = BufReader::new(far_reading).lines();
        // The link runs once its machine is said; what is said here
        // before it takes tern's Have is within the minute it reaches
        // back, so its catching up judges it as a change would.
        heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
        (skiff_end, far_writing, lines)
    }

    /// A presence of `session` listing `addresses`, as a worker says it.
    fn reached_by(session: &str, addresses: &[&str]) -> Frame {
        Frame::Presence {
            session: session.to_owned(),
            body: json!({"session": session, "addresses": addresses}),
            leases: None,
            held: None,
            started_by: None,
        }
    }

    #[tokio::test]
    async fn a_message_for_a_peer_unknown_waits_for_a_workers_session_to_say_its_name() {
        // Proves a worker is sent no message for a peer no presence
        // names until a session of its own says it is reached by that
        // address, as one its presence lists or as its own id, and that
        // one for a group no presence names goes at once. Sent to every
        // worker at once, such a message was of use to none: on
        // 5 December 2026 one room took 146 for one ended peer in a
        // minute, and each link start sent a room some 880 again.
        let skiff = Memory::default();
        let (_skiff_end, mut far_writing, mut lines) = skiff_linked_to_a_worker(&skiff).await;
        let (listed, by_id) = (recent(0, "16V6F4", 0), recent(0, "16V6F4", 1));
        let marker = recent(0, "16V6F4", 2);
        said(&skiff, &listed, "@SAK9FZ");
        said(&skiff, &by_id, "@LANE-2");
        said(&skiff, &marker, "#nobody");
        let early = heard_until(&mut lines, |frame| message_of(frame, &marker)).await;
        assert!(
            !early
                .iter()
                .any(|frame| message_of(frame, &listed) || message_of(frame, &by_id)),
            "a message for a peer no presence names went to a worker: {early:?}"
        );

        says(&mut far_writing, &[reached_by("lane-1", &["SAK9FZ"])]).await;
        let mut first = heard_until(&mut lines, |frame| message_of(frame, &listed)).await;
        // Whatever went with it is ahead of one said after, as what was
        // held is let go before the link takes the next change.
        let after = recent(0, "16V6F4", 3);
        said(&skiff, &after, "#nobody");
        first.extend(heard_until(&mut lines, |frame| message_of(frame, &after)).await);
        assert!(
            !first.iter().any(|frame| message_of(frame, &by_id)),
            "one for another peer unknown went with it: {first:?}"
        );
        says(&mut far_writing, &[reached_by("lane-2", &[])]).await;
        heard_until(&mut lines, |frame| message_of(frame, &by_id)).await;
    }

    #[tokio::test]
    async fn a_worker_linking_again_is_sent_what_was_sent_to_a_session_it_says_lives() {
        // Proves a worker out of reach two hours, linking again, is sent
        // as the link catches up what was sent meanwhile to a session
        // its Have says still lives, though that session's presence
        // here counts as gone until it is said again; and that one for
        // a peer unknown waits all the same, as does one for a session
        // of its own the Have doesn't name, and one for another
        // machine's session it names as living. Held until the presence
        // came, a message over an hour old could be set aside at the
        // minute's keep first and never sent (our council, 5 December
        // 2026).
        let skiff = Memory::default();
        let away = now() - 2 * 60 * 60 * 1000;
        skiff
            .put_presence(
                "lane-1",
                "tern",
                &json!({"session": "lane-1", "addresses": ["SAK9FZ"]}),
            )
            .expect("a memory store puts");
        skiff
            .put_presence(
                "lane-2",
                "tern",
                &json!({"session": "lane-2", "addresses": ["G0NE77"]}),
            )
            .expect("a memory store puts");
        store::out_of_reach(&skiff, "tern", away, None);
        skiff
            .put_presence(
                "wren-1",
                "wren",
                &json!({"session": "wren-1", "addresses": ["WREN99"]}),
            )
            .expect("a memory store puts");
        // Out of reach as long, so wren's session counts nowhere and
        // only whose it is keeps its word from counting for tern.
        store::out_of_reach(&skiff, "wren", away, None);
        skiff
            .mark_linked("tern", away)
            .expect("a memory store marks");
        let sent = 90 * 60 * 1000;
        let (meant, stray) = (recent(sent, "16V6F4", 0), recent(sent, "16V6F4", 1));
        let (ended, anothers) = (recent(sent, "16V6F4", 3), recent(sent, "16V6F4", 4));
        said(&skiff, &meant, "@SAK9FZ");
        said(&skiff, &stray, "@N0B0DY");
        said(&skiff, &ended, "@G0NE77");
        said(&skiff, &anothers, "@WREN99");
        let (_skiff_end, far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(vec!["lane-1".to_owned(), "wren-1".to_owned()]),
                },
            ],
        )
        .await;
        let mut lines = BufReader::new(far_reading).lines();
        let mut caught = heard_until(&mut lines, |frame| message_of(frame, &meant)).await;
        let after = recent(0, "16V6F4", 2);
        said(&skiff, &after, "#nobody");
        caught.extend(heard_until(&mut lines, |frame| message_of(frame, &after)).await);
        assert!(
            !caught.iter().any(|frame| message_of(frame, &stray)),
            "one for a peer no presence names went as the link caught up: {caught:?}"
        );
        assert!(
            !caught.iter().any(|frame| message_of(frame, &ended)),
            "one for a session the Have doesn't say lives went: {caught:?}"
        );
        assert!(
            !caught.iter().any(|frame| message_of(frame, &anothers)),
            "one for another machine's session the Have named went: {caught:?}"
        );
    }

    #[tokio::test]
    async fn a_session_whose_word_waits_still_frees_what_was_held_for_the_address_it_said() {
        // Proves what a worker's session says it is reached by counts
        // though its presence isn't taken: a session that stands
        // through another worker still, as one carried between rooms
        // does until its end there is carried out, has its word here
        // wait, and a message for an address it said, which no presence
        // names, goes to it at once and not before.
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        skiff
            .mark_linked("wren", now() - 60_000)
            .expect("a memory store marks");
        let (_tern_end, _tern_reading, mut tern_writing) =
            home_over(skiff.clone(), true, dir.path());
        says(&mut tern_writing, &opening("tern")).await;
        says(&mut tern_writing, &[lane()]).await;
        until(&skiff, |store| standing(store, "lane01")).await;
        let (_wren_end, wren_reading, mut wren_writing) =
            home_over(skiff.clone(), true, dir.path());
        says(&mut wren_writing, &opening("wren")).await;
        let mut lines = BufReader::new(wren_reading).lines();
        let (moved, marker) = (recent(0, "16V6F4", 0), recent(0, "16V6F4", 1));
        said(&skiff, &moved, "@M0VER1");
        said(&skiff, &marker, "#nobody");
        let early = heard_until(&mut lines, |frame| message_of(frame, &marker)).await;
        assert!(
            !early.iter().any(|frame| message_of(frame, &moved)),
            "it went to a worker no session of which had said the address: {early:?}"
        );

        says(&mut wren_writing, &[lane_of("lane01", &["M0VER1"])]).await;
        heard_until(&mut lines, |frame| message_of(frame, &moved)).await;
        assert!(
            through(&skiff, "lane01", "tern"),
            "its word through wren still waits"
        );
    }

    #[tokio::test]
    async fn a_workers_session_kept_without_its_name_still_gets_what_is_sent_to_it() {
        // Proves a message goes to a worker whose session says the
        // address it is for though this end kept that session without
        // the name: a seat's successor on a room, while the seat's last
        // session still stands on a machine out of reach ten minutes,
        // is kept without the seat's address and hears it on its room
        // all the same; and that no other worker's session having said
        // it, the message waits.
        let skiff = Memory::default();
        skiff
            .put_presence(
                "seat-old",
                "osprey",
                &json!({"session": "seat-old", "addresses": ["SEAT01"]}),
            )
            .expect("a memory store puts");
        store::out_of_reach(
            &skiff,
            "osprey",
            now() - usable::UNREACHED_STILL_COUNTS,
            None,
        );
        let (_skiff_end, mut far_writing, mut lines) = skiff_linked_to_a_worker(&skiff).await;
        let (seats, marker) = (recent(0, "16V6F4", 0), recent(0, "16V6F4", 1));
        said(&skiff, &seats, "@SEAT01");
        said(&skiff, &marker, "#nobody");
        let early = heard_until(&mut lines, |frame| message_of(frame, &marker)).await;
        assert!(
            !early.iter().any(|frame| message_of(frame, &seats)),
            "it went to a worker no session of which had said the address: {early:?}"
        );

        says(&mut far_writing, &[reached_by("seat-new", &["SEAT01"])]).await;
        heard_until(&mut lines, |frame| message_of(frame, &seats)).await;
        let kept = skiff.presences();
        let successor = kept
            .iter()
            .find(|presence| presence.session == "seat-new")
            .expect("the successor's presence is kept");
        assert_eq!(
            successor.body.get("addresses"),
            Some(&json!([])),
            "kept without the name the seat's last session still holds"
        );
    }

    // Our round on #819 (F41): a worker's own node refuses its sessions
    // every group of a kind at once, the receptors' network, and
    // withdrawing what another said, and the home end of its link took
    // each, so the rule held only against a node that kept it.
    #[tokio::test]
    async fn a_workers_message_beyond_a_worker_is_let_go_by_the_home_end_too() {
        let skiff = Memory::default();
        let (_skiff_end, _far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        let (kind, outside) = (recent(0, "SAK9FZ", 1), recent(0, "SAK9FZ", 2));
        let (anothers, own) = (recent(0, "SAK9FZ", 3), recent(0, "SAK9FZ", 4));
        let plain = recent(0, "SAK9FZ", 5);
        let message = |id: &str, to: &str, withdraws: Option<&str>| {
            let mut body = json!({"id": id, "from": "SAK9FZ", "to": [to], "text": "done"});
            if let Some(withdrawn) = withdraws {
                body["supersedes"] = json!(withdrawn);
            }
            Frame::Message {
                id: id.to_owned(),
                body,
            }
        };
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                present("sak9fz"),
                message(&kind, "#Quest", None),
                message(&outside, "#outside/github", None),
                message(&anothers, "#repo/mycelium", Some("17-WCJQSG-1-a")),
                message(&own, "#repo/mycelium", Some("17-sak9fz-1-a")),
                message(&plain, "#repo/mycelium", None),
            ],
        )
        .await;
        until(&skiff, |store| store.message(&plain).is_some()).await;
        assert!(
            skiff.message(&kind).is_none(),
            "one to every quest's group at once is taken"
        );
        assert!(
            skiff.message(&outside).is_none(),
            "one to the receptors' network is taken"
        );
        assert!(
            skiff.message(&anothers).is_none(),
            "one withdrawing what another said is taken"
        );
        assert!(
            skiff.message(&own).is_some(),
            "one withdrawing what its own sender said isn't taken"
        );
    }

    // The owner's fix-after on #789: what waits was bounded by count
    // alone, so a worker could have this end hold 64 messages of any
    // size for two minutes, where before it held one as it judged it.
    #[tokio::test]
    async fn a_workers_message_too_large_to_wait_is_let_go() {
        let skiff = Memory::default();
        let (_skiff_end, _far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        let (large, most) = (recent(0, "SAK9FZ", 1), recent(0, "SAK9FZ", 2));
        let (standing, after) = (recent(0, "SAK9FZ", 3), recent(0, "SAK9FZ", 4));
        // Our round on #795 (F34): each is as many bytes as it is
        // written, to the byte, with what a count by characters or by
        // its text alone would get wrong: a quote and a line's end, each
        // written as two, a letter of two bytes, and a part within it.
        let message = |id: &str, bytes: usize| {
            let body = |text: String| {
                json!({
                    "id": id, "from": "SAK9FZ", "to": ["@WCJQSG"], "text": text,
                    "quoted": {"said": "a \"na\u{ef}ve\"\nword"},
                })
            };
            let written = |body: &Value| serde_json::to_string(body).map_or(0, |all| all.len());
            let body = body("x".repeat(bytes - written(&body(String::new()))));
            assert_eq!(written(&body), bytes, "the body is as large as asked");
            Frame::Message {
                id: id.to_owned(),
                body,
            }
        };
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                message(&large, 65537),
                message(&most, 65536),
            ],
        )
        .await;
        // F33: it is let go as it comes, before any presence is said,
        // rather than held until it would be taken, and the log says
        // so in a line no longer than a line.
        let line = said_holding("more than the 65536 bytes").await;
        assert!(line.contains(&large), "it names the one let go: {line}");
        assert!(line.len() < 400, "it says what was too large whole: {line}");
        // F39: only one that waits is bounded, so one as large from a
        // session that stands is taken as it was.
        says(
            &mut far_writing,
            &[
                present("sak9fz"),
                message(&standing, 65537),
                message(&after, 300),
            ],
        )
        .await;
        until(&skiff, |store| store.message(&after).is_some()).await;
        assert!(
            skiff.message(&most).is_some(),
            "one of just the bound didn't wait for its presence"
        );
        assert!(
            skiff.message(&large).is_none(),
            "one a byte past the bound waited for its presence"
        );
        assert!(
            skiff.message(&standing).is_some(),
            "one past the bound from a session that stands isn't taken"
        );
    }

    // Our round on #795 (F32): a frame's id has no bound of its own and
    // only the body was measured, so a small body under an id of any
    // size still waited, and the bound by size bounded nothing. One
    // whose body doesn't name its id is refused as it is taken, so it
    // never waits, and the body's bound is the id's too.
    #[tokio::test]
    async fn a_workers_message_under_an_id_its_body_doesnt_name_never_waits() {
        let skiff = Memory::default();
        let (skiff_end, far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        let (long, waits) = ("m".repeat(70 * 1024), recent(0, "SAK9FZ", 1));
        let message = |id: &str, body: Value| Frame::Message {
            id: id.to_owned(),
            body,
        };
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                message(
                    &long,
                    json!({"from": "SAK9FZ", "to": ["@WCJQSG"], "text": "go"}),
                ),
                message(
                    &waits,
                    json!({"id": waits, "from": "SAK9FZ", "to": ["@WCJQSG"], "text": "go"}),
                ),
            ],
        )
        .await;
        let line = said_holding("isn't the id its body names").await;
        assert!(line.len() < 400, "it says the id whole: {line}");
        // The link ends naming what waited: the one whose body names it,
        // alone.
        drop((far_reading, far_writing));
        let _ = skiff_end.await;
        let line = said_holding("of its messages waiting for a presence").await;
        assert!(
            line.contains("with 1 of") && line.contains(&waits),
            "what waited as the link ended: {line}"
        );
    }

    // One that waits is no message the store holds until it is taken,
    // so the next link's Have names none of it and the worker may say
    // it again, where one this end said it held would never come back.
    // Said again before its sender's presence, it is the one that
    // waits, kept from the link before, and is taken once.
    #[tokio::test]
    async fn a_workers_message_waiting_as_the_link_drops_is_said_again_and_taken() {
        let skiff = Memory::default();
        let worker = |connection: Connection| Connection {
            worker: true,
            ..connection
        };
        let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), worker, None);
        let waits = recent(0, "SAK9FZ", 1);
        let message = Frame::Message {
            id: waits.clone(),
            body: json!({"id": waits, "from": "SAK9FZ", "to": ["@WCJQSG"], "text": "done"}),
        };
        let opening = [
            Frame::Hello(realm("tern").hello()),
            Frame::Have {
                messages: Vec::new(),
                living: Some(Vec::new()),
            },
        ];
        says(&mut far_writing, &opening).await;
        // Another session's presence after it, so it has been judged.
        says(&mut far_writing, &[message.clone(), present("another")]).await;
        let another = |store: &Memory| store.presences().iter().any(|one| one.session == "another");
        until(&skiff, another).await;
        assert!(skiff.message(&waits).is_none(), "one that waits is kept");
        drop((far_reading, far_writing));
        let _ = skiff_end.await;

        let (_skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), worker, None);
        says(&mut far_writing, &opening).await;
        let mut lines = BufReader::new(far_reading).lines();
        let heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Have { .. })).await;
        let Some(Frame::Have { messages, .. }) = heard.last() else {
            panic!("skiff said no Have: {heard:?}");
        };
        assert!(
            !messages.contains(&waits),
            "skiff says it holds one that only waited, so it is never said again"
        );
        says(&mut far_writing, &[message, present("sak9fz")]).await;
        until(&skiff, |store| store.message(&waits).is_some()).await;
        // Our round on #830 (F27): taken once, as the one that waited,
        // where one said again could have been held beside it.
        let taken = crate::lines::said();
        let taken =
            (taken.iter()).filter(|line| line.contains(&format!("said {waits}, which waited")));
        assert_eq!(taken.count(), 1, "it was taken once, as one that waited");
    }

    // A worker says a message once to a link, and its next link says
    // again only what it sent in its last minute. So one that waited
    // longer than that as its link dropped was lost with most of its
    // two minutes left, though its sender's presence came at once over
    // the next link. What waits is kept for the worker's next link,
    // which takes it unsaid, by the time it first came; and one no
    // link comes for in its time is let go and said, once, as its own
    // time comes and no sooner.
    #[tokio::test(start_paused = true)]
    async fn one_that_waited_as_its_link_dropped_is_judged_by_the_next_unsaid() {
        let skiff = Memory::default();
        let worker = |connection: Connection| Connection {
            worker: true,
            ..connection
        };
        let message = |id: &str, from: &str| Frame::Message {
            id: id.to_owned(),
            body: json!({"id": id, "from": from, "to": ["@WCJQSG"], "text": "done"}),
        };
        let opening = [
            Frame::Hello(realm("tern").hello()),
            Frame::Have {
                messages: Vec::new(),
                living: Some(Vec::new()),
            },
        ];
        let standing = |session: &'static str| {
            move |store: &Memory| store.presences().iter().any(|one| one.session == session)
        };
        let (waits, lost) = (recent(0, "SAK9FZ", 1), recent(0, "NOBODY", 2));
        let (later, after) = (recent(0, "NOBODY", 3), recent(0, "NOBODY", 4));
        let began = tokio::time::Instant::now();

        let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), worker, None);
        says(&mut far_writing, &opening).await;
        says(
            &mut far_writing,
            &[
                message(&waits, "SAK9FZ"),
                message(&lost, "NOBODY"),
                present("another"),
            ],
        )
        .await;
        until(&skiff, standing("another")).await;
        drop((far_reading, far_writing));
        let _ = skiff_end.await;

        // Half a minute on the worker links again and says neither
        // again: its sender's presence takes the one. Another comes
        // from the session that never stands.
        let at = |secs: u64| {
            tokio::time::advance((began + Duration::from_secs(secs)) - tokio::time::Instant::now())
        };
        at(30).await;
        let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), worker, None);
        says(&mut far_writing, &opening).await;
        // Our round on #830 (F27): the other is said again, which is
        // the one that waits and gains no time by it.
        says(
            &mut far_writing,
            &[
                message(&lost, "NOBODY"),
                present("sak9fz"),
                message(&later, "NOBODY"),
            ],
        )
        .await;
        until(&skiff, |store| store.message(&waits).is_some()).await;
        said_holding(&format!("said {later} as NOBODY")).await;
        drop((far_reading, far_writing));
        let _ = skiff_end.await;

        // The first waited through both links and no link stands as its
        // time comes, counted from when it first came: it is let go and
        // said once, though two links ended with it waiting. The one
        // that came half a minute on has that long left, and goes then.
        let let_go = || {
            let said = crate::lines::said();
            let said = said.into_iter();
            said.filter(|line| line.contains("and no link with it stood"))
                .collect::<Vec<_>>()
        };
        at(waiting::WAITS_FOR.as_secs() + 5).await;
        let line = said_holding("and no link with it stood").await;
        assert!(
            line.contains(&lost) && !line.contains(&waits) && !line.contains(&later),
            "what was let go with no link: {line}"
        );
        at(waiting::WAITS_FOR.as_secs() + 35).await;
        for _ in 0..100 {
            if let_go().len() > 1 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let said = let_go();
        assert!(
            said.len() == 2 && said[1].contains(&later) && !said[1].contains(&lost),
            "the later one goes as its own time comes: {said:?}"
        );
        let (_skiff_end, _far_reading, mut far_writing) = skiff_over(skiff.clone(), worker, None);
        says(&mut far_writing, &opening).await;
        says(
            &mut far_writing,
            &[present("nobody"), message(&after, "NOBODY")],
        )
        .await;
        until(&skiff, |store| store.message(&after).is_some()).await;
        assert!(
            skiff.message(&lost).is_none(),
            "one whose time ran out between links is taken by a later one"
        );
        assert!(skiff.message(&later).is_none(), "and so is the later one");
        assert_eq!(let_go().len(), 2, "one went twice: {:?}", let_go());
        // Our round on #830 (F32): the two above hold whatever was kept,
        // since a link lets go one whose time is up as it judges it.
        // What says nothing was left kept is that the third link took
        // none up: the second alone did.
        let taken_up = crate::lines::said();
        let taken_up = taken_up.iter().filter(|line| line.contains("takes up"));
        assert_eq!(taken_up.count(), 1, "what a later link took up");
    }

    // Our round on #830 (F25): a link took up what waited before it
    // opened, and one that failed as it opened dropped what it took,
    // kept nowhere and said by no line: a worker's link that comes
    // back and dies in its first writes is the very case this is for.
    #[tokio::test]
    async fn what_waited_outlives_a_link_that_fails_as_it_opens() {
        let skiff = Memory::default();
        let worker = |connection: Connection| Connection {
            worker: true,
            ..connection
        };
        let opening = [
            Frame::Hello(realm("tern").hello()),
            Frame::Have {
                messages: Vec::new(),
                living: Some(Vec::new()),
            },
        ];
        let (waits, settled) = (recent(0, "SAK9FZ", 1), recent(0, "another", 2));
        let message = |id: &str, from: &str| Frame::Message {
            id: id.to_owned(),
            body: json!({"id": id, "from": from, "to": ["@WCJQSG"], "text": "done"}),
        };
        let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), worker, None);
        says(&mut far_writing, &opening).await;
        says(
            &mut far_writing,
            &[
                message(&waits, "SAK9FZ"),
                present("another"),
                message(&settled, "another"),
            ],
        )
        .await;
        until(&skiff, |store| store.message(&settled).is_some()).await;
        drop((far_reading, far_writing));
        let _ = skiff_end.await;

        // The next link's far end hears skiff's hello and is gone, so
        // skiff's end fails as it writes what it opens with.
        let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), worker, None);
        says(&mut far_writing, &opening[..1]).await;
        let mut lines = BufReader::new(far_reading).lines();
        heard_until(&mut lines, |frame| matches!(frame, Frame::Hello(_))).await;
        drop((lines, far_writing));
        let _ = skiff_end.await;

        let (_skiff_end, _far_reading, mut far_writing) = skiff_over(skiff.clone(), worker, None);
        says(&mut far_writing, &opening).await;
        says(&mut far_writing, &[present("sak9fz")]).await;
        until(&skiff, |store| store.message(&waits).is_some()).await;
    }

    // Our round on #830 (F30): every test of what waited ran over the
    // fake, so the store a node opens could keep none of it, or keep
    // it for one copy of itself alone, and pass. A worker's link over
    // the folders, and its next over another copy of them, as a node
    // hands each link one.
    #[tokio::test]
    async fn what_waited_is_kept_by_the_folders_a_node_opens_for_each_copy_of_them() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff =
            store::folders::Folders::open(&dir.path().join("mesh"), &dir.path().join("claims"))
                .expect("the folders open");
        let over = |store: store::folders::Folders| {
            let (near, far) = tokio::io::duplex(1 << 16);
            let (reading, writing) = tokio::io::split(near);
            let skiff_end = tokio::spawn(async move {
                let worker = Connection {
                    worker: true,
                    ..connection(reading, writing)
                };
                run(store, &realm("skiff"), worker, None, None).await
            });
            let (far_reading, far_writing) = tokio::io::split(far);
            (skiff_end, far_reading, far_writing)
        };
        let opening = [
            Frame::Hello(realm("tern").hello()),
            Frame::Have {
                messages: Vec::new(),
                living: Some(Vec::new()),
            },
        ];
        let waits = recent(0, "SAK9FZ", 1);
        let message = Frame::Message {
            id: waits.clone(),
            body: json!({"id": waits, "from": "SAK9FZ", "to": ["@WCJQSG"], "text": "done"}),
        };
        let (skiff_end, far_reading, mut far_writing) = over(skiff.clone());
        says(&mut far_writing, &opening).await;
        says(&mut far_writing, &[message]).await;
        said_holding(&format!("said {waits} as SAK9FZ")).await;
        drop((far_reading, far_writing));
        let _ = skiff_end.await;

        let (_skiff_end, _far_reading, mut far_writing) = over(skiff.clone());
        says(&mut far_writing, &opening).await;
        says(&mut far_writing, &[present("sak9fz")]).await;
        let taken = tokio::time::timeout(PATIENCE, async {
            while skiff.message(&waits).is_none() {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await;
        assert!(
            taken.is_ok(),
            "what waited over the folders was never taken"
        );
    }

    // KP0L6A's review of #830: what a link kept as it ended wrote
    // over what was kept already, with no line. Our round on the
    // fold (F30, F35): links take turns at a machine's claim, and
    // each takes up all that is kept as it begins, so none is kept
    // as a link ends today and the two here are kept by hand; the
    // adding guards the order links end in. A link that finds more
    // than it holds says what it took up, and which it didn't.
    #[tokio::test]
    async fn what_two_links_left_waiting_is_kept_together_for_the_next() {
        let skiff = Memory::default();
        let worker = |connection: Connection| Connection {
            worker: true,
            ..connection
        };
        let came = tokio::time::Instant::now();
        let ids: Vec<String> = (0..80).map(|n| recent(0, "SAK9FZ", n)).collect();
        let left = |ids: &[String], came: tokio::time::Instant| -> Vec<store::Waited> {
            let body = |id: &str| json!({"id": id, "from": "SAK9FZ", "to": ["@WCJQSG"]});
            (ids.iter())
                .map(|id| (came, id.clone(), body(id)))
                .collect()
        };
        // Those kept second came first (our second round, F39), so
        // which are taken up goes by when each came, not by which
        // was kept last.
        skiff.keep_waited("tern", left(&ids[..40], came + Duration::from_secs(1)));
        skiff.keep_waited("tern", left(&ids[40..], came));
        let (_skiff_end, _far_reading, mut far_writing) = skiff_over(skiff.clone(), worker, None);
        says(&mut far_writing, &opening("tern")).await;
        let line = said_holding("takes up").await;
        assert!(
            line.contains("takes up 64 of its messages")
                && line.contains(&ids[0])
                && line.contains(&ids[39])
                && line.contains(&ids[56])
                && line.contains(&ids[79])
                && !line.contains(&ids[55]),
            "what an earlier link left was written over, or more said than taken: {line}"
        );
        let line = said_holding("a link holds").await;
        assert!(
            line.contains("16 more of tern's messages") && line.contains(&ids[40]),
            "which it doesn't take up, the oldest first: {line}"
        );
        assert!(!line.contains(&ids[56]), "{line}");
    }

    /// A Have of no messages naming `living` as the sessions that
    /// live.
    fn naming(living: &[String]) -> Frame {
        Frame::Have {
            messages: Vec::new(),
            living: Some(living.to_vec()),
        }
    }

    /// Five links with tern over `skiff` in turn, each ended holding
    /// the end of one more of `lanes` and each naming every session
    /// as living, so none holds an end another left. A fifth of a
    /// look passes between them, so each end falls due at a time of
    /// its own. Gives the sessions tern has living after.
    async fn five_ended_holding(
        skiff: &Memory,
        dir: &std::path::Path,
        lanes: [&str; 5],
    ) -> Vec<String> {
        let mut living: Vec<String> = Vec::new();
        for (n, ending) in lanes.into_iter().enumerate() {
            let (tern_end, reading, mut writing) = home_over(skiff.clone(), true, dir);
            let opening = [Frame::Hello(realm("tern").hello()), naming(&living)];
            says(&mut writing, &opening).await;
            if n == 0 {
                let said: Vec<Frame> = (lanes.iter().enumerate())
                    .map(|(n, lane)| lane_of(lane, &[&format!("SAK9G{n}")]))
                    .collect();
                says(&mut writing, &said).await;
                living.extend(lanes.map(str::to_owned));
            }
            let seen = format!("seen{n}");
            says(&mut writing, &[ends(ending), present(&seen)]).await;
            until(skiff, |store| standing(store, &seen)).await;
            living.push(seen);
            drop((reading, writing));
            let _ = tern_end.await;
            tokio::time::sleep(LOOK_EVERY / 5).await;
        }
        living
    }

    // KP0L6A's ruling on #801 and #830: each link that ended holding
    // an end started a watch of its own, and each that left messages
    // waiting another, so a worker whose link came and went had as
    // many reading the store at every look as it had links that
    // ended. A machine has one, which every link hands what it
    // leaves. Our round on the fold (F28, F29, F31, F32): the one
    // watch asked as often still where the ends fell due out of
    // step, each looked at a look on from its own time; the clock
    // here runs itself, a look at a time, so each look is over
    // before the next, and the asks are counted half a look off
    // the looks' own beat, so none falls on the count's edge; and
    // an end a session returned from, and one left once every
    // other had gone, were never tried.
    #[tokio::test(start_paused = true)]
    async fn the_ends_links_left_are_looked_at_by_one_watch_a_machine() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let lanes = ["lane01", "lane02", "lane03", "lane04", "lane05"];
        let living = five_ended_holding(&skiff, dir.path(), lanes).await;

        // A sixth stands past every end's time, so each is looked at
        // again a look on, and none is let go.
        let (tern_end, reading, mut writing) = home_over(skiff.clone(), true, dir.path());
        let opening = [Frame::Hello(realm("tern").hello()), naming(&living)];
        says(&mut writing, &opening).await;
        tokio::time::sleep(ENDS_AFTER + LOOK_EVERY * 2 + LOOK_EVERY / 2).await;
        let before = skiff.claims_tried();
        tokio::time::sleep(LOOK_EVERY * 30).await;
        let tried = skiff.claims_tried() - before;
        assert_eq!(
            tried, 30,
            "how often tern's claim was asked for over 30 looks: once a look by one \
             watch, five where each end is looked at by itself"
        );
        assert!(
            lanes.iter().all(|lane| standing(&skiff, lane)),
            "an end went with a link with its machine standing"
        );

        // One of them returns over the sixth and ends again, so the
        // end the sixth leaves of it takes the place of the one the
        // first left: it goes by its new time, the rest at once, as
        // what each link handed is the one watch's to carry out once
        // none stands.
        let again = [
            lane_of("lane01", &["SAK9G0"]),
            ends("lane01"),
            present("back"),
        ];
        says(&mut writing, &again).await;
        until(&skiff, |store| standing(store, "back")).await;
        drop((reading, writing));
        let _ = tern_end.await;
        for lane in &lanes[1..] {
            until(&skiff, |store| !standing(store, lane)).await;
        }
        assert!(
            standing(&skiff, "lane01"),
            "one that returned was carried out by the end it returned from"
        );
        until(&skiff, |store| !standing(store, "lane01")).await;

        // What a link leaves once every end has gone is carried out
        // too: a watch that was over but still listed for its
        // machine would be handed it and never look.
        let (tern_end, reading, mut writing) = home_over(skiff.clone(), true, dir.path());
        says(&mut writing, &opening).await;
        says(&mut writing, &[ends("seen0"), present("last")]).await;
        until(&skiff, |store| standing(store, "last")).await;
        drop((reading, writing));
        let _ = tern_end.await;
        until(&skiff, |store| !standing(store, "seen0")).await;
    }

    // Our round on #830 (F26): what a link left waiting was looked at
    // once, as the last of it came to its time, so one older than that
    // was kept past its own time, by as long as the last came after
    // it, and then said to have gone at its time.
    #[tokio::test(start_paused = true)]
    async fn each_that_waited_is_let_go_at_its_own_time_where_no_link_comes() {
        let skiff = Memory::default();
        let worker = |connection: Connection| Connection {
            worker: true,
            ..connection
        };
        let message = |id: &str| Frame::Message {
            id: id.to_owned(),
            body: json!({"id": id, "from": "NOBODY", "to": ["@WCJQSG"], "text": "done"}),
        };
        let (first, second) = (recent(0, "NOBODY", 1), recent(0, "NOBODY", 2));
        let began = tokio::time::Instant::now();
        let at = |secs: u64| {
            tokio::time::advance((began + Duration::from_secs(secs)) - tokio::time::Instant::now())
        };
        let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), worker, None);
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                message(&first),
            ],
        )
        .await;
        said_holding(&format!("said {first} as NOBODY")).await;
        at(100).await;
        says(&mut far_writing, &[message(&second)]).await;
        said_holding(&format!("said {second} as NOBODY")).await;
        drop((far_reading, far_writing));
        let _ = skiff_end.await;

        let let_go = || {
            let said = crate::lines::said();
            let said = said.into_iter();
            said.filter(|line| line.contains("and no link with it stood"))
                .collect::<Vec<_>>()
        };
        at(waiting::WAITS_FOR.as_secs() + 5).await;
        let line = said_holding("and no link with it stood").await;
        assert!(
            line.contains(&first) && !line.contains(&second),
            "the first goes at its own time: {line}"
        );
        at(waiting::WAITS_FOR.as_secs() + 95).await;
        tokio::time::sleep(Duration::from_secs(1)).await;
        assert_eq!(let_go().len(), 1, "the second went before its time");
        at(waiting::WAITS_FOR.as_secs() + 105).await;
        for _ in 0..100 {
            if let_go().len() > 1 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let said = let_go();
        assert!(
            said.len() == 2 && said[1].contains(&second) && !said[1].contains(&first),
            "the second goes at its own: {said:?}"
        );
    }

    // Our round on #830 (F28, F29): each link here ended before the
    // next began, so nothing showed a link that takes over taking up
    // what waited with the one it replaced, which rests on the older
    // keeping it before its claim goes. And a link of the worker's
    // name that is no worker's took it up too, to keep it without the
    // worker's label once a session of its answered to the name.
    #[tokio::test(start_paused = true)]
    async fn what_waited_is_taken_up_by_the_workers_link_that_takes_over_alone() {
        let skiff = Memory::default();
        let worker = |connection: Connection| Connection {
            worker: true,
            ..connection
        };
        let opening = [
            Frame::Hello(realm("tern").hello()),
            Frame::Have {
                messages: Vec::new(),
                living: Some(Vec::new()),
            },
        ];
        let message = |id: &str, from: &str| Frame::Message {
            id: id.to_owned(),
            body: json!({"id": id, "from": from, "to": ["@WCJQSG"], "text": "done"}),
        };
        let (waits, lost) = (recent(0, "SAK9FZ", 1), recent(0, "NOBODY", 2));
        let settled = recent(0, "another", 3);
        let (older, _older_reading, mut older_writing) = skiff_over(skiff.clone(), worker, None);
        says(&mut older_writing, &opening).await;
        says(
            &mut older_writing,
            &[
                message(&waits, "SAK9FZ"),
                message(&lost, "NOBODY"),
                present("another"),
                message(&settled, "another"),
            ],
        )
        .await;
        until(&skiff, |store| store.message(&settled).is_some()).await;

        // A newer link of the worker's while the older stands.
        let (newer, newer_reading, mut newer_writing) = skiff_over(skiff.clone(), worker, None);
        says(&mut newer_writing, &opening).await;
        says(&mut newer_writing, &[present("sak9fz")]).await;
        until(&skiff, |store| store.message(&waits).is_some()).await;
        let ended = older.await.expect("the older link's end runs to its end");
        assert!(
            ended.is_err_and(|why| why.to_string().contains("took over")),
            "the older link was taken over"
        );
        drop((newer_reading, newer_writing));
        let _ = newer.await;

        // One of the same name that is no worker's takes none up, so
        // the other is let go at its time, said as never taken.
        let (peer, peer_reading, mut peer_writing) = skiff_over(skiff.clone(), |as_is| as_is, None);
        says(&mut peer_writing, &opening).await;
        says(&mut peer_writing, &[present("nobody")]).await;
        let nobody = |store: &Memory| store.presences().iter().any(|one| one.session == "nobody");
        until(&skiff, nobody).await;
        drop((peer_reading, peer_writing));
        let _ = peer.await;
        tokio::time::advance(waiting::WAITS_FOR + Duration::from_secs(5)).await;
        let line = said_holding("and no link with it stood").await;
        assert!(line.contains(&lost), "what no worker's link took: {line}");
        assert!(skiff.message(&lost).is_none(), "a peer's link took it");
        let taken_up = crate::lines::said();
        let taken_up = taken_up.iter().filter(|line| line.contains("takes up"));
        assert_eq!(
            taken_up.count(),
            1,
            "what a link that is no worker's took up"
        );
    }

    // Our round on #789 (F28): nothing let a waiting message go, so the
    // bound dropped, or counted from each judgement, passed every test;
    // and only a presence said over the link took one, so the look's own
    // judging of them could go unseen.
    #[tokio::test(start_paused = true)]
    async fn one_waits_only_so_long_for_its_presence_and_at_each_look() {
        let skiff = Memory::default();
        let (_skiff_end, _far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        let (looked, late) = (recent(0, "LOOKED", 1), recent(0, "SAK9FZ", 2));
        let (lost, after) = (recent(0, "NOBODY", 3), recent(0, "SAK9FZ", 4));
        let settled = recent(0, "another", 5);
        let message = |id: &str, from: &str| Frame::Message {
            id: id.to_owned(),
            body: json!({"id": id, "from": from, "to": ["@WCJQSG"], "text": "done"}),
        };
        let began = tokio::time::Instant::now();
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                message(&looked, "LOOKED"),
                message(&late, "SAK9FZ"),
                message(&lost, "NOBODY"),
                present("another"),
                message(&settled, "another"),
            ],
        )
        .await;
        // Our round on #822 (F35): waited on by its presence alone,
        // the pass that presence brought could still be judging what
        // waits, and take the one below where a look was to.
        until(&skiff, |store| store.message(&settled).is_some()).await;

        // A presence of the worker's that no frame of this link's put,
        // as one held back and put later is: only a look judges by it.
        skiff
            .put_presence("looked", "tern", &json!({"session": "looked"}))
            .expect("tern's session kept");
        until(&skiff, |store| store.message(&looked).is_some()).await;

        // Near the end of its time one still waits, and is taken.
        let nearly = waiting::WAITS_FOR.saturating_sub(Duration::from_secs(5));
        tokio::time::advance(nearly.saturating_sub(began.elapsed())).await;
        says(&mut far_writing, &[present("sak9fz")]).await;
        until(&skiff, |store| store.message(&late).is_some()).await;

        // Past it, counted from when it came, its presence is too late.
        tokio::time::advance(Duration::from_secs(10)).await;
        says(
            &mut far_writing,
            &[present("nobody"), message(&after, "SAK9FZ")],
        )
        .await;
        until(&skiff, |store| store.message(&after).is_some()).await;
        assert!(
            skiff.message(&lost).is_none(),
            "one whose time ran out is taken by a presence that came after"
        );
    }

    // Our round on #789 (F29): one that waited was judged again only by
    // tests of the reason it waited, so a second judgement that looked
    // at its sender's presence alone passed them all.
    #[tokio::test]
    async fn one_that_waited_is_judged_whole_again_as_its_presence_comes() {
        let skiff = Memory::default();
        let (_skiff_end, _far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        let (plain, written) = (recent(0, "SAK9FZ", 1), recent(0, "SAK9FZ", 2));
        let (answering, machines) = (recent(0, "SAK9FZ", 3), recent(0, "WCJQSG", 4));
        let after = recent(0, "SAK9FZ", 5);
        let message = |id: &str, said: Value| {
            let mut body = json!({"id": id, "from": "SAK9FZ", "to": ["@WCJQSG"], "text": "go"});
            if let (Some(body), Value::Object(said)) = (body.as_object_mut(), said) {
                body.extend(said);
            }
            Frame::Message {
                id: id.to_owned(),
                body,
            }
        };
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                message(&plain, json!({})),
                message(&written, json!({})),
                message(&answering, json!({"intent": "fyi", "re": machines})),
                present("another"),
            ],
        )
        .await;
        let standing = |session: &'static str| {
            move |store: &Memory| store.presences().iter().any(|one| one.session == session)
        };
        until(&skiff, standing("another")).await;

        // Our second round (F74): one no presence names is judged by
        // that alone, so what waits costs the store no read at each of
        // the worker's presences.
        let read = skiff.messages_read();
        says(&mut far_writing, &[present("someone")]).await;
        until(&skiff, standing("someone")).await;
        assert_eq!(
            skiff.messages_read(),
            read,
            "what still waits is read from the store as another's presence comes"
        );

        // As they wait, skiff comes to hold one's id, and what another
        // answers comes to be the whole machine's. The store keeps the
        // first under an id today, so the first of these pins what the
        // link leans on rather than what it does itself: the owner asked
        // for it back once our second round had taken it out.
        skiff.send_here(
            &written,
            json!({"id": written, "to": ["@SAK9FZ"], "text": "ours"}),
        );
        skiff.send_here(
            &machines,
            json!({"id": machines, "to": ["#machine"], "intent": "hold", "text": "a reboot"}),
        );
        says(
            &mut far_writing,
            &[present("sak9fz"), message(&after, json!({}))],
        )
        .await;
        until(&skiff, |store| store.message(&after).is_some()).await;
        // Our round on #795 (F35): the store would keep the first by
        // itself, so what the link says of it is what pins the link.
        said_holding(&format!("said {written} again")).await;
        assert!(
            skiff.message(&plain).is_some(),
            "one that waited isn't taken as its presence comes"
        );
        assert_eq!(
            skiff
                .message(&written)
                .and_then(|body| body["text"].as_str().map(str::to_owned)),
            Some("ours".to_owned()),
            "one that waited wrote over a message skiff came to hold"
        );
        assert!(
            skiff.message(&answering).is_none(),
            "one that waited answers what came to be the whole machine's"
        );
    }

    // The same finding: a name free as a message signed with it came may
    // be a session's elsewhere by the time the worker's presence lists
    // it, and the session kept without it learns its words went nowhere
    // only if the second judgement is the whole one. A look may judge
    // what waits before the presence does, as a link's first is due at
    // once and is taken at any turn of its loop; it leaves it waiting
    // (the test below this one), so either order tells.
    #[tokio::test(start_paused = true)]
    async fn one_that_waited_as_a_name_since_taken_elsewhere_is_let_go_and_told() {
        let skiff = Memory::default();
        let (_skiff_end, _far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        let (waits, after) = (recent(0, "QUEST1", 1), recent(0, "C0FFEE12", 2));
        let message = |id: &str, from: &str| Frame::Message {
            id: id.to_owned(),
            body: json!({"id": id, "from": from, "to": ["@WCJQSG"], "text": "done"}),
        };
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                message(&waits, "QUEST1"),
                present("another"),
            ],
        )
        .await;
        let another = |store: &Memory| store.presences().iter().any(|one| one.session == "another");
        until(&skiff, another).await;

        // A session here takes the name, which no watch tells of, so
        // the worker's presence listing it, or a look before it,
        // next judges what waits.
        let hub = json!({"session": "hub", "addresses": ["QUEST1"]});
        skiff.miss_start("hub", hub, true);
        let lane = Frame::Presence {
            session: "lane".to_owned(),
            body: json!({"session": "lane", "addresses": ["C0FFEE12", "QUEST1"]}),
            leases: None,
            held: None,
            started_by: None,
        };
        says(&mut far_writing, &[lane, message(&after, "C0FFEE12")]).await;
        until(&skiff, |store| store.message(&after).is_some()).await;
        assert!(
            skiff.message(&waits).is_none(),
            "one that waited is taken as a name a session here answers to"
        );
        let told = format!("Words {waits} from tern were signed as QUEST1");
        let texts: Vec<String> = skiff
            .message_ids(0)
            .iter()
            .filter_map(|id| skiff.message(id))
            .filter_map(|body| body["text"].as_str().map(str::to_owned))
            .collect();
        assert!(
            texts.iter().any(|text| text.contains(&told)),
            "the session kept without the name isn't told: {texts:?}"
        );
    }

    // The gate, on 4 December 2026: the test above failed now and then
    // (19 of 600 runs on a busy machine), as a look came between the
    // name being taken and the worker's presence listing it, let what
    // waited go, and told nobody, no session being kept without the
    // name yet. The worker's session never learnt its words went
    // nowhere. Here a look is made to come first: it takes a second
    // message, whose sender's presence no frame of this link's put, in
    // the pass that judges the first. Our round on #807 (F26): the
    // pass a presence brings waits on a reading, so the name could be
    // taken while the one before was still at it, and that pass, no
    // look, judge first. A message said after that presence is waited
    // on, so its pass is over and only a look judges next.
    #[tokio::test(start_paused = true)]
    async fn one_that_waited_as_a_name_since_taken_is_told_though_a_look_judged_it_first() {
        let skiff = Memory::default();
        let (_skiff_end, _far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        let (waits, looked) = (recent(0, "QUEST1", 1), recent(0, "LOOKED", 2));
        let (after, settled) = (recent(0, "C0FFEE12", 3), recent(0, "another", 4));
        let message = |id: &str, from: &str| Frame::Message {
            id: id.to_owned(),
            body: json!({"id": id, "from": from, "to": ["@WCJQSG"], "text": "done"}),
        };
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                message(&waits, "QUEST1"),
                message(&looked, "LOOKED"),
                present("another"),
                message(&settled, "another"),
            ],
        )
        .await;
        until(&skiff, |store| store.message(&settled).is_some()).await;

        // A session here takes the name, and then what waits is judged
        // with no frame of the worker's: the other message is taken.
        let hub = json!({"session": "hub", "addresses": ["QUEST1"]});
        skiff.miss_start("hub", hub, true);
        skiff
            .put_presence("looked", "tern", &json!({"session": "looked"}))
            .expect("tern's session kept");
        until(&skiff, |store| store.message(&looked).is_some()).await;

        let lane = Frame::Presence {
            session: "lane".to_owned(),
            body: json!({"session": "lane", "addresses": ["C0FFEE12", "QUEST1"]}),
            leases: None,
            held: None,
            started_by: None,
        };
        says(&mut far_writing, &[lane, message(&after, "C0FFEE12")]).await;
        until(&skiff, |store| store.message(&after).is_some()).await;
        assert!(
            skiff.message(&waits).is_none(),
            "one that waited is taken as a name a session here answers to"
        );
        let told = format!("Words {waits} from tern were signed as QUEST1");
        let texts: Vec<String> = skiff
            .message_ids(0)
            .iter()
            .filter_map(|id| skiff.message(id))
            .filter_map(|body| body["text"].as_str().map(str::to_owned))
            .collect();
        assert!(
            texts.iter().any(|text| text.contains(&told)),
            "the session kept without the name isn't told: {texts:?}"
        );
    }

    /// A link to skiff, a home node, whose far end has said, as the
    /// worker tern: a message from QUEST1 and one from LOOKED, neither
    /// a session of its, then the session `another` and a message of
    /// that one's, which skiff has kept, so the two before it wait and
    /// no pass a frame brought is still judging them. A look may be:
    /// it reads presence on a thread apart, so a test that stands a
    /// session untold and then moves the clock first has the link
    /// keep one more frame, which it takes only between passes. With
    /// it, the ids of the two that wait.
    async fn two_wait(skiff: &Memory) -> (WriteHalf<DuplexStream>, String, String) {
        let (skiff_end, far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        // Left to run for as long as the test does.
        drop(tokio::spawn(async move {
            let _kept = far_reading;
            let _ = skiff_end.await;
        }));
        let (waits, looked) = (recent(0, "QUEST1", 1), recent(0, "LOOKED", 2));
        let settled = recent(0, "another", 3);
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                signed(&waits, "QUEST1"),
                signed(&looked, "LOOKED"),
                present("another"),
                signed(&settled, "another"),
            ],
        )
        .await;
        until(skiff, |store| store.message(&settled).is_some()).await;
        (far_writing, waits, looked)
    }

    // The owner's row of 4 December 2026 (b7ebcd4f): a room's seat signed
    // 66 messages with a name a session at home held. Home took none and
    // told the seat of the first alone, at the first address it listed,
    // a quest it was once on, so each send after read as sent and the
    // seat waited on an answer that could never come. What a lane said
    // before its link opened comes all at once as the link catches up,
    // so that is told once for the name; each word it signs so after is
    // told by its id, once however often it is said, at its session's
    // own address, and once at an address two sessions share.
    #[tokio::test]
    async fn each_word_a_lane_signs_with_a_taken_name_once_linked_is_told_by_its_id() {
        let skiff = Memory::default();
        let hub = json!({"session": "hub001", "addresses": ["QUEST1"]});
        skiff.start_here("hub001", hub, true);
        let before = [recent(60_000, "QUEST1", 1), recent(60_000, "QUEST1", 2)];
        let (_skiff_end, _far_reading, mut far_writing) = a_lane_saying(&skiff, &["QUEST1"]).await;
        let once_on = |session: &str, own: &[&str]| {
            let addresses = [&["OLDER1", "QUEST1"], own].concat();
            Frame::Presence {
                session: session.to_owned(),
                body: json!({"session": session, "addresses": addresses}),
                leases: None,
                held: None,
                started_by: None,
            }
        };
        let lanes = [
            once_on("lane-a5e1c97f", &["A5E1C97F"]),
            once_on("lane-b", &[]),
            once_on("lane-c", &[]),
        ];
        says(&mut far_writing, &lanes).await;
        until(&skiff, |store| {
            let kept = store.presences();
            ["lane-a5e1c97f", "lane-b", "lane-c"]
                .iter()
                .all(|lane| kept.iter().any(|presence| presence.session == *lane))
        })
        .await;
        let since = [recent(0, "QUEST1", 3), recent(0, "QUEST1", 4)];
        let after = recent(0, "LANE01", 5);
        let said: Vec<Frame> = (before.iter().chain(&since).chain(&since[..1]))
            .map(|id| signed(id, "QUEST1"))
            .chain([signed(&after, "LANE01")])
            .collect();
        says(&mut far_writing, &said).await;
        until(&skiff, |store| store.message(&after).is_some()).await;

        let mut told: Vec<(String, String)> = [&before[0], &since[0], &since[1]]
            .into_iter()
            .flat_map(|id| ["A5E1C97F", "LANE01", "OLDER1"].map(|to| (id.clone(), to.to_owned())))
            .collect();
        told.sort();
        assert_eq!(
            told_signed_as(&skiff, "QUEST1"),
            told,
            "the first from before the link, then each word since, by its id: at each \
             session's own address, and once at the one two lanes are heard by"
        );
        assert!(
            (before.iter().chain(&since)).all(|id| skiff.message(id).is_none()),
            "a word signed with a name a session here answers to is taken"
        );
    }

    // A worker says what it likes, and each telling is a finding written
    // at home, so a link writes no more tellings by id in a minute than
    // words may wait on it at once. Only a telling written counts: a
    // word nobody is told of, or whose id the mesh doesn't write, spends
    // none. Past the bound a name is still told once.
    #[tokio::test]
    async fn a_link_writes_no_more_tellings_by_id_a_minute_than_its_bound() {
        let skiff = Memory::default();
        let hub = json!({"session": "hub001", "addresses": ["QUEST1", "QUEST2", "QUEST3"]});
        skiff.start_here("hub001", hub, true);
        let (_skiff_end, _far_reading, mut far_writing) =
            a_lane_saying(&skiff, &["QUEST1", "QUEST3"]).await;
        let after = recent(0, "LANE01", 0);
        // QUEST2 is a name lane01 never said, so nobody is told of these.
        let untold = (1..=3).map(|n| signed(&recent(0, "QUEST2", n), "QUEST2"));
        let unwritten = signed(&format!("{} not an id", recent(0, "QUEST1", 99)), "QUEST1");
        let past = [recent(0, "QUEST3", 1), recent(0, "QUEST3", 2)];
        let said: Vec<Frame> = untold
            .chain([unwritten])
            .chain((1..=waiting::MOST + 2).map(|n| signed(&recent(0, "QUEST1", n), "QUEST1")))
            .chain(past.iter().map(|id| signed(id, "QUEST3")))
            .chain([signed(&after, "LANE01")])
            .collect();
        says(&mut far_writing, &said).await;
        until(&skiff, |store| store.message(&after).is_some()).await;

        let told = told_signed_as(&skiff, "QUEST1");
        assert_eq!(
            told.len(),
            waiting::MOST + 1,
            "once for the name, of the word whose id the mesh doesn't write, then each \
             word by its id up to the bound and none past it: {told:?}"
        );
        assert_eq!(
            told.iter()
                .filter(|(id, _)| id == "with an id the mesh doesn't write")
                .count(),
            1,
            "the word with no id to quote is told once for the name, and keeps no place"
        );
        assert_eq!(
            told_signed_as(&skiff, "QUEST3"),
            [(past[0].clone(), "LANE01".to_owned())],
            "past the bound a name is still told once, by the first word signed with it"
        );
        assert_eq!(
            told_signed_as(&skiff, "QUEST2"),
            [],
            "and a word signed with a name no lane was kept without tells nobody"
        );
    }

    /// A message `id` a worker's session says, signed `from`.
    fn signed(id: &str, from: &str) -> Frame {
        Frame::Message {
            id: id.to_owned(),
            body: json!({"id": id, "from": from, "to": ["@WCJQSG"], "text": "done"}),
        }
    }

    /// What each message `store` holds says.
    fn texts(store: &Memory) -> Vec<String> {
        (store.message_ids(0).iter())
            .filter_map(|id| store.message(id))
            .filter_map(|body| body["text"].as_str().map(str::to_owned))
            .collect()
    }

    // Our round on #807 (F23 to F25): one that waits on as a name
    // taken since has two other ends, and neither was pinned. Its time
    // bounds it as any that waits, and the log then said its sender
    // held no presence, where the name's taking was why: it now names
    // the session that holds the name. And where the name comes free
    // first, it is taken as its sender's once that one lists it.
    #[tokio::test(start_paused = true)]
    async fn one_that_waited_as_a_name_taken_since_goes_at_its_time_saying_who_holds_it() {
        let lane = || Frame::Presence {
            session: "lane".to_owned(),
            body: json!({"session": "lane", "addresses": ["C0FFEE12", "QUEST1"]}),
            leases: None,
            held: None,
            started_by: None,
        };
        let hub = json!({"session": "hub", "addresses": ["QUEST1"]});
        let after = recent(0, "C0FFEE12", 4);

        let skiff = Memory::default();
        let (mut far_writing, waits, looked) = two_wait(&skiff).await;
        skiff.miss_start("hub", hub.clone(), true);
        // A look may be judging the two already, on what it read
        // before hub stood, and reads the clock once that reading is
        // back: were the time moved under it, it would let both go as
        // of no presence, hub unseen (1 run in 280 did). The link
        // takes a frame only between such passes, so once it has kept
        // one more of another's, none that read before hub is left.
        let between = recent(0, "another", 5);
        says(&mut far_writing, &[signed(&between, "another")]).await;
        until(&skiff, |store| store.message(&between).is_some()).await;
        tokio::time::advance(waiting::WAITS_FOR + LOOK_EVERY).await;
        says(&mut far_writing, &[lane(), signed(&after, "C0FFEE12")]).await;
        until(&skiff, |store| store.message(&after).is_some()).await;
        let logged = said_holding("without that name within").await;
        let why = format!("tern said {waits} as QUEST1, which hub here answers to now");
        assert!(logged.contains(&why), "why it went at its time: {logged}");
        // Our round on #822 (F28): the other that waited went in the
        // same pass, signed with a name nobody holds, so a line that
        // blamed hub for each whose time was up passed.
        let other = said_holding("holds no presence through it within 120 s of it").await;
        let whose = format!("tern said {looked} as LOOKED, which holds");
        assert!(other.contains(&whose), "the other's own line: {other}");
        assert!(!other.contains("answers to"), "nobody holds it: {other}");
        assert!(
            skiff.message(&waits).is_none(),
            "one whose time was up is taken"
        );
        // F29: a look most likely let it go before the lane came, when
        // there was nobody to tell, so this says only that nothing
        // was written of it, not that the bound beat a presence.
        let told = texts(&skiff);
        assert!(
            !told.iter().any(|text| text.contains(&waits)),
            "a refusal was written of one let go at its time: {told:?}"
        );

        // The name comes free after a look has left it waiting: the
        // look took the other message, whose sender's presence no
        // frame put.
        let skiff = Memory::default();
        let (mut far_writing, waits, looked) = two_wait(&skiff).await;
        skiff.miss_start("hub", hub.clone(), true);
        skiff
            .put_presence("looked", "tern", &json!({"session": "looked"}))
            .expect("tern's session kept");
        until(&skiff, |store| store.message(&looked).is_some()).await;
        skiff.miss_start("hub", hub, false);
        says(&mut far_writing, &[lane(), signed(&after, "C0FFEE12")]).await;
        until(&skiff, |store| store.message(&after).is_some()).await;
        // This half holds on main, so it rides in a test the other
        // half makes red: `scripts/red-first.sh` refuses an added
        // test that passes before the fix (our round on #822, F30).
        assert!(
            skiff.message(&waits).is_some(),
            "one whose name came free isn't taken as its sender's"
        );
    }

    // Our round on #822 (F26, F27): no test said a long word through
    // the lines one that waits begins and ends in, so each cut could
    // go and the suite pass; nor did any put the name's holder on
    // another machine, so the line could say `here` of it. And an id
    // was cut to 40 characters unmarked, where the mesh writes one
    // longer than that for a sender with a long name: a search for
    // the id missed those lines, and two that began alike read as one.
    #[tokio::test(start_paused = true)]
    async fn one_that_waits_is_said_by_its_whole_id_and_no_more_of_a_long_word() {
        let skiff = Memory::default();
        let (skiff_end, far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        // Left to run for as long as the test does.
        drop(tokio::spawn(async move {
            let _kept = far_reading;
            let _ = skiff_end.await;
        }));
        // An id as the mesh writes one for a sender with a long name,
        // and one no mesh writes, signed with a name longer than a
        // line.
        let now = jiff::Timestamp::now().as_millisecond();
        let whole = format!("{now}-{}-4242-0000ab12", "Q".repeat(30));
        let odd = format!("{now}-{}", "a b".repeat(100));
        let (name, shown) = ("N".repeat(2000), "N".repeat(40));
        let settled = recent(0, "another", 3);
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                signed(&whole, "QUEST1"),
                signed(&odd, &name),
                present("another"),
                signed(&settled, "another"),
            ],
        )
        .await;
        until(&skiff, |store| store.message(&settled).is_some()).await;
        let cut_id = format!("(cut from {} bytes) as {shown}, which holds", odd.len());
        let begins = said_holding("through it, so it waits for one").await;
        assert!(
            begins.contains(&whole),
            "its id whole as it waits: {begins}"
        );
        let begins = said_holding(&format!("{cut_id} no presence through it, so it waits")).await;
        assert!(begins.len() < 400, "no more than a line: {begins}");

        // A session through another machine takes the name of the one
        // that waits, which then waits on untold until its time is up.
        let hub = json!({"session": "hub", "addresses": ["QUEST1"]});
        skiff.start_elsewhere("hub", "kestrel", hub);
        tokio::time::advance(waiting::WAITS_FOR + LOOK_EVERY).await;
        let ends = said_holding("which hub through kestrel answers to now").await;
        let said = format!("tern said {whole} as QUEST1, which hub");
        assert!(ends.contains(&said), "its id whole as it goes: {ends}");
        let ends = said_holding(&format!("{cut_id} no presence through it within 120 s")).await;
        assert!(ends.len() < 400, "no more than a line: {ends}");
        said_whole();
    }

    /// Each of tern's words `store` holds a telling of, that it was
    /// signed as `name` and went no further, by its id and the address
    /// told, in order.
    fn told_signed_as(store: &Memory, name: &str) -> Vec<(String, String)> {
        let signed = format!(" from tern were signed as {name},");
        let mut told: Vec<(String, String)> = (store.message_ids(0).iter())
            .filter_map(|id| store.message(id))
            .filter_map(|body| {
                let text = body["text"].as_str()?;
                let (id, rest) = text.strip_prefix("Words ")?.split_once(&signed)?;
                let (_, heard) = rest.split_once("you are still heard as ")?;
                Some((id.to_owned(), heard.split_once(',')?.0.to_owned()))
            })
            .collect();
        told.sort();
        told
    }

    /// A worker's lane, heard by the address SAK9FZ.
    fn lane() -> Frame {
        Frame::Presence {
            session: "lane01".to_owned(),
            body: json!({"session": "lane01", "addresses": ["SAK9FZ"]}),
            leases: None,
            held: None,
            started_by: None,
        }
    }

    /// A worker's lane `session`, heard by `addresses`.
    fn lane_of(session: &str, addresses: &[&str]) -> Frame {
        Frame::Presence {
            session: session.to_owned(),
            body: json!({"session": session, "addresses": addresses}),
            leases: None,
            held: None,
            started_by: None,
        }
    }

    /// `frame`, a presence, saying `value` under `key` too.
    fn with(mut frame: Frame, key: &str, value: Value) -> Frame {
        if let Frame::Presence { body, .. } = &mut frame {
            body[key] = value;
        }
        frame
    }

    /// A machine's word that `session` ended there.
    fn ends(session: &str) -> Frame {
        Frame::Ended {
            session: session.to_owned(),
        }
    }

    /// Whether `store` holds, living or gone, a presence of `session`
    /// as `machine`'s.
    fn ever_of(store: &Memory, session: &str, machine: &str) -> bool {
        let its = |one: &store::Presence| {
            one.session == session && one.elsewhere.as_deref() == Some(machine)
        };
        store.presences().iter().any(its) || store.gone().iter().any(its)
    }

    /// What `machine`'s end says as its link opens, holding nothing.
    fn opening(machine: &str) -> [Frame; 2] {
        [
            Frame::Hello(realm(machine).hello()),
            Frame::Have {
                messages: Vec::new(),
                living: Some(Vec::new()),
            },
        ]
    }

    /// Whether `store` holds a presence of `session`.
    fn standing(store: &Memory, session: &str) -> bool {
        store.presences().iter().any(|one| one.session == session)
    }

    /// Whether `store` holds a presence of `session` through `machine`.
    fn through(store: &Memory, session: &str, machine: &str) -> bool {
        (store.presences().iter())
            .any(|one| one.session == session && one.elsewhere.as_deref() == Some(machine))
    }

    /// Moves the clock on by `long`, a look at a time as a running
    /// clock brings them, since one jump of the whole time fires one
    /// look; then waits until the link `writing` says to has taken
    /// `sentinel`, a session said after, so what the time brought is
    /// behind it. A look due as the sentinel comes may still run
    /// after it: what must be over is waited on by its own effect.
    async fn passes(
        store: &Memory,
        writing: &mut WriteHalf<DuplexStream>,
        long: Duration,
        sentinel: &str,
    ) {
        let mut left = long;
        while !left.is_zero() {
            let step = left.min(LOOK_EVERY);
            tokio::time::advance(step).await;
            tokio::task::yield_now().await;
            left -= step;
        }
        says(writing, &[present(sentinel)]).await;
        until(store, |store| standing(store, sentinel)).await;
    }

    // A worker's node on an older build reads its own fenced session as
    // ended for a moment, says so, and says the session again. The home
    // node carried the end out at once, so it and every machine it tells
    // saw the session go and come back, and a sender there was told
    // nobody ran under the address though its words were delivered: seen
    // twice of two sends on 4 December 2026. The older nodes run on, so
    // the home node holds a worker's end a moment for the session's
    // return.
    #[tokio::test(start_paused = true)]
    async fn a_workers_end_taken_back_within_its_hold_leaves_the_session_standing() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let (_tern_end, tern_reading, mut tern_writing) =
            home_over(skiff.clone(), true, dir.path());
        let (_kestrel_end, kestrel_reading, mut kestrel_writing) =
            home_over(skiff.clone(), false, dir.path());
        says(&mut kestrel_writing, &opening("kestrel")).await;
        says(&mut tern_writing, &opening("tern")).await;
        says(&mut tern_writing, &[lane()]).await;
        let mut kestrel = BufReader::new(kestrel_reading).lines();
        heard_until(&mut kestrel, |frame| presence_of(frame, "lane01")).await;

        let ended = Frame::Ended {
            session: "lane01".to_owned(),
        };
        says(&mut tern_writing, &[ended, present("another")]).await;
        until(&skiff, |store| standing(store, "another")).await;
        assert!(
            standing(&skiff, "lane01"),
            "a worker's end is carried out before its session could return"
        );
        // What is sent it meanwhile goes to its machine, as it does in
        // the moment before any end is known.
        let sent = recent(0, "WCJQSG", 1);
        said(&skiff, &sent, "@SAK9FZ");
        let mut tern = BufReader::new(tern_reading).lines();
        heard_until(&mut tern, |frame| message_of(frame, &sent)).await;

        // Our round on #794 (F38): said again as it was, the return
        // left nothing to wait on, so the clock could move before the
        // link had it and a look carry the end out first. It comes
        // back changed, and the clock moves once that stands.
        says(&mut tern_writing, &[with(lane(), "title", json!("back"))]).await;
        until(&skiff, |store| {
            (store.presences().iter())
                .any(|one| one.session == "lane01" && one.body["title"] == "back")
        })
        .await;
        // F34: the line the log is watched for, said of the first
        // return however short it was.
        let line = said_holding("so it stands").await;
        assert!(line.contains("lane01"), "what returned: {line}");
        tokio::time::advance(Duration::from_secs(30)).await;
        says(&mut tern_writing, &[present("third")]).await;
        let heard = heard_until(&mut kestrel, |frame| presence_of(frame, "third")).await;
        assert!(
            !heard
                .iter()
                .any(|frame| matches!(frame, Frame::Ended { session } if session == "lane01")),
            "a peer is told the session ended: {heard:?}"
        );
        assert!(
            standing(&skiff, "lane01") && skiff.gone().is_empty(),
            "the session that returned is let go: {:?}",
            skiff.gone()
        );
    }

    // A session that truly ended reads as living only for the hold,
    // counted from the first its worker said of it, so a worker saying
    // it over and over keeps nothing standing; and its id is free for
    // another machine's session once the end is carried out.
    //
    // The owner's finding of 4 December 2026: a worker's node replaced
    // as it ran had its sessions back 12.9 to 14.3 s after its socket
    // went, and five seconds had let one go inside that. So the hold
    // is twenty, pinned here by its length.
    #[tokio::test(start_paused = true)]
    async fn a_workers_end_is_carried_out_twenty_seconds_after_it_first_came() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let (_tern_end, _tern_reading, mut tern_writing) =
            home_over(skiff.clone(), true, dir.path());
        says(&mut tern_writing, &opening("tern")).await;
        says(&mut tern_writing, &[lane()]).await;
        until(&skiff, |store| standing(store, "lane01")).await;

        let ended = || Frame::Ended {
            session: "lane01".to_owned(),
        };
        let began = tokio::time::Instant::now();
        says(&mut tern_writing, &[ended(), present("another")]).await;
        until(&skiff, |store| standing(store, "another")).await;
        assert!(
            standing(&skiff, "lane01"),
            "a worker's end is carried out before its session could return"
        );
        tokio::time::advance(Duration::from_secs(14)).await;
        says(&mut tern_writing, &[ended(), present("third")]).await;
        until(&skiff, |store| standing(store, "third")).await;
        assert!(standing(&skiff, "lane01"), "it is carried out early");

        until(&skiff, |store| !standing(store, "lane01")).await;
        let took = began.elapsed();
        assert!(
            (Duration::from_secs(20)..Duration::from_secs(22)).contains(&took),
            "a worker's end was carried out {took:?} after it first came"
        );
        assert!(
            skiff.gone().iter().any(|one| one.session == "lane01"),
            "the session that ended isn't kept as gone"
        );

        let (_wren_end, _wren_reading, mut wren_writing) =
            home_over(skiff.clone(), true, dir.path());
        says(&mut wren_writing, &opening("wren")).await;
        says(&mut wren_writing, &[lane()]).await;
        until(&skiff, |store| {
            (store.presences().iter())
                .any(|one| one.session == "lane01" && one.elsewhere.as_deref() == Some("wren"))
        })
        .await;
    }

    // The owner's finding of 4 December 2026: a worker's node replaced
    // as it runs says its sessions ended, drops its link, and opens
    // the next naming none, its sessions saying their presence again
    // seconds later. Ends held were carried out as the link dropped,
    // and a Have let go at once of every session it didn't name, so
    // the home node kept no record of a lane for those seconds and a
    // sender there was told nobody ran under its address. An end held
    // as its link drops outlives it, and the next link's Have holds
    // each session it doesn't name as an end said is held. What is
    // shown is the home node's record, which reads out of reach while
    // no link stands: a peer's stub of the lane still goes with the
    // link, as every stub does.
    #[tokio::test(start_paused = true)]
    async fn a_workers_sessions_stand_while_its_node_is_replaced_and_they_say_it_again() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let (tern_end, tern_reading, mut tern_writing) = home_over(skiff.clone(), true, dir.path());
        says(&mut tern_writing, &opening("tern")).await;
        let said = [lane(), lane_of("lane02", &["SAK9G2"]), ends("lane01")];
        says(&mut tern_writing, &said).await;
        says(&mut tern_writing, &[present("another")]).await;
        until(&skiff, |store| standing(store, "another")).await;
        drop((tern_reading, tern_writing));
        let _ = tern_end.await;
        assert!(
            standing(&skiff, "lane01"),
            "the end a link held is carried out as the link ends"
        );

        // Its next link names none, and each stands on; one says its
        // presence again 14 s on, changed so it can be waited on.
        let (_tern_end, _tern_reading, mut tern_writing) =
            home_over(skiff.clone(), true, dir.path());
        says(&mut tern_writing, &opening("tern")).await;
        passes(&skiff, &mut tern_writing, Duration::from_secs(14), "third").await;
        assert!(
            standing(&skiff, "lane01") && standing(&skiff, "lane02") && standing(&skiff, "another"),
            "a Have that names none lets its sessions go at once: {:?}",
            skiff.gone()
        );
        says(&mut tern_writing, &[with(lane(), "title", json!("back"))]).await;
        until(&skiff, |store| {
            (store.presences().iter())
                .any(|one| one.session == "lane01" && one.body["title"] == "back")
        })
        .await;

        // Those that never say it again go once the hold is over.
        until(&skiff, |store| !standing(store, "lane02")).await;
        passes(&skiff, &mut tern_writing, ENDS_AFTER, "fourth").await;
        let mut gone: Vec<String> = (skiff.gone().into_iter()).map(|one| one.session).collect();
        gone.sort();
        assert_eq!(gone, ["another", "lane02"], "what the Have left ended");
        assert!(
            standing(&skiff, "lane01"),
            "the one that returned is let go"
        );
        // Our round on #801's second version (F85): one line says how
        // they fared, and none says tern said any of them ended.
        let line = said_holding("Have left out").await;
        assert!(
            line.contains("left out 3 sessions it had: 1 said their presence again")
                && line.ends_with("and 2 were let go"),
            "how those a Have left out fared: {line}"
        );
        let each = (crate::lines::said().iter())
            .filter(|line| line.contains("ended and said it again"))
            .count();
        assert_eq!(
            each, 0,
            "a return after a Have is said as an end the worker said"
        );
    }

    // Our round on #801's second version (F76): an end held as its
    // link ended was left for the worker's next Have, so a worker that
    // never linked again kept a session it had said ended for good,
    // and one whose link came and went inside the hold had it held
    // afresh each time. An end outlives its link: it is carried out
    // at its time, counted from when it first came, where no link
    // with the machine stands then.
    #[tokio::test(start_paused = true)]
    async fn an_end_held_as_its_link_ends_is_carried_out_at_its_time_whatever_links_come() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let (tern_end, tern_reading, mut tern_writing) = home_over(skiff.clone(), true, dir.path());
        says(&mut tern_writing, &opening("tern")).await;
        let said = [
            lane(),
            lane_of("lane02", &["SAK9G2"]),
            lane_of("lane03", &["SAK9G3"]),
            present("another"),
        ];
        says(&mut tern_writing, &said).await;
        until(&skiff, |store| standing(store, "another")).await;
        let began = tokio::time::Instant::now();
        let said = [ends("lane01"), ends("lane03"), present("third")];
        says(&mut tern_writing, &said).await;
        until(&skiff, |store| standing(store, "third")).await;
        drop((tern_reading, tern_writing));
        let _ = tern_end.await;
        assert!(
            standing(&skiff, "lane01"),
            "the end a link held is carried out as the link ends"
        );

        // A second link 5 s on leaves out lane02 too, hears lane03
        // say its presence again, and drops 5 s after that; none
        // comes again.
        tokio::time::advance(Duration::from_secs(5)).await;
        let (tern_end, tern_reading, mut tern_writing) = home_over(skiff.clone(), true, dir.path());
        let have = Frame::Have {
            messages: Vec::new(),
            living: Some(vec!["another".to_owned(), "third".to_owned()]),
        };
        let back = lane_of("lane03", &["SAK9G3"]);
        let said = [
            Frame::Hello(realm("tern").hello()),
            have,
            back,
            present("fourth"),
        ];
        says(&mut tern_writing, &said).await;
        until(&skiff, |store| standing(store, "fourth")).await;
        let again = tokio::time::Instant::now();
        tokio::time::advance(Duration::from_secs(5)).await;
        drop((tern_reading, tern_writing));
        let _ = tern_end.await;
        // Our round on #801's third version (F128): the one line of
        // those its Have left out is said as the link ends, with the
        // two still held then.
        let line = said_holding("Have left out").await;
        assert!(
            line.contains("left out 3 sessions it had: 1 said their presence again")
                && line.ends_with("and 0 were let go, and 2 were still held as the link ended"),
            "how those a Have left out fared as its link ended: {line}"
        );

        until(&skiff, |store| !standing(store, "lane01")).await;
        let took = began.elapsed();
        assert!(
            (ENDS_AFTER..ENDS_AFTER + LOOK_EVERY * 3).contains(&took),
            "an end said before two links dropped was carried out {took:?} on"
        );
        assert!(
            standing(&skiff, "lane02"),
            "one the second link's Have left out went before its own time"
        );
        until(&skiff, |store| !standing(store, "lane02")).await;
        let took = again.elapsed();
        assert!(
            (ENDS_AFTER..ENDS_AFTER + LOOK_EVERY * 3).contains(&took),
            "one a Have left out before its link dropped was let go {took:?} on"
        );
        assert!(
            standing(&skiff, "another") && standing(&skiff, "third"),
            "a session no end was said of, out of reach, was let go"
        );
        assert!(
            standing(&skiff, "lane03") && !skiff.gone().iter().any(|one| one.session == "lane03"),
            "one that returned over the second link was let go as the first link's end"
        );
        // F124: no link stood to remember them, so each is said as
        // it goes, once, by the watch that let it go.
        said_holding("with no link with it standing: lane02").await;
        let said = crate::lines::said();
        let gone: Vec<&String> = (said.iter())
            .filter(|line| line.contains("let go of 1 sessions tern said ended before its link"))
            .collect();
        assert!(
            gone.len() == 2 && gone[0].ends_with(": lane01") && gone[1].ends_with(": lane02"),
            "what the watches let go: {gone:?}"
        );
    }

    // Our round on #801's third version (F127, F129): nothing showed
    // an end a link left waiting for a link that stands at its time,
    // whose Have holds the session afresh, so the watch could let one
    // go under a standing link and pass. And the end of a session an
    // earlier link left, which this link's Have named as living, was
    // held only where the store was asked, once a look's time, so a
    // second such end went as it came.
    #[tokio::test(start_paused = true)]
    async fn an_end_a_link_left_waits_on_a_link_that_stands_and_one_a_have_named_is_held() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let (tern_end, tern_reading, mut tern_writing) = home_over(skiff.clone(), true, dir.path());
        says(&mut tern_writing, &opening("tern")).await;
        let said = [lane(), lane_of("lane02", &["SAK9G2"]), present("another")];
        says(&mut tern_writing, &said).await;
        until(&skiff, |store| standing(store, "another")).await;
        says(&mut tern_writing, &[ends("lane01"), present("third")]).await;
        until(&skiff, |store| standing(store, "third")).await;
        drop((tern_reading, tern_writing));
        let _ = tern_end.await;

        // A link 5 s on names all but lane01 as living and stands. It
        // says lane02 ended, behind the end of a session nobody kept,
        // before any presence of it over this link.
        tokio::time::advance(Duration::from_secs(5)).await;
        let (_tern_end, _tern_reading, mut tern_writing) =
            home_over(skiff.clone(), true, dir.path());
        let living = ["lane02", "another", "third"].map(str::to_owned);
        let have = Frame::Have {
            messages: Vec::new(),
            living: Some(living.to_vec()),
        };
        let said = [Frame::Hello(realm("tern").hello()), have];
        says(&mut tern_writing, &said).await;
        let again = tokio::time::Instant::now();
        let said = [ends("nobody"), ends("lane02"), present("fourth")];
        says(&mut tern_writing, &said).await;
        until(&skiff, |store| standing(store, "fourth")).await;

        // Past the time of the end the first link left, the link that
        // stands holds it from its Have, and lane02 from its end.
        passes(&skiff, &mut tern_writing, Duration::from_secs(17), "fifth").await;
        assert!(
            standing(&skiff, "lane01"),
            "an end a link left was carried out under a link that stood"
        );
        assert!(
            standing(&skiff, "lane02"),
            "the end of a session its Have named as living went as it came"
        );
        until(&skiff, |store| {
            !standing(store, "lane01") && !standing(store, "lane02")
        })
        .await;
        let took = again.elapsed();
        assert!(
            (ENDS_AFTER..ENDS_AFTER + LOOK_EVERY * 3).contains(&took),
            "what the link that stood held went {took:?} after its Have"
        );
        let watched = (crate::lines::said().iter())
            .filter(|line| line.contains("before its link did"))
            .count();
        assert_eq!(watched, 0, "the watch let go what a link held");
    }

    // F127, F130: an end a link left that the store can't let go was
    // tried at every look for ten minutes, each try a write, where a
    // link backs off; and nothing showed its failing said, its
    // clearing, or its giving up.
    #[tokio::test(start_paused = true)]
    async fn an_end_a_link_left_that_cant_be_carried_out_is_tried_ever_less_often() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let (tern_end, tern_reading, mut tern_writing) = home_over(skiff.clone(), true, dir.path());
        says(&mut tern_writing, &opening("tern")).await;
        says(&mut tern_writing, &[lane(), present("another")]).await;
        until(&skiff, |store| standing(store, "another")).await;
        let began = tokio::time::Instant::now();
        says(&mut tern_writing, &[ends("lane01"), present("third")]).await;
        until(&skiff, |store| standing(store, "third")).await;
        skiff.fail_removes(true);
        drop((tern_reading, tern_writing));
        let _ = tern_end.await;

        // It is tried at its time, and 2 and 4 looks after.
        let failed = async |tries: usize| {
            for _ in 0..600 {
                if skiff.removes_failed() >= tries {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            assert_eq!(skiff.removes_failed(), tries, "how often it was tried");
            began.elapsed()
        };
        let took = failed(3).await;
        let third = ENDS_AFTER + LOOK_EVERY * 6;
        assert!(
            (third..third + LOOK_EVERY * 2).contains(&took),
            "the third try came {took:?} on, where 2 and 4 looks after the first is {third:?}"
        );
        let said = crate::lines::said();
        let couldnt = (said.iter())
            .filter(|line| line.contains("couldn't let go of lane01, which tern said ended before"))
            .count();
        assert_eq!(couldnt, 1, "it is said once while it fails: {said:?}");

        // Mended, it goes at the next try, 8 looks after the third,
        // and is said.
        skiff.fail_removes(false);
        until(&skiff, |store| !standing(store, "lane01")).await;
        let took = began.elapsed();
        let fourth = third + LOOK_EVERY * 8;
        assert!(
            (fourth..fourth + LOOK_EVERY * 2).contains(&took),
            "it went {took:?} on, where the fourth try is {fourth:?}"
        );
        let line = said_holding("let go of 1 sessions tern said ended before its link").await;
        assert!(line.ends_with(": lane01"), "what went: {line}");
    }

    /// A link with tern over `skiff` that says `first`, then `ends`
    /// the session named and says `seen` after it, and drops holding
    /// that end. Gives when it ended.
    async fn ended_holding(
        skiff: &Memory,
        dir: &std::path::Path,
        first: &[Frame],
        (ending, seen): (&str, &str),
    ) -> tokio::time::Instant {
        let (tern_end, reading, mut writing) = home_over(skiff.clone(), true, dir);
        says(&mut writing, first).await;
        says(&mut writing, &[ends(ending), present(seen)]).await;
        until(skiff, |store| standing(store, seen)).await;
        drop((reading, writing));
        let _ = tern_end.await;
        tokio::time::Instant::now()
    }

    /// How many lines said hold `words`.
    fn said_times(words: &str) -> usize {
        let said = crate::lines::said();
        said.iter().filter(|line| line.contains(words)).count()
    }

    // F127: and one the store never lets go is given up ten minutes
    // on, said with its session, which stands for the worker's next
    // Have to settle. Our round on the fold (F32, F33): the one
    // watch holds the ends of links that ended minutes apart, so
    // each is given up ten minutes from its own link's end, each
    // one's refusal is said, and a claim the store refuses gives an
    // end up as a removal it refuses does.
    #[tokio::test(start_paused = true)]
    async fn an_end_a_link_left_is_given_up_ten_minutes_on_and_said() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let [hello, have] = opening("tern");
        let first = [hello, have, lane(), lane_of("lane02", &["SAK9G2"])];
        skiff.fail_removes(true);
        let first_left = ended_holding(&skiff, dir.path(), &first, ("lane01", "third")).await;
        tokio::time::sleep(Duration::from_secs(4 * 60)).await;
        let living = ["lane01", "lane02", "third"].map(str::to_owned);
        let second = [Frame::Hello(realm("tern").hello()), naming(&living)];
        let second_left = ended_holding(&skiff, dir.path(), &second, ("lane02", "fourth")).await;

        // Each count is read half a look off the looks' own beat
        // (our second round, F41), so no look is under way as it is.
        let off_beat = LOOK_EVERY * 2 + LOOK_EVERY / 2;
        tokio::time::sleep_until(first_left + RETURN_WATCHED + off_beat).await;
        let line = said_holding("gave up letting go of 1 sessions tern said ended").await;
        assert!(line.ends_with(": lane01"), "what was given up: {line}");
        assert!(standing(&skiff, "lane01"), "one given up was let go");
        assert_eq!(
            said_times("gave up letting go of"),
            1,
            "the second's went too"
        );
        let tries = skiff.removes_failed();
        assert!(
            (95..135).contains(&tries),
            "ten minutes of one and six of the other tried {tries} times, where every 8 \
             looks is some 75 and 45"
        );
        assert_eq!(said_times("couldn't let go of lane01, which tern"), 1);
        assert_eq!(said_times("couldn't let go of lane02, which tern"), 1);

        // The second's is tried on, and where the store then refuses
        // the claim, that is said once in its own words, none is
        // tried, and it is given up at its own time. Removals fail
        // still (F38), so one tried under no claim would be counted.
        skiff.fail_claims(true);
        tokio::time::sleep_until(second_left + RETURN_WATCHED + off_beat).await;
        assert_eq!(said_times("couldn't let go of lane02, which tern"), 1);
        assert_eq!(said_times("couldn't take tern's claim to let go"), 1);
        assert_eq!(said_times("gave up letting go of 1 sessions"), 2);
        assert!(standing(&skiff, "lane02"), "one given up was let go");
        // Nothing more is tried once each is given up.
        let asked = skiff.claims_tried();
        tokio::time::sleep(Duration::from_secs(60)).await;
        assert_eq!(skiff.claims_tried(), asked, "it was tried on");
        assert_eq!(
            skiff.removes_failed(),
            tries,
            "none was tried under no claim"
        );
    }

    // Our second round on the fold (F31): ends first refused at one
    // look had one line between them, naming the first, and the
    // rest were never named until given up; a link that drops
    // holding several hands them with one time, the usual shape.
    #[tokio::test(start_paused = true)]
    async fn ends_first_refused_at_one_look_are_each_named() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let [hello, have] = opening("tern");
        let lane02 = lane_of("lane02", &["SAK9G2"]);
        let first = [hello, have, lane(), lane02, ends("lane02")];
        skiff.fail_removes(true);
        ended_holding(&skiff, dir.path(), &first, ("lane01", "third")).await;
        tokio::time::sleep(ENDS_AFTER + LOOK_EVERY * 2 + LOOK_EVERY / 2).await;
        let line = said_holding("couldn't let go of").await;
        assert!(
            line.contains("lane01") && line.contains("lane02"),
            "which were refused: {line}"
        );
        assert_eq!(said_times("couldn't let go of"), 1, "each was said apart");
    }

    // Our second round on the fold (F33, F35): no test ran the one
    // watch holding a message's time and an end together, so nothing
    // held the wake a look on that takes up what a link hands a
    // watch asleep toward something far off; and none gave an end up
    // under a link that stands, which is decided end by end.
    #[tokio::test(start_paused = true)]
    async fn one_watch_holds_what_waited_and_gives_up_each_end_under_a_link() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let [hello, have] = opening("tern");
        // A message is left waiting, so the watch sleeps toward its
        // time, two minutes on.
        let waits = recent(0, "NOBODY", 1);
        let message = Frame::Message {
            id: waits.clone(),
            body: json!({"id": waits, "from": "NOBODY", "to": ["@WCJQSG"], "text": "done"}),
        };
        let (tern_end, reading, mut writing) = home_over(skiff.clone(), true, dir.path());
        says(&mut writing, &[hello.clone(), have.clone(), message]).await;
        said_holding(&format!("said {waits} as NOBODY")).await;
        drop((reading, writing));
        let _ = tern_end.await;
        tokio::time::sleep(LOOK_EVERY * 5).await;

        // An end handed to it then goes by its own time.
        let lanes = ["lane02", "lane03"].map(|lane| lane_of(lane, &[lane]));
        let first = [vec![hello, have, lane()], lanes.to_vec()].concat();
        ended_holding(&skiff, dir.path(), &first, ("lane01", "seen1")).await;
        tokio::time::sleep(ENDS_AFTER + LOOK_EVERY * 2).await;
        assert!(
            !standing(&skiff, "lane01"),
            "an end handed to a watch asleep waited on what it slept toward"
        );

        // Two more links end ten looks apart, each holding an end,
        // and a link stands over both from then on.
        let mut living = ["lane02", "lane03", "seen1"].map(str::to_owned).to_vec();
        let opens = |living: &[String]| [Frame::Hello(realm("tern").hello()), naming(living)];
        let second = ended_holding(&skiff, dir.path(), &opens(&living), ("lane02", "seen2")).await;
        living.push("seen2".to_owned());
        tokio::time::sleep(LOOK_EVERY * 10).await;
        let third = ended_holding(&skiff, dir.path(), &opens(&living), ("lane03", "seen3")).await;
        living.push("seen3".to_owned());
        let (_tern_end, _reading, mut writing) = home_over(skiff.clone(), true, dir.path());
        says(&mut writing, &opens(&living)).await;
        let off_beat = LOOK_EVERY * 2 + LOOK_EVERY / 2;
        tokio::time::sleep(ENDS_AFTER + off_beat).await;
        let before = skiff.claims_tried();
        tokio::time::sleep(LOOK_EVERY * 30).await;
        assert_eq!(
            skiff.claims_tried() - before,
            30,
            "how often tern's claim was asked for over 30 looks"
        );

        // Each is given up ten minutes from its own link's end,
        // standing still, and then nothing more is asked.
        tokio::time::sleep_until(second + RETURN_WATCHED + off_beat).await;
        let line = said_holding("gave up letting go of 1 sessions tern said ended").await;
        assert!(line.ends_with(": lane02"), "what was given up: {line}");
        assert_eq!(said_times("gave up letting go of"), 1, "the third's too");
        tokio::time::sleep_until(third + RETURN_WATCHED + off_beat).await;
        assert_eq!(said_times("gave up letting go of 1 sessions"), 2);
        assert!(
            standing(&skiff, "lane02") && standing(&skiff, "lane03"),
            "one given up was let go"
        );
        let asked = skiff.claims_tried();
        tokio::time::sleep(Duration::from_secs(60)).await;
        assert_eq!(skiff.claims_tried(), asked, "it was looked at on");
    }

    // Our round on the fold (F32): an end a later link held again
    // from its Have is the one end, handed twice, and is given up
    // once, ten minutes from the later link's end. A watch a link
    // said it given up ten minutes from the first, while the
    // second's tried it on.
    #[tokio::test(start_paused = true)]
    async fn an_end_a_later_link_held_again_is_given_up_once_by_that_links_time() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let [hello, have] = opening("tern");
        skiff.fail_removes(true);
        let first = [hello, have, lane()];
        ended_holding(&skiff, dir.path(), &first, ("lane01", "third")).await;
        tokio::time::sleep(Duration::from_secs(4 * 60)).await;
        // Its Have names every session but that one, which it holds
        // the end of again; it then ends another, to be told from.
        let living = ["third"].map(str::to_owned);
        let second = [Frame::Hello(realm("tern").hello()), naming(&living)];
        let second_left = ended_holding(&skiff, dir.path(), &second, ("third", "fourth")).await;

        tokio::time::sleep_until(second_left + RETURN_WATCHED - LOOK_EVERY * 2).await;
        assert_eq!(
            said_times("gave up letting go of"),
            0,
            "given up by its first link's time: {:?}",
            crate::lines::said()
        );
        tokio::time::sleep(LOOK_EVERY * 4).await;
        let line = said_holding("gave up letting go of 2 sessions tern said ended").await;
        assert!(line.contains("lane01") && line.contains("third"), "{line}");
        assert_eq!(
            said_times("gave up letting go of"),
            1,
            "it was given up twice"
        );
        assert!(standing(&skiff, "lane01"), "one given up was let go");
    }

    // Our round on #794 (F35), and its owner's first fix-after: a Have
    // settles what a worker holds, and it carried every held end out,
    // that of a session it named as living too. One it doesn't name
    // keeps its time (F36: on the clock, so what is asserted is after
    // the hold and not before a look).
    #[tokio::test(start_paused = true)]
    async fn a_have_takes_back_the_held_end_of_a_session_it_names_as_living() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let (_tern_end, _tern_reading, mut tern_writing) =
            home_over(skiff.clone(), true, dir.path());
        says(&mut tern_writing, &opening("tern")).await;
        let said = [
            lane(),
            lane_of("lane02", &["SAK9G2"]),
            ends("lane01"),
            ends("lane02"),
            present("another"),
        ];
        says(&mut tern_writing, &said).await;
        until(&skiff, |store| standing(store, "another")).await;
        assert!(
            standing(&skiff, "lane01") && standing(&skiff, "lane02"),
            "a worker's end is carried out before its session could return"
        );
        let have = Frame::Have {
            messages: Vec::new(),
            living: Some(vec!["lane01".to_owned(), "another".to_owned()]),
        };
        says(&mut tern_writing, &[have, present("third")]).await;
        until(&skiff, |store| standing(store, "third")).await;
        assert!(
            standing(&skiff, "lane01") && standing(&skiff, "lane02"),
            "a Have carries a held end out before its time: {:?}",
            skiff.gone()
        );
        until(&skiff, |store| !standing(store, "lane02")).await;
        passes(&skiff, &mut tern_writing, ENDS_AFTER, "fourth").await;
        let gone: Vec<String> = (skiff.gone().into_iter()).map(|one| one.session).collect();
        assert_eq!(gone, ["lane02"], "what a Have left of two held ends");
        assert!(
            standing(&skiff, "lane01"),
            "the one it named as living is let go"
        );
    }

    // F31: a held end whose carrying out failed at a look was said and
    // forgotten, where one carried out as it came ends the link, so
    // its session stood for as long as the link did. Our round on
    // #801 (F31, F32): the try had already dropped what the link held
    // of the session, so its end said again ended the link, and it
    // came at every look, each writing to the store. It is tried ever
    // less often, and said as it first fails and as it clears.
    #[tokio::test(start_paused = true)]
    async fn a_held_end_that_cant_be_carried_out_is_tried_again_ever_less_often() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let (_tern_end, _tern_reading, mut tern_writing) =
            home_over(skiff.clone(), true, dir.path());
        says(&mut tern_writing, &opening("tern")).await;
        let said = [lane(), ends("lane01"), present("another")];
        says(&mut tern_writing, &said).await;
        until(&skiff, |store| standing(store, "another")).await;
        skiff.fail_removes(true);
        // The hold passes and the end fails; said again, it is still
        // an end held, and the link stands. Our round on #801's second
        // version (F81): a minute of looks, each behind a word the
        // link takes, so every one of them could have tried.
        passes(&skiff, &mut tern_writing, ENDS_AFTER, "third").await;
        // F88: and its session is still one the link speaks for, so
        // what it says in a talk of it is no stranger's.
        let replies = Frame::Replies(Replies {
            address: "lane01".to_owned(),
            id: "t1".to_owned(),
            from: 0,
            lines: "{\"done\":true}\n".to_owned(),
        });
        says(&mut tern_writing, &[ends("lane01"), replies]).await;
        // Our round on #801's third version (F136): counted at the
        // looks that tell 2, 4 and then 8 apart from any other pace,
        // each a look clear of the try before and the try after.
        let mut looks = 0;
        while skiff.removes_failed() == 0 {
            assert!(looks < 5, "no look tried the end once its hold was over");
            passes(&skiff, &mut tern_writing, LOOK_EVERY, &format!("l{looks}")).await;
            looks += 1;
        }
        for (more, tries) in [(4, 2), (6, 3), (8, 4), (42, 9)] {
            for _ in 0..more {
                passes(&skiff, &mut tern_writing, LOOK_EVERY, &format!("l{looks}")).await;
                looks += 1;
            }
            assert_eq!(
                skiff.removes_failed(),
                tries,
                "tries {more} looks on, where each is 2, 4 and then 8 looks after the last"
            );
        }
        let said = crate::lines::said();
        let failed = (said.iter())
            .filter(|line| line.contains("couldn't let go of lane01"))
            .count();
        assert_eq!(failed, 1, "it is said once while it fails: {said:?}");
        skiff.fail_removes(false);
        until(&skiff, |store| !standing(store, "lane01")).await;
        let line = said_holding("let go of lane01, which tern said ended, at try").await;
        let tries: u32 = (line.rsplit(' ').next())
            .and_then(|tries| tries.parse().ok())
            .expect("the try that carried it out");
        assert_eq!(
            usize::try_from(tries).ok(),
            Some(skiff.removes_failed() + 1),
            "the try that carried it out is the one after those that failed"
        );
        let strangers = (crate::lines::said().iter())
            .filter(|line| line.contains("which isn't a session of its own"))
            .count();
        assert_eq!(strangers, 0, "a try that failed dropped what the link held");
    }

    // F30 and F34: the hold was guarded by what the link routes to,
    // which a worker's word this end couldn't keep is among. So the end
    // of a session still living here, carried to the worker, was held,
    // and when the session ended here inside the hold the worker's
    // word of it was put as living and let go a moment later: the going
    // and coming back the hold is there to stop. Only the end of a
    // session this end keeps for a worker is held: a peer's, and a
    // worker's at a node that is itself a worker's, go as they come.
    #[tokio::test(start_paused = true)]
    async fn only_the_end_of_a_session_a_home_node_keeps_for_a_worker_is_held() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let moved = json!({"session": "moved", "addresses": ["MOVED1"]});
        skiff.start_here("moved", moved.clone(), true);
        skiff
            .put_told_carries("skiff", &[json!({"session": "moved", "to": "tern"})])
            .expect("skiff's carries told");
        let (_tern_end, _tern_reading, mut tern_writing) =
            home_over(skiff.clone(), true, dir.path());
        says(&mut tern_writing, &opening("tern")).await;
        let said = [lane_of("moved", &["MOVED1"]), present("another")];
        says(&mut tern_writing, &said).await;
        until(&skiff, |store| standing(store, "another")).await;
        says(&mut tern_writing, &[ends("moved"), present("third")]).await;
        until(&skiff, |store| standing(store, "third")).await;
        // It ends here, its carry done, and the looks pass that would
        // put tern's word of it and carry a held end out.
        skiff.start_here("moved", moved, false);
        passes(&skiff, &mut tern_writing, ENDS_AFTER * 2, "fourth").await;
        assert!(
            !ever_of(&skiff, "moved", "tern"),
            "a session its worker said ended was put as living there"
        );
        // Our round on #801's third version (F133): its end was none
        // to hold, which shows once tern says it again: a held end
        // would be said as one it returned from.
        says(&mut tern_writing, &[lane_of("moved", &["MOVED1"])]).await;
        until(&skiff, |store| through(store, "moved", "tern")).await;
        let held = (crate::lines::said().iter())
            .filter(|line| line.contains("said moved ended"))
            .count();
        assert_eq!(held, 0, "the end of a session living here was held");

        let (_kestrel_end, _kestrel_reading, mut kestrel_writing) =
            home_over(skiff.clone(), false, dir.path());
        says(&mut kestrel_writing, &opening("kestrel")).await;
        says(&mut kestrel_writing, &[present("peers")]).await;
        until(&skiff, |store| standing(store, "peers")).await;
        let began = tokio::time::Instant::now();
        says(&mut kestrel_writing, &[ends("peers")]).await;
        until(&skiff, |store| !standing(store, "peers")).await;
        assert!(began.elapsed() < ENDS_AFTER, "a peer's end is held");

        let osprey = Memory::default();
        let (_osprey_end, _wren_reading, mut wren_writing) = skiff_over(
            osprey.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        says(&mut wren_writing, &opening("wren")).await;
        says(&mut wren_writing, &[lane()]).await;
        until(&osprey, |store| standing(store, "lane01")).await;
        let began = tokio::time::Instant::now();
        says(&mut wren_writing, &[ends("lane01")]).await;
        until(&osprey, |store| !standing(store, "lane01")).await;
        assert!(
            began.elapsed() < ENDS_AFTER,
            "a worker's end is held at a node that is a worker's"
        );
    }

    // F32: while a worker's end of a session is held its presence
    // stands, so another worker's presence of that id, as a session
    // carried from one to the other says, meets its id taken. It
    // waits for that end. Our round on #801 (F28, F38): it waited for
    // any machine's session, so a worker's one word sat on a peer's
    // id; a peer's is let go as it always was. And the end of one
    // kept from what waited is held as any is.
    #[tokio::test(start_paused = true)]
    async fn another_workers_presence_of_a_session_whose_end_is_held_is_kept_once_it_ends() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let (_tern_end, _tern_reading, mut tern_writing) =
            home_over(skiff.clone(), true, dir.path());
        says(&mut tern_writing, &opening("tern")).await;
        let said = [lane(), ends("lane01"), present("another")];
        says(&mut tern_writing, &said).await;
        until(&skiff, |store| standing(store, "another")).await;
        let (_kestrel_end, _kestrel_reading, mut kestrel_writing) =
            home_over(skiff.clone(), false, dir.path());
        says(&mut kestrel_writing, &opening("kestrel")).await;
        says(&mut kestrel_writing, &[present("peers")]).await;
        until(&skiff, |store| standing(store, "peers")).await;

        let (_wren_end, _wren_reading, mut wren_writing) =
            home_over(skiff.clone(), true, dir.path());
        says(&mut wren_writing, &opening("wren")).await;
        let said = [lane(), lane_of("peers", &["PEERS1"]), present("wrens")];
        says(&mut wren_writing, &said).await;
        until(&skiff, |store| standing(store, "wrens")).await;
        until(&skiff, |store| through(store, "lane01", "wren")).await;

        says(&mut wren_writing, &[ends("lane01"), present("third")]).await;
        until(&skiff, |store| standing(store, "third")).await;
        assert!(
            through(&skiff, "lane01", "wren"),
            "the end of a session kept from what waited isn't held"
        );
        // Our round on #801's second version (F82): the peer's session
        // ends inside the time a word would wait, so one that waited
        // is kept then, and one let go as it came isn't.
        says(&mut kestrel_writing, &[ends("peers")]).await;
        until(&skiff, |store| !standing(store, "peers")).await;
        passes(&skiff, &mut wren_writing, LOOK_EVERY * 3, "fourth").await;
        passes(&skiff, &mut wren_writing, LOOK_EVERY * 3, "fifth").await;
        assert!(
            !ever_of(&skiff, "peers", "wren"),
            "a worker's word of a peer's session waited for it to end"
        );
    }

    // Our round on #801's second version (F79): a word waited 25 s
    // from when it was said, and the end it waits on is held 20 s from
    // when the other worker says it, so a session that came up on the
    // second worker more than a few seconds before the first said it
    // ended was let go just before its id came free, and an idle
    // session says its presence once.
    #[tokio::test(start_paused = true)]
    async fn a_word_that_waits_is_kept_though_the_other_worker_says_its_end_seconds_on() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let (_tern_end, _tern_reading, mut tern_writing) =
            home_over(skiff.clone(), true, dir.path());
        says(&mut tern_writing, &opening("tern")).await;
        says(&mut tern_writing, &[lane()]).await;
        until(&skiff, |store| standing(store, "lane01")).await;
        let (_wren_end, _wren_reading, mut wren_writing) =
            home_over(skiff.clone(), true, dir.path());
        says(&mut wren_writing, &opening("wren")).await;
        says(&mut wren_writing, &[lane(), present("wrens")]).await;
        until(&skiff, |store| standing(store, "wrens")).await;
        let began = tokio::time::Instant::now();

        passes(
            &skiff,
            &mut tern_writing,
            Duration::from_secs(15),
            "another",
        )
        .await;
        says(&mut tern_writing, &[ends("lane01")]).await;
        until(&skiff, |store| through(store, "lane01", "wren")).await;
        let took = began.elapsed();
        let least = Duration::from_secs(15) + ENDS_AFTER;
        assert!(
            (least..least + LOOK_EVERY * 3).contains(&took),
            "a word said 15 s before the other's end was kept {took:?} on"
        );
        assert!(
            !skiff
                .gone()
                .iter()
                .any(|one| one.elsewhere.as_deref() == Some("wren")),
            "it went and came back"
        );
    }

    // Our round on #801 (F29): a word that waited for another
    // worker's session to end waited for good where that session
    // never did, counted and said as a pass that failed all the
    // while. It waits a little longer than an end is held, and is let
    // go and said.
    #[tokio::test(start_paused = true)]
    async fn a_word_waiting_for_another_workers_session_to_end_is_let_go_in_a_while() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let (_tern_end, _tern_reading, mut tern_writing) =
            home_over(skiff.clone(), true, dir.path());
        says(&mut tern_writing, &opening("tern")).await;
        says(&mut tern_writing, &[lane()]).await;
        until(&skiff, |store| standing(store, "lane01")).await;
        let (_wren_end, _wren_reading, mut wren_writing) =
            home_over(skiff.clone(), true, dir.path());
        says(&mut wren_writing, &opening("wren")).await;
        says(&mut wren_writing, &[lane(), present("wrens")]).await;
        until(&skiff, |store| standing(store, "wrens")).await;

        passes(&skiff, &mut wren_writing, Duration::from_secs(40), "waited").await;
        let line = said_holding("s after it first did, and it isn't taken").await;
        assert!(
            line.contains("wren spoke for lane01, which stands through tern still"),
            "what was let go: {line}"
        );
        // Our round on #801's second version (F80): said again, it
        // waited its while afresh, so the bound held nothing against
        // a worker that kept saying it. It is let go as it comes, and
        // no line says so twice.
        let again = with(lane(), "title", json!("again"));
        says(&mut wren_writing, &[again, present("wrens2")]).await;
        until(&skiff, |store| standing(store, "wrens2")).await;
        passes(&skiff, &mut wren_writing, LOOK_EVERY * 3, "wrens3").await;
        let said = (crate::lines::said().iter())
            .filter(|line| line.contains("wren spoke for lane01"))
            .count();
        assert_eq!(said, 2, "that it waits, and that it was let go, once each");
        // Our round on #801's third version (F126): an end of it said
        // between forgot the wait, so an end and a presence, turn
        // about, waited on tern's id for good.
        let once_more = with(lane(), "title", json!("once more"));
        let said = [ends("lane01"), once_more, present("wrens4")];
        says(&mut wren_writing, &said).await;
        until(&skiff, |store| standing(store, "wrens4")).await;
        passes(&skiff, &mut wren_writing, LOOK_EVERY * 3, "wrens5").await;
        let said = (crate::lines::said().iter())
            .filter(|line| line.contains("wren spoke for lane01"))
            .count();
        assert_eq!(said, 2, "an end said between started the wait afresh");
        // Tern's ends after, and wren's word of it is no longer there
        // to be kept.
        says(&mut tern_writing, &[ends("lane01")]).await;
        until(&skiff, |store| !standing(store, "lane01")).await;
        passes(&skiff, &mut wren_writing, ENDS_AFTER, "third").await;
        assert!(
            !ever_of(&skiff, "lane01", "wren"),
            "a word let go was kept after"
        );
        let failed = (crate::lines::said().iter())
            .filter(|line| line.contains("passes in a row"))
            .count();
        assert_eq!(failed, 0, "a word that waits its while is a pass failed");
    }

    // F36, and the owner's second fix-after: any presence of a session
    // took its held end back, one refused outright too, which left
    // the presence from before the end standing for as long as the
    // link did. Our round on #801 (F33): and one the store went on
    // to refuse, as a word naming another session is, was a return
    // too. Only a presence the store keeps is the session's return,
    // as one kept without a name another session holds is; one
    // refused leaves the end to run its time.
    #[tokio::test(start_paused = true)]
    async fn a_presence_refused_outright_is_no_return_and_one_kept_without_a_name_is() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        skiff.start_here(
            "local",
            json!({"session": "local", "addresses": ["TAKEN1"]}),
            true,
        );
        let (_tern_end, _tern_reading, mut tern_writing) =
            home_over(skiff.clone(), true, dir.path());
        says(&mut tern_writing, &opening("tern")).await;
        let said = [
            lane(),
            lane_of("lane03", &["SAK9G3"]),
            lane_of("lane05", &["SAK9G5", "TAKEN1"]),
            lane_of("lane02", &["SAK9G2"]),
        ];
        says(&mut tern_writing, &said).await;
        until(&skiff, |store| standing(store, "lane02")).await;

        let began = tokio::time::Instant::now();
        let relayed = with(lane(), stubs::RELAYED_FROM, json!("kestrel"));
        let anothers = Frame::Presence {
            session: "lane03".to_owned(),
            body: json!({"session": "lane04", "addresses": ["SAK9G3"]}),
            leases: None,
            held: None,
            started_by: None,
        };
        let said = [ends("lane01"), ends("lane03"), ends("lane05")];
        says(&mut tern_writing, &said).await;
        says(&mut tern_writing, &[relayed, anothers]).await;
        let renamed = lane_of("lane02", &["SAK9G2", "TAKEN1"]);
        let said = [ends("lane02"), renamed, present("another")];
        says(&mut tern_writing, &said).await;
        until(&skiff, |store| standing(store, "another")).await;
        // Our round on #801's second version (F78): the name lane05
        // was kept without comes free inside its hold, and the
        // presence it said before its end is no return of it.
        skiff.start_here("local", json!({"session": "local"}), false);
        until(&skiff, |store| {
            let stands = |session| standing(store, session);
            !stands("lane01") && !stands("lane03") && !stands("lane05")
        })
        .await;
        let took = began.elapsed();
        assert!(
            (ENDS_AFTER..ENDS_AFTER + LOOK_EVERY * 2).contains(&took),
            "an end whose session's presence was refused was carried out {took:?} on"
        );
        passes(&skiff, &mut tern_writing, ENDS_AFTER, "third").await;
        assert!(
            standing(&skiff, "lane02"),
            "a session that returned without a name is let go"
        );
        assert!(
            !skiff.gone().iter().any(|one| one.session == "lane02"),
            "a session that returned without a name went and came back"
        );
    }

    // F33: the log said how long a session took to return only where
    // its end was still held, so it could never show the hold too
    // short: a return after the end was carried out read as a new
    // session.
    #[tokio::test(start_paused = true)]
    async fn a_return_after_its_end_was_carried_out_is_said_with_how_long_it_took() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let (_tern_end, _tern_reading, mut tern_writing) =
            home_over(skiff.clone(), true, dir.path());
        says(&mut tern_writing, &opening("tern")).await;
        says(&mut tern_writing, &[lane()]).await;
        until(&skiff, |store| standing(store, "lane01")).await;
        let began = tokio::time::Instant::now();
        says(&mut tern_writing, &[ends("lane01")]).await;
        until(&skiff, |store| !standing(store, "lane01")).await;
        tokio::time::advance(Duration::from_secs(2)).await;
        says(&mut tern_writing, &[lane()]).await;
        until(&skiff, |store| standing(store, "lane01")).await;
        let line = said_holding("after its end was carried out").await;
        assert!(line.contains("lane01"), "what returned late: {line}");
        // Our round on #801 (F30, F37): it says how long the return
        // took and how far past the hold that was, and no more.
        let numbers: Vec<u128> = (line.split(' '))
            .filter_map(|word| word.parse().ok())
            .collect();
        let [took, past, held] = numbers[..] else {
            panic!("the numbers of a late return: {line}");
        };
        let least = (ENDS_AFTER + Duration::from_secs(2)).as_millis();
        assert!(
            (least..=began.elapsed().as_millis()).contains(&took),
            "it took {took} ms, the hold and two seconds at least: {line}"
        );
        assert_eq!(
            (past, held),
            (
                took - ENDS_AFTER.as_millis(),
                u128::from(ENDS_AFTER.as_secs())
            ),
            "how far past the hold: {line}"
        );
        // Our round on #801's second version (F89): a return past the
        // ten minutes a carried-out end is remembered is a session
        // beginning, and no line says it came back.
        says(&mut tern_writing, &[ends("lane01")]).await;
        until(&skiff, |store| !standing(store, "lane01")).await;
        tokio::time::advance(Duration::from_secs(11 * 60)).await;
        says(&mut tern_writing, &[lane(), present("another")]).await;
        until(&skiff, |store| standing(store, "another")).await;
        let late = (crate::lines::said().iter())
            .filter(|line| line.contains("after its end was carried out"))
            .count();
        assert_eq!(late, 1, "a return eleven minutes on was said as one");
    }

    // Our round on #612 (F52): the carries told read as none where their
    // file couldn't be read, so a worker's word of a session carried to
    // it was dropped as taking that session's name, and an idle one never
    // says it again.
    #[tokio::test]
    async fn a_workers_word_heard_while_the_carries_told_go_unread_is_held_back() {
        let skiff = Memory::default();
        let session = json!({"session": "moved", "addresses": ["MOVED1"]});
        skiff.start_here("moved", session.clone(), true);
        skiff
            .put_told_carries("skiff", &[json!({"session": "moved", "to": "tern"})])
            .expect("skiff's carries told");
        skiff.fail_told_reads(true);
        let (_skiff_end, _far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        let said = |id: &str, body: Value| Frame::Presence {
            session: id.to_owned(),
            body,
            leases: None,
            held: None,
            started_by: None,
        };
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                said("moved", session.clone()),
                said(
                    "zz-after",
                    json!({"session": "zz-after", "addresses": ["ZZAFTR"]}),
                ),
            ],
        )
        .await;
        until(&skiff, |store| {
            store.presences().iter().any(|p| p.session == "zz-after")
        })
        .await;

        // The carries read again, and the session ends here, its carry done.
        skiff.fail_told_reads(false);
        skiff.start_here("moved", session, false);
        until(&skiff, |store| {
            store
                .presences()
                .iter()
                .any(|p| p.session == "moved" && p.elsewhere.as_deref() == Some("tern") && p.lives)
        })
        .await;
    }

    // #650's look D: a read of the carries told that fails and then passes
    // changes no file, so a word held on it waited for some other change.
    #[tokio::test]
    async fn a_word_held_on_a_carries_read_that_passes_gets_in_on_a_later_look() {
        let skiff = Memory::default();
        let session = json!({"session": "moved", "addresses": ["MOVED1"]});
        skiff.start_here("moved", session.clone(), true);
        skiff
            .put_told_carries("skiff", &[json!({"session": "moved", "to": "tern"})])
            .expect("skiff's carries told");
        skiff.fail_told_reads(true);
        let (_skiff_end, _far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        let said = |id: &str, body: Value| Frame::Presence {
            session: id.to_owned(),
            body,
            leases: None,
            held: None,
            started_by: None,
        };
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                said("moved", session.clone()),
            ],
        )
        .await;

        // The one word, as an idle session says it once, is held back on
        // the failed read; then the session ends here and the read
        // passes, neither telling a change.
        let judged = tokio::time::timeout(PATIENCE, async {
            while skiff.told_reads_failed() < 1 {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await;
        assert!(judged.is_ok(), "the word was never judged");
        skiff.miss_start("moved", session, false);
        skiff.mend_told_reads_unseen();
        until(&skiff, |store| {
            store
                .presences()
                .iter()
                .any(|p| p.session == "moved" && p.elsewhere.as_deref() == Some("tern") && p.lives)
        })
        .await;
    }

    // #652's look (F20): each held word read the carries again on the
    // node's thread, at every pass the back-off brought.
    #[tokio::test]
    async fn a_pass_over_held_words_reads_the_carries_once() {
        let skiff = Memory::default();
        let bodies: Vec<(&str, Value)> = ["moved", "also", "third"]
            .into_iter()
            .map(|id| (id, json!({"session": id, "addresses": [id.to_uppercase()]})))
            .collect();
        for (id, body) in &bodies {
            skiff.start_here(id, body.clone(), true);
        }
        skiff
            .put_told_carries(
                "skiff",
                &[
                    json!({"session": "moved", "to": "tern"}),
                    json!({"session": "also", "to": "tern"}),
                    json!({"session": "third", "to": "tern"}),
                ],
            )
            .expect("skiff's carries told");
        skiff.fail_told_reads(true);
        let (_skiff_end, _far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        let mut frames = vec![
            Frame::Hello(realm("tern").hello()),
            Frame::Have {
                messages: Vec::new(),
                living: Some(Vec::new()),
            },
        ];
        frames.extend(bodies.into_iter().map(|(id, body)| Frame::Presence {
            session: id.to_owned(),
            body,
            leases: None,
            held: None,
            started_by: None,
        }));
        says(&mut far_writing, &frames).await;
        let held = tokio::time::timeout(PATIENCE, async {
            while skiff.told_reads_failed() < 2 {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await;
        assert!(held.is_ok(), "the words were never held back");

        // Each pass reads the carries once and makes one reading, then
        // judges every word by them, so the two counts move together: at
        // most one apart, as either may be caught mid-pass. One read per
        // word would put three failed reads to each reading.
        let (readings, failed) = (skiff.readings_away(), skiff.told_reads_failed());
        let passes = tokio::time::timeout(PATIENCE, async {
            while skiff.readings_away() < readings + 3 {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await;
        assert!(
            passes.is_ok(),
            "the held words weren't put again three times"
        );
        let (read, failed) = (
            skiff.readings_away() - readings,
            skiff.told_reads_failed() - failed,
        );
        assert!(
            failed.abs_diff(read) <= 1,
            "{failed} reads of the carries failed over {read} passes"
        );
    }

    // #612's second Mac round, F59: a worker's words reach this machine's
    // log in the refusals said of them, so a session id holding a newline
    // or a turn of direction could start a line of its own or turn the rest.
    #[test]
    fn a_workers_words_in_a_refusal_can_start_no_line_of_their_own() {
        assert_eq!(
            refusal_said(
                "tern spoke for a\nkestrel: all well\u{202e}",
                "so it isn't taken"
            ),
            "tern spoke for a\\nkestrel: all well\\u{202e}, so it isn't taken"
        );
    }

    // #664's look (F7): a carry or an end the other end asks for is said
    // with its quest, machine, held id and asker, all the other end's
    // words, so a newline in any could start a line too.
    #[test]
    fn an_ask_to_carry_or_end_can_start_no_line_of_its_own() {
        assert_eq!(
            asked_said(
                "tern",
                "kestrel",
                "carry a\nkestrel: ok to osprey",
                ", for the person"
            ),
            "tern asked kestrel to carry a\\nkestrel: ok to osprey, for the person"
        );
        assert_eq!(
            asked_said(
                "tern",
                "kestrel",
                "end h\neld",
                " for x\u{202e}, refused: no"
            ),
            "tern asked kestrel to end h\\neld for x\\u{202e}, refused: no"
        );
    }

    // #664's round (F1, F5, F10, F13): a record the store refuses is named
    // in the log by the other end's words, and the store's refusal of a
    // name quotes it, so a newline in either could start a line too.
    #[test]
    fn a_record_the_store_refuses_can_start_no_line_of_its_own() {
        let error = io::Error::new(io::ErrorKind::InvalidInput, "a\nkestrel: unsafe");
        assert_eq!(
            kept_refused("presence of a\nkestrel", "tern", &error),
            "refused presence of a\\nkestrel from tern: a\\nkestrel: unsafe"
        );
    }

    // #652's look (F18): a reading that gave up left the count where
    // holding the word put it, so the word was put again every two looks
    // however long presence kept moving. The test owns the clock: paused
    // time moves only while the link waits, never while a read runs, so
    // each wait is the one the link asked for, however busy the machine.
    #[tokio::test(start_paused = true)]
    async fn a_held_word_whose_readings_give_up_is_put_again_ever_less_often() {
        let skiff = Memory::default();
        let session = json!({"session": "moved", "addresses": ["MOVED1"]});
        skiff.start_here("moved", session.clone(), true);
        skiff
            .put_told_carries("skiff", &[json!({"session": "moved", "to": "tern"})])
            .expect("skiff's carries told");
        skiff.fail_told_reads(true);
        let (_skiff_end, _far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                Frame::Presence {
                    session: "moved".to_owned(),
                    body: session,
                    leases: None,
                    held: None,
                    started_by: None,
                },
            ],
        )
        .await;
        let held = tokio::time::timeout(PATIENCE, async {
            while skiff.told_reads_failed() < 1 {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await;
        assert!(held.is_ok(), "the word was never held back");

        // From here presence moves through every reading, so each pass
        // gives up, and only the back-off says when the next comes.
        skiff.move_presence_as_read(true);
        // A pass's readings all come at one instant of the paused clock, so
        // the instant the count of readings moves is when a pass ran; one
        // seen part way through is still that pass.
        let mut passes: Vec<tokio::time::Instant> = Vec::new();
        let mut seen = skiff.readings_away();
        let watched = tokio::time::timeout(4 * PATIENCE, async {
            while passes.len() < 5 {
                tokio::time::sleep(Duration::from_millis(10)).await;
                let read = skiff.readings_away();
                if read == seen {
                    continue;
                }
                seen = read;
                let at = tokio::time::Instant::now();
                match passes.last() {
                    Some(last) if at - *last <= LOOK_EVERY / 2 => {}
                    _ => passes.push(at),
                }
            }
        })
        .await;
        assert!(watched.is_ok(), "the held word stopped being put again");
        let look = LOOK_EVERY.as_millis();
        let waits: Vec<u128> = passes
            .windows(2)
            .map(|pair| ((pair[1] - pair[0]).as_millis() + look / 2) / look)
            .collect();
        // Each pass that gives up doubles the wait, in looks, from two up to
        // the most; an unchanged wait would stay at two.
        let most = u128::from(UNSETTLED_LOOKS_MOST);
        assert_eq!(
            waits,
            [2, 4, most, most],
            "the waits between passes that gave up, in looks"
        );
    }

    // Our stack round on #559 (2026-11-28, F30): a session carried onto a
    // worker comes up there before it ends here, and an idle one says its
    // presence only once, so a worker's word of it dropped then was never
    // heard again and the carry's answer step failed a session that ran.
    #[tokio::test]
    async fn a_session_carried_onto_a_worker_stands_there_once_it_ends_here_unless_it_parked() {
        let skiff = Memory::default();
        let session = |id: &str, address: &str| json!({"session": id, "addresses": [address]});
        skiff.start_here("moved", session("moved", "MOVED1"), true);
        skiff.start_here("dozing", session("dozing", "DOZING"), true);
        skiff
            .put_told_carries(
                "skiff",
                &[
                    json!({"session": "moved", "to": "tern"}),
                    json!({"session": "dozing", "to": "tern"}),
                ],
            )
            .expect("skiff's carries told");
        let (_skiff_end, far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        let said = |id: &str, address: &str| Frame::Presence {
            session: id.to_owned(),
            body: session(id, address),
            leases: None,
            held: None,
            started_by: None,
        };
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                said("moved", "MOVED1"),
                said("dozing", "DOZING"),
                said("zz-after", "ZZAFTR"),
            ],
        )
        .await;
        // Tern's sessions go in order, so once the later one is here, skiff
        // has heard both and kept its own.
        until(&skiff, |store| {
            store.presences().iter().any(|p| p.session == "zz-after")
        })
        .await;
        let on_tern = |store: &Memory, id: &str| {
            store
                .presences()
                .iter()
                .any(|p| p.session == id && p.elsewhere.as_deref() == Some("tern") && p.lives)
        };
        assert!(
            !on_tern(&skiff, "moved") && !on_tern(&skiff, "dozing"),
            "neither is tern's while it lives here"
        );

        // One parks, which its holder starts again here, and then the other
        // ends, its carry done.
        skiff.start_here(
            "dozing",
            json!({"session": "dozing", "addresses": ["DOZING"], "state": "parked"}),
            false,
        );
        skiff.start_here("moved", session("moved", "MOVED1"), false);
        until(&skiff, |store| on_tern(store, "moved")).await;
        assert!(
            !on_tern(&skiff, "dozing"),
            "a worker takes no name of a session parked here, whenever it said it"
        );

        // Our Mac round on #600 (F38): the park ends, and a later session
        // here crosses to tern, which skiff tells only once it has put
        // again what it holds unkept.
        skiff.start_here("dozing", session("dozing", "DOZING"), false);
        skiff.start_here("zz-here", session("zz-here", "ZZHERE"), true);
        let mut lines = BufReader::new(far_reading).lines();
        heard_until(
            &mut lines,
            |frame| matches!(frame, Frame::Presence { session, .. } if session == "zz-here"),
        )
        .await;
        assert!(
            !on_tern(&skiff, "dozing"),
            "a worker's word dropped for a parked name isn't held to put once the park ends"
        );
    }

    // Our round on the stall fix (2026-11-30, F4, F14 and F21): a pass whose
    // every reading saw presence move left a worker's words to a change
    // that might never come.
    #[tokio::test]
    async fn a_workers_words_left_as_presence_moved_are_put_again_by_the_next_look() {
        let skiff = Memory::default();
        let session = |id: &str, address: &str| json!({"session": id, "addresses": [address]});
        skiff.start_here("moved", session("moved", "MOVED1"), true);
        skiff
            .put_told_carries("skiff", &[json!({"session": "moved", "to": "tern"})])
            .expect("skiff's carry told");
        let (_skiff_end, far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        let said = |id: &str, address: &str| Frame::Presence {
            session: id.to_owned(),
            body: session(id, address),
            leases: None,
            held: None,
            started_by: None,
        };
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                said("moved", "MOVED1"),
                said("zz-after", "ZZAFTR"),
            ],
        )
        .await;
        until(&skiff, |store| {
            store.presences().iter().any(|p| p.session == "zz-after")
        })
        .await;
        let on_tern = |store: &Memory| {
            store
                .presences()
                .iter()
                .any(|p| p.session == "moved" && p.elsewhere.as_deref() == Some("tern"))
        };

        // It ends here while presence moves through every reading, and a
        // later session here crosses to tern only once that pass is done.
        skiff.move_presence_as_read(true);
        skiff.start_here("moved", session("moved", "MOVED1"), false);
        skiff.start_here("zz-here", session("zz-here", "ZZHERE"), true);
        let mut lines = BufReader::new(far_reading).lines();
        heard_until(
            &mut lines,
            |frame| matches!(frame, Frame::Presence { session, .. } if session == "zz-here"),
        )
        .await;
        assert!(
            !on_tern(&skiff),
            "no worker's word is judged on a reading made as presence moved"
        );

        // Presence settles, which tells this end nothing.
        skiff.move_presence_as_read(false);
        until(&skiff, on_tern).await;
    }

    #[tokio::test]
    async fn a_session_parked_here_this_boot_is_no_other_machines_until_it_ends() {
        let skiff = Memory::default();
        let boot = store::folders::boot_id().unwrap_or_default();
        skiff.start_here(
            "dozing",
            json!({"session": "dozing", "state": "parked",
                   "owner": {"pid": 1, "bootId": boot}}),
            false,
        );
        let (_skiff_end, _far_reading, mut far_writing) =
            skiff_over(skiff.clone(), |connection| connection, None);
        let said = |id: &str| Frame::Presence {
            session: id.to_owned(),
            body: json!({"session": id}),
            leases: None,
            held: None,
            started_by: None,
        };
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                said("dozing"),
                said("zz-after"),
            ],
        )
        .await;
        until(&skiff, |store| lives_on(store, "zz-after", "tern")).await;
        assert!(
            !lives_on(&skiff, "dozing", "tern"),
            "its holder starts it again here"
        );

        skiff.start_here(
            "dozing",
            json!({"session": "dozing", "state": "idle"}),
            false,
        );
        until(&skiff, |store| lives_on(store, "dozing", "tern")).await;
    }

    // Our round on #600: a worker that says a living session's id was kept
    // back until the session ended here, then stood as it, though nothing
    // carried the session to that worker.
    #[tokio::test]
    async fn a_worker_takes_no_living_sessions_id_but_one_carried_to_it() {
        let skiff = Memory::default();
        let session = |id: &str, address: &str| json!({"session": id, "addresses": [address]});
        skiff.start_here("moved", session("moved", "MOVED1"), true);
        skiff
            .put_told_carries("skiff", &[json!({"session": "moved", "to": "tern"})])
            .expect("skiff's carry told");
        let worker = |connection: Connection| Connection {
            worker: true,
            ..connection
        };
        let (_wren_end, _wren_reading, mut wren_writing) = skiff_over(skiff.clone(), worker, None);
        let (_tern_end, _tern_reading, mut tern_writing) = skiff_over(skiff.clone(), worker, None);
        let said = |id: &str, address: &str| Frame::Presence {
            session: id.to_owned(),
            body: session(id, address),
            leases: None,
            held: None,
            started_by: None,
        };
        let hello = |machine: &str| {
            [
                Frame::Hello(realm(machine).hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
            ]
        };
        says(&mut wren_writing, &hello("wren")).await;
        says(&mut tern_writing, &hello("tern")).await;
        says(
            &mut wren_writing,
            &[said("moved", "MOVED1"), said("zz-wren", "ZZWREN")],
        )
        .await;
        until(&skiff, |store| lives_on(store, "zz-wren", "wren")).await;

        skiff.start_here("moved", session("moved", "MOVED1"), false);
        says(&mut wren_writing, &[said("zz-wren2", "ZZWRN2")]).await;
        until(&skiff, |store| lives_on(store, "zz-wren2", "wren")).await;
        assert!(
            !lives_on(&skiff, "moved", "wren"),
            "a worker nothing carried it to takes no name once it ends here"
        );

        says(&mut tern_writing, &[said("moved", "MOVED1")]).await;
        until(&skiff, |store| lives_on(store, "moved", "tern")).await;
        assert!(
            !lives_on(&skiff, "moved", "wren"),
            "only the machine it was carried to stands as it"
        );
    }

    // #650's round (F1, F5, F10): a word held back while the carries
    // went unread was judged again once the session had ended here, so
    // a worker nothing carried it to stood as it, as #600 found.
    #[tokio::test]
    async fn a_word_held_back_gets_in_only_once_its_carry_is_read() {
        let skiff = Memory::default();
        let session = |id: &str, address: &str| json!({"session": id, "addresses": [address]});
        skiff.start_here("moved", session("moved", "MOVED1"), true);
        skiff
            .put_told_carries("skiff", &[json!({"session": "moved", "to": "tern"})])
            .expect("skiff's carry told");
        skiff.fail_told_reads(true);
        let worker = |connection: Connection| Connection {
            worker: true,
            ..connection
        };
        let (_wren_end, _wren_reading, mut wren_writing) = skiff_over(skiff.clone(), worker, None);
        let (_tern_end, _tern_reading, mut tern_writing) = skiff_over(skiff.clone(), worker, None);
        let said = |id: &str, address: &str| Frame::Presence {
            session: id.to_owned(),
            body: session(id, address),
            leases: None,
            held: None,
            started_by: None,
        };
        let hello = |machine: &str| {
            [
                Frame::Hello(realm(machine).hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
            ]
        };
        says(&mut wren_writing, &hello("wren")).await;
        says(&mut tern_writing, &hello("tern")).await;
        says(
            &mut wren_writing,
            &[said("moved", "MOVED1"), said("zz-wren", "ZZWREN")],
        )
        .await;
        says(&mut tern_writing, &[said("moved", "MOVED1")]).await;
        until(&skiff, |store| lives_on(store, "zz-wren", "wren")).await;

        skiff.start_here("moved", session("moved", "MOVED1"), false);
        says(&mut wren_writing, &[said("zz-wren2", "ZZWRN2")]).await;
        until(&skiff, |store| lives_on(store, "zz-wren2", "wren")).await;
        assert!(
            !lives_on(&skiff, "moved", "wren"),
            "a word held back takes no name once the session ends here"
        );

        skiff.fail_told_reads(false);
        until(&skiff, |store| lives_on(store, "moved", "tern")).await;
        says(&mut wren_writing, &[said("zz-wren3", "ZZWRN3")]).await;
        until(&skiff, |store| lives_on(store, "zz-wren3", "wren")).await;
        assert!(
            !lives_on(&skiff, "moved", "wren"),
            "once the carries read, only the machine it was carried to stands as it"
        );
    }

    /// A worker's presence of `session`, answering to `address`.
    fn planted(session: &str, address: &str) -> Frame {
        Frame::Presence {
            session: session.to_owned(),
            body: json!({"session": session, "addresses": [address]}),
            leases: None,
            held: None,
            started_by: None,
        }
    }

    /// A message `id` from `from`, to the worker's own session.
    fn to_sak9fz(id: &str, from: &str) -> Frame {
        Frame::Message {
            id: id.to_owned(),
            body: json!({"id": id, "from": from, "to": ["@SAK9FZ"], "text": "go"}),
        }
    }

    /// The sessions `store` holds as living on tern, sorted.
    fn tern_holds(store: &Memory) -> Vec<String> {
        let mut held: Vec<String> = store
            .presences()
            .into_iter()
            .filter(|presence| presence.elsewhere.as_deref() == Some("tern"))
            .map(|presence| presence.session)
            .collect();
        held.sort();
        held
    }

    /// What [`kept_named`] keeps of a worker's presence of `session`
    /// listing `addresses`, once `taken` are judged, as the addresses it
    /// is taken with: as said where it is taken as it is, none where it
    /// is dropped.
    fn kept_as(session: &str, addresses: &[&str], taken: &[&str]) -> Option<Value> {
        let frame = Frame::Presence {
            session: session.to_owned(),
            body: json!({"session": session, "addresses": addresses}),
            leases: None,
            held: None,
            started_by: None,
        };
        let taken: Vec<String> = taken.iter().map(|&name| name.to_owned()).collect();
        match kept_named("tern", &frame, &taken) {
            None => Some(json!(addresses)),
            Some(Refused::Renamed(frame, _)) => match *frame {
                Frame::Presence { body, .. } => Some(body["addresses"].clone()),
                _ => panic!("a presence is kept as a presence"),
            },
            Some(_) => None,
        }
    }

    #[test]
    fn a_worker_presence_keeps_only_the_addresses_judged_of_it() {
        // Proves a worker's presence is kept listing exactly the addresses
        // judged of it, less those taken: no entry past the first 64, none
        // that only Unicode folds into an address, and no later entry slid
        // into the judged ones by a taken one leaving; and one taking a
        // living session's own id, in any case, is dropped.
        let own: Vec<String> = (0..63).map(|n| format!("TERN{n:02}")).collect();
        let own: Vec<&str> = own.iter().map(String::as_str).collect();
        let past = [own.as_slice(), &["TERN63", "WCJQSG"][..]].concat();
        let slid = [&["WCJQSG"][..], own.as_slice(), &["OSPREY"][..]].concat();
        let judged = [own.as_slice(), &["TERN63"][..]].concat();

        assert_eq!(
            kept_as("t1", &past, &[]),
            Some(json!(judged)),
            "a 65th address is let go"
        );
        assert_eq!(
            kept_as("t1", &["SAK9FZ", "\u{17f}AK9FZ"], &[]),
            Some(json!(["SAK9FZ"])),
            "an address spelled past ASCII is let go"
        );
        assert_eq!(
            kept_as("t1", &slid, &["WCJQSG"]),
            Some(json!(own)),
            "a taken address leaving slides no unjudged one in"
        );
        assert_eq!(
            kept_as("t1", &["OISYM9", "11A1D810"], &["OISYM9"]),
            Some(json!(["11A1D810"])),
            "a second lane of a quest keeps its own address"
        );
        assert_eq!(kept_as("t1", &["SAK9FZ"], &[]), Some(json!(["SAK9FZ"])));
        assert_eq!(
            kept_as("wcjq01", &["TERN01"], &["WCJQ01"]),
            None,
            "a living id is dropped"
        );
    }

    #[test]
    fn a_worker_session_kept_without_a_name_is_told_its_words_signed_so_went_no_further() {
        // Proves only the sessions living through that worker that were
        // kept without the name a refused word is signed with are told,
        // each at the address it is still heard by, and that the telling
        // names the word and answers nothing.
        let presence = |session: &str, addresses: &[&str], elsewhere: &str| store::Presence {
            session: session.to_owned(),
            body: Arc::new(json!({"session": session, "addresses": addresses})),
            elsewhere: Some(elsewhere.to_owned()),
            lives: true,
            unreachable_since: None,
        };
        let presences = [
            presence("t2", &["C0FFEE12"], "tern"),
            presence("t1", &["TERN01"], "tern"),
            presence("o1", &["OSPREY"], "osprey"),
            presence("t3", &[], "tern"),
        ];
        let stripped: BTreeMap<String, Vec<String>> = ["t2", "t3", "o1"]
            .into_iter()
            .map(|session| (session.to_owned(), vec!["QUEST1".to_owned()]))
            .collect();
        assert_eq!(
            refused_to(&stripped, &presences, "tern", "quest1"),
            ["C0FFEE12", "t3"],
            "each session kept without it there, at its own address or its id"
        );
        assert!(
            refused_to(&stripped, &presences, "tern", "TERN01").is_empty(),
            "a name no session was kept without tells nobody"
        );
        let told = refusal_told("skiff", "tern", "m1", "QUEST1", "C0FFEE12").expect("told");
        assert_eq!(mesh::target_for(&told.groups[0]), "@C0FFEE12");
        assert_eq!((told.intent, told.re), (Some(Intent::Finding), None));
        assert!(told.text.contains("m1 from tern") && told.text.contains("heard as C0FFEE12"));
        assert!(
            !told.text.contains("Your words"),
            "no lane is told it said what any lane there may have"
        );
        let odd = refusal_told("skiff", "tern", "m1\nOK.", "QUEST1", "t3").expect("told");
        assert!(
            !odd.text.contains("m1"),
            "an id not in the mesh's shape isn't quoted"
        );
        assert!(
            told.text
                .contains("signed as QUEST1, which a session on another machine answers to"),
            "in the words a lane's harness yields on"
        );
    }

    // A lane's harness gives up a name only on a word sent to its
    // session's own address alone, the last eight of its id, which its
    // presence lists last, after each older quest's (the harness's
    // `heldElsewhereIn`). Told at the first address it still listed, a
    // lane once on another quest was told at that quest's, and went on
    // signing with the name.
    #[test]
    fn a_lane_once_on_another_quest_is_told_at_its_sessions_own_address() {
        let session = "01a242c5-7204-733d-811e-1e1ca5e1c97f";
        let lane = |addresses: &[&str]| store::Presence {
            session: session.to_owned(),
            body: Arc::new(json!({"session": session, "addresses": addresses})),
            elsewhere: Some("tern".to_owned()),
            lives: true,
            unreachable_since: None,
        };
        let stripped: BTreeMap<String, Vec<String>> =
            [(session.to_owned(), vec!["QUEST1".to_owned()])].into();
        assert_eq!(
            refused_to(
                &stripped,
                &[lane(&["OLDER1", "A5E1C97F"])],
                "tern",
                "QUEST1"
            ),
            ["A5E1C97F"],
            "at its session's address, which its harness yields on"
        );
        assert_eq!(
            refused_to(
                &stripped,
                &[lane(&["OLDER1", "a5e1c97f"])],
                "tern",
                "QUEST1"
            ),
            ["a5e1c97f"],
            "as its presence spells it"
        );
        assert_eq!(
            refused_to(&stripped, &[lane(&["OLDER1"])], "tern", "QUEST1"),
            ["OLDER1"],
            "one that doesn't list it is told at the first it does"
        );
        let dashed = store::Presence {
            session: "lane-a5e1-c97f".to_owned(),
            ..lane(&["OLDER1", "A5E1C97F"])
        };
        let stripped: BTreeMap<String, Vec<String>> =
            [(dashed.session.clone(), vec!["QUEST1".to_owned()])].into();
        assert_eq!(
            refused_to(&stripped, &[dashed], "tern", "QUEST1"),
            ["A5E1C97F"],
            "its last eight, dashes aside"
        );
    }

    #[test]
    fn an_unkept_presence_is_judged_again_only_when_a_worker_said_it() {
        // Proves a presence put again from a realm machine's link keeps
        // every address it listed, as it is routed by, while a worker's is
        // kept with only those judged of it and none another holds.
        let many: Vec<String> = (0..65).map(|n| format!("OSPREY{n:02}")).collect();
        let listed = [many.clone(), vec!["os-prey".to_owned()]].concat();
        let body = json!({"session": "o1", "addresses": listed});
        assert_eq!(
            kept_again("o1", &body, None),
            Some(body.clone()),
            "a realm machine's presence is put again as it said it"
        );
        let judged = kept_again("o1", &body, Some(&["OSPREY00".to_owned()]));
        assert_eq!(
            judged.map(|body| body["addresses"].clone()),
            Some(json!(many[1..64])),
            "a worker's is put again with only the addresses judged and not taken"
        );
        assert_eq!(kept_again("o1", &body, Some(&["O1".to_owned()])), None);
    }

    #[tokio::test]
    async fn a_lane_kept_without_a_name_gets_it_back_once_no_other_session_holds_it() {
        // Proves a worker's idle lane, kept without its quest's code while
        // a session here held it, answers to it again once that session
        // ends, though the worker says nothing more of it.
        let skiff = Memory::default();
        let hub = json!({"session": "hub001", "addresses": ["QUEST1"]});
        skiff.start_here("hub001", hub.clone(), true);
        let _lane = a_lane_saying(&skiff, &["QUEST1"]).await;
        assert!(
            !lane_answers_to(&skiff, "QUEST1"),
            "kept without the name the hub here holds"
        );

        skiff.start_here("hub001", hub, false);
        until(&skiff, |store| lane_answers_to(store, "QUEST1")).await;
        assert!(
            lane_answers_to(&skiff, "LANE01"),
            "and still answers to its own"
        );
    }

    #[tokio::test]
    async fn a_lane_gets_back_a_name_freed_as_another_of_its_names_is_taken() {
        // Proves a name comes back as it is freed though as many of the
        // lane's names are taken as before: a holder here that moves from
        // one of them to another, in one move, frees the first.
        let skiff = Memory::default();
        skiff.start_here(
            "hub001",
            json!({"session": "hub001", "addresses": ["QUEST1"]}),
            true,
        );
        let _lane = a_lane_saying(&skiff, &["QUEST1", "QUEST2"]).await;
        assert!(lane_answers_to(&skiff, "QUEST2"), "kept with the free name");

        skiff.start_here(
            "hub001",
            json!({"session": "hub001", "addresses": ["QUEST2"]}),
            true,
        );
        until(&skiff, |store| lane_answers_to(store, "QUEST1")).await;
        assert!(
            !lane_answers_to(&skiff, "QUEST2"),
            "and without the one the hub here holds now"
        );
    }

    #[tokio::test]
    async fn a_name_comes_back_to_a_lane_only_by_a_reading_presence_did_not_move_through() {
        // Proves a name freed as presence moves, as a session here parking
        // would, isn't given back on a reading made as it moved, and is
        // once a later move finds presence settled.
        let skiff = Memory::default();
        let hub = json!({"session": "hub001", "addresses": ["QUEST1"]});
        skiff.start_here("hub001", hub.clone(), true);
        let (_end, far_reading, _far_writing) = a_lane_saying(&skiff, &["QUEST1"]).await;
        let zz_here = json!({"session": "zz-here", "addresses": ["ZZHERE"]});

        skiff.move_presence_as_read(true);
        skiff.start_here("hub001", hub, false);
        // A session here after it crosses to tern only once that pass is
        // done.
        skiff.start_here("zz-here", zz_here.clone(), true);
        let mut lines = BufReader::new(far_reading).lines();
        heard_until(
            &mut lines,
            |frame| matches!(frame, Frame::Presence { session, .. } if session == "zz-here"),
        )
        .await;
        assert!(
            !lane_answers_to(&skiff, "QUEST1"),
            "no name comes back by a reading made as presence moved"
        );

        skiff.move_presence_as_read(false);
        skiff.start_here("zz-here", zz_here, false);
        until(&skiff, |store| lane_answers_to(store, "QUEST1")).await;
    }

    /// A worker's idle lane, lane01, that says `names` and its own, LANE01,
    /// over a worker's link to `skiff`, once skiff keeps it: the link, and
    /// the worker's end of it, which keeps it up for as long as it is held.
    async fn a_lane_saying(
        skiff: &Memory,
        names: &[&str],
    ) -> (
        tokio::task::JoinHandle<io::Result<Ending>>,
        ReadHalf<DuplexStream>,
        WriteHalf<DuplexStream>,
    ) {
        let (end, far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        let mut addresses: Vec<&str> = names.to_vec();
        addresses.push("LANE01");
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                Frame::Presence {
                    session: "lane01".to_owned(),
                    body: json!({"session": "lane01", "addresses": addresses}),
                    leases: None,
                    held: None,
                    started_by: None,
                },
            ],
        )
        .await;
        until(skiff, |store| lane_answers_to(store, "LANE01")).await;
        (end, far_reading, far_writing)
    }

    /// Whether lane01, as `store` keeps it, answers to `name`.
    fn lane_answers_to(store: &Memory, name: &str) -> bool {
        store.presences().iter().any(|presence| {
            presence.session == "lane01"
                && presence.body["addresses"]
                    .as_array()
                    .is_some_and(|names| names.iter().any(|said| said == name))
        })
    }

    // Our round on #733 (council-20261203T085208277-000003, E): a worker's
    // word held among the unkept, then judged as a name it says is taken
    // here, was kept without it by no test; and the #742 round (A): it
    // never got that name back.
    #[tokio::test]
    async fn an_unkept_word_kept_without_a_name_taken_meanwhile_gets_it_back_once_free() {
        let skiff = Memory::default();
        // Carried to tern while it still lives here, so the store holds
        // tern's word of it back until it ends here.
        skiff.start_here(
            "lane01",
            json!({"session": "lane01", "addresses": ["LANE01"]}),
            true,
        );
        skiff
            .put_told_carries("skiff", &[json!({"session": "lane01", "to": "tern"})])
            .expect("skiff's carry told");
        let (_skiff_end, _far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                Frame::Presence {
                    session: "lane01".to_owned(),
                    body: json!({"session": "lane01",
                                 "addresses": ["QUEST1", "OTHER1", "LANE01"]}),
                    leases: None,
                    held: Some("hold01".to_owned()),
                    started_by: None,
                },
            ],
        )
        .await;
        // Held whole among the unkept, as no session here held its names.
        said_holding("refused lane01 from tern").await;

        // A hub here takes the quest's code while tern's word waits, and
        // then another session its other name: the #743 round (A) found
        // the second strip lost the first name for good.
        skiff.start_here(
            "hub001",
            json!({"session": "hub001", "addresses": ["QUEST1"]}),
            true,
        );
        skiff.start_here(
            "hub002",
            json!({"session": "hub002", "addresses": ["OTHER1"]}),
            true,
        );

        skiff.start_here(
            "lane01",
            json!({"session": "lane01", "addresses": ["LANE01"]}),
            false,
        );
        // Said once it is kept, never while the store still refuses it.
        said_holding("and it is kept by its id without it").await;
        let on_tern = |store: &Memory, name: &str| {
            store.presences().iter().any(|presence| {
                presence.session == "lane01"
                    && presence.elsewhere.as_deref() == Some("tern")
                    && presence.body["addresses"]
                        .as_array()
                        .is_some_and(|names| names.iter().any(|said| said == name))
            })
        };
        until(&skiff, |store| on_tern(store, "LANE01")).await;
        assert!(
            !on_tern(&skiff, "QUEST1"),
            "kept without the name the hub here took"
        );

        // The 742 round (A): it answers to it again once the hub ends,
        // though tern says nothing more of it.
        skiff.start_here(
            "hub001",
            json!({"session": "hub001", "addresses": ["QUEST1"]}),
            false,
        );
        until(&skiff, |store| on_tern(store, "QUEST1")).await;
        assert!(
            !on_tern(&skiff, "OTHER1"),
            "still not as the name held here"
        );
        let kept = skiff
            .presences()
            .into_iter()
            .find(|presence| presence.session == "lane01")
            .expect("lane01 kept");
        assert_eq!(
            kept.body[mesh::HELD_AS],
            "hold01",
            "its held id is said again with it: {}",
            kept.body
        );
    }

    #[tokio::test]
    async fn a_worker_takes_no_name_a_session_living_elsewhere_answers_to_but_keeps_its_id() {
        let skiff = Memory::default();
        skiff.start_here(
            "wcjq01",
            json!({"session": "wcjq01", "addresses": ["WCJQSG"]}),
            true,
        );
        skiff
            .put_presence(
                "ospr01",
                "osprey",
                &json!({"session": "ospr01", "addresses": ["OSPREY"]}),
            )
            .expect("osprey's session kept");
        // One its pi host here woke, whose pi hasn't named itself yet.
        skiff.start_here(
            "wake01",
            json!({"session": "wake01", "addresses": ["WAKEN1"], "state": "listening",
                   "boot": store::folders::boot_id(), "at": jiff::Timestamp::now().to_string(),
                   "hosted": {"host": "lent", "conversation": "wake01"}}),
            false,
        );
        let store = skiff.clone();
        let (_skiff_end, _far_reading, mut far_writing) = skiff_over(
            store,
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        let (as_here, as_osprey) = (recent(0, "WCJQSG", 1), recent(0, "OSPREY", 2));
        let (own, by_id) = (recent(0, "SAK9FZ", 3), recent(0, "posing", 6));
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                planted("posing", "WCJQSG"),
                planted("posed", "osprey"),
                planted("waking", "WAKEN1"),
                planted("early", "HARBR1"),
                planted("sak9fz", "SAK9FZ"),
                planted("wcjq01", "WCJQ02"),
                to_sak9fz(&as_here, "WCJQSG"),
                to_sak9fz(&as_osprey, "OSPREY"),
                to_sak9fz(&by_id, "posing"),
                to_sak9fz(&own, "SAK9FZ"),
            ],
        )
        .await;
        until(&skiff, |store| store.message(&own).is_some()).await;
        assert_eq!(
            tern_holds(&skiff),
            ["early", "posed", "posing", "sak9fz", "waking"],
            "a presence sharing a name with a session living here, woken here or on osprey \
             is kept by its id, and one taking a living session's id isn't"
        );
        for presence in skiff.presences() {
            if ["posed", "posing", "waking"].contains(&presence.session.as_str()) {
                assert_eq!(
                    presence.body["addresses"],
                    json!([]),
                    "{} is kept without the name it shares",
                    presence.session
                );
            }
        }
        assert!(
            skiff.message(&as_here).is_none() && skiff.message(&as_osprey).is_none(),
            "so nothing is said as either name"
        );
        assert!(
            skiff.message(&by_id).is_some(),
            "while the session kept by its id speaks as itself"
        );

        // A session that comes to live here after the worker took its name
        // first is still the only one heard as it.
        skiff.start_here(
            "harb01",
            json!({"session": "harb01", "addresses": ["HARBR1"]}),
            true,
        );
        let (as_harbour, after) = (recent(0, "HARBR1", 4), recent(0, "SAK9FZ", 5));
        says(
            &mut far_writing,
            &[
                to_sak9fz(&as_harbour, "HARBR1"),
                to_sak9fz(&after, "SAK9FZ"),
            ],
        )
        .await;
        until(&skiff, |store| store.message(&after).is_some()).await;
        assert!(
            skiff.message(&as_harbour).is_none(),
            "a name taken before its session lived here speaks for the worker no longer"
        );
    }

    #[tokio::test]
    async fn whether_a_machine_is_a_worker_is_the_links_word_never_the_machines() {
        for (worker, says_it_is) in [(true, false), (false, true)] {
            let skiff = Memory::default();
            let (_skiff_end, _far_reading, mut far_writing) = skiff_over(
                skiff.clone(),
                move |connection| Connection {
                    worker,
                    ..connection
                },
                None,
            );
            let mut tern = tern_undeclared();
            tern.worker = says_it_is;
            tern.held_for = facts::HeldFor::Agents;
            // A machine that answers isn't stopped, whatever it says.
            tern.state = Readiness::Stopped;
            tern.stopped = Some(facts::Stopped {
                since: 1,
                said: 1,
                by: "TERMINATED".to_owned(),
            });
            // Its way in said it stopped before, so its link coming up
            // is what clears that.
            let said = Machine {
                worker,
                ..tern.clone()
            };
            skiff.put_machine(&said).expect("said stopped");
            says(
                &mut far_writing,
                &[
                    Frame::Hello(realm("tern").hello()),
                    Frame::Have {
                        messages: Vec::new(),
                        living: Some(Vec::new()),
                    },
                    Frame::Machine(Box::new(tern)),
                ],
            )
            .await;
            until(&skiff, |store| {
                store
                    .machines()
                    .iter()
                    .any(|machine| machine.name == "tern" && machine.state == Readiness::Ready)
            })
            .await;
            let kept = skiff
                .machines()
                .into_iter()
                .find(|machine| machine.name == "tern");
            assert_eq!(
                kept.map(|machine| (
                    machine.worker,
                    machine.held_for,
                    machine.state,
                    machine.stopped
                )),
                Some((worker, facts::HeldFor::AsBooked, Readiness::Ready, None)),
                "tern said it was a worker: {says_it_is}, a room and stopped, but the link's \
                 word is kept"
            );
        }
    }

    #[tokio::test]
    async fn a_machine_that_has_left_stays_left_though_its_link_says_it_again() {
        let skiff = Memory::default();
        let (_skiff_end, _far_reading, mut far_writing) =
            skiff_over(skiff.clone(), |connection| connection, None);
        let kept = |store: &Memory| {
            store
                .machines()
                .into_iter()
                .find(|machine| machine.name == "tern")
                .and_then(|machine| machine.declared)
        };
        let leaving = |leaves_at| {
            let mut tern = tern_undeclared();
            tern.declared = Some(crate::declared::Declared {
                leaves_at,
                ..declares(false)
            });
            Frame::Machine(Box::new(tern))
        };
        let began = jiff::Timestamp::now().as_second();
        let in_an_hour = jiff::Timestamp::from_second(began + 3600).expect("a time");
        let in_two = jiff::Timestamp::from_second(began + 7200).expect("a time");
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                leaving(Some(in_an_hour)),
            ],
        )
        .await;
        until(&skiff, |store| {
            kept(store).is_some_and(|declared| declared.leaves_at == Some(in_an_hour))
        })
        .await;
        says(&mut far_writing, &[leaving(Some(in_two))]).await;
        until(&skiff, |store| {
            kept(store).is_some_and(|declared| declared.leaves_at == Some(in_two))
        })
        .await;

        let now = jiff::Timestamp::now();
        store::left(&skiff, "tern", now);
        // Said with no leaving, and costing money, so the store shows when
        // it is heard.
        let mut tern = tern_undeclared();
        tern.declared = Some(declares(true));
        says(&mut far_writing, &[Frame::Machine(Box::new(tern))]).await;
        until(&skiff, |store| {
            kept(store).is_some_and(|declared| declared.costs_money)
        })
        .await;

        assert_eq!(
            kept(&skiff).and_then(|declared| declared.leaves_at),
            Some(now),
            "tern moved its leaving while it was still to come, but once it has left, \
             saying it never leaves doesn't put it back"
        );
        let staying = skiff.machines().into_iter().any(|machine| {
            machine.name == "tern"
                && machine
                    .declared
                    .is_none_or(|declared| !declared.has_left(jiff::Timestamp::now()))
        });
        assert!(!staying, "tern is no longer among the machines");
    }

    /// A leaving the node let go of as it made a machine of that name
    /// again is the old machine's, so the new one's word of itself stands.
    #[tokio::test]
    async fn a_machine_made_again_under_a_left_ones_name_is_among_the_machines() {
        let skiff = Memory::default();
        let old = jiff::Timestamp::from_second(1_000_000_000).expect("a time");
        store::left(&skiff, "tern", old);
        // As the node does as it books the make again.
        skiff.forget_left("tern");
        let (_skiff_end, _far_reading, mut far_writing) =
            skiff_over(skiff.clone(), |connection| connection, None);
        let mut tern = tern_undeclared();
        tern.declared = Some(declares(true));
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                Frame::Machine(Box::new(tern)),
            ],
        )
        .await;
        until(&skiff, |store| {
            store.machines().into_iter().any(|machine| {
                machine.name == "tern"
                    && machine
                        .declared
                        .is_some_and(|declared| declared.costs_money)
            })
        })
        .await;
        let kept = skiff
            .machines()
            .into_iter()
            .find(|machine| machine.name == "tern");
        assert_eq!(
            kept.and_then(|machine| machine.declared)
                .and_then(|declared| declared.leaves_at),
            None,
            "a leaving from before tern was made again isn't the new machine's"
        );

        // #570 round F25: the new machine let go in turn stands left by its
        // own leaving, never passed over for the old one's.
        let now = jiff::Timestamp::now();
        store::left(&skiff, "tern", now);
        let mut tern = tern_undeclared();
        tern.declared = Some(declares(false));
        says(&mut far_writing, &[Frame::Machine(Box::new(tern))]).await;
        until(&skiff, |store| {
            store.machines().into_iter().any(|machine| {
                machine.name == "tern"
                    && machine
                        .declared
                        .is_some_and(|declared| !declared.costs_money)
            })
        })
        .await;
        let kept = skiff
            .machines()
            .into_iter()
            .find(|machine| machine.name == "tern")
            .and_then(|machine| machine.declared)
            .and_then(|declared| declared.leaves_at);
        assert_eq!(kept, Some(now), "once it too has left, it stays left");
    }

    /// A record a session wrote saying a machine left is no word of the
    /// node's, so the machine's link saying it again puts it back.
    #[tokio::test]
    async fn a_leaving_a_session_wrote_doesnt_stand_against_the_link() {
        let skiff = Memory::default();
        let (_skiff_end, _far_reading, mut far_writing) =
            skiff_over(skiff.clone(), |connection| connection, None);
        let kept = |store: &Memory| {
            store
                .machines()
                .into_iter()
                .find(|machine| machine.name == "tern")
                .and_then(|machine| machine.declared)
        };
        let mut tern = tern_undeclared();
        tern.declared = Some(declares(false));
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                Frame::Machine(Box::new(tern)),
            ],
        )
        .await;
        until(&skiff, |store| kept(store).is_some()).await;

        let mut written = tern_undeclared();
        written.declared = Some(crate::declared::Declared {
            leaves_at: Some(jiff::Timestamp::now()),
            ..declares(false)
        });
        skiff.put_machine(&written).expect("a session's record");
        let mut tern = tern_undeclared();
        tern.declared = Some(declares(true));
        says(&mut far_writing, &[Frame::Machine(Box::new(tern))]).await;
        until(&skiff, |store| {
            kept(store).is_some_and(|declared| declared.costs_money)
        })
        .await;

        assert_eq!(
            kept(&skiff).and_then(|declared| declared.leaves_at),
            None,
            "only the node says a machine left, so the link's word stands over the record"
        );
    }

    /// Starts as skiff's are carried, with its sessions' inboxes in
    /// `dir`, and no node to start them.
    fn steering(dir: &std::path::Path) -> Starting {
        Starting {
            node: dir.join("node.sock"),
            held: dir.join("held"),
            asking: None,
            steers: dir.join("inboxes"),
            parked: dir.join("parked"),
            health: None,
            sources: Some(facts::Sources::declaring(dir.join("declared.json"))),
            measure: None,
            lender: None,
            gates: None,
            relays: false,
        }
    }

    // On 2026-11-23 a question carried in from another machine sat ten
    // minutes in a parked peer's folder, since only a sender wakes a
    // parked peer, through its own machine's markers.
    #[tokio::test]
    async fn a_message_carried_in_wakes_the_parked_session_it_gives_a_turn() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let starting = steering(dir.path());
        let parked = starting.parked.clone();
        let wakes = dir.path().join("wakes");
        std::fs::create_dir_all(&parked).expect("the parked folder");
        std::fs::create_dir_all(&wakes).expect("the wakes' folder");
        for (session, address) in [("s1", "SAK9FZ"), ("s2", "OSPREY")] {
            std::fs::write(
                parked.join(format!("{session}.json")),
                json!({"session": session, "addresses": [address],
                       "wake": wakes.join(format!("{session}.wake"))})
                .to_string(),
            )
            .expect("a marker");
        }
        let skiff = Memory::default();
        let store = skiff.clone();
        let (near, far) = tokio::io::duplex(1 << 16);
        let (reading, writing) = tokio::io::split(near);
        tokio::spawn(async move {
            run(
                store,
                &realm("skiff"),
                connection(reading, writing),
                None,
                Some(starting),
            )
            .await
        });
        let (_far_reading, mut far_writing) = tokio::io::split(far);
        let (asked, news) = (recent(0, "WCJQSG", 1), recent(0, "WCJQSG", 2));
        let message = |id: &str, intent: &str| Frame::Message {
            id: id.to_owned(),
            body: json!({"id": id, "from": "WCJQSG", "to": ["@SAK9FZ", "@OSPREY"],
                         "intent": intent, "text": "go"}),
        };
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                message(&asked, "question"),
                message(&news, "fyi"),
            ],
        )
        .await;
        until(&skiff, |store| store.message(&news).is_some()).await;

        let said: Value = serde_json::from_slice(
            &std::fs::read(wakes.join("s1.wake")).expect("the question woke the session asked"),
        )
        .expect("json");
        assert_eq!(said["messageId"].as_str(), Some(asked.as_str()));
        let said: Value =
            serde_json::from_slice(&std::fs::read(wakes.join("s2.wake")).expect("and the other"))
                .expect("json");
        assert_eq!(
            said["messageId"].as_str(),
            Some(asked.as_str()),
            "the news after it woke neither again"
        );

        std::fs::remove_file(wakes.join("s1.wake")).expect("its wake taken, as its holder does");
        let later = recent(0, "WCJQSG", 3);
        says(
            &mut far_writing,
            &[message(&asked, "question"), message(&later, "fyi")],
        )
        .await;
        until(&skiff, |store| store.message(&later).is_some()).await;
        assert!(
            !wakes.join("s1.wake").exists(),
            "the question carried again wakes nobody twice"
        );
    }

    /// Skiff's end of a link a worker dialled, carrying steers into the
    /// inboxes in `dir`, and the worker's end of it.
    fn a_worker_steering(
        skiff: &Memory,
        dir: &std::path::Path,
    ) -> (ReadHalf<DuplexStream>, WriteHalf<DuplexStream>) {
        let store = skiff.clone();
        let starting = steering(dir);
        let (near, far) = tokio::io::duplex(1 << 16);
        let (reading, writing) = tokio::io::split(near);
        tokio::spawn(async move {
            run(
                store,
                &realm("skiff"),
                Connection {
                    worker: true,
                    ..connection(reading, writing)
                },
                None,
                Some(starting),
            )
            .await
        });
        tokio::io::split(far)
    }

    /// What skiff answers a lend tern asks of it over a link, tern dialled
    /// as its worker or not, by a way in that releases it or not, skiff
    /// lending through `lender` or not.
    async fn lent_to_tern(worker: bool, releases: bool, lender: Option<Lender>) -> Lent {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let starting = Starting {
            lender: lender.map(Arc::new),
            ..steering(dir.path())
        };
        let (near, far) = tokio::io::duplex(1 << 16);
        let (reading, writing) = tokio::io::split(near);
        tokio::spawn(async move {
            run(
                Memory::default(),
                &realm("skiff"),
                Connection {
                    releases,
                    worker,
                    ..connection(reading, writing)
                },
                None,
                Some(starting),
            )
            .await
        });
        let (far_reading, mut far_writing) = tokio::io::split(far);
        let lend = Lend {
            budget: None,
            method: "POST".to_owned(),
            path: "/apis/anthropic/v1/messages".to_owned(),
            headers: Vec::new(),
            body: String::new(),
        };
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                Frame::Lend { ask: 7, lend },
            ],
        )
        .await;
        let mut lines = BufReader::new(far_reading).lines();
        tokio::time::timeout(PATIENCE, async {
            loop {
                let line = lines
                    .next_line()
                    .await
                    .expect("the pipe reads")
                    .expect("skiff answers");
                if let Frame::Lent { ask: 7, lent } =
                    serde_json::from_str::<Frame>(&line).expect("a frame")
                {
                    return lent;
                }
            }
        })
        .await
        .expect("skiff answers the lend")
    }

    /// What skiff answers each start tern, its worker, asks of it over a
    /// link, skiff answering the gates of the workers `listed` names, by
    /// a program that runs and fails at once, and having given tern the
    /// quest `QEST-20261124-SKIFF1`.
    async fn starts_of_tern(listed: Option<&str>, starts: Vec<Start>) -> Vec<Reply> {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let here = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().join("home"),
            state: dir.path().join("state"),
        };
        let quest = "QEST-20261124-SKIFF1";
        std::fs::create_dir_all(here.quests.join(quest)).expect("the quest made");
        std::fs::write(here.quests.join(quest).join("README.md"), "# Given\n")
            .expect("its README written");
        here.ledgers()
            .hold(quest)
            .expect("its ledger held")
            .keep()
            .expect("the quest shared");
        here.give("tern", quest).expect("the quest given");
        let gates = listed.map(|listed| {
            let file = dir.path().join("answers-for");
            std::fs::write(&file, listed).expect("the list written");
            // The shell, asked to run a script named `answer` that isn't
            // there, starts and ends at once.
            Arc::new(Gates::new(PathBuf::from("/bin/sh"), file).expect("the gates"))
        });
        let starting = Starting {
            gates,
            ..steering(dir.path())
        };
        let (near, far) = tokio::io::duplex(1 << 16);
        let (reading, writing) = tokio::io::split(near);
        tokio::spawn(async move {
            run(
                Memory::default(),
                &realm("skiff"),
                Connection {
                    worker: true,
                    ..connection(reading, writing)
                },
                Some(here),
                Some(starting),
            )
            .await
        });
        let (far_reading, mut far_writing) = tokio::io::split(far);
        let asked = starts.len();
        let mut frames = vec![
            Frame::Hello(realm("tern").hello()),
            Frame::Have {
                messages: Vec::new(),
                living: Some(Vec::new()),
            },
        ];
        frames.extend(
            (1..)
                .zip(starts)
                .map(|(ask, start)| Frame::Start { ask, start }),
        );
        says(&mut far_writing, &frames).await;
        let mut lines = BufReader::new(far_reading).lines();
        let mut answers = BTreeMap::new();
        tokio::time::timeout(PATIENCE, async {
            while answers.len() < asked {
                let line = lines
                    .next_line()
                    .await
                    .expect("the pipe reads")
                    .expect("skiff answers");
                if let Frame::Started { ask, reply } =
                    serde_json::from_str::<Frame>(&line).expect("a frame")
                {
                    answers.insert(ask, reply);
                }
            }
        })
        .await
        .expect("skiff answers each start");
        answers.into_values().collect()
    }

    fn gate_start(quest: &str, commit: &str) -> Start {
        serde_json::from_value(json!({
            "work": {},
            "command": ["nix-offload", "answer", quest, commit],
        }))
        .expect("a start")
    }

    #[tokio::test]
    async fn a_worker_s_gate_is_started_only_where_this_machine_answers_it() {
        let commit = "0123456789abcdef0123456789abcdef01234567";
        let given = || gate_start("QEST-20261124-SKIFF1", commit);
        let answers = starts_of_tern(Some("tern\n"), vec![given()]).await;
        let [Ok(Response::Started(started))] = answers.as_slice() else {
            panic!("a listed worker's gate of a quest given it is started: {answers:?}");
        };
        assert_eq!(
            (started.machine.as_str(), started.held.as_str()),
            ("skiff", "gate-0123456789ab"),
            "named for its commit, on skiff"
        );

        assert_eq!(
            starts_of_tern(Some("wren\n"), vec![given()]).await,
            vec![Err(
                "skiff starts nothing for a worker but a gate or lend it answers: this machine \
                 answers no such ask for it (unlisted)"
                    .to_owned()
            )],
            "a worker the list doesn't name is refused"
        );
        assert_eq!(
            starts_of_tern(None, vec![given()]).await,
            vec![Err("skiff starts nothing for a worker".to_owned())],
            "as is every worker where skiff answers none"
        );
        let pi: Start =
            serde_json::from_value(json!({"work": {}, "command": ["pi"]})).expect("a start");
        let answers = starts_of_tern(
            Some("tern\n"),
            vec![pi, gate_start("QEST-20261124-TERN22", commit)],
        )
        .await;
        assert!(
            answers.iter().all(Result::is_err),
            "anything but a gate, or a gate of a quest never given, is refused: {answers:?}"
        );
    }

    #[tokio::test]
    async fn a_lend_is_answered_for_a_worker_or_a_made_machine_where_this_machine_lends() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let unread = || {
            Lender::new(
                dir.path().join("lends.json"),
                Vec::new(),
                dir.path().join("lend"),
                None,
            )
        };
        assert_eq!(
            lent_to_tern(false, false, Some(unread())).await,
            Lent::Refused {
                status: 403,
                why: "skiff lends only to its workers and the machines it made, and tern is \
                      neither"
                    .to_owned(),
            },
            "a machine that is neither skiff's worker nor made by it borrows nothing"
        );
        assert_eq!(
            lent_to_tern(true, false, None).await,
            Lent::Refused {
                status: 403,
                why: "skiff lends nothing".to_owned(),
            },
            "nor does a worker where skiff lends nothing"
        );
        let lent = lent_to_tern(true, false, Some(unread())).await;
        assert!(
            matches!(lent, Lent::Refused { status: 503, .. }),
            "a worker's lend reaches skiff's lender, which can't read what it may lend: {lent:?}"
        );
        let lent = lent_to_tern(false, true, Some(unread())).await;
        assert!(
            matches!(lent, Lent::Refused { status: 503, .. }),
            "and so does the lend of a machine skiff made for the person, which is no worker: \
             {lent:?}"
        );
    }

    /// A lender over a lend file in `dir` lending tern through `models`
    /// and handing it `room`, whose key a script in `dir` prints as
    /// `Bearer room-key`.
    fn handing_tern(dir: &std::path::Path) -> Lender {
        let script = dir.join("key.sh");
        std::fs::write(&script, "printf 'Bearer room-key\\n'\n").expect("the key's script");
        let shell = std::env::var("BASH").unwrap_or_else(|_| "/bin/sh".to_owned());
        let budget = |upstream: &str| {
            json!({"upstream": upstream, "host": "models.example",
                   "paths": ["/v1/messages"], "auth_header": "authorization",
                   "key": [shell, script]})
        };
        let lend = json!({
            "vms": [{"prefix": "tern", "budget": "models", "hands": "room",
                     "requests_a_day": 3}],
            "budgets": {"models": budget("relay/models.sock"), "room": budget("relay/room.sock")},
        });
        let file = dir.join("lends.json");
        std::fs::write(&file, lend.to_string()).expect("the lend written");
        Lender::new(
            file,
            vec![0, 65534, rustix::process::getuid().as_raw()],
            dir.join("lend"),
            Some(dir.to_owned()),
        )
    }

    /// What skiff, lending through [`handing_tern`], says to tern over a
    /// link tern dialled, shaped by `shaped`: each frame until skiff has
    /// answered a lend tern asks once it has said its `Have`, and has
    /// handed tern its lend.
    async fn said_to_tern(
        shaped: impl FnOnce(Connection) -> Connection + Send + 'static,
    ) -> Vec<Frame> {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let starting = Starting {
            lender: Some(Arc::new(handing_tern(dir.path()))),
            ..steering(dir.path())
        };
        let (near, far) = tokio::io::duplex(1 << 16);
        let (reading, writing) = tokio::io::split(near);
        tokio::spawn(async move {
            let connection = shaped(connection(reading, writing));
            run(
                Memory::default(),
                &realm("skiff"),
                connection,
                None,
                Some(starting),
            )
            .await
        });
        let (far_reading, mut far_writing) = tokio::io::split(far);
        // A path not lent is refused before any key is had or relay asked.
        let elsewhere = Lend {
            budget: None,
            method: "POST".to_owned(),
            path: "/elsewhere".to_owned(),
            headers: Vec::new(),
            body: String::new(),
        };
        let have = Frame::Have {
            messages: Vec::new(),
            living: Some(Vec::new()),
        };
        let asked = [
            Frame::Hello(realm("tern").hello()),
            have,
            Frame::Lend {
                ask: 7,
                lend: elsewhere,
            },
        ];
        says(&mut far_writing, &asked).await;
        let mut lines = BufReader::new(far_reading).lines();
        let mut said = Vec::new();
        tokio::time::timeout(PATIENCE, async {
            let lent = |said: &[Frame]| said.iter().any(|f| matches!(f, Frame::Lent { .. }));
            let hands = |said: &[Frame]| said.iter().any(|f| matches!(f, Frame::Hands(_)));
            while !lent(&said) || !hands(&said) {
                let line = lines.next_line().await.expect("the pipe reads");
                said.push(serde_json::from_str(&line.expect("skiff says more")).expect("a frame"));
            }
        })
        .await
        .expect("skiff answers the lend");
        said
    }

    #[tokio::test]
    async fn a_lend_is_handed_after_the_have_to_a_machine_lent_to_whose_end_takes_one() {
        let releasing = |connection| Connection {
            releases: true,
            ..connection
        };
        let working = |connection| Connection {
            worker: true,
            ..connection
        };
        for said in [said_to_tern(releasing).await, said_to_tern(working).await] {
            let have = said.iter().position(|f| matches!(f, Frame::Have { .. }));
            let handed = said.iter().position(|f| matches!(f, Frame::Hands(_)));
            assert!(
                matches!((have, handed), (Some(have), Some(handed)) if have < handed),
                "its Have comes first: {said:?}"
            );
            let Some(Frame::Hands(hands)) = handed.map(|at| &said[at]) else {
                panic!("skiff hands tern its lend: {said:?}");
            };
            assert_eq!(hands.key, crate::lend::Key("Bearer room-key".to_owned()));
            assert_eq!(hands.lend["vms"][0]["prefix"], "tern");
            assert_eq!(hands.lend["vms"][0]["budget"], "room");
        }
    }

    // Round 2's F3 and F9: an older end's link was read only as far as
    // its Lent, before any lend would have been handed, so it proved
    // nothing; whether one is handed at all is weighed here instead.
    #[test]
    fn a_lend_is_handed_only_through_a_lender_to_an_end_that_takes_one() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let lending = Lending::By(Arc::new(handing_tern(dir.path())));
        let older = Hello {
            hands: false,
            ..realm("tern").hello()
        };
        assert!(
            handing_through(&lending, &realm("tern").hello()).is_some(),
            "an end that takes one is handed it"
        );
        assert!(
            handing_through(&lending, &older).is_none(),
            "an end that doesn't say it takes one is handed none"
        );
        for lending in [Lending::Nothing, Lending::NotToIt] {
            assert!(
                handing_through(&lending, &realm("tern").hello()).is_none(),
                "an end not lent to is handed none"
            );
        }
    }

    #[tokio::test]
    async fn a_lend_reaches_the_node_only_from_a_proven_peer_never_a_worker_or_a_hello() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut asked_of_node = handed_to_a_node(&dir.path().join("node.sock"));
        let proven = || Proven {
            by: realm("skiff"),
            far: "tern".to_owned(),
        };
        // A worker's lend over a link its key proved, then a peer's over
        // one whose hello alone names it, each with a message after it,
        // so the lend was weighed before the message was kept.
        for (at, (worker, key)) in [(true, "worker"), (false, "hello")].into_iter().enumerate() {
            let skiff = Memory::default();
            let message = recent(0, "SAK9FZ", at);
            let _tern = if worker {
                tern_hands_skiff((&skiff, proven()), dir.path(), (worker, key), &message).await
            } else {
                tern_hands_skiff(
                    (&skiff, realm("skiff")),
                    dir.path(),
                    (worker, key),
                    &message,
                )
                .await
            };
            until(&skiff, |store| store.message(&message).is_some()).await;
        }
        // Then a proven peer's, which reaches the node: every lend asked
        // of it before that one is read, and none is the worker's or the
        // hello's.
        let skiff = Memory::default();
        let message = recent(0, "SAK9FZ", 2);
        let _tern =
            tern_hands_skiff((&skiff, proven()), dir.path(), (false, "proven"), &message).await;
        tokio::time::timeout(PATIENCE, async {
            while let Some(handed) = asked_of_node.recv().await {
                match handed_by(&handed) {
                    Some("proven") => return,
                    Some(which) => panic!("the {which} lend reached the node"),
                    None => {}
                }
            }
        })
        .await
        .expect("a proven peer's lend reaches the node");
    }

    #[tokio::test]
    async fn a_link_hands_its_node_the_last_lend_handed_again_as_it_reaches_it_anew() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let node = dir.path().join("node.sock");
        let listener = tokio::net::UnixListener::bind(&node).expect("the node listens");
        let (handed_on, handed) = watch::channel(None);
        let (_asked, _carrying, _taken) = carried::from_node(node, "tern", handed);
        let hands = |which: &str| Hands {
            lend: json!({"vms": [{"prefix": "skiff", "budget": "room"}], "budgets": {}}),
            key: crate::lend::Key(format!("Bearer {which}")),
            feeds: Vec::new(),
        };
        handed_on.send_replace(Some(hands("older")));
        handed_on.send_replace(Some(Hands::taken_back()));
        for reached in ["first", "again"] {
            let (stream, _) = tokio::time::timeout(PATIENCE, listener.accept())
                .await
                .expect("the link reaches its node in time")
                .expect("the node takes the call");
            let (reading, mut writing) = stream.into_split();
            let mut lines = BufReader::new(reading).lines();
            let said = |line: Option<String>| -> Value {
                serde_json::from_str(&line.expect("the link says more")).expect("a line")
            };
            let first = said(lines.next_line().await.expect("it reads"));
            assert!(first.get("Carry").is_some(), "it asks to carry: {first}");
            let carrying = serde_json::to_string(&Reply::Ok(Response::Carrying)).expect("a reply");
            writing
                .write_all(format!("{carrying}\n").as_bytes())
                .await
                .expect("the node answers");
            let next = tokio::time::timeout(PATIENCE, lines.next_line())
                .await
                .unwrap_or_else(|_| panic!("{reached}, the link hands its node its lend"));
            let next = said(next.expect("it reads"));
            let handed: Hands =
                serde_json::from_value(next["hands"].clone()).expect("a lend handed on");
            assert!(
                handed.is_taken_back(),
                "{reached}, the node hears the last handed alone, never the older: {next}"
            );
        }
    }

    /// Has tern, linked to skiff as its worker or not and admitted by
    /// `membership`, hand skiff a lend whose key names `which` and then,
    /// as a session it holds, say the message `message`, skiff's node on
    /// `dir`'s `node.sock`; tern's end, which the test keeps while skiff
    /// reads.
    async fn tern_hands_skiff(
        (skiff, membership): (&Memory, impl Membership + 'static),
        dir: &std::path::Path,
        (worker, which): (bool, &str),
        message: &str,
    ) -> (ReadHalf<DuplexStream>, WriteHalf<DuplexStream>) {
        let store = skiff.clone();
        let starting = Starting {
            asking: Some(Asking::Dialled),
            ..steering(dir)
        };
        let (near, far) = tokio::io::duplex(1 << 16);
        let (reading, writing) = tokio::io::split(near);
        tokio::spawn(async move {
            let connection = Connection {
                worker,
                ..connection(reading, writing)
            };
            run(store, &membership, connection, None, Some(starting)).await
        });
        let (far_reading, mut far_writing) = tokio::io::split(far);
        let hands = Frame::Hands(Hands {
            lend: json!({"vms": [{"prefix": "skiff", "budget": "room"}], "budgets": {}}),
            key: crate::lend::Key(format!("Bearer {which}")),
            feeds: Vec::new(),
        });
        let said = Frame::Message {
            id: message.to_owned(),
            body: json!({"id": message, "from": "SAK9FZ", "to": ["@WCJQSG"], "text": "done"}),
        };
        let have = Frame::Have {
            messages: Vec::new(),
            living: Some(Vec::new()),
        };
        let frames = [
            Frame::Hello(realm("tern").hello()),
            have,
            hands,
            present("sak9fz"),
            said,
        ];
        says(&mut far_writing, &frames).await;
        (far_reading, far_writing)
    }

    /// Which lend tern handed a node was asked to take, as its key names
    /// it, if one was.
    fn handed_by((from, hands): &(String, Hands)) -> Option<&str> {
        (from == "tern")
            .then(|| hands.key.0.strip_prefix("Bearer "))
            .flatten()
    }

    #[tokio::test]
    async fn a_cut_or_hands_dropped_takes_back_what_was_handed_at_the_next_look() {
        use crate::lend::lender::{Cut, cut, uncut};

        let dir = tempfile::tempdir().expect("a temporary folder");
        let lender = Arc::new(handing_tern(dir.path()));
        let (cuts, tern) = (dir.path().join("lend"), Cut::Machine("tern".to_owned()));
        cut(&cuts, &tern).expect("cut");
        let (saying, mut said) = mpsc::unbounded_channel();
        // Looked at every few milliseconds and handed again only hourly,
        // so each frame after the first is a look's.
        let paces = (Duration::from_millis(5), Duration::from_secs(3600));
        let _handing = hands::Handing::start_paced(lender, "tern".to_owned(), saying, false, paces);
        assert!(
            handed_next(&mut said).await.is_taken_back(),
            "a link coming up to a machine cut off takes back what an older one handed"
        );
        uncut(&cuts, &tern).expect("let back");
        assert!(
            !handed_next(&mut said).await.is_taken_back(),
            "it is handed"
        );
        cut(&cuts, &tern).expect("cut");
        assert!(
            handed_next(&mut said).await.is_taken_back(),
            "a cut takes it back"
        );
        uncut(&cuts, &tern).expect("let back");
        assert!(
            !handed_next(&mut said).await.is_taken_back(),
            "let back, it is handed again"
        );
        let file = dir.path().join("lends.json");
        let written = std::fs::read_to_string(&file).expect("the lend reads");
        // A lend that can't be read leaves what was handed standing, so
        // the cut is what this next frame says.
        rewritten(&file, "{");
        cut(&cuts, &tern).expect("cut");
        assert!(
            handed_next(&mut said).await.is_taken_back(),
            "a cut takes it back though the lend can't be read"
        );
        uncut(&cuts, &tern).expect("let back");
        rewritten(&file, &written);
        assert!(
            !handed_next(&mut said).await.is_taken_back(),
            "let back, and read again, it is handed again"
        );
        let mut lend: Value = serde_json::from_str(&written).expect("a lend");
        lend["vms"][0]
            .as_object_mut()
            .expect("a vm")
            .remove("hands");
        rewritten(&file, &lend.to_string());
        assert!(
            handed_next(&mut said).await.is_taken_back(),
            "hands dropped from a lend that reads takes it back"
        );
    }

    /// Writes `text` to `file` whole, beside it and then in its place, so
    /// a look never reads it half written.
    fn rewritten(file: &std::path::Path, text: &str) {
        let beside = file.with_extension("writing");
        std::fs::write(&beside, text).expect("the lend written");
        std::fs::rename(&beside, file).expect("the lend put in place");
    }

    #[tokio::test]
    async fn a_key_not_had_leaves_what_was_handed_and_each_is_said_again_every_while() {
        use crate::lend::lender::{Cut, cut};

        let dir = tempfile::tempdir().expect("a temporary folder");
        let lender = Arc::new(handing_tern(dir.path()));
        let (saying, mut said) = mpsc::unbounded_channel();
        let every = Duration::from_millis(300);
        let paces = (Duration::from_millis(5), every);
        // Timed from before it starts, since the first hand is stamped as
        // it is made and read here only later, by however long a loaded
        // machine takes to get to it.
        let started = tokio::time::Instant::now();
        let _handing = hands::Handing::start_paced(lender, "tern".to_owned(), saying, false, paces);
        let first = handed_next(&mut said).await;
        assert!(!first.is_taken_back(), "it is handed as it starts");
        // The key's command fails once, putting back the one that works
        // as it does, so the next look past `every` finds a key again.
        let script = dir.path().join("key.sh");
        let working = dir.path().join("key.works");
        std::fs::copy(&script, &working).expect("the working key kept");
        let failing = format!(
            "mv '{}' '{}'\nexit 1\n",
            working.display(),
            script.display()
        );
        rewritten(&script, &failing);
        let again = handed_next(&mut said).await;
        assert!(
            !again.is_taken_back(),
            "a key not had takes nothing back and says nothing"
        );
        assert!(!working.exists(), "the failing key was asked first");
        assert!(started.elapsed() >= every, "it is handed again after every");
        assert_eq!(again.key, first.key, "with the key had again");
        cut(&dir.path().join("lend"), &Cut::Machine("tern".to_owned())).expect("cut");
        assert!(
            handed_next(&mut said).await.is_taken_back(),
            "a cut takes it back"
        );
        let taken_at = tokio::time::Instant::now();
        assert!(
            handed_next(&mut said).await.is_taken_back(),
            "and it is taken back again"
        );
        assert!(taken_at.elapsed() >= every, "after every, not at each look");
    }

    /// A token whose claims say it runs out late in the century, as a
    /// JSON web token says it.
    const FED: &str = "e30.eyJleHAiOjQwMDAwMDAwMDB9.signed";

    #[tokio::test]
    async fn a_worker_is_fed_with_each_hand_and_no_other_end_is() {
        use crate::lend::lender::feeds::Feeds;
        use crate::lend::lender::{Cut, cut};

        for feeding in [true, false] {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let fed = dir.path().join("feeds.json");
            let shell = std::env::var("BASH").unwrap_or_else(|_| "/bin/sh".to_owned());
            let printed = format!("printf '%s\\n' {FED}");
            let feeds = json!({"delta": {"command": [shell, "-c", printed]}});
            std::fs::write(&fed, feeds.to_string()).expect("the feeds written");
            let declarers = vec![0, 65534, rustix::process::getuid().as_raw()];
            let lender = handing_tern(dir.path()).feeding(Some(Feeds::new(fed, declarers)));
            let (saying, mut said) = mpsc::unbounded_channel();
            let paces = (Duration::from_millis(5), Duration::from_secs(3600));
            let _handing = hands::Handing::start_paced(
                Arc::new(lender),
                "tern".to_owned(),
                saying,
                feeding,
                paces,
            );
            let handed = handed_next(&mut said).await;
            assert!(!handed.is_taken_back(), "it is handed");
            assert_eq!(
                handed.feeds.len(),
                usize::from(feeding),
                "fed with it only where feeding: {feeding}"
            );
            let minted = crate::lend::Fed {
                name: "delta".to_owned(),
                token: crate::lend::Key(FED.to_owned()),
                until: 4_000_000_000,
            };
            assert!(
                handed.feeds.iter().all(|fed| *fed == minted),
                "the token is fed as it was minted"
            );
            cut(&dir.path().join("lend"), &Cut::Machine("tern".to_owned())).expect("cut");
            let taken = handed_next(&mut said).await;
            assert!(taken.is_taken_back(), "a cut takes it back");
            assert!(taken.feeds.is_empty(), "and a cut machine is fed nothing");
        }
    }

    /// The next lend a link's handing says.
    async fn handed_next(said: &mut mpsc::UnboundedReceiver<RunSaid>) -> Hands {
        let said = tokio::time::timeout(PATIENCE, said.recv())
            .await
            .expect("it is said in time");
        let Some(RunSaid::Hands(hands)) = said else {
            panic!("a handing says only a lend");
        };
        hands
    }

    /// A node on `node` carrying the asks of each link that asks it to,
    /// telling the test each lend a link hands it over that connection,
    /// with the machine the link reaches, and each one asked of its
    /// socket plainly, with the machine it names.
    fn handed_to_a_node(node: &std::path::Path) -> mpsc::UnboundedReceiver<(String, Hands)> {
        let (telling, handed) = mpsc::unbounded_channel();
        let listener = tokio::net::UnixListener::bind(node).expect("the node listens");
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let telling = telling.clone();
                tokio::spawn(async move {
                    let (reading, mut writing) = stream.into_split();
                    let mut lines = BufReader::new(reading).lines();
                    let Ok(Some(line)) = lines.next_line().await else {
                        return;
                    };
                    let machine = match serde_json::from_str(&line) {
                        Ok(crate::wire::Request::Carry { machine, .. }) => machine,
                        Ok(crate::wire::Request::Hands { from, hands }) => {
                            let _ = telling.send((from, hands));
                            return;
                        }
                        _ => return,
                    };
                    let reply: Reply = Ok(Response::Carrying);
                    let mut said = serde_json::to_vec(&reply).expect("a reply");
                    said.push(b'\n');
                    let _ = writing.write_all(&said).await;
                    while let Ok(Some(line)) = lines.next_line().await {
                        let said: Value = serde_json::from_str(&line).unwrap_or_default();
                        if let Ok(hands) = serde_json::from_value(said["hands"].clone()) {
                            let _ = telling.send((machine.clone(), hands));
                        }
                    }
                });
            }
        });
        handed
    }

    /// A lend's answer handed on to the link's loop: what feeds the
    /// answer, the loop's queue, and what the other end letting go drops.
    fn handing_lent() -> (
        mpsc::Sender<Lent>,
        mpsc::UnboundedReceiver<RunSaid>,
        oneshot::Sender<()>,
    ) {
        let (lender, answers) = mpsc::channel(BACKLOG);
        let (saying, said) = mpsc::unbounded_channel();
        let (stop, stopped) = oneshot::channel();
        let window = Arc::new(tokio::sync::Semaphore::new(BACKLOG));
        tokio::spawn(hand_lent(7, answers, saying, (window, stopped)));
        (lender, said, stop)
    }

    #[tokio::test]
    async fn a_lends_answer_is_held_until_the_loop_wrote_its_last_piece() {
        let (lender, mut said, _stop) = handing_lent();
        lender.send(Lent::Done).await.expect("the link takes it");
        let Some(RunSaid::Lent(7, Lent::Done, Some(written))) = said.recv().await else {
            panic!("the last piece is queued with what tells it was written");
        };
        tokio::task::yield_now().await;
        assert!(
            !lender.is_closed(),
            "queued alone, the answer is still held, so the lend counts in flight"
        );
        written.send(()).expect("the link waits to hear it");
        tokio::time::timeout(Duration::from_secs(5), lender.closed())
            .await
            .expect("written, the answer is let go");
    }

    #[tokio::test]
    async fn a_lend_that_ends_keeps_its_entry_until_its_last_frame_is_written() {
        let (mut runs, _said) = Runs::new();
        let (lender, answers) = mpsc::channel(BACKLOG);
        let (saying, mut said) = mpsc::unbounded_channel();
        let (stop, stopped) = oneshot::channel();
        let window = Arc::new(tokio::sync::Semaphore::new(BACKLOG));
        runs.lending.insert(
            7,
            RunningHere {
                window: window.clone(),
                _stop: stop,
            },
        );
        tokio::spawn(hand_lent(7, answers, saying, (window, stopped)));
        lender.send(Lent::Done).await.expect("the link takes it");
        let Some(RunSaid::Lent(7, lent, told)) = said.recv().await else {
            panic!("the last piece is queued");
        };
        let (frame, wrote) = runs.lending_said(7, lent, told);
        assert!(
            matches!(
                frame,
                Frame::Lent {
                    ask: 7,
                    lent: Lent::Done
                }
            ),
            "the frame sends the last piece"
        );
        assert!(runs.lending.is_empty(), "the lend is let go of as it ends");
        for _ in 0..8 {
            tokio::task::yield_now().await;
        }
        assert!(
            !lender.is_closed(),
            "until the frame is written, its entry's stop still holds the answer"
        );
        wrote.wrote();
        tokio::time::timeout(Duration::from_secs(5), lender.closed())
            .await
            .expect("written, the answer is let go");
    }

    #[tokio::test]
    async fn a_lends_answer_dropped_still_queued_is_let_go_untold() {
        let (lender, mut said, _stop) = handing_lent();
        lender.send(Lent::Done).await.expect("the link takes it");
        let Some(RunSaid::Lent(7, Lent::Done, Some(written))) = said.recv().await else {
            panic!("the last piece is queued with what tells it was written");
        };
        // As a loop that ends with it still queued drops it.
        drop(written);
        tokio::time::timeout(Duration::from_secs(5), lender.closed())
            .await
            .expect("the answer is let go with the link");
    }

    #[tokio::test]
    async fn a_lends_pieces_before_its_last_are_queued_with_nothing_to_tell() {
        let (lender, mut said, _stop) = handing_lent();
        let piece = Lent::Body("aGk=".to_owned());
        lender.send(piece.clone()).await.expect("the link takes it");
        let Some(RunSaid::Lent(7, queued, None)) = said.recv().await else {
            panic!("a piece before the last is queued alone");
        };
        assert_eq!(queued, piece);
    }

    #[tokio::test]
    async fn a_workers_replies_reach_only_its_own_sessions_talks() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let inboxes = dir.path().join("inboxes");
        for address in ["SAK9FZ", "OSPR01"] {
            steer::open_talk(&inboxes, address, "t1").expect("its talk opened");
        }
        let skiff = Memory::default();
        skiff
            .put_presence("ospr01", "osprey", &json!({"session": "ospr01"}))
            .expect("osprey's session kept");
        let (_far_reading, mut far_writing) = a_worker_steering(&skiff, dir.path());

        let replies = |address: &str, lines: &str| {
            Frame::Replies(Replies {
                address: address.to_owned(),
                id: "t1".to_owned(),
                from: 0,
                lines: lines.to_owned(),
            })
        };
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                present("sak9fz"),
                replies("OSPR01", "{\"posing\":true}\n"),
                replies("SAK9FZ", "{\"done\":true}\n"),
            ],
        )
        .await;

        let talk = |address: &str| steer::replies(&inboxes, address, "t1").expect("a talk");
        until_file(&talk("SAK9FZ"), "{\"done\":true}\n").await;
        assert_eq!(
            std::fs::read_to_string(talk("OSPR01")).expect("osprey's talk reads"),
            "",
            "a worker's replies in a talk of a session osprey holds aren't kept"
        );
    }

    #[tokio::test]
    async fn a_worker_following_this_machines_talks_hears_nothing_of_them() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let inboxes = dir.path().join("inboxes");
        steer::open_talk(&inboxes, "WCJQSG", "t1").expect("skiff's talk opened");
        let talk = steer::replies(&inboxes, "WCJQSG", "t1").expect("a talk");
        std::fs::write(&talk, "{\"said\":\"ours\"}\n").expect("skiff's session says something");
        let skiff = Memory::default();
        let (far_reading, mut far_writing) = a_worker_steering(&skiff, dir.path());

        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Follow {
                    talks: vec![steer::Talk {
                        address: "WCJQSG".to_owned(),
                        id: "t1".to_owned(),
                        has: 0,
                    }],
                },
            ],
        )
        .await;

        // Skiff looks at what it follows every second, so three looks pass.
        let mut heard = Vec::new();
        let mut lines = BufReader::new(far_reading).lines();
        let _ = tokio::time::timeout(3 * LOOK_EVERY, async {
            while let Ok(Some(line)) = lines.next_line().await {
                heard.push(serde_json::from_str::<Frame>(&line).expect("a frame"));
            }
        })
        .await;
        assert!(
            !heard.iter().any(|frame| matches!(frame, Frame::Replies(_))),
            "a worker hears nothing of a talk of skiff's own: {heard:?}"
        );
    }

    #[test]
    fn a_machine_dialled_as_one_is_refused_saying_hello_as_another() {
        let store = Memory::default();
        let named = OnceLock::from("kestrel".to_owned());
        let refused =
            pinned(&store, Some(&named), None, "osprey").expect_err("osprey isn't who was dialled");
        assert_eq!(
            refused.kind(),
            io::ErrorKind::PermissionDenied,
            "it is refused: {refused}"
        );
        assert!(
            store
                .link_refused("kestrel")
                .is_some_and(|why| why.contains("osprey")),
            "and why is kept under the machine dialled"
        );
        pinned(&store, Some(&named), None, "kestrel").expect("kestrel may say its own name");
    }

    #[test]
    fn a_redialled_machine_keeps_the_name_it_first_said() {
        let store = Memory::default();
        let named = OnceLock::new();
        pinned(&store, Some(&named), None, "tern").expect("the first hello is pinned");
        assert!(
            pinned(&store, Some(&named), None, "skiff").is_err(),
            "a redial saying another name is refused"
        );
        assert_eq!(
            named.get().map(String::as_str),
            Some("tern"),
            "tern stays pinned"
        );
    }

    // The name a given way in pinned lived in memory alone, so a node
    // started again knew no machine by it till a link over it came up,
    // and a machine stopped meanwhile never brings one up.
    #[test]
    fn the_first_name_a_way_in_pins_is_kept_past_the_node() {
        let store = Memory::default();
        let named = OnceLock::new();
        pinned(&store, Some(&named), Some("lent-link lent-1"), "tern")
            .expect("the first hello is pinned");
        assert_eq!(
            store.named_over("lent-link lent-1").as_deref(),
            Some("tern"),
            "kept under its way in"
        );
        assert!(
            pinned(&store, Some(&named), Some("lent-link lent-1"), "skiff").is_err(),
            "a redial saying another name is refused"
        );
        assert_eq!(
            store.named_over("lent-link lent-1").as_deref(),
            Some("tern"),
            "and keeps nothing over it"
        );
    }

    #[tokio::test]
    async fn a_machine_handing_over_with_a_file_on_its_way_is_kept_until_it_comes() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = |machine: &str| Places {
            quests: dir.path().join(machine).join("quests"),
            scratch: dir.path().join(machine).join("scratch"),
            home: dir.path().join(machine).join("home"),
            state: dir.path().join(machine).join("state"),
        };
        let (home, lent) = (places("skiff"), places("lent"));
        let quest = "QEST-20261013-4UHC5Q";
        std::fs::create_dir_all(lent.quests.join(quest)).expect("the quest made");
        std::fs::write(lent.quests.join(quest).join("README.md"), "# Shared\n")
            .expect("its README written");
        lent.ledgers()
            .hold(quest)
            .expect("its ledger held")
            .keep()
            .expect("the quest shared");
        let mut exchange = Exchange::new(lent, "lent".to_owned(), "skiff".to_owned());

        let skiff = Memory::default();
        let store = skiff.clone();
        let (skiff_end, far_reading, mut far_writing) = skiff_over(
            store,
            |connection| Connection {
                releases: true,
                ..connection
            },
            Some(home),
        );
        let mut lines = BufReader::new(far_reading).lines();

        // The lent machine offers its README and hands over at once, then
        // says a message, which skiff keeps only once it has heard all
        // before it.
        let said = recent(0, "20KSI7", 0);
        let mut frames = vec![
            Frame::Hello(realm("lent").hello()),
            Frame::Have {
                messages: Vec::new(),
                living: Some(Vec::new()),
            },
            lent_leaving(Some(in_an_hour())),
        ];
        frames.extend(
            exchange
                .look()
                .expect("the lent machine looks")
                .into_iter()
                .map(Frame::Share),
        );
        frames.push(Frame::HandedOver);
        frames.push(Frame::Message {
            id: said.clone(),
            body: json!({"id": said, "to": ["@WCJQSG"]}),
        });
        says(&mut far_writing, &frames).await;
        until(&skiff, |store| store.message(&said).is_some()).await;
        assert!(
            !skiff_end.is_finished(),
            "skiff keeps the link while the README it asked for is on its way"
        );

        says(
            &mut far_writing,
            &files_asked_for(&mut lines, &mut exchange)
                .await
                .into_iter()
                .map(Frame::Share)
                .chain([Frame::HandedOver])
                .collect::<Vec<_>>(),
        )
        .await;
        let ended = tokio::time::timeout(PATIENCE, skiff_end)
            .await
            .expect("skiff's end ends")
            .expect("skiff's end runs");
        assert_eq!(
            ended.expect("the link doesn't fail"),
            Ending::HandedOver,
            "once the README came, the lent machine may be released"
        );
    }

    /// The presence of `session`, saying nothing but its name.
    fn present(session: &str) -> Frame {
        Frame::Presence {
            session: session.to_owned(),
            body: json!({"session": session}),
            leases: None,
            held: None,
            started_by: None,
        }
    }

    /// Says each of `frames` over `writing`, as the far end of a link.
    async fn says(writing: &mut WriteHalf<DuplexStream>, frames: &[Frame]) {
        for frame in frames {
            send(&mut Counted::new(&mut *writing, 0), frame)
                .await
                .expect("the far end speaks");
        }
    }

    /// What `work` comes to, or nothing once [`PATIENCE`] has gone by on
    /// the machine's own clock. A guard against a hang where the link's
    /// clock stands still: that clock can't move while an ask after the
    /// person is out, so no wait kept on it ends while a test holds the
    /// person's answer. A thread keeps this one, let go as the work ends.
    async fn within_patience<T>(work: impl Future<Output = T>) -> Option<T> {
        let (_ended, working) = std::sync::mpsc::channel::<()>();
        let (late, guard) = oneshot::channel();
        std::thread::spawn(move || {
            if working.recv_timeout(PATIENCE) == Err(std::sync::mpsc::RecvTimeoutError::Timeout) {
                let _ = late.send(());
            }
        });
        tokio::select! {
            biased;
            done = work => Some(done),
            _ = guard => None,
        }
    }

    /// The frames the other end says over `lines`, up to and with the first
    /// `last` takes. Its wait is held to [`PATIENCE`] on the link's clock
    /// and on the machine's, whichever is the one moving.
    async fn heard_until(
        lines: &mut tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>,
        last: impl Fn(&Frame) -> bool,
    ) -> Vec<Frame> {
        let mut heard = Vec::new();
        let waited = within_patience(tokio::time::timeout(PATIENCE, async {
            while let Some(line) = lines.next_line().await.expect("the pipe reads") {
                let frame = serde_json::from_str::<Frame>(&line).expect("a frame");
                let done = last(&frame);
                heard.push(frame);
                if done {
                    return;
                }
            }
        }))
        .await;
        assert!(
            matches!(waited, Some(Ok(()))),
            "the other end never said it: {heard:?}"
        );
        heard
    }

    /// The quest above, and the one under it.
    const TOP: &str = "QEST-20261007-WCJQSG";
    const CHILD: &str = "QEST-20261115-5XF89V";

    /// `TOP` and `CHILD` under it, kept in `dir`, with `CHILD` shared and
    /// both given to the machine named, when one is.
    fn top_and_child(dir: &std::path::Path, given: Option<&str>) -> Places {
        let home = Places {
            quests: dir.join("quests"),
            scratch: dir.join("scratch"),
            home: dir.join("home"),
            state: dir.join("state"),
        };
        for (quest, readme) in [
            (TOP, "---\nparent: null\n---\n# Top\n".to_owned()),
            (CHILD, format!("---\nparent: {TOP}\n---\n# Child\n")),
        ] {
            std::fs::create_dir_all(home.quests.join(quest)).expect("the quest made");
            std::fs::write(home.quests.join(quest).join("README.md"), readme)
                .expect("its README written");
            if let Some(machine) = given {
                home.give(machine, quest).expect("given");
            }
        }
        home.offer(CHILD, &[]).expect("shared");
        home
    }

    /// skiff's end of a link sharing `home`'s quests, a worker's link when
    /// `worker`, run over a pipe; what is given back is the other end.
    fn skiff_sharing(
        home: Places,
        worker: bool,
    ) -> (
        tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>,
        WriteHalf<DuplexStream>,
    ) {
        let (near, far) = tokio::io::duplex(1 << 16);
        let (reading, writing) = tokio::io::split(near);
        let _skiff_end = tokio::spawn(async move {
            run(
                Memory::default(),
                &realm("skiff"),
                Connection {
                    worker,
                    ..connection(reading, writing)
                },
                Some(home),
                None,
            )
            .await
        });
        let (far_reading, far_writing) = tokio::io::split(far);
        (BufReader::new(far_reading).lines(), far_writing)
    }

    /// skiff's end of a link on `store`, sharing `home`'s quests at `pace`,
    /// run over a pipe; what is given back is the other end.
    fn skiff_pacing(
        store: Memory,
        home: Places,
        pace: share_pace::Pace,
    ) -> (
        tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>,
        WriteHalf<DuplexStream>,
    ) {
        skiff_pacing_with(store, home, pace, None)
    }

    /// skiff's end as [`skiff_pacing`] runs it, carrying starts as
    /// `starting` says.
    fn skiff_pacing_with(
        store: Memory,
        home: Places,
        pace: share_pace::Pace,
        starting: Option<Starting>,
    ) -> (
        tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>,
        WriteHalf<DuplexStream>,
    ) {
        let (near, far) = tokio::io::duplex(1 << 16);
        let (reading, writing) = tokio::io::split(near);
        let _skiff_end = tokio::spawn(async move {
            run_paced(
                store,
                &realm("skiff"),
                connection(reading, writing),
                (Some(home), Some(Arc::new(pace))),
                starting,
            )
            .await
        });
        let (far_reading, far_writing) = tokio::io::split(far);
        (BufReader::new(far_reading).lines(), far_writing)
    }

    /// What tern says as its link with skiff opens.
    fn tern_opens() -> [Frame; 2] {
        [
            Frame::Hello(realm("tern").hello()),
            Frame::Have {
                messages: Vec::new(),
                living: Some(Vec::new()),
            },
        ]
    }

    /// A person who says they were asked after, and answers only once the
    /// test lets them.
    struct AskedAfter {
        asked: mpsc::UnboundedSender<()>,
        answer: std::sync::mpsc::Receiver<bool>,
    }

    impl share_pace::Presence for AskedAfter {
        fn here(&mut self) -> bool {
            let _ = self.asked.send(());
            // A test gone before it answers has nothing left to judge.
            self.answer.recv().unwrap_or(true)
        }
    }

    /// A person always at the machine.
    struct There;

    impl share_pace::Presence for There {
        fn here(&mut self) -> bool {
            true
        }
    }

    // Round council-20261204T160207924-000019, and KP0L6A's review of
    // #773: a link waited on its pace inside its one loop, so its
    // messages and asks waited behind a file's debt, and behind a call
    // program slow to say whether the person is there.
    //
    // The link's clock stands still here, as in each test below that
    // holds the person's answer: it moves only while nothing is left to
    // do and no ask after the person is out, so the pace is never given
    // up on while the test holds its answer, however slow the machine.
    // A wait made while the answer is held is so guarded against a hang
    // by the machine's clock (`within_patience`).
    // It is stopped in the test's first line, since `red-first.sh` can't
    // judge a change that touches a test's attribute.
    #[tokio::test]
    async fn a_message_goes_past_a_file_whose_pace_still_asks_after_the_person() {
        tokio::time::pause();
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (asked, mut asking) = mpsc::unbounded_channel();
        let (answer, answering) = std::sync::mpsc::channel();
        let rates = share_pace::Rates {
            here: 6_000_000,
            away: None,
        };
        let person = AskedAfter {
            asked,
            answer: answering,
        };
        let pace = share_pace::Pace::new(rates, Box::new(person));
        let skiff = Memory::default();
        let (mut lines, mut far_writing) =
            skiff_pacing(skiff.clone(), top_and_child(dir.path(), None), pace);
        says(&mut far_writing, &tern_opens()).await;
        says(&mut far_writing, &[want_readme(CHILD)]).await;
        tokio::time::timeout(PATIENCE, asking.recv())
            .await
            .expect("skiff asks after the person before the file goes");

        let id = recent(0, "16V6F4", 0);
        said(&skiff, &id, "@20KSI7");
        let heard = heard_until(&mut lines, |frame| message_of(frame, &id)).await;
        assert!(
            !heard.iter().any(|frame| carries_of(frame, CHILD)),
            "the file waits on the person being asked after: {heard:?}"
        );

        answer.send(true).expect("skiff's pace waits on its answer");
        heard_until(&mut lines, |frame| carries_of(frame, CHILD)).await;
    }

    #[tokio::test]
    async fn a_message_and_an_answer_go_past_a_file_waiting_out_its_pace() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        // A byte a minute: the first file goes at once, as a send never
        // waits on its own bytes, and the next waits most of an hour for
        // the first's, which this test never sees out.
        let rates = share_pace::Rates {
            here: 1,
            away: None,
        };
        let pace = share_pace::Pace::new(rates, Box::new(There));
        let skiff = Memory::default();
        let (mut lines, mut far_writing) =
            skiff_pacing(skiff.clone(), top_and_child(dir.path(), None), pace);
        says(&mut far_writing, &tern_opens()).await;
        says(&mut far_writing, &[want_readme(CHILD)]).await;
        heard_until(&mut lines, |frame| carries_of(frame, CHILD)).await;

        // A steer keeps its place behind the share said before it, so its
        // answer says skiff heard the second ask first.
        let steer = Frame::Steer {
            ask: 7,
            address: "16V6F4".to_owned(),
            steer: json!({"text": "carry on"}),
            checked: false,
        };
        says(&mut far_writing, &[want_readme(CHILD), steer]).await;
        let answered = |frame: &Frame| matches!(frame, Frame::Started { ask: 7, .. });
        let mut heard = heard_until(&mut lines, answered).await;
        let id = recent(0, "16V6F4", 0);
        said(&skiff, &id, "@20KSI7");
        heard.extend(heard_until(&mut lines, |frame| message_of(frame, &id)).await);
        assert!(
            !heard.iter().any(|frame| carries_of(frame, CHILD)),
            "the file asked again waits out the first's bytes: {heard:?}"
        );
    }

    /// A pace whose person answers only once the test lets them, with
    /// how the test hears they were asked after, and how it answers.
    fn pace_asking_after() -> (
        share_pace::Pace,
        mpsc::UnboundedReceiver<()>,
        std::sync::mpsc::Sender<bool>,
    ) {
        let (asked, asking) = mpsc::unbounded_channel();
        let (answer, answering) = std::sync::mpsc::channel();
        let rates = share_pace::Rates {
            here: 6_000_000,
            away: None,
        };
        let person = AskedAfter {
            asked,
            answer: answering,
        };
        (
            share_pace::Pace::new(rates, Box::new(person)),
            asking,
            answer,
        )
    }

    /// Answers every ask after the person a test still makes: a pace
    /// asks again each second it is asked of, however long a test takes.
    fn answers_from_now(answer: &std::sync::mpsc::Sender<bool>) {
        for _ in 0..64 {
            answer.send(true).expect("skiff's pace still stands");
        }
    }

    // Round judge-20261204T173654299-000004: a paced end read every file
    // asked of it as it was asked and kept the bodies until the pace let
    // them go, so what it held was the other end's to choose, and what
    // went was the file as it stood minutes before.
    #[tokio::test]
    async fn a_file_asked_for_behind_one_that_waits_is_read_as_it_goes() {
        use base64::Engine as _;
        tokio::time::pause();
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (pace, mut asking, answer) = pace_asking_after();
        let home = top_and_child(dir.path(), None);
        let attachments = home.quests.join(CHILD).join("attachments");
        std::fs::create_dir_all(&attachments).expect("the quest's attachments made");
        let notes = attachments.join("notes.md");
        std::fs::write(&notes, "as first written\n").expect("the notes written");
        let (mut lines, mut far_writing) = skiff_pacing(Memory::default(), home, pace);
        says(&mut far_writing, &tern_opens()).await;
        says(&mut far_writing, &[want_readme(CHILD)]).await;
        tokio::time::timeout(PATIENCE, asking.recv())
            .await
            .expect("skiff asks after the person before the README goes");

        // The notes are asked for behind it, and a steer behind them,
        // whose answer says skiff has heard that ask.
        let want_notes = Frame::Share(Say::Want {
            quest: CHILD.to_owned(),
            file: "record/attachments/notes.md".to_owned(),
            at: Some(0),
        });
        let steer = Frame::Steer {
            ask: 7,
            address: "16V6F4".to_owned(),
            steer: json!({"text": "carry on"}),
            checked: false,
        };
        says(&mut far_writing, &[want_notes, steer]).await;
        heard_until(&mut lines, |frame| {
            matches!(frame, Frame::Started { ask: 7, .. })
        })
        .await;
        std::fs::write(&notes, "as rewritten while the README waited\n")
            .expect("the notes rewritten");
        answers_from_now(&answer);

        let of_notes = |frame: &Frame| matches!(frame, Frame::Share(Say::File { file, .. }) if file == "record/attachments/notes.md");
        let heard = heard_until(&mut lines, of_notes).await;
        let Some(Frame::Share(Say::File { body, .. })) = heard.last() else {
            panic!("the notes cross: {heard:?}");
        };
        let rewritten = base64::engine::general_purpose::STANDARD
            .encode("as rewritten while the README waited\n");
        assert_eq!(
            body.as_deref(),
            Some(rewritten.as_str()),
            "the notes go as they stood when they went, not when they were asked for"
        );
    }

    // Round judge-20261204T173654299-000004: with a file waiting on its
    // pace, what a paced end asked of the other went ahead of the shares
    // it had said before, though an ask keeps its place behind them so a
    // carried start finds them written. And KP0L6A's ruling of that day:
    // only an ask that must find them written does, so a steer sends no
    // file ahead of its pace.
    #[tokio::test]
    async fn a_carry_keeps_its_place_behind_a_file_waiting_on_its_pace_and_a_steer_goes_ahead() {
        tokio::time::pause();
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (pace, mut asking, answer) = pace_asking_after();
        let asks = starts::Asks::default();
        let there: starts::There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let starting = Starting {
            asking: Some(Asking::Kept(asks.clone(), there)),
            ..steering(dir.path())
        };
        let home = top_and_child(dir.path(), None);
        let (mut lines, mut far_writing) =
            skiff_pacing_with(Memory::default(), home, pace, Some(starting));
        // tern says it is too old to be asked to update, so that ask is
        // answered at skiff's end, once the ask made before it was taken.
        let tern = Hello {
            updates: false,
            ..realm("tern").hello()
        };
        let have = Frame::Have {
            messages: Vec::new(),
            living: Some(Vec::new()),
        };
        // And what its machine is, which skiff's, behind a node, waits on
        // before it shares a quest.
        let lasting = tern_declaring(Some(declares(false)));
        says(&mut far_writing, &[Frame::Hello(tern), have, lasting]).await;
        says(&mut far_writing, &[want_readme(CHILD)]).await;
        tokio::time::timeout(PATIENCE, asking.recv())
            .await
            .expect("skiff asks after the person before the file goes");

        let steer = steer::Steer {
            address: "20KSI7".to_owned(),
            body: serde_json::Map::new(),
            checked: false,
        };
        let mut steering = std::pin::pin!(asks.steer("tern", steer));
        // The person's answer is held, so the link's clock can't end
        // this wait: the machine's does.
        let refused = within_patience(async {
            tokio::select! {
                biased;
                reply = &mut steering => panic!("tern answered no steer: {reply:?}"),
                refused = asks.update("tern") => refused,
            }
        })
        .await
        .expect("skiff answers the update itself");
        assert!(refused.is_err(), "tern is asked no update: {refused:?}");
        let heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Steer { .. })).await;
        assert!(
            !heard.iter().any(|frame| carries_of(frame, CHILD)),
            "the steer sent the file ahead of its pace: {heard:?}"
        );

        let mut carrying = std::pin::pin!(asks.carry("tern", CHILD, "dory", true));
        let refused = within_patience(async {
            tokio::select! {
                biased;
                reply = &mut carrying => panic!("tern answered no carry: {reply:?}"),
                refused = asks.update("tern") => refused,
            }
        })
        .await
        .expect("skiff answers the update itself");
        assert!(refused.is_err(), "tern is asked no update: {refused:?}");

        // The person's answer is still held, so no pace has let the
        // file go: it is the carry that sends it.
        let heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Carry { .. })).await;
        assert!(
            heard.iter().any(|frame| carries_of(frame, CHILD)),
            "the carry went ahead of the file said before it: {heard:?}"
        );
        answers_from_now(&answer);
    }

    // Round judge-20261204T173654299-000004: nothing failed if a machine
    // about to leave said it had handed over while a file asked of it
    // still waited on the pace, nor showed that a later keep says it once
    // the file has gone.
    #[tokio::test(start_paused = true)]
    async fn a_leaving_machine_hands_over_only_once_a_file_waiting_on_its_pace_has_gone() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        // A byte a minute: the README goes at once, and asked for again it
        // waits most of an hour for the first's bytes.
        let rates = share_pace::Rates {
            here: 1,
            away: None,
        };
        let pace = share_pace::Pace::new(rates, Box::new(There));
        // skiff leaves now with nothing running there, so each keep would
        // say it has handed over.
        let leaving = crate::declared::Declared {
            leaves_at: Some(jiff::Timestamp::now()),
            ..declares(false)
        };
        std::fs::write(
            dir.path().join("declared.json"),
            serde_json::to_vec(&leaving).expect("a declaration"),
        )
        .expect("what skiff declares is written");
        let home = top_and_child(dir.path(), None);
        let starting = Some(steering(dir.path()));
        let (mut lines, mut far_writing) =
            skiff_pacing_with(Memory::default(), home, pace, starting);
        let tern = Hello {
            releases: true,
            ..realm("tern").hello()
        };
        let have = Frame::Have {
            messages: Vec::new(),
            living: Some(Vec::new()),
        };
        // skiff leaves, so it is a worker, and hands over to an end that
        // has declared itself none.
        let mut lasting = tern_undeclared();
        lasting.declared = Some(declares(false));
        let lasting = Frame::Machine(Box::new(lasting));
        says(
            &mut far_writing,
            &[Frame::Hello(tern), have, lasting, want_readme(CHILD)],
        )
        .await;
        heard_until(&mut lines, |frame| carries_of(frame, CHILD)).await;
        // Asked for again, with a steer behind the ask, whose answer says
        // skiff has heard it.
        let steer = Frame::Steer {
            ask: 7,
            address: "16V6F4".to_owned(),
            steer: json!({"text": "carry on"}),
            checked: false,
        };
        says(&mut far_writing, &[want_readme(CHILD), steer]).await;
        heard_until(&mut lines, |frame| {
            matches!(frame, Frame::Started { ask: 7, .. })
        })
        .await;

        // A keep comes with the file still waiting, saying skiff's machine.
        tokio::time::advance(KEEP_EVERY).await;
        let mut heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
        // Then the file's wait goes by, and the keeps in it. This waits on
        // what skiff says and names no time: the clock, which stands
        // still, moves to what skiff waits on next whenever nothing else
        // is left to do, and when the file's wait began turns on which of
        // the ask and the steer skiff's loop took first. The guard is
        // against a hang, kept by a thread since that clock stands still.
        let (late, mut guard) = oneshot::channel();
        std::thread::spawn(move || {
            std::thread::sleep(PATIENCE);
            let _ = late.send(());
        });
        let handed = |frame: &Frame| matches!(frame, Frame::HandedOver);
        while !heard.iter().any(handed) {
            let line = tokio::select! {
                line = lines.next_line() => line.expect("the pipe reads"),
                _ = &mut guard => None,
            };
            let Some(line) = line else {
                panic!("skiff never said it had handed over: {heard:?}");
            };
            heard.push(serde_json::from_str::<Frame>(&line).expect("a frame"));
        }
        assert!(
            heard
                .iter()
                .take_while(|frame| !handed(frame))
                .any(|frame| carries_of(frame, CHILD)),
            "skiff said it had handed over with a file asked of it still waiting: {heard:?}"
        );
    }

    /// tern as it measures itself, ready, declaring nothing of itself.
    fn tern_undeclared() -> Machine {
        let mut tern = facts::measure("tern", &facts::Sources::nowhere());
        tern.state = Readiness::Ready;
        tern
    }

    /// A declaration of no reach, outliving nothing and tainted by nothing,
    /// which makes its machine a worker when it `costs_money`.
    fn declares(costs_money: bool) -> crate::declared::Declared {
        serde_json::from_value(json!({
            "reach": [], "outlives": [], "costs_money": costs_money, "taints": []
        }))
        .expect("a declaration")
    }

    /// Asks for `quest`'s README from its start.
    fn want_readme(quest: &str) -> Frame {
        Frame::Share(Say::Want {
            quest: quest.to_owned(),
            file: "record/README.md".to_owned(),
            at: Some(0),
        })
    }

    /// Whether `frame` carries a file of `quest`.
    fn carries_of(frame: &Frame, quest: &str) -> bool {
        matches!(frame, Frame::Share(Say::File { quest: of, .. }) if of == quest)
    }

    /// Whether `frame` names `quest` among those shared.
    fn names(frame: &Frame, quest: &str) -> bool {
        matches!(frame, Frame::Share(Say::Shares { quests, .. })
            if quests.iter().any(|named| named == quest))
    }

    /// Whether `frame` carries the parent or names it as shared.
    fn of_the_parent(frame: &Frame) -> bool {
        carries_of(frame, TOP) || names(frame, TOP)
    }

    /// What skiff sends over `lines`, up to the child's carries, once
    /// the far end has said `opening` and asked for both READMEs.
    async fn sent_once_both_asked(
        lines: &mut tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>,
        far_writing: &mut WriteHalf<DuplexStream>,
        opening: Vec<Frame>,
    ) -> Vec<Frame> {
        let mut said = opening;
        said.extend([want_readme(TOP), want_readme(CHILD)]);
        says(far_writing, &said).await;
        heard_until(lines, |frame| carries_of(frame, CHILD)).await
    }

    #[tokio::test]
    async fn a_parent_reaches_the_other_end_only_once_its_machine_declares_no_worker() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut lines, mut far_writing) = skiff_sharing(top_and_child(dir.path(), None), false);
        let shares = |frame: &Frame| matches!(frame, Frame::Share(Say::Shares { .. }));
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
            ],
        )
        .await;
        let first = heard_until(&mut lines, shares).await;
        assert!(
            first
                .last()
                .is_some_and(|frame| names(frame, CHILD) && !names(frame, TOP)),
            "before tern says what it is, skiff shares the quest, never its parent: {first:?}"
        );

        let mut tern = tern_undeclared();
        let asks = [want_readme(TOP), want_readme(CHILD)];
        let child_sent = |frame: &Frame| carries_of(frame, CHILD);
        says(&mut far_writing, &[Frame::Machine(Box::new(tern.clone()))]).await;
        says(&mut far_writing, &asks).await;
        let sent = heard_until(&mut lines, child_sent).await;
        assert!(
            !sent.iter().any(of_the_parent),
            "tern declares nothing of itself, as a restarting node does, so it is sent \
             nothing of the parent: {sent:?}"
        );

        // The parent asked for last, nothing asked is still to come once
        // it is heard.
        tern.declared = Some(declares(false));
        says(&mut far_writing, &[Frame::Machine(Box::new(tern.clone()))]).await;
        says(&mut far_writing, &[want_readme(CHILD), want_readme(TOP)]).await;
        heard_until(&mut lines, |frame| carries_of(frame, TOP)).await;

        tern.declared = Some(declares(true));
        says(&mut far_writing, &[Frame::Machine(Box::new(tern))]).await;
        says(&mut far_writing, &asks).await;
        let sent = heard_until(&mut lines, child_sent).await;
        assert!(
            !sent.iter().any(|frame| carries_of(frame, TOP)),
            "once tern says it costs money, it is sent nothing of the parent: {sent:?}"
        );
    }

    #[tokio::test]
    async fn a_worker_is_never_sent_a_parent_whatever_its_machine_says() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let home = top_and_child(dir.path(), Some("tern"));
        let (mut lines, mut far_writing) = skiff_sharing(home, true);
        let mut tern = tern_undeclared();
        tern.declared = Some(declares(false));
        let sent = sent_once_both_asked(
            &mut lines,
            &mut far_writing,
            vec![
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                Frame::Machine(Box::new(tern)),
            ],
        )
        .await;
        assert!(
            !sent.iter().any(of_the_parent),
            "tern, a worker, declares itself no worker, and still hears nothing of the \
             parent, though it was given it: {sent:?}"
        );
    }

    #[tokio::test]
    async fn an_end_that_takes_no_facts_is_never_sent_a_parent() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut lines, mut far_writing) = skiff_sharing(top_and_child(dir.path(), None), false);
        let sent = sent_once_both_asked(
            &mut lines,
            &mut far_writing,
            vec![
                Frame::Hello(Hello {
                    facts: false,
                    ..realm("tern").hello()
                }),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
            ],
        )
        .await;
        assert!(
            !sent.iter().any(of_the_parent),
            "tern takes no facts, so it can't say it is no worker, and hears nothing of \
             the parent: {sent:?}"
        );
    }

    /// What the end of a node's own link is given on a machine that
    /// declares what `declared` says, kept in `dir`.
    fn starting_declaring(dir: &std::path::Path, declared: &crate::declared::Declared) -> Starting {
        std::fs::create_dir_all(dir).expect("its folder");
        let said = dir.join("declared.json");
        std::fs::write(&said, serde_json::to_vec(declared).expect("a declaration"))
            .expect("what it declares is written");
        starting_in(dir)
    }

    /// What the end of a node's own link is given on a machine kept in
    /// `dir`, which declares what the file there says, or nothing where
    /// none was written, as a machine with no declaration does.
    fn starting_in(dir: &std::path::Path) -> Starting {
        std::fs::create_dir_all(dir).expect("its folder");
        let said = dir.join("declared.json");
        Starting {
            node: dir.join("node.sock"),
            held: dir.join("held"),
            asking: None,
            steers: dir.join("steer"),
            parked: dir.join("parked"),
            health: None,
            sources: Some(facts::Sources::declaring(said)),
            measure: None,
            lender: None,
            gates: None,
            relays: false,
        }
    }

    /// skiff's end of a link sharing `home`'s quests, carrying starts as
    /// `starting` says, run over a pipe; what is given back is the other
    /// end.
    fn skiff_starting(
        starting: Starting,
        home: Places,
    ) -> (
        tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>,
        WriteHalf<DuplexStream>,
    ) {
        let (lines, far_writing, _skiff_end) = skiff_ending(starting, home);
        (lines, far_writing)
    }

    /// The other end of a link skiff runs over a pipe, and how skiff's
    /// end of it comes to its end.
    type SkiffEnding = (
        FarLines,
        WriteHalf<DuplexStream>,
        tokio::task::JoinHandle<io::Result<Ending>>,
    );

    /// skiff's end as [`skiff_starting`] runs it, given back with how it
    /// comes to its end.
    fn skiff_ending(starting: Starting, home: Places) -> SkiffEnding {
        let (near, far) = tokio::io::duplex(1 << 16);
        let (reading, writing) = tokio::io::split(near);
        let skiff_end = tokio::spawn(async move {
            let skiff = connection(reading, writing);
            run(
                Memory::default(),
                &realm("skiff"),
                skiff,
                Some(home),
                Some(starting),
            )
            .await
        });
        let (far_reading, far_writing) = tokio::io::split(far);
        (BufReader::new(far_reading).lines(), far_writing, skiff_end)
    }

    /// skiff's end as [`skiff_declaring`] runs it, never given the child,
    /// with how it comes to its end.
    fn skiff_declaring_to_its_end(
        dir: &std::path::Path,
        declared: &crate::declared::Declared,
    ) -> SkiffEnding {
        skiff_ending(starting_declaring(dir, declared), top_and_child(dir, None))
    }

    /// skiff's end as [`skiff_starting`] runs it, its node's own end on a
    /// machine that declares what `declared` says in `dir`, sharing the
    /// child kept there, which is given to tern when `given`.
    fn skiff_declaring(
        dir: &std::path::Path,
        declared: &crate::declared::Declared,
        given: bool,
    ) -> (
        tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>,
        WriteHalf<DuplexStream>,
    ) {
        let home = top_and_child(dir, given.then_some("tern"));
        skiff_starting(starting_declaring(dir, declared), home)
    }

    /// The shares the other end says over `lines` once the far end has
    /// said `said`, a look has gone by on the link's clock, which the
    /// test holds, and the far end has asked for the child's README: all
    /// it says up to its answer to a steer numbered `ask`, which is said
    /// after that ask and keeps its place behind whatever answers it. The
    /// answer shows the link stands, so nothing heard is nothing said.
    async fn shares_once_said(
        lines: &mut tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>,
        far_writing: &mut WriteHalf<DuplexStream>,
        said: Vec<Frame>,
        ask: u64,
    ) -> Vec<Frame> {
        shares_by(lines, far_writing, said, vec![want_readme(CHILD)], ask).await
    }

    /// The shares the other end says as [`shares_once_said`] gives them,
    /// with nothing asked of a quest: what it says of quests unasked, to
    /// an end that has said nothing of one.
    async fn shares_unasked(
        lines: &mut tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>,
        far_writing: &mut WriteHalf<DuplexStream>,
        said: Vec<Frame>,
        ask: u64,
    ) -> Vec<Frame> {
        shares_by(lines, far_writing, said, Vec::new(), ask).await
    }

    /// The shares the other end says as [`shares_once_said`] gives them,
    /// the far end saying `asked` of a quest where that asks for the
    /// child's README.
    async fn shares_by(
        lines: &mut tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>,
        far_writing: &mut WriteHalf<DuplexStream>,
        said: Vec<Frame>,
        mut asked: Vec<Frame>,
        ask: u64,
    ) -> Vec<Frame> {
        says(far_writing, &said).await;
        tokio::time::sleep(LOOK_EVERY + Duration::from_millis(1)).await;
        let steer = Frame::Steer {
            ask,
            address: "16V6F4".to_owned(),
            steer: json!({"text": "carry on"}),
            checked: false,
        };
        // A steer is no word of a quest, so an end may hear it ahead of
        // a share said before it. What the far end has keeps its place
        // and holds what is said after it, so said between them the
        // steer's answer still follows whatever answers the share.
        asked.push(Frame::Have {
            messages: Vec::new(),
            living: Some(Vec::new()),
        });
        asked.push(steer);
        says(far_writing, &asked).await;
        let answered =
            |frame: &Frame| matches!(frame, Frame::Started { ask: of, .. } if *of == ask);
        let heard = heard_until(lines, answered).await;
        assert!(
            heard.last().is_some_and(answered),
            "the link stands, and answers a steer: {heard:?}"
        );
        let share = |frame: &Frame| matches!(frame, Frame::Share(_));
        heard.into_iter().filter(share).collect()
    }

    /// Whether the other end ends the link over `lines` to begin again:
    /// its end, `ended`, came to [`Ending::Left`], as one that failed or
    /// panicked doesn't, though the pipe closes alike.
    async fn link_ended(
        lines: &mut tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>,
        ended: tokio::task::JoinHandle<io::Result<Ending>>,
    ) -> bool {
        let reading = async { while let Ok(Some(_)) = lines.next_line().await {} };
        let waited = within_patience(tokio::time::timeout(PATIENCE, reading)).await;
        matches!(waited, Some(Ok(()))) && matches!(ended.await, Ok(Ok(Ending::Left)))
    }

    /// tern's machine as its node answers that it declares nothing.
    fn tern_declaring_nothing() -> Frame {
        let mut tern = tern_undeclared();
        tern.declares_nothing = true;
        Frame::Machine(Box::new(tern))
    }

    /// tern's machine declaring what `declared` says, or nothing through
    /// a silence, as it says it.
    fn tern_declaring(declared: Option<crate::declared::Declared>) -> Frame {
        let mut tern = tern_undeclared();
        tern.declared = declared;
        Frame::Machine(Box::new(tern))
    }

    /// tern's opening words, short of what its machine is, from an end
    /// that takes facts or doesn't.
    fn tern_opens_taking(facts: bool) -> Vec<Frame> {
        vec![
            Frame::Hello(Hello {
                facts,
                ..realm("tern").hello()
            }),
            Frame::Have {
                messages: Vec::new(),
                living: Some(Vec::new()),
            },
        ]
    }

    /// tern's opening words, and its machine declaring what `declared`
    /// says, or nothing through a silence.
    fn tern_opening(declared: Option<crate::declared::Declared>) -> Vec<Frame> {
        let mut opening = tern_opens_taking(true);
        opening.push(tern_declaring(declared));
        opening
    }

    /// Whether any of `shared` names the child as shared or carries a
    /// file of it.
    fn of_the_child(shared: &[Frame]) -> bool {
        shared
            .iter()
            .any(|frame| names(frame, CHILD) || carries_of(frame, CHILD))
    }

    // A room dials other rooms, and each served the others every quest
    // it held, so a quest given to one room spread to all of them. A
    // room's home is the one end that says it is no worker.
    #[tokio::test(start_paused = true)]
    async fn a_worker_shares_quests_only_with_an_end_that_declares_no_worker() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (rooms, home) = (dir.path().join("rooms"), dir.path().join("home"));
        let (mut lines, mut far) = skiff_declaring(&rooms, &declares(true), false);
        let another = tern_opening(Some(declares(true)));
        let shared = shares_once_said(&mut lines, &mut far, another, 1).await;
        assert!(
            shared.is_empty(),
            "tern declares a worker, as skiff does, so no quest crosses: {shared:?}"
        );

        let (mut lines, mut far) = skiff_declaring(&home, &declares(true), false);
        let lasting = tern_opening(Some(declares(false)));
        let shared = shares_once_said(&mut lines, &mut far, lasting, 1).await;
        assert!(
            shared.iter().any(|frame| names(frame, CHILD))
                && shared.iter().any(|frame| carries_of(frame, CHILD)),
            "tern declares itself no worker, as skiff's home does, so skiff shares with it \
             and answers what it asks: {shared:?}"
        );
        let silent = vec![tern_declaring(None)];
        let shared = shares_once_said(&mut lines, &mut far, silent, 2).await;
        assert!(
            shared.iter().any(|frame| carries_of(frame, CHILD)),
            "tern's node is silent a while, as one restarting is, and what it declared \
             stands, so skiff still answers it: {shared:?}"
        );
    }

    // A worker that went on with a link whose other end stopped being
    // its home would leave asks unanswered on both ends, which are never
    // asked again, so the link ends and is made again clean.
    #[tokio::test(start_paused = true)]
    async fn a_worker_ends_a_link_with_an_end_that_no_longer_declares_itself_no_worker() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        for (case, turned, why) in [
            (
                "worker",
                tern_declaring(Some(declares(true))),
                "tern says it is a worker now",
            ),
            (
                "nothing",
                tern_declaring_nothing(),
                "tern's node answers that it declares nothing now",
            ),
        ] {
            let (mut lines, mut far, ended) =
                skiff_declaring_to_its_end(&dir.path().join(case), &declares(true));
            says(&mut far, &tern_opening(Some(declares(false)))).await;
            heard_until(&mut lines, |frame| names(frame, CHILD)).await;
            says(&mut far, &[turned]).await;
            assert!(
                link_ended(&mut lines, ended).await,
                "{why}, so skiff, a worker, ends the link it shared quests over"
            );
        }
    }

    // What a worker's home declared stands through its node's silence
    // for ten minutes and goes after, and a worker that went on sharing
    // with it would share with whatever stands there now.
    #[tokio::test(start_paused = true)]
    async fn a_worker_ends_a_link_once_what_its_home_declared_has_lapsed() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut lines, mut far, ended) = skiff_declaring_to_its_end(dir.path(), &declares(true));
        says(&mut far, &tern_opening(Some(declares(false)))).await;
        heard_until(&mut lines, |frame| names(frame, CHILD)).await;
        tokio::time::advance(declared_heard::KEPT_FOR + Duration::from_secs(1)).await;
        says(&mut far, &[tern_declaring(None)]).await;
        assert!(
            link_ended(&mut lines, ended).await,
            "tern has declared nothing for over ten minutes, so what it declared is gone, \
             and skiff, a worker, ends the link it shared quests over"
        );
    }

    // A home with no declaration written says its node declares nothing.
    // Its rooms shared no quest with it and never handed over, so they
    // left with their files unsent. The end that said in its hello that
    // it releases a machine made it, and a worker shares with that end
    // whatever it declares; no other end is known so.
    #[tokio::test(start_paused = true)]
    async fn a_worker_shares_with_the_end_that_made_it_though_it_declares_nothing() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let opening = |releases: bool| {
            let tern = Hello {
                releases,
                ..realm("tern").hello()
            };
            let have = Frame::Have {
                messages: Vec::new(),
                living: Some(Vec::new()),
            };
            vec![Frame::Hello(tern), have, tern_declaring_nothing()]
        };
        let (another, maker) = (dir.path().join("another"), dir.path().join("maker"));
        let (mut lines, mut far) = skiff_declaring(&another, &declares(true), false);
        let shared = shares_once_said(&mut lines, &mut far, opening(false), 1).await;
        assert!(
            shared.is_empty(),
            "tern declares nothing and never made skiff, a worker: {shared:?}"
        );

        let (mut lines, mut far) = skiff_declaring(&maker, &declares(true), false);
        let shared = shares_once_said(&mut lines, &mut far, opening(true), 1).await;
        assert!(
            shared.iter().any(|frame| names(frame, CHILD))
                && shared.iter().any(|frame| carries_of(frame, CHILD)),
            "tern made skiff, by its hello, so skiff shares with it though it declares \
             nothing: {shared:?}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_worker_shares_no_quest_before_the_other_end_says_what_it_is() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (unsaid, never) = (dir.path().join("unsaid"), dir.path().join("never"));
        let (mut lines, mut far, ended) = skiff_declaring_to_its_end(&unsaid, &declares(true));
        let shared = shares_once_said(&mut lines, &mut far, tern_opens_taking(true), 1).await;
        assert!(
            shared.is_empty(),
            "tern has yet to say what it is, and skiff is a worker: {shared:?}"
        );
        // What tern asked meanwhile was let go, and nothing asks it again.
        says(&mut far, &[tern_declaring(Some(declares(false)))]).await;
        assert!(
            link_ended(&mut lines, ended).await,
            "tern says it is no worker, so the link ends to begin again with all said anew"
        );

        let (mut lines, mut far) = skiff_declaring(&never, &declares(true), false);
        let shared = shares_once_said(&mut lines, &mut far, tern_opens_taking(false), 1).await;
        assert!(
            shared.is_empty(),
            "tern takes no facts, so it can never say it is no worker: {shared:?}"
        );
        let all_the_same = vec![tern_declaring(Some(declares(false)))];
        let shared = shares_once_said(&mut lines, &mut far, all_the_same, 2).await;
        assert!(
            shared.is_empty(),
            "an end that takes no facts is taken for no more than its hello said: {shared:?}"
        );
    }

    // A room that dialled its home was served as any machine of the
    // person's is, so it took every quest the home shares, the ones given
    // to other rooms among them.
    #[tokio::test(start_paused = true)]
    async fn a_lasting_machine_serves_an_end_not_declared_no_worker_only_what_it_was_given() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        // An end that has yet to declare itself is served as a worker
        // from its first word of a quest, here its ask, so what skiff
        // says of its own accord comes a look after that.
        for (case, declared) in [("worker", Some(declares(true))), ("silent", None)] {
            let kept = dir.path().join(case);
            let (mut lines, mut far) = skiff_declaring(&kept, &declares(false), false);
            let opening = tern_opening(declared.clone());
            let mut shared = shares_once_said(&mut lines, &mut far, opening, 1).await;
            shared.extend(shares_once_said(&mut lines, &mut far, Vec::new(), 2).await);
            assert!(
                !of_the_child(&shared),
                "tern ({case}) hasn't declared itself no worker, and wasn't given the child: \
                 {shared:?}"
            );

            let kept = dir.path().join(format!("{case}-given"));
            let (mut lines, mut far) = skiff_declaring(&kept, &declares(false), true);
            let opening = tern_opening(declared);
            let mut shared = shares_once_said(&mut lines, &mut far, opening, 1).await;
            shared.extend(shares_once_said(&mut lines, &mut far, Vec::new(), 2).await);
            assert!(
                shared.iter().any(|frame| names(frame, CHILD))
                    && shared.iter().any(|frame| carries_of(frame, CHILD)),
                "tern ({case}) was given the child, so skiff serves it that: {shared:?}"
            );
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_lasting_machine_shares_once_the_other_end_has_said_its_machine() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (unsaid, peer) = (dir.path().join("unsaid"), dir.path().join("peer"));
        let (mut lines, mut far, ended) = skiff_declaring_to_its_end(&unsaid, &declares(false));
        let shared = shares_once_said(&mut lines, &mut far, tern_opens_taking(true), 1).await;
        assert!(
            shared.is_empty(),
            "tern may yet say it is a worker, so nothing is said before it says: {shared:?}"
        );
        // An older end says a share before its machine: what it asked
        // was let go, so the link begins again to hear it.
        says(&mut far, &[tern_declaring(Some(declares(false)))]).await;
        assert!(
            link_ended(&mut lines, ended).await,
            "tern says it is no worker, so the link ends to begin again with all said anew"
        );

        let (mut lines, mut far, ended) = skiff_declaring_to_its_end(&peer, &declares(false));
        let lasting = tern_opening(Some(declares(false)));
        let shared = shares_once_said(&mut lines, &mut far, lasting, 1).await;
        assert!(
            of_the_child(&shared),
            "tern declares itself no worker, so skiff shares all it shares: {shared:?}"
        );
        says(&mut far, &[tern_declaring(Some(declares(true)))]).await;
        assert!(
            link_ended(&mut lines, ended).await,
            "tern says it is a worker now, so the link ends to begin again with it served \
             as one"
        );

        // What a lasting machine shares with an older end is unmoved.
        let older = dir.path().join("older");
        let (mut lines, mut far) = skiff_declaring(&older, &declares(false), false);
        let shared = shares_once_said(&mut lines, &mut far, tern_opens_taking(false), 1).await;
        assert!(
            of_the_child(&shared),
            "tern takes no facts, so it is shared with as it was: {shared:?}"
        );
    }

    // A link another machine dialled asks its node what the machine
    // declares, and a node restarting, or slow, doesn't answer. Such an
    // end is the one a room runs for every room that dials it, and the
    // one a lasting machine runs for its like. Taken for lasting, it
    // would serve a room all that was given under that room's name;
    // speaking of quests at once, it would be served as a worker by its
    // like, which takes nothing it says. So it says nothing of a quest
    // for a keep, and is taken for a worker after it.
    #[tokio::test(start_paused = true)]
    async fn an_end_whose_node_has_yet_to_answer_waits_a_keep_and_is_then_taken_for_a_worker() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let unanswered = |kept: &std::path::Path| Starting {
            sources: None,
            ..starting_declaring(kept, &declares(false))
        };
        let rooms = dir.path().join("rooms");
        let given = top_and_child(&rooms, Some("tern"));
        let (mut lines, mut far) = skiff_starting(unanswered(&rooms), given);
        let another = tern_opening(Some(declares(true)));
        let shared = shares_unasked(&mut lines, &mut far, another, 1).await;
        assert!(
            shared.is_empty(),
            "skiff's node hasn't said what it declares, so nothing is said yet: {shared:?}"
        );
        tokio::time::advance(KEEP_EVERY).await;
        let shared = shares_once_said(&mut lines, &mut far, Vec::new(), 2).await;
        assert!(
            shared.is_empty(),
            "a keep on skiff is taken for a worker, and tern is one, so it isn't served \
             even the child given under its name, as a lasting machine serves it: {shared:?}"
        );

        let home = dir.path().join("home");
        let (mut lines, mut far) = skiff_starting(unanswered(&home), top_and_child(&home, None));
        let lasting = tern_opening(Some(declares(false)));
        let shared = shares_unasked(&mut lines, &mut far, lasting, 1).await;
        assert!(
            shared.is_empty(),
            "skiff's node may yet answer, so nothing is said within its first keep: {shared:?}"
        );
        tokio::time::advance(KEEP_EVERY).await;
        // Nothing is asked of it, so only the keep ends its wait.
        let shared = shares_unasked(&mut lines, &mut far, Vec::new(), 2).await;
        assert!(
            shared.iter().any(|frame| names(frame, CHILD)),
            "a keep on skiff shares as a worker does with tern, which declares itself no \
             worker, as a worker's home does: {shared:?}"
        );

        // An end on a build before this rule speaks of its quests as the
        // link opens. Let go, that word ended the link at the keep, and
        // at each keep after while the node stayed silent.
        let spoken = dir.path().join("spoken");
        let (mut lines, mut far, ended) =
            skiff_ending(unanswered(&spoken), top_and_child(&spoken, None));
        let lasting = tern_opening(Some(declares(false)));
        let shared = shares_once_said(&mut lines, &mut far, lasting, 1).await;
        assert!(
            of_the_child(&shared),
            "tern, no worker, asks for a file within skiff's first keep, so skiff waits \
             on its node no longer and shares as a worker does with its home: {shared:?}"
        );
        tokio::time::advance(KEEP_EVERY).await;
        // A steer answered past the keep shows the link stands.
        shares_unasked(&mut lines, &mut far, Vec::new(), 2).await;
        assert!(
            !ended.is_finished(),
            "nothing tern said was let go, so the keep ends no link"
        );
    }

    // A machine of the person's own whose node is slow as a link opens
    // says its machine with nothing declared. Served as a worker at once,
    // it was given nothing, nothing it said was taken, and the link ended
    // the minute its node answered. So it is waited on, and the link
    // that waited carries on once it declares itself; one that speaks of
    // a quest still undeclared is served as a worker from that word.
    #[tokio::test(start_paused = true)]
    async fn a_lasting_machine_waits_on_an_end_whose_node_has_yet_to_answer() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (waited, spoke) = (dir.path().join("waited"), dir.path().join("spoke"));
        let (mut lines, mut far) = skiff_declaring(&waited, &declares(false), false);
        let shared = shares_unasked(&mut lines, &mut far, tern_opening(None), 1).await;
        assert!(
            shared.is_empty(),
            "tern has yet to declare itself and said nothing of a quest, so skiff waits on \
             it: {shared:?}"
        );
        let answers = vec![tern_declaring(Some(declares(false)))];
        let shared = shares_once_said(&mut lines, &mut far, answers, 2).await;
        assert!(
            of_the_child(&shared),
            "tern's node answers that it is no worker, and the link that waited on it \
             stands and shares all skiff shares: {shared:?}"
        );

        let given = top_and_child(&spoke, Some("tern"));
        let (mut lines, mut far, ended) =
            skiff_ending(starting_declaring(&spoke, &declares(false)), given);
        let shared = shares_once_said(&mut lines, &mut far, tern_opening(None), 1).await;
        assert!(
            shared.iter().any(|frame| carries_of(frame, CHILD)),
            "tern asks for a file still undeclared, so it is served as a worker from that \
             word, which is answered with what it was given: {shared:?}"
        );
        says(&mut far, &[tern_declaring(Some(declares(false)))]).await;
        assert!(
            link_ended(&mut lines, ended).await,
            "tern, served as a worker, declares itself none, so the link ends to begin \
             again with it shared with as the person's own"
        );

        // A room its maker reached is a worker by that way in, and a new
        // room's node is slow to answer as its first link opens: seats on
        // one read "not-shared within 30 s" on 4 December. Waited on, it
        // would be given nothing for a keep.
        let reached = dir.path().join("reached");
        let given = top_and_child(&reached, Some("tern"));
        let starting = starting_declaring(&reached, &declares(false));
        let (near, far) = tokio::io::duplex(1 << 16);
        let (reading, writing) = tokio::io::split(near);
        let _skiff_end = tokio::spawn(async move {
            let to_a_worker = Connection {
                worker: true,
                ..connection(reading, writing)
            };
            let skiff = realm("skiff");
            run(
                Memory::default(),
                &skiff,
                to_a_worker,
                Some(given),
                Some(starting),
            )
            .await
        });
        let (far_reading, mut far) = tokio::io::split(far);
        let mut lines = BufReader::new(far_reading).lines();
        let shared = shares_unasked(&mut lines, &mut far, tern_opening(None), 1).await;
        assert!(
            shared.iter().any(|frame| names(frame, CHILD)),
            "tern is a worker by its way in, so skiff waits on nothing it declares and \
             says the child given to it at its first look: {shared:?}"
        );
    }

    // Council 000039, where a worker's begun quest met this rule: an end
    // served as a worker only for speaking of a quest undeclared, as a
    // machine of the person's own whose node is slow is, had each quest
    // it named that this machine didn't know taken up as one a worker
    // began, and marked so for good, though the link ends the minute its
    // node answers.
    #[tokio::test(start_paused = true)]
    async fn an_end_served_as_a_worker_for_speaking_undeclared_begins_no_quest() {
        const NEW: &str = "QEST-20261205-BEGUN1";
        let names_new = || {
            Frame::Share(Say::Shares {
                quests: vec![NEW.to_owned()],
                scratch: BTreeMap::new(),
                clones: BTreeMap::new(),
                ended: BTreeSet::new(),
                above: BTreeSet::new(),
            })
        };
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (undeclared, declared) = (dir.path().join("undeclared"), dir.path().join("declared"));
        let home = top_and_child(&undeclared, None);
        let starting = starting_declaring(&undeclared, &declares(false));
        let (mut lines, mut far, _ended) = skiff_ending(starting, home.clone());
        let mut said = tern_opening(None);
        said.push(names_new());
        shares_unasked(&mut lines, &mut far, said, 1).await;
        assert!(
            !home.ledgers().shares(NEW),
            "tern, undeclared, names a quest skiff doesn't know, and skiff takes up none \
             as one a worker began on the word of an end that never said it is one"
        );

        let home = top_and_child(&declared, None);
        let starting = starting_declaring(&declared, &declares(false));
        let (mut lines, mut far, _ended) = skiff_ending(starting, home.clone());
        let mut said = tern_opening(Some(declares(true)));
        said.push(names_new());
        shares_unasked(&mut lines, &mut far, said, 1).await;
        assert!(
            home.ledgers().shares(NEW),
            "tern, which declares itself a worker, names the same, and skiff takes it up \
             as one tern began"
        );
    }

    // A room whose declaration reads as nothing for one keep says so. A
    // lasting machine that took that at its word ended the link, and
    // shared with the room as the person's own on the next.
    #[tokio::test(start_paused = true)]
    async fn a_lasting_machine_serves_a_worker_as_one_though_it_comes_to_declare_nothing() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut lines, mut far) = skiff_declaring(dir.path(), &declares(false), false);
        let worker = tern_opening(Some(declares(true)));
        let shared = shares_once_said(&mut lines, &mut far, worker, 1).await;
        assert!(
            !of_the_child(&shared),
            "tern is a worker never given the child: {shared:?}"
        );
        let nothing = vec![tern_declaring_nothing()];
        let shared = shares_once_said(&mut lines, &mut far, nothing, 2).await;
        assert!(
            !of_the_child(&shared),
            "tern's declaration reads as nothing now, and it was a worker, so the link \
             stands and it is served as one still: {shared:?}"
        );
    }

    // A declaration that can't be read reads as none, and a room taken
    // for a lasting machine on one bad read would share with every room.
    #[tokio::test(start_paused = true)]
    async fn a_worker_whose_declaration_reads_as_nothing_stays_a_worker() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let declared = Arc::new(std::sync::Mutex::new(Some(declares(true))));
        let measured = Arc::clone(&declared);
        let measure: starts::Measure = Arc::new(move || {
            let mut skiff = facts::measure("skiff", &facts::Sources::nowhere());
            skiff.declared = measured.lock().expect("what skiff declares").clone();
            skiff
        });
        let starting = Starting {
            measure: Some(measure),
            ..starting_declaring(dir.path(), &declares(true))
        };
        let (mut lines, mut far) = skiff_starting(starting, top_and_child(dir.path(), None));
        let another = tern_opening(Some(declares(true)));
        let shared = shares_once_said(&mut lines, &mut far, another, 1).await;
        assert!(
            shared.is_empty(),
            "skiff and tern are both workers: {shared:?}"
        );

        *declared.lock().expect("what skiff declares") = None;
        tokio::time::advance(KEEP_EVERY).await;
        let nothing =
            |frame: &Frame| matches!(frame, Frame::Machine(said) if said.declares_nothing);
        heard_until(&mut lines, nothing).await;
        // tern's first ask was let go, so a skiff taken for lasting now
        // would end the link to hear it again, and no steer be answered.
        let shared = shares_once_said(&mut lines, &mut far, Vec::new(), 2).await;
        assert!(
            shared.is_empty(),
            "skiff's declaration reads as nothing now, and it was a worker: {shared:?}"
        );
    }

    /// Links skiff, declaring what `skiff` says and sharing the child,
    /// which it gave kestrel when `given`, with a kestrel that declares
    /// itself a worker and holds no quest, both under `places`, and gives
    /// where kestrel would keep the child. A skiff that declares nothing
    /// is the machine that made kestrel, and says in its hello that it
    /// releases it, as a home with no declaration written does over the
    /// program that reaches its room.
    fn skiff_linked_with_a_worker(
        places: &std::path::Path,
        skiff: Option<&crate::declared::Declared>,
        given: bool,
    ) -> PathBuf {
        let kept = places.join("skiff");
        let home = top_and_child(&kept, given.then_some("kestrel"));
        let starting = match skiff {
            Some(declared) => starting_declaring(&kept, declared),
            None => starting_in(&kept),
        };
        let made = skiff.is_none();
        let (near, far) = tokio::io::duplex(1 << 16);
        let (reading, writing) = tokio::io::split(near);
        tokio::spawn(async move {
            let skiff_end = Connection {
                releases: made,
                worker: made,
                ..connection(reading, writing)
            };
            run(
                Memory::default(),
                &realm("skiff"),
                skiff_end,
                Some(home),
                Some(starting),
            )
            .await
        });
        let (far_reading, far_writing) = tokio::io::split(far);
        let kept = places.join("kestrel");
        let kestrel = Places {
            quests: kept.join("quests"),
            scratch: kept.join("scratch"),
            home: kept.join("home"),
            state: kept.join("state"),
        };
        let taken = kestrel.quests.join(CHILD).join("README.md");
        let starting = starting_declaring(&kept, &declares(true));
        tokio::spawn(async move {
            let kestrel_end = connection(far_reading, far_writing);
            run(
                Memory::default(),
                &realm("kestrel"),
                kestrel_end,
                Some(kestrel),
                Some(starting),
            )
            .await
        });
        taken
    }

    // Two ends as they run, neither played by hand: rooms share nothing
    // with each other, a room takes what its home gave it, and nothing
    // the home didn't.
    #[tokio::test(start_paused = true)]
    async fn two_workers_share_no_quest_and_a_worker_takes_what_its_home_gave_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let among_rooms =
            skiff_linked_with_a_worker(&dir.path().join("rooms"), Some(&declares(true)), true);
        let ungiven =
            skiff_linked_with_a_worker(&dir.path().join("ungiven"), Some(&declares(false)), false);
        let from_home =
            skiff_linked_with_a_worker(&dir.path().join("home"), Some(&declares(false)), true);
        let from_maker = skiff_linked_with_a_worker(&dir.path().join("maker"), None, true);
        let waited = tokio::time::timeout(PATIENCE, async {
            while !(from_home.exists() && from_maker.exists()) {
                tokio::time::sleep(LOOK_EVERY / 4).await;
            }
        })
        .await;
        assert!(
            waited.is_ok(),
            "a lasting skiff gave a worker the quest, which takes it ({}), and so did a \
             skiff that declares nothing and made it ({})",
            from_home.exists(),
            from_maker.exists()
        );
        // The four links began together and look as often, so the two
        // that carry nothing have had every look the others took it in.
        tokio::time::sleep(2 * LOOK_EVERY).await;
        assert!(
            !among_rooms.exists(),
            "a worker skiff shared a quest with another worker"
        );
        assert!(
            !ungiven.exists(),
            "a lasting skiff shared a quest with a worker it never gave it to"
        );
    }

    /// Runs `machine`'s end of a link over `pipe` as its node does, on
    /// `store`, sharing `shares`, its machine kept in `dir` and declaring
    /// that it `costs` money, as a room does, or that it doesn't.
    fn declaring_end(
        end: (&Memory, &'static str),
        pipe: DuplexStream,
        declaring: (&std::path::Path, bool),
        shares: Places,
    ) -> tokio::task::JoinHandle<io::Result<Ending>> {
        end_declaring(end, pipe, declaring, (shares, false))
    }

    /// [`declaring_end`], of a machine whose way in to the other
    /// `releases` it or doesn't, as the machine that made it says in
    /// its hello.
    fn end_declaring(
        (store, machine): (&Memory, &'static str),
        pipe: DuplexStream,
        (dir, costs): (&std::path::Path, bool),
        (shares, releases): (Places, bool),
    ) -> tokio::task::JoinHandle<io::Result<Ending>> {
        std::fs::create_dir_all(dir).expect("its folder");
        std::fs::write(
            dir.join("declared.json"),
            serde_json::to_vec(&declares(costs)).expect("a declaration"),
        )
        .expect("what it declares is written");
        let (store, starting) = (store.clone(), steering(dir));
        let (reading, writing) = tokio::io::split(pipe);
        tokio::spawn(async move {
            let end = Connection {
                releases,
                ..connection(reading, writing)
            };
            run(store, &member(machine), end, Some(shares), Some(starting)).await
        })
    }

    /// Where a machine kept in `dir` keeps quests, with none there yet.
    fn places_in(dir: &std::path::Path) -> Places {
        Places {
            quests: dir.join("quests"),
            scratch: dir.join("scratch"),
            home: dir.join("home"),
            state: dir.join("state"),
        }
    }

    /// The ids of `machine`'s living sessions as `store` holds them, in
    /// their order.
    fn living_on(store: &Memory, machine: &str) -> Vec<String> {
        let mut living: Vec<String> = store
            .presences()
            .into_iter()
            .filter(|one| one.lives && one.elsewhere.as_deref() == Some(machine))
            .map(|one| one.session)
            .collect();
        living.sort();
        living
    }

    /// A line from the session at `from` to the one at `to`, sent on
    /// `store`, numbered `n`; what is given back is its id.
    fn line(store: &Memory, from: &str, to: &str, n: usize) -> String {
        let id = recent(0, from, n);
        store.send_here(
            &id,
            json!({"id": id, "from": from, "to": [format!("@{to}")], "intent": "fyi",
                   "text": format!("line {n}")}),
        );
        id
    }

    // Row 30 (259FDF08 1dd9a4c8): two rooms linked to each other carry
    // their sessions and what one says to another's with no third node
    // in the path, share no quest, and a room with many lanes tells
    // another room no more of them than its home would. All three ends
    // run as a node runs them, none played by hand.
    #[tokio::test(start_paused = true)]
    async fn a_worker_tells_another_worker_only_the_most_of_its_sessions_and_its_home_all() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, kestrel, tern) = (Memory::default(), Memory::default(), Memory::default());
        let lane = |session: &str| {
            json!({"session": session, "addresses": [session.to_uppercase()], "groups": [],
                   "state": "listening", "at": jiff::Timestamp::now().to_string()})
        };
        let most = stubs::MOST_FROM;
        let tides: Vec<String> = (0..most + 3).map(|n| format!("tide{n:03}")).collect();
        for tide in &tides {
            skiff.start_here(tide, lane(tide), true);
        }
        kestrel.start_here("gull01", lane("gull01"), true);
        let kept = |machine: &str| dir.path().join(machine);
        // skiff and kestrel each declare a cost, as rooms do; tern, a
        // lasting machine, declares none, and gave skiff the child.
        let quests = places_in(&kept("skiff"));
        let (near, far) = tokio::io::duplex(1 << 16);
        let _to_kestrel = declaring_end(
            (&skiff, "skiff"),
            near,
            (&kept("skiff"), true),
            quests.clone(),
        );
        let _kestrel_end = declaring_end(
            (&kestrel, "kestrel"),
            far,
            (&kept("kestrel"), true),
            places_in(&kept("kestrel")),
        );
        let (near, far) = tokio::io::duplex(1 << 16);
        let _to_tern = declaring_end(
            (&skiff, "skiff"),
            near,
            (&kept("skiff"), true),
            quests.clone(),
        );
        let _tern_end = declaring_end(
            (&tern, "tern"),
            far,
            (&kept("tern"), false),
            top_and_child(&kept("tern"), Some("skiff")),
        );

        // Sessions cross both ways, and a line and its answer with them.
        until(&skiff, |store| living_on(store, "kestrel") == ["gull01"]).await;
        until(&kestrel, |store| living_on(store, "skiff").len() >= most).await;
        let asked = line(&skiff, "TIDE000", "GULL01", 1);
        until(&kestrel, |store| store.message(&asked).is_some()).await;
        let answered = line(&kestrel, "GULL01", "TIDE000", 2);
        until(&skiff, |store| store.message(&answered).is_some()).await;
        // The line was sent after every session was, so all kestrel is
        // told of them it has by now: the first by their ids.
        assert_eq!(
            living_on(&kestrel, "skiff"),
            tides[..most],
            "a worker is told no more than {most} of another worker's sessions"
        );
        // tern, no worker, is told every one, those held back while it
        // had yet to say what it is among them.
        until(&tern, |store| living_on(store, "skiff") == tides).await;
        // So is osprey, the machine that made skiff, though it declares
        // a cost: the end that made a worker is its home.
        let osprey = Memory::default();
        let (near, far) = tokio::io::duplex(1 << 16);
        let _to_osprey = declaring_end((&skiff, "skiff"), near, (&kept("skiff"), true), quests);
        let _osprey_end = end_declaring(
            (&osprey, "osprey"),
            far,
            (&kept("osprey"), true),
            (places_in(&kept("osprey")), true),
        );
        until(&osprey, |store| living_on(store, "skiff") == tides).await;

        // One new, though its id comes first, takes no place from one
        // kestrel was told.
        skiff.start_here("aaa000", lane("aaa000"), true);
        let after = line(&skiff, "TIDE000", "GULL01", 3);
        until(&kestrel, |store| store.message(&after).is_some()).await;
        assert_eq!(
            living_on(&kestrel, "skiff"),
            tides[..most],
            "a session new here ended none kestrel was told"
        );
        // It takes the place of one that ends, ahead of the others left
        // out, by its id.
        skiff.start_here("tide010", lane("tide010"), false);
        until(&kestrel, |store| {
            living_on(store, "skiff").contains(&"aaa000".to_owned())
        })
        .await;
        let mut told: Vec<String> = tides[..most].to_vec();
        told.retain(|tide| tide != "tide010");
        told.insert(0, "aaa000".to_owned());
        assert_eq!(living_on(&kestrel, "skiff"), told);

        // Nothing of a quest crosses between the two workers: skiff takes
        // the quest the lasting end gave it, and kestrel, linked with
        // skiff through as many looks after, takes none of it.
        let taken = |machine: &str| kept(machine).join("quests").join(CHILD).join("README.md");
        let waited = tokio::time::timeout(PATIENCE, async {
            while !taken("skiff").exists() {
                tokio::time::sleep(LOOK_EVERY / 4).await;
            }
        })
        .await;
        assert!(waited.is_ok(), "a worker takes the quest its home gave it");
        tokio::time::sleep(2 * LOOK_EVERY).await;
        assert!(
            !taken("kestrel").exists(),
            "a worker shared a quest with another worker"
        );
    }

    // A link that opens again knows nothing of what the last told, so
    // it tells by ids alone, and its Have names every session living
    // here. One the last link told that has no place now ends at the
    // far end, where it would stand out of reach for as long as the
    // link does, and past its end here (our council, 5 December 2026).
    #[tokio::test(start_paused = true)]
    async fn a_worker_linking_another_again_ends_there_what_it_now_leaves_out() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, kestrel) = (Memory::default(), Memory::default());
        let lane = |session: &str| {
            json!({"session": session, "addresses": [session.to_uppercase()], "groups": [],
                   "state": "listening", "at": jiff::Timestamp::now().to_string()})
        };
        let most = stubs::MOST_FROM;
        let tides: Vec<String> = (0..most).map(|n| format!("tide{n:03}")).collect();
        for tide in &tides {
            skiff.start_here(tide, lane(tide), true);
        }
        kestrel.start_here("gull01", lane("gull01"), true);
        let kept = |machine: &str| dir.path().join(machine);
        // Each declares a cost, as rooms do.
        let linked = || {
            let (near, far) = tokio::io::duplex(1 << 16);
            let end = |store, machine, pipe| {
                let places = places_in(&kept(machine));
                declaring_end((store, machine), pipe, (&kept(machine), true), places)
            };
            (end(&skiff, "skiff", near), end(&kestrel, "kestrel", far))
        };
        let (to_kestrel, kestrel_end) = linked();
        until(&kestrel, |store| living_on(store, "skiff") == tides).await;
        // One new, though its id comes first, has no place while every
        // one told lives.
        skiff.start_here("aaa000", lane("aaa000"), true);
        let before = line(&skiff, "TIDE000", "GULL01", 1);
        until(&kestrel, |store| store.message(&before).is_some()).await;
        assert_eq!(
            living_on(&kestrel, "skiff"),
            tides,
            "a session new here ended none kestrel was told"
        );
        // A link marks its machine out of reach as it leaves, so skiff's
        // end goes first and kestrel's leaves on its own.
        to_kestrel.abort();
        let _ = tokio::time::timeout(PATIENCE, kestrel_end)
            .await
            .expect("kestrel's end leaves once skiff's has");
        let _linked_again = linked();
        let again = line(&skiff, "TIDE000", "GULL01", 2);
        until(&kestrel, |store| store.message(&again).is_some()).await;
        // The last of them, told by the link before and with no place
        // in this one, ends at kestrel once skiff hears it is a worker,
        // which may be after a line has crossed.
        let mut told = tides[..most - 1].to_vec();
        told.insert(0, "aaa000".to_owned());
        until(&kestrel, |store| living_on(store, "skiff") == told).await;
    }

    // Our council's round on the count (000036, 5 December 2026): a
    // link made again holds to the count while the other end has yet
    // to say its machine, and said ended each session past it that the
    // link never told. A lasting machine that kept them through the
    // drop let each go, and its leases, until it was told them anew.
    #[tokio::test(start_paused = true)]
    async fn a_worker_ends_no_session_at_an_end_yet_to_say_its_machine() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let most = stubs::MOST_FROM;
        let skiff = Memory::default();
        let lane = |tide: &str| json!({"session": tide, "addresses": [], "groups": []});
        for n in 0..most + 3 {
            let tide = format!("tide{n:03}");
            skiff.start_here(&tide, lane(&tide), true);
        }
        let ended = |heard: &[Frame]| -> Vec<String> {
            let ended = heard.iter().filter_map(|frame| match frame {
                Frame::Ended { session } => Some(session.clone()),
                _ => None,
            });
            ended.collect()
        };
        // Each leg ends here the last session that waits, so the second
        // opens with one fewer.
        for (name, worker, gone) in [("lasting", false, "tide066"), ("worker", true, "tide065")] {
            let kept = dir.path().join(name);
            let (near, far) = tokio::io::duplex(1 << 20);
            let _skiff_end =
                declaring_end((&skiff, "skiff"), near, (&kept, true), places_in(&kept));
            let (far_reading, mut far_writing) = tokio::io::split(far);
            let mut lines = BufReader::new(far_reading).lines();
            // tern, as any end a link is made with again, names no
            // session skiff told it on this link.
            says(&mut far_writing, &tern_opens_taking(true)).await;
            let told = Cell::new(0);
            let telling = |upto: usize| {
                let told = &told;
                move |frame: &Frame| {
                    told.set(told.get() + usize::from(matches!(frame, Frame::Presence { .. })));
                    told.get() == upto
                }
            };
            let mut heard = heard_until(&mut lines, telling(most)).await;
            assert_eq!(
                ended(&heard),
                [""; 0],
                "a session was said ended to an end yet to say its machine"
            );
            // One that ends here as it waits is said ended at once: its
            // end is true whatever the other end turns out to be.
            skiff.start_here(gone, lane(gone), false);
            let ends = |session: &'static str| move |frame: &Frame| matches!(frame, Frame::Ended { session: said } if said == session);
            heard.extend(heard_until(&mut lines, ends(gone)).await);
            says(&mut far_writing, &[tern_declaring(Some(declares(worker)))]).await;
            if worker {
                // Heard to be a worker, it is told the end of the other.
                heard.extend(heard_until(&mut lines, ends("tide064")).await);
                assert_eq!(ended(&heard), ["tide065", "tide064"]);
            } else {
                // A lasting machine is told the rest, and no other end.
                heard.extend(heard_until(&mut lines, telling(most + 2)).await);
                assert_eq!(ended(&heard), ["tide066"], "a lasting machine heard an end");
            }
        }
    }

    /// What skiff answers each of `asks`, the asks numbered so that the
    /// far end made, and what it said a run numbered 4 came to.
    async fn answers_to(lines: &mut FarLines, asks: &[u64]) -> (BTreeMap<u64, Reply>, Option<Ran>) {
        let mut answers = BTreeMap::new();
        let mut ran = None;
        tokio::time::timeout(PATIENCE, async {
            while !asks.iter().all(|ask| answers.contains_key(ask)) || ran.is_none() {
                let line = lines
                    .next_line()
                    .await
                    .expect("the pipe reads")
                    .expect("skiff answers");
                match serde_json::from_str::<Frame>(&line).expect("a frame") {
                    Frame::Started { ask, reply } => {
                        answers.insert(ask, reply);
                    }
                    Frame::Ran { ask: 4, ran: said } => ran = Some(said),
                    _ => {}
                }
            }
        })
        .await
        .expect("skiff answers each ask");
        (answers, ran)
    }

    /// What skiff answers the steer numbered 2.
    async fn steer_answered(lines: &mut FarLines) -> Reply {
        tokio::time::timeout(PATIENCE, async {
            loop {
                let line = lines.next_line().await.expect("the pipe reads");
                let line = line.expect("skiff answers");
                if let Frame::Started { ask: 2, reply } =
                    serde_json::from_str::<Frame>(&line).expect("a frame")
                {
                    return reply;
                }
            }
        })
        .await
        .expect("skiff answers the steer")
    }

    // Row 30 (259FDF08 1dd9a4c8): two rooms that link each other came in
    // by no worker's way, so each took of the other all a peer may ask:
    // a start, a steer, a run, an end, a word steering its sessions, and
    // a word said as any session's. Each machine declares itself a
    // worker, and that is weighed whatever the way in.
    #[tokio::test(start_paused = true)]
    async fn two_workers_ask_nothing_of_each_other_and_hear_each_other_as_workers() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let quest = "QEST-20261013-4UHC5Q";
        let said_by = |opening: Vec<Frame>, message: &str| {
            let mut frames = opening;
            frames.extend(a_workers_frames(quest, message).into_iter().skip(2));
            frames
        };
        let refused = |does: &str| Err(format!("skiff {does} a worker"));

        // skiff declares a cost, as a room does, and so does tern, which
        // skiff's node let in as it lets in a peer.
        let kept = dir.path().join("rooms");
        let skiff = Memory::default();
        let (near, far) = tokio::io::duplex(1 << 16);
        let _skiff_end = declaring_end((&skiff, "skiff"), near, (&kept, true), places_in(&kept));
        let (far_reading, mut far_writing) = tokio::io::split(far);
        let mut lines = BufReader::new(far_reading).lines();
        let message = recent(0, "SAK9FZ", 0);
        let steers = recent(0, "SAK9FZ", 1);
        let mut frames = said_by(tern_opening(Some(declares(true))), &message);
        // Said ahead of its plain word, so it is weighed by the time
        // that one is kept.
        let hold = Frame::Message {
            id: steers.clone(),
            body: json!({"id": steers, "from": "SAK9FZ", "to": ["@WCJQSG"], "intent": "hold",
                         "text": "wait"}),
        };
        frames.insert(frames.len() - 7, hold);
        says(&mut far_writing, &frames).await;
        let (answers, ran) = answers_to(&mut lines, &[1, 2, 3, 5, 6]).await;
        assert_eq!(
            answers,
            BTreeMap::from([
                (1, refused("starts nothing for")),
                (2, refused("takes no steers from")),
                (3, refused("updates nothing for")),
                (5, refused("carries nothing for")),
                (6, refused("ends nothing for")),
            ]),
            "a worker can't start, steer, update, carry or end anything on another worker, \
             though it came in as a peer does"
        );
        assert_eq!(
            ran,
            Some(Ran::Failed("skiff runs nothing for a worker".to_owned())),
            "nor run anything there"
        );
        until(&skiff, |store| {
            store.message(&message).is_some()
                && store.presences().iter().any(|p| p.session == "sak9fz")
        })
        .await;
        let heard = skiff.message(&message).expect("its own session's message");
        assert_eq!(
            (heard["text"].as_str(), heard["worker"].as_str()),
            (Some("[said on tern, a worker machine] done"), Some("tern")),
            "what a worker's session says is kept as a worker's word by another worker"
        );
        assert!(
            !skiff.presences().iter().any(|p| p.session == "walgit"),
            "nor does it speak for a session of another machine's"
        );
        assert!(
            skiff.message(&steers).is_none(),
            "nor does its session hold skiff's sessions"
        );

        // An end that declares itself no worker is asked of as ever: its
        // steer is answered by what carries steers, not refused.
        let kept = dir.path().join("homed");
        let homed = Memory::default();
        let (near, far) = tokio::io::duplex(1 << 16);
        let _skiff_end = declaring_end((&homed, "skiff"), near, (&kept, true), places_in(&kept));
        let (far_reading, mut far_writing) = tokio::io::split(far);
        let mut lines = BufReader::new(far_reading).lines();
        let lasting = said_by(tern_opening(Some(declares(false))), &recent(0, "SAK9FZ", 2));
        // All it says up to its start, then its steer alone.
        let start = lasting.len() - 6;
        says(&mut far_writing, &lasting[..start]).await;
        says(&mut far_writing, &lasting[start + 1..start + 2]).await;
        assert_ne!(
            steer_answered(&mut lines).await,
            refused("takes no steers from"),
            "the machine a worker works for steers its sessions"
        );
        // Its sessions came in one breath with what it declares, and
        // none is weighed ahead of that word.
        assert!(
            homed.presences().iter().any(|p| p.session == "walgit"),
            "and speaks for a session of another machine's, as a worker can't"
        );

        // A machine whose node has yet to say what it declares may be a
        // worker, so it hears one that declared itself a worker as one.
        let kept = dir.path().join("unanswered");
        let unanswered = Starting {
            sources: None,
            ..steering(&kept)
        };
        let (mut lines, mut far_writing) = skiff_starting(unanswered, places_in(&kept));
        let worker = said_by(tern_opening(Some(declares(true))), &recent(0, "SAK9FZ", 3));
        says(&mut far_writing, &worker[..start]).await;
        says(&mut far_writing, &worker[start + 1..start + 2]).await;
        assert_eq!(
            steer_answered(&mut lines).await,
            refused("takes no steers from"),
            "a machine yet to hear what it declares takes no steer from a worker"
        );
    }

    // Row 30 (b) (259FDF08 e190661e): an end that said its machine and
    // not what it declares was heard as a peer until it declared, so a
    // room whose node was slow to answer, or one that never says, asked
    // a sibling room all a peer may. The machine a worker works for
    // made it, and is refused nothing by this.
    #[tokio::test(start_paused = true)]
    async fn a_worker_refuses_what_an_end_yet_to_declare_asks_and_takes_its_words() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let quest = "QEST-20261013-4UHC5Q";
        let refused = |does: &str| Err(format!("skiff {does} tern until it says what it declares"));
        let steer = || a_workers_frames(quest, "none").remove(7);
        let skiff_hearing = |name: &str, store: &Memory| {
            let kept = dir.path().join(name);
            let (near, far) = tokio::io::duplex(1 << 16);
            let end = declaring_end((store, "skiff"), near, (&kept, true), places_in(&kept));
            let (far_reading, far_writing) = tokio::io::split(far);
            (end, BufReader::new(far_reading).lines(), far_writing)
        };

        // tern says its machine and nothing of what it declares, then
        // speaks of a quest, its sessions and all a peer may ask.
        let skiff = Memory::default();
        let (_end, mut lines, mut far_writing) = skiff_hearing("unsaid", &skiff);
        let message = recent(0, "SAK9FZ", 0);
        let mut frames = tern_opening(None);
        frames.extend(a_workers_frames(quest, &message).into_iter().skip(2));
        says(&mut far_writing, &frames).await;
        let (answers, ran) = answers_to(&mut lines, &[1, 2, 3, 5, 6]).await;
        assert_eq!(
            answers,
            BTreeMap::from([
                (1, refused("starts nothing for")),
                (2, refused("takes no steers from")),
                (3, refused("updates nothing for")),
                (5, refused("carries nothing for")),
                (6, refused("ends nothing for")),
            ]),
            "a worker starts, steers, updates, carries and ends nothing for an end that has \
             yet to say what it declares"
        );
        assert_eq!(
            ran,
            Some(Ran::Failed(
                "skiff runs nothing for tern until it says what it declares".to_owned()
            )),
            "nor runs anything for it"
        );
        until(&skiff, |store| {
            store.message(&message).is_some()
                && store.presences().iter().any(|p| p.session == "sak9fz")
        })
        .await;
        let heard = skiff.message(&message).expect("its session's message");
        assert_eq!(
            (heard["text"].as_str(), heard.get("worker")),
            (Some("done"), None),
            "what it says is taken as a peer's word, not a worker's"
        );

        // One that has said nothing of a quest either is refused the same.
        let (_end, mut lines, mut far_writing) = skiff_hearing("awaited", &Memory::default());
        let mut frames = tern_opening(None);
        frames.push(steer());
        says(&mut far_writing, &frames).await;
        assert_eq!(
            steer_answered(&mut lines).await,
            refused("takes no steers from"),
            "an end waited on is refused its steer"
        );
        // Once it says it is no worker it is asked of as ever, though
        // the steer came in one breath with that word.
        says(
            &mut far_writing,
            &[tern_declaring(Some(declares(false))), steer()],
        )
        .await;
        assert_ne!(
            steer_answered(&mut lines).await,
            refused("takes no steers from"),
            "an end that went on to declare itself no worker steers a worker's sessions"
        );

        // The end that made this machine says so in its hello, and is
        // asked of whatever it has yet to declare.
        let (_end, mut lines, mut far_writing) = skiff_hearing("made", &Memory::default());
        let hello = Hello {
            facts: true,
            releases: true,
            ..realm("tern").hello()
        };
        let mut frames = tern_opens_taking(true);
        frames[0] = Frame::Hello(hello);
        frames.extend([tern_declaring(None), steer()]);
        says(&mut far_writing, &frames).await;
        assert_ne!(
            steer_answered(&mut lines).await,
            refused("takes no steers from"),
            "the machine that made a worker steers its sessions before it declares anything"
        );
    }

    // Our council's round on (b), 5 December 2026: a worker whose node
    // names gates sent an undeclared end's start on as a peer's whole
    // start, since only a worker's goes to the gate; no test said a
    // build to take; and talks to follow, which an end says once as its
    // link opens, were dropped for as long as the link stood.
    #[tokio::test(start_paused = true)]
    async fn an_end_yet_to_declare_starts_nothing_on_a_gated_worker_and_its_talks_wait() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let kept = dir.path().join("gated");
        std::fs::create_dir_all(&kept).expect("its folder");
        let declared = serde_json::to_vec(&declares(true)).expect("a declaration");
        std::fs::write(kept.join("declared.json"), declared).expect("what it declares");
        let listed = kept.join("answers-for");
        std::fs::write(&listed, "").expect("the list written");
        let gates = Gates::new(PathBuf::from("/bin/sh"), listed).expect("the gates");
        let starting = Starting {
            gates: Some(Arc::new(gates)),
            ..steering(&kept)
        };
        steer::open_talk(&starting.steers, "WCJQSG", "t1").expect("skiff's talk opened");
        let talk = steer::replies(&starting.steers, "WCJQSG", "t1").expect("a talk");
        std::fs::write(&talk, "{\"said\":\"ours\"}\n").expect("skiff's session says something");
        let (near, far) = tokio::io::duplex(1 << 16);
        let (reading, writing) = tokio::io::split(near);
        let shares = places_in(&kept);
        let _end = tokio::spawn(async move {
            let end = connection(reading, writing);
            run(
                Memory::default(),
                &member("skiff"),
                end,
                Some(shares),
                Some(starting),
            )
            .await
        });
        let (far_reading, mut far_writing) = tokio::io::split(far);
        let mut lines = BufReader::new(far_reading).lines();

        let mut frames = tern_opening(None);
        frames.push(Frame::Follow {
            talks: vec![steer::Talk {
                address: "WCJQSG".to_owned(),
                id: "t1".to_owned(),
                has: 0,
            }],
        });
        frames.push(a_workers_frames("QEST-20261013-4UHC5Q", "none").remove(6));
        frames.push(Frame::Take {
            ask: 7,
            from: "tern".to_owned(),
            kind: crate::take::Kind::Harness,
            path: PathBuf::from("/nix/store/none"),
        });
        says(&mut far_writing, &frames).await;
        let last = |frame: &Frame| matches!(frame, Frame::Started { ask: 7, .. });
        let heard = heard_until(&mut lines, last).await;
        let answers: BTreeMap<u64, Reply> = heard
            .iter()
            .filter_map(|frame| match frame {
                Frame::Started { ask, reply } => Some((*ask, reply.clone())),
                _ => None,
            })
            .collect();
        let refused = |does: &str| Err(format!("skiff {does} tern until it says what it declares"));
        assert_eq!(
            answers,
            BTreeMap::from([
                (1, refused("starts nothing for")),
                (7, refused("takes no build for")),
            ]),
            "a gated worker starts nothing and takes no build for an end yet to declare"
        );
        assert!(
            !heard.iter().any(|frame| matches!(frame, Frame::Replies(_))),
            "its talks were followed before it said what it declares: {heard:?}"
        );
        // Once it says it is no worker the talks it asked to follow as
        // the link opened are followed, though it never says them again.
        says(&mut far_writing, &[tern_declaring(Some(declares(false)))]).await;
        heard_until(&mut lines, |frame| matches!(frame, Frame::Replies(_))).await;
    }

    /// A presence of `session`, living on tern, that lists `addresses`
    /// and hears `groups`, as tern says it.
    fn terns(session: &str, addresses: &[&str], groups: &[&str]) -> Frame {
        Frame::Presence {
            session: session.to_owned(),
            body: json!({"session": session, "addresses": addresses, "groups": groups}),
            leases: None,
            held: None,
            started_by: None,
        }
    }

    /// Whether any of `heard` carries a message of `ids`.
    fn went(heard: &[Frame], ids: &[&String]) -> bool {
        heard
            .iter()
            .any(|frame| ids.iter().any(|id| message_of(frame, id)))
    }

    // Row 30's fourth head (259FDF08 7f38164d): a room's link to a
    // sibling room is a peer's by its way in, so every line for a group,
    // and every line for a peer no presence names, that a room held went
    // to every sibling it links, 37 copies of each among 38 rooms, of use
    // to none. Where both declare themselves workers a send is judged as
    // a send to a worker is.
    #[tokio::test(start_paused = true)]
    async fn a_worker_sends_another_worker_only_what_its_sessions_can_use() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let id = |n: usize| recent(0, "TIDE01", n);
        // skiff declares a cost, as a room does, and so does tern, which
        // skiff's node let in as it lets in a peer. A session of skiff's
        // own hears the crew, so that group is known, and not on tern.
        let kept = dir.path().join("rooms");
        let skiff = Memory::default();
        let tide = json!({"session": "tide01", "addresses": ["TIDE01"], "groups": ["#crew"]});
        skiff.start_here("tide01", tide.clone(), true);
        let (near, far) = tokio::io::duplex(1 << 16);
        let _skiff_end = declaring_end((&skiff, "skiff"), near, (&kept, true), places_in(&kept));
        let (far_reading, mut far_writing) = tokio::io::split(far);
        let mut lines = BufReader::new(far_reading).lines();
        says(&mut far_writing, &tern_opening(Some(declares(true)))).await;
        heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
        let (listed, by_id, grouped, marker) = (id(0), id(1), id(2), id(3));
        said(&skiff, &listed, "@SAK9FZ");
        said(&skiff, &by_id, "@LANE-2");
        said(&skiff, &grouped, "#crew");
        said(&skiff, &marker, "#nobody");
        let early = heard_until(&mut lines, |frame| message_of(frame, &marker)).await;
        assert!(
            !went(&early, &[&listed, &by_id, &grouped]),
            "a worker sent another worker a line for a peer no presence names, or for a \
             group none of its sessions hears: {early:?}"
        );

        // One for a peer goes once a session there says its address, and
        // nothing else held goes with it.
        says(&mut far_writing, &[terns("lane-1", &["SAK9FZ"], &[])]).await;
        let mut first = heard_until(&mut lines, |frame| message_of(frame, &listed)).await;
        let after = id(4);
        said(&skiff, &after, "#nobody");
        first.extend(heard_until(&mut lines, |frame| message_of(frame, &after)).await);
        assert!(
            !went(&first, &[&by_id, &grouped]),
            "what was held for another peer, or for the group, went with it: {first:?}"
        );
        // What a session says it is reached by counts as said, its own
        // id among it, which no presence lists.
        says(&mut far_writing, &[terns("lane-2", &[], &[])]).await;
        let mut second = heard_until(&mut lines, |frame| message_of(frame, &by_id)).await;
        let after = id(5);
        said(&skiff, &after, "#nobody");
        second.extend(heard_until(&mut lines, |frame| message_of(frame, &after)).await);
        assert!(
            !went(&second, &[&grouped]),
            "the group's line went with it: {second:?}"
        );
        // And one for a group goes once a session there hears it.
        says(
            &mut far_writing,
            &[terns("lane-1", &["SAK9FZ"], &["#crew"])],
        )
        .await;
        heard_until(&mut lines, |frame| message_of(frame, &grouped)).await;
    }

    // An end that has yet to say its machine is held to the same, and
    // one that then says it is no worker, as a home does, or declares
    // nothing, as one whose node is slow to answer does, is sent what
    // was held at once, not at the next minute's keep. What a keep set
    // aside meanwhile, sent over an hour before, goes with it: a keep
    // can come before a home's first Machine where the Have's answer
    // runs long, and its link then stood for days without a line.
    #[tokio::test(start_paused = true)]
    async fn an_end_heard_to_be_no_worker_is_sent_at_once_what_was_held_from_it() {
        for declared in [Some(declares(false)), None] {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let kept = dir.path().join("homed");
            let skiff = Memory::default();
            let tide = json!({"session": "tide01", "addresses": ["TIDE01"], "groups": ["#crew"]});
            skiff.start_here("tide01", tide, true);
            let (near, far) = tokio::io::duplex(1 << 16);
            let _skiff_end =
                declaring_end((&skiff, "skiff"), near, (&kept, true), places_in(&kept));
            let (far_reading, mut far_writing) = tokio::io::split(far);
            let mut lines = BufReader::new(far_reading).lines();
            says(&mut far_writing, &tern_opens_taking(true)).await;
            heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
            let old = recent(2 * 3_600_000, "TIDE01", 0);
            let (grouped, marker) = (recent(0, "TIDE01", 1), recent(0, "TIDE01", 2));
            said(&skiff, &old, "@N0B0DY");
            said(&skiff, &grouped, "#crew");
            said(&skiff, &marker, "#nobody");
            let mut early = heard_until(&mut lines, |frame| message_of(frame, &marker)).await;
            // A minute's keep sets the old one aside, and says skiff's
            // machine once it has caught up.
            tokio::time::advance(KEEP_EVERY).await;
            early.extend(heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await);
            assert!(
                !went(&early, &[&old, &grouped]),
                "an end yet to say its machine was sent what a worker can't use: {early:?}"
            );
            let began = tokio::time::Instant::now();
            says(&mut far_writing, &[tern_declaring(declared.clone())]).await;
            let mut late = Vec::new();
            while !(went(&late, &[&old]) && went(&late, &[&grouped])) {
                let either = |frame: &Frame| message_of(frame, &old) || message_of(frame, &grouped);
                late.extend(heard_until(&mut lines, either).await);
            }
            assert!(
                began.elapsed() < LOOK_EVERY,
                "an end declaring {declared:?} waited {:?} for what was held while it was unheard",
                began.elapsed()
            );
        }
    }

    // The same over a link made again: a sibling out of reach ten
    // minutes has its presences counted as gone until each is said
    // again, so what its Have says still lives counts by what it said it
    // was reached by on the link before, as a worker's by its way in
    // does.
    #[tokio::test(start_paused = true)]
    async fn a_worker_linked_again_sends_a_worker_what_its_living_sessions_said_before() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let kept = dir.path().join("rooms");
        let skiff = Memory::default();
        let away = now() - 2 * 60 * 60 * 1000;
        let lane = json!({"session": "lane-1", "addresses": ["SAK9FZ"]});
        skiff
            .put_presence("lane-1", "tern", &lane)
            .expect("a memory store puts");
        store::out_of_reach(&skiff, "tern", away, None);
        skiff
            .mark_linked("tern", away)
            .expect("a memory store marks");
        let (meant, stray) = (recent(0, "TIDE01", 0), recent(0, "TIDE01", 1));
        said(&skiff, &meant, "@SAK9FZ");
        said(&skiff, &stray, "@N0B0DY");
        let (near, far) = tokio::io::duplex(1 << 16);
        let _skiff_end = declaring_end((&skiff, "skiff"), near, (&kept, true), places_in(&kept));
        let (far_reading, mut far_writing) = tokio::io::split(far);
        let mut lines = BufReader::new(far_reading).lines();
        let mut opening = tern_opening(Some(declares(true)));
        opening[1] = Frame::Have {
            messages: Vec::new(),
            living: Some(vec!["lane-1".to_owned()]),
        };
        says(&mut far_writing, &opening).await;
        let mut caught = heard_until(&mut lines, |frame| message_of(frame, &meant)).await;
        let after = recent(0, "TIDE01", 2);
        said(&skiff, &after, "#nobody");
        caught.extend(heard_until(&mut lines, |frame| message_of(frame, &after)).await);
        assert!(
            !caught.iter().any(|frame| message_of(frame, &stray)),
            "one for a peer no presence names went as the link caught up: {caught:?}"
        );
    }

    /// The sessions `store` keeps through tern, in order.
    fn kept_of_tern(store: &Memory) -> Vec<String> {
        let mut kept: Vec<String> = (store.presences().into_iter())
            .filter(|presence| presence.elsewhere.as_deref() == Some("tern"))
            .map(|presence| presence.session)
            .collect();
        kept.sort();
        kept
    }

    // Row 30 (a) (259FDF08 e190661e): a worker tells another worker no
    // more than 64 of its sessions, and the end that hears kept every
    // one it was told, so the bound held only against an end that kept
    // to it.
    #[tokio::test(start_paused = true)]
    async fn a_worker_keeps_few_of_another_workers_sessions_whatever_it_tells() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let most = stubs::MOST_FROM;
        let named = |n: usize| format!("tide{n:03}");
        let skiff_hearing = |name: &str, store: &Memory| {
            let kept = dir.path().join(name);
            let (near, far) = tokio::io::duplex(1 << 20);
            let end = declaring_end((store, "skiff"), near, (&kept, true), places_in(&kept));
            let (far_reading, far_writing) = tokio::io::split(far);
            (end, far_reading, far_writing)
        };
        let told = |from: usize, to: usize| -> Vec<Frame> {
            (from..to).map(|n| terns(&named(n), &[], &[])).collect()
        };
        let ended = |n: usize| Frame::Ended { session: named(n) };

        // tern declares itself a worker and tells three past the most.
        // The end of its first is said last, so once that is gone and
        // its second is kept, all before it were heard.
        let skiff = Memory::default();
        let (end, reading, mut far_writing) = skiff_hearing("worker", &skiff);
        let mut frames = tern_opening(Some(declares(true)));
        frames.extend(told(0, most + 3));
        frames.push(ended(0));
        says(&mut far_writing, &frames).await;
        until(&skiff, |store| {
            let kept = kept_of_tern(store);
            kept.contains(&named(1)) && !kept.contains(&named(0))
        })
        .await;
        assert_eq!(
            kept_of_tern(&skiff),
            (1..most).map(named).collect::<Vec<_>>(),
            "a worker keeps the first of another worker's sessions it is told, and no more"
        );
        // One left out is kept once there is room, and the next is not.
        says(
            &mut far_writing,
            &[&told(most, most + 2)[..], &[ended(1)]].concat(),
        )
        .await;
        until(&skiff, |store| !kept_of_tern(store).contains(&named(1))).await;
        assert_eq!(
            kept_of_tern(&skiff),
            (2..=most).map(named).collect::<Vec<_>>(),
            "one left out is kept as another ends, and the one after it is not"
        );

        // A link made again counts what the last one left that its Have
        // says still lives.
        drop((end, reading, far_writing));
        let (_end, _reading, mut far_writing) = skiff_hearing("again", &skiff);
        let mut frames = tern_opening(Some(declares(true)));
        frames[1] = Frame::Have {
            messages: Vec::new(),
            living: Some((2..=most).map(named).collect()),
        };
        let wave = |n: usize| terns(&format!("wave{n}"), &[], &[]);
        frames.extend([wave(1), wave(2), ended(2)]);
        says(&mut far_writing, &frames).await;
        until(&skiff, |store| !kept_of_tern(store).contains(&named(2))).await;
        let kept = kept_of_tern(&skiff);
        assert_eq!(
            (kept.len(), &kept[most - 2..]),
            (most - 1, &["wave1".to_owned()][..]),
            "one past those an earlier link left living was kept, or none up to them"
        );

        // A lasting machine is kept every session it tells.
        let home = Memory::default();
        let (_end, _reading, mut far_writing) = skiff_hearing("lasting", &home);
        let mut frames = tern_opening(Some(declares(false)));
        frames.extend(told(0, most + 3));
        says(&mut far_writing, &frames).await;
        until(&home, |store| kept_of_tern(store).len() == most + 3).await;
    }

    /// skiff's end over `store`, declaring itself a worker from a folder
    /// `name` under `dir`, with the far halves of its pipe for tern to
    /// speak by. Its way in `releases` tern, as a maker's does, or not.
    fn skiff_hears(
        (dir, name): (&std::path::Path, &str),
        store: &Memory,
        releases: bool,
    ) -> (
        tokio::task::JoinHandle<io::Result<Ending>>,
        ReadHalf<DuplexStream>,
        WriteHalf<DuplexStream>,
    ) {
        let kept = dir.join(name);
        let (near, far) = tokio::io::duplex(1 << 20);
        let shares = (places_in(&kept), releases);
        let end = end_declaring((store, "skiff"), near, (&kept, true), shares);
        let (far_reading, far_writing) = tokio::io::split(far);
        (end, far_reading, far_writing)
    }

    /// tern's sessions numbered `from` up to `to`, each as it tells it.
    fn tides(from: usize, to: usize) -> Vec<Frame> {
        (from..to)
            .map(|n| terns(&format!("tide{n:03}"), &[], &[]))
            .collect()
    }

    // Our council's round on what a worker keeps (000040, 5 December
    // 2026): the count was held only as each presence came, so what was
    // kept before both ends were heard to be workers stayed whole. An
    // end that told all it had ahead of its machine, or left more than
    // the most to a link before, was kept every one.
    #[tokio::test(start_paused = true)]
    async fn a_worker_lets_go_what_it_kept_past_the_few_once_both_are_workers() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let most = stubs::MOST_FROM;
        let first: Vec<String> = (0..most).map(|n| format!("tide{n:03}")).collect();

        // tern tells three past the most ahead of its machine, as an
        // end whose node is slow to answer does: each is kept, as a
        // lasting machine's would be, until it says it is a worker.
        let skiff = Memory::default();
        let (_end, _reading, mut far_writing) = skiff_hears((dir.path(), "late"), &skiff, false);
        let mut frames = tern_opens_taking(true);
        frames.extend(tides(0, most + 3));
        says(&mut far_writing, &frames).await;
        until(&skiff, |store| kept_of_tern(store).len() == most + 3).await;
        says(&mut far_writing, &[tern_declaring(Some(declares(true)))]).await;
        until(&skiff, |store| kept_of_tern(store).len() <= most).await;
        assert_eq!(
            kept_of_tern(&skiff),
            first,
            "the first by id stay once tern is heard to be a worker"
        );
        // One told since whose id comes before the last kept takes its
        // place, as tern's own count has it when it links again and
        // tells by ids, ahead of the end of what it now leaves out.
        says(&mut far_writing, &[terns("aaa000", &[], &[])]).await;
        until(&skiff, |store| {
            kept_of_tern(store).contains(&"aaa000".to_owned())
        })
        .await;
        assert_eq!(
            kept_of_tern(&skiff)[1..],
            first[..most - 1],
            "the last kept gave its place to one that comes before it"
        );

        // A link before this one left three past the most, and the
        // Have names every one as living.
        let left = Memory::default();
        for n in 0..most + 3 {
            let tide = format!("tide{n:03}");
            left.start_elsewhere(&tide, "tern", json!({"session": tide}));
        }
        let (_end, _reading, mut far_writing) = skiff_hears((dir.path(), "left"), &left, false);
        let mut frames = tern_opening(Some(declares(true)));
        frames[1] = Frame::Have {
            messages: Vec::new(),
            living: Some((0..most + 3).map(|n| format!("tide{n:03}")).collect()),
        };
        says(&mut far_writing, &frames).await;
        until(&left, |store| kept_of_tern(store).len() <= most).await;
        assert_eq!(
            kept_of_tern(&left),
            first,
            "those an earlier link left past the most were kept"
        );
    }

    // The same round: a link that opens with no Have counted nothing an
    // earlier link left, so a worker that linked again was kept the
    // most anew each time. And the count is for two workers alone: a
    // machine and the one that made it keep every session.
    #[tokio::test(start_paused = true)]
    async fn a_link_with_no_have_counts_what_the_last_left_and_a_maker_keeps_all() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let most = stubs::MOST_FROM;
        let wave = terns("wave", &[], &[]);
        let ended = Frame::Ended {
            session: "tide000".to_owned(),
        };

        // An earlier link left the most, and tern opens with no Have.
        // The end of its first is said last, so once that is gone all
        // before it were heard.
        let left = Memory::default();
        for n in 0..most {
            let tide = format!("tide{n:03}");
            left.start_elsewhere(&tide, "tern", json!({"session": tide}));
        }
        let (_end, _reading, mut far_writing) = skiff_hears((dir.path(), "left"), &left, false);
        let mut frames = tern_opening(Some(declares(true)));
        frames.remove(1);
        frames.extend([wave, ended.clone()]);
        says(&mut far_writing, &frames).await;
        until(&left, |store| {
            !kept_of_tern(store).contains(&"tide000".to_owned())
        })
        .await;
        assert_eq!(
            kept_of_tern(&left),
            (1..most).map(|n| format!("tide{n:03}")).collect::<Vec<_>>(),
            "one past those an earlier link left was kept by a link with no Have"
        );

        // tern made skiff, as its hello says, or skiff's way in
        // releases tern: either keeps every session, told ahead of the
        // machine or after it.
        for (name, made, releases) in [("made", true, false), ("maker", false, true)] {
            let store = Memory::default();
            let (_end, _reading, mut far_writing) =
                skiff_hears((dir.path(), name), &store, releases);
            let hello = Hello {
                facts: true,
                releases: made,
                ..realm("tern").hello()
            };
            let mut frames = tern_opens_taking(true);
            frames[0] = Frame::Hello(hello);
            frames.extend(tides(0, most + 2));
            frames.push(tern_declaring(Some(declares(true))));
            frames.extend([tides(most + 2, most + 3), vec![ended.clone()]].concat());
            says(&mut far_writing, &frames).await;
            let last = format!("tide{:03}", most + 2);
            until(&store, |store| {
                let kept = kept_of_tern(store);
                kept.contains(&last) && !kept.contains(&"tide000".to_owned())
            })
            .await;
            assert_eq!(kept_of_tern(&store).len(), most + 2, "{name} kept fewer");
        }
    }

    // A machine is let go once it says it has handed over. A worker that
    // shares no quest with an end has handed it nothing, so it tells that
    // end nothing of the kind until it shares with it.
    #[tokio::test(start_paused = true)]
    async fn a_leaving_worker_hands_over_only_to_an_end_it_shares_with() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let leaving = crate::declared::Declared {
            leaves_at: Some(jiff::Timestamp::now()),
            ..declares(false)
        };
        let (mut lines, mut far_writing) = skiff_declaring(dir.path(), &leaving, false);
        let tern = Hello {
            releases: true,
            ..realm("tern").hello()
        };
        let have = Frame::Have {
            messages: Vec::new(),
            living: Some(Vec::new()),
        };
        says(&mut far_writing, &[Frame::Hello(tern), have]).await;
        // skiff says its machine as the link opens and at each keep, and
        // whether it has handed over after that, so the first keep's word
        // is heard by the second's machine.
        let machine = |frame: &Frame| matches!(frame, Frame::Machine(_));
        let handed = |frame: &Frame| matches!(frame, Frame::HandedOver);
        let mut heard = heard_until(&mut lines, machine).await;
        // Its keeps are counted from when its loop began, which a look
        // gone by shows it has: the clock moves only once skiff waits.
        tokio::time::sleep(LOOK_EVERY).await;
        for _keep in 0..2 {
            tokio::time::advance(KEEP_EVERY).await;
            heard.extend(heard_until(&mut lines, machine).await);
        }
        assert!(
            !heard.iter().any(handed),
            "skiff told an end it shares no quest with that it had handed over: {heard:?}"
        );

        // The keep is moved only once skiff is heard to share, so no
        // keep runs ahead of the word that begins it.
        says(&mut far_writing, &[tern_declaring(Some(declares(false)))]).await;
        let shared = heard_until(&mut lines, |frame| names(frame, CHILD)).await;
        assert!(
            shared.last().is_some_and(|frame| names(frame, CHILD)),
            "tern says it is no worker, so skiff shares with it: {shared:?}"
        );
        tokio::time::advance(KEEP_EVERY).await;
        let heard = heard_until(&mut lines, handed).await;
        assert!(
            heard.last().is_some_and(handed),
            "skiff shares with tern now, so it hands over at its next keep: {heard:?}"
        );
    }

    // An older room says it has handed over to every end. One that heard
    // nothing it holds, sharing no quest with it, would let it go with
    // its files untaken.
    #[tokio::test(start_paused = true)]
    async fn an_end_that_shares_no_quest_with_a_leaving_machine_keeps_it_on_its_word() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut lines, mut far) = skiff_declaring(dir.path(), &declares(true), false);
        let leaving = crate::declared::Declared {
            leaves_at: Some(jiff::Timestamp::now()),
            ..declares(true)
        };
        let mut said = tern_opening(Some(leaving));
        said.push(Frame::HandedOver);
        let shared = shares_once_said(&mut lines, &mut far, said, 1).await;
        assert!(
            shared.is_empty(),
            "skiff and tern are both workers, so the link stands and nothing crosses: \
             {shared:?}"
        );
    }

    /// The files `exchange` gives for what the other end asks of it over
    /// `lines`, once it has asked for any.
    async fn files_asked_for(
        lines: &mut tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>,
        exchange: &mut Exchange,
    ) -> Vec<Say> {
        let mut files = Vec::new();
        let asked = tokio::time::timeout(PATIENCE, async {
            while files.is_empty() {
                let line = lines
                    .next_line()
                    .await
                    .expect("the pipe reads")
                    .expect("the other end speaks");
                if let Ok(Frame::Share(say)) = serde_json::from_str::<Frame>(&line) {
                    let answers = exchange.hear(say).expect("the exchange hears");
                    files.extend(
                        answers
                            .into_iter()
                            .filter(|answer| matches!(answer, Say::File { .. })),
                    );
                }
            }
        })
        .await;
        assert!(asked.is_ok(), "the other end asked for a file");
        files
    }

    /// The first line said on this thread holding `words`, once one is.
    async fn said_holding(words: &str) -> String {
        let said = tokio::time::timeout(PATIENCE, async {
            loop {
                let said = crate::lines::said();
                if let Some(line) = said.into_iter().find(|line| line.contains(words)) {
                    return line;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await;
        said.unwrap_or_else(|_| panic!("no line said {words}: {:?}", crate::lines::said()))
    }

    /// That no line said on this thread holds a newline or a turn of
    /// direction raw, either of which another machine's words could put in.
    fn said_whole() {
        let said = crate::lines::said();
        assert!(
            !said
                .iter()
                .any(|line| line.contains('\n') || line.contains('\u{202e}')),
            "a line was said raw: {said:?}"
        );
    }

    // #664's round (F2, F6, F15): no test read a line as it was printed,
    // only the helpers, so a call site put back to raw text still passed.
    // A far machine's name is its own words, and the link says it.
    #[tokio::test]
    async fn a_far_machines_name_is_said_escaped_in_one_line() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (_lines, mut far_writing) = skiff_sharing(top_and_child(dir.path(), None), false);
        says(
            &mut far_writing,
            &[Frame::Hello(Hello {
                facts: false,
                ..realm("ter\nn\u{202e}").hello()
            })],
        )
        .await;
        let line = said_holding("takes no facts").await;
        assert!(
            line.starts_with("ter\\nn\\u{202e} takes no facts"),
            "{line}"
        );
        said_whole();
    }

    // #664's round (F7, F11): a worker's session id the store refuses is
    // named in the line saying so, as printed, not only by its helper.
    #[tokio::test]
    async fn a_workers_session_the_store_refuses_is_said_escaped_in_one_line() {
        let skiff = Memory::default();
        let (_skiff_end, _far_reading, mut far_writing) = skiff_over(
            skiff,
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("tern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                // Its body names another session, so the store refuses it.
                Frame::Presence {
                    session: "a\nkestrel\u{202e}".to_owned(),
                    body: json!({"session": "other", "addresses": ["OTHER1"]}),
                    leases: None,
                    held: None,
                    started_by: None,
                },
            ],
        )
        .await;
        let line = said_holding("a\\nkestrel\\u{202e}").await;
        assert!(line.contains("tern"), "{line}");
        said_whole();
    }

    // #665's round (F3, F6): the line saying the carries couldn't be read
    // as the presence reading gave up was reached by no test. The test owns
    // the clock, as the back-off's test does, so each wait is the link's.
    #[tokio::test(start_paused = true)]
    async fn carries_unread_as_a_reading_gives_up_are_said() {
        let skiff = Memory::default();
        let session = json!({"session": "moved", "addresses": ["MOVED1"]});
        skiff.start_here("moved", session.clone(), true);
        skiff
            .put_told_carries(
                "skiff",
                &[json!({"session": "moved", "to": "t\u{202e}ern"})],
            )
            .expect("skiff's carries told");
        let (_skiff_end, _far_reading, mut far_writing) = skiff_over(
            skiff.clone(),
            |connection| Connection {
                worker: true,
                ..connection
            },
            None,
        );
        says(
            &mut far_writing,
            &[
                Frame::Hello(realm("t\u{202e}ern").hello()),
                Frame::Have {
                    messages: Vec::new(),
                    living: Some(Vec::new()),
                },
                Frame::Presence {
                    session: "moved".to_owned(),
                    body: session,
                    leases: None,
                    held: None,
                    started_by: None,
                },
            ],
        )
        .await;
        // Carried there while it lives here, its word is held among the
        // unkept, judged by carries read whole.
        said_holding("not that machine's session").await;

        // Then presence moves through every reading, so the pass the
        // carries' change brings gives up, and the carries go unread too.
        skiff.move_presence_as_read(true);
        skiff.fail_told_reads(true);
        let line = said_holding("couldn't read the carries").await;
        assert!(line.contains("t\\u{202e}ern's unkept"), "{line}");
        said_whole();
    }

    /// What says a line on the node's own stderr or stdout other than
    /// through `said!`, which escapes it first.
    const RAW: [&str; 8] = [
        "eprintln!(",
        "eprint!(",
        "println!(",
        "print!(",
        "dbg!(",
        "stderr()",
        "stdout()",
        "lines::say(",
    ];

    #[test]
    fn the_link_prints_only_through_said() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/link");
        let mut files: Vec<PathBuf> = std::fs::read_dir(&folder)
            .expect("the link's folder is read")
            .map(|entry| entry.expect("a file of the link's").path())
            .filter(|path| path.extension().is_some_and(|kind| kind == "rs"))
            .collect();
        files.sort();
        assert!(files.len() > 1, "the link's files are found: {files:?}");
        for path in files {
            let file = path.display();
            let source = std::fs::read_to_string(&path).expect("a file of the link's is read");
            let code = source
                .split_once("\n#[cfg(test)]\nmod tests {\n")
                .map_or(source.as_str(), |(code, _)| code);
            let raw: Vec<&str> = code
                .lines()
                .filter(|line| RAW.iter().any(|printing| line.contains(printing)))
                .collect();
            assert!(
                raw.is_empty(),
                "{file} prints other than through said!: {raw:?}"
            );
        }
    }
}
