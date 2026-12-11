//! The worker socket: where the sessions of a worker machine, running as
//! an account of their own, are present and speak on the mesh through the
//! node, rather than writing the mesh's folders, which would let them say
//! anything as anyone. The node answers only that account, keeps each
//! presence under its own process, and judges every message before it is
//! kept, so a worker says to a peer by address or to a group of the
//! mesh's, never the machine's, a whole kind named alone or the
//! receptors' network, hears the groups its presence lists and what
//! the machine's says, and steers nothing. It sprouts a lane below its
//! hold ([`sprout`]), borrows a builder of the machine that made it
//! ([`lend`]) and runs a command on a room beside it ([`run`]), each for
//! the session the kernel's word names, and reads its machine's cells
//! ([`cells`]), or, from a hold the node started looser than strict on a
//! room, the realm ([`reads`]). A node started to say so says a room's
//! reader what its cells want of outside sources ([`wanted`]), takes what
//! it found and says a lane what its cell was told ([`sensed`]).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::UnixStream;
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};

use super::{Processes, Shared, write};
use crate::group::Pattern;
use crate::mesh;
use crate::store::Store;
use crate::wire::{NO_SUCH_ASK, Started};

/// How far from the node's clock a message's time may be, in
/// milliseconds: its sender stamps it as it writes it, a moment before.
const SENT_WITHIN: i64 = 60_000;

/// The most of the latest messages within its reach a watch from a
/// marker is first sent, when it names no count of its own.
const SINCE_AT_MOST: usize = 1000;

/// What a worker's session asks, a line each.
#[derive(Debug, Deserialize)]
enum Asked {
    /// Its presence, as the harness writes its file: first on the
    /// connection that holds it, and again whenever it changes.
    Presence {
        /// The presence.
        presence: Value,
    },
    /// A message, as the harness writes its file, on the connection that
    /// holds its sender's presence.
    Send {
        /// The message.
        message: Value,
    },
    /// The leases its session holds, the whole of them, as the harness
    /// writes them in its holding: on the connection that holds its
    /// presence, and again whenever they change.
    Leases {
        /// Each lease, as the mesh writes one: a list, which the node
        /// asks for itself, so that one that is none is refused in
        /// words a node from before the ask never says.
        #[serde(default)]
        leases: Value,
    },
    /// What of the mesh's folder this node tidies, as its store says
    /// ([`Store::tidies`]), on the connection that holds its presence.
    /// It names nothing, and one that names anything is refused: the
    /// answer is of the node's own folder, whatever an ask names.
    Tidies(serde_json::Map<String, Value>),
    /// An end of the hold `held`, on the connection that holds its
    /// presence, when the session asking runs in it.
    End {
        /// The hold to end, which the session runs in.
        held: String,
    },
    /// An end of whichever hold the asking process runs in, as the
    /// kernel names it, naming none: a fenced session isn't told its
    /// hold's id, and nothing an asker says could prove it anyway. It may
    /// be a connection's first and only ask, so a command a session runs
    /// ends the hold it runs in though it holds no presence.
    EndOwn {},
    /// The program the asker's own hold starts next ([`own::Naming`]).
    AgainOwn(own::Naming),
    /// What `AgainOwn` named for the asker's own hold, taken back
    /// ([`own::named`]), naming none, as `EndOwn` names none.
    UnnameOwn {},
    /// The asker's own hold marked parked by the node ([`own::park`]).
    ParkOwn {},
    /// That hold marked as begun with no tree ([`own::stood`]).
    StoodOwn {},
    /// Who its book says started the asker's hold ([`own::started`]).
    StartedOwn {},
    /// The record its holder keeps of the asker's hold ([`own::held`]).
    HeldOwn {},
    /// A lane sprouted below the hold the asking process runs in, as the
    /// kernel names it, on a connection of its own: its words, and at most
    /// a folder within that hold's tree.
    Sprout(sprout::Sprouting),
    /// An end of a lane its cell sprouted beside ([`sprout::EndStarted`]).
    EndStarted(sprout::EndStarted),
    /// A run on a room beside this one ([`run::Running`]).
    Run(run::Running),
    /// The asker's own seat carried to a room beside this one, as the
    /// first and only ask of a connection of its own ([`carry::Carrying`]).
    CarryOwn(carry::Carrying),
    /// A quest made on this room shared by its node, as the first and
    /// only ask of a connection of its own ([`share::Sharing`]).
    ShareOwn(share::Sharing),
    /// A builder borrowed of the machine this one borrows from, for the
    /// quest the asking process's session says it works on, on a
    /// connection of its own: the kernel names its hold, its presence.
    Lend(lend::Lending),
    /// The cover: the units this machine's cells are taken to sense of
    /// outside sources, as the first and only ask of a connection of
    /// its own, answered only by a node started to say it. It names
    /// nothing, so nothing said narrows or widens what is answered.
    Wanted(serde_json::Map<String, Value>),
    /// What a room's reader found of a source, on a connection of its
    /// own that more of the same may follow, taken only by a node
    /// started to ([`sensed`]).
    Found(sensed::Found),
    /// What the cell at an address was told of what it senses, as the first
    /// and only ask of a connection of its own, for the hold that runs it.
    Sensed(sensed::Read),
    /// As `Sensed`, held open until a record of the cell's own moves.
    SensedWithin(sensed::Read),
    /// The cells of this machine alone, as `mycelium cells` draws them,
    /// for a process the node holds in a hold here, as the first and only
    /// ask of a connection of its own. It names nothing, so a read can't
    /// reach past this machine (ISXEG8, 2 December).
    Cells(serde_json::Map<String, Value>),
    /// The quests this node's store holds, for a process in a hold that
    /// reads the realm, as the first and only ask of a connection of its
    /// own: a page of their index, one's record, or one document of one
    /// ([`hyphae`]).
    Hyphae(hyphae::Asking),
    /// How each session named stands here, as the node's own socket
    /// answers it ([`crate::wire::Request::Stands`]), to any asker.
    Stands(Vec<String>),
    /// The messages its session hears ([`Holding::hears`]), on a
    /// connection of its own.
    Watch {
        /// The session, present through this process, that hears them.
        session: String,
        /// Narrows what is sent to these groups, among those it hears.
        #[serde(default)]
        groups: Option<Pattern>,
        /// The message after which the first state begins.
        #[serde(default)]
        since: Option<String>,
        /// How many of the latest messages the first state holds.
        #[serde(default)]
        recent: Option<usize>,
    },
}

