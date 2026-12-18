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
//! keeps that its machine answered an end this node relayed, or that
//! the machine a carry moved it to did, which is kept of the machine
//! it began on and the id its sprout was answered as well. One
//! beside whose end went to the link unanswered may have ended or may
//! run on: it is told with when that end was asked, until an answer
//! comes or this node keeps the end no more. A machine beside says
//! nothing over a link of a lane that ended there with no end asked
//! through this node, so such a lane is told until the book lets its
//! line go, with no address once no session is listed in its hold;
//! and so is one whose end this node relayed, once it keeps that no
//! more.
//!
//! The read takes nothing and writes nothing in the book, and in the
//! log only why a look stopped, where one did. It holds the book
//! once, however many lanes it tells, and looks for each lane's end
//! apart from the node's thread, so a cell with many starts holds no
//! other ask back while it is told them.

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use serde::Serialize;
use serde_json::Value;
use tokio::net::unix::OwnedWriteHalf;

use super::super::super::{Shared, write};
use super::super::{Reply, Said, own};
use crate::forage;
use crate::node::ended::lost::Telling;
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
/// keeps that it relayed an end of it, answered or not, or one
/// answered where a carry moved it.
pub(super) fn ended(looks: &Looks, machine: &str, held: &str) -> bool {
    #[cfg(test)]
    looked_on(&looks.held);
    if machine != looks.machine {
        return looks.lost.end_relayed(machine, held);
    }
    let how = crate::hold::outcome::path(&looks.held, held);
    fs::symlink_metadata(how).is_ok() || matches!(crate::hold::lies(&looks.held, held), Ok(false))
}

/// What a look for a lane's end reads of its node, taken from it so
/// the look is made apart from the node's thread: the machine, the
/// folder of its held sessions and what it keeps of the ends it
/// relayed.
pub(super) struct Looks {
    pub(super) machine: String,
    pub(super) held: PathBuf,
    pub(super) lost: Arc<Telling>,
}

impl Looks {
    /// Each lane of `booked`, by its machine and its hold, that hasn't
    /// ended ([`ended`]) or whose end went to the link unanswered, with
    /// when that was asked, as a cell is told them: with the address
    /// of the one session of `sessions` listed in its hold, and none
    /// where more than one session claims it, listed or not.
    fn lanes(&self, booked: Vec<(String, String)>, sessions: &[Session]) -> Vec<Sprouted> {
        let mut lanes = Vec::new();
        // What is no id is no lane, and no path is made of it to look.
        let ids = |(_, held): &(String, String)| super::is_an_id(held);
        for (machine, held) in booked.into_iter().filter(ids) {
            // Whether an end is kept is read before whether it went
            // unanswered, so one answered between the two reads as
            // ended.
            let gone = ended(self, &machine, &held);
            let end_asked = gone.then(|| self.lost.end_asked(&machine, &held));
            let end_asked = end_asked.flatten();
            if !gone || end_asked.is_some() {
                let its = |claim: &(&str, &str)| *claim == (machine.as_str(), held.as_str());
                let shared = crate::node::claims(sessions).filter(its).nth(1).is_some();
                let listed = listed_on(sessions, &machine, &held).ok();
                let address = listed.filter(|_| !shared).map(|one| one.address.clone());
                lanes.push(Sprouted {
                    machine,
                    held,
                    address,
                    end_asked,
                });
            }
        }
        lanes
    }
}

/// The thread that last looked for a lane's end, by the folder of
/// held sessions its node keeps: a case reads which thread looks.
#[cfg(test)]
static LOOKED_ON: std::sync::Mutex<std::collections::BTreeMap<PathBuf, std::thread::ThreadId>> =
    std::sync::Mutex::new(std::collections::BTreeMap::new());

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
    let _ = write(&mut writing, &lanes_of(shared, client, named).await).await;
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
/// gives it is never read as none by this one. The book is held
/// once ([`crate::node::starts::Starts::sprouted_by`]), and each
/// lane's end is looked for apart from the node's thread
/// ([`Looks::lanes`]); a look that stopped tells none, and the log
/// says why.
async fn lanes_of<S: Store>(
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
    // Read once, as an end reads it, under one hold of the book: the
    // holds it names this cell the starter of, sprouted from the hold
    // it runs in, each on the machine its newest start landed on.
    let booked = shared.starts.sprouted_by(&address, &below);
    let sessions = shared.lock().state.sessions();
    let looks = Looks {
        machine: shared.machine.clone(),
        held: shared.held.clone(),
        lost: Arc::clone(&shared.lost),
    };
    // Whether each ended is looked for among files, a lane at a time,
    // so apart from the node's thread, which every other ask waits on.
    let looked = tokio::task::spawn_blocking(move || looks.lanes(booked, &sessions));
    match looked.await {
        Ok(lanes) => Ok(Said::SproutedOwn { lanes }),
        Err(stopped) => {
            said!("the look for the lanes sprouted from {below} stopped: {stopped}");
            Err(format!(
                "{}'s node stopped as it looked for the lanes this cell sprouted, as its log \
                 says, so none is told; ask again",
                shared.machine
            ))
        }
    }
}
