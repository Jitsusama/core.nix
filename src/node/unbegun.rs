//! Arrivals that began no session: what this node answers of one
//! another machine's carry asked of it, and what it asks after of
//! the carries it carried on itself.
//!
//! On 9 December 2026 a seat carried itself to a room beside, was
//! answered that its arrival had started there, held, and ended where
//! it left. The arrival's program refused the work it was handed and
//! started no session. The node it left waited out the carry's
//! answer, kept the carry as failed at that step, and started nothing
//! again: a start answered as begun may run a session, and a guess
//! there could run one twice. The seat ran nowhere, and the one door
//! back by hand was shut on that room's build.
//!
//! So the node that carried it on asks the node of the machine it
//! went to ([`crate::wire::Request::Unbegun`]), and runs the session
//! again where it left on that node's yes alone. The asked node
//! answers yes only where no hold of its own names the session, none
//! of it waits to start, and none was ever present there
//! ([`Shared::began_none`]): its own reading of its own holds and
//! sessions, never the arrival's words nor a session's. Anything
//! else, a refusal, an older node, no link, no answer in time, is no
//! yes, and the session rests closed as it did.
//!
//! It asks at its own look at the carries it ordered, of each that
//! stands failed at its answer step ([`Shared::ask_unbegun`]), by
//! what its record of carries keeps, so a node started again asks
//! the same. What bounds the asking is said beside each bound here
//! and in RETRIES.md.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use super::{FailedHere, Shared, held_on};
use crate::carry::{kept, ordered, settle, through};
use crate::hold;
use crate::store::Store;
use crate::wire::{Reply, Response, Unbegun};

/// How long after it was ordered a carry that failed at its answer
/// step is asked after: a day, past which its session rests closed
/// until a person opens it. What it gives: a machine that never
/// answers is asked for a bounded time, and not for good.
const ASKED_FOR: jiff::SignedDuration = jiff::SignedDuration::from_hours(24);

/// How many carries are asked after at one look, each of another
/// machine, so a record of many failed carries asks a few a minute.
const ASKED_EACH: usize = 4;

/// How long after a carry was asked after and not answered yes it is
/// asked after again, at the soonest: a minute, doubled each time up
/// to [`AGAIN_MOST`], so an arrival still under way is asked after
/// again soon, and one whose machine answers no for good costs four
/// asks an hour.
const AGAIN_AFTER: Duration = Duration::from_secs(60);

/// The longest a carry asked after waits to be asked after again.
const AGAIN_MOST: Duration = Duration::from_secs(15 * 60);

/// When each carry this node asked after may be asked after again,
/// by its id, kept while the node runs: one started again asks each
/// at its first look.
#[derive(Debug, Default)]
pub(super) struct Asking {
    /// When each may be asked again, and the wait that follows that.
    next: Mutex<HashMap<String, (tokio::time::Instant, Duration)>>,
    /// Whether a look's asks are out still, so the next look asks
    /// none beside them.
    out: AtomicBool,
}

impl Asking {
    /// Whether the carry `id` may be asked after at `now`.
    fn due(&self, id: &str, now: tokio::time::Instant) -> bool {
        let next = self.next.lock().unwrap_or_else(PoisonError::into_inner);
        next.get(id).is_none_or(|(at, _)| now >= *at)
    }

    /// Notes that the carry `id` was asked after at `now` and not
    /// answered yes, so it waits before it is asked after again.
    fn waits(&self, id: &str, now: tokio::time::Instant) {
        let mut next = self.next.lock().unwrap_or_else(PoisonError::into_inner);
        let wait = next.get(id).map_or(AGAIN_AFTER, |(_, wait)| *wait);
        next.insert(id.to_owned(), (now + wait, (wait * 2).min(AGAIN_MOST)));
    }

    /// Lets go of every carry not among `standing`, so what is kept
    /// is bounded by the carries a day's record holds.
    fn keep_only(&self, standing: &HashSet<&str>) {
        let mut next = self.next.lock().unwrap_or_else(PoisonError::into_inner);
        next.retain(|id, _| standing.contains(id.as_str()));
    }
}

