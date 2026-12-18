//! The presences the other end said that are held unkept, to put
//! again: what holds one back, the pass that puts each again as the
//! sessions here move, the reading it is judged by, and what the log
//! is told of those left waiting.

use crate::link::before::Before;
use crate::link::presence::heard::names::without_names;
use crate::link::said_together::Kind;
use crate::link::{End, Frame, LOOK_EVERY, Refused, carried_in, set_aside, stubs, told_carries};
use crate::mesh;
use crate::store::{Reading, Store};
use crate::wire::StartedOnSaid;
use serde_json::Value;
use std::io;
use std::sync::Arc;

/// How many readings a pass over a worker's unkept words makes, while
/// presence moves as each is made, before it leaves them to the next.
pub(in crate::link) const SETTLING_READS: usize = 3;

/// The most looks a pass that gave up waits before the next tries again:
/// each give-up in a row doubles the wait, from two looks to this, so
/// presence that keeps moving costs a worker's link a few readings each
/// eight seconds rather than each second.
pub(in crate::link) const UNSETTLED_LOOKS_MOST: u32 = 8;

/// How many give-ups in a row are said in the log once: about an hour's
/// at the longest wait, so one that never settles is said again hourly.
pub(in crate::link) const UNSETTLED_SAID_EVERY: u32 = 450;

/// How many looks a pass that is the `passes`th in a row to leave a
/// worker's unkept waits before the next: two, doubling each time, to
/// [`UNSETTLED_LOOKS_MOST`].
pub(in crate::link) fn looks_after(passes: u32) -> u32 {
    1_u32
        .checked_shl(passes)
        .unwrap_or(u32::MAX)
        .min(UNSETTLED_LOOKS_MOST)
}

/// What a worker's presence of `session` is refused with where what
/// judges whose name it takes couldn't be read: held back, to be judged
/// again as the sessions here move.
pub(in crate::link) fn unjudged(other: &str, session: &str, error: &io::Error) -> Refused {
    Refused::HeldBack(format!(
        "{other} spoke for {session}, which can't be judged while what says whose \
         name it takes goes unread: {error}"
    ))
}

/// What an unkept presence of `session`, saying `body`, is put again as:
/// a worker's, judged with `taken` the names of its another session
/// holds, is kept as [`without_names`] keeps it, and any other end's as
/// it said it, since only a worker's addresses are judged and a realm
/// machine's are routed by as it lists them.
pub(in crate::link) fn kept_again(
    session: &str,
    body: &Value,
    taken: Option<&[String]>,
) -> Option<Value> {
    match taken {
        Some(taken) => without_names(session, body, taken),
        None => Some(body.clone()),
    }
}

impl<S: Store> End<S> {
    /// Holds back `frame`, a worker's presence that can't be judged yet,
    /// among the unkept to judge again. An idle session says it once, so
    /// looks put it again rather than waiting on a change. One `unproven`
    /// is put only once the carries told say this node carried its
    /// session to the worker.
    pub(in crate::link) fn hold_back(&mut self, frame: Frame, unproven: bool) {
        let Frame::Presence {
            session,
            body,
            leases,
            held,
            stuck: _,
            started_by,
            held_before,
            returning,
            started_on,
        } = frame
        else {
            return;
        };
        // What it said before is no longer its word, so it never comes back
        // over this ([`Self::names_back`]).
        self.renamed.remove(&session);
        let before = Before::heard(held_before, returning, started_on);
        let before = before.of_its_own(&body, &self.other);
        let before = before.keeping(self.said.rehearsal);
        let started_by = self.starter_kept(&session, held.as_deref(), started_by);
        let body = Self::stamped(body, held, started_by, before);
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

    /// Keeps `body`, an unkept presence of `session` as the other end said
    /// it, to judge again as the sessions here move, as it is kept without
    /// `taken`, as [`Self::keep_renamed`] keeps one taken at once: without
    /// it, a lane held back and then kept without its quest's code would
    /// never answer to it again. Its held id is said again as it was,
    /// since the link stamped it in ([`Self::stamped`]), and so are
    /// the holds it stood in before and its return.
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
        let Before {
            stood_in: held_before,
            returning,
            started_on,
            ..
        } = Before::stamped_in(&body);
        self.stripped.insert(session.to_owned(), taken);
        self.renamed.insert(
            session.to_owned(),
            Frame::Presence {
                session: session.to_owned(),
                body,
                leases,
                held,
                stuck: None,
                started_by: None,
                held_before,
                returning,
                started_on: StartedOnSaid(Some(started_on)),
            },
        );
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
                (self.refusals).room_for(&session, |told| self.unkept.contains_key(told));
                if stub && self.refusals.first(&session, &put) {
                    self.kept_or_counted(&session, put);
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
    /// stays taken. Ahead of them all, each word of a starter the link
    /// kept none of is judged again too ([`Self::starters_judged_again`]).
    pub(in crate::link) async fn put_unkept(&mut self) {
        self.starters_judged_again();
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
                Some(standing) => self.taken_names(standing, &session, &body, carried),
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

    /// Says how many of the presences the other end said this link
    /// holds unkept, to be put again ([`Self::put_unkept`]), where it
    /// holds any and the count moved since the log last said so or
    /// [`set_aside::SAID_EVERY`] has passed, as one line in a minute
    /// of all the links of its node ([`Self::say_together`]). Nothing
    /// said how many a link held, so what it put again was a guess. A
    /// keep asks it, so what the link counted of its refusals past
    /// the few it says whole is said by the clock here too.
    pub(in crate::link) fn say_unkept(&mut self) {
        self.say_refusals_owed(tokio::time::Instant::now());
        let held = self.unkept.len();
        if held == 0 {
            self.unkept_said = None;
            return;
        }
        let at = tokio::time::Instant::now();
        let stands = |(said, when): &(usize, tokio::time::Instant)| {
            *said == held && at.saturating_duration_since(*when) < set_aside::SAID_EVERY
        };
        if self.unkept_said.as_ref().is_some_and(stands) {
            return;
        }
        self.unkept_said = Some((held, at));
        let line = format!(
            "the link with {} holds {held} of the presences {} said unkept here, each to be put \
             again once the store here takes it",
            self.other, self.other
        );
        self.say_together(Kind::Unkept, held, line);
    }
}
