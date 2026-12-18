//! The pass a change of presence in the store wakes, which weighs
//! only the sessions that moved.
//!
//! A pass over presence is whole where anything a link tells by may
//! have moved: it reads who lives here, what the other end's
//! sessions work in, which stubs the link is told and whom it tells
//! no more, and then weighs every session. A node of many links is
//! woken on each of them by a change to one session, and a whole
//! pass on each would find every other session as its last pass
//! judged it.
//!
//! So where a change of presence wakes a link
//! ([`End::send_what_moved`]) and all else stands as its last pass
//! left it, the link weighs only the sessions whose presence, or
//! whose stub, is another than at that pass. All else stands so
//! where these do: the holds here and the parks its node says
//! ended; the leases; what every session is judged by
//! ([`End::judging_stands`]); no session held
//! back whose time has come; no ask of its node due
//! ([`End::asks_due`]); each presence in the place it had, living as
//! it did and reached as it was, with its node's word of it stuck
//! the same; and the stubs as last chosen, but for what they say.
//! And of what moved, none is a session of the other end's own
//! whose word moved what that end's sessions work in, by which it
//! reads every other; none began or ended; none is newly held; and
//! none is a stub the link has yet to say. A worker's session says
//! each step and each tick home over its own link, and few of those
//! words move a quest it works in: weighed whole at each, that link
//! found every session as it had judged it. Where any of that is otherwise the pass is whole, as is
//! every pass anything else wakes: a minute's keep, a session's pace
//! come due, an answer of the node's, a word of the other end's. A
//! link that tells the machine that made its own who lives beside
//! it passes whole at every wake. So does an end that says its
//! node's going while it owes word of one ([`End::owes_no_going`]),
//! and at a word that moves whether a session's node keeps it
//! ([`going::kept_alike`]).
//!
//! A worker's link with a worker beside it tells few of its
//! machine's sessions, and which it tells turns on who lives here
//! and which the link has said, never on a word of one. So it
//! weighs what moved as any link does, and a word of a session it
//! leaves that worker untold of is weighed by none. One that tells
//! few to an end yet to say its machine, or to one a reach holds,
//! passes whole at every wake: what that end is told may turn with
//! what it is heard to be.
//!
//! Such a link says with its machine which machines its own links,
//! read from every presence ([`stubs::reach::Reach::linked`]). They move with
//! where a session lives, whether it lives, whether it is reached
//! and whether another node told it, and a pass of what moved
//! stands on the first three. So where no session living elsewhere
//! came to be told by another node, or to be told by its own, and
//! none this end says still is waiting to be said gone, the
//! machines are as last said and no presence is read for them
//! ([`End::links_stand`]).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::io;
use std::sync::Arc;

use serde_json::Value;
use tokio::io::AsyncWrite;
use tokio::time::Instant;

use crate::hold;
use crate::link::presence::told::{going, held_once, interest, parks, started};
use crate::link::tally::Counted;
use crate::link::{End, Living, Sent, names, paced, send, stubs};
use crate::mesh;
use crate::store::{self, Reading, Store};

/// One reading of presence, of the holds here and of the parks this
/// machine's node says ended, with what was read before them.
pub(in crate::link) struct Read<T> {
    /// Every presence held.
    pub(in crate::link) reading: Arc<Reading>,
    /// The holds here, as their folder lists them.
    held: Arc<Vec<hold::Held>>,
    /// The parks this machine's node says ended.
    ended: parks::Ended,
    /// What was read of the store first.
    pub(in crate::link) first: T,
}

/// What a link's last pass stood on, which the next is held to
/// before it weighs only what moved.
pub(in crate::link) struct Passed {
    /// The presences it read.
    reading: Arc<Reading>,
    /// The holds it read.
    held: Arc<Vec<hold::Held>>,
    /// The parks its node said ended.
    ended: parks::Ended,
    /// Whom its last whole pass asked the node of.
    asked: started::Asked,
    /// Whether its last whole pass told stubs.
    stubbed: bool,
}

