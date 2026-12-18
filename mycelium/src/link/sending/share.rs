//! The share's own acts at one end of a link: the exchange an end is
//! given, the act that looks at, takes or reads what the two machines
//! share, away from the link's own work, and the quests the other
//! end's machine holds a living session of, and those this machine
//! itself holds a session of, read before each act.

use std::collections::BTreeSet;
use std::io;

use serde_json::Value;
use tokio::io::AsyncWrite;

use crate::link::membership::Hello;
use crate::link::tally::Counted;
use crate::link::{End, Frame, KEEP_EVERY, failure_said, hyphae, stands};
use crate::mesh;
use crate::share::exchange::{Exchange, Made, Places, Say};
use crate::store::{self, Store};

/// What an act of the share is doing ([`End::share`]), for the log.
/// It is worded only once a minute of the act has passed: nearly
/// every act ends in milliseconds, and one runs for each piece of a
/// file that crosses.
pub(in crate::link) enum Doing {
    /// Looking at what this machine shares.
    Looking,
    /// Taking a word of the other end's, of the quest it names or of
    /// every quest.
    Taking(Option<String>),
    /// Reading a file the other end asked for, of this quest.
    Reading(String),
}

impl Doing {
    /// The words. A quest's name is the other end's word, so it is
    /// said as the log quotes one.
    fn said(&self) -> String {
        use crate::declared::quoted;
        match self {
            Self::Looking => "looking at the quests shared".to_owned(),
            Self::Taking(Some(quest)) => format!("taking what it said of {}", quoted(quest)),
            Self::Taking(None) => "taking its word of the quests it shares".to_owned(),
            Self::Reading(quest) => format!("reading a file it asked for of {}", quoted(quest)),
        }
    }
}

/// The exchange of what `places` shares between this end, which said
/// `here`, and the other, which said `there`. A worker is sent and served
/// only the quests it was given, and nothing it says of any quest is
/// taken.
///
/// Any other end may be a worker too until it says what its machine is,
/// which it does first of all when both ends take facts, so nothing above
/// the quests shared crosses before then. An end that takes none can
/// declare nothing, so it is never sent a quest above, and this node logs
/// so unless the link is a worker's, which is never sent one as a quest
/// above whatever its node: one it is served for a quest it writes is
/// said to it as a quest given it to read.
///
/// The end whose hello says its way in releases the other's machine,
/// while the other's says no such thing, is taken for the one that made
/// it, as [`Homed`] takes it unless the record names another
/// ([`weighed`]): that end names with what it shares the
/// other machines it gave each quest, and the machine made keeps them
/// ([`Exchange::made`]). Where neither says so, or both do, neither
/// made the other, and that word is said by neither and kept by none.
/// Nor is it kept from an end that says so after another did: a
/// machine keeps the first as the one that made it, and that first
/// only over a link a pinned key `proven` to be that end's
/// ([`Membership::proves`]), since any end that dials in can say the
/// word. `there` is the other end's hello as this end takes it
/// ([`taken`], [`unkeyed`]), so an end this node dialled made nobody
/// by it, nor did one no key proved.
///
/// The end that made a machine also says which of the other machines
/// it made reach each quest, and who was given a quest that machine
/// reaches and isn't served: by the one walk this node answers a
/// quest asked of it by ([`hyphae::reaches_by_marks`]), handed to
/// the exchange here so the share makes no second judgement.
///
/// [`Homed`]: crate::link::Homed
/// [`weighed`]: crate::link::weighed
/// [`Membership::proves`]: crate::link::membership::Membership::proves
/// [`taken`]: crate::link::taken
/// [`unkeyed`]: crate::link::unkeyed
pub(in crate::link) fn exchange_with(
    places: Places,
    here: &Hello,
    there: &Hello,
    worker: bool,
    proven: bool,
) -> Exchange {
    let exchange = Exchange::new(places, here.machine.clone(), there.machine.clone());
    let exchange = exchange.judged_by(hyphae::reaches_by_marks);
    let made = match (here.releases, there.releases) {
        (true, false) => Made::ByThisEnd,
        (false, true) => Made::ByTheOther,
        _ => Made::Neither,
    };
    let exchange = exchange.made(made, proven);
    let mut exchange = if worker {
        exchange.for_worker()
    } else {
        exchange
    };
    exchange.withhold_above(true);
    exchange.reads_renames(there.renames);
    if !there.facts && !worker {
        said!(
            "{} takes no facts, so it is sent none of the quests above those shared; \
             update its node to carry them",
            there.machine
        );
    }
    exchange
}

