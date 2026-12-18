//! How long an armed node's start or stop of a machine took, step
//! by step, kept as one line of the node's timings
//! ([`crate::timings`]) once it ended, so the slowest step of a
//! machine's turn-up is read from what happened.
//!
//! A stop is its provider's call alone ([`PROVIDER`]), which
//! returns once the machine is stopped. A start goes on past its
//! provider's: the node that asked reads what it holds of the
//! machine each [`HEARD_EVERY`] until the machine says itself with
//! a boot it hadn't before ([`HEARD`]), its room lacks nothing a
//! session there would want ([`READY`]), and it took its first
//! work, a run ([`RUN`]) or a session ([`SESSION`]). A run is its
//! first work whatever it lacks, since nothing a session would
//! lack keeps a run off a machine
//! ([`crate::placement::as_a_run_meets`]), and a machine made for
//! runs alone lacks a thing for good; a session is, once it lacks
//! nothing. A step that didn't happen is left out, never said as
//! nothing: a start that took no work within [`TAKEN_WITHIN`] of
//! being ready is kept with the steps it reached, and one neither
//! ready nor at a run within [`READY_WITHIN`] of its asking is
//! kept failed at the step it never reached. Each is one watch
//! with an end, begun by an asking that ended well, so a node
//! that asks nothing reads nothing more at rest.

use std::time::Duration;

use jiff::Timestamp;
use tokio::time::Instant;

use super::super::Shared;
use super::acts::{self, Ended};
use crate::facts;
use crate::store::Store;
use crate::timings::{Act, Record, Took, millis};

/// The step from an asking to its provider's call returning.
pub(super) const PROVIDER: &str = "provider";

/// The step to the node first holding the machine's own record,
/// said now, of a boot it hadn't before.
pub(super) const HEARD: &str = "heard";

/// The step to that record's room lacking nothing.
pub(super) const READY: &str = "ready";

/// The step to the machine's queue first holding a run, whatever
/// its record says it lacks.
pub(super) const RUN: &str = "run";

/// The step to the machine's node first holding a session, once
/// its record lacks nothing.
pub(super) const SESSION: &str = "session";

/// For how long after its asking a machine started is watched for
/// a room that lacks nothing: twenty minutes, past which its start
/// is kept as failed where it took no run.
pub(super) const READY_WITHIN: Duration = Duration::from_secs(20 * 60);

/// For how long after it was ready a machine started is watched
/// for its first work: ten minutes, past which its start is kept
/// with what it reached.
pub(super) const TAKEN_WITHIN: Duration = Duration::from_secs(10 * 60);

/// How often the node reads what it holds of a machine it started,
/// while its start is timed.
pub(super) const HEARD_EVERY: Duration = Duration::from_secs(1);

/// Where a start being timed stands once the node has read what it
/// holds of its machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stands {
    /// Its machine is watched still.
    Watched,
    /// Its line is whole: it took its first work, or was ready
    /// and took none in time.
    Whole,
    /// Its line ends at the step named, which it never reached.
    Short(&'static str),
}

/// A start being timed: when it was asked, the boot its machine
/// said before, and each step as it finished.
#[derive(Debug)]
pub(super) struct Timed {
    began: Instant,
    last: Instant,
    boot: Option<String>,
    ready: Option<Instant>,
    steps: Vec<Took>,
}

impl Timed {
    /// A start asked at `now` of a machine the node held `before`
    /// as its record stood then.
    pub(super) fn asked(before: Option<&facts::Machine>, now: Instant) -> Self {
        Self {
            began: now,
            last: now,
            boot: before
                .and_then(|one| one.booted.as_ref())
                .map(|booted| booted.at.clone()),
            ready: None,
            steps: Vec::new(),
        }
    }

    /// Whether `step` finished.
    fn took(&self, step: &str) -> bool {
        self.steps.iter().any(|took| took.step == step)
    }

    /// Keeps that `step` finished at `now`, timed from the step
    /// before it, once.
    fn step(&mut self, step: &str, now: Instant) {
        if self.took(step) {
            return;
        }
        self.steps.push(Took {
            step: step.to_owned(),
            ms: millis(now.saturating_duration_since(self.last)),
        });
        self.last = now;
    }

    /// Keeps that its provider's call returned at `now`.
    pub(super) fn provider(&mut self, now: Instant) {
        self.step(PROVIDER, now);
    }

