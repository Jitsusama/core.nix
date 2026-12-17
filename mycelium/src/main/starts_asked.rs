//! `mycelium starts MACHINE`: this machine's node asked to have a
//! machine it made stop, resume or list its agents' starts; or, on
//! a worker machine, its node asked through the worker socket to
//! ask that of the machine that made it.

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use mycelium::wire::{Request, Response, StartsAct};

use super::{Client, write_line};

/// Asks this machine's node to have `machine`, one made here,
/// stop, resume or list its agents' starts, prints the one word of
/// how that ended and, where the machine said how they stand, the
/// sessions its node started lately, and answers the ending's status.
pub(super) fn starts_of(socket: &Path, machine: String, act: StartsAct) -> io::Result<ExitCode> {
    use mycelium::starts_of::{Asked, Ended};
    let asked = Request::StartsOf(Asked {
        machine,
        act,
        from: None,
    });
    let mut client = Client::connect(socket).map_err(|error| {
        let why = format!("this machine's node couldn't be asked: {error}");
        io::Error::new(error.kind(), why)
    })?;
    let answered = client.ask(&asked).map_err(|error| Ended::Unknown {
        why: format!(
            "this machine's node was asked and didn't answer, so the room's starts may be \
             stopped or allowed or as they were: {error}"
        ),
    });
    let ended = match answered {
        Ok(Ok(Response::StartsOf(answered))) => answered.ended,
        // What it did with the ask can't be read from such an answer.
        Ok(Ok(_)) => Ended::Unknown {
            why: "this machine's node answered something other than how a room's starts \
                  stand, so they may be stopped or allowed or as they were"
                .to_owned(),
        },
        Ok(Err(why)) if older(&why) => Ended::TooOld {
            why: format!("this machine's node is from before the ask ({why})"),
        },
        // The node here answers every ask it takes as how it ended,
        // so its refusal is of the ask itself, before any link.
        Ok(Err(why)) => Ended::Unasked { why },
        Err(unknown) => unknown,
    };
    let word = ended.word();
    if let Some(why) = ended.why() {
        tell!("mycelium: {word}: {why}");
    }
    let mut out = io::stdout().lock();
    writeln!(out, "{word}")?;
    if let Ended::Stopped { newest } | Ended::Allowed { newest } = &ended {
        for start in newest {
            write_line(&mut out, start)?;
        }
    }
    Ok(ExitCode::from(ended.status()))
}

/// Whether `why` is what a node from before the ask refuses it
/// with: at its own socket, or at its worker socket.
fn older(why: &str) -> bool {
    why.starts_with(mycelium::stop_kept::UNREAD_BY_AN_OLDER_NODE)
        || why.starts_with(mycelium::wire::NO_SUCH_ASK)
}
