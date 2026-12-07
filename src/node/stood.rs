//! How a machine's take went, asked at a node's socket
//! ([`crate::wire::Request::Stood`]).

use super::Shared;
use crate::store::Store;
use crate::wire::{NO_SUCH_ASK, Reply, Response};

/// The most characters of why another machine answered nothing that
/// are passed on.
const REFUSAL_MOST: usize = 600;

/// `why` another machine answered nothing, as its end or the link to
/// it said it, made fit for whoever reads it here: each character a
/// log line would escape is said as a space, so none of it moves a
/// reader's terminal, ends its line or turns the way the line reads,
/// and what is past [`REFUSAL_MOST`] characters is left off, saying
/// so. What a room answers is held to a shape, and why it answered
/// nothing is that room's choosing as much. The worker socket says
/// its refusal of a machine no link reaches through this too, whose
/// name is the choosing of the seat that asked.
pub(super) fn plain(why: &str) -> String {
    let spaced = |said: char| {
        if crate::declared::escaped(said) {
            ' '
        } else {
            said
        }
    };
    let mut plain: String = why.chars().take(REFUSAL_MOST).map(spaced).collect();
    if why.chars().nth(REFUSAL_MOST).is_some() {
        plain.push_str(" (cut short)");
    }
    plain
}

impl<S: Store> Shared<S> {
    /// How the take of the build `machine` runs went: this machine's
    /// as its own record says it ([`crate::take::stood::answer`]), to
    /// whoever asks, since it names no session and changes nothing;
    /// and another's as that machine answers over the link reaching
    /// it, passed on whole or not at all. Whoever asks reads the
    /// answer here, at the one node it trusts, and that machine's end
    /// chose each word of it. So an answer that says another
    /// machine's name is refused, since whoever gathers the rooms'
    /// words tells them apart by the name each says; so is one with
    /// a word out of the shape a room says it in
    /// ([`crate::take::stood::Stood::whole`]), and an answer to
    /// anything else. Why that machine answered nothing is heard as
    /// it said it, plain and no longer than its bound ([`plain`]),
    /// and under that machine's name where it begins as a worker
    /// socket's words for a line it doesn't know, which
    /// `mycelium stood` reads at a worker socket as the node it
    /// asked being from before the ask.
    pub(super) async fn stood(&self, machine: &str) -> Reply {
        if machine != self.machine {
            return match self.asks.stood(machine).await {
                Ok(Response::Stood(stood)) if stood.machine != machine => Err(format!(
                    "{machine} answered how its take went under another machine's name, so \
                     nothing of what it said is passed on"
                )),
                Ok(Response::Stood(stood)) if !stood.whole() => Err(format!(
                    "{machine} answered how its take went in words shaped as no room says \
                     them, so nothing of what it said is passed on"
                )),
                Ok(Response::Stood(stood)) => Ok(Response::Stood(stood)),
                Ok(_) => Err(format!(
                    "{machine} answered how its take went with an answer to something else, \
                     so nothing of it is passed on"
                )),
                Err(why) => match plain(&why) {
                    why if why.starts_with(NO_SUCH_ASK) => {
                        Err(format!("{machine} answered: {why}"))
                    }
                    why => Err(why),
                },
            };
        }
        let (builds, machine) = (self.builds.clone(), machine.to_owned());
        // Read apart from the node's own work: it looks at files.
        let read = move || crate::take::stood::answer(&builds, &machine);
        let lender = self.lends_from.as_deref().map(str::to_owned);
        match tokio::task::spawn_blocking(read).await {
            Ok(stood) => Ok(Response::Stood(Box::new(crate::take::stood::Stood {
                lender,
                ..stood
            }))),
            Err(error) => Err(format!("reading how its take went stopped: {error}")),
        }
    }
}
