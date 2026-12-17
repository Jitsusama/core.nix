//! What `mycelium stands` takes, and how the sessions it names stand
//! as the node asked answers: on its own machine, or on the machine
//! `--on` names.

use std::io::{self, Write as _};
use std::path::Path;

use mycelium::wire::{NO_SUCH_ASK, Request, Response, Stands, StandsOn};

use super::{Client, Output, print_line};

/// What a socket that doesn't know the ask of another machine says
/// it couldn't read.
const UNREAD: &str = "unknown variant `StandsOn`";

#[derive(clap::Args)]
pub(super) struct StandsAsked {
    /// The machine whose sessions they are, asked by this machine's
    /// node over the link that reaches it now
    #[arg(long, value_name = "MACHINE")]
    on: Option<String>,
    /// Each session's id, 256 at most
    #[arg(required = true)]
    sessions: Vec<String>,
    #[command(flatten)]
    output: Output,
}

/// Why `machine` can't be asked from a socket that refused the ask
/// in `why`, where those are the words of a socket that doesn't know
/// it: a node from before the ask, or a worker socket.
fn unknown_there(machine: &str, why: &str) -> Option<String> {
    let named = machine.escape_debug();
    let cant = format!("{named} can't be asked how sessions stand from here");
    if let Some(rest) = why.strip_prefix(NO_SUCH_ASK) {
        return rest.contains(UNREAD).then(|| {
            format!(
                "{cant}: a worker socket answers of its own machine alone ({why}); ask where a \
                 node's own socket is reached, naming it with --socket"
            )
        });
    }
    (why.starts_with("not a request") && why.contains(UNREAD)).then(|| {
        format!(
            "{cant}: the node at this socket is from before it asked another machine that \
             ({why}); ask once it runs this build, or name a newer node's socket with --socket"
        )
    })
}

/// Prints how each session `asked` names stands, as the node at
/// `socket` answers it: a line each in the order asked, or, as JSON,
/// its answer in one line. Asked of another machine, each line opens
/// with that machine, whose word it is. A refusal is said as it
/// came, but where the socket doesn't know the ask of another
/// machine, which is said by the machine's name with what to do.
pub(super) fn print(socket: &Path, asked: &StandsAsked) -> io::Result<()> {
    let sessions = asked.sessions.clone();
    let request = match &asked.on {
        Some(machine) => Request::StandsOn(StandsOn {
            machine: machine.clone(),
            sessions,
        }),
        None => Request::Stands(sessions),
    };
    let there = (asked.on.as_deref()).map(|machine| format!("{}: ", machine.escape_debug()));
    match Client::connect(socket)?.ask(&request)? {
        Ok(Response::Stands(stands)) if asked.output.json() => print_line(&stands),
        Ok(Response::Stands(stands)) => {
            let mut out = io::stdout().lock();
            for session in &asked.sessions {
                let stands = stands.get(session).unwrap_or(&Stands::Unknown);
                let there = there.as_deref().unwrap_or_default();
                writeln!(out, "{there}{} {stands}", session.escape_debug())?;
            }
            Ok(())
        }
        Ok(_) => Err(io::Error::other(
            "the node answered something other than how sessions stand",
        )),
        Err(why) => Err(io::Error::other(
            (asked.on.as_deref())
                .and_then(|machine| unknown_there(machine, &why))
                .unwrap_or(why),
        )),
    }
}
