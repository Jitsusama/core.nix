//! A machine's update, as its node is asked one at its own socket:
//! this machine's through its updater, another's through the link
//! reaching it. A session that can't open that socket asks at the
//! worker socket, of this machine alone and of its follower where it
//! has one ([`super::worker`]).

use super::Shared;
use crate::store::Store;
use crate::wire::{Reply, Response};

impl<S: Store> Shared<S> {
    /// Updates `machine` to its configuration's main: this one through its
    /// updater, saying each step in the node's log, and another through
    /// the link reaching it. Answers how the update ended.
    pub(super) async fn update(&self, machine: &str) -> Reply {
        if machine != self.machine {
            return self.asks.update(machine).await;
        }
        let ending = crate::update::ask(&self.updater, |step| {
            said!("updating {machine}: {step}");
        })
        .await?;
        said!("updated {machine}: {ending}");
        Ok(Response::Updated(ending))
    }
}
