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
//! of it waits to start, and none was present there since the
//! arrival's start was asked, which a stay that ended before it is
//! not ([`Shared::began_none`]): its own reading of its own holds and
//! sessions, never the arrival's words nor a session's. Anything
//! else, a refusal, an older node, no link, no answer in time, is no
//! yes, and the session rests closed as it did.
//!
//! It asks at its own look at the carries it ordered, of each that
//! stands failed at its answer step ([`Shared::ask_unbegun`]), by
//! what its record of carries keeps, so a node started again asks
//! the same. What bounds the asking is said beside each bound here
//! and in RETRIES.md.
//!
//! A carry that failed at its start step, its start asked and never
//! answered, is asked after the same way once that start's wait is
//! over, and the asking is woken between two looks ([`at_start`]).
//!
//! A carry kept as failed at its answer step has had no word that it
//! failed: its wait was cut short, or ran out with nobody to ask.
//! So while the machine it went to answers that the hold its arrival
//! started in still runs, the carry reads as carrying, by that
//! machine's newest answer alone ([`Asking::arriving`]).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use super::{FailedHere, Shared, stands};
use crate::carry::{BEGAN_NONE, HOLD_RUNS, kept, ordered, settle, through};
use crate::hold;
use crate::store::Store;
use crate::wire::{Reply, Response, Unbegun};

mod at_start;
mod was_here;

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

/// How often a node says in its log what it answered an ask after
/// one arrival, for each answer it gives.
const SAID_EVERY: Duration = Duration::from_secs(10 * 60);

/// The most arrivals and answers a node remembers it said so of.
/// Past them, those said longer ago than [`SAID_EVERY`] are let go,
/// and what still finds no place is paced by its answer alone, in
/// one place more for each answer a node gives: so it remembers
/// this many and, at the most, one beside them for each of its seven
/// answers.
const SAID_KEPT_MOST: usize = 64;

/// How a line said once in [`SAID_EVERY`] ends: that it is paced, and
/// how many like it went unsaid since it was last said.
fn paced(unsaid: u64) -> String {
    let paced = "; said once in ten minutes for an arrival and an answer";
    if unsaid == 0 {
        paced.to_owned()
    } else {
        format!("{paced}, and {unsaid} more went unsaid since it was last said")
    }
}

