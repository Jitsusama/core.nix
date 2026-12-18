//! A hypha this machine held for a pass ahead alone, let go once
//! the pass is dropped.
//!
//! A machine that takes a session's scratch ahead, of a hypha it
//! holds nothing of, holds the hypha on the own word of the machine
//! that sends it ([`Places::hold_for_a_pass`]), one of so many it
//! holds so. A pass no carry follows is dropped, as the machine
//! that sent it asks or by this node ([`super::ahead_unfollowed`]),
//! and what the hypha was held for is gone. So the node asks its
//! share to let the hypha go ([`Places::let_go_of_a_pass`]), which
//! does only where nothing but a pass's leavings stands of it here.
//!
//! It asks once a drop is answered that dropped, apart from the
//! ask, and only where its book keeps no other session's pass of
//! that hypha from that machine ([`super::ahead_kept`]): the share
//! takes each ahead file of that hypha and machine with the hold. A
//! session whose ahead file crossed, with no part here and no lay
//! asked, is in no book and loses its file so; its next pass sends
//! it again. What the share answers in place of letting go is said
//! in the log, and nothing asks again but the next drop of that
//! hypha and machine.

use super::super::Shared;
use super::ahead_kept::Kept;
use crate::share::exchange::Places;
use crate::store::Store;
use crate::wire::{LaidAhead, LayAheadAsked, Reply, Response};

impl<S: Store> Shared<S> {
    /// Begins, where `reply` says the landing `asked` names was
    /// dropped for the machine `from`, the letting go of its hypha
    /// ([`Self::let_go_held_for`]), apart from the ask, which waits
    /// on none of it. It begins none where nothing is here to run
    /// it on.
    pub(super) fn let_go_after(&self, asked: &LayAheadAsked, from: &str, reply: &Reply) {
        let Ok(Response::LaidAhead(LaidAhead { dropped: true, .. })) = reply else {
            return;
        };
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let (node, quest, from) = (self.clone(), asked.quest.clone(), from.to_owned());
        runtime.spawn(async move { node.let_go_held_for(&quest, &from).await });
    }

    /// Lets go of the hypha `quest` where this machine held it on
    /// the own word of `from` for a pass ahead and nothing more, a
    /// pass of it that `from` sent having been dropped here. It asks
    /// the share nothing where this node's book keeps another
    /// session's pass of that hypha and machine, or can't be read:
    /// the hold is that pass's too. The share holds the hypha's
    /// ledger while it judges, so it is asked apart from the node's
    /// one thread, and what it answers in place of letting go is
    /// said in the log.
    pub(super) async fn let_go_held_for(&self, quest: &str, from: &str) {
        let Some(shares) = self.shares.clone() else {
            return;
        };
        let of_these = |one: &Kept| one.quest == quest && one.from == from;
        let another = (self.ahead_book().read()).map(|kept| kept.iter().any(of_these));
        if another != Ok(false) {
            return;
        }
        let (hypha, beside) = (quest.to_owned(), from.to_owned());
        let asked = move || Places::let_go_of_a_pass(&shares, &beside, &hypha);
        match tokio::task::spawn_blocking(asked).await {
            Ok(Ok(_)) => {}
            Ok(Err(why)) => said!("carry: {why}"),
            Err(stopped) => said!(
                "carry: whether {} is held on {}'s own word for a pass that was dropped \
                 couldn't be asked: {stopped}",
                quest.escape_debug(),
                from.escape_debug()
            ),
        }
    }
}
