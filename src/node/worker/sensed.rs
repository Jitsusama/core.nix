//! What cells sense, as a room asks it through the worker socket,
//! where nothing but the node opens the node's own: a reader says what
//! it found of a source, and a lane reads what its own cell was told,
//! at once or waiting for it to move.
//!
//! Each is answered as the node's own socket answers it, so the one
//! client speaks to either. What keeps all three shut everywhere else
//! is the node's own start line ([`Worker::senses`](super::Worker)),
//! as it keeps the cover shut ([`super::wanted`]): a home node, whose
//! worker socket an agent in a fence reaches, takes no word of what a
//! change holds and says no cell's tray, whatever is said on it.
//!
//! What a reader says is the lanes' account's word, any lane's, and
//! the tray marks it so ([`Shared::lanes_found`]). A lane reads as the
//! session of the hold the kernel names its process in, whatever fence
//! that hold was started in, and never by what it says of itself
//! beyond the address ([`Shared::lane_sensed`]). A read it is refused
//! is said on the node's log by that hold, with no word of the ask
//! ([`refused`]).

use serde::Deserialize;
use serde_json::Value;
use tokio::io::{BufReader, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};

use super::super::{Shared, started_at, write};
use super::{Asked, own, reads};
use crate::sense::{MOST_SAYINGS, WORKER_SOCKET_SHUT};
use crate::store::Store;
use crate::wire::{Reply, Response};

/// What a reader found of a source, a line a unit.
#[derive(Debug, Deserialize)]
pub(super) struct Found {
    /// The source, as a unit opens with it.
    source: String,
    /// What each unit holds.
    lines: Vec<Value>,
}

/// A read of what the cell at an address was told.
#[derive(Debug, Deserialize)]
pub(super) struct Read {
    /// The cell's address.
    cell: String,
    /// The count the asker has read up to, or none for all.
    #[serde(default)]
    after: u64,
    /// How long a wait is held for a record to move, in seconds.
    within: Option<u32>,
}

/// Answers `first`, an ask of what cells sense, for the process
/// `asker` names, where the node's start line `opens` it, and each
/// saying of what was found after it on `lines`; a wait ends as its
/// asker hangs up.
pub(super) async fn keep<S: Store>(
    first: Asked,
    shared: &Shared<S>,
    opens: bool,
    asker: reads::Asker,
    mut lines: Lines<BufReader<OwnedReadHalf>>,
    mut writing: OwnedWriteHalf,
) {
    // Judged first, so nothing a worker says is weighed where the node
    // was never started to answer.
    if !opens {
        let _ = write(&mut writing, &Reply::Err(WORKER_SOCKET_SHUT.to_owned())).await;
        return;
    }
    let (read, within) = match first {
        Asked::Found(found) => return found_on(found, shared, lines, writing).await,
        Asked::Sensed(read) => (read, None),
        Asked::SensedWithin(read) if read.within.is_some() => {
            let within = read.within;
            (read, within)
        }
        Asked::SensedWithin(_) => {
            let unbounded = "a wait says how long it waits, in `within`";
            let _ = write(&mut writing, &Reply::Err(unbounded.to_owned())).await;
            return;
        }
        _ => {
            let other = "not an ask of what cells sense";
            let _ = write(&mut writing, &Reply::Err(other.to_owned())).await;
            return;
        }
    };
    let reply = match hold_of(shared, asker) {
        Ok((hold, wake)) => {
            // An asker that hangs up leaves its wait. What can be
            // answered at once is answered first, so one that closed
            // its side once it had asked is no hang-up.
            let reply = tokio::select! {
                biased;
                reply = shared.lane_sensed(&wake, &read.cell, read.after, within) => reply,
                _ = lines.next_line() => return,
            };
            match &reply {
                Ok(Response::Sensed(_)) => {
                    reads::told(format!("{hold}, held here, read what its cell senses"));
                }
                Ok(Response::Unheld(why)) => refused(Some(&hold), why),
                _ => {}
            }
            reply
        }
        Err(why) => {
            refused(None, &why);
            Ok(Response::Unheld(why))
        }
    };
    let _ = write(&mut writing, &reply).await;
}

/// Says on the node's log that a read of a cell's tray was refused
/// and `why`, by the `hold` the kernel names its asker in, or as the
/// worker account's where the node names no one hold for it. The
/// address asked for is the asker's own text, so the line holds none
/// of it: what it says is the node's word alone, and one asker says
/// no more lines a minute than the node has reasons ([`reads::told`]).
fn refused(hold: Option<&str>, why: &str) {
    let asked = "asked what a cell senses and was told it reads none";
    reads::told(match hold {
        Some(hold) => format!("{hold}, held here, {asked}: {why}"),
        None => format!("a process of the worker's account {asked}: {why}"),
    });
}

/// Takes what a reader `found`, and each saying after it on `lines`,
/// answering each, up to [`MOST_SAYINGS`] a connection; one more, or
/// anything else asked after it, is refused and the connection ends.
async fn found_on<S: Store>(
    found: Found,
    shared: &Shared<S>,
    mut lines: Lines<BufReader<OwnedReadHalf>>,
    mut writing: OwnedWriteHalf,
) {
    let mut next = Some(found);
    for _ in 0..MOST_SAYINGS {
        let Some(found) = next.take() else {
            return;
        };
        reads::told("the worker's account said what a receptor found".to_owned());
        let reply = shared.lanes_found(found.source, found.lines).await;
        if write(&mut writing, &reply).await.is_err() {
            return;
        }
        let Ok(Some(line)) = lines.next_line().await else {
            return;
        };
        if let Ok(Asked::Found(more)) = serde_json::from_str(&line) {
            next = Some(more);
        } else {
            let other = "only what was found follows what was found";
            let _ = write(&mut writing, &Reply::Err(other.to_owned())).await;
        }
    }
    if next.is_some() {
        let full = format!("a connection says what was found in at most {MOST_SAYINGS} sayings");
        let _ = write(&mut writing, &Reply::Err(full)).await;
    }
}

/// The one hold here the process `asker` names runs in, and its wake
/// as the node stamps it on that hold's presence; or why it reads no
/// cell's tray: it runs in none, or can't be told from a process that
/// took its number since it connected, as one whose start was never
/// read can't be either, which the socket's other reads refuse too
/// ([`reads`]).
fn hold_of<S: Store>(shared: &Shared<S>, asker: reads::Asker) -> Result<(String, String), String> {
    let (pid, started) = asker;
    let hold = own::hold_of(&shared.held, pid, &shared.processes)?;
    let Some(began) = started else {
        let unread = "when the process that asked started can't be read here, so it can't be \
                      told from one that took its number since";
        return Err(unread.to_owned());
    };
    if started_at(Some(pid), &shared.processes) != Some(began) {
        let taken = "the process that asked can't be told from one that took its number since";
        return Err(taken.to_owned());
    }
    let wake = crate::hold::wake(&shared.held, &hold);
    match wake.to_str() {
        Some(wake) => Ok((hold, wake.to_owned())),
        None => Err("its hold's wake can't be said".to_owned()),
    }
}
