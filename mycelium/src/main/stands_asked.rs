//! What `mycelium stands` takes, and how the sessions it names stand
//! as the node asked answers: on its own machine, or on the machine
//! `--on` names. And what `mycelium sessions` takes: every session
//! the node knows of, or, with `--on`, a machine's own sessions as
//! its own node says them to another's.

use std::io::{self, Write as _};
use std::path::Path;
use std::process::ExitCode;

use mycelium::wire::{
    NO_SUCH_ASK, OwnSessions, Request, Response, SessionsOn, Stands, StandsOn, StandsSaid,
};
use terminal_kit::Exit;

use super::{Client, Lines, Output, print_line, refused, tabled};

/// What a socket that doesn't know the ask of another machine says
/// it couldn't read.
const UNREAD: &str = "unknown variant `StandsOn`";

/// What a socket that doesn't know the ask of a machine's own
/// sessions says it couldn't read.
const SESSIONS_UNREAD: &str = "unknown variant `SessionsOn`";

#[derive(clap::Args)]
pub(super) struct SessionsAsked {
    /// The machine whose own sessions are asked, as its node says
    /// them to this machine's node over the link that reaches it
    /// now: who each is and how it stands, with none of its words.
    /// Printed as one line of JSON, whoever reads it. Ends 69,
    /// printing nothing, where a build on the way to that machine is
    /// from before the ask, and 1 where it is refused.
    #[arg(long, value_name = "MACHINE")]
    on: Option<String>,
    #[command(flatten)]
    lines: Lines,
}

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
    unknown(machine, why, ("how sessions stand", UNREAD))
}

/// Why `machine` can't be asked `what` from a socket that refused
/// the ask in `why`, where those are the words of a socket that
/// doesn't know the ask its refusal names as `unread`.
fn unknown(machine: &str, why: &str, (what, unread): (&str, &str)) -> Option<String> {
    let named = machine.escape_debug();
    let cant = format!("{named} can't be asked {what} from here");
    if let Some(rest) = why.strip_prefix(NO_SUCH_ASK) {
        return rest.contains(unread).then(|| {
            format!(
                "{cant}: a worker socket answers of its own machine alone ({why}); ask where a \
                 node's own socket is reached, naming it with --socket"
            )
        });
    }
    (why.starts_with("not a request") && why.contains(unread)).then(|| {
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
            let unknown = StandsSaid::from(Stands::Unknown);
            for session in &asked.sessions {
                let stands = stands.get(session).unwrap_or(&unknown);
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

/// Prints the sessions `asked` asks for, as the node at `socket`
/// answers: every session it knows of, as `mycelium sessions`
/// always did, or, with `--on`, the own sessions of the machine
/// named, the node's answer in one line of JSON. A refusal is said
/// as it came, but where the socket doesn't know the ask of another
/// machine, which is said by the machine's name with what to do.
///
/// Where a build on the way to the machine is from before the ask
/// (its node or its end of the link, the link here that reaches it,
/// as the node says in the list's place, or the node at `socket`)
/// nothing is printed, stderr says so and the end is 69, so a
/// caller tells a machine that was asked nothing from one that
/// refused, which ends 1, by the code alone. At a terminal it is said
/// in parts, as a refusal that ends 1 is ([`refused::ended`]).
pub(super) fn sessions(socket: &Path, asked: &SessionsAsked) -> io::Result<ExitCode> {
    let SessionsAsked { on, lines: Lines } = asked;
    let Some(machine) = on else {
        return tabled::read(socket, &Request::Sessions).map(|()| ExitCode::SUCCESS);
    };
    let request = Request::SessionsOn(SessionsOn {
        machine: machine.clone(),
    });
    let unasked = |why: &str| Ok(refused::ended(why, Exit::Unavailable));
    match Client::connect(socket)?.ask(&request)? {
        Ok(Response::SessionsOn(OwnSessions::Unasked(_))) => {
            let named = machine.escape_debug();
            unasked(&format!(
                "{named}'s node, or a link that reaches it, is from before it answers of its \
                 own sessions, so they can't be asked from here; `mycelium sessions` on \
                 {named} says each"
            ))
        }
        reply @ Ok(Response::SessionsOn(_)) => print_line(&reply).map(|()| ExitCode::SUCCESS),
        Ok(_) => Err(io::Error::other(
            "the node answered something other than a machine's own sessions",
        )),
        Err(why) => match unknown(machine, &why, ("of its own sessions", SESSIONS_UNREAD)) {
            Some(older) if !why.starts_with(NO_SUCH_ASK) => unasked(&older),
            said => Err(io::Error::other(said.unwrap_or(why))),
        },
    }
}
