//! This machine's own node, as `mycelium follow` asks it.
//!
//! A follower asks its node three things at the node's socket
//! ([`mycelium::follow::Node`]): which machine this is and how its
//! last take ended, how the last take of each machine the node knows
//! ended, and to take a build. Each is one ask and one answer, with
//! the time the follower gives a node to answer it.

use std::io;
use std::path::Path;

use mycelium::client::Client;
use mycelium::follow::{ANSWERS_WITHIN, Answered, Node, TAKES_WITHIN};
use mycelium::take::{Take, Taken};
use mycelium::wire::{Request, Response};

/// This machine's own node at a socket, as a follower asks it.
pub(super) struct OwnNode<'a>(pub(super) &'a Path);

impl Node for OwnNode<'_> {
    fn machine(&mut self) -> io::Result<(String, Option<Taken>)> {
        match Client::connect_within(self.0, ANSWERS_WITHIN)?.ask(&Request::Machine)? {
            Ok(Response::Machine(machine)) => {
                // A fact that isn't how a take ended says nothing of one.
                let taken = machine
                    .taken
                    .and_then(|said| serde_json::from_value(said).ok());
                Ok((machine.name, taken))
            }
            Ok(_) => Err(io::Error::other("the node answered another ask")),
            Err(why) => Err(io::Error::other(why)),
        }
    }

    fn take(&mut self, machine: &str, take: &Take) -> io::Result<Answered> {
        let request = Request::Take {
            machine: machine.to_owned(),
            kind: take.kind,
            path: take.path.clone(),
            from: None,
            passed: false,
            vouched: None,
            onward: take.onward.clone(),
        };
        match Client::connect_within(self.0, TAKES_WITHIN)?.ask(&request)? {
            Ok(Response::Taken(said)) => {
                let taken = serde_json::from_value(said).map_err(io::Error::other)?;
                Ok(Answered::Taken(taken))
            }
            Ok(_) => Err(io::Error::other("the node answered another ask")),
            Err(why) => Ok(Answered::Refused(why)),
        }
    }

    fn others(&mut self) -> io::Result<Vec<(String, Taken)>> {
        match Client::connect_within(self.0, ANSWERS_WITHIN)?.ask(&Request::Machines)? {
            Ok(Response::Machines(machines)) => {
                // A machine that says no take, or one this build can't
                // read, says nothing of a build.
                let said = machines.into_iter().filter_map(|machine| {
                    let taken = serde_json::from_value(machine.taken?).ok()?;
                    Some((machine.name, taken))
                });
                Ok(said.collect())
            }
            Ok(_) => Err(io::Error::other("the node answered another ask")),
            Err(why) => Err(io::Error::other(why)),
        }
    }
}
