//! The lanes a cell sprouted, told to it.
//!
//! A cell that ends its work ends each lane it sprouted, as that
//! lane's starter ([`super::ended`]), and what each sprout answered
//! is gone once its session has started again, so nothing told it
//! which lanes those were. The worker socket tells it from this
//! node's book of starts: each hold whose newest line names the
//! asking cell its starter and the hold that cell runs in the one it
//! was sprouted from, here or on a machine beside, which are the
//! lanes an end asked as their starter would take.
//!
//! A lane that ended is told no more, by what this node keeps of an
//! end: one held here once nothing of it lies among the held
//! sessions or how it ended is kept there, one beside while this node
//! keeps that its machine answered an end this node relayed. One
//! beside whose end went to the link unanswered may have ended or may
//! run on: it is told with when that end was asked, until an answer
//! comes or this node keeps the end no more. A machine beside says
//! nothing over a link of a lane that ended there with no end asked
//! through this node, so such a lane is told until the book lets its
//! line go, with no address once no session is listed in its hold;
//! and so is one whose end this node relayed, once it keeps that no
//! more.
//!
//! The read takes nothing and writes nothing, in the book or the log.

use std::collections::BTreeMap;
use std::fs;

use serde::Serialize;
use serde_json::Value;
use tokio::net::unix::OwnedWriteHalf;

use super::super::super::{Shared, write};
use super::super::{Reply, Said, own};
use crate::forage;
use crate::record::{Session, State};
use crate::store::Store;

/// A lane its asker's cell sprouted: the machine it landed on and its
/// hold there, as the book names them, and the address of the one
/// session listed in that hold, left out where none or more than one
/// is, since which is the lane's own can't be told then, and where
/// more than one session claims the hold, listed or not, since an
/// end of it is refused its starter then ([`super::ended`]); and
/// when this node asked the lane's machine to end it, said while no
/// answer to that has come, since the lane may have ended since.
#[derive(Debug, Serialize)]
pub(in crate::node::worker) struct Sprouted {
    machine: String,
    held: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    end_asked: Option<jiff::Timestamp>,
}

/// The one session of `sessions` listed in `hold` on `machine` by an
/// address and not ended; or whether several are, where none or more
/// than one is.
pub(super) fn listed_on<'a>(
    sessions: &'a [Session],
    machine: &str,
    hold: &str,
) -> Result<&'a Session, bool> {
    let mut listed = sessions.iter().filter(|one| {
        one.machine == machine
            && one.held.as_deref() == Some(hold)
            && one.state != State::Ended
            && forage::is_address(&one.address)
    });
    match (listed.next(), listed.next()) {
        (Some(one), None) => Ok(one),
        (None, _) => Err(false),
        (Some(_), Some(_)) => Err(true),
    }
}

/// Why which cell asks from `hold` on `machine` can't be told, where
/// `sessions` list no one session there ([`listed_on`]) but `several`,
/// or none: one line for every ask of that hold, which names no act.
/// Where no session at all says the hold, its own may not have said
/// its presence yet, so the line ends on asking again. Where one
/// says it that ended, or that goes by no address, asking again
/// changes nothing, and the line ends on no way.
pub(super) fn untold(sessions: &[Session], machine: &str, hold: &str, several: bool) -> String {
    let says = |one: &Session| one.machine == machine && one.held.as_deref() == Some(hold);
    let (how_many, again) = if several {
        ("more than one", "")
    } else if sessions.iter().any(says) {
        ("no", "")
    } else {
        ("no", "; ask again once its session is listed")
    };
    format!("{how_many} session is listed in {hold}, so which cell asks can't be told{again}")
}

/// Whether the lane held as `held` on `machine` ended, by what this
/// node keeps of an end. Here, how it ended is kept among the held
/// sessions, or neither its record nor its socket lies there; one
/// that can't be looked for is taken to live, so its cell is told of
/// it and an end asked of it says what stands. Beside, this node
/// keeps that it relayed an end of it, answered or not.
fn ended<S: Store>(shared: &Shared<S>, machine: &str, held: &str) -> bool {
    #[cfg(test)]
    looked_on(&shared.held);
    if machine != shared.machine {
        return shared.lost.end_relayed(machine, held);
    }
    let how = crate::hold::outcome::path(&shared.held, held);
    fs::symlink_metadata(how).is_ok() || matches!(crate::hold::lies(&shared.held, held), Ok(false))
}

