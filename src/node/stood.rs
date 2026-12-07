//! How a machine's take went, asked at a node's socket
//! ([`crate::wire::Request::Stood`]).

use super::Shared;
use crate::store::Store;
use crate::wire::{Reply, Response};

impl<S: Store> Shared<S> {
    /// How the take of the build `machine` runs went: this machine's
    /// as its own record says it ([`crate::take::stood::answer`]), to
    /// whoever asks, since it names no session and changes nothing;
    /// and another's as that machine answers over the link reaching
    /// it, which this node judges nothing of.
    pub(super) async fn stood(&self, machine: &str) -> Reply {
        if machine != self.machine {
            return self.asks.stood(machine).await;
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
