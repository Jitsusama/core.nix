//! What `mycelium sensed` and `mycelium senseable` take and print:
//! what a cell is told of what it senses, and what may be sensed on
//! this machine.

use std::io::{self, Write as _};
use std::path::Path;
use std::process::ExitCode;

use mycelium::from_before;
use mycelium::wire::{NO_SUCH_ASK, Request, Response, Senseable};
use terminal_kit::Exit;

use super::{Client, SENSED_AT_MOST, SWARM_WITHIN, answered, node_went, say_unasked, went};

/// Which cell's senses to read.
#[derive(clap::Args)]
pub(super) struct SensedAsked {
    /// The cell's address: the asking session's own, or from the
    /// person's own login any cell's of this machine.
    #[arg(long)]
    cell: String,
    /// Only what moved after this count, a `seq` read before.
    #[arg(long, default_value_t = 0)]
    after: u64,
    /// Waits up to this many seconds, an hour at most, for one to move
    /// after that count, and prints nothing where none did.
    #[arg(long, value_name = "SECONDS")]
    wait: Option<u32>,
}

/// Who asks what may be sensed.
#[derive(clap::Args)]
pub(super) struct SenseableAsked {
    /// The asking session's own address, to be told the units open
    /// to the fence it runs in; left out, those open to every session
    #[arg(long, value_name = "ADDRESS")]
    session: Option<String>,
}

/// Says `why` on stderr and ends by `exit`'s code.
fn ended(exit: Exit, why: &str) -> ExitCode {
    tell!("mycelium: {why}");
    ExitCode::from(exit.code())
}

/// Prints what the node at `socket`, its own or the worker socket a
/// session on a worker machine is told, holds for the cell asked of, a record
/// a line. A node that won't tell the asker to be that
/// cell, and one that isn't there to ask, doesn't know the ask or
/// wasn't started to answer it there, each end by a code of their own
/// with why on stderr, so a caller tells them from a run that failed.
/// A node that goes on the ask, or hasn't answered whole within a few
/// seconds of when it should, isn't there to ask either. Where no
/// node answers at all, `unasked` says first why a worker socket this
/// process was told wasn't asked.
pub(super) fn sensed(
    socket: &Path,
    asked: SensedAsked,
    unasked: Option<&str>,
) -> io::Result<ExitCode> {
    // A wait is answered when it ends, so it is waited out and then
    // as long as any answer is.
    let within = SWARM_WITHIN + std::time::Duration::from_secs(asked.wait.map_or(0, u64::from));
    let mut client = match Client::connect_whole_within(socket, within, SENSED_AT_MOST) {
        Ok(client) => client,
        Err(error) => {
            say_unasked(&error, unasked);
            return Ok(ended(Exit::Unavailable, &error.to_string()));
        }
    };
    let (cell, after) = (asked.cell, asked.after);
    // A wait is an ask of its own, so a node that can't wait refuses
    // it: one that answered at once would read as nothing having
    // moved, and a caller that waits again would ask on and on.
    let request = match asked.wait {
        Some(within) => Request::SensedWithin(mycelium::wire::SensedWithin {
            cell,
            after,
            within,
        }),
        None => Request::Sensed(mycelium::wire::SensedAsked { cell, after }),
    };
    let reply = match answered(&mut client, &request) {
        Ok(reply) => reply,
        Err(cut) => {
            let gone = node_went(&cut.error);
            let why = went(cut, socket, "the ask", within).error;
            if gone {
                return Ok(ended(Exit::Unavailable, &why.to_string()));
            }
            return Err(why);
        }
    };
    match reply {
        Ok(Response::Sensed(records)) => {
            let mut lines = Vec::new();
            for record in &records {
                writeln!(lines, "{record}")?;
            }
            io::stdout().lock().write_all(&lines)?;
            Ok(ExitCode::SUCCESS)
        }
        Ok(Response::Unheld(why)) => Ok(ended(Exit::Refused, &why)),
        Err(why) if why.starts_with(NO_SUCH_ASK) => Ok(ended(
            Exit::Unavailable,
            &from_before::told("said what a cell senses", Some(&why)),
        )),
        Err(why) if why.starts_with(mycelium::sense::WORKER_SOCKET_SHUT) => {
            Ok(ended(Exit::Unavailable, &why))
        }
        Err(why) if why.starts_with("not a request") => Ok(ended(
            Exit::Unavailable,
            if asked.wait.is_some() {
                "this machine's node is of a build that can't wait on what a cell senses"
            } else {
                "this machine's node is of a build that keeps nothing for a cell's senses"
            },
        )),
        Err(why) => Err(io::Error::other(why)),
        Ok(other) => Err(io::Error::other(format!(
            "the node answered what a cell senses with {other:?}"
        ))),
    }
}

/// Prints what the node at `socket`, its own or the worker socket a
/// session on a worker machine is told, says may be sensed on its
/// machine by who asks, as one line of JSON. A node that isn't there
/// to ask, or is of a build from before the ask, ends by a code of
/// its own with why on stderr, as [`sensed`] does, so a caller tells
/// a node too old to say from a run that failed. Where no node
/// answers at all, `unasked` says first why a worker socket this
/// process was told wasn't asked.
pub(super) fn senseable(
    socket: &Path,
    asked: SenseableAsked,
    unasked: Option<&str>,
) -> io::Result<ExitCode> {
    let mut client = match Client::connect_whole_within(socket, SWARM_WITHIN, SENSED_AT_MOST) {
        Ok(client) => client,
        Err(error) => {
            say_unasked(&error, unasked);
            return Ok(ended(Exit::Unavailable, &error.to_string()));
        }
    };
    let request = Request::Senseable(Senseable {
        address: asked.session,
    });
    let reply = match answered(&mut client, &request) {
        Ok(reply) => reply,
        Err(cut) => {
            let gone = node_went(&cut.error);
            let why = went(cut, socket, "the ask", SWARM_WITHIN).error;
            if gone {
                return Ok(ended(Exit::Unavailable, &why.to_string()));
            }
            return Err(why);
        }
    };
    match reply {
        Ok(Response::Senseable(said)) => {
            let mut line = Vec::new();
            writeln!(line, "{said}")?;
            io::stdout().lock().write_all(&line)?;
            Ok(ExitCode::SUCCESS)
        }
        Err(why) if why.starts_with(NO_SUCH_ASK) => Ok(ended(
            Exit::Unavailable,
            &from_before::told("said what may be sensed", Some(&why)),
        )),
        Err(why) if why.starts_with("not a request") => Ok(ended(
            Exit::Unavailable,
            "this machine's node is of a build that says nothing of what may be sensed",
        )),
        Err(why) => Err(io::Error::other(why)),
        Ok(other) => Err(io::Error::other(format!(
            "the node answered what may be sensed with {other:?}"
        ))),
    }
}