/// What the node answers a worker's ask with, when it is done.
#[derive(Debug, Serialize)]
enum Said {
    /// Its presence is held.
    Present,
    /// Its presence is held, and lists groups that don't count: the
    /// first [`holding::MOST_TOLD`] of them, each with where it was
    /// listed and why, and how many `more` there are. One that lists
    /// none such is answered as before, so a client that reads
    /// `Present` alone reads what it did.
    #[serde(rename = "Present")]
    PresentBut {
        uncounted: Vec<Told>,
        #[serde(skip_serializing_if = "Option::is_none")]
        more: Option<usize>,
    },
    /// Its message is kept, as the node wrote it.
    Sent(Value),
    /// Its leases are kept, as the node wrote its holding.
    Leased,
    /// The kinds of file this node's store tidies, so its harness
    /// needn't; none where it tidies nothing.
    Tidies { kinds: &'static [&'static str] },
    /// Its watch has begun.
    Watching,
    /// The hold it runs in is ending, as it asked: its program ends next.
    Ending,
    /// The hold it runs in, `held`, starts next with what it named.
    Named { held: String },
    /// The hold it runs in, `held`, starts next as if it named nothing.
    Unnamed { held: String },
    /// The hold it runs in is marked parked, as its program would.
    Parked,
    /// The hold it runs in is marked as begun with no tree.
    Stood,
    /// Who started the hold it runs in, as this node's book says.
    StartedOwn(own::Started),
    /// The record of the hold it runs in, as its holder keeps it.
    HeldOwn(crate::hold::Held),
    /// The lane it sprouted started: where it is held, and the address
    /// a session of it is present as where the node waited for one.
    Sprouted(sprout::Lane),
    /// Its seat is told to carry its work for `quest` and end, and
    /// its node carries it on to `to`.
    Carrying { quest: String, to: String },
    /// The lane its cell sprouted beside ended: the room and hold asked.
    Ended(sprout::Ended),
    /// The builder it borrows is being lent, as the machine it borrows
    /// from started the lend.
    Started(Started),
    /// The cells of this machine: the node's realm, and its records of
    /// the sessions here and of this machine, as the daemon interface
    /// lists them; and whether the hold that asked reads the realm
    /// whole ([`reads`]), or why it reads this machine `alone`.
    Cells {
        realm: String,
        sessions: Vec<Value>,
        machines: Vec<Value>,
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        whole: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        alone: Option<String>,
    },
    /// A page of the index of quests: each record as the daemon
    /// interface lists it, the first by id, and how many `more` follow
    /// the last of them.
    Hyphae(hyphae::Page),
    /// One quest's record, and the document asked for of it, if one
    /// was: sent whole, or kept and why.
    Hypha(hyphae::One),
    /// The cover, each unit as written, and nothing of which cell wants one.
    Wanted { units: Vec<String> },
    /// How each session asked of stands here, by its id.
    Stands(BTreeMap<String, crate::wire::Stands>),
}

