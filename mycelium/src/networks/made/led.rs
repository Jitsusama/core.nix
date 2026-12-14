//! Who leads a network, which every network holding a session says:
//! the session its team names, where that is one of its cells, else
//! the session that has stood longest.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

use crate::networks::{Cell, Is, Network};
use crate::swarm;

/// Which gave a network its lead, so a place draws a lead its team
/// named apart from one reckoned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LeadBy {
    /// Its team names that cell's session as its lead.
    Named,
    /// No cell of it is named, and that session has stood longest.
    Standing,
}

/// `network` led, as `by` gave it, by the cell at `at` among its
/// cells, which are named in the order they were held in: its place
/// is kept and never its name, which a network's line says from its
/// `cells`. One past what a place counts leaves it as it was.
fn lead(network: &mut Network, at: usize, by: LeadBy) {
    if let Ok(at) = u32::try_from(at) {
        network.lead = at;
        network.lead_by = Some(by);
    }
}

/// Each network a team names a lead for, beside that session's id.
fn named(teams: &[Value]) -> impl Iterator<Item = (String, &str)> {
    teams.iter().filter_map(|team| {
        let lead = team["lead"].as_str()?;
        let network = format!("orchestration.{}", swarm::address(team).to_lowercase());
        Some((network, lead))
    })
}

/// The networks each session leads, by its id, as each team names its
/// lead.
pub(super) fn led(teams: &[Value]) -> BTreeMap<String, Vec<String>> {
    let mut leads: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (network, lead) in named(teams) {
        leads.entry(lead.to_owned()).or_default().push(network);
    }
    leads
}

/// Each of `networks` led by the cell its team names, where that
/// session is one of its cells as `holding` says them by its name:
/// a lead named over one reckoned. One whose team's lead is no cell
/// of it keeps the lead reckoned, since a lead is a cell a place can
/// draw in its network.
pub(super) fn by_teams(
    networks: &mut [Network],
    teams: &[Value],
    holding: &BTreeMap<&str, Vec<&Cell>>,
) {
    let leads: BTreeMap<String, &str> = named(teams).collect();
    for each in networks {
        let cells = holding.get(each.name.as_str());
        let id = leads.get(&each.name).copied();
        let named = cells
            .into_iter()
            .flatten()
            .position(|cell| id.is_some() && cell.id.as_deref() == id);
        if let Some(at) = named {
            lead(each, at, LeadBy::Named);
        }
    }
}

/// How long `cell` has stood, as what puts the longest first: one
/// saying when it began before one that doesn't, then the earliest.
pub(super) fn stood(cell: &Cell) -> (bool, Option<&str>) {
    (cell.since.is_none(), cell.since.as_deref())
}

/// `network`, holding `cells`, led by the session among them that
/// has stood longest, of two begun together the first by name. One
/// holding no session is left with no lead, as the machines and an
/// outside source's receptors hold none.
pub(super) fn standing(network: &mut Network, cells: &[&Cell]) {
    let longest = (0..cells.len())
        .filter(|at| cells[*at].is == Is::Session)
        .min_by_key(|at| (stood(cells[*at]), cells[*at].name.as_str()));
    if let Some(at) = longest {
        lead(network, at, LeadBy::Standing);
    }
}
