//! `mycelium carry HYPHA --to MACHINE --ahead SESSION`: one pass of
//! a session's scratch taken ahead to the machine it will land on,
//! asked of this machine's node, which takes the whole pass
//! ([`mycelium::wire::SendAhead`]), and its end printed as one line
//! ([`mycelium::ahead::printed`]).

use std::io;
use std::path::Path;
use std::process::ExitCode;

use mycelium::ahead::printed::{ended_well, line};
use mycelium::ahead::{Asked, Outcome};
use mycelium::client::Client;
use mycelium::wire::{Request, Response, SendAhead};

use super::print_line;

/// What this machine's node at `socket` says came of the pass `of`,
/// asked of it once and waited on to the pass's end. A node that
/// answers nothing whole, or what is no answer to a pass, is a pass
/// that failed, said as this command's own.
fn taken(socket: &Path, of: &Asked) -> Outcome {
    let asked = Request::SendAhead(SendAhead {
        quest: of.quest.clone(),
        session: of.session.clone(),
        to: of.to.clone(),
    });
    match Client::connect(socket).and_then(|mut node| node.ask(&asked)) {
        Ok(Ok(Response::SentAhead(sent))) => match (sent.says_one(), sent.pass, sent.why) {
            (true, Some(pass), _) => Outcome::Stands(pass),
            (true, None, Some(why)) => Outcome::Not(why),
            _ => Outcome::Failed(no_answer(of)),
        },
        Ok(Ok(_)) => Outcome::Failed(no_answer(of)),
        Ok(Err(why)) => Outcome::Failed(why),
        Err(error) => Outcome::Failed(unanswered(of, &error)),
    }
}

/// What is said where the node couldn't be asked, or was asked and
/// went before it answered, for `error`.
fn unanswered(of: &Asked, error: &io::Error) -> String {
    format!(
        "this machine's node didn't answer an ask for a pass ahead of {}: {}; ask for it \
         again, or carry the session with no pass",
        mycelium::bulk::refusals::short(&of.session, 40),
        mycelium::bulk::refusals::short(&error.to_string(), 80)
    )
}

/// What is said where the node answered a pass with what says
/// neither that one stands nor why none was due.
fn no_answer(of: &Asked) -> String {
    format!(
        "this machine's node answered a pass ahead of {} with what is no answer to one; \
         ask for it again, or carry the session with no pass",
        mycelium::bulk::refusals::short(&of.session, 40)
    )
}

/// Asks this machine's node at `socket` to take one pass of the
/// scratch of `of`'s session ahead, prints the one line that says
/// what came of it, and ends well unless the pass failed.
pub(super) fn asked(socket: &Path, of: &Asked) -> io::Result<ExitCode> {
    let outcome = taken(socket, of);
    print_line(&line(of, &outcome))?;
    Ok(if ended_well(&outcome) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