/// The node's answer to one ask.
type Reply = Result<Said, String>;

/// What a watch hears, each message as the mesh's file holds it.
#[derive(Debug, Serialize)]
enum Heard {
    /// The latest within its reach, oldest first.
    MessagesChanged { messages: Vec<Value> },
    /// One more within its reach.
    Message { message: Value },
}

/// The presences held through the worker socket, by connection.
#[derive(Clone, Default)]
pub(super) struct Holdings(Arc<Mutex<Held>>);

#[derive(Default)]
struct Held {
    next: u64,
    connections: BTreeMap<u64, Connection>,
    /// The sessions whose presence the log last said lists groups
    /// that don't count ([`Holdings::uncounted_rose`]).
    uncounted_said: crate::listed::Said,
    /// When the log last said a watch left as its first state was
    /// read ([`Holdings::watch_left`]).
    watches_left: watch::Left,
    /// When it last said each thing a program below a hold can have
    /// it say of a presence past its connection ([`stands::Paces`]).
    stands_said: stands::Paces,
    /// When a finding was last told of each hold ([`unsaid`]).
    told: unsaid::Paces,
}

/// A connection holding a presence, from the process the kernel names.
#[derive(Default)]
struct Connection {
    pid: i32,
    /// When its process started, as read as the node took it up.
    started: Option<u64>,
    holding: Option<Holding>,
    /// What it has said of the leases its session holds ([`leases`]).
    leased: leases::Leased,
    /// The wake of the hold its process last presented in; whether it
    /// closed and what it held stands ([`stands`]), and when ([`unsaid`]).
    wake: Option<String>,
    stands: bool,
    closed: Option<unsaid::Closed>,
}

impl Holdings {
    fn lock(&self) -> MutexGuard<'_, Held> {
        // Each change is one insert or remove, whole either way.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A new connection from the process `client`, holding nothing yet.
    fn open(&self, (pid, started): (i32, Option<u64>)) -> u64 {
        let mut held = self.lock();
        let id = held.next;
        held.next += 1;
        let connection = held.connections.entry(id).or_default();
        (connection.pid, connection.started) = (pid, started);
        id
    }

    /// Whether `uncounted`, the groups a presence of `session` lists
    /// that don't count, is to be said: it is more than was last said
    /// of the session, and nothing was said of it in the last minute.
    /// It then counts as said, and is remembered by session, not by
    /// connection, so one that connects again and again fills no log.
    /// No more than 64 are said of in a minute, and the one said of
    /// longest ago is forgotten for one past the 64 remembered
    /// ([`crate::listed::Said::rose`]).
    fn uncounted_rose(&self, session: &str, uncounted: usize) -> bool {
        self.lock().uncounted_said.rose(session, [uncounted, 0])
    }

    /// What is said of a watch for `session` that left just now, as
    /// its first state was read ([`watch::Left::says`]): once a minute
    /// a node, whatever the sessions, so a worker that opens watches
    /// and leaves them fills no log.
    fn watch_left(&self, session: &str) -> watch::Leaving {
        (self.lock().watches_left).says(tokio::time::Instant::now(), session)
    }

    /// How many watches left unsaid in the minute now over since a
    /// line was last said, and the session of the last of them, if
    /// any did ([`watch::Left::over`]).
    fn watches_left_unsaid(&self) -> Option<(u64, String)> {
        (self.lock().watches_left).over(tokio::time::Instant::now())
    }

    /// What connection `id` holds.
    fn of(&self, id: u64) -> Option<Holding> {
        self.lock().connections.get(&id)?.holding.clone()
    }

