//! The quest a sprout gives the worker machine beside this one that
//! its lane is asked of, on this machine's own word.
//!
//! A worker machine's session sprouts a second session of the quest
//! it works on a worker machine beside it. The machine that made
//! both said nothing of that machine and quest, so the lane began
//! where nothing held the quest and a session there could load none
//! of it. Here this machine gives that machine the quest to write
//! before the start is asked of it, as a session's own carry there
//! does, and says so in the start (`gives` in its `asked`,
//! [`crate::wire::Asked`]), so the end of the link there keeps that
//! it holds the quest on this machine's word before its node starts
//! anything ([`crate::link`]). It is held to a carry's bounds:
//!
//! - the lane names the quest its asker works, the one a carry of
//!   that session would settle on, and no other;
//! - the machine named is a worker machine this node hears beside
//!   it, neither this machine nor the one that made it, and this
//!   machine keeps a machine as having made it;
//! - the machine that made both never said that machine was given
//!   the quest: where it did, that word carries the lane as before;
//! - the quest is shown to be of this node's realm, as a carry's is
//!   judged, and its handover names no secret.
//!
//! A lane that fails one is asked as it was before this, its quest
//! named in its words alone and nothing given; the log says why. A
//! strict asker sprouts nothing beside, so none is given by one.
//!
//! The gift is noted as this sprout's own where the machine was
//! given nothing of the quest before, under a name no carry goes by
//! ([`crate::sprout::sprout_id`]). Once the start is answered it is
//! said to stand, whatever was answered, since a lane may have begun
//! under it; but where that machine's end of the link answers that
//! nothing started, the gift this sprout made is taken back, one that
//! stood before it left as it stood, and the asker is told to sprout
//! the lane on this machine.
//!
//! What the lane writes of the quest there reaches the machine that
//! made both only once that machine gives the quest there. So a
//! gift that stands once its start is answered is kept and told
//! among this node's carries, as one that left this machine for
//! that one, named by the name the gift was noted under
//! (`gave_beside.rs` of `crate::node`'s carried): the machine that
//! made both gives by it as it gives for a carry a worker tells of.

use std::sync::Arc;

use super::super::super::Shared;
use crate::placement::Need;
use crate::record::Session;
use crate::share::exchange::{HANDOVER, Places};
use crate::store::Store;
use crate::wire::{Start, Started, nothing_started};

/// What a sprout gave the machine its lane is asked of, to settle
/// once its start is answered ([`Gift::settled`]); or nothing.
pub(super) struct Gift(Option<Made>);

/// A gift made: where it is kept, this machine, the machine given
/// the quest, the quest, and the name the gift is noted under.
struct Made {
    places: Arc<Places>,
    here: String,
    to: String,
    quest: String,
    name: String,
}

/// Gives the machine `start` names the `quest` its lane works, where
/// the lane names one and that machine is a worker machine beside
/// this one the quest may be given on this machine's own word, for
/// the `session` that asks; and has `start` say so. What it answers
/// settles the gift once the start is answered.
pub(super) async fn gift<S: Store>(
    shared: &Shared<S>,
    session: &Session,
    quest: Option<&str>,
    start: &mut Start,
) -> Gift {
    let on = |need: &Need| match need {
        Need::Machine(on) => Some(on.clone()),
        _ => None,
    };
    let to = start.work.needs.iter().find_map(on);
    let (Some(quest), Some(to)) = (quest, to.filter(|to| *to != shared.machine)) else {
        return Gift(None);
    };
    let (address, here) = (&session.address, &shared.machine);
    match made(shared, session, quest, &to).await {
        Ok(Some(made)) => {
            said!(
                "sprout: {here} gives {to} {quest} to write on its own word, for the lane \
                 {address} sprouts there"
            );
            if let Some(asked) = &mut start.asked {
                asked.gives = Some(quest.to_owned());
            }
            Gift(Some(made))
        }
        Ok(None) => Gift(None),
        Err(why) => {
            said!(
                "sprout: {here} gives {to} nothing of {quest} on its own word for the lane \
                 {address} sprouts there, which is asked as it stands: {why}"
            );
            Gift(None)
        }
    }
}

