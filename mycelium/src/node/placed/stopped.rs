//! A machine this node made that its provider stopped, started again
//! for a start that only its being stopped keeps off, by one asking
//! of its provider that every such start shares.

use tokio::sync::watch;

use super::super::{
    Admits, Asker, LINKED_WITHIN, STARTED_AGAIN, Shared, StartedAgain, standing, still_asked,
};
use crate::facts::Readiness;
use crate::made::Made;
use crate::placement::{Miss, Need};
use crate::store::Store;
use crate::wire::{Reply, Start};
use crate::{facts, link, made, placement};

impl<S: Store> Shared<S> {
    /// The machines this node made and still keeps, as its book says,
    /// that only being stopped keeps from the work `misses` were said of,
    /// oldest first: none whose time is up, and none where the book can't
    /// be read, which is read only where some machine is so kept from it.
    /// Nor one made under the name of the machine that keeps copies of
    /// the quests this machine shares, which is linked no more
    /// ([`stands_as_copies`]).
    fn stopped_that_would_take(&self, misses: &[Miss]) -> Vec<Made> {
        let only_stopped = |machine: &str| {
            misses.iter().any(|miss| {
                let stopped = |because: &placement::Because| {
                    matches!(because, placement::Because::Stopped(_))
                };
                miss.machine == machine
                    && !miss.because.is_empty()
                    && miss.because.iter().all(stopped)
            })
        };
        if !misses.iter().any(|miss| only_stopped(&miss.machine)) {
            return Vec::new();
        }
        let now = jiff::Timestamp::now();
        self.book
            .standing()
            .map(|standing| standing.made)
            .unwrap_or_default()
            .into_iter()
            .filter(|made| {
                made.until > now
                    && only_stopped(&made.machine)
                    && !link::copies::says_its_name(&self.store, &made.machine)
            })
            .collect()
    }

    /// Starts `asked` on a machine this node made that its provider
    /// stopped, where being stopped is all that keeps the start from it
    /// ([`Self::stopped_that_would_take`]) and whoever asks may use it as
    /// placement lets them once it links ([`Admits::takes`]): its
    /// provider is asked to start it again ([`made::start_again`]), the
    /// node's loop is told to dial it, and the start waits for it as one
    /// waits for a machine just made, in the fence `fence`. So an agents'
    /// machine that kept its lanes is started before another is made beside
    /// it. One that costs is started only for a start that may cost. Where
    /// none is started, answers why not, if one would have done, for the
    /// refusal of what is tried next to say: that it costs, that its
    /// provider is no longer asked, or its provider's refusal. Starts it
    /// would take meanwhile share one asking ([`Self::started_again`]).
    /// One started is never let go for want of a start: it stands as any
    /// machine the node keeps does.
    pub(in crate::node) async fn start_on_stopped(
        &self,
        asked: &Start,
        misses: &[Miss],
        fence: Option<crate::declared::Kind>,
        who: Option<&Asker>,
    ) -> Result<Reply, Option<String>> {
        let stopped = self.stopped_that_would_take(misses);
        if stopped.is_empty() {
            return Err(None);
        }
        let who = self.asker_held_or_read(who).await;
        let admits = if who.granted.is_some() {
            Admits::Granted
        } else {
            Admits::Asker(who.told.clone())
        };
        let machines = self.book.agent_machines();
        let named = |need: &Need| matches!(need, Need::Machine(_));
        let named = asked.work.needs.iter().any(named);
        let mut why_not = None;
        for made in stopped {
            let machine = made.machine.clone();
            if !admits.takes(made.asker.as_deref(), machines.contains(&machine), named) {
                continue;
            }
            if !asked.may_cost && !made.costs.free() {
                why_not = Some(format!(
                    "{machine}, which is stopped, would take it once started, but costs {} {} \
                     an hour, so say it may cost",
                    made.costs.hourly, made.costs.currency
                ));
                continue;
            }
            let Some(provider) = still_asked(&self.providers, &made.provider).cloned() else {
                why_not = Some(format!(
                    "{machine}, which is stopped, was made by {}, which this node no longer asks",
                    made.provider
                ));
                continue;
            };
            let mut going = self.started_again(&made, provider, who.told.clone());
            let answer = match going.wait_for(Option::is_some).await {
                Ok(answer) => answer.as_ref().map(|(answer, _)| answer.clone()),
                Err(_) => None,
            };
            match answer {
                Some(Ok(())) => {
                    let rode = (&STARTED_AGAIN, Some(&going));
                    let started = self.start_once_ridden(asked.clone(), &made, fence, rode);
                    return Ok(started.await);
                }
                Some(Err(refused)) => {
                    why_not = Some(format!("{machine} wasn't started again: {refused}"));
                }
                // Its asking ended with no answer, as the node stops.
                None => why_not = Some(format!("{machine} wasn't started again")),
            }
        }
        Err(why_not)
    }