    /// Has connection `id` hold `holding`, unless another holds its
    /// session; what it held before, if anything.
    fn hold(&self, id: u64, holding: Holding) -> Result<Option<Holding>, String> {
        let mut held = self.lock();
        let elsewhere = held.connections.iter().any(|(other, connection)| {
            *other != id
                && connection
                    .holding
                    .as_ref()
                    .is_some_and(|its| its.session == holding.session)
        });
        if elsewhere {
            return Err(format!(
                "{} is present through another connection",
                holding.session
            ));
        }
        let connection = held
            .connections
            .get_mut(&id)
            .ok_or_else(|| "the connection is closed".to_owned())?;
        let holding = holding.after(connection.holding.as_ref());
        Ok(connection.holding.replace(holding))
    }

    /// Has connection `id` hold `was` again, as before a presence not kept.
    fn restore(&self, id: u64, was: Option<Holding>) {
        if let Some(connection) = self.lock().connections.get_mut(&id) {
            connection.holding = was;
        }
    }

    /// Closes connection `id`, with what it held.
    fn close(&self, id: u64) -> Option<Holding> {
        self.lock().connections.remove(&id)?.holding
    }

    /// What `session` holds through a living connection of the process
    /// `client`'s: one of its number and of its start as the node read
    /// each, two unread being the same, so none that took it since.
    fn held_by(&self, client: (i32, Option<u64>), session: &str) -> Option<Holding> {
        // Found before it is copied: a watch asks at each event, with
        // every connection waiting on this lock.
        self.lock()
            .connections
            .values()
            .filter(|one| (one.pid, one.started) == client && !one.stands)
            .filter_map(|connection| connection.holding.as_ref())
            .find(|holding| holding.session == session)
            .cloned()
    }
}

/// Serves one client of the worker socket: a presence and what it sends,
/// or a watch, as its first line asks. A client of any account but the
/// one it `answers`, or one the kernel won't name a process for, is
/// refused.
pub(super) async fn serve<S: Store>(
    stream: UnixStream,
    shared: Shared<S>,
    answers: socket::Answers,
    holdings: Holdings,
) {
    let its = stream.peer_cred().ok().map(|its| (its.uid(), its.pid()));
    let (reading, mut writing) = stream.into_split();
    let pid = match socket::client(answers.uid, its) {
        Ok(pid) => pid,
        Err(why) => {
            // A client that hung up already hears nothing either way.
            let _ = write(&mut writing, &Reply::Err(why.to_owned())).await;
            return;
        }
    };
    // When it started, read before it says anything, so a process that
    // later takes its number isn't read as it ([`reads`]).
    let client = (pid, super::start_taken(pid, &shared.processes, "worker"));
    let mut lines = BufReader::new(reading).lines();
    let Ok(Some(line)) = lines.next_line().await else {
        return;
    };
    if let Some(read) = reads::First::of(&line) {
        return reads::keep(read, &shared, client, lines, writing).await;
    }
    match serde_json::from_str::<Asked>(&line) {
        Ok(Asked::Presence { presence }) => {
            let present = Present {
                shared: &shared,
                holdings: &holdings,
                id: holdings.open(client),
                pid,
                started: client.1,
            };
            present.keep(presence, lines, writing).await;
        }
        Ok(Asked::Watch {
            session,
            groups,
            since,
            recent,
        }) => {
            let Some(holding) = holdings.held_by(client, &session) else {
                let refused: Reply = Err(format!(
                    "{session} isn't present through this process, so it watches nothing"
                ));
                let _ = write(&mut writing, &refused).await;
                return;
            };
            let watch = Watch {
                holding,
                client,
                groups,
                since,
            };
            let recent = recent.unwrap_or(watch.since.as_ref().map_or(0, |_| SINCE_AT_MOST));
            watch.keep(&shared, &holdings, recent, lines, writing).await;
        }
        Ok(Asked::EndOwn {}) => own::tell_ending(&shared, client, writing).await,
        Ok(
            asked @ (Asked::AgainOwn(_)
            | Asked::UnnameOwn {}
            | Asked::ParkOwn {}
            | Asked::StoodOwn {}
            | Asked::HeldOwn {}),
        ) => {
            let _ = write(&mut writing, &own::named(&shared, client, &asked)).await;
        }
        Ok(Asked::StartedOwn {}) => own::tell_started(&shared, client, writing).await,
        Ok(Asked::Sprout(asked)) => {
            let reply = sprout::sprout(&shared, client, &asked)
                .await
                .map(|started| Said::Sprouted(started.into()));
            let _ = write(&mut writing, &reply).await;
        }
        Ok(Asked::EndStarted(asked)) => sprout::ended(&shared, client, &asked, writing).await,
        Ok(Asked::Run(asked)) => run::run(&shared, client, asked, lines, writing).await,
        Ok(Asked::CarryOwn(asked)) => holdings.carry(&shared, client, asked, writing).await,
        Ok(Asked::ShareOwn(asked)) => share::answer(&shared, client, asked, writing).await,
        Ok(Asked::Cells(named)) => {
            let _ = write(&mut writing, &cells::here(&shared, client, &named)).await;
        }
        Ok(Asked::Hyphae(asking)) => hyphae::answer(&shared, client, asking, writing).await,
        Ok(Asked::Stands(asked)) => stands::tell(&shared, &asked, writing).await,
        Ok(Asked::Wanted(named)) => {
            let _ = write(&mut writing, &wanted::here(&shared, answers.senses, &named)).await;
        }
        Ok(asked @ (Asked::Found(_) | Asked::Sensed(_) | Asked::SensedWithin(_))) => {
            sensed::keep(asked, &shared, answers.senses, client, lines, writing).await;
        }
        Ok(Asked::Lend(asked)) => {
            let reply = lend::lend(&shared, client, &asked).await.map(Said::Started);
            let _ = write(&mut writing, &reply).await;
        }
        Ok(Asked::Send { .. } | Asked::End { .. } | Asked::Leases { .. } | Asked::Tidies(_)) => {
            let refused: Reply = Err("a connection opens with a presence or a watch".to_owned());
            let _ = write(&mut writing, &refused).await;
        }
        Err(error) => {
            let refused: Reply = Err(format!("{NO_SUCH_ASK}: {error}"));
            let _ = write(&mut writing, &refused).await;
        }
    }
}

