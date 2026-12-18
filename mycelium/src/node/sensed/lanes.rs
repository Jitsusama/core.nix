//! The tray on an agents' machine, where no login of the person's stands: a
//! reader that runs as the lanes' account says what it found through
//! the worker socket, and a lane reads what its own cell was told
//! there, since neither opens the node's own socket.
//!
//! Every lane of an agents' machine runs as that one account, so what is
//! said this way is any lane's word and never the source's own. It is taken
//! only by a node whose start line opens it
//! ([`Worker::senses`](crate::node::Worker)), which no home node's
//! does; only of the one source and the units the cover holds, as any
//! saying is ([`Tray::found`]); and the tray is marked as one lanes
//! say into, so every record read from then on, and every unit it
//! tells, carries `"by": "worker"`, to every reader: how a record
//! stands, ended or not, is their word as much as what a unit holds.
//! The mark never clears: it rests with what changes hold, and
//! nothing but putting that file away takes it off. A cell so told
//! takes it as a pointer to read the source by its own reach, never
//! as proof of what the source holds.
//!
//! A lane reads as the session of the hold its process runs in: the
//! worker socket finds that hold by the kernel's word, and here the
//! presence the node itself stamped with that hold's wake is the
//! session. Which session a hold runs is the hold's own word, as a
//! host's child's is, but the fence the node started that hold in is
//! the node's own, so it reads what any session of a hold so fenced
//! might: the records of units open to that fence ([`Proof::Held`]),
//! and to every cell where the node says no fence of the hold.

use std::path::Path;
use std::sync::Arc;

use serde_json::{Value, json};

use super::found::Sayer;
use super::{Reader, Tray};
use crate::declared::Kind;
use crate::node::Shared;
use crate::node::asker::Proof;
use crate::node::sensing::standing_here;
use crate::store::Store;
use crate::wire::{Reply, Response};

/// Whose word a unit told is, once lanes say into the tray.
const BY: &str = "worker";

/// `records` as a cell reads them, each and each unit it tells marked
/// as the lanes' account's word where `lanes` say into the tray.
pub(super) fn marked(mut records: Vec<Value>, lanes: bool) -> Vec<Value> {
    let mark = |said: &mut Value| {
        if let Some(said) = said.as_object_mut() {
            said.insert("by".to_owned(), json!(BY));
        }
    };
    for record in records.iter_mut().filter(|_| lanes) {
        let told = record.get_mut("told").and_then(Value::as_array_mut);
        told.into_iter().flatten().for_each(mark);
        mark(record);
    }
    records
}

impl Tray {
    /// Marks the tray as one lanes say into, which nothing here ever
    /// takes back: it rests with what changes hold, so a node that
    /// starts again still says whose word they are.
    fn said_by_lanes(&self) {
        let mut held = self.lock();
        if !held.lanes {
            held.lanes = true;
            held.unrested = true;
        }
    }

    /// The receptors' folder it rests in, none where it rests nowhere.
    pub(in crate::node) fn receptors(&self) -> Option<&Path> {
        self.file.as_deref().and_then(Path::parent)
    }
}

impl<S: Store> Shared<S> {
    /// Takes the `lines` an agents' machine's reader found of `source`, as
    /// [`Tray::found`] does, said through the worker socket by the
    /// lanes' account. The tray is marked as the lanes' before a line
    /// is read, so nothing so said is ever told unmarked, and no move
    /// it makes wakes a parked cell ([`Sayer::Lanes`]). No line of
    /// what the node reads of itself is taken from a reader. The lines
    /// are read, cut and put to rest on a thread of their own.
    pub(in crate::node) async fn lanes_found(&self, source: String, lines: Vec<Value>) -> Reply {
        crate::sense::kept::said_by_receptor(&source)?;
        let sensing = Arc::clone(&self.sensing);
        let now = jiff::Timestamp::now().as_millisecond();
        let receptor = source.clone();
        let taken = tokio::task::spawn_blocking(move || {
            sensing.tray.said_by_lanes();
            let found = sensing.tray.found_by(&source, &lines, now, Sayer::Lanes)?;
            Ok::<_, String>((found, sensing.tray.rested()))
        });
        let (found, unrested) = taken
            .await
            .map_err(|error| format!("{}: {error}", crate::sense::TAKING_FAILED))??;
        // The ties it makes are the lanes' word too, marked before one
        // is made.
        self.sensing.tied.said_by_lanes();
        self.tie_fed(&receptor, &found.fed, now);
        self.keep_fed().await;
        if let Some(line) = unrested {
            said!("{line}");
        }
        Ok(Response::Found {
            moved: found.moved,
            same: found.same,
            unwanted: found.unwanted,
            refused: found.refused,
            why: found.why,
        })
    }

