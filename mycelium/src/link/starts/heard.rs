//! What a node heard a link say of itself as that link took a
//! machine's asks, and what it reads of it since.
//!
//! A link's end says two words that are no kind of ask: that it was
//! started with the word that its machine keeps copies of the hyphae
//! shared with it, and that its machine said in its hello that it
//! lands a session parked. Each is that link's alone: kept with the
//! link and gone with it, so a link that takes a machine's asks in
//! its place says each for itself or not at all.

use super::Asks;
use crate::link::membership::Hello;
use crate::wire::Newer;

/// What a link's end said of itself as it took a machine's asks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Said {
    /// Whether it was started with the word that its machine keeps
    /// copies of the hyphae shared with it ([`Asks::keepers`]): by
    /// the key that let it in, and never its name's.
    pub(super) copies: bool,
    /// Whether its machine said in its hello that it lands a session
    /// parked ([`Asks::lands_parked`]).
    pub(super) lands_parked: bool,
}

/// What a link says that says nothing of landing parked: whether it
/// keeps `copies`, as a link from before the other word says.
impl From<bool> for Said {
    fn from(copies: bool) -> Self {
        Self::of(copies, false)
    }
}

impl Said {
    /// What a link's end said: whether its machine keeps `copies`,
    /// and whether it `lands_parked`.
    pub(in crate::link) fn of(copies: bool, lands_parked: bool) -> Self {
        Self {
            copies,
            lands_parked,
        }
    }

    /// This, as a link the node keeps in its own process says it:
    /// such a link never says its machine keeps copies, since no
    /// line of this machine's let it in, and heard the hello itself.
    pub(in crate::link) fn kept(self) -> Self {
        Self::of(false, self.lands_parked)
    }

    /// Whether a link that heard this says `kind` to its node as it
    /// asks to carry: each of the two words only where it holds, and
    /// every kind of ask.
    pub(in crate::link) fn says(self, kind: Newer) -> bool {
        match kind {
            Newer::Copies => self.copies,
            Newer::LandsParked => self.lands_parked,
            _ => true,
        }
    }
}

impl Hello {
    /// What the end that heard this hello says of its link: whether
    /// it was started with the word that the machine keeps `copies`,
    /// and what the hello says of landing a session parked.
    pub(in crate::link) fn said(&self, copies: bool) -> Said {
        Said::of(copies, self.lands_parked)
    }
}

impl Asks {
    /// Whether the link that reaches `machine` now said, as it took
    /// that machine's asks, that `machine` lands a session parked:
    /// the word of its end's hello, read off the very link an
    /// arrival asked of `machine` is handed through. No where no
    /// link reaches it, and where the link that does never said so,
    /// as one from before the word and one that took its place
    /// since; so the node a session leaves gives its arrival the
    /// shape that lands parked (`carry::parked_arrival`) only on a
    /// yes here, and a link taken between this answer and the ask
    /// refuses that start where its end didn't say the word. It
    /// says nothing of the machine's launcher, which the machine
    /// declares ([`crate::declared::lands_parked`]).
    #[must_use]
    pub fn lands_parked(&self, machine: &str) -> bool {
        let links = self.lock();
        (links.by_machine.get(machine)).is_some_and(|reaches| reaches.said.lands_parked)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serde_json::{Value, json};
    use tokio::io::{AsyncBufReadExt as _, BufReader, DuplexStream, Lines};

    use super::Asks;
    use crate::link::carried::{Carries, to_link};
    use crate::wire::Request;

    /// How long a case waits on what should come at once.
    const PATIENCE: Duration = Duration::from_secs(30);

    /// A link another process carries to the node whose asks `asks`
    /// are, as its end says `asked` to that node's socket, once the
    /// node's asks of the machine it names go through it: the link's
    /// end, which hangs up as it is dropped.
    async fn carried_by(asks: &Asks, asked: Value) -> Lines<BufReader<DuplexStream>> {
        let said: Request = serde_json::from_value(asked).expect("a link's line reads as an ask");
        let (node_end, link_end) = tokio::io::duplex(4096);
        let (reading, writing) = tokio::io::split(node_end);
        let asks = asks.clone();
        tokio::spawn(async move {
            let (machine, said) = Carries::asked(&said).expect("the ask is a link's to carry");
            let taking = |_| Err("this node takes nothing handed".to_owned());
            let lines = BufReader::new(reading).lines();
            to_link(&asks, (machine, said), lines, writing, taking).await;
        });
        let mut link = BufReader::new(link_end).lines();
        let said = tokio::time::timeout(PATIENCE, link.next_line()).await;
        let said = said.expect("the node answers the link in time");
        let said = said.expect("its answer is read").expect("a line");
        assert!(said.contains("Carrying"), "the node carries it: {said}");
        link
    }

    /// Waits until no link reaches tern through `asks`.
    async fn tern_unreached(asks: &Asks) {
        tokio::time::timeout(PATIENCE, async {
            while asks.there("tern").is_some() {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("the link to tern ends");
    }

    // The node a session leaves gives its arrival the shape that
    // lands parked only for a machine that said it lands one so. A
    // link another process carries says that for its machine as it
    // asks to carry, and the word is that link's alone: it is kept
    // with the link, goes with it, and a link that takes its place
    // says it for itself or not at all.
    #[tokio::test]
    async fn a_machine_lands_parked_for_as_long_as_the_link_that_carries_its_asks_said_so() {
        let asks = Asks::default();
        assert!(
            !asks.lands_parked("tern"),
            "a machine no link reaches said nothing"
        );
        let says = json!({"Carry": {"machine": "tern", "lands_parked": true}});
        let link = carried_by(&asks, says.clone()).await;
        assert!(
            asks.lands_parked("tern"),
            "the link that carries its asks said it lands a session parked"
        );
        assert!(
            !asks.lands_parked("osprey"),
            "which is tern's link's word, and no other machine's"
        );
        let unsaid = json!({"Carry": {"machine": "tern", "copies": true}});
        let older = carried_by(&asks, unsaid).await;
        assert!(
            !asks.lands_parked("tern"),
            "a link that takes its place and never said the word lands none parked"
        );
        drop((link, older));
        tern_unreached(&asks).await;
        let unsaying = json!({"Carry": {"machine": "tern", "lands_parked": false}});
        let _unsaying = carried_by(&asks, unsaying).await;
        assert!(!asks.lands_parked("tern"), "nor does one that said it no");
        let again = carried_by(&asks, says).await;
        assert!(asks.lands_parked("tern"), "and one that says it anew does");
        drop(again);
        tern_unreached(&asks).await;
        assert!(
            !asks.lands_parked("tern"),
            "the word goes with the link that said it"
        );
    }
}
