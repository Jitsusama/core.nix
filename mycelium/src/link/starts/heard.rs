//! What a node heard a link say of itself as that link took a
//! machine's asks, and what it reads of it since.

use super::Asks;

impl Asks {
    /// A stand-in that says no machine lands a session parked, so the
    /// cases below fail until a link's word is kept.
    #[must_use]
    pub fn lands_parked(&self, _machine: &str) -> bool {
        false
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
    /// are, as its end says `line` to that node's socket, once the
    /// node's asks of the machine it names go through it: the link's
    /// end, which hangs up as it is dropped.
    async fn carried_by(asks: &Asks, line: Value) -> Lines<BufReader<DuplexStream>> {
        let said: Request = serde_json::from_value(line).expect("a link's line reads as an ask");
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