impl<S: Store> Shared<S> {
    /// Answers whether the arrival `asked` names began no session on
    /// this machine: [`Response::Noted`] where none did
    /// ([`Self::began_none`]), and otherwise why that can't be said.
    ///
    /// It answers only the end of this node's link with the machine
    /// that asks, proved as an asker that relays a start is
    /// ([`Self::relays_as_end_of`]): a session's process can say a
    /// link's words at this socket, and what stands here of another
    /// session is not its to read. A client that says no `from` is
    /// refused. What it gives: only the machine whose carry asked
    /// the arrival learns whether it began, and a session learns
    /// nothing of another by asking. Each refusal is one fixed line
    /// that names nothing the asker chose.
    pub(super) async fn unbegun(&self, asked: Unbegun) -> Reply {
        let here = &self.machine;
        let Some(from) = asked.from.as_deref() else {
            return Err(format!(
                "{here} says whether an arrival began no session only to the end of its \
                 link with the machine whose carry asked it"
            ));
        };
        let (_, claims) = self.judged().await.map_err(|why| {
            format!("who asks couldn't be judged, so nothing is said of an arrival: {why}")
        })?;
        if !self.relays_as_end_of(from, &claims).await {
            return Err(format!(
                "{here} says whether an arrival began no session only to the end of its \
                 link with the machine that asks, and this asker isn't proved that end"
            ));
        }
        let (shared, session, held) = (self.clone(), asked.session, asked.held);
        let named = session.escape_debug().to_string();
        // Apart from the node's one thread: it is files, as many as
        // this machine holds.
        let read =
            tokio::task::spawn_blocking(move || shared.began_none(&session, held.as_deref()));
        let from = from.escape_debug();
        match read.await {
            Ok(Ok(())) => {
                said!(
                    "{from} asked whether the arrival of \"{named}\" began no session here, \
                     and is answered that none did: no hold here names it, none of it \
                     waits to start, and none was ever present"
                );
                Ok(Response::Noted)
            }
            Ok(Err(why)) => {
                said!(
                    "{from} asked whether the arrival of \"{named}\" began no session here, \
                     and is answered no: {why}"
                );
                Err(format!(
                    "{here} can't say that arrival began no session: {why}"
                ))
            }
            Err(error) => Err(format!(
                "{here}'s reading of its holds stopped, so nothing is said of that arrival: \
                 {error}"
            )),
        }
    }

    /// Why this node can't say that no session of `session` began on
    /// this machine, or nothing where none did. Each reading is this
    /// node's own, of what it keeps:
    ///
    /// - no hold whose holder runs, parked ones among them, is the
    ///   hold `held` the arrival started in, or names the session by
    ///   its arrival or by pi's resume of it: one that does may run
    ///   it yet, whichever ask of its start began it;
    /// - the node's record holds it neither running nor parked to
    ///   wake, nor does a presence here, nor has a pi host here
    ///   woken it ([`Self::stands_here_as`]);
    /// - no start of it waits its turn here;
    /// - and none was ever present here: no presence of it stands
    ///   among this machine's, the record of sessions holds none,
    ///   and the record of sessions that ended for good or left
    ///   keeps none. A session that ran here a while and ended has
    ///   its later work here, and run again where it left it would
    ///   go on from an older log.
    ///
    /// What it gives: a yes is said only of a session nothing here
    /// could run or has run.
    fn began_none(&self, session: &str, held: Option<&str>) -> Result<(), String> {
        for one in hold::held(&self.held) {
            let arrives = crate::carry::arrives(&one.command)
                .is_some_and(|arrives| arrives.session == session);
            let names = arrives || hold::turn::resumes(&one.command, session);
            if names || held == Some(one.id.as_str()) {
                let how = if one.parked { "parked" } else { "running" };
                return Err(format!(
                    "the hold {} here, {how}, is its arrival's or names it",
                    one.id.escape_debug()
                ));
            }
        }
        if let Some(how) = self.stands_here_as(session) {
            return Err(format!("it stands here, {how}"));
        }
        if self.lock().turns.holds(session) {
            return Err("a start of it waits its turn here".to_owned());
        }
        let present = (self.store.presences().iter())
            .any(|one| one.elsewhere.is_none() && one.session == session);
        let recorded = {
            let inner = self.lock();
            let mut each = inner.state.each_session();
            each.any(|one| one.id == session && one.machine == self.machine)
        };
        if present || recorded || self.ends.knows(session) {
            return Err("a session of it was present here, so its arrival began one".to_owned());
        }
        Ok(())
    }

