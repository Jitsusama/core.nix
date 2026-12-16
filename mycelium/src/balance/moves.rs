//! What a reading would move off a machine that is over: one idle
//! session and a machine with room to take it, said in that machine's
//! row and nothing more. It is the first of what turns a reading into
//! an act, and the only part yet: nothing asks a carry by it.

use serde::{Deserialize, Serialize};

use super::Load;
use crate::record::{Session, State};

/// The session a machine that is over would give up, and where to, as
/// one reading alone can tell it: from the sessions the realm knows
/// and each machine's row, so nodes that read the same sessions and
/// rows at the same time, each by its own clock, say the same.
/// Nothing carries it. A machine's own node judges what may leave
/// it, knowing what no reading does (what is on the person's screen,
/// what a session is part way through, how firm the ground it would
/// go to is), so this names only where a move would begin.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WouldMove {
    /// The address of its session idle longest that leads no other:
    /// since the earliest time, one saying no time it reads after
    /// those that do, then by address. A session leads another where
    /// one that hasn't ended, other than itself, says it answers to
    /// it. None where it has no such session.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    /// A machine that takes work and has room, refuses none by a
    /// taint, and whose facts aren't too old to place by, which facts
    /// that say no time or one too far ahead are: the next
    /// of them in turn, the lightest first, so machines over
    /// together name different ones while they last. The turns go
    /// by the names of the machines over that name a session, so
    /// nodes that read the same rows and sessions at the same time
    /// say the same in whatever order they hold them, and one with
    /// nothing to move names the lightest and spends no turn.
    /// One new work is kept off, by the cordon's key alone, is named
    /// only where no other has room. A machine may say that key of
    /// itself, which every node reads alike. A node also marks the
    /// rows it answers with, and may hold no row of a machine that
    /// another holds: a cordon its maker's marks give, the node's own
    /// taints file and its saying a machine it hasn't heard is out
    /// of reach are among its marks.
    /// So it may name another machine than the rest.
    /// None where there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

/// Writes into each of `loads` that takes work and is over what it
/// would move ([`WouldMove`]), taking the turns by machine name and
/// not by where a row stands: each node reads its own machine first.
pub(super) fn say(loads: &mut [Load], sessions: &[Session]) {
    let roomy = roomy(loads);
    let mut over: Vec<&mut Load> = (loads.iter_mut())
        .filter(|one| one.ready && one.over)
        .collect();
    over.sort_by(|one, other| one.machine.cmp(&other.machine));
    let mut turn = 0;
    for load in over {
        let session = longest_idle(&load.machine, sessions);
        // One with nothing to move names the lightest, wherever its
        // name stands, and takes it from no other.
        let next = if session.is_some() { turn } else { 0 };
        let to = (!roomy.is_empty()).then(|| roomy[next % roomy.len()].clone());
        turn += usize::from(session.is_some());
        load.would_move = Some(WouldMove { session, to });
    }
}

/// Why a machine that takes work and has room is no place a session
/// would move to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Unfit {
    /// It refuses work by a taint.
    Refuses,
    /// Its facts say no time, or one too far from now to place by.
    Stale,
}

/// How `one` stands as a place a session would move to: nothing
/// where it takes no work or has no room, which is no place at all;
/// else that it is one, or why it isn't, a refusal before old facts,
/// as its row stands. The target and the sentence of a move with
/// nowhere to go both read this, so they can't part.
pub(super) fn place(one: &Load) -> Option<Result<(), Unfit>> {
    if !(one.ready && one.room) {
        return None;
    }
    Some(if one.refuses.is_some() {
        Err(Unfit::Refuses)
    } else if one.fresh() {
        Ok(())
    } else {
        Err(Unfit::Stale)
    })
}

/// Whether a session could go to the machine of the row `one`, as
/// it stands: it takes work, has room, refuses none by a taint and
/// its facts aren't too old to place by ([`place`]).
pub(crate) fn takes_a_session(one: &Load) -> bool {
    place(one) == Some(Ok(()))
}

/// A row for another module's cases: the machine `name`, which
/// takes work, its facts said now, spending `spent` of its
/// processors, with room where `space`.
#[cfg(test)]
pub(crate) fn row(name: &str, spent: f64, space: bool) -> Load {
    Load {
        machine: name.to_owned(),
        ready: true,
        processor: Some(spent),
        load: Some(spent),
        room: space,
        age: Some(0),
        ..Load::default()
    }
}

/// The machines of `loads` a session could go to, best first: those
/// new work is kept off only where there is no other.
fn roomy(loads: &[Load]) -> Vec<String> {
    let mut roomy: Vec<&Load> = loads
        .iter()
        .filter(|one| place(one) == Some(Ok(())))
        .collect();
    roomy.sort_by(|one, other| {
        (one.cordoned.is_some().cmp(&other.cordoned.is_some()))
            .then_with(|| (one.load.unwrap_or(1.0)).total_cmp(&other.load.unwrap_or(1.0)))
            .then_with(|| one.machine.cmp(&other.machine))
    });
    if roomy.first().is_some_and(|best| best.cordoned.is_none()) {
        roomy.retain(|one| one.cordoned.is_none());
    }
    roomy.into_iter().map(|one| one.machine.clone()).collect()
}

/// The address of the session of `machine` idle longest that leads no
/// other, if it has one.
fn longest_idle(machine: &str, sessions: &[Session]) -> Option<String> {
    let since = |one: &Session| {
        let said = one.since.as_deref()?;
        said.parse::<jiff::Timestamp>().ok()
    };
    sessions
        .iter()
        .filter(|one| one.machine == machine && one.state == State::Idle)
        .filter(|one| !leads(one, sessions))
        .min_by_key(|&one| {
            let since = since(one);
            (since.is_none(), since, one.address.as_str())
        })
        .map(|one| one.address.clone())
}

/// Whether a session of `sessions` that hasn't ended, other than
/// `session`, says it answers to it.
fn leads(session: &Session, sessions: &[Session]) -> bool {
    sessions.iter().any(|other| {
        other.id != session.id
            && other.state != State::Ended
            && (other.orchestrated_by.as_deref()).is_some_and(|said| session.goes_by(said))
    })
}
