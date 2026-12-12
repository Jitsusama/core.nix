//! A carry carried on in the background once it is ordered, and how
//! it is told to have ended.

use std::sync::Arc;

use super::super::weighed::Owing;
use super::super::{
    CARRIED_ON_WITHIN, CarryStarts, FailedHere, ForWhom, Shared, ToldCarry, Vouched, answered,
    asks_in, carries_whole,
};
use super::paced;
use crate::carry::{ease, easing, through};
use crate::record::Session;
use crate::share::exchange::Places;
use crate::store::Store;
use crate::wire::{Answer, By, Taking};

/// Whether this node told `session` a carry, among those it keeps
/// as `told`, that began after `noted`, the newest failed carry it
/// noted the session ran here again after: so no return it noted of
/// that session is of that carry. A carry of several is carried on
/// as one and noted, where it fails, from the earliest telling of
/// it, so the carry is taken to begin at the earliest telling kept
/// of the same quest, ordered by the same cell, to the same machine,
/// as any telling of the session.
fn told_since_noted(told: &[ToldCarry], session: &str, noted: Option<jiff::Timestamp>) -> bool {
    let its = |carry: &&ToldCarry| {
        (told.iter()).any(|one| {
            easing::id(&one.session) == session
                && (one.quest == carry.quest && one.by == carry.by && one.to == carry.to)
        })
    };
    let began = told.iter().filter(its).map(|one| one.began).min();
    began.is_some_and(|began| Some(began) > noted)
}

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
    /// ([`Self::carry_its_own`]), an agent's order of one does
    /// ([`Self::ordered_carried_on`]), and so does the carry a
    /// program on a room's maker asks of its seat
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
            Some(again) => Err(paced::refusal(asks, address, again)),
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
    /// another, each asked the count as it is ordered
    /// ([`Self::ordered_carried_on`]), so until the look asked it
    /// too, one at its count ordered after one below its own left
    /// those before it told and carried without it. The look is
    /// asked before any session is told, so the order is then told
    /// to none. Each order is still asked as it is made: a failed
    /// carry noted between the look and an order is seen by that
    /// order alone. The person's look is asked nothing, as the
    /// person's carry is, and who asks is judged only where a
    /// session is at its count: where that judging fails, the look
    /// is refused in the judging's words.
    ///
    /// A session this node told a carry that no return noted of it
    /// is of ([`told_since_noted`]) is passed over: its order was
    /// asked the count and let, and a command whose later order is
    /// refused looks again at those it told, which a return noted
    /// since, of a carry begun before, would otherwise refuse as
    /// though they were yet to be ordered. Only the look passes one
    /// over. An order is asked the count as it was
    /// ([`Self::came_back_its_most`]), so a new order of that
    /// session waits, and no agent gains a carry by this.
    ///
    /// The node's record of whom it told is read under its lock,
    /// which an order holds while it is judged and told. The look
    /// holds no other lock as it asks for it, takes it only where a
    /// session is at its count, so a look of sessions below theirs
    /// waits on no order, and awaits nothing while it holds it.
    pub(in crate::node) async fn none_came_back_its_most(
        &self,
        asked: &Taking,
    ) -> Result<(), String> {
        if !asked.ordered {
            return Ok(());
        }
        let now = jiff::Timestamp::now();
        let waits: Vec<_> = (asked.starts.iter())
            .filter_map(|one| crate::carry::arrives(&one.command))
            .filter_map(|arrives| {
                let again = self.carry_returns.again(arrives.session, now)?;
                Some((again, arrives.session))
            })
            .collect();
        if waits.is_empty() {
            return Ok(());
        }
        let last = {
            let told = self.carrying.lock().await;
            let noted = |session: &str| self.carry_returns.newest(session);
            (waits.into_iter())
                .filter(|(_, session)| !told_since_noted(&told, session, noted(session)))
                .max()
        };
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
        Err(paced::refusal(asks, address, again))
    }

    /// Tells `target`, one of `sessions` standing here by `address` in
    /// capitals, the carry of itself that `said` asks, and carries it
    /// on as `vouched`, who asked as the node judged it while it ran:
    /// for the quest and from the shares [`Self::own_carrys_quest`]
    /// read. It is kept as carried by itself before it is told, as an
    /// ordered one is. What `going` holds is let go once the carry
    /// has ended. `seated` is the fence this node said it started the
    /// hold of a room's seat in, where its worker socket proved the
    /// seat by that hold ([`ForWhom::ASeat`]), and none for a session
    /// that asks on the node's own socket. Its caller holds the lock
    /// carries are made under, so where the room it goes to is yet
    /// to be asked this refuses and `first` says so
    /// ([`Self::let_first`]). Vouched as an agent it is refused
    /// first while the person's stop of agents' starts stands
    /// ([`Self::own_starts_as_an_agent`]), at each judging, so a
    /// stop made while its room was asked is seen before it is told,
    /// and then where it ran here again after its most failed carries
    /// this hour ([`Self::came_back_its_most`]).
    pub(in crate::node) async fn carry_its_own(
        &self,
        (sessions, target, seated): (&[Session], &Session, Option<crate::declared::Kind>),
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
        let for_whom = match seated {
            Some(started) => ForWhom::ASeat(asks, started),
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
            (ordered, None),
            vouched,
            going,
        );
        Ok(())
    }

    /// Carries on, in the background, the carry of `sessions` that
    /// `ordered` names, once told, as [`crate::carry::carry_told`] does,
    /// through this node answering as `vouched`, who asked as it judged
    /// them while they ran: a session's of itself, or an orchestrator's of
    /// a quest's only sessions here. Each line goes to the node's log, since
    /// no command waits for it. How it ended is told to `ordered.by` and,
    /// where `asker`, the session that asked, goes by another address as
    /// it is told that the node may speak at ([`Self::asked_as`]), to
    /// that one too: an order is proved by the address its orchestration
    /// was claimed by, which the session asking may have left since, and
    /// a finding sent there alone is read by whoever stands there now,
    /// or nobody. It is read as the carry ends, hours after the order it
    /// may be, so a session renamed while it was carried on is told
    /// where it listens then. What `going` holds is let go once the
    /// carry has ended and its orderer was told how.
    pub(in crate::node) fn carry_on(
        &self,
        (sessions, whole, began): (Vec<Session>, bool, jiff::Timestamp),
        (quest, to, places): (String, String, Arc<Places>),
        (ordered, asker): (crate::carry::Ordered, Option<String>),
        vouched: Vouched,
        going: Option<Box<dyn Send>>,
    ) {
        let mut node = self.clone();
        node.client = None;
        node.client_started = None;
        node.vouched = Some(Arc::new(vouched));
        node.carry_starts = Some(Arc::new(CarryStarts::of_one_begun(began)));
        let (socket, here, stopped) = (
            self.node.clone(),
            self.machine.clone(),
            self.stopped.clone(),
        );
        let by = ordered.by.clone();
        let timings = self.timings.clone();
        let telling = self.clone();
        let runtime = tokio::runtime::Handle::current();
        // What a failed carry starts again here it asks as the carry's
        // own asks are answered: as who asked it.
        let (starting, again) = (node.clone(), runtime.clone());
        let guarded = (*self.guarded).clone();
        let asking: through::Asking = Box::new(move |request| {
            if node.stopped.load(std::sync::atomic::Ordering::Relaxed) {
                return Err("this machine's node stopped".to_owned());
            }
            match runtime.block_on(answered(&node, Ok(request.clone()))) {
                Answer::Ok(response) => Ok(response),
                Answer::Err(why) => Err(why),
                Answer::Refused(refused) => Err(refused.why),
            }
        });
        tokio::task::spawn_blocking(move || {
            let _going = going;
            let mut hands =
                through::Through::new(socket, (*places).clone(), &quest, CARRIED_ON_WITHIN)
                    .asking(asking)
                    .guarding(guarded)
                    .stopping(stopped)
                    .since(began);
            let names = sessions
                .iter()
                .map(|one| one.address.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            let mut heard = crate::timings::Heard::default();
            let mut failed = None;
            let carried = crate::carry::carry_told(
                &mut hands,
                (&quest, &here, &to),
                (&sessions, whole),
                &ordered,
                &mut |line| {
                    heard.hear(line);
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
            let ended = carried.as_ref().map_err(|_| failed.as_ref());
            again.block_on(starting.carried_on_ended(
                &telling,
                &sessions,
                (&quest, &to),
                (&by, asker.as_deref()),
                began,
                ended,
            ));
            // Timed from when it was told, as the command that told it
            // keeps none of a carry it handed here; on this blocking
            // task, never the node's own thread.
            let now = jiff::Timestamp::now();
            let took = now.duration_since(began).unsigned_abs();
            timings.keep_today(&heard.record(
                (crate::timings::Act::Carry, &quest),
                (&here, Some(&to)),
                (now, took),
            ));
        });
    }

    /// Tells how the carry of `sessions` to `to`, of `quest`, which this
    /// node carried on from `began`, `ended`, to `by`, who ordered it,
    /// and to the address `asker`, the session that asked, goes by now
    /// where the node may speak there ([`Self::asked_as`]), as `telling`
    /// tells; where it failed, after doing here what
    /// [`Self::carry_failed`] does, and saying what that came to. Its
    /// orderer hears how it ended from this node, since the command
    /// that told it is long done and no session reads this log; one
    /// carried itself knows it arrived, and one started again here was
    /// asked to go on, once, and is told nothing more. Where it failed
    /// and a session it carried doesn't run here again, the cell that
    /// orchestrates the quest hears too ([`Self::tell_orchestrator`]),
    /// unless it was told as one of those, and so does the cell that
    /// started that session ([`Self::tell_starters`]); and once those
    /// are told,
    /// the record keeps that they were ([`Self::keep_failed_told`]), so
    /// a node started again tells only of a failure a stop left untold
    /// ([`Self::tell_failed_untold`]). What it keeps
    /// and writes, it reads and writes as it stands, waiting on no
    /// other task: the carry runs it on its own blocking task.
    pub(in crate::node) async fn carried_on_ended(
        &self,
        telling: &Self,
        sessions: &[Session],
        (quest, to): (&str, &str),
        (by, asker): (&str, Option<&str>),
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
        let asked_as = asker.and_then(|asker| telling.asked_as(asker, by));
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
        for address in ordered_by.chain(asked_as.as_deref()) {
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
                let mut told = crate::carry::ended_said((quest, &names, to), ended);
                told.push_str(&here_again.said(&self.machine, to));
                telling.tell_carried(address, told);
            }
        }
        if let Err(failed) = ended {
            let told = [Some(by), asked_as.as_deref()];
            let carry = (quest, names.as_str(), to);
            telling.tell_orchestrator(sessions, carry, told, (failed, &here_again));
            telling.tell_starters((quest, to), told, (failed, &here_again));
            // Whoever answers for it has been told, or nobody does: a
            // node started again says nothing more of it, but of one
            // the person's stop held closed here.
            self.keep_failed_told(&here_again.kept);
            self.keep_held(&here_again.kept, &here_again);
        }
    }
}
