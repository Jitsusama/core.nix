//! The end, on the machine that holds a session, of a join carried
//! through a pipe: `mycelium attach --piped ID`, which a node runs
//! for a terminal on another machine, by its link key where the hold
//! is on a machine it dials.

use std::io;
use std::process::ExitCode;

use mycelium::hold::attach::gone_before_joining;
use mycelium::{hold, place};

use super::{Joining, asked_wrongly_by, ended_for, runtime};

/// Joins the session held as `id` in `realm` for a terminal elsewhere:
/// this command's input goes to its holder as it comes and what the
/// holder shows comes out, until the holder lets go or the input ends.
/// Nothing else is written out, which is the terminal's to draw, and a
/// hold that has ended is said as a link key's ask is told it.
pub(super) fn attach_piped(realm: &str, id: &str) -> io::Result<ExitCode> {
    if !hold::is_an_id(id) {
        return Err(asked_wrongly_by("attach --piped takes a hold's id"));
    }
    let dir = place::held(realm);
    let socket = hold::socket(&dir, id);
    if !socket.exists() {
        return Err(ended_for(&dir, id, Joining::OverALink));
    }
    let runtime = runtime()?;
    let (input, output) = (tokio::io::stdin(), tokio::io::stdout());
    let piped = runtime.block_on(hold::piped::piped(&socket, input, output));
    // Input is read on a thread of its own, waiting on bytes nobody sends now.
    runtime.shutdown_background();
    match piped {
        Err(error) if gone_before_joining(&error) => Err(ended_for(&dir, id, Joining::OverALink)),
        piped => piped.map(|()| ExitCode::SUCCESS),
    }
}
