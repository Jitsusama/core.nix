//! The hypha a sprout gives the worker machine beside this one that
//! its lane lands on, on this machine's own word, where it asks so.
//!
//! A worker machine's session makes a ramus of the hypha it works
//! and sprouts a session into it on a worker machine beside it. The
//! machine that made both said nothing of that machine and the
//! ramus, so a lane begun there stands where nothing holds the ramus
//! and its session can load none of it. So a sprout may ask that the
//! machine its lane lands on be given the hypha it names (`give`,
//! [`Sprouting`]): this machine gives that machine the hypha to
//! write before the start is asked of it, as a session's own carry
//! there does, and says so in the start (`gives` in its `asked`,
//! [`crate::wire::Asked`]), so the end of the link there keeps that
//! it holds the hypha on this machine's word before its node starts
//! anything ([`crate::link`]). It is held to a carry's bounds, and
//! to one of its own:
//!
//! - the hypha named is a ramus of the one its asker works, the one
//!   a carry of that session would settle on: its README here names
//!   that hypha as its `parent`, and one that names none, or can't
//!   be read, is no ramus of it;
//! - the machine the lane lands on is a worker machine this node
//!   hears beside it, and this machine keeps a machine as having
//!   made it;
//! - the hypha is shown to be of this node's realm, as a carry's is
//!   judged, and its handover names no secret.
//!
//! A lane that asks the gift and fails one starts nothing, and its
//! asker is told the sprout that works on every machine ([`unmade`]);
//! the log says why. Nothing needs giving, and the lane is asked as
//! it stands, where it lands on this machine or on the machine that
//! made it, or where that machine said the machine it lands on was
//! given the hypha: that word carries the lane. Where no machine
//! made this one it gives nothing so, and the lane starts only
//! where the machine it lands on was given the hypha to write
//! already. A sprout that asks no gift gives nothing, and one asked
//! again under a name this node holds a start by gives nothing
//! twice: it is left to the start, which answers its first. A
//! strict asker sprouts nothing beside, so none is given by one.
//!
//! The gift is noted as this sprout's own where the machine was
//! given nothing of the hypha before, under a name no carry goes by
//! ([`crate::sprout::sprout_id`]). Once the start is answered it is
//! said to stand, whatever was answered, since a lane may have begun
//! under it; but where that machine's end of the link answers that
//! nothing started, the gift this sprout made is taken back, one that
//! stood before it left as it stood, and the asker is told the same
//! sprout that works.
//!
//! What the lane writes of the hypha there reaches the machine that
//! made both only once that machine gives the hypha there. So a
//! gift that stands once its start is answered is kept and told
//! among this node's carries, as one that left this machine for
//! that one, named by the name the gift was noted under
//! (`gave_beside.rs` of `crate::node`'s carried): the machine that
//! made both gives by it as it gives for a carry a worker tells of.

use std::sync::Arc;

use super::super::super::Shared;
use super::Sprouting;
use crate::link::hyphae::tagged::tag_of;
use crate::placement::Need;
use crate::record::Session;
use crate::share::exchange::{HANDOVER, Places};
use crate::store::Store;
use crate::wire::{Start, Started, nothing_started};

/// What a sprout gave the machine its lane is asked of, to settle
/// once its start is answered ([`Gift::settled`]); or nothing.
pub(super) struct Gift(Option<Made>);

/// A gift made: where it is kept, this machine, the machine given
/// the hypha, the hypha, and the name the gift is noted under.
struct Made {
    places: Arc<Places>,
    here: String,
    to: String,
    quest: String,
    name: String,
}

/// What a sprout that asked `here` to give `to` the hypha `quest`
/// is told where it wasn't given, whatever kept it: that nothing
/// started, and the sprout that starts a session on every machine.
/// Why is the log's to say, since it names what this machine holds.
fn unmade(here: &str, to: &str, quest: &str) -> String {
    format!(
        "{here} can't give {to} hypha {quest} to write, so nothing was started: a sprout that \
         names no hypha starts a session that makes a hypha of its own"
    )
}

