//! What `mycelium update` asks, and of which socket: the node's own,
//! where the asker may open it, and the worker socket a session on a
//! worker machine was told, which takes the update of that machine
//! alone and asks its follower for it ([`mycelium::update::asked_of`]).

use std::io;
use std::path::Path;

use mycelium::wire::{Reply, Request, Response};

/// Asks `machine`'s update of the node at `socket`, or through the
/// worker socket at `worker` where this process was told one, and
/// prints how it ended or what was asked for it, a line of JSON of
/// one shape whichever socket answered.
pub(super) fn update(socket: &Path, worker: Option<&Path>, machine: String) -> io::Result<()> {
    let Some(worker) = worker else {
        return super::print_reply(socket, &Request::Update { machine });
    };
    let updated = mycelium::update::asked_of(worker, &machine).map_err(io::Error::other)?;
    let asked: Reply = Ok(Response::Updated(updated));
    super::print_line(&asked)
}
