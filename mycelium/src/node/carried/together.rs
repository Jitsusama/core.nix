//! The sessions of one quest standing on a machine, carried together
//! at a program's asking.
//!
//! A program's asking carried a quest's one session and refused a
//! quest with more than one standing on the machine, so a machine
//! that held such a quest was emptied by no program. A quest goes
//! whole or not at all: its sessions share its trees and its
//! scratch, and a carry refuses a quest that runs on two machines
//! ([`crate::carry::runs_on`]).
//!
//! So every session of the quest standing here is judged first, with
//! nothing written and nobody told, and one refused for any cause
//! refuses them all. The machine they go to is asked once for them
//! all, where it is asked first ([`Shared::let_each_first`]). Only
//! then is each kept and told, in the order the node lists them, and
//! one carry carries them on together. Where a keep or a telling
//! fails once an earlier session was told, those told are carried on
//! all the same, since each ends as it was told, and whoever asked is
//! answered which were told and which were not. One kept and not
//! told is kept as a carry that failed, so the asking made again,
//! once those told have left, finds none of it on its way and takes
//! the rest.

use std::sync::Arc;

use super::super::weighed::{Ask, Owing};
use super::super::{ForWhom, Shared, holding, stands};
use crate::declared::Kind;
use crate::placement;
use crate::record::Session;
use crate::share::exchange::Places;
use crate::store::Store;

/// One session a carry takes with the others of its quest: as the
/// node lists it, the address it stands by here, in capitals, and
/// the fence this node said it started its hold in, where it is
/// judged by that.
pub(in crate::node) struct Going<'a> {
    pub(in crate::node) target: &'a Session,
    pub(in crate::node) address: String,
    pub(in crate::node) started: Option<Kind>,
}

/// A carry of several sessions that stopped part way: how many were
/// told before it did, the first of them first, and why the next was
/// not.
pub(in crate::node) struct Partly {
    pub(in crate::node) told: usize,
    pub(in crate::node) why: String,
}

/// Those of `going` a carry told, its first `told`; those it told
/// nothing, the rest; and whether the carry of those told takes the
/// quest's own trees too: where it was to (`whole`) and none is told
/// nothing, since one that stays here still works in them.
pub(in crate::node) fn parted<T>(going: &[T], told: usize, whole: bool) -> (&[T], &[T], bool) {
    let (told, untold) = going.split_at(told.min(going.len()));
    (told, untold, whole && untold.is_empty())
}

/// The addresses of `going`, as a line names them.
pub(in crate::node) fn named(going: &[Going<'_>]) -> String {
    let addresses: Vec<&str> = going.iter().map(|one| one.address.as_str()).collect();
    addresses.join(", ")
}

/// How a line opens that says `addresses` were told a carry: «A is
/// told», or «A, B are told».
pub(in crate::node) fn told_as(addresses: &[String]) -> String {
    let told = if addresses.len() == 1 { "is" } else { "are" };
    format!("{} {told} told", addresses.join(", "))
}

/// How that line ends, of this node carrying `addresses` on.
pub(in crate::node) fn carries(addresses: &[String]) -> &'static str {
    if addresses.len() == 1 {
        "carries it on"
    } else {
        "carries them on together"
    }
}

/// The sessions of one quest standing on this machine, each with the
/// address it goes by; where their carry shares from; and whether
/// the quests' record holds each in that quest.
type AllHere<'a> = (Vec<(&'a Session, String)>, Arc<Places>, bool);

