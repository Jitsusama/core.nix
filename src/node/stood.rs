//! How a machine's take went, asked at a node's socket
//! ([`crate::wire::Request::Stood`]).

use super::Shared;
use crate::store::Store;
use crate::wire::{NO_SUCH_ASK, Reply, Response};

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
    /// it said it, under that machine's name where it begins as a
    /// worker socket's words for a line it doesn't know, which
    /// `mycelium stood` reads as the node it asked being from before
    /// the ask.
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
                Err(why) if why.starts_with(NO_SUCH_ASK) => {
                    Err(format!("{machine} answered: {why}"))
                }
                Err(why) => Err(why),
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
