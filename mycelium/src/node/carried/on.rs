//! A carry carried on in the background once it is ordered, and how
//! it is told to have ended.

use std::sync::Arc;

use super::super::weighed::Owing;
use super::super::{
    CARRIED_ON_WITHIN, CarryStarts, FailedHere, ForWhom, Shared, Vouched, answered, asks_in,
    carries_whole,
};
use super::{moved, paced};
use crate::carry::{ease, easing, through};
use crate::record::Session;
use crate::share::exchange::Places;
use crate::store::Store;
use crate::wire::{Answer, By, Taking};

impl<S: Store> Shared<S> {
    /// Refuses the carry of `session`, going by `address`, that
    /// `asks`, where that session ran here again after its most
    /// failed carries of an agent's begun this hour
    /// ([`paced::Returns::again`]), saying when to ask again and who
    /// is told ([`paced::refusal`]). A carry that fails with nothing
    /// started closes its session, and it comes back by a start of
    /// this node's that no limit on new work counts, or by its own
    /// holder with no start at all; until this was asked nothing
    /// bounded how often an agent could have that done to one
    /// session. A session's own carry asks it
    /// ([`Self::carry_its_own`]), and so does the carry a
    /// program on an agents' machine's maker asks of its session
    /// ([`Self::carry_asked`]), each of the one session it names;
    /// the look ahead of a carry said ordered asks it of every
    /// session that carry would bring
    /// ([`Self::none_came_back_its_most`]).
    /// The person's carry is asked nothing and noted
    /// by nothing. The node's own look to ease its machine is asked
    /// nothing either, holding a session whose carry failed by its
    /// own count, but a carry it made is noted as any agent's, since
    /// it asks as one.
    pub(in crate::node) fn came_back_its_most(
        &self,
        asks: paced::Asks,
        (session, address): (&str, &str),
    ) -> Result<(), String> {
        let now = jiff::Timestamp::now();
        match self.carry_returns.again(session, now) {
            Some(again) => Err(paced::refusal(asks, (&self.machine, address), again)),
            None => Ok(()),
        }
    }

    /// Refuses the look ahead of a carry said ordered that an agent
    /// asks ([`Self::would_take`]) where a session its starts would
    /// bring ran here again after its most failed carries
    /// this hour ([`paced::Returns::again`]), in the words its order
    /// is refused with ([`paced::refusal`]), or its own carry's
    /// where the asker's start counts toward that session. Of
    /// several such it names the one whose wait ends last, so an
    /// asker told a minute asks at it and is let for every one;
    /// of those whose waits end at one minute, the one whose id
    /// sorts last. A command orders a quest's sessions one after
    /// another, each asked the count as it was ordered, so until the look asked it
    /// too, one at its count ordered after one below its own left
    /// those before it told and carried without it. The look is
    /// asked before any session is told, so the order is then told
    /// to none. Each order is still asked as it is made: a failed
    /// carry noted between the look and an order is seen by that
    /// order alone. The person's look is asked nothing, as the
    /// person's carry is, and who asks is judged only where a
    /// session is at its count. A look said `told`
    /// ([`Taking::told`]) is asked nothing either: its asker
    /// says it told each session the look names, and an agent's
    /// tell is asked the count as it is made. The node checks that
    /// word against nothing: a look starts nothing, so an asker
    /// that says it of sessions it never told is asked no count by
    /// the look and still held by each order it makes.
    pub(in crate::node) async fn none_came_back_its_most(
        &self,
        asked: &Taking,
    ) -> Result<(), String> {
        if !asked.ordered || asked.told {
            return Ok(());
        }
        let now = jiff::Timestamp::now();
        let last = (asked.starts.iter())
            .filter_map(|one| crate::carry::arrives(&one.command))
            .filter_map(|arrives| {
                let again = self.carry_returns.again(arrives.session, now)?;
                Some((again, arrives.session))
            })
            .max();
        let Some((again, session)) = last else {
            return Ok(());
        };
        let (by, _, charged) = self.judged_charging().await?;
        if !matches!(by, By::Agent(_)) {
            return Ok(());
        }
        let asks = if charged.as_deref() == Some(session) {
            paced::Asks::Own
        } else {
            paced::Asks::Order
        };
        let sessions = self.lock().state.sessions();
        let address = self.address_of(&sessions, session);
        Err(paced::refusal(asks, (&self.machine, address), again))
    }

