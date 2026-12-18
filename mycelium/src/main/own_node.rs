//! This machine's own node, as `mycelium follow` asks it.
//!
//! A follower asks its node three things at the node's socket
//! ([`mycelium::follow::Node`]): which machine this is and how its
//! last take ended, how the last take of each machine the node knows
//! ended, and to take a build. Each is one ask and one answer, with
//! the time the follower gives a node to answer it. And the run of
//! `mycelium follow` itself, which asks them.

use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use mycelium::client::Client;
use mycelium::follow::{ANSWERS_WITHIN, Answered, Given, Node, TAKES_WITHIN};
use mycelium::take::{Take, Taken};
use mycelium::wire::{Request, Response};
use mycelium::{place, take};

/// How a run a session asked for ends where it asked nothing because
/// its node may be on trial on the build: whoever ran it keeps the
/// ask for its next run. No other run ends so.
const ON_TRIAL: u8 = 75;

/// Follows the records in `records` with the node at `socket`
/// ([`mycelium::follow`]), printing what it did with each kind as a
/// line and ending badly where any failed, or where the run stopped
/// before the rest, the lines before it printed first. A run a
/// session of this machine `asked` for holds a build of mycelium by
/// no take before it, and ends [`ON_TRIAL`] where it would else end
/// well and its node may be on trial on the build.
pub(super) fn follow(
    socket: &Path,
    records: PathBuf,
    kept: Option<PathBuf>,
    asked: bool,
) -> io::Result<ExitCode> {
    let state = place::state();
    // What the node's link names is what starts it; with no link, this
    // program is taken to be started as its node is.
    let started_from = take::pointed::named(&take::links_in(&state));
    let program = || {
        let program = std::env::current_exe().and_then(std::fs::canonicalize);
        program.ok().as_deref().and_then(mycelium::follow::build)
    };
    let given = Given {
        records,
        kept: kept.unwrap_or_else(|| state.join("followed")),
        own: started_from.or_else(program),
        now: jiff::Timestamp::now(),
    };
    let mut node = OwnNode(socket);
    let ran = if asked {
        mycelium::follow::follow_asked(&given, &mut node)
    } else {
        mycelium::follow::follow(&given, &mut node)
    };
    let waits = asked && ran.lines.iter().any(|line| line.waits);
    let failed = ran.lines.iter().any(mycelium::follow::Line::failed);
    let ended = super::followed(ran, super::print_line)?;
    Ok(if waits && !failed {
        ExitCode::from(ON_TRIAL)
    } else {
        ended
    })
}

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
        let request = Request::Take(mycelium::wire::TakeAsked {
            machine: machine.to_owned(),
            kind: take.kind,
            path: take.path.clone(),
            from: None,
            passed: false,
            vouched: None,
            onward: take.onward.clone(),
        });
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