/// What a pass says each session by, beside the session's own
/// presence.
pub(in crate::link) struct By<'a> {
    /// The presences read.
    pub(in crate::link) reading: &'a Reading,
    /// What the other end's own sessions work in, where it is told
    /// as far as that.
    pub(in crate::link) interest: Option<&'a interest::Interest>,
    /// The leases this machine's sessions hold.
    pub(in crate::link) carried: &'a store::Carried,
    /// The stubs the link is told.
    pub(in crate::link) told: Option<&'a stubs::Told>,
    /// Each session told as living beside this machine.
    pub(in crate::link) beside: &'a HashSet<String>,
    /// The number of the pass.
    pub(in crate::link) pass: u64,
    /// Each session held back whose time has come.
    pub(in crate::link) due: &'a [String],
    /// When the pass is made.
    pub(in crate::link) now: Instant,
}

/// The stubs a link is told, none where it is told none, as a pass
/// that chose them ahead of a whole one hands them on.
pub(in crate::link) struct Told(pub(in crate::link) Option<Arc<stubs::Told>>);

/// The places of a reading whose presence is another than at the
/// reading before, and none where more than that differs.
type Places = Option<Arc<[usize]>>;

thread_local! {
    /// What moved between the two readings last asked of on this
    /// thread, by their numbers: a node's links share one thread,
    /// and one change wakes them together.
    static BETWEEN: RefCell<Option<((u64, u64), Places)>> = const { RefCell::new(None) };
}

/// The places of `now` whose presence says another body than `was`
/// holds there, where nothing else differs between the two: each
/// holds the same sessions in the same places, each living and
/// reached as it was, and the same word of each session stuck.
fn between(was: &Reading, now: &Reading) -> Places {
    let of = (was.id, now.id);
    BETWEEN.with_borrow_mut(|last| {
        if let Some((kept, places)) = last.as_ref()
            && *kept == of
        {
            return places.clone();
        }
        let places = places_moved(was, now);
        *last = Some((of, places.clone()));
        places
    })
}

/// [`between`], read from the two readings.
fn places_moved(was: &Reading, now: &Reading) -> Places {
    let alike = was.whole == now.whole
        && was.left_out == now.left_out
        && was.presences.len() == now.presences.len()
        && was.stuck == now.stuck;
    if !alike {
        return None;
    }
    let mut moved = Vec::new();
    for (nth, (before, after)) in was.presences.iter().zip(&now.presences).enumerate() {
        let stands = before.session == after.session
            && before.elsewhere == after.elsewhere
            && before.lives == after.lives
            && before.unreachable_since == after.unreachable_since;
        if !stands {
            return None;
        }
        if !Arc::ptr_eq(&before.body, &after.body) {
            moved.push(nth);
        }
    }
    Some(moved.into())
}