    /// Tells `target`, one of `sessions` standing here by `address` in
    /// capitals, the carry of itself that `said` asks, and carries it
    /// on as `vouched`, who asked as the node judged it while it ran:
    /// for the quest and from the shares [`Self::own_carrys_quest`]
    /// read. It is kept as carried by itself before it is told, as an
    /// ordered one is. What `going` holds is let go once the carry
    /// has ended. `kind` is the fence this node said it started the
    /// hold of an agents' machine's session in, where its worker socket
    /// proved the session by that hold ([`ForWhom::AHold`]), and none for a
    /// session that asks on the node's own socket. Its caller holds the
    /// lock carries are made under, so where the machine it goes to is yet
    /// to be asked this refuses and `first` says so ([`Self::let_first`]).
    /// Vouched as an agent it is refused first while the person's stop of
    /// agents' starts stands ([`Self::own_starts_as_an_agent`]), at each
    /// judging, so a stop made while its machine was asked is seen before
    /// it is told, and then where it ran here again after its most failed
    /// carries this hour ([`Self::came_back_its_most`]).
    pub(in crate::node) async fn carry_its_own(
        &self,
        (sessions, target, kind): (&[Session], &Session, Option<crate::declared::Kind>),
        (address, said): (&str, &serde_json::Value),
        (shares, quest, recorded): (Arc<Places>, String, bool),
        (vouched, going): (Vouched, Option<Box<dyn Send>>),
        first: &mut Owing,
    ) -> Result<(), String> {
        let asker = easing::id(target);
        if matches!(vouched.by, By::Agent(_)) {
            self.own_starts_as_an_agent(address)?;
            self.came_back_its_most(paced::Asks::Own, (asker, address))?;
        }
        let extra = serde_json::json!({ "asker": asker, "quest": quest, "itself": true });
        // Before it is told, so a refusal it writes at once is read as
        // this carry's, not passed over as an earlier one's.
        let began = jiff::Timestamp::now();
        let asks = asks_in(vouched.by, vouched.unfenced.is_some());
        let for_whom = match kind {
            Some(started) => ForWhom::AHold(asks, started),
            None => ForWhom::AnAgent(asks),
        };
        self.carry_from_here(target, (address, said), (address, for_whom), extra, first)
            .await?;
        let why = said
            .get("why")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let whole = carries_whole(recorded, (&quest, &[asker], &self.machine), sessions);
        let to = said
            .get("to")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let ordered = crate::carry::Ordered {
            by: address.to_owned(),
            why,
        };
        self.carry_on(
            (vec![target.clone()], whole, began),
            (quest, to, shares),
            ordered,
            vouched,
            going,
        );
        Ok(())
    }

    /// What a carry this node carries on asks its node, each on
    /// `runtime`, off the thread the carry blocks. Whether a start
    /// not seen to run still arrives is the other machine's node's to
    /// say, and its arrival that node's to end, each asked through
    /// this node's link. Whether that machine lands a session parked
    /// is `lands`, as the carry's start read it. Whether the rest of
    /// a hypha went with the pack this node laid is its own record's
    /// to say ([`Self::rest_went`]).
    fn arriving(&self, runtime: &tokio::runtime::Handle, lands: bool) -> crate::carry::Arriving {
        let (linked, within) = (self.clone(), runtime.clone());
        let (ending, during) = (self.clone(), runtime.clone());
        let (resting, rested) = (self.clone(), runtime.clone());
        crate::carry::Arriving {
            said: Box::new(move |to, session, held| {
                within.block_on(linked.arrival_said(to, session, held))
            }),
            end: Box::new(move |to, address, held| {
                during.block_on(ending.end_arrival(to, address, held))
            }),
            lands_parked: Box::new(move |_to| lands),
            rest_went: Box::new(move |quest| resting.rest_went(quest, &rested)),
        }
    }

