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

    /// Asks `teller`, the machine whose node told this one a stub
    /// of the session `steer` is for, to pass the steer on to `on`,
    /// the machine that stub says the session lives on, through the
    /// link reaching `teller`: answered as [`Self::steer_sent`] is.
    /// Only a pick goes, and only to an end whose hello says it
    /// passes a steer on; any other steer, or end, is answered why
    /// it stayed here, having crossed no link.
    ///
    /// # Errors
    ///
    /// Where no link reaches `teller` now, or the one that did let
    /// the steer go unanswered.
    pub async fn steer_passed(
        &self,
        teller: &str,
        steer: Steer,
        on: &str,
    ) -> Result<Reply, Unsent> {
        self.steer_sent(teller, steer.passed_to(on)).await
    }

    /// Whether `refused` is what a pick asked to be passed on was
    /// answered where the end it was asked of is from before an
    /// end passed a steer on ([`crate::link::asks::older`]): then
    /// nothing of the pick crossed the link, and it may be made
    /// again as it stands once that machine's mycelium is newer.
    #[must_use]
    pub fn too_old_to_pass(refused: &str) -> bool {
        refused.ends_with("'s mycelium is too old to pass a steer on")
    }
}