/// The gift of `quest` to `to` for a lane `session` sprouts there, as
/// [`gift`] makes it; none, with nothing to say, where this machine
/// shares no quest, nothing made it, `to` is the machine that made
/// it, or that machine said `to` was given the quest.
///
/// # Errors
///
/// Why nothing is given where the lane names a worker machine beside
/// this one, for this machine's log alone.
async fn made<S: Store>(
    shared: &Shared<S>,
    session: &Session,
    quest: &str,
    to: &str,
) -> Result<Option<Made>, String> {
    let (address, here) = (&session.address, &shared.machine);
    let Some(places) = shared.shares.clone() else {
        return Ok(None);
    };
    let maker = places
        .maker()
        .map_err(|error| format!("which machine made {here} can't be read: {error}"))?;
    if maker.is_none_or(|maker| maker == to) {
        return Ok(None);
    }
    let (_, works, _) = shared.own_carrys_quest(session, address)?;
    if works != quest {
        return Err(format!(
            "{address} works {works}, and only the quest its asker works is given so"
        ));
    }
    let said = places.sibling_given(to, quest).map_err(|error| {
        format!(
            "what the machine that made {here} said of {to} and {quest} can't be read: \
             {error}"
        )
    })?;
    if said {
        return Ok(None);
    }
    shared.carries_on_its_word(to, address, (crate::carry::easing::id(session), quest))?;
    let made = Made {
        places,
        here: here.clone(),
        to: to.to_owned(),
        quest: quest.to_owned(),
        name: crate::sprout::sprout_id(),
    };
    // Made holding this machine's gifts, which may be another's for
    // as long as a person's word waits on them.
    let giving = tokio::task::spawn_blocking(move || made.give().map(|()| made));
    match giving.await {
        Ok(given) => given.map(Some),
        Err(stopped) => Err(format!("the giving stopped: {stopped}")),
    }
}

impl Made {
    /// Shares the quest with this machine's links and gives the
    /// machine it to write, noted as this sprout's own where it was
    /// given nothing of it before, as a carry there gives it
    /// ([`Places::give_to_write_for_a_carry`]): only where the
    /// quest's handover names no secret, since a machine given a
    /// quest to write may be sent any of it.
    fn give(&self) -> Result<(), String> {
        let Self {
            places,
            to,
            quest,
            name,
            ..
        } = self;
        let handover = places.scratch.join(quest).join(HANDOVER);
        let secret = crate::carry::secrets::first_in(&handover)
            .map_err(|error| format!("its handover can't be told free of secrets: {error}"))?;
        if let Some(secret) = secret {
            return Err(format!("{} names a secret", secret.display()));
        }
        let given = places
            .offer(quest, &[])
            .and_then(|_| places.give_to_write_for_a_carry(to, quest, name));
        given.map(drop).map_err(|error| error.to_string())
    }

    /// Settles the gift once the start was answered, `refused` where
    /// that machine's end answered that nothing started: taken back
    /// then, where it is still this sprout's own
    /// ([`Places::take_back_a_carrys_gift`]), and said to stand
    /// otherwise ([`Places::carrys_gift_stands`]). It answers
    /// whether a lane may write under the gift: the start wasn't
    /// refused so, and the machine is given the quest to write.
    fn settle(&self, refused: bool) -> bool {
        let Self {
            places,
            here,
            to,
            quest,
            name,
        } = self;
        if refused {
            match places.take_back_a_carrys_gift(to, quest, name) {
                Ok(true) => said!(
                    "sprout: {here} took back {quest}, which it gave {to} to write on its own \
                     word for a lane that {to} started nothing of"
                ),
                Ok(false) => {}
                Err(error) => said!(
                    "sprout: {here} gave {to} {quest} to write on its own word for a lane that \
                     {to} started nothing of, and couldn't take it back: {error}; `mycelium \
                     unshare {quest} --from {to}` does"
                ),
            }
            return false;
        }
        if let Err(error) = places.carrys_gift_stands(to, quest) {
            said!(
                "sprout: what {here} gave {to} of {quest} to write on its own word couldn't be \
                 said to stand: {error}"
            );
        }
        places.given_to_write(to, quest)
    }
}

impl Gift {
    /// Settles what the sprout gave now its start `began` or didn't
    /// ([`Made::settle`]), has the node of `shared` keep and tell of
    /// a gift a lane may write under, and answers what the sprout is
    /// answered: `began` as it is, but for a start the machine given
    /// the quest answered that nothing started of, which is refused
    /// in words that end on the lane its asker can sprout instead.
    pub(super) async fn settled<S: Store>(
        self,
        shared: &Shared<S>,
        began: Result<Started, String>,
    ) -> Result<Started, String> {
        let Some(made) = self.0 else {
            return began;
        };
        let refused = matches!(&began, Err(why) if nothing_started(why));
        let told = format!(
            "{} began no lane: {} didn't take {} on this machine's word, so no session there \
             could load it; sprout it on {} by name",
            made.here, made.to, made.quest, made.here
        );
        let (name, to, quest) = (made.name.clone(), made.to.clone(), made.quest.clone());
        // Settled holding this machine's gifts, as it was given.
        let settling = tokio::task::spawn_blocking(move || made.settle(refused));
        match settling.await {
            Ok(true) => shared.keep_gave_beside(&name, &to, &quest).await,
            Ok(false) => {}
            Err(stopped) => {
                said!("sprout: the settling of a quest a sprout gave stopped: {stopped}");
            }
        }
        if refused { Err(told) } else { began }
    }
}
