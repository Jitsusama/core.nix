//! A session at rest that a program's carry packs with no pi started:
//! which sessions go so, and the claim the node lays on each one's
//! parked hold as it keeps the carry.
//!
//! A parked session told to carry is woken to pack itself: a pi
//! started, and a turn bought, to end again. Where every word is in
//! hand the node packs it instead, by a run of the harness's own
//! pack word (`run`), and the machine it goes to lands it parked.
//! Until that run has written the session's done file the hold here
//! is the only copy and must not start, so the node marks it claimed
//! ([`claimed`]): its holder starts nothing under the mark, and the
//! node's own looks write it no wake. A session any word is missing
//! for goes as it does today, told and woken, and is refused
//! nothing.
//!
//! The words, each said by who knows it: the machine it goes to
//! lands a session parked, by its link's hello, its own declaration
//! and the line its harness prints of what it takes; this machine's
//! harness packs one, by that same line here; the hold's holder
//! honours a claim; and the session rests, with nothing on its way
//! to wake it.

use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use serde_json::{Value, json};

use super::super::{FailedHere, Shared};
use super::whys::harness_unsaid;
use crate::carry::{kept, settle};
use crate::declared::Declared;
use crate::hold::holder::claimed::{self, Claim};
use crate::record::Session;
use crate::steer::Steer;
use crate::store::Store;

mod again;
mod rest;
mod run;

/// The word of a carry's kept line that says the node packs its
/// session: the word its run is laid under and the seconds that run
/// may live.
pub(in crate::node) const PACKS: &str = "packs";

/// What a machine's harness says, in the line of what it takes,
/// where its arrival lands a session parked.
const LANDS_PARKED: &str = "landsParked";

/// What a machine's harness says there where its pack word packs a
/// session at rest.
const PACKS_PARKED: &str = "packsParked";

/// How many seconds a pack may run. One that packs a session whose
/// scratch crosses in one archive ends in a second or two, and the
/// harness refuses a heavier one before it copies anything.
const LIFE: u64 = 60;

/// A session the node claimed to pack, as the carry that carries it
/// on takes it up: what it would have been told, kept for the road
/// that wakes it, should the pack not go.
pub(in crate::node) struct Packing {
    /// The carry, by its id.
    pub(in crate::node) carry: String,
    /// The hold claimed for it.
    pub(in crate::node) hold: String,
    /// The word its run is laid under, which the claim names too.
    pub(in crate::node) word: String,
    /// The session as it was judged.
    pub(in crate::node) session: Session,
    /// What it is told where it is woken instead.
    steer: Steer,
}

/// The sessions claimed and not yet taken up by the carry that
/// carries each on, each under the folder of holds its node keeps.
/// Held in memory alone: a node started again carries nothing on,
/// and lifts the claims the one before laid.
static CLAIMED: Mutex<Vec<(PathBuf, Packing)>> = Mutex::new(Vec::new());

/// Whether `declared`'s line of what its harness takes says `word`
/// as a plain true.
fn takes_says(declared: Option<&Declared>, word: &str) -> bool {
    let line = declared.and_then(|declared| declared.carry_takes.as_deref());
    let said = line.and_then(|line| serde_json::from_str::<Value>(line).ok());
    said.is_some_and(|said| said.get(word) == Some(&Value::Bool(true)))
}

impl<S: Store> Shared<S> {
    /// Whether the machine `to` lands a carried session parked: its
    /// link's end said so as it took that machine's asks, the
    /// machine declares that its launcher does, and its harness
    /// says its arrival does. Each is that machine's own word, and
    /// one missing is a no.
    pub(in crate::node) fn lands_parked_on(&self, to: &str) -> bool {
        let there = self.as_carried(self.others());
        let there = there.iter().find(|machine| machine.name == to);
        let declared = there.and_then(|machine| machine.declared.as_ref());
        self.asks.lands_parked(to)
            && crate::declared::lands_parked(declared)
            && takes_says(declared, LANDS_PARKED)
    }

    /// The hold `session`, standing here by `address`, rests parked
    /// in, where the node may pack it for a carry to `to`, each word
    /// of the module's opening in hand; none where any is missing.
    fn rests_to_pack(&self, session: &Session, address: &str, to: &str) -> Option<String> {
        if !self.starts_apart {
            return None;
        }
        let hold =
            Self::hold_by_wake(session).filter(|hold| session.held.as_deref() == Some(*hold))?;
        let here = crate::declared::kept(&self.declared);
        if !takes_says(here.as_ref(), PACKS_PARKED) || !self.lands_parked_on(to) {
            return None;
        }
        if !claimed::honoured(&self.held, hold) || claimed::stands(&self.held, hold) {
            return None;
        }
        let all = self.lock().state.sessions();
        let id = crate::carry::easing::id(session);
        let rests = self.rest_parked(&all, address)
            && self.owes(id) == Some(false)
            && !self.falls_due(hold)
            && !self.sensing.senses(id);
        rests.then(|| hold.to_owned())
    }