impl<S: Store> Shared<S> {
    /// Every one of `sessions` that stands on this machine saying it
    /// runs `quest`, in the order listed, each with the address it
    /// goes by, in capitals; with them where their carry shares from
    /// and whether the quests' record holds each in that quest
    /// ([`Self::own_carrys_quest`]). Refused where none stands here,
    /// where one runs twice or elsewhere ([`Self::alone_here`]), and
    /// where one is held here in another quest than the one asked.
    pub(in crate::node) fn quests_all_here<'a>(
        &self,
        sessions: &'a [Session],
        quest: &str,
    ) -> Result<AllHere<'a>, String> {
        let present = sessions.iter().filter(|one| {
            one.machine == self.machine && stands(one) && one.quest.as_deref() == Some(quest)
        });
        let shares = self.shares_to_carry();
        let (mut all, mut recorded) = (Vec::new(), true);
        for session in present {
            let address = session.address.to_ascii_uppercase();
            let target = self.alone_here(sessions, &address)?;
            let (_, held_in, in_record) = self.own_carrys_quest(target, &address)?;
            if held_in != quest {
                return Err(format!(
                    "{address} is held here in another hypha than the one asked, {held_in}, so \
                     it isn't carried"
                ));
            }
            recorded &= in_record;
            all.push((target, address));
        }
        if all.is_empty() {
            let (quest, here) = (quest.escape_debug(), &self.machine);
            return Err(format!(
                "no session of {quest} stands on {here}, so none is carried"
            ));
        }
        Ok((all, shares?, recorded))
    }

    /// Refuses the carry of `count` sessions to `to` together, which
    /// stand here by `names`, where `to` holds too many sessions now
    /// to take them all: counted as a carry of one is, with the
    /// others as if they stood there already. A carry of one is
    /// refused nothing here, since whoever judged its session
    /// counted it, and so is a machine this node keeps no facts of.
    pub(in crate::node) fn takes_them_all(
        &self,
        to: &str,
        (count, names): (usize, &str),
    ) -> Result<(), String> {
        let others = u32::try_from(count.saturating_sub(1)).unwrap_or(u32::MAX);
        let there = self
            .as_carried(self.others())
            .into_iter()
            .find(|one| one.name == to);
        let (Some(there), true) = (there, others > 0) else {
            return Ok(());
        };
        let machines = std::slice::from_ref(&there);
        let (sessions, loads, _) = self.held_and_full(machines, jiff::Timestamp::now());
        let mut held = holding(&sessions);
        // Over the larger of what is listed there and what its node
        // says it holds, as a start is counted, so the others are
        // counted whichever of the two is read.
        let stand = held.entry(there.name.clone()).or_default();
        *stand = (*stand)
            .max(there.holds.unwrap_or(0))
            .saturating_add(others);
        let promised = self.lock().promised.clone();
        let most = placement::full(machines, &held, &loads, &promised)
            .into_iter()
            .flat_map(|miss| miss.because)
            .find_map(|because| match because {
                placement::Because::Full(most) => Some(most),
                _ => None,
            });
        match most {
            Some(most) => Err(format!(
                "{to} holds {most} sessions at most and has no place for {count} more, so \
                 {names} aren't carried there"
            )),
            None => Ok(()),
        }
    }

    /// Carries each of `going`, sessions standing here, as `said`
    /// asks, under the name `by`, as [`Self::carry_from_here`]
    /// carries one: every one judged first, with nothing written,
    /// then the machine they go to let them all
    /// ([`Self::let_each_first`]), and only then each kept with
    /// `extra` and told, in order. `asks` is the fence whoever asks
    /// is held to, as [`ForWhom`] takes it, and `began` a time before
    /// any of this, which a line kept here is no older than. One kept
    /// that then can't be told is kept as failed at `tell`
    /// ([`Self::keep_failed`]), and as told of, since whoever asked is
    /// answered it. Whoever calls this holds the lock carries are
    /// made under.
    ///
    /// # Errors
    ///
    /// How many were told before one was not, and why it was not:
    /// none told where any was refused as judged, where the machine
    /// is asked first (`first` says what is owed), or where the
    /// first could not be kept or told.
    pub(in crate::node) async fn carry_each_from_here(
        &self,
        going: &[Going<'_>],
        (said, by, began): (&serde_json::Value, &str, jiff::Timestamp),
        asks: Option<Kind>,
        extra: &serde_json::Value,
        first: &mut Owing,
    ) -> Result<(), Partly> {
        let none = |why: String| Partly { told: 0, why };
        let word = |of: &serde_json::Value, word: &str| {
            let said = of.get(word).and_then(serde_json::Value::as_str);
            said.unwrap_or_default().to_owned()
        };
        let (quest, to, why) = (word(extra, "quest"), word(said, "to"), word(said, "why"));
        let (mut judged, mut owed) = (Vec::new(), Vec::new());
        for one in going {
            let for_whom = match one.started {
                Some(started) => ForWhom::AHold(asks, started),
                None => ForWhom::AnAgent(asks),
            };
            let each = self
                .carry_judged_from_here(
                    one.target,
                    &one.address,
                    said,
                    (by, for_whom),
                    extra.clone(),
                )
                .await
                .map_err(none)?;
            judged.push(each);
            owed.push(Ask::of(one.target, &one.address, (&quest, &to), (by, &why)));
        }
        self.let_each_first(owed, first).map_err(none)?;
        for (told, (steer, session, mut kept)) in judged.into_iter().enumerate() {
            // One at rest that the node packs is claimed and told
            // nothing: no pi is started for it to pack itself.
            let packs = self.packs_claimed((&session, &steer), &mut kept, (&to, began));
            if let Err(error) = self.keep_as_this_runs(kept) {
                if let Some(packs) = &packs {
                    self.packs_unkept(packs);
                }
                let why = format!("the carry couldn't be kept, so it isn't ordered: {error}");
                return Err(Partly { told, why });
            }
            self.said.sessions_said();
            self.tell_carries();
            if let Some(packs) = packs {
                self.packs_kept(packs);
                continue;
            }
            let one = std::slice::from_ref(&session);
            if let Err(why) = self.steer_here(&steer, one) {
                let failed = self.keep_failed(one, &to, began, ("tell", &why), None);
                self.keep_failed_told(&failed);
                return Err(Partly { told, why });
            }
        }
        Ok(())
    }
}
