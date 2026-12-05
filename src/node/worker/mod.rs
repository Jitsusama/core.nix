//! The worker socket: where the sessions of a worker machine, running as
//! an account of their own, are present and speak on the mesh through the
//! node, rather than writing the mesh's folders, which would let them say
//! anything as anyone. The node answers only that account, keeps each
//! presence under its own process, and judges every message before it is
//! kept, so a worker says to a peer by address or to a group of the
//! mesh's, never the machine's, a whole kind named alone or the
//! receptors' network, hears the groups its presence lists and what
//! the machine's says, and steers nothing.
//! Its starts are a lane sprouted below the hold it runs
//! in ([`sprout`]) and a builder borrowed of the machine that made it
//! ([`lend`]), each asked by the session the kernel's word names, and it
//! reads its own machine's cells ([`cells`]), or, from a hold the node
//! started looser than strict on a room, the realm ([`reads`]).

use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::UnixStream;
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};

use super::{Processes, Shared, WATCH_PATIENCE, write};
use crate::forage;
use crate::group::{Group, Pattern};
use crate::mesh;
use crate::record::Message;
use crate::store::Store;
use crate::wire::{Event, Started};

/// How far from the node's clock a message's time may be, in
/// milliseconds: its sender stamps it as it writes it, a moment before.
const SENT_WITHIN: i64 = 60_000;

/// The most of the latest messages a watch from a marker looks through,
/// when it names no count of its own.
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
    /// A lane sprouted below the hold the asking process runs in, as the
    /// kernel names it, on a connection of its own: its words, and at most
    /// a folder within that hold's tree.
    Sprout(sprout::Sprouting),
    /// A builder borrowed of the machine this one borrows from, for the
    /// quest the asking process's session says it works on, on a
    /// connection of its own: the kernel names its hold, its presence.
    Lend(lend::Lending),
    /// The cells of this machine alone, as `mycelium cells` draws them,
    /// for a process the node holds in a hold here, as the first and only
    /// ask of a connection of its own. It names nothing, so a read can't
    /// reach past this machine (ISXEG8, 2 December).
    Cells(serde_json::Map<String, Value>),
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
    /// first [`holding::MOST_TOLD`] of them, each with why, and how many `more`
    /// there are. One that lists none such is answered as before, so
    /// a client that reads `Present` alone reads what it did.
    #[serde(rename = "Present")]
    PresentBut {
        uncounted: Vec<Uncounted>,
        #[serde(skip_serializing_if = "Option::is_none")]
        more: Option<usize>,
    },
    /// Its message is kept, as the node wrote it.
    Sent(Value),
    /// Its watch has begun.
    Watching,
    /// The hold it runs in is ending, as it asked: its program is told
    /// to end next.
    Ending,
    /// The lane it sprouted started, held on `machine` as `held`.
    Sprouted { machine: String, held: String },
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
    /// that don't count, the latest [`UNCOUNTED_KEPT`], each with how
    /// many it said and when ([`Holdings::uncounted_rose`]).
    uncounted_said: VecDeque<(String, usize, tokio::time::Instant)>,
}

/// How many sessions the log's word of groups that don't count is
/// remembered for.
const UNCOUNTED_KEPT: usize = 64;

/// How long the log leaves that word unsaid of a session once it has
/// said it.
const UNCOUNTED_AGAIN: std::time::Duration = std::time::Duration::from_secs(60);

/// A connection holding a presence, from the process the kernel names.
struct Connection {
    pid: i32,
    holding: Option<Holding>,
}

impl Holdings {
    fn lock(&self) -> MutexGuard<'_, Held> {
        // Each change is one insert or remove, whole either way.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A new connection from `pid`, holding nothing yet.
    fn open(&self, pid: i32) -> u64 {
        let mut held = self.lock();
        let id = held.next;
        held.next += 1;
        let connection = Connection { pid, holding: None };
        held.connections.insert(id, connection);
        id
    }

    /// Whether `uncounted`, the groups a presence of `session` lists
    /// that don't count, is to be said: it is more than was last said
    /// of the session, and nothing was said of it in the last minute.
    /// It then counts as said. So a session whose count comes and
    /// goes at each presence fills no log, and nor does one that
    /// lists one more each time or connects again and again, since
    /// what was said is remembered by session, not by connection.
    fn uncounted_rose(&self, session: &str, uncounted: usize) -> bool {
        let mut held = self.lock();
        let now = tokio::time::Instant::now();
        let said = (held.uncounted_said.iter_mut()).find(|(of, _, _)| of == session);
        if let Some((_, said, when)) = said {
            let rose = uncounted > *said && now.duration_since(*when) >= UNCOUNTED_AGAIN;
            if rose {
                (*said, *when) = (uncounted, now);
            }
            return rose;
        }
        if uncounted == 0 {
            return false;
        }
        if held.uncounted_said.len() >= UNCOUNTED_KEPT {
            held.uncounted_said.pop_front();
        }
        (held.uncounted_said).push_back((session.to_owned(), uncounted, now));
        true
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
        Ok(connection.holding.replace(holding))
    }