    /// Claims the hold of `session` for the carry `kept` is the line
    /// of, where the node packs it ([`Self::rests_to_pack`]), and
    /// says so on that line ([`PACKS`]), over anything an asker said
    /// there; what it would have been told is `steer`. None where it
    /// goes as it does today, the line saying nothing of a pack. Its
    /// caller holds the lock carries are made under, and either
    /// takes what this answers up ([`Self::packs_kept`]) or lets it
    /// go ([`Self::packs_unkept`]).
    pub(in crate::node) fn packs_claimed(
        &self,
        (session, steer): (&Session, &Steer),
        kept: &mut Value,
        (to, began): (&str, jiff::Timestamp),
    ) -> Option<Packing> {
        let line = kept.as_object_mut()?;
        line.remove(PACKS);
        let said = |word: &str| line.get(word).and_then(Value::as_str).map(str::to_owned);
        let (id, at, address) = (said("session")?, said("at")?, said("address")?);
        let hold = self.rests_to_pack(session, &address, to)?;
        let word = format!("packs-{hold}-{}", began.as_millisecond());
        let carry = format!("{id}:{at}");
        let laid = Claim::of_this_process(&carry, &word)
            .and_then(|claim| claimed::lay(&self.held, &hold, &claim));
        if let Err(error) = laid {
            said!(
                "{}, at rest here, is woken to carry itself to {to}: its hold {hold} \
                 couldn't be claimed for a pack: {error}",
                address.escape_debug()
            );
            return None;
        }
        line.insert(PACKS.to_owned(), json!({"run": word, "life_s": LIFE}));
        Some(Packing {
            carry,
            hold,
            word,
            session: session.clone(),
            steer: steer.clone(),
        })
    }

    /// Keeps `packing` for the carry that carries its session on,
    /// once its line is kept.
    pub(in crate::node) fn packs_kept(&self, packing: Packing) {
        let mut claimed = CLAIMED.lock().unwrap_or_else(PoisonError::into_inner);
        claimed.push((self.held.clone(), packing));
    }

    /// Lifts the claim of `packing`, whose carry's line couldn't be
    /// kept, so its hold stands as it did.
    pub(in crate::node) fn packs_unkept(&self, packing: &Packing) {
        self.claim_lifted(&packing.hold);
    }

    /// Takes the claim off `hold`, and has a look made, since a look
    /// passed the hold over while the mark stood. The log says where
    /// the mark couldn't be taken away, which leaves the hold
    /// starting nothing until it is.
    pub(in crate::node) fn claim_lifted(&self, hold: &str) {
        if let Err(error) = claimed::lift(&self.held, hold) {
            said!(
                "the claim on {hold}, held here, couldn't be lifted, so nothing starts in \
                 it until the mark beside it is taken away: {error}"
            );
        }
        self.look_apart();
    }

    /// The holds here no claim stands on, as the look reads them
    /// that lets go a hold a carried session left parked: one
    /// claimed for a carry is that carry's to end.
    pub(in crate::node) fn holds_unclaimed(&self) -> Vec<crate::hold::Held> {
        let mut holds = crate::hold::held(&self.held);
        holds.retain(|one| !claimed::stands(&self.held, &one.id));
        holds
    }

    /// The carry each claim laid on a hold here names.
    pub(in crate::node) fn carries_claimed(&self) -> Vec<String> {
        let holds = crate::hold::held(&self.held).into_iter();
        holds
            .filter_map(|held| claimed::laid(&self.held, &held.id))
            .map(|claim| claim.carry)
            .collect()
    }

    /// The hold here claimed for a carry of `session`, where one
    /// is: the mark names the carry by its session and when it was
    /// ordered.
    pub(in crate::node) fn claimed_for(&self, session: &str) -> Option<String> {
        let its = format!("{session}:");
        let holds = crate::hold::held(&self.held).into_iter();
        holds.map(|held| held.id).find(|hold| {
            claimed::laid(&self.held, hold).is_some_and(|claim| claim.carry.starts_with(&its))
        })
    }