/// Gives the machine `start` names the `quest` its lane works, where
/// the sprout `asked` asks that it be given and that machine is a
/// worker machine beside this one the hypha may be given on this
/// machine's own word, for the `session` that asks; and has `start`
/// say so. What it answers settles the gift once the start is
/// answered. Nothing is given, and nothing refused, for a sprout
/// that asks no gift, a lane that lands here, or an ask again under
/// a name this node holds a start by ([`Shared::name_held`]).
///
/// # Errors
///
/// In the words its asker hears ([`unmade`]), where the gift was
/// asked and isn't made, so that nothing is started; the log says
/// why.
pub(super) async fn gift<S: Store>(
    shared: &Shared<S>,
    session: &Session,
    (asked, quest): (&Sprouting, Option<&str>),
    start: &mut Start,
) -> Result<Gift, String> {
    let on = |need: &Need| match need {
        Need::Machine(on) => Some(on.clone()),
        _ => None,
    };
    let to = start.work.needs.iter().find_map(on);
    let to = to.filter(|to| asked.give && *to != shared.machine);
    let (Some(quest), Some(to)) = (quest, to) else {
        return Ok(Gift(None));
    };
    if shared.name_held(asked.once.as_deref()) {
        return Ok(Gift(None));
    }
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
            Ok(Gift(Some(made)))
        }
        Ok(None) => Ok(Gift(None)),
        Err(why) => {
            said!(
                "sprout: {here} gives {to} nothing of {quest} on its own word for the lane \
                 {address} sprouts there, so it starts none: {why}"
            );
            Err(unmade(here, &to, quest))
        }
    }
}

/// The gift of `quest` to `to` for a lane `session` sprouts there, as
/// [`gift`] makes it; none, with nothing to say, where nothing needs
/// giving: `to` is the machine that made this one, that machine said
/// `to` was given the hypha, or nothing made this machine and `to`
/// was given the hypha to write already.
///
/// # Errors
///
/// Why nothing is given where something would need to be, for this
/// machine's log alone.
async fn made<S: Store>(
    shared: &Shared<S>,
    session: &Session,
    quest: &str,
    to: &str,
) -> Result<Option<Made>, String> {
    let (address, here) = (&session.address, &shared.machine);
    let Some(places) = shared.shares.clone() else {
        return Err(format!("{here} shares no hyphae"));
    };
    let maker = places
        .maker()
        .map_err(|error| format!("which machine made {here} can't be read: {error}"))?;
    let Some(maker) = maker else {
        let given = places.given_to_write(to, quest);
        let why = "keeps no machine as having made it, and only a worker machine gives so";
        return if given {
            Ok(None)
        } else {
            Err(format!("{here} {why}"))
        };
    };
    if maker == to {
        return Ok(None);
    }
    let (_, works, _) = shared.own_carrys_quest(session, address)?;
    let above = places.named_above(quest).map_err(|error| {
        format!("whether {quest} is a ramus of {works} couldn't be read: {error}")
    })?;
    if above.as_deref().map(tag_of) != Some(tag_of(&works)) {
        return Err(format!(
            "{address} works {works}, and only a ramus of the hypha its asker works is given so"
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
    /// Shares the hypha with this machine's links and gives the
    /// machine it to write, noted as this sprout's own where it was
    /// given nothing of it before, as a carry there gives it
    /// ([`Places::give_to_write_for_a_carry`]): only where the
    /// hypha's handover names no secret, since a machine given a
    /// hypha to write may be sent any of it.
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
    /// refused so, and the machine is given the hypha to write.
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
    /// the hypha answered that nothing started of, which is refused
    /// as a gift that wasn't made is ([`unmade`]).
    pub(super) async fn settled<S: Store>(
        self,
        shared: &Shared<S>,
        began: Result<Started, String>,
    ) -> Result<Started, String> {
        let Some(made) = self.0 else {
            return began;
        };
        let refused = matches!(&began, Err(why) if nothing_started(why));
        let told = unmade(&made.here, &made.to, &made.quest);
        let (name, to, quest) = (made.name.clone(), made.to.clone(), made.quest.clone());
        // Settled holding this machine's gifts, as it was given.
        let settling = tokio::task::spawn_blocking(move || made.settle(refused));
        match settling.await {
            Ok(true) => shared.keep_gave_beside(&name, &to, &quest).await,
            Ok(false) => {}
            Err(stopped) => {
                said!("sprout: the settling of a hypha a sprout gave stopped: {stopped}");
            }
        }
        if refused { Err(told) } else { began }
    }
}