    /// The one asking of `made`'s provider, `provider`, to start it again
    /// that every start it would take meanwhile shares, begun for `asker`
    /// where none is going nor ended well within [`LINKED_WITHIN`], the
    /// time such a machine's link is waited for. A provider starts a
    /// machine once and refuses it while it is starting, so of a cell's
    /// starts asked together each asking for itself sent all but the first
    /// on to a make. It runs apart from the start that began it, so an
    /// asker that gives up neither ends the program as it starts the
    /// machine nor leaves one started undialled: once it ends well the
    /// node's loop is told to dial `made`, once, or it is left to what
    /// keeps it linked still or to a dial of it on its way
    /// ([`Shared::dial_started`]). An asking that ended
    /// well stands until its machine links, whoever waited on it and
    /// though none did ([`Self::let_go_once_linked`]): one stopped
    /// after that is asked for anew, however lately. A machine that
    /// reads up by now, started for another start since this one was
    /// judged, is asked for by none. Its start rides the asking that
    /// ended well, where one stands still, so it lets go of that
    /// asking at the link as any that rode it does. Where none does,
    /// or one stands not yet answered, which is another start's of a
    /// machine up already that its provider refuses or that is let go
    /// as it ends well, what it is answered at once is that the
    /// machine was started, and it goes on to its link. The log is
    /// told which of the three, and told too of a stopped machine's
    /// start that rides an asking ended already, which waits for a
    /// link its provider isn't asked for anew. The asking's task
    /// holds the node until its machine links, [`LINKED_WITHIN`] at
    /// the most, or its first turn once the node stopped. The read
    /// and the lock that begins an asking are
    /// two steps, and the read is of the store, which the lock is
    /// never held across: a machine that comes up between them is
    /// asked for once more, which its provider refuses, and that start
    /// goes on to a make.
    pub(in crate::node) fn started_again(
        &self,
        made: &Made,
        provider: String,
        asker: String,
    ) -> StartedAgain {
        let machine = &made.machine;
        let up = |one: &facts::Machine| one.name == *machine && one.state == Readiness::Ready;
        if self.others().iter().any(up) {
            let stood = standing(&self.lock().starting_again, machine);
            let (going, ago) = match stood {
                Some((going, Some(ago))) => (going, ago),
                other => {
                    let left = match other {
                        Some(_) => {
                            ", and the asking to start it again not yet answered is left to \
                             stand"
                        }
                        None => "",
                    };
                    said!(
                        "{machine} was judged stopped for a start asked now and reads up \
                         since, so {provider} isn't asked to start it again for {asker}{left}"
                    );
                    let now = tokio::time::Instant::now();
                    return watch::channel(Some((Ok(()), now))).1;
                }
            };
            said!(
                "{machine} was judged stopped for a start asked now and reads up since, so \
                 {provider} isn't asked to start it again for {asker}, which rides the \
                 asking that ended well {}s ago and lets go of it as the machine links",
                ago.as_secs()
            );
            return going;
        }
        let mut inner = self.lock();
        if let Some((going, ended)) = standing(&inner.starting_again, machine) {
            drop(inner);
            if let Some(ago) = ended {
                said!(
                    "{machine} is stopped and would take a start asked now, which rides for \
                     {asker} the asking to start it again that ended well {}s ago, so \
                     {provider} isn't asked again",
                    ago.as_secs()
                );
            }
            return going;
        }
        let (answered, going) = watch::channel(None);
        inner
            .starting_again
            .insert(made.machine.clone(), going.clone());
        (inner.makers.asking).insert(made.machine.clone(), made.place.clone());
        let mut made = made.clone();
        let (node, its) = (self.clone(), going.clone());
        tokio::spawn(async move {
            let machine = made.machine.clone();
            said!(
                "{machine} is stopped and would take a start asked now, so {provider} is \
                 asked to start it again for {asker}"
            );
            let answer = made::start_again(&provider, &made.place, &asker).await;
            let said = node.started_meanwhile(&made);
            match &answer {
                Ok(()) => {
                    said!("{machine} was started again by its provider");
                    made.provider = provider;
                    node.dial_started(made);
                }
                // Its maker said it started while this was asked, so it
                // runs, whatever its provider answered here.
                Err(refused) if said => {
                    said!(
                        "{machine} wasn't started again ({}), but its maker said it started \
                         meanwhile, so it is dialled",
                        refused.escape_debug()
                    );
                    made.provider = provider;
                    node.dial_started(made);
                }
                // Quoted, since they are its provider's words.
                Err(refused) => {
                    said!("{machine} wasn't started again: {}", refused.escape_debug());
                }
            }
            let started = answer.is_ok();
            answered.send_replace(Some((answer, tokio::time::Instant::now())));
            if started {
                node.let_go_once_linked(&machine, &its).await;
            }
        });
        going
    }