    /// Whether `one` says a boot other than the one the machine
    /// said before its start was asked; a record that says no boot
    /// says nothing against it.
    fn booted_since(&self, one: &facts::Machine) -> bool {
        (one.booted.as_ref()).is_none_or(|booted| Some(&booted.at) != self.boot.as_ref())
    }

    /// Takes what the node holds of the machine, `one`, at `now`,
    /// `said` being the time its record is weighed against, and
    /// answers where the start stands then ([`Stands`]).
    pub(super) fn hears(
        &mut self,
        one: Option<&facts::Machine>,
        (now, said): (Instant, Timestamp),
    ) -> Stands {
        let up = one.filter(|one| acts::said_now(one, said) && self.booted_since(one));
        if let Some(one) = up {
            self.step(HEARD, now);
            let room = one.room.as_ref();
            let lacks = room.and_then(|room| room.lacks.as_ref());
            if self.ready.is_none() && lacks.is_some_and(Vec::is_empty) {
                self.step(READY, now);
                self.ready = Some(now);
            }
            let running = room.and_then(|room| room.in_hand.as_ref());
            if running.is_some_and(|in_hand| in_hand.running > 0) {
                self.step(RUN, now);
            }
            if self.ready.is_some() && one.holds.is_some_and(|holds| holds > 0) {
                self.step(SESSION, now);
            }
        }
        if self.took(RUN) || self.took(SESSION) {
            return Stands::Whole;
        }
        match self.ready {
            Some(ready) if now.saturating_duration_since(ready) >= TAKEN_WITHIN => Stands::Whole,
            None if now.saturating_duration_since(self.began) >= READY_WITHIN => {
                Stands::Short(if self.took(HEARD) { READY } else { HEARD })
            }
            _ => Stands::Watched,
        }
    }

    /// The line of this start of `machine`, asked by `from`'s node,
    /// as it ended at `at`: whole from its asking to its last step,
    /// as the sum of its steps so the two never differ by what a
    /// millisecond rounds away, `failed` the step it never reached,
    /// where there is one.
    pub(super) fn record(
        self,
        (machine, from): (&str, &str),
        failed: Option<&str>,
        at: Timestamp,
    ) -> Record {
        Record {
            at: at.to_string(),
            act: Act::Start,
            subject: machine.to_owned(),
            from: from.to_owned(),
            to: Some(machine.to_owned()),
            failed: failed.map(str::to_owned),
            ms: self.steps.iter().map(|took| took.ms).sum(),
            steps: self.steps,
        }
    }
}

/// The line of a stop of `machine` that `from`'s node asked of its
/// provider, whose call `took` so long and `ended` so, said at
/// `at`: none where its provider was asked nothing.
pub(super) fn stopped(
    ended: &Ended,
    (machine, from): (&str, &str),
    (took, at): (Duration, Timestamp),
) -> Option<Record> {
    let failed = match ended {
        Ended::Stopped => None,
        Ended::Refused(_) => Some(PROVIDER.to_owned()),
        Ended::Kept(_) | Ended::NotOurs(_) => return None,
    };
    Some(Record {
        at: at.to_string(),
        act: Act::Stop,
        subject: machine.to_owned(),
        from: from.to_owned(),
        to: Some(machine.to_owned()),
        failed,
        ms: millis(took),
        steps: vec![Took {
            step: PROVIDER.to_owned(),
            ms: millis(took),
        }],
    })
}

impl<S: Store> Shared<S> {
    /// What this node holds of `machine` now, none where it holds
    /// no record of it.
    pub(super) fn held_of(&self, machine: &str) -> Option<facts::Machine> {
        (self.others().into_iter()).find(|one| one.name == machine)
    }

    /// Keeps `record` as a line of the node's timings, off its own
    /// thread.
    pub(super) async fn keeps_timed(&self, record: Record) {
        let timings = self.timings.clone();
        let _ = tokio::task::spawn_blocking(move || timings.keep_today(&record)).await;
    }

    /// Watches `machine`, whose start `timed` holds so far, each
    /// `every` until its line is whole ([`Timed::hears`]), and
    /// keeps that line in the node's timings.
    pub(super) async fn times_start(self, machine: String, mut timed: Timed, every: Duration) {
        loop {
            tokio::time::sleep(every).await;
            let one = self.held_of(&machine);
            let failed = match timed.hears(one.as_ref(), (Instant::now(), Timestamp::now())) {
                Stands::Watched => continue,
                Stands::Whole => None,
                Stands::Short(step) => Some(step),
            };
            let record = timed.record((&machine, &self.machine), failed, Timestamp::now());
            self.keeps_timed(record).await;
            return;
        }
    }
}