impl<S: Store> End<S> {
    /// Reads presence, the holds here and the parks this machine's
    /// node says ended, and what `first` reads of the store before
    /// them.
    pub(in crate::link) async fn read_away<T: Send + 'static>(
        &mut self,
        first: impl FnOnce(&S) -> T + Send + 'static,
    ) -> io::Result<Read<T>> {
        // One reading of presence, and of holds, shared by every link told
        // of the same change, read away from the node's one thread, as is
        // what `first` reads, such as the leases held, a folder of their own.
        // Read first, a lease moved between the two reads is left for the
        // next pass, its own change's, which sends it at once with a body
        // as new as it. Read after, a lease went with a body older than
        // it wherever presence was read afresh.
        let (store, holder) = (self.store.clone(), self.held.clone());
        tokio::task::spawn_blocking(move || {
            let first = first(&store);
            let reading = store.reading_away();
            let (held, ended) = (holder.as_deref())
                .map(|dir| (held_once::held(dir, &reading), parks::ended(dir, &reading)))
                .unwrap_or_default();
            Read {
                reading,
                held,
                ended,
                first,
            }
        })
        .await
        .map_err(io::Error::other)
    }

    /// This machine's living sessions as `read` holds them, each with
    /// the id a holder here keeps it by, and keeps what the end reads
    /// of the holds beside: the parks its node says ended, what
    /// arrived from the other end, and what each holder counts joined.
    /// Whatever reads them so, the pass after it is whole unless this
    /// one is ([`Self::passed_whole`]): a pass of what moved stands
    /// on these as its last whole pass kept them.
    pub(in crate::link) fn lived<T>(&mut self, read: &Read<T>) -> Living {
        self.passed = None;
        self.parks_ended.clone_from(&read.ended);
        self.last_words.arrived_from(&read.held, &self.other);
        let living = self.living_in(&read.reading, &read.held);
        // No end told few is told what a holder counts, a machine a
        // reach holds among them, whatever it is sent.
        self.joined = if self.worker || self.homed.tells_few() {
            HashMap::new()
        } else {
            (read.held.iter())
                .filter_map(|one| Some((one.id.clone(), held_once::joined_said(one)?)))
                .collect()
        };
        living
    }

    /// Keeps what a whole pass stood on: `read`, whom it `asked` its
    /// node of and whether it told stubs. What moved in the stubs
    /// since they were last asked of is let go, the pass having said
    /// each.
    pub(in crate::link) fn passed_whole(
        &mut self,
        read: Read<Arc<store::Carried>>,
        asked: started::Asked,
        stubbed: bool,
    ) {
        self.chosen.moved_since();
        self.passed = Some(Passed {
            reading: read.reading,
            held: read.held,
            ended: read.ended,
            asked,
            stubbed,
        });
    }

    /// Whether all a session is judged by, beside its own presence
    /// and what the other end's sessions work in, stands at `now` as
    /// at the pass last numbered: the leases `carried`, which
    /// sessions are told as who they are alone, whether the other
    /// end is told few, whether it reads a session on a quest kept
    /// home as any, and the time.
    pub(in crate::link) fn judging_stands(
        &self,
        carried: &Arc<store::Carried>,
        now: Instant,
    ) -> bool {
        let by = &self.judging;
        (Arc::ptr_eq(&by.carried, carried) || by.carried == *carried)
            && by.light == self.light
            && by.few == (self.homed.tells_few(), self.most_between_workers())
            && by.all == self.homed.reads_all(self.said.facts)
            && by.anew.is_some_and(|anew| now < anew)
    }

    /// Sends what changed in this machine's living sessions since
    /// last sent, as [`Self::send_presence`] does, for a change of
    /// presence in the store: only the sessions that moved are
    /// weighed where nothing else the link tells by has, and every
    /// one where anything has (this file's note).
    pub(in crate::link) async fn send_what_moved(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        if self.copies().is_some() {
            return Ok(());
        }
        let read = self.read_away(Store::carried_leases).await?;
        let Some(mut moved) = self.own_moved(&read, Instant::now()) else {
            return self.pass_whole(read, None, writing).await;
        };
        if !self.links_stand(&read.reading) {
            self.relink(&read.reading, writing).await?;
        }
        let told = self.stubs_told(&read.reading);
        if !self.stubs_moved_into(told.as_deref(), &mut moved) {
            return self.pass_whole(read, Some(Told(told)), writing).await;
        }
        self.say_each_moved(read, moved, told.as_deref(), writing)
            .await
    }

    /// This machine's own living sessions whose presence in `read` is
    /// another than at the last pass, each as a pass says it, where
    /// the pass need weigh nothing else but stubs (this file's
    /// note): none where it must be whole.
    fn own_moved(&self, read: &Read<Arc<store::Carried>>, now: Instant) -> Option<Living> {
        let passed = self.passed.as_ref()?;
        // Two workers, each heard to be one: the only end told few
        // whose telling turns on nothing it has yet to say.
        let beside = self.homed.siblings();
        let stands = (beside || !self.homed.tells_few())
            && !self.tells_maker()
            && self.owes_no_going()
            && self.told_first.is_empty()
            && self.judging.interest.is_some() == (self.worker || beside)
            && (Arc::ptr_eq(&passed.held, &read.held) || passed.held == read.held)
            && passed.ended.same(&read.ended)
            && self.judging_stands(&read.first, now)
            && self.pacing.due().is_none_or(|due| now < due)
            && !self.asks_due(&passed.asked, now);
        let places = stands.then(|| between(&passed.reading, &read.reading))??;
        let was = &passed.reading;
        let boot = store::folders::boot_id();
        let mut moved = Living::new();
        let mut theirs = false;
        for nth in places.iter().copied() {
            let (before, presence) = (&was.presences[nth], &read.reading.presences[nth]);
            match presence.elsewhere.as_deref() {
                // What the other end's own sessions work in is what
                // it reads every other session by, weighed once all
                // that moved is walked.
                Some(machine) if machine == self.other => {
                    theirs = true;
                    continue;
                }
                // A third machine's moves no more here than its stub.
                Some(_) => continue,
                None => {}
            }
            let lives = self.lives_here(presence, boot.as_deref());
            let alike = going::kept_alike(before, presence);
            if lives != self.lives_here(before, boot.as_deref()) || !alike {
                return None;
            }
            // One the other end is left untold of is said by no
            // pass, and its word moves none into its place.
            if !lives || self.untold.contains(&presence.session) {
                continue;
            }
            // One newly held, or held no more, is asked of the node.
            let held = mesh::held_by(presence, &read.held).map(|one| one.id.clone());
            if self.sent.get(&presence.session)?.held != held {
                return None;
            }
            let said = (Arc::clone(&presence.body), held);
            moved.insert(presence.session.clone(), said);
        }
        (!theirs || self.read_by_the_same(&read.reading)).then_some(moved)
    }

    /// Whether what the other end's own sessions work in, as
    /// `reading` holds them, is what the last whole pass judged
    /// every session by: then a word of one of them moves nothing
    /// that end reads of any other. A worker by its way in is read
    /// by what its sessions work in ([`interest::Interest::of`]),
    /// and a worker beside this one by who they are as well
    /// ([`interest::Interest::beside`]), each as a whole pass reads
    /// it. Any other end is read by more than that, and a word of
    /// its own session passes whole.
    fn read_by_the_same(&self, reading: &Reading) -> bool {
        let read_by = if self.worker {
            interest::Interest::of(reading, &self.other)
        } else if self.homed.siblings() {
            interest::Interest::beside(reading, &self.other)
        } else {
            return false;
        };
        self.judging.interest.as_ref() == Some(&read_by)
    }

    /// Whether the machines this end says its own links stand as it
    /// last said them, by what moved between the last pass and
    /// `reading` alone, so that no presence is read for them (this
    /// file's note): its node tells no stubs, none it says still
    /// waits to be said gone, and no session living elsewhere came
    /// to be told by another node or by its own.
    fn links_stand(&self, reading: &Reading) -> bool {
        let Some(passed) = self.passed.as_ref() else {
            return false;
        };
        if self.unstubbed.is_some() || !self.linked.leaving.is_empty() {
            return false;
        }
        let Some(places) = between(&passed.reading, reading) else {
            return false;
        };
        let relayed = |one: &store::Presence| one.body.get(stubs::RELAYED_FROM).is_some();
        places.iter().all(|nth| {
            let (before, after) = (&passed.reading.presences[*nth], &reading.presences[*nth]);
            after.elsewhere.is_none() || relayed(before) == relayed(after)
        })
    }

    /// Puts into `moved` the stub of each session whose stub, as the
    /// link is `told` it, is another than at the last pass, and
    /// answers whether `moved` is then all there is to weigh: not
    /// where the stubs were chosen anew, where the link came to be
    /// told stubs or to be told none, where a stub that moved is of
    /// a session the link has yet to say, or where a session of this
    /// machine's own that moved is told as a stub.
    fn stubs_moved_into(&mut self, told: Option<&stubs::Told>, moved: &mut Living) -> bool {
        let stubbed = (self.passed.as_ref()).is_some_and(|passed| passed.stubbed);
        let since = self.chosen.moved_since();
        let Some(told) = told else {
            return !stubbed;
        };
        let Some(since) = since.filter(|_| stubbed) else {
            return false;
        };
        if moved.keys().any(|session| told.stubs.contains_key(session)) {
            return false;
        }
        for session in since {
            let said = |_: &&Arc<Value>| self.sent.contains_key(&session);
            let Some(stub) = told.stubs.get(&session).filter(said) else {
                return false;
            };
            moved.insert(session, (Arc::clone(stub), None));
        }
        true
    }

    /// Says each of `moved`, the sessions a pass woken by `read`
    /// found another than at the last pass, as a whole pass says
    /// one, with the stubs `told`, and keeps `read` as what the next
    /// pass is held to.
    async fn say_each_moved(
        &mut self,
        read: Read<Arc<store::Carried>>,
        moved: Living,
        told: Option<&stubs::Told>,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        // Taken out for the saying, which reads this end as it is.
        let interest = self.judging.interest.take();
        let beside = HashSet::new();
        let by = By {
            reading: &read.reading,
            interest: interest.as_ref(),
            carried: &read.first,
            told,
            beside: &beside,
            pass: self.judging.pass,
            due: &[],
            now: Instant::now(),
        };
        let mut come = Vec::new();
        let mut said = Ok(());
        for (session, one) in moved {
            said = self.says(session, one, &by, &mut come, writing).await;
            if said.is_err() {
                break;
            }
        }
        self.judging.interest = interest;
        said?;
        self.ahead.behind(&come);
        self.ask_ended();
        if let Some(passed) = &mut self.passed {
            passed.reading = read.reading;
            passed.held = read.held;
            passed.ended = read.ended;
        }
        self.say_again(writing).await
    }

    /// Weighs `session`, which a holder here keeps by the id `held`
    /// where one does, and says its presence `body` where that is
    /// owed, as the pass `by` makes it: one judged in this pass's
    /// number by this very body and not due is passed over, and a
    /// whole pass leaves one never said on this link, whose node's
    /// first answer of who started it is out, to the pass that
    /// answer makes ([`started::Starters::awaited`]), and so one
    /// whose node's first answer of whether it is a rehearsal is
    /// out ([`super::returns::Returns::awaited`]). What
    /// the session answers to is put into `come` while any line
    /// waits on its sayer.
    pub(in crate::link) async fn says(
        &mut self,
        session: String,
        (body, held): (Arc<Value>, Option<String>),
        by: &By<'_>,
        come: &mut Vec<String>,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        #[cfg(test)]
        super::built::one("weighed");
        let unsaid = self.passed.is_none() && !self.sent.contains_key(&session);
        // Its node's first word of a rehearsal is waited on likewise,
        // since it goes in the presence and hides what that asks.
        if unsaid
            && let Some(held) = held.as_deref()
            && (self.starters.awaited(held) || self.returns.awaited(&session))
        {
            return Ok(());
        }
        if self.judged(&session, &body, held.as_deref(), by.pass) && !by.due.contains(&session) {
            return Ok(());
        }
        // A stub is cut to who its session is already, and one a
        // worker is told past those it is told whole is cut to that.
        let stub = by.beside.contains(&session) || stubs::tells(by.told, &session);
        let light = self.light.contains(&session);
        let whole = Arc::clone(&body);
        let started_by = held
            .as_deref()
            .and_then(|held| self.starters.of(held))
            .map(str::to_owned);
        let tied = (by.interest, started_by.as_deref());
        let body = self.as_read(&session, &body, tied, (stub, light));
        // An end told as a worker is, or a session told as who it is alone, reads no
        // step, and ticks as to a worker, which reads a far `at` ten minutes older.
        let lightly = light || self.sends_to_a_worker();
        let read_as = self.read_as(lightly, held.as_deref());
        let read = self.pacing.read(&session, &body, read_as);
        let leases = if stub || light {
            Vec::new()
        } else {
            by.carried.get(&session).cloned().unwrap_or_default()
        };
        let said = Sent::of(body, read, leases, held, started_by);
        let mut said = self.with_its_nodes_words(&session, said, by.reading);
        said.judge(&whole, by.pass);
        // A session new, or whose leases, holder or starter moved,
        // or what its node says of its return or of the holds it
        // stood in before, goes at once; one whose far read moved,
        // or its node's word of it stuck, when its pace allows, and one that only ticked when
        // a minute does, or ten to a worker, which reads a far `at` older by that much more
        // (`paced` says what by it), each as it then reads; one the
        // same as sent goes not.
        match said.after(self.sent.get(&session)) {
            paced::Going::Not => {
                self.pacing.settled(&session);
                return Ok(());
            }
            going if !self.pacing.allows(&session, by.now, &going, lightly) => {
                return Ok(());
            }
            _ => {}
        }
        send(writing, &self.saying(&session, &said)).await?;
        self.pacing.sent(&session, by.now);
        if !stub && self.ahead.waits() {
            come.extend(names(&session, &whole));
        }
        let said = said.going_after(self.sent.get(&session));
        if self.sent.insert(session, said).is_none() {
            self.chosen.forget();
        }
        Ok(())
    }
}
