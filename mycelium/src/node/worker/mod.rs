//! The worker socket: where the sessions of a worker machine, running as
//! an account of their own, are present and speak on the mesh through the
//! node, rather than writing the mesh's folders, which would let them say
//! anything as anyone. The node answers only that account, keeps each
//! presence under its own process, and judges every message before it is
//! kept, so a worker says to a peer by address or to a group of the
//! mesh's, never the receptors' network and to the machine's only a
//! hold or its end, hears the groups its presence lists and what
//! the machine's says, and pivots nothing. It sprouts a lane below its
//! hold ([`sprout`]), borrows a builder of the machine that made it
//! ([`lend`]) and runs a command on a worker beside it ([`run`]), each for
//! the session the kernel's word names, and reads its machine's cells
//! ([`cells`]), or, from a hold the node started looser than strict on a
//! worker, the realm ([`reads`]). A node started to say so says a worker's
//! reader what its cells want of outside sources ([`wanted`]), takes what
//! it found and says a lane what its cell was told ([`sensed`]).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::Value;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::UnixStream;
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};

use super::{Processes, Shared, before_read, tends, write};
#[cfg(test)]
use crate::mesh;
use crate::store::Store;
use crate::wire::NO_SUCH_ASK;

/// How far from the node's clock a message's time may be, in
/// milliseconds: its sender stamps it as it writes it, a moment before.
const SENT_WITHIN: i64 = 60_000;

/// The most of the latest messages within its reach a watch from a
/// marker is first sent, when it names no count of its own.
const SINCE_AT_MOST: usize = 1000;

/// Why a connection opening with what only a presence's connection
/// says is refused.
const OPENS_WITH: &str = "a connection opens with a presence or a watch";

/// What an ask that opens a connection of its own is told where it
/// is asked after a presence: a sprout, what its starter asks of
/// it, a lend, a run or a naming.
const OWN_OPENS: &str = "a sprout, its end or carry, a lend, a run or naming opens a connection";

/// What a presence says where this machine's node presents its
/// session itself, as its own process's, so the presence goes when
/// that process does: the node's word of each it keeps so, and no
/// session's, since a presence proves nothing.
const BY_NODE: &str = "byNode";