    /// Who reads the tray of the cell at `cell` from the hold woken by
    /// `wake`, which the node says it started in `fence`: the session
    /// standing here whose presence the node stamped with that wake
    /// and that goes by that address, told only as its hold names it
    /// and read at that fence; or why that hold holds no such cell,
    /// which says nothing of the cell, and what it reads instead: the
    /// cell of the first presence standing here that the node stamped
    /// with that wake and that goes by an address
    /// ([`crate::forage::is_address`]), by that address and this
    /// node's realm, since a call naming none reaches only where the
    /// asker's own environment names one; one that goes
    /// by its session's own id is passed over, since no call is said
    /// with letters a presence wrote.
    fn lane(&self, (wake, fence): (&str, Kind), cell: &str) -> Result<Reader, String> {
        let stamped = |presence: &Value| presence.get("wake").and_then(Value::as_str) == Some(wake);
        let held: Vec<_> = standing_here(&self.standing(), &self.machine)
            .into_iter()
            .filter(|here| stamped(&here.presence))
            .collect();
        if let Some(here) = held.iter().find(|here| here.address == cell) {
            return Ok(Reader::Session(here.id.clone(), Proof::Held(fence)));
        }
        let shaped = held
            .iter()
            .find(|here| crate::forage::is_address(&here.address));
        Err(match (shaped, held.is_empty()) {
            (Some(own), _) => format!(
                "the hold that asks runs no cell that senses by that address: the same ask \
                 naming a cell it runs, `mycelium --realm {} sensed --cell {}`, reads what that \
                 cell senses",
                self.realm, own.address
            ),
            (None, false) => "the hold that asks runs no cell that senses by that address, and no \
                              cell it runs goes by an address a call can carry, so no call here \
                              names one, nor is it the person's to do by hand: tell your \
                              orchestrator, as a finding, that this hold's cells go by no address"
                .to_owned(),
            (None, true) => {
                "the hold that asks runs no cell that senses by that address, and it runs \
                     none that senses here, so no read through it works, nor is it the person's \
                     to do by hand: tell your orchestrator, as a finding, that this hold runs no \
                     cell that senses"
                    .to_owned()
            }
        })
    }

    /// Whether a session standing here that senses goes by `cell`,
    /// whichever hold runs it: what the node's log says of a read a
    /// lane was refused, and no answer does ([`Self::lane`]).
    pub(in crate::node) fn senses_here_as(&self, cell: &str) -> bool {
        standing_here(&self.standing(), &self.machine)
            .iter()
            .any(|here| here.address == cell)
    }

    /// What the cell at `cell` reads of its senses after the count
    /// `after`, asked through the worker socket from the hold woken by
    /// `wake`, which the node says it started in `fence`, the
    /// strictest where it says none ([`Self::lane`]); waiting, where
    /// `within` says how many seconds, as a wait on the node's own
    /// socket does.
    ///
    /// # Errors
    ///
    /// Only where a wait is refused for the asks of its session that
    /// wait already. Why is the node's own words and holds nothing of
    /// the ask but the address the lane proved its session goes by,
    /// since the worker socket says it on the node's log as it stands:
    /// an error added here keeps to that.
    pub(in crate::node) async fn lane_sensed(
        &self,
        held: (&str, Kind),
        cell: &str,
        after: u64,
        within: Option<u32>,
    ) -> Reply {
        let reader = match self.lane(held, cell) {
            Ok(reader) => reader,
            Err(why) => return Ok(Response::Unheld(why)),
        };
        match within {
            Some(within) => self.waited(&reader, cell, after, within).await,
            None => Ok(Response::Sensed(
                self.sensing.tray.read(&reader, cell, after),
            )),
        }
    }
}