    /// Keeps, beside the newest carry of `session` this node ordered
    /// from here to the machine `started` names, the hold that
    /// machine answered its start with ([`kept::started_there`]):
    /// what it is asked after by, should the session never be seen
    /// to run there. Where it can't be kept the log says so, and the
    /// carry is asked after by its session alone.
    pub(super) fn keep_started_there(&self, session: &str, started: &crate::wire::Started) {
        let now = jiff::Timestamp::now();
        let since = now.checked_sub(ASKED_FOR).unwrap_or(now);
        let carries = kept::read(&self.carries, since).unwrap_or_default();
        // Newest first, so its own is the first.
        let Some(carry) = carries.iter().find(|carry| {
            carry.said("session") == session
                && carry.said("to") == started.machine
                && carry.said("from") == self.machine
        }) else {
            return;
        };
        let line = kept::started_there(&carry.id, &started.held, now);
        if let Err(error) = ordered::keep(&self.carries, &line) {
            said!(
                "the hold {} answered the start of {} with couldn't be kept, so it is asked \
                 after by its session alone: {error}",
                started.machine.escape_debug(),
                carry.said("address").escape_debug()
            );
        }
    }

    /// Asks after each carry this node carried on that stands failed
    /// at its answer step ([`Self::unbegun_due`]), off the node's
    /// loop, and brings back the session of each whose machine
    /// answers that its arrival began none ([`Self::asked_unbegun`]).
    /// A look whose asks are out still asks none beside them.
    pub(super) fn ask_unbegun(&self) {
        let due = self.unbegun_due();
        if due.is_empty() || self.unbegun.out.swap(true, Ordering::SeqCst) {
            return;
        }
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            self.unbegun.out.store(false, Ordering::SeqCst);
            return;
        };
        let (node, within) = (self.clone(), runtime.clone());
        drop(runtime.spawn_blocking(move || {
            within.block_on(node.asked_unbegun(due));
            node.unbegun.out.store(false, Ordering::SeqCst);
        }));
    }

    /// The carries to ask after at this look: of those this node's
    /// record keeps as ordered from here within [`ASKED_FOR`], the
    /// newest of each session where it stands failed at its answer
    /// step, its session neither standing nor held here, nor seen
    /// held where it went, and its wait since it was last asked
    /// after over; one of each machine, and [`ASKED_EACH`] at most.
    fn unbegun_due(&self) -> Vec<kept::Kept> {
        let now = jiff::Timestamp::now();
        let since = now.checked_sub(ASKED_FOR).unwrap_or(now);
        let Ok(carries) = kept::read(&self.carries, since) else {
            return Vec::new();
        };
        let answer = crate::carry::Step::Answer.name();
        let failed: Vec<kept::Kept> = settle::newest_each(carries)
            .into_iter()
            .filter(|carry| carry.said("from") == self.machine)
            .filter(|carry| kept::failed_at(carry) == Some(answer))
            .collect();
        self.unbegun
            .keep_only(&failed.iter().map(|carry| carry.id.as_str()).collect());
        if failed.is_empty() {
            return failed;
        }
        let sessions = self.lock().state.sessions();
        let at = tokio::time::Instant::now();
        let mut machines = HashSet::new();
        let mut due = Vec::new();
        for carry in failed {
            let (session, to) = (carry.said("session"), carry.said("to"));
            let (runs, held) = self.stands_here(session);
            if runs || held.is_some() || held_on(&sessions, session, to) {
                continue;
            }
            if !self.unbegun.due(&carry.id, at) || !machines.insert(to.to_owned()) {
                continue;
            }
            due.push(carry);
            if due.len() == ASKED_EACH {
                break;
            }
        }
        due
    }

    /// Asks the machine each of `due` went to whether its session's
    /// arrival began no session there, and on that machine's yes
    /// alone keeps the carry as failed with nothing started
    /// ([`crate::carry::START_UNSENT`]) and does of it what a node
    /// does as a carry fails so ([`Self::back_unbegun`]). Anything
    /// else it says once in the log, and the carry waits to be asked
    /// after again.
    async fn asked_unbegun(&self, due: Vec<kept::Kept>) {
        for carry in due {
            let (session, to) = (carry.said("session"), carry.said("to"));
            let there = Some(carry.said(kept::THERE)).filter(|held| !held.is_empty());
            let answered = self.asks.unbegun(to, session, there).await;
            let shown = carry.said("address").escape_debug().to_string();
            let why = match answered {
                Ok(Ok(Response::Noted)) => {
                    self.back_unbegun(&carry).await;
                    continue;
                }
                Ok(Ok(other)) => format!("it answered {other:?}, which is no yes"),
                Ok(Err(why)) => why,
                Err(unsent) => unsent.why,
            };
            self.unbegun.waits(&carry.id, tokio::time::Instant::now());
            said!(
                "{shown}, whose carry to {} failed at its answer step, rests closed here: \
                 its node didn't answer that the arrival began no session: {}",
                to.escape_debug(),
                why.escape_debug()
            );
        }
    }

    /// Brings back the session of `carry`, which stood failed at its
    /// answer step, now that the node of the machine it went to
    /// answered that its arrival began no session there. It keeps a
    /// second failure beside the carry's line, at the step that says
    /// nothing started ([`crate::carry::START_UNSENT`]), which every
    /// harness that reads a failed carry's word believes, with who
    /// asked the carry as the first failure kept them; then does
    /// what a node started again does of a failed carry a stop left
    /// untold: starts the session as the one the line vouches
    /// ([`Self::stopped_here`]), by the road every failed carry is
    /// brought back by ([`Self::back_failed`]), and tells whoever
    /// answers for it what came of that. Before any of it, it marks
    /// beside the session's done file that the start marked there
    /// began nothing ([`through::mark_unbegun`]), since a done file
    /// read as started from brings no session back. Where the mark
    /// or the failure can't be kept, nothing is started: the log
    /// says so, and the carry is asked after again.
    async fn back_unbegun(&self, carry: &kept::Kept) {
        let to = carry.said("to");
        let marked = (self.scratch.as_ref())
            .ok_or_else(|| "this node shares no scratch a handover is in".to_owned())
            .map(|scratch| through::handover(scratch, carry.said("quest"), &self.hostname))
            .and_then(|handover| through::mark_unbegun(&handover, carry.said("session"), to));
        if let Err(why) = marked {
            self.unbegun.waits(&carry.id, tokio::time::Instant::now());
            said!(
                "{}'s arrival on {} began no session, as its node answered, and nothing is \
                 started here: that couldn't be marked beside its done file: {}",
                carry.said("address").escape_debug(),
                to.escape_debug(),
                why.escape_debug()
            );
            return;
        }
        let why = format!(
            "{to}'s node answered that the arrival began no session there: no hold there \
             names it, none of it waits to start, and none was ever present"
        );
        let now = jiff::Timestamp::now();
        let asked = kept::asked_of(&self.carries, &carry.id).ok().flatten();
        let failed = (crate::carry::START_UNSENT, why.as_str());
        let failure = kept::failure(&carry.id, failed, asked.clone(), now);
        self.own_failed(&carry.id);
        if let Err(error) = ordered::keep(&self.carries, &failure) {
            self.unbegun.waits(&carry.id, tokio::time::Instant::now());
            said!(
                "that {}'s arrival on {} began no session couldn't be kept, so nothing is \
                 started here: {error}",
                carry.said("address").escape_debug(),
                to.escape_debug()
            );
            return;
        }
        self.said.sessions_said();
        // Read again, so it says the step just kept: one that can't
        // be read stands failed at its answer step, and starts none.
        let kept_now = kept::read(&self.carries, carry.at).ok();
        let kept_now = kept_now.and_then(|all| all.into_iter().find(|one| one.id == carry.id));
        let one = kept::Untold {
            carry: kept_now.unwrap_or_else(|| carry.clone()),
            said: now.to_string(),
            why,
            asked,
        };
        let before = format!(
            "{to}'s node answered that the arrival of {} began no session there, after its \
             carry was kept as failed at its answer step. ",
            carry.said("address").escape_debug()
        );
        let here = match self.stopped_here(&one) {
            Ok(vouched) => {
                let mut asking = self.clone();
                asking.client = None;
                asking.client_started = None;
                asking.vouched = Some(std::sync::Arc::new(vouched));
                let left = [(carry.said("session"), carry.said("address"))];
                let places = (carry.said("quest"), to);
                let failed = (crate::carry::START_UNSENT, one.why.as_str());
                let here = FailedHere::default();
                asking
                    .back_failed(&left, places, carry.at, failed, here)
                    .await
            }
            Err(here) => here,
        };
        self.tell_stopped(&one, &here, &before);
        self.keep_failed_told(std::slice::from_ref(&carry.id));
    }
}
