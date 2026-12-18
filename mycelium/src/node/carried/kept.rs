//! What is kept beside the line of a carry that failed, and the
//! telling of one an earlier run of the node kept untold.

use super::super::{FailedHere, Shared, TOLD_STOPPED_EACH};
use super::OwnFailed;
use crate::carry::{easing, kept, ordered, settle};
use crate::record::Session;
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// Keeps beside the line of each carry of `sessions` to `to` ordered
    /// from here since `began`, the oldest of each, which is the one
    /// carried on from then, that it failed at
    /// `step`, which said `why` ([`kept::failure`]), and where that
    /// failure `arose`, where the node can tell ([`kept::arisen`]);
    /// where one can't be
    /// kept, the log says so, and that carry stands as it did before.
    /// It answers the id of each carry it kept so, having marked each
    /// as this run's own before its line is written, so no look takes
    /// it for one an earlier run left untold.
    pub(in crate::node) fn keep_failed(
        &self,
        sessions: &[Session],
        to: &str,
        began: jiff::Timestamp,
        failed: (&str, &str),
        arose: Option<crate::carry::Arose>,
    ) -> Vec<String> {
        let carries = kept::read(&self.carries, began).unwrap_or_default();
        let now = jiff::Timestamp::now();
        // Who asked, as this carrying was judged while its asker ran:
        // all a node started again has to start its session as.
        let asked = self.vouched.as_ref().and_then(|vouched| vouched.kept());
        let mut ids = Vec::new();
        for session in sessions {
            let id = easing::id(session);
            let kept = carries
                .iter()
                // Newest first, so its own is the last: one ordered
                // since is another carry's, which may not have failed.
                .rev()
                .find(|carry| {
                    carry.said("session") == id
                        && carry.said("to") == to
                        && carry.said("from") == self.machine
                })
                .ok_or_else(|| "no line of it is kept".to_owned())
                .and_then(|carry| {
                    self.own_failed(&carry.id);
                    let failure = kept::failure(&carry.id, failed, asked.clone(), now);
                    ordered::keep(&self.carries, &kept::arisen(failure, arose))
                        .map(|()| ids.push(carry.id.clone()))
                        .map_err(|error| error.to_string())
                });
            if let Err(error) = kept {
                said!(
                    "that {}'s carry to {to} failed couldn't be kept, so it reads as on its \
                     way: {error}",
                    session.address.escape_debug()
                );
            }
        }
        self.said.sessions_said();
        ids
    }

    /// Marks the failed carry `id` as this run's own to tell of, and
    /// answers whether it wasn't so marked before.
    pub(in crate::node) fn own_failed(&self, id: &str) -> bool {
        self.failed_held().mark(id)
    }

    /// What this run holds in memory of failed carries, as it stands
    /// though a task that held it panicked.
    pub(super) fn failed_held(&self) -> std::sync::MutexGuard<'_, OwnFailed> {
        self.kept_failed
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Holds, in this run's memory and in no line, that the limits
    /// pacing agents refused again, until `room`, the start the
    /// failed carry `id` is owed here, and lets go of it as this
    /// run's own: its record says already that it is owed a start
    /// they paced, and a look from `room` on asks it. What it gives:
    /// a carry paced over and over grows no record.
    pub(in crate::node) fn pace_again(&self, id: &str, room: jiff::Timestamp) {
        self.failed_held().pace_again(id, room);
    }

    /// Keeps, beside the line of each of `carries`, which this node
    /// kept as failed, that it has told whoever answers for it, or
    /// found nobody to tell ([`kept::told_failed`]). Where that can't
    /// be kept the log says so, and a node started again tells of that
    /// carry once more.
    pub(in crate::node) fn keep_failed_told(&self, carries: &[String]) {
        let now = jiff::Timestamp::now();
        for id in carries {
            if let Err(error) = ordered::keep(&self.carries, &kept::told_failed(id, now)) {
                said!(
                    "that the failed carry {} was told of couldn't be kept, so a node \
                     started again tells of it once more: {error}",
                    id.escape_debug()
                );
            }
        }
    }

    /// Keeps, beside the line of each of `carries` whose session is
    /// among those `here` holds, that it is owed a start here which
    /// the person's stop of agents' starts refused
    /// ([`kept::held_back`]), after the line that says it was told
    /// of, and lets go of it as this run's own to tell of: so a look
    /// once the stop is let go, by this run or a later one, takes it
    /// as left untold and does here of it what a node does as a carry
    /// fails ([`Self::tell_failed_untold`]). Until 10 December 2026
    /// nothing did: a session whose carry failed while the person's
    /// stop stood rested closed once the stop was let go too, which
    /// a term of the mover's turn-on names. What it gives: a stop
    /// holds such a session closed only while it stands. Where the
    /// line can't be kept the log says so, and the session rests.
    ///
    /// So too of each whose session's start the limits pacing agents
    /// refused, kept with when they said there is room
    /// ([`kept::paced_back`]): until 12 December 2026 nothing asked
    /// again, and such a session rested closed for good. What it
    /// gives: the limits hold it closed only until they have room.
    pub(in crate::node) fn keep_held(&self, carries: &[String], here: &FailedHere) {
        let now = jiff::Timestamp::now();
        let of = |carry: &str, id: &str| {
            (carry.strip_prefix(id)).is_some_and(|rest| rest.starts_with(':'))
        };
        for id in carries {
            let Some((_, room)) = (here.held.iter()).find(|(session, _)| of(id, session)) else {
                continue;
            };
            let (line, until) = match room {
                None => (kept::held_back(id, now), "the person's stop is let go"),
                Some(room) => (
                    kept::paced_back(id, now, *room),
                    "the limits pacing agents have room",
                ),
            };
            if let Err(error) = ordered::keep(&self.carries, &line) {
                said!(
                    "that the failed carry {} is owed a start here once {until} \
                     couldn't be kept, so its session rests closed: {error}",
                    id.escape_debug()
                );
                continue;
            }
            self.failed_held().let_go(id);
        }
    }

    /// Tells of each carry from here an earlier run of this node kept
    /// as failed and never said it told of ([`kept::untold`]), once,
    /// and keeps that it did. A node tells of a failed carry in the
    /// one task that carried it on, which a stop of the node ends, a
    /// take among them: until 9 December 2026 one stopped between
    /// keeping a failure and telling of it told nobody, ever, so a
    /// session closed here and started nowhere went unsaid. What it
    /// gives: whoever answers for the work hears that it stopped,
    /// across a take too. One this run kept as failed is its own task's
    /// to tell of, and is passed over; so is one a node kept before it
    /// kept why, which may have been told of long since. What the
    /// stopped run did here of the carry isn't kept, and until 9
    /// December 2026 nothing was done here of it again, so a session
    /// a stop caught between its carry's failure and its start here
    /// rested closed. Before it tells, the node now does of it what
    /// it does as a carry fails ([`Self::back_failed`]), off its
    /// loop, where it can say as whom the session starts again
    /// ([`Self::stopped_here`]), and tells what that came to; where
    /// it can't, it tells at once and says why none is brought back.
    /// One told of and kept as owed a start here that the person's
    /// stop of agents' starts refused ([`Self::keep_held`]) is among
    /// the untold again, this run's own too: it is passed over while
    /// the stop stands, or whether it does can't be told, and done
    /// so at the first look after. One kept as owed a start the
    /// limits pacing agents refused is among them the same, and is
    /// passed over until the minute they said there is room, and
    /// while the stop stands. One they pace again as it is asked
    /// gains no line: this run holds the minute they say then
    /// ([`Self::pace_again`]), and a node started since asks at its
    /// first look. One owed a start so, by the stop or the limits,
    /// is looked for with no end, whenever its carry was ordered:
    /// what it gives is that no clock closes a session for good
    /// with nobody told. Any other is told of only within the week
    /// its carry is looked for.
    /// At most [`TOLD_STOPPED_EACH`] are told of at a look, the rest
    /// at later ones, so a record nobody trimmed can't flood a cell.
    /// A carry a stopped run told and kept no end of is kept as
    /// failed first ([`Self::end_unended`]), so it is among them.
    pub(in crate::node) fn tell_failed_untold(&self) {
        let now = jiff::Timestamp::now();
        // Before the carries a stopped run left are kept as failed:
        // a claim it laid says which of them it never packed.
        self.claims_left(now);
        self.end_unended(now);
        self.failed_untold_at(now);
    }

    /// Whether the limits paced the start `one` is owed again, since
    /// its line was kept, until a time after `now`.
    fn paced_past(&self, one: &kept::Untold, now: jiff::Timestamp) -> bool {
        self.failed_held().paced_past(&one.carry.id, now)
    }

    /// [`Self::tell_failed_untold`], as a look at `now`: the time is
    /// handed so that a case holds, either side of the minute a
    /// paced start has room, which look asks it again.
    pub(in crate::node) fn failed_untold_at(&self, now: jiff::Timestamp) {
        // One owed a start is looked for with no end, since whoever
        // answers for it heard that it is asked again; any other for
        // the week its carry is, past which it may be long told of.
        let since = now.checked_sub(settle::LOOKED_FOR).unwrap_or(now);
        let Ok(untold) = kept::untold(&self.carries, jiff::Timestamp::MIN) else {
            return;
        };
        // One the person's stop held closed waits for the stop to be
        // let go, unmarked, so the look after takes it.
        let stands = self.starts.stopped();
        let stopped = (untold.into_iter())
            .filter(|one| one.carry.said("from") == self.machine)
            .filter(|one| one.held || one.paced.is_some() || one.carry.at >= since)
            .filter(|one| !((one.held || one.paced.is_some()) && stands))
            .filter(|one| {
                one.paced
                    .is_none_or(|room| room <= now && !self.paced_past(one, now))
            })
            .filter(|one| self.own_failed(&one.carry.id))
            .take(TOLD_STOPPED_EACH);
        let mut back = Vec::new();
        for one in stopped {
            match self.stopped_here(&one) {
                Ok(vouched) => back.push((one, vouched)),
                Err(here) => self.tell_stopped_kept(&one, &here),
            }
        }
        if back.is_empty() {
            return;
        }
        // It waits on each session and on its holder: off the loop.
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            let (node, within) = (self.clone(), runtime.clone());
            drop(runtime.spawn_blocking(move || within.block_on(node.back_stopped(back))));
        } else {
            // None is brought back where no task can be started to
            // wait on the session. Whoever is told may stand on
            // another machine, so the why names this one.
            let machine = &self.machine;
            let why = format!("{machine}'s node could start no task to bring it back on");
            for (one, _) in &back {
                let address = one.carry.said("address").to_owned();
                let here = FailedHere {
                    not: vec![(address, why.clone())],
                    ..FailedHere::default()
                };
                self.tell_stopped_kept(one, &here);
            }
        }
    }
}