/// `body`, a presence the node keeps as its own, saying so
/// ([`BY_NODE`]) whatever it said of that.
fn by_node(mut body: Value) -> Value {
    if let Some(fields) = body.as_object_mut() {
        fields.insert(BY_NODE.to_owned(), Value::Bool(true));
    }
    body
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
    /// How often each receptor's source was said ([`receptor_said`]).
    receptors_said: receptor_said::Paced,
    /// When a finding was last told of each hold ([`unsaid`]).
    told: unsaid::Paces,
    /// What the judge of a hold that presents nothing keeps beside
    /// each close ([`unsaid::Judge`]).
    judge: unsaid::Judge,
    /// How often each hold said each refusal of its harness's today
    /// ([`unlike::Says`]).
    unlike_said: unlike::Says,
    /// The sessions held no more whose presence stands for its last
    /// word ([`restarts::LastWords`]).
    last_words: restarts::LastWords,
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
    /// When that hold began, as read while its process presented
    /// there ([`carried_from`]).
    began: Option<jiff::Timestamp>,
    stands: bool,
    closed: Option<unsaid::Closed>,
    /// The end its session said, held and not written ([`restarts`]).
    ended: Option<restarts::Ended>,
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

/// Serves one client of the worker socket, as the kernel names it
/// ([`serve_named`]).
pub(super) async fn serve<S: Store>(
    stream: UnixStream,
    shared: Shared<S>,
    answers: socket::Answers,
    holdings: Holdings,
) {
    let its = stream.peer_cred().ok().map(|its| (its.uid(), its.pid()));
    serve_named(stream, shared, answers, holdings, its).await;
}

/// Serves one client of the worker socket, which the kernel names
/// `its`, by its account and its process. A client of an account the
/// machine's declaration names for programs is served that account's
/// two asks ([`socket::Program`]), and one of the account the socket
/// `answers` as a session's process is ([`serve_session`]). One of
/// any other account, or one the kernel won't name a process for, is
/// refused.
async fn serve_named<S: Store>(
    stream: UnixStream,
    shared: Shared<S>,
    answers: socket::Answers,
    holdings: Holdings,
    its: Option<(u32, Option<i32>)>,
) {
    let (reading, mut writing) = stream.into_split();
    let lines = BufReader::new(reading).lines();
    if let Some(program) = socket::Program::of(&shared, answers.uid, its) {
        return program.keep(&shared, lines, writing).await;
    }
    match socket::client(answers.uid, its) {
        Ok(pid) => serve_session(shared, answers, holdings, pid, (lines, writing)).await,
        // A client that hung up already hears nothing either way.
        Err(why) => {
            let _ = write(&mut writing, &Reply::Err(why.to_owned())).await;
        }
    }
}

/// Serves the process `pid` of the account the socket answers: a
/// presence and what it sends, or a watch, as its first line asks.
/// One that asks as a program is refused, since no session says as
/// one ([`socket::no_session_as_a_program`]).
async fn serve_session<S: Store>(
    shared: Shared<S>,
    answers: socket::Answers,
    holdings: Holdings,
    pid: i32,
    (mut lines, mut writing): (tokio::io::Lines<BufReader<OwnedReadHalf>>, OwnedWriteHalf),
) {
    // When it started, read before it says anything, so a process that
    // later takes its number isn't read as it ([`reads`]).
    let client = (pid, super::start_taken(pid, &shared.processes, "worker"));
    let Some(line) = shared.at_start.next(&mut lines, &before_read::WORKER).await else {
        return;
    };
    if let Some(read) = reads::First::of(&line) {
        return reads::keep(read, &shared, client, lines, writing).await;
    }
    if let Some(why) = socket::no_session_as_a_program(&line, &shared.machine) {
        let _ = write(&mut writing, &Reply::Err(why)).await;
        return;
    }
    match asks::opening(line) {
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
            let asked = (session, groups, since, recent);
            open_watch(&shared, &holdings, client, asked, (lines, writing)).await;
        }
        Ok(Asked::EndOwn {}) => own::tell_ending(&shared, client, writing).await,
        Ok(
            asked @ (Asked::AgainOwn(_)
            | Asked::UnnameOwn {}
            | Asked::ParkOwn { .. }
            | Asked::StoodOwn {}
            | Asked::HeldOwn {}
            | Asked::Typed(_)
            | Asked::WasTyped(_)
            | Asked::WasSteered(_)
            | Asked::WasStarted(_)),
        ) => own::tell_named(&shared, client, &asked, writing).await,
        Ok(Asked::StartedOwn {}) => own::tell_started(&shared, client, writing).await,
        Ok(Asked::SproutedOwn(named)) => sprout::tell_own(&shared, client, &named, writing).await,
        Ok(Asked::SendOwn { message }) => holdings.say(&shared, client, &message, writing).await,
        Ok(Asked::Sprout(asked)) => sprout::tell(&shared, client, &asked, writing).await,
        Ok(Asked::Regrow(asked)) => sprout::regrow::tell(&shared, client, &asked, writing).await,
        Ok(Asked::Entries(asked)) => entries::keep(&shared, client, asked, lines, writing).await,
        Ok(Asked::Tends(word)) => tends::keep(&shared, Some(client), word, lines, writing).await,
        Ok(Asked::EndStarted(asked)) => sprout::ended(&shared, client, &asked, writing).await,
        Ok(Asked::CarryStarted(asked)) => {
            sprout::carried::carried(&shared, client, &asked, writing).await;
        }
        Ok(Asked::Run(asked)) => run::run(&shared, client, *asked, lines, writing).await,
        Ok(Asked::CarryOwn(asked)) => holdings.carry(&shared, client, asked, writing).await,
        Ok(Asked::ShareOwn(asked)) => share::answer(&shared, client, asked, writing).await,
        Ok(Asked::Settle(asked)) => holdings.settle_there(&shared, client, asked, writing).await,
        Ok(Asked::Lands(asked)) => holdings.lands_there(&shared, client, asked, writing).await,
        Ok(Asked::Cells(named)) => {
            let _ = write(&mut writing, &cells::here(&shared, client, &named)).await;
        }
        Ok(Asked::Hyphae(asking)) => hyphae::answer(&shared, client, asking, writing).await,
        Ok(Asked::Chemosense(asking)) => chemosense::answer(&shared, client, asking, writing).await,
        Ok(Asked::Stands(asked)) => standing::tell(&shared, &asked, writing).await,
        Ok(Asked::Glimpse(asked)) => glimpse::tell(&shared, client, asked, writing).await,
        Ok(Asked::Wanted(named)) => {
            let _ = write(&mut writing, &wanted::here(&shared, answers.senses, &named)).await;
        }
        Ok(asked @ (Asked::Found(_) | Asked::Sensed(_) | Asked::SensedWithin(_))) => {
            sensed::keep(asked, &shared, answers.senses, client, lines, writing).await;
        }
        Ok(Asked::ReceptorSays(says)) => {
            receptor_said::answer(&shared, &holdings, answers.senses, says, writing).await;
        }
        Ok(Asked::Sense { senses, after }) => {
            sensed::sense((senses, after), &shared, client, (lines, writing)).await;
        }
        Ok(Asked::Senseable(asked)) => sensed::senseable(&asked, &shared, client, writing).await,
        Ok(Asked::Lend(asked)) => lend::answer(&shared, client, &asked, writing).await,
        Ok(Asked::StartsOf(asked)) => starts_of::answer(&shared, client, asked, writing).await,
        Ok(Asked::Moves(asked)) => moves::answer(&shared, client, asked, writing).await,
        Ok(
            Asked::Send { .. }
            | Asked::End { .. }
            | Asked::Leases { .. }
            | Asked::Tidies(_)
            | Asked::Unlike(_),
        ) => {
            let _ = write(&mut writing, &Reply::Err(OPENS_WITH.to_owned())).await;
        }
        Err(error) => {
            let _ = write(&mut writing, &Reply::Err(format!("{NO_SUCH_ASK}: {error}"))).await;
        }
    }
}