    /// Carries on, in the background, the carry of `sessions` that
    /// `ordered` names, once told, as [`crate::carry::carry_told`] does,
    /// through this node answering as `vouched`, who asked as it judged
    /// them while they ran: a session's of itself, or an orchestrator's of
    /// a quest's only sessions here. Each line goes to the node's log, since
    /// no command waits for it. How it ended is told to `ordered.by`.
    /// What `going` holds is let go once the carry has ended and its
    /// orderer was told how.
    pub(in crate::node) fn carry_on(
        &self,
        (sessions, whole, began): (Vec<Session>, bool, jiff::Timestamp),
        (quest, to, places): (String, String, Arc<Places>),
        ordered: crate::carry::Ordered,
        vouched: Vouched,
        going: Option<Box<dyn Send>>,
    ) {
        let mut node = self.clone();
        node.client = None;
        node.client_started = None;
        node.vouched = Some(Arc::new(vouched));
        node.carry_starts = Some(Arc::new(CarryStarts::of_one_begun(began)));
        let (socket, here, stopped) =
            (self.node.clone(), self.machine.clone(), self.stopped.flag());
        let by = ordered.by.clone();
        let timings = self.timings.clone();
        let telling = self.clone();
        let runtime = tokio::runtime::Handle::current();
        // What a failed carry starts again here it asks as the carry's
        // own asks are answered: as who asked it.
        let (starting, again) = (node.clone(), runtime.clone());
        let guarded = self.guarded.word().clone();
        let standing = self.run.orders.of(&quest, began);
        // Read once, so the carry asks the shape its line of how long
        // each act took says it asked.
        let lands = self.lands_parked_on(&to);
        let arriving = node.arriving(&runtime, lands);
        let asking: through::Asking = Box::new(move |request| {
            if node.stopped.load(std::sync::atomic::Ordering::Relaxed) {
                return Err(format!("{}'s node stopped", node.machine));
            }
            match runtime.block_on(answered(&node, Ok(request.clone()))) {
                Answer::Ok(response) => Ok(response),
                Answer::Err(why) => Err(why),
                Answer::Refused(refused) => Err(refused.why),
            }
        });
        tokio::task::spawn_blocking(move || {
            let _going = going;
            let by_when = (ordered.by.as_str(), began);
            let mut moves = moved::Moves::of(&places, (&quest, &here, &to), &sessions, by_when)
                .landing_parked(lands);
            let mut hands =
                through::Through::new(socket, (*places).clone(), &quest, CARRIED_ON_WITHIN)
                    .filed_under(&here)
                    .asking(asking)
                    .arriving(arriving)
                    .guarding(guarded)
                    .stopping(stopped)
                    .since(began)
                    .standing(standing);
            let names = sessions
                .iter()
                .map(|one| one.address.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            let mut heard = crate::timings::Heard::default();
            let mut failed = None;
            // Each the node claimed is packed by a run it lays now,
            // and waited on below as one that packed itself is.
            let packed = (places.scratch.as_path(), whole, began);
            starting.packs_laid(&sessions, (&quest, &to), packed, &again);
            let carried = crate::carry::carry_told(
                &mut hands,
                (&quest, &here, &to),
                (&sessions, whole),
                &ordered,
                &mut |line| {
                    heard.hear(line);
                    moves.heard(line, || {
                        let now = jiff::Timestamp::now();
                        let took = now.duration_since(began).unsigned_abs();
                        let carry = (crate::timings::Act::Carry, quest.as_str());
                        (heard.clone()).record(carry, (&here, Some(&to)), (now, took))
                    });
                    let last = crate::carry::failed_at(line);
                    // Where its failure arose is kept as the line
                    // says it, in its own word, never from its prose.
                    if let (Some(_), Some(starts)) = (&last, &starting.carry_starts) {
                        starts.failed_arose(crate::carry::Arose::said(line));
                    }
                    failed = last.or(failed.take());
                    said!("{names} carried by {by}: {line}");
                },
            );
            if carried.is_err() {
                said!("{names} carried by {by} to {to} failed");
            }
            // The carry is over, so what it held of the handover is
            // let go: where it failed, the node may hold each done file
            // as it brings its session back.
            drop(hands);
            if carried.is_ok() {
                again.block_on(starting.packs_ended(&sessions, began));
            }
            let ended = carried.as_ref().map_err(|_| failed.as_ref());
            again.block_on(starting.carried_on_ended(
                &telling,
                &sessions,
                (&quest, &to),
                &by,
                began,
                ended,
            ));
            // Timed from when it was told, as the command that told it
            // keeps none of a carry it handed here; on this blocking
            // task, never the node's own thread.
            let now = jiff::Timestamp::now();
            let took = now.duration_since(began).unsigned_abs();
            let carry = (crate::timings::Act::Carry, quest.as_str());
            moves.ended(
                &timings,
                heard.record(carry, (&here, Some(&to)), (now, took)),
            );
            // Its line is kept, so what it took is told now, with the
            // carry it tells of, and waits on no look of the minute.
            telling.tell_carries();
        });
    }

    /// Tells how the carry of `sessions` to `to`, of `quest`, which this
    /// node carried on from `began`, `ended`, to `by`, who ordered it,
    /// as `telling` tells; where it failed, after doing here what
    /// [`Self::carry_failed`] does, and saying what that came to. Its
    /// orderer hears how it ended from this node, since the command
    /// that told it is long done and no session reads this log; one
    /// carried itself knows it arrived, and one started again here was
    /// asked to go on, once, and is told nothing more. Where it failed
    /// and a session it carried doesn't run here again, the cell that
    /// started that session hears too ([`Self::tell_starters`]),
    /// unless it was told as one of those; and once those are told,
    /// the record keeps that they were ([`Self::keep_failed_told`]), so
    /// a node started again tells only of a failure a stop left untold
    /// ([`Self::tell_failed_untold`]). Last, where the carry's own
    /// wait heard that an arrival began no session where it went,
    /// that machine is asked after the carry at once, as `telling`
    /// asks ([`Self::ask_unbegun_arisen`]). What it keeps
    /// and writes, it reads and writes as it stands, waiting on no
    /// other task: the carry runs it on its own blocking task.
    pub(in crate::node) async fn carried_on_ended(
        &self,
        telling: &Self,
        sessions: &[Session],
        (quest, to): (&str, &str),
        by: &str,
        began: jiff::Timestamp,
        ended: Result<&crate::carry::Carried, Option<&(String, String)>>,
    ) {
        let here_again = match ended {
            Ok(_) => FailedHere::default(),
            Err(failed) => Box::pin(self.carry_failed(sessions, (quest, to), began, failed)).await,
        };
        let names = sessions
            .iter()
            .map(|one| one.address.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        // A carry this node made to ease itself was ordered by no
        // session, and its own name is no address to tell: both are
        // the one word a node's carry is kept by, compared as written.
        // Telling it would only say in the log that it can't be told.
        // Nor did a session order the person's own carry of a room's
        // seat ([`Self::carries_beside`]): the word it is kept by is
        // no cell's, and until 9 December 2026 nothing was carried on
        // by it.
        let itself = ease::by(&self.machine);
        let ordered_by =
            std::iter::once(by).filter(|by| *by != itself && *by != crate::carry::BY_THE_PERSON);
        for address in ordered_by {
            let among = sessions
                .iter()
                .any(|one| one.address.eq_ignore_ascii_case(address));
            let ended = match ended {
                Ok(carried) if !among => Some(Ok(carried)),
                Ok(_) => None,
                Err(_) if here_again.told(address) => None,
                Err(failed) => Some(Err(failed)),
            };
            if let Some(ended) = ended {
                let carry = self.told_of((quest, names.as_str(), to));
                let mut told = crate::carry::ended_said(carry, ended);
                told.push_str(&here_again.said(&self.machine, to));
                telling.tell_carried(address, told);
            }
        }
        if let Err(failed) = ended {
            telling.tell_starters((quest, to), by, (failed, &here_again));
            // Whoever answers for it has been told, or nobody does: a
            // node started again says nothing more of it, but of one
            // the person's stop held closed here.
            self.keep_failed_told(&here_again.kept);
            self.keep_held(&here_again.kept, &here_again);
            let step = failed.map(|(step, _)| step.as_str());
            let arose = (self.carry_starts.as_ref()).and_then(|starts| starts.arose(false));
            telling.ask_unbegun_arisen(&here_again.kept, step, arose);
        }
    }
}
