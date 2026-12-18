//! A carry of a lane its cell sprouted on a machine beside this one,
//! asked at the worker socket by the cell that started it.
//!
//! A cell ends a lane it sprouted by the id its sprout was answered
//! ([`super::ended`]), and could move it nowhere: a lane on
//! a machine being emptied, or on the wrong one, waited on its own
//! session, a program on the machine that made it, or the person.
//! Here the cell asks its node, naming the lane by that id, the
//! machine it goes to and why, and nothing else: no hypha, since
//! which hypha the lane works is what this node hears of the one
//! session in its hold, and no machine it stands on, since that is
//! this node's book and what it hears of where a carry moved it
//! ([`super::moved_on::stands_now`]).
//!
//! The lane is the cell's by the terms its end is held to
//! ([`super::its_lane`]), read of this node's own book. This node
//! carries nothing itself: it asks the machine the lane stands on,
//! through the link to it, saying which cell asks and from which
//! hold, and that machine's node judges the ask again by its own
//! book and tells the lane's session, or refuses
//! (`crate::node::asked_carry`). A lane that stands on this machine
//! is carried for no starter: its session carries itself.
//!
//! What that machine answers is its own word, so the cell is
//! answered of the machine, the hold and the machine it goes to
//! that this node asked, and a refusal is said as that machine's,
//! after this node's words of what it asked, plain and bounded as a
//! refusal passed on is.

use serde::{Deserialize, Serialize};
use tokio::net::unix::OwnedWriteHalf;

use super::its_lane::{Cell, Lane, Not};
use crate::link::starts::Unsent;
use crate::node::worker::{Reply, Said, own};
use crate::node::{Shared, stood, write};
use crate::record::{Session, State};
use crate::store::Store;
use crate::wire::{ByAProgram, Response, Starter};

/// The most bytes of the reason a starter's carry says, so that the
/// whole reason its lane is told, which names the cell and its
/// machine first, stays one the machine it goes to takes
/// ([`crate::carry::sessions_why_holds`]).
const WHY_MOST: usize = 512;

/// A carry of a lane the asker's cell sprouted, as the worker socket
/// takes it: the hold it was begun in, as its sprout was answered,
/// the machine it goes to, and why, in a line of [`WHY_MOST`] bytes
/// at most that holds no control or format character.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::node::worker) struct CarryStarted {
    held: String,
    to: String,
    why: String,
}

/// The lane's session told to carry: the machine this node asked
/// it of, which is the one the lane stands on now where a carry
/// moved it, the hold by the id its starter named, and the machine
/// it goes to.
#[derive(Debug, Serialize)]
pub(in crate::node::worker) struct Carried {
    machine: String,
    held: String,
    to: String,
}

/// Answers, on `writing`, the carry `asked` by the process `client`
/// ([`carry_started`]).
pub(in crate::node::worker) async fn carried<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    asked: &CarryStarted,
    mut writing: OwnedWriteHalf,
) {
    let reply: Reply = carry_started(shared, client, asked)
        .await
        .map(Said::CarriedStarted);
    // A client that hung up already hears nothing either way.
    let _ = write(&mut writing, &reply).await;
}

