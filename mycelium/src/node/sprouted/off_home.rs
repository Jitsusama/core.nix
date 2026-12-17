//! A sprout nobody named a machine for, asked on one of the person's
//! own machines outside the cloud.
//!
//! Such a machine is where the person works, and work a session
//! there starts for itself is not what it is for. A sprout that names
//! a machine, or needs something of one, says where it may go. One
//! that says neither would begin on the machine its asker sits on,
//! kept there by its folder or chosen there by placement, which sends
//! work that needs nothing to no machine that costs money: each
//! start a cell makes for itself there, and each made for a need
//! nobody typed, would be one more session on that machine.
//!
//! So such a sprout is asked as one that needs the cloud
//! ([`needing_the_cloud`]): it goes to a cloud machine that takes
//! it, waits where one is on its way, and is refused where none is,
//! as any work needing the cloud is. It begins on the machine it was
//! asked on only where it names that machine, but for the person's
//! own: one of theirs that no cloud machine takes is asked again
//! naming that machine ([`Shared::or_here_for_the_person`]), since
//! no rule turns a start of their own away. A rule the machine
//! declares that gives the work a need has said where it may go,
//! and it is left to that rule.
//!
//! A machine with no cloud machine in its reach
//! ([`Shared::reaches_a_cloud`]) has nowhere else to begin such
//! work: asked of the cloud there it would begin nowhere, so there
//! it stands as asked.
//!
//! A machine that declares nothing is one of the person's own, as a
//! carry reads it, and so is one whose file gave no answer as the
//! sprout was judged: what isn't known to be lent is never taken for
//! it, so no start stays for want of a reading.

use std::io;
use std::time::Duration;

use super::Shared;
use crate::declared::Declared;
use crate::facts::Machine;
use crate::guarded::Guarded;
use crate::placement::Need;
use crate::sprout::{LeftOut, Sprouted};
use crate::store::Store;
use crate::wire::{Answer, By, Sprout};

impl<S: Store> Shared<S> {
    /// Whether a cloud machine is in this node's reach: it has a
    /// provider to ask for one, or holds the record of a machine that
    /// declares it costs money, which is where work needing the cloud
    /// is placed. With neither, no machine takes such work and none
    /// is made for it.
    pub(super) fn reaches_a_cloud(&self) -> bool {
        let costs_money =
            |one: &Machine| one.declared.as_ref().is_some_and(|said| said.costs_money);
        !self.providers.is_empty() || self.others().iter().any(costs_money)
    }

    /// `answered`, what the sprout `asked` was answered, but for the
    /// person's own that this node asked of the cloud and no cloud
    /// machine took, as its refusal's way says
    /// ([`LeftOut::ends_on_the_way`]): that one is asked again naming
    /// this machine, as the way tells any asker to, and answered what
    /// that ask is. No rule that keeps work off the machine the
    /// person asked at turns a start of their own away: it begins
    /// there, which its answer says by the machine's name and the
    /// log in a line before its start's. A cell's keeps its refusal.
    pub(super) async fn or_here_for_the_person(
        &self,
        asked: Sprout,
        answered: Answer,
        patience: Duration,
    ) -> Answer {
        let why = match &answered {
            Answer::Refused(refused) => &refused.why,
            Answer::Err(why) => why,
            Answer::Ok(_) => return answered,
        };
        if !LeftOut::ends_on_the_way(why, &self.machine) {
            return answered;
        }
        if !matches!(self.judged().await, Ok((By::Person, _))) {
            return answered;
        }
        let here = self.machine.clone();
        let again = format!(
            "the person's own sprout, which no cloud machine took, is asked again naming \
             {here}, where it was asked\n"
        );
        self.logs(|log| io::Write::write_all(log, again.as_bytes()));
        let named = Sprout {
            on: Some(here),
            ..asked
        };
        Box::pin(self.sprouted_fed(named, patience, None)).await
    }
}

/// `asked` as it is asked again, needing the cloud, where it was
/// `judged` on a machine that is one of the person's own outside
/// the cloud, as what it declares says by the node's own word, with
/// a cloud machine `reached` from it ([`Shared::reaches_a_cloud`]),
/// and nothing says where it may go: it names no machine and no need,
/// and no rule the machine declares gave it one. Each of those is
/// read from the needs its work was judged to have, among which a
/// machine or a need it names is laid. The need that keeps it on
/// this machine for its folder's sake ([`Sprouted::kept_here`]) is
/// no such word: nobody said it. Nothing where it stands as asked.
pub(super) fn needing_the_cloud(
    asked: &Sprout,
    judged: &Sprouted,
    (declared, guarded): (Option<&Declared>, &Guarded),
    reached: bool,
) -> Option<Sprout> {
    let for_its_folder =
        |need: &Need| judged.kept_here && matches!(need, Need::Machine(on) if *on == judged.here);
    let says_where = !judged.start.work.needs.iter().all(for_its_folder);
    let lent = declared.is_some_and(|said| said.held_as_worker(guarded));
    (reached && !says_where && !lent).then(|| Sprout {
        needs: vec![Need::Cloud],
        ..asked.clone()
    })
}

/// `judged`, what a sprout `here` asked again as needing the cloud
/// ([`needing_the_cloud`]) was judged as: one that starts keeps that
/// `here` asked it so, for the log and for a start that begins
/// nowhere ([`LeftOut::asked_of_the_cloud`]), and one refused as it
/// is judged says the way to begin it on `here` after its refusal's
/// own words, under the same code.
pub(super) fn asked_of_the_cloud<M>(
    judged: Result<(Sprouted, M), Answer>,
    here: &str,
) -> Result<(Sprouted, M), Answer> {
    match judged {
        Ok((mut judged, moved)) => {
            judged.left_out.asked_of_the_cloud(here);
            Ok((judged, moved))
        }
        Err(Answer::Refused(mut refused)) => {
            refused.why = LeftOut::begun_where_named(&refused.why, here);
            Err(Answer::Refused(refused))
        }
        Err(Answer::Err(why)) => Err(Answer::Err(LeftOut::begun_where_named(&why, here))),
        Err(other) => Err(other),
    }
}