/// When a node last said in its log what it answered an ask after
/// an arrival, with how many more it has left unsaid since: by the
/// session asked after and the answer.
type AnswersSaid = BTreeMap<(String, &'static str), (tokio::time::Instant, u64)>;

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
    /// The carries whose session a machine other than this one said
    /// lives, since this node started: each is asked after no more.
    began: Mutex<HashSet<String>>,
    /// What this node said lately in its log of the asks after
    /// arrivals it answered ([`Self::says`]).
    said: Mutex<AnswersSaid>,
    /// The carries, each by its id, whose machine said, when it was
    /// last asked after one, that the hold its arrival started in
    /// still runs there ([`HOLD_RUNS`]): such a carry may land yet,
    /// and nothing has said that it failed.
    arriving: Mutex<HashSet<String>>,
    /// What wakes the asking between two looks.
    woken: at_start::Woken,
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

    /// Keeps whether the machine the carry `id` went to answered
    /// that its arrival's hold still runs there: `runs`, by its
    /// newest answer alone, so any other answer, or none, takes an
    /// earlier one back.
    fn answered(&self, id: &str, runs: bool) {
        let mut arriving = self.arriving.lock().unwrap_or_else(PoisonError::into_inner);
        if runs {
            arriving.insert(id.to_owned());
        } else {
            arriving.remove(id);
        }
    }

    /// Whether the machine the carry `id` went to said, when it was
    /// last asked after it, that its arrival's hold still runs there.
    pub(super) fn arriving(&self, id: &str) -> bool {
        let arriving = self.arriving.lock().unwrap_or_else(PoisonError::into_inner);
        arriving.contains(id)
    }

    /// Whether the carry `id` is asked after no more, its session
    /// having lived on another machine: as it `lives` on one now,
    /// which is kept, or as it did at a look before. A session that
    /// lived there began there, and is let go there as it is carried
    /// on, so asking once nothing is said of it would start it twice.
    /// An arrival that began arrives no more, so what its machine
    /// last answered of its hold is taken back with the asking.
    fn began(&self, id: &str, lives: bool) -> bool {
        let began = {
            let mut began = self.began.lock().unwrap_or_else(PoisonError::into_inner);
            if lives {
                began.insert(id.to_owned());
            }
            lives || began.contains(id)
        };
        if began {
            self.answered(id, false);
        }
        began
    }

    /// Whether a look's asks are out still.
    #[cfg(test)]
    pub(super) fn out(&self) -> bool {
        self.out.load(Ordering::SeqCst)
    }

    /// Whether the log says now what this node answered an ask after
    /// the arrival of `session`, the answer being `answer`, and then
    /// how many such lines went unsaid since it last did: once in
    /// [`SAID_EVERY`] for an arrival and an answer. The machine that
    /// asks chooses how often, and which session it names, so the
    /// arrivals remembered are bounded ([`SAID_KEPT_MOST`]) and the
    /// rest are paced together by their answer, under no session.
    /// What it gives: a log no machine that may ask can fill, that
    /// still says each answer as it first comes and how many times it
    /// came since.
    fn says(&self, session: &str, answer: &'static str) -> Option<u64> {
        let now = tokio::time::Instant::now();
        let mut said = self.said.lock().unwrap_or_else(PoisonError::into_inner);
        let mut key = (session.to_owned(), answer);
        if !said.contains_key(&key) && said.len() >= SAID_KEPT_MOST {
            said.retain(|_, (at, _)| now.saturating_duration_since(*at) < SAID_EVERY);
            if said.len() >= SAID_KEPT_MOST {
                key.0.clear();
            }
        }
        let unsaid = match said.get_mut(&key) {
            Some((at, unsaid)) if now.saturating_duration_since(*at) < SAID_EVERY => {
                *unsaid = unsaid.saturating_add(1);
                return None;
            }
            Some((_, unsaid)) => *unsaid,
            None => 0,
        };
        said.insert(key, (now, 0));
        Some(unsaid)
    }

    /// Lets go of every carry not among `standing`, its wait and
    /// what its machine answered of its arrival's hold, so what is
    /// kept is bounded by the carries a day's record holds.
    fn keep_only(&self, standing: &HashSet<&str>) {
        let mut next = self.next.lock().unwrap_or_else(PoisonError::into_inner);
        next.retain(|id, _| standing.contains(id.as_str()));
        let mut arriving = self.arriving.lock().unwrap_or_else(PoisonError::into_inner);
        arriving.retain(|id| standing.contains(id.as_str()));
        let mut began = self.began.lock().unwrap_or_else(PoisonError::into_inner);
        began.retain(|id| standing.contains(id.as_str()));
        self.keep_only_linked(standing);
    }
}

/// How a no ends that says a hold whose holder is parked is the
/// arrival's or names its session ([`Shared::began_none`]); of one
/// whose holder runs it ends as a carry waiting to see its start run
/// reads it ([`HOLD_RUNS`]).
const HOLD_PARKED: &str = "parked, is its arrival's or names it";