/// Opens the watch `asked` by `client`, as its session, the groups it
/// narrows to, its marker and its count: refused when that session
/// isn't present through the client's process.
async fn open_watch<S: Store>(
    shared: &Shared<S>,
    holdings: &Holdings,
    client: (i32, Option<u64>),
    asked: (String, Option<Pattern>, Option<String>, Option<usize>),
    (lines, mut writing): (tokio::io::Lines<BufReader<OwnedReadHalf>>, OwnedWriteHalf),
) {
    let (session, groups, since, recent) = asked;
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
    watch.keep(shared, holdings, recent, lines, writing).await;
}

/// What `asked`, a session's ask of its carry that is the first and
/// only ask of a connection of its own, is answered on one that holds
/// a presence: whether the carry would land, or else to settle one.
fn opens_its_own(asked: &Asked) -> String {
    let lands = matches!(asked, Asked::Lands(_));
    if lands {
        own::lands::OPENS
    } else {
        own::settle::OPENS
    }
    .to_owned()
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
            let before = &before_read::WORKER;
            while let Some(line) = self.shared.at_start.next(&mut lines, before).await {
                let mut ending = None;
                let reply = match serde_json::from_str::<Asked>(&line) {
                    Ok(Asked::Presence { presence }) => self.be(presence),
                    Ok(Asked::Send { message }) => self.send(&message),
                    Ok(Asked::SendOwn { message }) => self.send_own(&message),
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
                    Ok(Asked::ParkOwn { wakes_at }) => {
                        own::park(self.shared, (self.pid, self.started), &wakes_at)
                    }
                    Ok(Asked::StoodOwn {}) => own::stood(self.shared, (self.pid, self.started)),
                    Ok(Asked::StartedOwn {}) => own::started(self.shared, (self.pid, self.started)),
                    Ok(Asked::HeldOwn {}) => own::held(self.shared, (self.pid, self.started)),
                    Ok(Asked::Stands(asked)) => standing::asked(self.shared, &asked),
                    Ok(Asked::Unlike(saying)) => self.says_unlike(&saying),
                    Ok(
                        asked @ (Asked::Typed(_)
                        | Asked::WasTyped(_)
                        | Asked::WasSteered(_)
                        | Asked::WasStarted(_)),
                    ) => self.marks(asked),
                    Ok(
                        Asked::Watch { .. }
                        | Asked::Cells(_)
                        | Asked::Hyphae(_)
                        | Asked::Chemosense(_)
                        | Asked::Wanted(_)
                        | Asked::Glimpse(_)
                        | Asked::SproutedOwn(_),
                    ) => Err("a watch or a read is asked on a connection of its own".to_owned()),
                    Ok(
                        Asked::Found(_)
                        | Asked::ReceptorSays(_)
                        | Asked::Sensed(_)
                        | Asked::SensedWithin(_)
                        | Asked::Sense { .. }
                        | Asked::Senseable(_),
                    ) => Err("what cells sense is asked on a connection of its own".to_owned()),
                    Ok(Asked::CarryOwn(_) | Asked::ShareOwn(_)) => {
                        Err("a seat's carry of itself or its share opens a connection".to_owned())
                    }
                    Ok(asked @ (Asked::Settle(_) | Asked::Lands(_))) => Err(opens_its_own(&asked)),
                    Ok(
                        Asked::Sprout(_)
                        | Asked::Regrow(_)
                        | Asked::EndStarted(_)
                        | Asked::CarryStarted(_)
                        | Asked::Run(_)
                        | Asked::Lend(_)
                        | Asked::AgainOwn(_)
                        | Asked::UnnameOwn {},
                    ) => Err(OWN_OPENS.to_owned()),
                    Ok(Asked::Entries(_)) => {
                        Err("a session's entries are asked on a connection of their own".to_owned())
                    }
                    Ok(Asked::StartsOf(_)) => Err(starts_of::OPENS.to_owned()),
                    Ok(Asked::Moves(_)) => Err(moves::OPENS.to_owned()),
                    Ok(Asked::Tends(_)) => Err(tends::after_a_presence(&self.shared.machine)),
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
            .arrived(wake.as_deref(), &holding.session)
            .into_iter()
            .filter(|other| other.elsewhere.is_some() || !ours(&other.session))
            .filter(|other| other.lives || stands::holds_parked(other, &holding.session))
            .filter(|other| !self.holdings.is_a_last_word(other))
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
        let mut body = by_node(presence);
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
        if self.holds_end(wake.as_deref(), &session, &body) {
            return Ok(Said::Present);
        }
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
        // Nor does it stand for a last word, whatever stood before.
        stands::unmark(wake.as_deref(), &session);
        self.holdings.says_more(&session);
        // Kept in its hold as it begins, it is that hold's own from
        // here, so its naming itself again before a look marks none.
        if let Some(wake) = wake.as_deref().filter(|_| self.shared.starts_apart) {
            self.shared.in_holds.said(wake, &session, &body);
            own::first::presented(self.shared, wake, (self.pid, self.started), &session);
        }
        if let Some(was) = was.filter(|was| was.session != session) {
            self.lets_go_of(&was.session);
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
        message::kept(self.shared, &holding, (self.pid, true), message)
    }

    /// Keeps `message`, said from the hold this connection's process
    /// runs in, as the session present in that hold.
    fn send_own(&self, message: &Value) -> Reply {
        let client = (self.pid, self.started);
        self.holdings.said_from_a_hold(self.shared, client, message)
    }

    /// Counts the refusal `saying` names, which the harness of the
    /// session this connection holds made itself, where the hold its
    /// process runs in is within its bound ([`unlike::Says`]): a
    /// process in no hold this node knows is held to its session's.
    fn says_unlike(&self, saying: &unlike::Saying) -> Reply {
        let holding = self
            .holdings
            .of(self.id)
            .ok_or_else(|| "no presence is held on this connection".to_owned())?;
        let hold = self.hold().unwrap_or_else(|| holding.session.clone());
        let takes = |kind| self.holdings.lock().unlike_said.takes_now(&hold, kind);
        unlike::said(self.shared, saying, holding.first.as_deref(), takes)
    }
}

// Declared where their code stood, apart from the modules below, which
// main changes as this does.
mod asks;
use crate::group::Pattern;
use asks::{Asked, Heard, Reply, Said};

mod holding;
#[cfg(test)]
use holding::holding_of;
use holding::{Holding, names};

mod message;
#[cfg(test)]
use message::id_parts;

mod watch;
#[cfg(test)]
use crate::record::Message;
use watch::Watch;

mod carried_from;
pub(super) mod carry;
mod cells;
mod entries;
mod glimpse;
mod hyphae;
mod leases;
// Built for its cases alone, as the end of a claim that asks it is.
#[cfg(test)]
pub(super) mod left_claimed;
mod lend;
mod moves;
mod own;
pub(super) mod parks;
mod reads;
mod receptor_said;
mod restarts;
pub(super) mod rouse;
mod run;
mod sensed;
mod share;
mod socket;
mod sprout;
mod standing;
pub(super) mod stands;
mod starts_of;
mod unheld;
mod unlike;
mod unsaid;
mod wanted;
mod went;

use hyphae::chemosense;
pub(super) use hyphae::chemosense::{beside_own, own_asker};
pub(super) use hyphae::own_socket::{asked_beside, kept_for_a_link, sensed_with_kept};
pub(super) use own::first::laid_before;
pub(super) use own::lay::said::holds_said;
pub(super) use own::{asker_record, reads_starts, still_the_asker};
pub(super) use sprout::end_orphans;
pub(crate) use sprout::{end_asked, end_with_its_sprouts};
pub(super) use unsaid::{NOT_PRESENTING_AFTER, NotPresenting, RETURNS_WITHIN};

pub use socket::Worker;
pub(super) use socket::{Listening, accept, bind};

#[cfg(test)]
pub(super) mod tests;