/// The thread that last looked for a lane's end, by the folder of
/// held sessions its node keeps: a case reads which thread looks.
#[cfg(test)]
static LOOKED_ON: std::sync::Mutex<BTreeMap<std::path::PathBuf, std::thread::ThreadId>> =
    std::sync::Mutex::new(BTreeMap::new());

/// Keeps that this thread looked for a lane's end in `held`.
#[cfg(test)]
fn looked_on(held: &std::path::Path) {
    let mut looked = LOOKED_ON
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    looked.insert(held.to_owned(), std::thread::current().id());
}

/// The thread that last looked for a lane's end in `held`; none
/// where none has.
#[cfg(test)]
pub(super) fn looked_from(held: &std::path::Path) -> Option<std::thread::ThreadId> {
    let looked = LOOKED_ON
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    looked.get(held).copied()
}

/// Answers the read of the lanes a cell sprouted, asked by the
/// process `client` naming what `named` holds, on `writing`
/// ([`lanes_of`]).
pub(in crate::node::worker) async fn tell_own<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    named: &serde_json::Map<String, Value>,
    mut writing: OwnedWriteHalf,
) {
    // A client that hung up already hears nothing either way.
    let _ = write(&mut writing, &lanes_of(shared, client, named)).await;
}

/// Tells the cell of the hold the process `client` runs in, while
/// it is still the one that connected ([`own::asker_hold`]), the
/// lanes it sprouted: each hold this node's book names that cell the
/// starter of, sprouted from that hold, on the machine the book's
/// newest line for the hold says it landed on, as an end asked as its
/// starter judges one ([`super::ended`]), and that hasn't ended
/// ([`ended`]) or whose end went to the link unanswered, with when
/// that was asked; in the order of their machines and then their
/// holds.
/// A lane more than one session claims is told with no address, and
/// its end is the person's. A read that names anything, as `named`
/// holds what it named, is refused whole, so a word a later build
/// gives it is never read as none by this one.
fn lanes_of<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    named: &serde_json::Map<String, Value>,
) -> Reply {
    if !named.is_empty() {
        return Err(format!(
            "a read of the lanes a cell sprouted names nothing, and this one names \
             something, so no lane is told: no call of mycelium's asks this read, so {}",
            crate::acts::TELLS
        ));
    }
    let below = own::asker_hold(&shared.held, client, &shared.processes)?;
    let address = super::asking_in(shared, &below)?.address;
    // Read once, as an end reads it: who started each hold, and then
    // what each machine's holds were sprouted from, a machine at a
    // time as its first lane is met.
    let booked = shared.starts.starters();
    let sessions = shared.lock().state.sessions();
    let alone = booked.clone().but_shared(crate::node::claims(&sessions));
    let mut sprouted: BTreeMap<&str, BTreeMap<String, String>> = BTreeMap::new();
    let mut lanes = Vec::new();
    for (machine, held) in booked.started_by(&address) {
        let from = sprouted
            .entry(machine)
            .or_insert_with(|| shared.starts.sprouted(machine));
        let its = super::is_an_id(held)
            && from.get(held) == Some(&below)
            && shared.starts.landed_on(held).as_deref() == Some(machine);
        // Whether an end is kept is read before whether it went
        // unanswered, so one answered between the two reads as ended.
        let gone = its && ended(shared, machine, held);
        let end_asked = gone.then(|| shared.lost.end_asked(machine, held));
        let end_asked = end_asked.flatten();
        if its && (!gone || end_asked.is_some()) {
            let listed =
                (alone.of(machine, held)).and_then(|_| listed_on(&sessions, machine, held).ok());
            lanes.push(Sprouted {
                machine: machine.to_owned(),
                held: held.to_owned(),
                address: listed.map(|one| one.address.clone()),
                end_asked,
            });
        }
    }
    Ok(Said::SproutedOwn { lanes })
}