impl<S: Store> Shared<S> {
    /// What `to`'s node says, asked through this node's link with it
    /// whether the arrival of `session`, started there in the hold
    /// `held`, began no session ([`crate::wire::Request::Unbegun`]):
    /// for a carry this node carries on, as it waits to see that
    /// start run. Its no in its own words, and its yes in the words
    /// a carry reads one by ([`BEGAN_NONE`]), which no no reaches a
    /// carry in. Nothing where no link stands or no answer came in
    /// time. The yes ends that carry's wait and starts nothing here:
    /// a session comes back only on the yes that node gives this
    /// node's own asking after the failed carry
    /// ([`Self::asked_unbegun`]).
    pub(super) async fn arrival_said(&self, to: &str, session: &str, held: &str) -> Option<String> {
        match self.asks.unbegun(to, session, Some(held)).await {
            Ok(Err(no)) => Some(no).filter(|no| no != BEGAN_NONE),
            Ok(Ok(Response::Noted)) => Some(BEGAN_NONE.to_owned()),
            Ok(Ok(_)) | Err(_) => None,
        }
    }

    /// Asks `to`'s node, through this node's link with it, to end the
    /// hold `held` there, in which the arrival of the session going by
    /// `address` runs: for a carry this node carries on, whose wait ran
    /// out on an arrival with no done file there to begin from. It is
    /// asked as the start's own cell asks an end of it, so `to` ends
    /// the hold only where its book keeps it as a start this machine
    /// relayed ([`Self::ask_end`]). Why it wasn't ended is said as a
    /// session is told it: who spoke, that machine or the link to it.
    pub(super) async fn end_arrival(
        &self,
        to: &str,
        address: &str,
        held: &str,
    ) -> Result<(), String> {
        said!(
            "asking {to} to end {}, the arrival of {address}, whose done file {to} never said \
             it holds",
            held.escape_debug()
        );
        let by = hold::end::Asker::Starter(address.to_owned());
        let ended = self.ask_end(to, held, by).await;
        ended.map(drop).map_err(|why| why.to_a_session(to, held))
    }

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
    ///
    /// Where the ask names a hold, it is spoken of only where this
    /// node's own book keeps it as an arrival's start that machine
    /// relayed here ([`Self::arrival_asked_by`]); of any other, one
    /// fixed line says so, whatever stands under that id. What it
    /// gives: an end that names a hold it was never answered with
    /// learns nothing of that hold, not that it stands nor how. One
    /// that names none is read by the word this node's book laid of
    /// that machine's arrival ([`Self::arrival_asked`]). An
    /// ask that names more than its bound is refused
    /// ([`Unbegun::named_within`]), and what the log says of the
    /// asks is paced ([`Asking::says`]).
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
        if !Unbegun::named_within(&asked.session, asked.held.as_deref()) {
            return Err(format!(
                "{here} takes no ask after an arrival that names a session past {} bytes \
                 or a hold past {}",
                Unbegun::SESSION_MOST,
                Unbegun::HELD_MOST
            ));
        }
        let named = asked.session.escape_debug().to_string();
        let shown = from.escape_debug().to_string();
        let its_start =
            (asked.held.as_deref()).is_none_or(|held| self.arrival_asked_by(held, from));
        if !its_start {
            if let Some(unsaid) = self.unbegun.says(&asked.session, "not its start") {
                said!(
                    "{shown} asked whether the arrival of \"{named}\" began no session here \
                     by a hold this node's book keeps no arrival's start of from it, and \
                     is told nothing of that hold{}",
                    paced(unsaid)
                );
            }
            return Err(format!(
                "{here} says nothing of a hold its book keeps no arrival's start of from \
                 the machine that asks"
            ));
        }
        let (shared, session, held) = (self.clone(), asked.session.clone(), asked.held);
        let from = from.to_owned();
        // Apart from the node's one thread: it is files, as many as
        // this machine holds.
        let read = tokio::task::spawn_blocking(move || {
            shared.began_none(&session, held.as_deref(), &from)
        });
        match read.await {
            Ok(Ok(())) => {
                if let Some(unsaid) = self.unbegun.says(&asked.session, "none did") {
                    said!(
                        "{shown} asked whether the arrival of \"{named}\" began no session \
                         here, and is answered that none did: no hold here names it, none \
                         of it waits to start, and none has been present since its start \
                         was asked{}",
                        paced(unsaid)
                    );
                }
                Ok(Response::Noted)
            }
            Ok(Err((answer, why))) => {
                if let Some(unsaid) = self.unbegun.says(&asked.session, answer) {
                    said!(
                        "{shown} asked whether the arrival of \"{named}\" began no session \
                         here, and is answered no: {why}{}",
                        paced(unsaid)
                    );
                }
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

    /// Whether this node's own book of starts keeps the hold `held`
    /// here as the start of an arrival that the machine `from`
    /// relayed to it, and let go ahead. The book keeps its newest
    /// starts alone ([`super::starts::KEPT_MOST`]), so a hold whose
    /// start it has let go reads as none of that machine's, and its
    /// carry rests closed as it did.
    fn arrival_asked_by(&self, held: &str, from: &str) -> bool {
        let start = self.starts.started(held, &self.machine);
        start.is_some_and(|start| start.arrives && start.relayed_from.as_deref() == Some(from))
    }

    /// Why this node can't say that no session of `session`, whose
    /// arrival the machine `from` relayed, began on this machine, or
    /// nothing where none did. Each reading is this node's own, of
    /// what it keeps:
    ///
    /// - no hold whose holder runs, parked ones among them, is the
    ///   hold the arrival started in, `held` or the one whose id
    ///   this node made for it ([`Self::arrival_asked`]), or names
    ///   the session by its arrival or by pi's resume of it: one
    ///   that does may run it yet, whichever ask of its start began
    ///   it;
    /// - no start that reopens it is in hand here, handed to this
    ///   node and not yet answered ([`Self::start_in_hand`]);
    /// - the node's record holds it neither running nor parked to
    ///   wake, nor does a presence here, nor has a pi host here
    ///   woken it ([`Self::stands_here_as`]);
    /// - no start of it waits its turn here, as the turns stand once
    ///   looked at ([`Self::waits_its_turn`]);
    /// - and none was present here since the arrival's start was
    ///   asked, nor ever where the book keeps no such start: no
    ///   presence of it among this machine's, no record of it
    ///   among the sessions and none among those that ended for
    ///   good or left ([`Self::present_since`]), and this node carried
    ///   none on from here since ([`Self::carried_from_here`]). A
    ///   session that ran here a while and ended has its later
    ///   work here, and run again where it left it would go on
    ///   from an older log. One that stood here before that start
    ///   and left says nothing of the arrival.
    ///
    /// What it gives: a yes is said only of a session nothing here
    /// could run or has run. A no says which reading it was, in a
    /// word the log paces it by and in the words the asker is told.
    fn began_none(
        &self,
        session: &str,
        held: Option<&str>,
        from: &str,
    ) -> Result<(), (&'static str, String)> {
        let asked = self.arrival_asked(session, held, from);
        self.stands_or_starts(session, asked.held.as_deref())?;
        if self.present_since(session, asked.at) || self.carried_from_here(session, asked.at) {
            let why = "a session of it was present here, so its arrival began one";
            return Err(("was present", why.to_owned()));
        }
        Ok(())
    }

    /// Why `session` is read as standing here now or about to, or
    /// nothing where it isn't: the first four readings of
    /// [`Self::began_none`], which say nothing of whether it was
    /// ever here. An ask that holds only of a session yet to arrive
    /// goes by these alone: one that ran here once and left may
    /// land here again.
    pub(super) fn stands_or_starts(
        &self,
        session: &str,
        held: Option<&str>,
    ) -> Result<(), (&'static str, String)> {
        for one in hold::held(&self.held) {
            let arrives = crate::carry::arrives(&one.command)
                .is_some_and(|arrives| arrives.session == session);
            let names = arrives || hold::turn::resumes(&one.command, session);
            if names || held == Some(one.id.as_str()) {
                let how = if one.parked { HOLD_PARKED } else { HOLD_RUNS };
                let why = format!("the hold {} here, {how}", one.id.escape_debug());
                return Err(("a hold", why));
            }
        }
        if self.start_in_hand(session) {
            let why = "a start of it is in hand here";
            return Err(("in hand", why.to_owned()));
        }
        if let Some(how) = self.stands_here_as(session) {
            return Err(("it stands", format!("it stands here, {how}")));
        }
        if self.waits_its_turn(session) {
            return Err(("a turn", "a start of it waits its turn here".to_owned()));
        }
        Ok(())
    }

    /// Whether this node's record of carries keeps one of `session`
    /// from this machine, ordered since `asked`, when the arrival's
    /// start was asked here as the book of starts keeps that
    /// ([`Self::arrival_asked`]), and
    /// else inside [`ASKED_FOR`]: it was carried on from here, so it
    /// was here. A session that leaves for a carry is let go as its
    /// hold ends, and the record of ends keeps it only once that
    /// carry is done, so between the two nothing else here says it
    /// ran. One carried from here before the arrival was asked says
    /// nothing of the arrival. A record that can't be read says it
    /// was here.
    fn carried_from_here(&self, session: &str, asked: Option<jiff::Timestamp>) -> bool {
        let now = jiff::Timestamp::now();
        let since = asked.unwrap_or_else(|| now.checked_sub(ASKED_FOR).unwrap_or(now));
        kept::read(&self.carries, since).map_or(true, |carries| {
            (carries.iter())
                .any(|one| one.said("session") == session && one.said("from") == self.machine)
        })
    }

    /// Whether a start of `session` waits its turn here or runs it.
    /// A turn whose hold lives ends only as the turns are looked at,
    /// and once nothing waits for one nothing else looks, so a turn
    /// its session is done with, or whose minute is up, would say for
    /// good that a start of it waits. They are passed only where one
    /// is held, since passing them gives none a place that had none.
    fn waits_its_turn(&self, session: &str) -> bool {
        let mut inner = self.lock();
        if inner.turns.holds(session) {
            let all = inner.state.sessions();
            inner.turns.pass(&all, tokio::time::Instant::now());
        }
        inner.turns.holds(session)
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
    /// at its answer step, or at its start step ([`Self::unbegun_due`]),
    /// off the node's loop, and brings back the session of each whose
    /// machine answers that its arrival began none
    /// ([`Self::asked_unbegun`]). A look whose asks are out still
    /// asks none beside them. It is asked at each look, and between
    /// two by what wakes it ([`Self::unbegun_woken`]).
    pub(super) fn ask_unbegun(&self) {
        self.unbegun_woken();
        self.ask_unbegun_of(None);
    }

    /// As [`Self::ask_unbegun`], after the carries `only` names
    /// alone where it names any.
    fn ask_unbegun_of(&self, only: Option<&HashSet<String>>) {
        let due = self.unbegun_due(only);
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
            node.ask_unbegun_woken();
        }));
    }

