//! A carry of a session off this machine to a machine made for
//! agents, asked of this node by the one unit this machine declares
//! for it (`leaves_by`).
//!
//! A program here could have a session carried between two machines
//! made for agents and none off the machine it runs on, so a
//! session begun where a person works stayed there until that
//! person's own hand carried it. Here the node itself tells the
//! session and carries it on, under its own name, as a worker
//! machine's node does at a program's asking
//! ([`super::super::asked_carry`]): there is no other node to ask.
//! Every session of the quest here leaves together, or none does
//! ([`super::super::carried::together`]).
//!
//! Each session is judged as one an orchestrator orders carried is:
//! in the fence it claims, refused where its process shows it
//! stricter or it was seen stricter, and on ground no looser than it
//! stands on. What is refused here beside that: a session that says
//! the person wrote in it inside a day, one strictly fenced, and one
//! whose fence this node can't read, each told nothing. Only the
//! declared unit's asking is taken, only off this machine, and only
//! to a machine made for agents; every other ask is answered as it
//! was.

use serde_json::Value;

use super::super::asked_carry::{AskedBy, OnWay, reason};
use super::super::carried::order_stands::{self, Why};
use super::super::carried::together::{Going, Partly, carries, told_as};
use super::super::weighed::Owing;
use super::super::{ForWhom, Shared, carries_whole};
use super::{Turns, refusals};
use crate::carry::{Standing, easing};
use crate::declared::Kind;
use crate::record::Session;
use crate::share::exchange::Places;
use crate::store::Store;
use crate::wire::{Reply, Response};

/// How long since the person wrote in a session it stays where they
/// work, whatever program asks its carry.
const WRITTEN_IN: jiff::SignedDuration = jiff::SignedDuration::from_hours(24);

/// Whether `target`, standing on `here` by `address`, says no time
/// the person wrote in it: false where it says one more than
/// [`WRITTEN_IN`] before `now`. A session says when in its presence
/// (`spoken_at`), its own word.
///
/// # Errors
///
/// Where it says a time inside [`WRITTEN_IN`], and where what it
/// says reads as no time up to `now`, since whether that was inside
/// it can't be told.
fn says_none_written(
    target: &Session,
    (address, here): (&str, &str),
    now: jiff::Timestamp,
) -> Result<bool, String> {
    let said = match target.presence.get("spoken_at") {
        None | Some(Value::Null) => return Ok(true),
        Some(said) => said.as_str(),
    };
    let at = said.and_then(|said| said.parse::<jiff::Timestamp>().ok());
    let Some(at) = at.filter(|at| *at <= now) else {
        return Err(format!(
            "{address} says when the person wrote in it in words that read as no time up \
             to now, so whether that was inside a day can't be told and it stays on {here}"
        ));
    };
    if now.duration_since(at) < WRITTEN_IN {
        return Err(format!(
            "{address} says the person wrote in it at {at}, inside a day, so it stays on \
             {here}: no program's asking carries a session off {here} that says so"
        ));
    }
    Ok(false)
}

impl<S: Store> Shared<S> {
    /// Whether the carry of `quest` to `to` that a program in `unit`
    /// asks is one off this machine that this node makes itself:
    /// `unit` is the one this machine declares its sessions leave by,
    /// letter for letter, the quest's sessions among `sessions` run
    /// here, and `to` is another machine, made for agents
    /// ([`crate::made::Book::agent_machines`]).
    pub(super) fn leaves_by(
        &self,
        unit: &str,
        sessions: &[Session],
        quest: &str,
        to: &str,
    ) -> bool {
        let declared = crate::declared::kept(&self.declared);
        let by = declared.as_ref().and_then(|said| said.leaves_by.as_deref());
        by == Some(unit)
            && to != self.machine
            && crate::carry::runs_on(sessions, quest).is_ok_and(|from| from == self.machine)
            && self.book.agent_machines().contains(to)
    }