impl<S: Store> End<S> {
    /// Takes `say`, a word of the share the other end said, as an act
    /// of the share ([`Self::share`]).
    pub(in crate::link) async fn hear_share(
        &mut self,
        say: Say,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let doing = Doing::Taking(say.quest().map(str::to_owned));
        self.share(&doing, move |exchange| exchange.hear(say), writing)
            .await
    }

    /// Looks at what this machine shares, as an act of the share
    /// ([`Self::share`]), and does nothing else of a link's look: what
    /// the link does as its share wakes it ahead of its pace
    /// ([`Exchange::woken`]).
    pub(in crate::link) async fn look_at_share(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        self.share(&Doing::Looking, Exchange::look, writing).await
    }

    /// Has the exchange act on the disk, away from the link's own work,
    /// and sends what it says. A quest that fails to share is told of and
    /// tried again at the next look, rather than ending the link, which
    /// would only meet it again at every redial. An end that carries no
    /// quest with the other now ([`Homed`]) neither looks nor hears.
    ///
    /// The link's loop waits here for the act, so until it ends the
    /// link hears nothing and sends only what its machine is. Each
    /// minute an act takes is said, with what it is `doing`, and then
    /// its end with how long it took, or that the link ended first:
    /// nothing said so, and a link held behind one act for minutes
    /// read as up and quiet.
    ///
    /// [`Homed`]: crate::link::Homed
    pub(in crate::link) async fn share(
        &mut self,
        doing: &Doing,
        act: impl FnOnce(&mut Exchange) -> io::Result<Vec<Say>> + Send + 'static,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        if self.homed.apart() {
            return Ok(());
        }
        if self.exchange.is_none() {
            return Ok(());
        }
        // Read before each act, so a session that ended is believed no
        // longer; unread, the other end is taken to hold none, and what
        // goes at its word is kept.
        // This machine's own are said only as read: unread, the asking
        // keeps what it last heard, and frees no scratch on a guess.
        let (living, here) = match self.reading().await {
            Ok(reading) => (
                living_through(&reading.presences, &self.other),
                Some(standing_here(&reading.presences)),
            ),
            Err(_) => (BTreeSet::new(), None),
        };
        let Some(mut exchange) = self.exchange.take() else {
            return Ok(());
        };
        let mut acting = tokio::task::spawn_blocking(move || {
            exchange.living_there(living);
            if let Some(here) = &here {
                exchange.held_here(here);
            }
            let says = act(&mut exchange);
            (exchange, says)
        });
        // The link says its machine each minute the act takes, as it would
        // at each keep, so the other end doesn't take it as gone. Acts
        // over many large ledgers took minutes on a busy machine, and on
        // 23 November its link to a Mac dropped twice for silence while
        // its share went on.
        let mut keeping =
            tokio::time::interval_at(tokio::time::Instant::now() + KEEP_EVERY, KEEP_EVERY);
        let began = tokio::time::Instant::now();
        let mut minutes = 0_u64;
        let (mut exchange, says) = loop {
            tokio::select! {
                acted = &mut acting => break acted.map_err(io::Error::other)?,
                _ = keeping.tick() => {
                    minutes += 1;
                    said!(
                        "the link with {} has spent {minutes} min {}, and hears and sends \
                         nothing else until that ends, but what this machine is each minute",
                        self.other,
                        doing.said()
                    );
                    self.send_machine(writing).await.inspect_err(|_| {
                        said!(
                            "the link with {} ends {minutes} min into {}, which runs on \
                             apart from it until it ends",
                            self.other,
                            doing.said()
                        );
                    })?;
                }
            }
        };
        if minutes > 0 {
            let spent = began.elapsed().as_secs();
            said!(
                "the link with {} spent {} min {} s {}",
                self.other,
                spent / 60,
                spent % 60,
                doing.said()
            );
        }
        // Written here, a finding reaches this machine's sessions and, as
        // any message does, the other's.
        for draft in exchange.findings() {
            let (id, body) = mesh::written(&draft, std::process::id());
            self.kept(&id, self.store.put_message(&id, &body).map(drop));
        }
        self.exchange = Some(exchange);
        match says {
            // What this end says it is moved whom it shares with while
            // it acted, so nothing more is said.
            Ok(_) if self.homed.apart() => {}
            Ok(says) => {
                // What the pace has wait, and what was said after it, is
                // kept for the link's loop to send as the pace lets it,
                // so the link's other work goes on meanwhile.
                for say in says {
                    self.say(Frame::Share(say), writing).await?;
                }
            }
            Err(error) => said!(
                "sharing quests with {}: {}",
                self.other,
                failure_said(&error)
            ),
        }
        Ok(())
    }
}