/// Asks the machine the lane held as `asked` names stands on to
/// carry it to the machine named, for the cell of the hold the
/// process `client` runs in, while it is still the one that
/// connected ([`own::asker_hold`]), by the terms this file opens
/// with. The log says who asked, of which machine, and how it ended.
async fn carry_started<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    asked: &CarryStarted,
) -> Result<Carried, String> {
    let CarryStarted { held, to, why } = asked;
    let below = own::asker_hold(&shared.held, client, &shared.processes)?;
    let address = super::super::asking_in(shared, &below)?.address;
    let here = &shared.machine;
    if why.trim().is_empty() || why.len() > WHY_MOST || !crate::carry::sessions_why_holds(why) {
        return Err(format!(
            "{here} asks a lane's carry for its starter only with a reason of {WHY_MOST} bytes \
             at most, in one line that holds no control or format character, so nothing was \
             asked: say why in such a line"
        ));
    }
    let cell = Cell {
        below: &below,
        address: &address,
    };
    let lane = super::its_lane::judged(shared, cell, held).map_err(|not| {
        let (logged, told) = not_carried(&not, cell, held, here);
        said!("{address} in {below} asked to carry {logged}");
        told
    })?;
    let Lane {
        on,
        moved,
        sessions,
    } = lane;
    let (on, stands) = moved.unwrap_or_else(|| (on, held.clone()));
    if on == *here {
        said!("{address} in {below} asked to carry {held}, refused: it stands here");
        return Err(format!(
            "{here} holds {held} itself, and asks a lane's carry for its starter only of a \
             machine beside it, so nothing was carried: ask its session to carry itself"
        ));
    }
    let Some(quest) = hypha_heard(&sessions, &on, &stands) else {
        said!("{address} in {below} asked to carry {stands} on {on}, refused: no one hypha");
        return Err(format!(
            "{here} hears no one session in {stands} on {on} that says the hypha it \
             extends, so nothing was asked: ask again once that session is listed"
        ));
    };
    said!("{address} in {below} asks {on} to carry {stands} to {to:?}, whose start it is");
    let by = ByAProgram {
        unit: below.clone(),
        why: why.clone(),
        standing: crate::carry::Standing::default(),
        starter: Some(Starter {
            cell: address.clone(),
            held: stands.clone(),
        }),
    };
    let told = match shared.asks.carry_asked(&on, &quest, to, by).await {
        Ok(Ok(Response::Carried(_))) => {
            said!("{on} carries {stands} to {to:?} for {address} in {below}");
            return Ok(Carried {
                machine: on,
                held: held.clone(),
                to: to.clone(),
            });
        }
        Ok(Ok(_)) => format!(
            "{here} asked {on} to carry {stands}, and {on} answered with no carry: ask again"
        ),
        Ok(Err(refused)) => format!(
            "{here} asked {on} to carry {stands}, and {on} refused in its own words: {}",
            stood::plain(&refused)
        ),
        Err(Unsent { why, sent: true }) => format!(
            "{here} sent {on} the carry of {stands} and no answer came, so it may be carried \
             all the same; look where it runs before asking again: {why}"
        ),
        Err(Unsent { why, .. }) => {
            format!("{here} asked {on} nothing, so {stands} isn't carried: {why}")
        }
    };
    said!("{on} didn't carry {stands} for {address}: {told}");
    Err(told)
}

/// The hypha the lane held as `stands` on `on` works, as this node
/// hears it of the one session that stands in that hold there: none
/// where it hears no such session, more than one, or one that says
/// no hypha.
fn hypha_heard(sessions: &[Session], on: &str, stands: &str) -> Option<String> {
    let mut its = sessions.iter().filter(|one| {
        one.state != State::Ended && one.machine == on && one.held.as_deref() == Some(stands)
    });
    let (one, None) = (its.next()?, its.next()) else {
        return None;
    };
    one.quest.clone()
}

/// What the log says after who asked to carry `held`, and what
/// `cell` is told, where the hold is no lane it carries ([`Not`]),
/// on the machine `here`.
fn not_carried(not: &Not, cell: Cell<'_>, held: &str, here: &str) -> (String, String) {
    let Cell { below, address } = cell;
    match not {
        Not::Own => (
            format!("{held:?}, refused: its own hold"),
            format!(
                "{here} holds {held} as the hold this session runs in, which is no lane it \
                 sprouted, so nothing is carried: a session asks its own carry with \
                 `mycelium carry HYPHA --to MACHINE --itself --why WHY`"
            ),
        ),
        Not::NoSprout => (
            format!("{held:?}, refused: no sprout of its"),
            format!(
                "{here}'s book names no lane held as {held} that {address} sprouted from \
                 {below}, so nothing is carried: a session carries a lane it sprouted from \
                 the hold it runs in, by the id its sprout was answered"
            ),
        ),
        Not::Claimed { on, claimants } => (
            format!("{held} on {on}, refused: {claimants}"),
            format!(
                "{here}'s book can't say which of the sessions that claim {held} on {on} \
                 {address} started, so nothing is carried: ask that session to carry itself"
            ),
        ),
    }
}