    /// Carries every session of `quest` standing here to `to`, for
    /// the declared unit `unit` and its reason `why`: each told, kept
    /// and carried on by this node under its own name, or refused
    /// with none told anything. Answers each session as handed to
    /// this node, as a worker machine's node answers
    /// ([`Self::carry_asked`]). The quest holds a turn of the pair
    /// this machine and `to` are, as one carried between two worker
    /// machines does ([`Turns::take`]): taken before anything is
    /// judged, let go at a refusal, and held otherwise until the
    /// session is seen where it went or again here, or says it
    /// refused ([`Self::turn_until_seen`]). The log says each ask
    /// and how it ended, a refusal once for the same words. An
    /// asking that says how long its order stands, or takes one
    /// back, is taken as a worker machine's node takes it
    /// ([`order_stands`]); a taking back holds no turn.
    pub(super) async fn carry_off_here(
        &self,
        (unit, why, standing): (&str, &str, Standing),
        (quest, to): (&str, &str),
        sessions: &[Session],
    ) -> Reply {
        let here = self.machine.as_str();
        if standing.withdrawn {
            return self.order_taken_back((quest, to), (here, unit)).await;
        }
        let whole = reason(unit, here, why)?;
        let until = order_stands::until(standing, jiff::Timestamp::now());
        let asks = format!(
            "{} asks a carry of {} off {here} to {}",
            unit.escape_debug(),
            quest.escape_debug(),
            to.escape_debug()
        );
        let unmade = |why: &String| {
            self.says_once(&format!("{asks}, which isn't made: {}", why.escape_debug()));
        };
        let pair = Turns::pair(here, to);
        let taking = self.turns.take(&pair, quest).inspect_err(unmade)?;
        let before = refusals(sessions, (quest, here, to));
        match self
            .leaves_asked((quest, to), (unit, (&whole, until)))
            .await
        {
            Ok(addresses) => {
                said!(
                    "{} the carry of {} off {here} to {} that {} asks, and this node {}",
                    told_as(&addresses),
                    quest.escape_debug(),
                    to.escape_debug(),
                    unit.escape_debug(),
                    carries(&addresses)
                );
                self.turn_until_seen(pair, taking, (quest, here, to), before);
                let mut answer = serde_json::json!({
                    "step": "handed", "state": "done", "machine": to,
                    "sessions": [], "handed": addresses,
                });
                if let Some(until) = until {
                    answer[order_stands::UNTIL] = order_stands::said(until).into();
                }
                Ok(Response::Carried(answer))
            }
            // Some were told before one was not: those go, so the
            // turn is held for them as for a carry made whole.
            Err(Partly { told: 1.., why }) => {
                self.turn_until_seen(pair, taking, (quest, here, to), before);
                unmade(&why);
                Err(why)
            }
            Err(Partly { why, .. }) => {
                self.turns.let_go(&pair, taking);
                unmade(&why);
                Err(why)
            }
        }
    }

