//! A carry an orchestrator orders, or a session asks of itself:
//! judged once from its beginning and put into the inbox of the
//! session it carries.

use std::sync::Arc;

use super::super::weighed::Owing;
use super::super::{
    ForWhom, Shared, TOLD_KEPT_FOR, ToldCarry, Vouched, asks_in, carried_with, carries_whole,
    ordered_kept, plain_quest, told_with,
};
use super::paced;
use crate::carry::{easing, ordered};
use crate::record::Session;
use crate::share::exchange::Places;
use crate::steer::Steer;
use crate::store::Store;
use crate::wire::{By, Reply, Response};

impl<S: Store> Shared<S> {
    /// Where the node shares quests, those it shares into and how the
    /// command asking now is judged, for the node's own asks carrying a
    /// carry on once the command has ended: judged now, while it runs.
    pub(in crate::node) async fn vouched_on(
        &self,
    ) -> Result<Option<(Arc<Places>, Vouched)>, String> {
        let Some(shares) = self.shares.clone() else {
            return Ok(None);
        };
        let (by, _, charged) = self.judged_charging().await?;
        let unfenced = self.unfenced_asking(by, None).await;
        Ok(Some((
            shares,
            Vouched {
                by,
                charged,
                unfenced,
                sprouted_from: None,
            },
        )))
    }

    /// Whom this node carries on as the carry an orchestrator orders
    /// of `session`, going by `address`, and into which quests it
    /// shares ([`Self::vouched_on`]), where it carries the quest `whole`;
    /// none where it leaves the rest to the command that ordered it.
    /// An agent's order is refused first, either way, while the
    /// person's stop of agents' starts stands
    /// ([`Self::own_starts_as_an_agent`]): read at each judging, so
    /// a stop the person made while the room it goes to was asked is
    /// seen before its session is told. One left to its command is
    /// held to it too: the first of several a command orders is
    /// left so and carried on by this node with the last, and the
    /// start a command asks itself is an agent's, which the stop
    /// refuses once its session has ended. The command looks ahead
    /// at that start before it orders, which sees no stop made
    /// since, and a client that never looked is held by nothing
    /// else. An agent's order is then refused where the session ran
    /// here again after its most failed carries this hour
    /// ([`Self::came_back_its_most`]), as its own carry is: of the
    /// one it names, since those it names `with` were each asked so
    /// as they were ordered. Who asks is judged as the node would
    /// carry it on where it does, and now where it doesn't.
    async fn ordered_carried_on(
        &self,
        whole: bool,
        (session, address): (&str, &str),
    ) -> Result<Option<(Arc<Places>, Vouched)>, String> {
        let on = if whole {
            self.vouched_on().await?
        } else {
            None
        };
        let by = match &on {
            Some((_, vouched)) => vouched.by,
            None => self.judged_charging().await?.0,
        };
        if matches!(by, By::Agent(_)) {
            self.own_starts_as_an_agent(address)?;
            self.came_back_its_most(paced::Asks::Order, (session, address))?;
        }
        Ok(on)
    }

    /// The fence the agent whose command asks a carry now asks in
    /// ([`asks_in`]): as `vouched` judged it where the node carries the
    /// carry on, so the look and the start that follows rest on one
    /// reading of the asker, and judged now otherwise.
    async fn asks_a_carry_in(
        &self,
        vouched: Option<&Vouched>,
    ) -> Result<Option<crate::declared::Kind>, String> {
        if let Some(vouched) = vouched {
            return Ok(asks_in(vouched.by, vouched.unfenced.is_some()));
        }
        let (by, ..) = self.judged_charging().await?;
        Ok(asks_in(by, self.unfenced_asking(by, None).await.is_some()))
    }

    /// Puts a carry an orchestrator orders into the inbox of the session
    /// going by `address`, once the node has proved from its own record
    /// that the session asking orchestrates that session's quest: the
    /// asker found by its process, the chain by what each orchestrator
    /// told it (`carry::chain`), checked against the quests it serves
    /// (`carry::ordered`). The steer then names the orchestrator as who it
    /// is `by` and `from`, whatever the client said, so it never reads as
    /// the person's, and the carry is kept before it is delivered. It is
    /// proved only where both sessions run, so a session on another
    /// machine is refused.
    pub(in crate::node) async fn ordered_carry(
        &self,
        address: &str,
        said: &serde_json::Value,
    ) -> Reply {
        let mut first = Owing::default();
        let came = self.ordered_carry_judged(address, said, &mut first).await;
        if !self.asks_first(&mut first).await? {
            return came;
        }
        self.ordered_carry_judged(address, said, &mut first).await
    }

