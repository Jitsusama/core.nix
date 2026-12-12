//! How often an agent's carries may close one session and have it run
//! again where it was before the next carry of it waits. The node
//! notes each failed carry it brings such a session back from, and
//! asks the count as it judges an agent's carry, and of each session
//! the look ahead of an agent's order would bring; this only counts.
//!
//! A carry is counted by when it began, which the node knows of each
//! one it brings a session back from, a stopped run's among them.
//! One that took the hour to fail is so counted for nothing, and
//! could close its session no oftener than that. The node brings
//! a session back where it saw it run here again inside the wait it
//! gives it, or started it itself. Where it did neither, as where a
//! hold still named the session as that wait ended, the carry is
//! counted for nothing, whenever the session runs after.
//!
//! What is counted is kept in the node's memory alone, so a node
//! started again has counted nothing: an agent then has its most
//! again within the hour. Whatever starts a node again, as a switch
//! of its machine's system may, so starts every count there from
//! nothing.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use jiff::{RoundMode, SignedDuration, Timestamp, TimestampRound, Unit};

use crate::acts::TELLS;

/// The most failed carries of one session, begun within [`WITHIN`],
/// that it may run here again after before an agent's next carry of
/// it waits ([`Returns::again`]). Each such carry closes the session,
/// and it comes back by a start no limit on new work counts or by its
/// own holder, which asks no start at all, so an agent ordering the
/// same carry over and over would close and open one session without
/// end.
pub(in crate::node) const MOST: usize = 3;

/// How far back [`Returns::again`] counts the carries a session came
/// back from, by when each began.
pub(in crate::node) const WITHIN: SignedDuration = SignedDuration::from_hours(1);

/// When each failed carry began that a session ran here again after,
/// by the session's id: the [`MOST`] noted last of each, since no
/// earlier one changes what [`Returns::again`] answers. So what is
/// held is three times for each session an agent's failed carry
/// closed here since the node started, and nothing of any other. No
/// most is set on those sessions: each is one that stood here, and a
/// most that a round of more sessions than it could get past would
/// pace none of them.
#[derive(Debug, Default)]
pub(in crate::node) struct Returns(Mutex<BTreeMap<String, Vec<Timestamp>>>);

impl Returns {
    /// Notes that `session` ran here again after a failed carry of it
    /// that began at `began`. A node brings a session back only from
    /// the newest carry it keeps of it, so a session's carries are
    /// noted in the order they began.
    pub(in crate::node) fn note(&self, session: &str, began: Timestamp) {
        let mut returns = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let carries = returns.entry(session.to_owned()).or_default();
        carries.push(began);
        if carries.len() > MOST {
            carries.remove(0);
        }
    }

    /// When the newest failed carry noted of `session` began, or none
    /// where none is noted.
    #[must_use]
    pub(in crate::node) fn newest(&self, session: &str) -> Option<Timestamp> {
        let returns = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        returns.get(session)?.iter().max().copied()
    }

    /// When an agent may next ask a carry of `session`, as from `now`,
    /// where it ran here again after [`MOST`] failed carries that
    /// began within [`WITHIN`] before `now`: once the earliest of
    /// those began that long ago, said as the whole minute at
    /// or after that, so an asker told a minute asks at it and is
    /// let. After a fourth such carry, as the node's own carry to
    /// ease its machine may bring one, it is the second that the wait
    /// is counted from. None where it came back from fewer, so the
    /// carry goes ahead. A carry dated after `now`, as a clock set
    /// back leaves one, counts until an hour past its date.
    #[must_use]
    pub(in crate::node) fn again(&self, session: &str, now: Timestamp) -> Option<Timestamp> {
        let returns = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let counted = (returns.get(session)?.iter()).filter(|began| within(**began, now));
        if counted.clone().count() < MOST {
            return None;
        }
        let lifts = counted.min()?.checked_add(WITHIN).ok()?;
        let to_the_minute = TimestampRound::new()
            .smallest(Unit::Minute)
            .mode(RoundMode::Ceil);
        lifts.round(to_the_minute).ok()
    }
}

/// Whether `began` is less than [`WITHIN`] before `now`, or after it.
fn within(began: Timestamp, now: Timestamp) -> bool {
    now.duration_since(began) < WITHIN
}

/// Who asks a carry the count may hold ([`refusal`]), each told in
/// words of its own, since what each may do next differs.
#[derive(Clone, Copy, Debug)]
pub(in crate::node) enum Asks {
    /// A session, as an agent, of itself.
    Own,
    /// An agent that orchestrates the session's quest, by an order.
    Order,
    /// A program on the machine that made this room, of its seat.
    Program,
}

/// Why the carry `asks` of the session going by `address` waits
/// until `again` ([`Returns::again`]), and what its asker does: no
/// call of an agent's or a program's lifts the wait, so it asks
/// again then, and where the session must move sooner its
/// orchestrator is told. A session that asks of itself is told to
/// tell its own; who orders may have none above it and a program is
/// no session, so each of those ends on who is told by whoever
/// meets it ([`TELLS`]). The minute is said in UTC with its
/// `Z`, since a session may be read on from a machine in another
/// zone, and with no day, so a wait that ends past midnight reads
/// as an earlier time than now.
#[must_use]
pub(in crate::node) fn refusal(asks: Asks, address: &str, again: Timestamp) -> String {
    let clock = again.strftime("%H:%MZ");
    let closed = format!(
        "{address} was closed and run again here by {MOST} failed carries begun within the \
         hour"
    );
    match asks {
        Asks::Own => format!(
            "{closed}, so an agent's carry of it waits until {clock}: ask it again then. \
             Nothing asked from here lifts that wait: where it must move sooner, tell your \
             orchestrator, as a finding"
        ),
        Asks::Order => format!(
            "{closed}, so an agent's order to carry it waits until {clock}: order it again \
             then. Nothing an agent asks lifts that wait: where it must move sooner, {TELLS}"
        ),
        Asks::Program => format!(
            "{closed}, so a program's carry of its seat waits until {clock}: ask it again \
             then. Nothing a program asks lifts that wait: where the seat must move sooner, \
             {TELLS}"
        ),
    }
}