    /// Lets go of `asked`, the asking that started `machine` again and
    /// ended well, as the machine reads up ([`Self::spent`]), whoever
    /// waited on it: each asker may have given up, and a start that
    /// finds the machine up beside an asking not yet answered rides
    /// none, so left to a start that rode it the asking stood its
    /// [`LINKED_WITHIN`] past the link, and a machine stopped again
    /// within that was asked for by none. It waits that long at the
    /// most, past which the asking stands for no start, and ends on
    /// its first turn once the node stopped.
    async fn let_go_once_linked(&self, machine: &str, asked: &StartedAgain) {
        let mut changed = self.said.machines.subscribe();
        let linked = async {
            loop {
                let up = (self.others().iter())
                    .any(|one| one.name == machine && one.state == Readiness::Ready);
                if up || self.stopped.load(std::sync::atomic::Ordering::Relaxed) {
                    return;
                }
                // The node holds the sender for as long as this runs.
                let _ = changed.changed().await;
            }
        };
        let _ = tokio::time::timeout(LINKED_WITHIN, linked).await;
        self.spent(machine, asked);
    }

    /// Lets go of `rode`, the asking that started `machine` again, now
    /// that the machine linked, as the asking's own task saw or a
    /// start waiting on it did, whichever is first: what it
    /// answered is spent, so where the machine is stopped after this
    /// the next start it would take asks its provider anew, and none
    /// shares an answer whose link came and went, to wait five minutes
    /// for a link nothing brings. Only that asking: one begun since
    /// under the machine's name is another start's, in hand or just
    /// answered, and stands for those that share it.
    pub(in crate::node) fn spent(&self, machine: &str, rode: &StartedAgain) {
        let mut inner = self.lock();
        let stands = inner.starting_again.get(machine);
        if stands.is_some_and(|stands| stands.same_channel(rode)) {
            inner.starting_again.remove(machine);
            inner.makers.asking.remove(machine);
        }
    }
}