    /// [`Self::ordered_carry`], judged once from its beginning under
    /// the lock carries are made under, and made where nothing is
    /// owed the room it goes to: `first` says what is, and what that
    /// room said yes to ([`Self::let_first`]). An agent's order is
    /// refused first while the person's stop of agents' starts
    /// stands ([`Self::ordered_carried_on`]).
    async fn ordered_carry_judged(
        &self,
        address: &str,
        said: &serde_json::Value,
        first: &mut Owing,
    ) -> Reply {
        let address = Steer::new(address, said)?.address;
        let with = carried_with(said)?;
        if with.contains(&address) {
            return Err(format!("{address} isn't carried with itself"));
        }
        let mut carrying = self.carrying.lock().await;
        let sessions = self.lock().state.sessions();
        let target = self.alone_here(&sessions, &address)?;
        let asker = self.asking_session().await?;
        let session = easing::id(target);
        let asking = ordered::Known {
            session: &asker,
            address: self.address_of(&sessions, &asker),
        };
        let carried = ordered::Known {
            session,
            address: &address,
        };
        let order = self.ordered_by(asking, carried, &sessions).await?;
        let said_of = |field: &str| {
            said.get(field)
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        let to = said_of("to");
        let now = jiff::Timestamp::now();
        carrying.retain(|told| now.duration_since(told.began) < TOLD_KEPT_FOR);
        // Those it names `with`, each told this carry before it, go on
        // with it, so a carry of several is carried on as one.
        let together = told_with(&carrying, &with, (&order.quest, &order.by, &to));
        let mut carried: Vec<Session> = together
            .iter()
            .flatten()
            .map(|told| told.session.clone())
            .collect();
        carried.push(target.clone());
        let ids: Vec<String> = carried
            .iter()
            .map(|one| easing::id(one).to_owned())
            .collect();
        let whole = {
            let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
            carries_whole(true, (&order.quest, &ids, &self.machine), &sessions)
        };
        // The quests' record holds them in their quest alone, as the
        // order was proved by, so where no other of the quest's sessions
        // stands here the node carries the rest on itself, the quest's
        // own trees with it, as it does a session's carry of itself: the
        // command that asked then may end, as a timeout ends it, without
        // leaving the quest carried into the handover and started
        // nowhere. One of several told goes on as before, the command
        // carrying the rest, unless the last names the others `with`,
        // since only the command knows which of them it told.
        let carrying_on = self.ordered_carried_on(whole, (session, &address)).await?;
        let extra = ordered_kept(&asker, &order);
        // Before it is told, so a refusal it writes at once is read as
        // this carry's, not passed over as an earlier one's.
        let began = jiff::Timestamp::now();
        let vouched = carrying_on.as_ref().map(|(_, vouched)| vouched);
        let for_whom = ForWhom::AnAgent(self.asks_a_carry_in(vouched).await?);
        let by = (order.by.as_str(), for_whom);
        self.carry_from_here(target, (&address, said), by, extra, first)
            .await?;
        let carries_on = carrying_on.is_some();
        let carries_with = carries_on && together.is_some();
        if carries_with {
            for told in carrying.iter_mut() {
                if told.quest == order.quest && ids.iter().any(|id| id == easing::id(&told.session))
                {
                    told.carried_on = true;
                }
            }
        }
        carrying.push(ToldCarry {
            session: target.clone(),
            quest: order.quest.clone(),
            by: order.by.clone(),
            to: to.clone(),
            began,
            carried_on: carries_on,
        });
        if let Some((shares, vouched)) = carrying_on {
            // The earliest told, so a done file written before this one
            // was told is read as this carry's.
            let since = together
                .iter()
                .flatten()
                .map(|told| told.began)
                .min()
                .unwrap_or(began);
            let ordered = crate::carry::Ordered {
                by: order.by.clone(),
                why: said_of("why"),
            };
            self.carry_on(
                (carried, true, since),
                (order.quest.clone(), to, shares),
                (ordered, Some(asker)),
                vouched,
                None,
            );
        }
        Ok(Response::Steered {
            machine: self.machine.clone(),
            by: Some(order.by),
            carries_on,
            carries_with,
            surface: None,
        })
    }

    /// Puts a carry a session asks of itself into its own inbox, once the
    /// node has proved by its process that the session asking is the one
    /// going by `address`: never the person's carry, and never an
    /// orchestrator's, so it needs no quest's record. It goes as an
    /// ordered carry stamped with the session's own address as `by` and
    /// `from`, whatever the client said, so it arrives as carried by
    /// itself, and is kept before it is delivered, as an ordered one is.
    pub(in crate::node) async fn own_carry(
        &self,
        address: &str,
        said: &serde_json::Value,
    ) -> Reply {
        let mut first = Owing::default();
        let came = self.own_carry_judged(address, said, &mut first).await;
        if !self.asks_first(&mut first).await? {
            return came;
        }
        self.own_carry_judged(address, said, &mut first).await
    }

    /// [`Self::own_carry`], judged once from its beginning under the
    /// lock carries are made under, as [`Self::ordered_carry_judged`]
    /// is. On a machine that keeps a machine as having made it, one
    /// to a worker machine beside is held to what the worker socket
    /// holds a session's own carry to ([`Self::own_socket_judged`]):
    /// the word of the machine that made both, or this machine's
    /// own of a quest shown to be its realm's, with that machine
    /// asked first.
    async fn own_carry_judged(
        &self,
        address: &str,
        said: &serde_json::Value,
        first: &mut Owing,
    ) -> Reply {
        let mut body = said.as_object().cloned().unwrap_or_default();
        body.insert("act".to_owned(), ordered::ACT.into());
        let said = serde_json::Value::Object(body);
        let address = Steer::new(address, &said)?.address;
        let _carrying = self.carrying.lock().await;
        let sessions = self.lock().state.sessions();
        let target = self.alone_here(&sessions, &address)?;
        let asker = self.asking_session().await?;
        if easing::id(target) != asker {
            return Err(format!(
                "{} asks to carry {address}, and a session carries only itself",
                self.address_of(&sessions, &asker)
            ));
        }
        let carried = self.own_carrys_quest(target, &address)?;
        let to = said.get("to").and_then(serde_json::Value::as_str);
        let going = (to.unwrap_or_default(), carried.1.as_str());
        self.own_socket_judged(&carried.0, going, (&address, &asker), first)?;
        // Judged now, while it runs: by the time the node starts it
        // there, it and the command that asked have ended.
        let (by, _, charged) = self.judged_charging().await?;
        let unfenced = self.unfenced_asking(by, None).await;
        let vouched = Vouched {
            by,
            charged,
            unfenced,
            sprouted_from: None,
        };
        self.carry_its_own(
            (&sessions, target, None),
            (&address, &said),
            carried,
            (vouched, None),
            first,
        )
        .await?;
        Ok(Response::Steered {
            machine: self.machine.clone(),
            by: Some(address),
            carries_on: true,
            carries_with: false,
            surface: None,
        })
    }

    /// Where a session's carry of itself shares from, the quest that
    /// settles it, and whether the quests' record holds `target` in
    /// that quest, for `target` standing here by `address` in capitals.
    pub(in crate::node) fn own_carrys_quest(
        &self,
        target: &Session,
        address: &str,
    ) -> Result<(Arc<Places>, String, bool), String> {
        let asker = easing::id(target);
        let shares = self.shares_to_carry()?;
        // Its quest names what settles it: the record's where that holds
        // it, or else, where the record holds it in none or there is no
        // record, the one it says it runs, since it asks of itself and
        // settling touches only its own trees. A record that can't be
        // read refuses it, since it may hold it in another. Only a quest
        // the record holds it in is `recorded`, which alone may carry the
        // quest's own trees with it.
        let (quest, recorded) = match self.quests_holding(asker, address)? {
            Some(holding) if !holding.is_empty() => {
                (Self::the_quest(&holding, asker, address)?, true)
            }
            _ => (
                target
                    .quest
                    .clone()
                    .filter(|quest| plain_quest(quest))
                    .ok_or_else(|| {
                        format!(
                            "no open hypha holds {asker} in the harness's list of hyphae, and it says \
                             none that is a plain name, so {address} isn't carried"
                        )
                    })?,
                false,
            ),
        };
        Ok((shares, quest, recorded))
    }
}