/// A connection holding a presence.
struct Present<'a, S: Store> {
    shared: &'a Shared<S>,
    holdings: &'a Holdings,
    id: u64,
    /// The process the kernel names at the connection's other end.
    pid: i32,
    /// When that process started, as read when it connected.
    started: Option<u64>,
}

impl<S: Store> Present<'_, S> {
    /// Holds `presence`, then answers each ask after it in turn, until the
    /// client hangs up, when its presence is let go or stands for its
    /// hold ([`Self::leave`]). One whose first presence is refused is
    /// closed, holding nothing but what it took over.
    async fn keep(
        &self,
        presence: Value,
        mut lines: tokio::io::Lines<BufReader<OwnedReadHalf>>,
        mut writing: OwnedWriteHalf,
    ) {
        let first = self.be(presence);
        let held = first.is_ok();
        if write(&mut writing, &first).await.is_ok() && held {
            while let Ok(Some(line)) = lines.next_line().await {
                let mut ending = None;
                let reply = match serde_json::from_str::<Asked>(&line) {
                    Ok(Asked::Presence { presence }) => self.be(presence),
                    Ok(Asked::Send { message }) => self.send(&message),
                    Ok(Asked::Leases { leases }) => self.lease(&leases),
                    Ok(Asked::Tidies(named)) if !named.is_empty() => {
                        Err("an ask of what the node tidies names nothing".to_owned())
                    }
                    Ok(Asked::Tidies(_)) => Ok(Said::Tidies {
                        kinds: self.shared.store.tidies(),
                    }),
                    Ok(Asked::End { held }) => {
                        let owned = self.own_hold(&held);
                        if owned.is_ok() {
                            ending = Some(held);
                        }
                        owned.map(|()| Said::Ending)
                    }
                    Ok(Asked::EndOwn {}) => {
                        let (client, shared) = ((self.pid, self.started), self.shared);
                        let (reply, its) = own::ending(&shared.held, client, &shared.processes);
                        ending = its;
                        reply
                    }
                    Ok(Asked::ParkOwn {}) => own::park(self.shared, (self.pid, self.started)),
                    Ok(Asked::StoodOwn {}) => own::stood(self.shared, (self.pid, self.started)),
                    Ok(Asked::StartedOwn {}) => own::started(self.shared, (self.pid, self.started)),
                    Ok(Asked::HeldOwn {}) => own::held(self.shared, (self.pid, self.started)),
                    Ok(Asked::Stands(asked)) => stands::asked(self.shared, &asked),
                    Ok(
                        Asked::Watch { .. } | Asked::Cells(_) | Asked::Hyphae(_) | Asked::Wanted(_),
                    ) => Err("a watch or a read is asked on a connection of its own".to_owned()),
                    Ok(Asked::Found(_) | Asked::Sensed(_) | Asked::SensedWithin(_)) => {
                        Err("what cells sense is asked on a connection of its own".to_owned())
                    }
                    Ok(Asked::CarryOwn(_) | Asked::ShareOwn(_)) => {
                        Err("a seat's carry of itself or its share opens a connection".to_owned())
                    }
                    Ok(
                        Asked::Sprout(_)
                        | Asked::EndStarted(_)
                        | Asked::Run(_)
                        | Asked::Lend(_)
                        | Asked::AgainOwn(_)
                        | Asked::UnnameOwn {},
                    ) => Err(
                        "a sprout, its end, a lend, a run or naming opens a connection".to_owned(),
                    ),
                    Err(_) if reads::First::of(&line).is_some() => {
                        Err("a watch or a read is asked on a connection of its own".to_owned())
                    }
                    Err(error) => Err(format!("{NO_SUCH_ASK}: {error}")),
                };
                // The end is answered before it begins, since the session
                // asking is told to end with its program, and may hear
                // nothing after.
                let answered = write(&mut writing, &reply).await.is_ok();
                if let Some(held) = ending {
                    own::end(&self.shared.held, held).await;
                }
                if !answered {
                    break;
                }
            }
        }
        self.leave();
    }

    /// Holds `presence` as this connection's, in place of any it held,
    /// unless its session or a name it answers to is another's.
    fn be(&self, presence: Value) -> Reply {
        // Before anything refuses it: what it says of its fence holds.
        reads::latch(self.shared, (self.pid, self.started), &presence);
        let (holding, uncounted) = holding::judged(&presence)?;
        // What stands for its hold is settled before it is judged, so
        // the session it takes over reads as its own.
        let wake = self.hold();
        self.take_over(wake.as_deref(), &holding.session);
        let before = self.holdings.of(self.id);
        let ours = |session: &str| before.as_ref().is_some_and(|its| its.session == session);
        let taken = self
            .shared
            .store
            .presences()
            .into_iter()
            .filter(|other| other.elsewhere.is_some() || !ours(&other.session))
            .filter(|other| other.lives || stands::holds_parked(other, &holding.session))
            .find_map(|other| {
                let name = names(&other.session, &other.body)
                    .into_iter()
                    .find(|name| {
                        holding
                            .names
                            .iter()
                            .any(|said| said.eq_ignore_ascii_case(name))
                    })?;
                Some((name, ours(&other.session).then_some(other.session)))
            });
        if let Some((name, its_own)) = taken {
            if let Some(session) = its_own {
                // The session it holds reads as another machine's, so
                // the node no longer agrees this connection is it. The
                // store lets go first, so no other connection's presence
                // of it, taken once the hold ends, is let go for this.
                if let Err(error) = self.shared.store.remove_own_presence(&session) {
                    said!("a worker's presence of {session} couldn't be let go: {error}");
                }
                self.unlease(&session);
                self.holdings.restore(self.id, None);
                said!("a worker's hold of {session} ended: it reads as another machine's");
            }
            return Err(format!(
                "{name} is a session living or parked here or elsewhere, so a worker can't be it"
            ));
        }
        let mut body = presence;
        if let Some(fields) = body.as_object_mut() {
            // What only the node, or a link, says of a presence. Its wake
            // names its hold, so a session's own word for it could claim
            // another's hold and that hold's starter.
            for kept in [
                "owner",
                "machine",
                "unreachableSince",
                "heldAs",
                "startedByAs",
                "wake",
            ] {
                fields.remove(kept);
            }
            if let Some(wake) = &wake {
                fields.insert("wake".to_owned(), Value::String(wake.clone()));
            }
        }
        if body.get("groups").is_some() {
            // Kept as the node counts them, so the link, which carries a
            // group's words to a session by the presence kept, and the
            // session's watch agree on which it is in, and no list the
            // link reads is longer than the watch's.
            body["groups"] = serde_json::json!(holding.groups);
        }
        let session = holding.session.clone();
        let was = self.holdings.hold(self.id, holding)?;
        if let Err(error) = self.shared.store.put_own_presence(&session, &body) {
            let anothers = crate::store::anothers(&error);
            if anothers && was.as_ref().is_some_and(|was| was.session == session) {
                // Its file says the session is another's, so the node no
                // longer agrees this connection is it: the hold ends as
                // it would with the connection, and its next presence is
                // judged as a first one. The store let go of what it
                // kept as it refused, so the two end together. A refusal
                // of the same kind that isn't this verdict, as a folder
                // the account may not write gives, ends nothing.
                self.unlease(&session);
                self.holdings.restore(self.id, None);
                stands::unmark(wake.as_deref(), &session);
                said!("a worker's hold of {session} ended: {error}");
            } else {
                // Any other refusal says nothing of whose the session
                // is, and one of a session it didn't hold ends no hold:
                // what it held stays held, as its file still says.
                self.holdings.restore(self.id, was);
            }
            return Err(format!("the presence of {session} isn't kept: {error}"));
        }
        // Woken and kept as its program says it, it is none kept for a
        // park: a mark spent before this left a park no node took up.
        stands::unmark(wake.as_deref(), &session);
        if let Some(was) = was.filter(|was| was.session != session) {
            self.unlease(&was.session);
            if let Err(error) = self.shared.store.remove_own_presence(&was.session) {
                said!(
                    "a worker's presence of {} couldn't be let go: {error}",
                    was.session
                );
            }
        }
        if self.holdings.uncounted_rose(&session, uncounted.count) {
            said!(
                "a worker's presence of {session} lists {} groups that don't count, the \
                 first of them {}; the presence kept lists none of them, so a link \
                 carries the session nothing by them, and it hears what is said to one \
                 only where it hears it by another",
                uncounted.count,
                uncounted.shown.join(", ")
            );
        }
        if uncounted.told.is_empty() {
            return Ok(Said::Present);
        }
        Ok(Said::PresentBut {
            more: Some(uncounted.count - uncounted.told.len()).filter(|more| *more > 0),
            uncounted: uncounted.told,
        })
    }

    /// Keeps `message`, sent by the session this connection holds, as the
    /// node writes it again, when a worker may say it.
    fn send(&self, message: &Value) -> Reply {
        let holding = self
            .holdings
            .of(self.id)
            .ok_or_else(|| "no presence is held on this connection".to_owned())?;
        let now = jiff::Timestamp::now().as_millisecond();
        let (id, body) = rebuilt(message, &holding, self.pid, now)?;
        let store = &self.shared.store;
        if store.message(&id).is_some() {
            return Err(format!(
                "{id} is said already, and a worker can't write over it"
            ));
        }
        if let Some(steers) = mesh::steers(&body, |earlier| store.message(earlier)) {
            // What the machine's group says is heard on a watch, and
            // an answer naming it stays the machine's, so it is told
            // the one way left to answer: asked of the message it
            // answers, never read from the refusal's words.
            let machines = (body.get("re").and_then(Value::as_str))
                .and_then(|answered| store.message(answered))
                .is_some_and(|answered| mesh::to_machine(&answered));
            let answered = if machines {
                "; what the whole machine hears is answered by a message of its own, by \
                 address, naming none it answers"
            } else {
                ""
            };
            return Err(format!(
                "{id} is {steers}, which a worker can't say{answered}"
            ));
        }
        match store.put_message(&id, &body) {
            Ok(true) => Ok(Said::Sent(body)),
            Ok(false) => Err(format!(
                "{id} is said already, and a worker can't write over it"
            )),
            Err(error) => Err(format!("the store refused {id}: {error}")),
        }
    }
}

// Declared where their code stood, apart from the modules below, which
// main changes as this does.
mod holding;
#[cfg(test)]
use holding::holding_of;
use holding::{Holding, Told, names};

mod message;
#[cfg(test)]
use message::id_parts;
use message::rebuilt;

mod watch;
#[cfg(test)]
use crate::record::Message;
use watch::Watch;

pub(super) mod carry;
mod cells;
mod hyphae;
mod leases;
mod lend;
mod own;
mod reads;
pub(super) mod rouse;
mod run;
mod sensed;
mod share;
mod socket;
mod sprout;
pub(super) mod stands;
mod unsaid;
mod wanted;

pub(super) use own::{reads_starts, still_the_asker};
pub(super) use sprout::end_orphans;

pub use socket::Worker;
pub(super) use socket::{Listening, accept, bind};

#[cfg(test)]
pub(super) mod tests;