    /// Has connection `id` hold `was` again, as it did before a presence
    /// that couldn't be kept.
    fn restore(&self, id: u64, was: Option<Holding>) {
        if let Some(connection) = self.lock().connections.get_mut(&id) {
            connection.holding = was;
        }
    }

    /// Closes connection `id`, with what it held.
    fn close(&self, id: u64) -> Option<Holding> {
        self.lock().connections.remove(&id)?.holding
    }

    /// What `session` holds through a connection of process `pid`'s.
    fn held_by(&self, pid: i32, session: &str) -> Option<Holding> {
        // Found before it is copied: a watch asks at each event, with
        // every connection waiting on this lock.
        self.lock()
            .connections
            .values()
            .filter(|connection| connection.pid == pid)
            .filter_map(|connection| connection.holding.as_ref())
            .find(|holding| holding.session == session)
            .cloned()
    }
}

/// Serves one client of the worker socket: a presence and what it sends,
/// or a watch, as its first line asks. A client of any account but
/// `uid`'s, or one the kernel won't name a process for, is refused.
pub(super) async fn serve<S: Store>(
    stream: UnixStream,
    shared: Shared<S>,
    uid: u32,
    holdings: Holdings,
) {
    let its = stream.peer_cred().ok().map(|its| (its.uid(), its.pid()));
    let (reading, mut writing) = stream.into_split();
    let pid = match socket::client(uid, its) {
        Ok(pid) => pid,
        Err(why) => {
            // A client that hung up already hears nothing either way.
            let _ = write(&mut writing, &Reply::Err(why.to_owned())).await;
            return;
        }
    };
    // When it started, read before it says anything, so a process that
    // later takes its number isn't read as it ([`reads`]).
    let client = (pid, super::started_at(Some(pid), &shared.processes));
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
                id: holdings.open(pid),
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
            let Some(holding) = holdings.held_by(pid, &session) else {
                let refused: Reply = Err(format!(
                    "{session} isn't present through this process, so it watches nothing"
                ));
                let _ = write(&mut writing, &refused).await;
                return;
            };
            let watch = Watch {
                holding,
                pid,
                groups,
                since,
            };
            let recent = recent.unwrap_or(if watch.since.is_some() {
                SINCE_AT_MOST
            } else {
                0
            });
            watch.keep(&shared, &holdings, recent, lines, writing).await;
        }
        Ok(Asked::EndOwn {}) => {
            let its = own::hold_of(&shared.held, pid, &shared.processes);
            let reply = its.as_ref().map(|_| Said::Ending).map_err(Clone::clone);
            if write(&mut writing, &reply).await.is_ok()
                && let Ok(held) = its
            {
                own::end(&shared.held, held).await;
            }
        }
        Ok(Asked::Sprout(asked)) => {
            let reply = sprout::sprout(&shared, pid, &asked)
                .await
                .map(|started| Said::Sprouted {
                    machine: started.machine,
                    held: started.held,
                });
            let _ = write(&mut writing, &reply).await;
        }
        Ok(Asked::Cells(named)) => {
            let reply = cells::here(&shared, client, &named);
            let _ = write(&mut writing, &reply).await;
        }
        Ok(Asked::Lend(asked)) => {
            let reply = lend::lend(&shared, pid, &asked).await.map(Said::Started);
            let _ = write(&mut writing, &reply).await;
        }
        Ok(Asked::Send { .. } | Asked::End { .. }) => {
            let refused: Reply = Err("a connection opens with a presence or a watch".to_owned());
            let _ = write(&mut writing, &refused).await;
        }
        Err(error) => {
            let refused: Reply = Err(format!("not an ask of the worker socket: {error}"));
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
    /// client hangs up, when its presence is let go. One whose first
    /// presence is refused is closed, holding nothing.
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
                    Ok(Asked::End { held }) => {
                        let owned = self.own_hold(&held);
                        if owned.is_ok() {
                            ending = Some(held);
                        }
                        owned.map(|()| Said::Ending)
                    }
                    Ok(Asked::EndOwn {}) => {
                        let its = own::hold_of(&self.shared.held, self.pid, &self.shared.processes);
                        its.map(|held| {
                            ending = Some(held);
                            Said::Ending
                        })
                    }
                    Ok(Asked::Watch { .. } | Asked::Cells(_)) => {
                        Err("a watch or a read is asked on a connection of its own".to_owned())
                    }
                    Ok(Asked::Sprout(_) | Asked::Lend(_)) => {
                        Err("a sprout or a lend is asked on a connection of its own".to_owned())
                    }
                    Err(_) if reads::First::of(&line).is_some() => {
                        Err("a watch or a read is asked on a connection of its own".to_owned())
                    }
                    Err(error) => Err(format!("not an ask of the worker socket: {error}")),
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
        if let Some(holding) = self.holdings.close(self.id)
            && let Err(error) = self.shared.store.remove_own_presence(&holding.session)
        {
            said!(
                "a worker's presence of {} couldn't be let go: {error}",
                holding.session
            );
        }
    }

    /// Holds `presence` as this connection's, in place of any it held,
    /// unless its session or a name it answers to is another's.
    fn be(&self, presence: Value) -> Reply {
        // Before anything refuses it: what it says of its fence holds.
        reads::latch(self.shared, (self.pid, self.started), &presence);
        let mut holding = holding_of(&presence)?;
        let before = self.holdings.of(self.id);
        let ours = |session: &str| before.as_ref().is_some_and(|its| its.session == session);
        let taken = self
            .shared
            .store
            .presences()
            .into_iter()
            .filter(|other| other.elsewhere.is_some() || !ours(&other.session))
            .filter(|other| other.lives || parked(&other.body))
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
            if let Some(wake) = own::wake_of(&self.shared.held, self.pid, &self.shared.processes) {
                fields.insert("wake".to_owned(), Value::String(wake));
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
        let (uncounted, dropped) = (holding.uncounted, holding.dropped.join(", "));
        let told = std::mem::take(&mut holding.told);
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
                self.holdings.restore(self.id, None);
                said!("a worker's hold of {session} ended: {error}");
            } else {
                // Any other refusal says nothing of whose the session
                // is, and one of a session it didn't hold ends no hold:
                // what it held stays held, as its file still says.
                self.holdings.restore(self.id, was);
            }
            return Err(format!("the presence of {session} isn't kept: {error}"));
        }
        if let Some(was) = was.filter(|was| was.session != session)
            && let Err(error) = self.shared.store.remove_own_presence(&was.session)
        {
            said!(
                "a worker's presence of {} couldn't be let go: {error}",
                was.session
            );
        }
        if self.holdings.uncounted_rose(&session, uncounted) {
            said!(
                "a worker's presence of {session} lists {uncounted} groups that don't count, \
                 {dropped} first: past the first {MOST_GROUPS}, longer than {LONGEST_GROUP} \
                 bytes, a peer's own, or of no shape the mesh reads; the presence kept \
                 lists none of them, so what is said to one isn't carried to it or heard \
                 through its watch"
            );
        }
        if told.is_empty() {
            return Ok(Said::Present);
        }
        Ok(Said::PresentBut {
            more: Some(uncounted - told.len()).filter(|more| *more > 0),
            uncounted: told,
        })
    }

    /// Refuses an end of `held` unless this connection holds a presence
    /// and its process runs in that hold's program here, so a worker's
    /// session ends only the hold it runs in, never another's: what its
    /// presence says proves nothing, since the session writes it.
    fn own_hold(&self, held: &str) -> Result<(), String> {
        let holding = self
            .holdings
            .of(self.id)
            .ok_or_else(|| "no presence is held on this connection".to_owned())?;
        let holds = crate::hold::held(&self.shared.held);
        super::runs_in(&holds, held, self.pid, &self.shared.processes)
            .map_err(|why| format!("{} can't end {held}: {why}", holding.session))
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

/// The names a presence of `session` saying `body` answers to: its id and
/// each address it lists.
fn names(session: &str, body: &Value) -> Vec<String> {
    let mut names = forage::addresses(body.get("addresses").unwrap_or(&Value::Null));
    names.push(session.to_owned());
    names
}

/// Whether a presence says its session is parked, to be started again
/// for what is sent it.
fn parked(body: &Value) -> bool {
    body.get("state").and_then(Value::as_str) == Some("parked")
}

// Declared where their code stood, apart from the modules below, which
// main changes as this does.
mod holding;
use holding::{Holding, LONGEST_GROUP, MOST_GROUPS, Uncounted, holding_of};

mod message;
#[cfg(test)]
use message::id_parts;
use message::rebuilt;

/// A watch of the messages within a worker's session's reach.
struct Watch {
    holding: Holding,
    pid: i32,
    groups: Option<Pattern>,
    since: Option<String>,
}

impl Watch {
    /// Sends the latest `recent` messages within its reach, after its
    /// marker if it names one, then each new one, until the client says
    /// anything more, hangs up or falls behind, or the session is no
    /// longer present through its process.
    async fn keep<S: Store>(
        mut self,
        shared: &Shared<S>,
        holdings: &Holdings,
        recent: usize,
        mut lines: tokio::io::Lines<BufReader<OwnedReadHalf>>,
        mut writing: OwnedWriteHalf,
    ) {
        let watching: Reply = Ok(Said::Watching);
        if write(&mut writing, &watching).await.is_err() {
            return;
        }
        let (id, mut events) = shared.watch(Some(&Pattern::everything()), recent);
        loop {
            tokio::select! {
                event = events.recv() => {
                    let Some(event) = event else { break };
                    // Judged by what the session holds now, so a group it
                    // joined since the watch began is heard.
                    let Some(holding) = holdings.held_by(self.pid, &self.holding.session) else {
                        break;
                    };
                    self.holding = holding;
                    let Some(heard) = self.heard(&event, |id| shared.store.message(id)) else {
                        continue;
                    };
                    let written =
                        tokio::time::timeout(WATCH_PATIENCE, write(&mut writing, &heard)).await;
                    if !matches!(written, Ok(Ok(()))) {
                        break;
                    }
                }
                // Anything it sends, or its hanging up, ends the watch.
                _ = lines.next_line() => break,
            }
        }
        shared.unwatch(id);
    }

    /// What the watch hears of `event`, each message as `file` reads it:
    /// nothing of sessions, nor of a message beyond its reach.
    fn heard(&self, event: &Event, file: impl Fn(&str) -> Option<Value>) -> Option<Heard> {
        let hears = |message: &Message| self.reaches(message) || self.answers(message, &file);
        match event {
            Event::MessagesChanged { messages } => Some(Heard::MessagesChanged {
                messages: messages
                    .iter()
                    .filter(|message| self.after(message) && hears(message))
                    .filter_map(|message| file(&message.id))
                    .collect(),
            }),
            Event::Message { message } if hears(message) => {
                file(&message.id).map(|message| Heard::Message { message })
            }
            _ => None,
        }
    }

    /// Whether `message` goes to a group the session hears
    /// ([`Holding::hears`]), and that the watch asked for, if it asked.
    fn reaches(&self, message: &Message) -> bool {
        (message.groups.iter()).any(|group| self.holding.hears(group) && self.asked(group))
    }

    /// Whether the watch asked for `group`, or for none.
    fn asked(&self, group: &Group) -> bool {
        (self.groups.as_ref()).is_none_or(|groups| groups.matches(group))
    }

    /// Whether `message` ends a hold the machine's group said, as
    /// `file` reads the message it answers, wherever the answer goes,
    /// and the watch asked for the machine's group or for none: a
    /// session that heard the hold hears its end. Any other answer to
    /// what the machine's group said is heard only where it goes, so
    /// a reply between two other sessions stays theirs, and only the
    /// end of a hold costs a read of the message it answers.
    fn answers(&self, message: &Message, file: impl Fn(&str) -> Option<Value>) -> bool {
        if !message.ends_hold {
            return false;
        }
        (message.re.as_deref())
            .and_then(file)
            .and_then(|answered| mesh::message(&answered))
            .is_some_and(|answered| {
                (answered.groups.iter())
                    .any(|group| mesh::machine_wide(&mesh::target_for(group)) && self.asked(group))
            })
    }

    /// Whether `message` comes after the watch's marker: a later time, or
    /// the same time and a later id, so a marker the node doesn't hold
    /// starts from its time.
    fn after(&self, message: &Message) -> bool {
        let Some(since) = &self.since else {
            return true;
        };
        let time = |id: &str| {
            id.split_once('-')
                .and_then(|(millis, _)| millis.parse::<i64>().ok())
        };
        (time(&message.id), message.id.as_str()) > (time(since), since.as_str())
    }
}

mod cells;
mod lend;
mod own;
mod reads;
mod socket;
mod sprout;

pub(super) use sprout::end_orphans;

pub use socket::Worker;
pub(super) use socket::{Listening, accept, bind};

#[cfg(test)]
mod tests;
