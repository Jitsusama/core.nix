//! Who leads a network: the session each orchestration's team names.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::swarm;

/// The networks each session leads, by its id, as each team names its
/// lead.
pub(super) fn led(teams: &[Value]) -> BTreeMap<String, Vec<String>> {
    let mut leads: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for team in teams {
        if let Some(lead) = team["lead"].as_str() {
            let network = format!("orchestration.{}", swarm::address(team).to_lowercase());
            leads.entry(lead.to_owned()).or_default().push(network);
        }
    }
    leads
}
