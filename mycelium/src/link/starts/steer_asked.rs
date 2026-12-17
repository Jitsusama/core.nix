//! The asking of a steer of another machine, which `../starts.rs`
//! keeps apart from itself for its length.

use super::{ANSWERED_WITHIN, Asked, Asks, Unsent};
use crate::steer::Steer;
use crate::wire::Reply;

impl Asks {
    /// Asks `machine` to put `steer` into its session's inbox, through the
    /// link reaching it, answering as that end does, or why no answer came.
    pub async fn steer(&self, machine: &str, steer: Steer) -> Reply {
        self.steer_sent(machine, steer).await?
    }

    /// Asks as [`Self::steer`] does, keeping apart from what that
    /// end answered why no answer came, which says whether the
    /// steer went to the link first ([`Unsent::sent`]): one that
    /// never did was written nowhere, and may be asked again as it
    /// stands.
    ///
    /// # Errors
    ///
    /// Where no link reaches `machine` now, or the one that did let
    /// the steer go unanswered, which may lie in its inbox there
    /// all the same.
    pub async fn steer_sent(&self, machine: &str, steer: Steer) -> Result<Reply, Unsent> {
        let asked = Asked::Steer(steer);
        self.send(machine, asked, Some(ANSWERED_WITHIN)).await
    }
}