    /// The carries to ask after at this look: of those this node's
    /// record keeps as ordered from here within [`ASKED_FOR`], the
    /// newest of each session where it stands failed at its answer
    /// step or its start step ([`at_start::asked_after`]), its
    /// session neither standing nor held here, nor said
    /// by another machine to live, now or at a look before
    /// ([`Asking::began`]), and its wait since it was last asked
    /// after over, as is the wait of the start it failed at
    /// ([`Self::start_waited_on`]); one of each machine, and
    /// [`ASKED_EACH`] at most. Where `only` names carries, those
    /// among them alone.
    fn unbegun_due(&self, only: Option<&HashSet<String>>) -> Vec<kept::Kept> {
        let now = jiff::Timestamp::now();
        let since = now.checked_sub(ASKED_FOR).unwrap_or(now);
        let Ok((carries, said)) = kept::read_failed(&self.carries, since) else {
            return Vec::new();
        };
        let failed: Vec<kept::Kept> = settle::newest_each(carries)
            .into_iter()
            .filter(|carry| carry.said("from") == self.machine)
            .filter(|carry| at_start::asked_after(kept::failed_at(carry)))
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
            let lives = (sessions.iter())
                .any(|one| one.id == session && stands(one) && one.machine != self.machine);
            let other = only.is_some_and(|ids| !ids.contains(&carry.id));
            if other || runs || held.is_some() || self.unbegun.began(&carry.id, lives) {
                continue;
            }
            let waits = !self.unbegun.due(&carry.id, at) || self.start_waited_on(&carry, &said);
            if waits || !machines.insert(to.to_owned()) {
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
    /// after again: until a link takes its machine's asks, where none
    /// reached that machine ([`Asking::unlinked`]).
    async fn asked_unbegun(&self, due: Vec<kept::Kept>) {
        for carry in due {
            let (session, to) = (carry.said("session"), carry.said("to"));
            let there = Some(carry.said(kept::THERE)).filter(|held| !held.is_empty());
            let answered = self.asks.unbegun(to, session, there).await;
            let shown = carry.said("address").escape_debug().to_string();
            let runs = matches!(&answered, Ok(Err(no)) if no.ends_with(HOLD_RUNS));
            self.unbegun.answered(&carry.id, runs);
            let why = match answered {
                Ok(Ok(Response::Noted)) => {
                    self.back_unbegun(&carry).await;
                    continue;
                }
                Ok(Ok(other)) => format!("it answered {other:?}, which is no yes"),
                Ok(Err(why)) => why,
                Err(unsent) => {
                    if !unsent.sent {
                        self.unbegun.unlinked(&carry.id, to);
                    }
                    unsent.why
                }
            };
            self.unbegun.waits(&carry.id, tokio::time::Instant::now());
            said!(
                "{shown}, whose carry to {} failed at its {} step, rests closed here: \
                 its node didn't answer that the arrival began no session: {}",
                to.escape_debug(),
                kept::failed_at(&carry).unwrap_or("answer"),
                why.escape_debug()
            );
        }
    }

    /// Brings back the session of `carry`, which stood failed at its
    /// answer or its start step, now that the node of the machine it went to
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
    /// began nothing ([`at_start::mark_unbegun`]), since a done file
    /// read as started from brings no session back. Where the mark
    /// or the failure can't be kept, nothing is started: the log
    /// says so, and the carry is asked after again.
    async fn back_unbegun(&self, carry: &kept::Kept) {
        let to = carry.said("to");
        let step = kept::failed_at(carry).unwrap_or("answer");
        let marked = (self.scratch.as_ref())
            .ok_or_else(|| "this node shares no scratch a handover is in".to_owned())
            .map(|scratch| through::handover(scratch, carry.said("quest"), &self.machine))
            .and_then(|at| at_start::mark_unbegun(&at, (carry.said("session"), to), step));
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
             names it, none of it waits to start, and none has been present since its \
             start was asked"
        );
        let now = jiff::Timestamp::now();
        let asked = kept::asked_of(&self.carries, &carry.id).ok().flatten();
        let failed = (crate::carry::START_UNSENT, why.as_str());
        // The machine it went to said so itself: it arose there.
        let there = Some(crate::carry::Arose::There);
        let failure = kept::arisen(kept::failure(&carry.id, failed, asked.clone(), now), there);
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
        // be read stands failed at the step it did, and starts none.
        let kept_now = kept::read(&self.carries, carry.at).ok();
        let kept_now = kept_now.and_then(|all| all.into_iter().find(|one| one.id == carry.id));
        let one = kept::Untold {
            carry: kept_now.unwrap_or_else(|| carry.clone()),
            said: now.to_string(),
            why,
            asked,
            held: false,
            paced: None,
        };
        let before = format!(
            "{to}'s node answered that the arrival of {} began no session there, after its \
             carry was kept as failed at its {step} step. ",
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
        let kept = std::slice::from_ref(&carry.id);
        self.keep_failed_told(kept);
        self.keep_held(kept, &here);
    }
}
