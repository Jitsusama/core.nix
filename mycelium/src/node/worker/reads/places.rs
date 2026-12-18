//! The places a worker beside has for the asks of how its take went that
//! are in hand here, and how they are shared among the holds that ask: kept
//! apart from `../reads.rs`, which gives each ask its turn.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use tokio::sync::Semaphore;

use super::told_of;

/// How many asks of how one worker beside's take went are in hand at once
/// across every connection here: one with that machine and the rest waiting
/// on it. Each crosses the link to that machine, whose far end hands its
/// node two at once and refuses any past them ([`crate::link`]'s `stood`),
/// and is waited on for as long as a link's ask is, and as long again where
/// the link dropped under it and it is asked once more. So the sessions'
/// account has one with a worker at a time, which leaves the other to
/// whoever asks at the node's own socket while that machine's node answers
/// inside the wait: one it doesn't answer may still be with it when the
/// next is handed. And so many wait and no more, since each that waits is a
/// link's wait longer for whoever is behind it: a hold that asks and asks
/// again is refused past its share of them ([`STOOD_OF_A_HOLD`]). An ask of
/// the node's own machine crosses no link and has no place among these.
const STOOD_IN_HAND: usize = 4;

/// How many of a machine's [`STOOD_IN_HAND`] one hold has at once: half
/// of them, so a hold that asks and asks again leaves the other two
/// to the other holds together, and it takes two holds to keep a
/// third from a machine's word.
const STOOD_OF_A_HOLD: usize = 2;

/// The asks in hand of how one worker beside's take went.
struct InHand {
    /// The machine's turn: one ask is with it at a time.
    turn: Arc<Semaphore>,
    /// How many each hold has in hand, none of them none.
    holds: BTreeMap<String, usize>,
}

/// The asks in hand at each worker beside, by the machine's name as a link
/// here holds it. A worker has a turn of its own, since what a turn leaves
/// free is each link's own: a worker that answers nothing keeps no session
/// from another machine's word. One with no ask in hand is kept no longer
/// ([`Place`]).
static STOOD_TURNS: Mutex<BTreeMap<String, InHand>> = Mutex::new(BTreeMap::new());

/// A place among the asks in hand of how a worker's take went, the hold's
/// that asked, given back as it is let go: however its ask ends, answered,
/// hung up on or refused for a fence said since.
pub(super) struct Place {
    machine: String,
    held: String,
    /// The machine's turn, which the ask waits in.
    pub(super) turn: Arc<Semaphore>,
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut machines = STOOD_TURNS.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(in_hand) = machines.get_mut(&self.machine) else {
            return;
        };
        if let Some(asks) = in_hand.holds.get_mut(&self.held) {
            *asks = asks.saturating_sub(1);
            if *asks == 0 {
                in_hand.holds.remove(&self.held);
            }
        }
        if in_hand.holds.is_empty() {
            machines.remove(&self.machine);
        }
    }
}

/// Why an ask of how a machine's take went has no place.
#[derive(Debug, PartialEq, Eq)]
enum Full {
    /// The hold that asks has [`STOOD_OF_A_HOLD`] in hand already.
    Hold,
    /// The machine has [`STOOD_IN_HAND`] in hand already, for the holds
    /// named, each with how many are its.
    Machine(String),
}

/// A place among the asks of how `machine`'s take went, a machine a
/// link here reaches, for the hold `held`, kept for as long as what
/// is returned is; or why it has none: the hold's own share being in
/// hand, which is looked at first so a hold is told of its own asks
/// before it is told of a machine's, or the machine's.
fn place(machine: &str, held: &str) -> Result<Place, Full> {
    let mut machines = STOOD_TURNS.lock().unwrap_or_else(PoisonError::into_inner);
    let asked = machines.get(machine);
    let own = asked.and_then(|in_hand| in_hand.holds.get(held)).copied();
    if own.unwrap_or(0) >= STOOD_OF_A_HOLD {
        return Err(Full::Hold);
    }
    if let Some(in_hand) = asked
        && in_hand.holds.values().sum::<usize>() >= STOOD_IN_HAND
    {
        let holds: Vec<String> = (in_hand.holds.iter())
            .map(|(hold, asks)| format!("{asks} of {hold}'s"))
            .collect();
        return Err(Full::Machine(holds.join(", ")));
    }
    let in_hand = machines
        .entry(machine.to_owned())
        .or_insert_with(|| InHand {
            turn: Arc::new(Semaphore::new(1)),
            holds: BTreeMap::new(),
        });
    *in_hand.holds.entry(held.to_owned()).or_default() += 1;
    Ok(Place {
        machine: machine.to_owned(),
        held: held.to_owned(),
        turn: Arc::clone(&in_hand.turn),
    })
}

/// A place for the ask the session in `held` makes of how `machine`'s take
/// went ([`place`]), or what that session hears where it has none, having
/// said so on the log: by the hold and the machine, and of a machine's four
/// by the holds they are in hand for. The session is told how many and
/// never whose.
pub(super) fn taken(machine: &str, held: &str) -> Result<Place, String> {
    let full = match place(machine, held) {
        Ok(place) => return Ok(place),
        Err(full) => full,
    };
    let refused = format!("the worker's session in {held} is refused how {machine}'s take went");
    Err(match full {
        Full::Hold => {
            told_of(
                held,
                format!("{refused}, {STOOD_OF_A_HOLD} asks of it being in hand for that hold"),
            );
            format!(
                "{STOOD_OF_A_HOLD} asks of how {machine}'s take went are with this node or \
                 wait on it already for this session's hold, as many as one hold has of a \
                 machine's {STOOD_IN_HAND}, through its worker socket: ask again once one is \
                 answered"
            )
        }
        Full::Machine(holds) => {
            told_of(
                held,
                format!("{refused}, {STOOD_IN_HAND} asks of it being in hand: {holds}"),
            );
            format!(
                "{STOOD_IN_HAND} asks of how {machine}'s take went are with this node or \
                 wait on it already, through its worker socket: ask again once one is \
                 answered"
            )
        }
    })
}