    /// [`Self::leaves_judged`], and again once the machine it goes
    /// to was asked what the first judging owed it
    /// ([`Self::asks_first`]).
    async fn leaves_asked(
        &self,
        quest_to: (&str, &str),
        unit_why: (&str, Why<'_>),
    ) -> Result<Vec<String>, Partly> {
        let mut first = Owing::default();
        let came = self.leaves_judged(quest_to, unit_why, &mut first).await;
        let asked = self.asks_first(&mut first).await;
        if !asked.map_err(|why| Partly { told: 0, why })? {
            return came;
        }
        self.leaves_judged(quest_to, unit_why, &mut first).await
    }

    /// Tells every session of `quest` standing here the carry to
    /// `to` that `unit` asks for `why`, the reason whole, and carries
    /// them on together; answers the address each goes by. Judged
    /// once from its beginning under the lock carries are made under,
    /// and each thing refused is refused for them all, before any is
    /// told: a quest with no session here, and a session held here
    /// in another quest ([`Self::quests_all_here`]); while the
    /// person's stop of agents' starts stands, since the start that
    /// carries it on is this node's as an agent
    /// ([`Self::own_starts_as_an_agent`]); a session the person
    /// wrote in inside a day ([`says_none_written`]); one strictly
    /// fenced, or whose fence can't be read
    /// ([`Self::runs_no_stricter_than_fenced`]); one a carry of is on
    /// its way ([`Self::none_on_way`]); a quest a person took back
    /// from `to` here, a machine that holds its most sessions and a
    /// session that ran here again after its most failed carries
    /// this hour ([`Self::lands_and_is_paced`]); and ground it
    /// couldn't land on ([`Self::told_and_carried_on`]). The log
    /// says, once for a session, that one carried said no time the
    /// person wrote in it.
    async fn leaves_judged(
        &self,
        (quest, to): (&str, &str),
        (unit, why): (&str, Why<'_>),
        first: &mut Owing,
    ) -> Result<Vec<String>, Partly> {
        let none = |why: String| Partly { told: 0, why };
        let here = self.machine.as_str();
        let _carrying = self.carrying.lock().await;
        let sessions = self.lock().state.sessions();
        let (all, shares, recorded) = self.quests_all_here(&sessions, quest).map_err(none)?;
        let (mut going, mut said_none) = (Vec::new(), Vec::new());
        for (target, address) in all {
            let judged = self
                .leaves_as_judged(target, &address, (&shares, quest, to))
                .await;
            if judged.map_err(none)? {
                said_none.push(address.clone());
            }
            going.push(Going {
                target,
                address,
                started: None,
            });
        }
        let ids: Vec<&str> = going.iter().map(|one| easing::id(one.target)).collect();
        let whole = carries_whole(recorded, (quest, &ids, here), &sessions);
        let came = self
            .told_and_carried_on(
                &going,
                (quest, to),
                (shares, whole),
                (
                    AskedBy::Unit {
                        machine: here,
                        unit,
                    },
                    why,
                ),
                first,
            )
            .await;
        let told = match &came {
            Ok(()) => going.len(),
            Err(partly) => partly.told,
        };
        for one in going.iter().take(told) {
            if said_none.contains(&one.address) {
                self.says_once(&format!(
                    "{} says no time the person wrote in it, so none inside a day, and is \
                     carried off {here} at {}'s asking",
                    one.address,
                    unit.escape_debug()
                ));
            }
        }
        came.map(|()| going.into_iter().map(|one| one.address).collect())
    }

    /// Judges whether `target`, a session of `quest` standing here by
    /// `address`, may leave for `to` at a unit's asking, before any
    /// session is told, as [`Self::leaves_judged`] says; answers
    /// whether it says no time the person wrote in it.
    async fn leaves_as_judged(
        &self,
        target: &Session,
        address: &str,
        (shares, quest, to): (&Places, &str, &str),
    ) -> Result<bool, String> {
        let here = self.machine.as_str();
        self.own_starts_as_an_agent(address)?;
        let said_none = says_none_written(target, (address, here), jiff::Timestamp::now())?;
        self.runs_no_stricter_than_fenced(target, address).await?;
        let id = easing::id(target);
        self.none_on_way(id, address).map_err(OnWay::said)?;
        self.lands_and_is_paced(shares, (quest, to), (id, address))?;
        Ok(said_none)
    }

    /// Refuses the carry off this machine of `target`, standing here
    /// by `address`, where its presence says no fence this build
    /// reads, and where the fence it is judged to run in
    /// ([`Self::fence_carried_in`]) is the strict one: claimed,
    /// shown by its process or seen of it before. An orchestrator's
    /// order carries a strict session within one system; a program's
    /// asking carries none off the machine a person works at.
    async fn runs_no_stricter_than_fenced(
        &self,
        target: &Session,
        address: &str,
    ) -> Result<(), String> {
        let here = &self.machine;
        let claimed = target.presence.get("fence").cloned();
        if claimed.is_none_or(|kind| serde_json::from_value::<Kind>(kind).is_err()) {
            return Err(format!(
                "{address} says no fence this node reads, so the fence it runs in can't be \
                 told and it stays on {here}"
            ));
        }
        let for_whom = ForWhom::AnAgent(Some(Kind::Fence));
        let (ran, _) = self.fence_carried_in(target, for_whom, address).await?;
        if ran == Some(Kind::Strict) {
            return Err(format!(
                "{address} runs {}, and no program's asking carries a {} session off \
                 {here}, so it stays",
                Kind::Strict,
                Kind::Strict
            ));
        }
        Ok(())
    }
}