/// The quests `other`'s machine holds a living session of, as this
/// node knows by that machine alone: each quest a session that stands
/// ([`stands`]) and is held under `other` names. The store holds a
/// session under one machine, the one whose word of it is nearest: its
/// own, or a node's stub of one living through another of that node's
/// links, which the session's own machine's word takes the place of
/// ([`store::Store::put_presence`]). So a session of this machine's,
/// or one another link here speaks for, is never held under `other`,
/// however often `other` says it back, and counts for nothing here.
/// Nor does one parked there, which stands but runs nothing that
/// could delete a file. A file of any other quest that goes at
/// `other`'s word is kept ([`Exchange::living_there`]).
///
/// [`stands`]: crate::link::stands()
pub(in crate::link) fn living_through(
    presences: &[store::Presence],
    other: &str,
) -> BTreeSet<String> {
    let parked = |body: &Value| body.get("state").and_then(Value::as_str) == Some("parked");
    let there = presences
        .iter()
        .filter(|presence| presence.elsewhere.as_deref() == Some(other) && stands(presence))
        .filter(|presence| !parked(&presence.body));
    hyphae_of(there)
}

/// The hyphae this machine itself holds a session of that stands
/// ([`stands`]), one parked here too: while one does, the account
/// this machine's sessions run as lets none of the hypha's scratch
/// go ([`Exchange::held_here`]).
///
/// [`stands`]: crate::link::stands()
fn standing_here(presences: &[store::Presence]) -> BTreeSet<String> {
    let here = presences
        .iter()
        .filter(|presence| presence.elsewhere.is_none() && stands(presence));
    hyphae_of(here)
}

/// The hypha each of `presences` names, where it names one.
fn hyphae_of<'a>(presences: impl Iterator<Item = &'a store::Presence>) -> BTreeSet<String> {
    presences
        .filter_map(|presence| presence.body["quest"].as_str().map(str::to_owned))
        .collect()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use serde_json::json;

    use super::*;

    /// A session's presence as a store holds it: of `quest`, on
    /// this machine or on `elsewhere`, living or not.
    fn presence(
        session: &str,
        quest: &str,
        elsewhere: Option<&str>,
        lives: bool,
    ) -> store::Presence {
        store::Presence {
            session: session.to_owned(),
            body: Arc::new(json!({"session": session, "quest": quest})),
            elsewhere: elsewhere.map(str::to_owned),
            lives,
            unreachable_since: None,
        }
    }

    #[test]
    fn the_hyphae_this_machine_holds_a_session_of_are_those_of_its_own_that_stand() {
        let presences = [
            presence("skif01", "QEST-SKIFFS", None, true),
            presence("kest01", "QEST-KESTRELS", Some("kestrel"), true),
            presence("skif02", "QEST-ENDED", None, false),
        ];
        assert_eq!(
            standing_here(&presences),
            BTreeSet::from(["QEST-SKIFFS".to_owned()]),
            "wanted this machine's own session that stands, and neither another \
             machine's nor one of its own that lives no more"
        );
    }
}
