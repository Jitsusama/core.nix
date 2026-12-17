//! A carry a session asks of itself: judged once from its
//! beginning and put into the inbox of the session it carries.
//! And the order of another's carry, which is refused.

use std::sync::Arc;

use super::super::weighed::Owing;
use super::super::{Shared, Vouched, plain_quest};
use crate::carry::{easing, ordered};
use crate::record::Session;
use crate::share::exchange::Places;
use crate::steer::Steer;
use crate::store::Store;
use crate::wire::{Reply, Response};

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

    /// Refuses the order of the carry of the session going by
    /// `address`, whoever says it: no session orders another's
    /// carry, so the order is read as the steer it is, proved by
    /// nothing and told to nobody, and what it names `with` is
    /// read by nothing. A session carries itself
    /// ([`Self::own_carry`]), and a node writes the line of a
    /// carry it makes itself with no word of this.
    pub(in crate::node) fn ordered_carry(address: &str, said: &serde_json::Value) -> Reply {
        let address = Steer::new(address, said)?.address;
        Err(crate::carry::by_no_order(&address))
    }

    /// Puts a carry a session asks of itself into its own inbox, once the
    /// node has proved by its process that the session asking is the one
    /// going by `address`: never the person's carry, so it needs no
    /// quest's record. It goes as an
    /// ordered carry stamped with the session's own address as `by` and
    /// `from`, whatever the client said, so it arrives as carried by
    /// itself, and is kept before it is delivered.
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
    /// lock carries are made under, and made where nothing is owed
    /// the machine it goes to: `first` says what is, and what that
    /// machine said yes to ([`Self::let_first`]). On a machine that
    /// keeps a machine as having made it, one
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