    /// What the node does of each of `sessions`, by id and address,
    /// that rests in a hold claimed for its carry to `to`, once that
    /// carry failed at `step` with nothing started there and `said`
    /// is what was said beside each done file
    /// ([`Self::say_failed`]). Where the word stands, the done file
    /// says the session left no more, so the claim is lifted and the
    /// hold is its holder's again, woken by what wakes it: no pi is
    /// started for it, and it is asked nothing. Where the word
    /// couldn't be said, or its harness opens no log on it
    /// ([`Self::opens_on`]), the claim stands, since a pi started there
    /// would be refused a log its done file says was carried away.
    /// `here` is told each, as a session that doesn't run again.
    pub(in crate::node) fn rest_claimed(
        &self,
        sessions: &[(&str, &str)],
        said: &[(String, Result<Option<std::fs::File>, String>)],
        (to, step): (&str, &str),
        here: &mut FailedHere,
    ) {
        for &(id, address) in sessions {
            let Some(hold) = self.claimed_for(id) else {
                continue;
            };
            let shown = address.escape_debug();
            let word = said.iter().find(|(one, _)| one == id);
            // A harness that opens no log on the word would refuse
            // the session's log as carried away, as below.
            let stays = match word.map(|(_, came)| came) {
                Some(Ok(_)) if !self.opens_on(id, step) => Some(harness_unsaid(&self.machine)),
                Some(Ok(_)) => None,
                Some(Err(why)) => Some(why.clone()),
                None => continue,
            };
            let why = match stays {
                None => {
                    self.claim_lifted(&hold);
                    said!(
                        "{shown}, whose carry to {to} failed at its {step} step with nothing \
                         started there, rests parked here in {hold} as it did, its claim lifted"
                    );
                    format!(
                        "it rests parked on {} as it did before the carry, and wakes there \
                         for what wakes it",
                        self.machine
                    )
                }
                Some(why) => {
                    said!(
                        "{shown}, whose carry to {to} failed at its {step} step, rests \
                         parked here in {hold}, which stays claimed: {why}"
                    );
                    let here = &self.machine;
                    format!("it rests parked on {here}, its hold claimed: {why}")
                }
            };
            here.not.push((address.to_owned(), why));
        }
    }

    /// Ends the claim of each of `sessions` this node packed, once
    /// the carry of them kept since `began` went through
    /// ([`Self::claim_ended`]): the copy here was the session's
    /// only one while its carry went, and is no session's from the
    /// landing's answer on. The end is handed no time of the park:
    /// the one a node could read lies in the done file, which any
    /// fenced command of the session writes, and a node that passed
    /// it on would say it as its own word (599dcd5a). Each is
    /// found by the mark on its hold, which names the carry, so a
    /// session that was woken to pack itself, whose claim was
    /// lifted, is passed over. It waits on the look's lock, so it is
    /// for the blocking task a carry runs on.
    pub(in crate::node) async fn packs_ended(&self, sessions: &[Session], began: jiff::Timestamp) {
        let claims: Vec<Claim> = (sessions.iter())
            .filter_map(|one| self.claimed_for(crate::carry::easing::id(one)))
            .filter_map(|hold| claimed::laid(&self.held, &hold))
            .collect();
        if claims.is_empty() {
            return;
        }
        // A line is dated as its carry was ordered, before it began.
        let since = began.checked_sub(settle::LOOKED_FOR).unwrap_or(began);
        let carries = kept::read(&self.carries, since).unwrap_or_default();
        for claim in claims {
            match carries.iter().find(|carry| carry.id == claim.carry) {
                Some(carry) => self.claim_ended(carry, None).await,
                None => said!(
                    "the carry {} went through, and its line can't be read here, so the \
                     claim it laid stands until this node is started again",
                    claim.carry.escape_debug()
                ),
            }
        }
    }

    /// The sessions among `sessions` this node claimed to pack and
    /// no carry has taken up, taken up now.
    fn packs_taken(&self, sessions: &[Session]) -> Vec<Packing> {
        let mut claimed = CLAIMED.lock().unwrap_or_else(PoisonError::into_inner);
        let its = |(held, packing): &(PathBuf, Packing)| {
            *held == self.held && sessions.iter().any(|one| one.id == packing.session.id)
        };
        let all = std::mem::take(&mut *claimed);
        let (taken, left): (Vec<_>, Vec<_>) = all.into_iter().partition(its);
        *claimed = left;
        taken.into_iter().map(|(_, packing)| packing).collect()
    }
}
