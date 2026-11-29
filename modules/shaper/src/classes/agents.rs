//! What the mycelium nodes and the rest of agents.slice send, as
//! shaper.nft counts them, said in the shaper's status. A node the set
//! left out sends its tunnels by Joel's class, sized from his own lane,
//! which held them to about 1 Mbit/s on 29 November; and what else
//! agents.slice sends goes as best effort beside his own. Neither showed
//! anywhere (shaper node tunnels round 3's F32 and F35).

use crate::classes::Sets;
use crate::rate::Counted;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The counter shaper.nft keeps of what the nodes sent straight, as bulk.
pub const NODES_COUNTER: &str = "nodesent";
/// The counter shaper.nft keeps of what the rest of agents.slice sent
/// that no set sorted.
pub const LEFT_COUNTER: &str = "agentsleft";

/// What the shaper has seen of agents.slice, step by step.
#[derive(Debug, Default)]
pub struct Seen {
    nodes: Counted,
    left: Counted,
    read_at: Option<f64>,
    said: Said,
}

/// What status says of agents.slice. The counts are the machine's, so
/// each link says the same.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Said {
    /// How many nodes the set names. None while a node runs means its
    /// tunnels go by Joel's class.
    pub nodes: usize,
    /// What the nodes sent straight, in kbit/s, once counted over a second.
    pub nodes_kbit: Option<u64>,
    /// What the rest of agents.slice sent that no set sorted, in kbit/s,
    /// once counted over a second.
    pub left_kbit: Option<u64>,
    /// Why an account's agents.slice couldn't be listed for its nodes.
    pub unlisted: Vec<String>,
}

impl Seen {
    /// Takes this step's `sets`, and at `t` seconds what the counters have
    /// counted, as `counters` reads them, at most once a second. Why an
    /// agents.slice couldn't be listed goes to the journal once, until
    /// the reasons change.
    pub fn heed(&mut self, sets: &Sets, t: f64, counters: impl FnOnce() -> Option<String>) {
        if sets.unlisted != self.said.unlisted {
            for why in &sets.unlisted {
                eprintln!("couldn't list agents.slice for its nodes: {why}");
            }
            self.said.unlisted.clone_from(&sets.unlisted);
        }
        self.said.nodes = sets.node5.len();
        if self.read_at.is_some_and(|at| t - at < 1.0) {
            return;
        }
        self.read_at = Some(t);
        let json = counters();
        let bytes = |name| json.as_deref().and_then(|json| counter_named(json, name));
        self.nodes.take(bytes(NODES_COUNTER), t);
        self.left.take(bytes(LEFT_COUNTER), t);
        self.said.nodes_kbit = self.nodes.kbit();
        self.said.left_kbit = self.left.kbit();
    }

    /// What status says of agents.slice now.
    pub fn said(&self) -> &Said {
        &self.said
    }
}

/// The bytes the counter named `name` has counted, from what
/// `nft -j list counters` prints, or none where it isn't there.
pub fn counter_named(json: &str, name: &str) -> Option<u64> {
    let all: Value = serde_json::from_str(json).ok()?;
    all.get("nftables")?.as_array()?.iter().find_map(|item| {
        let counter = &item["counter"];
        (counter["name"] == name)
            .then(|| counter["bytes"].as_u64())
            .flatten()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn printed(nodes: u64, left: u64) -> String {
        format!(
            r#"{{"nftables": [{{"metainfo": {{"json_schema_version": 1}}}},
            {{"counter": {{"family": "inet", "name": "relayvpn", "table": "shaper",
              "handle": 3, "packets": 9, "bytes": 999}}}},
            {{"counter": {{"family": "inet", "name": "nodesent", "table": "shaper",
              "handle": 4, "packets": 9, "bytes": {nodes}}}}},
            {{"counter": {{"family": "inet", "name": "agentsleft", "table": "shaper",
              "handle": 5, "packets": 9, "bytes": {left}}}}}]}}"#
        )
    }

    #[test]
    fn a_counter_is_found_by_its_name() {
        let json = printed(1_000, 2_000);
        assert_eq!(counter_named(&json, NODES_COUNTER), Some(1_000));
        assert_eq!(counter_named(&json, LEFT_COUNTER), Some(2_000));
        assert_eq!(counter_named(&json, "gone"), None);
        assert_eq!(
            counter_named("Error: No such file or directory", NODES_COUNTER),
            None
        );
    }

    // The nodes and what's left are said as rates over a second, read at
    // most once a second however often the shaper steps.
    #[test]
    fn what_agents_send_is_said_over_a_second() {
        let sets = Sets {
            node5: vec!["a/agents.slice/mycelium.service".into()],
            ..Sets::default()
        };
        let mut seen = Seen::default();
        seen.heed(&sets, 0.0, || Some(printed(0, 0)));
        seen.heed(&sets, 0.5, || unreachable!("read twice in a second"));
        seen.heed(&sets, 1.0, || Some(printed(125_000, 12_500)));
        assert_eq!(
            seen.said(),
            &Said {
                nodes: 1,
                nodes_kbit: Some(1_000),
                left_kbit: Some(100),
                unlisted: Vec::new(),
            }
        );
    }

    // A set left empty because agents.slice couldn't be listed says so,
    // and says why, where before it named no node unseen (round 3's F35).
    #[test]
    fn a_slice_that_couldn_t_be_listed_is_said() {
        let sets = Sets {
            unlisted: vec!["a/agents.slice: permission denied".into()],
            ..Sets::default()
        };
        let mut seen = Seen::default();
        seen.heed(&sets, 0.0, || None);
        assert_eq!(seen.said().nodes, 0);
        assert_eq!(seen.said().unlisted, sets.unlisted);
        assert_eq!(
            seen.said().nodes_kbit,
            None,
            "an unread counter read a rate"
        );
    }
}
