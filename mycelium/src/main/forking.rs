//! What `mycelium fork` takes, and the fork it asks the node for.

use std::io;
use std::path::Path;

use mycelium::wire::{Answer, Request, Response};

use super::{Client, Output, join_started, print_line};

#[derive(clap::Args)]
pub(super) struct Forking {
    /// The session, by its id or address.
    pub(super) session: String,
    /// Joins it from this terminal once it is present, rather than
    /// leaving it running in no window.
    #[arg(long)]
    pub(super) join: bool,
    #[command(flatten)]
    pub(super) output: Output,
    /// The new session's first prompt, after `--`.
    #[arg(last = true)]
    pub(super) words: Vec<String>,
}

/// Asks the node to fork the session `asked` names, and says the new
/// session and how to join it.
pub(super) fn fork(socket: &Path, asked: Forking) -> io::Result<()> {
    use std::io::IsTerminal as _;
    let words = (!asked.words.is_empty()).then(|| asked.words.join(" "));
    let forking = Request::Fork(mycelium::wire::Fork {
        session: asked.session,
        words,
    });
    let answer = Client::connect(socket)?.answer(&forking)?;
    if asked.output.json() {
        return print_line(&answer);
    }
    let forked = match answer {
        Answer::Ok(Response::Forked(forked)) => forked,
        Answer::Ok(other) => return Err(io::Error::other(format!("the node answered {other:?}"))),
        Answer::Err(why) | Answer::Refused(mycelium::flow::Refusal { why, .. }) => {
            return Err(io::Error::other(why));
        }
    };
    tell!(
        "mycelium fork: {} forked {} as {} in {}; join it with: {}",
        forked.started.machine,
        forked.from,
        forked.address,
        forked.started.folder.display(),
        forked.started.attach.join(" ")
    );
    if asked.join && io::stdin().is_terminal() && io::stdout().is_terminal() {
        join_started(&forked.started.attach)
            .map_err(|why| io::Error::other(format!("couldn't join it ({why}); it runs on")))
    } else {
        Ok(())
    }
}
