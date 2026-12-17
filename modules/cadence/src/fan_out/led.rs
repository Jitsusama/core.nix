//! Which sessions sit under a lead, and which session leads each: the
//! one a line about it goes to. Read from what the node says of every
//! cell (`mycelium cells --all --json`), a line each.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::mesh::{self, Presence};

/// The mark before an orchestration's name among a cell's networks.
const ORCHESTRATION: &str = "orchestration.";

/// A session as the node says it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Session {
    pub name: String,
    /// `moving` while it works; else quiet, dormant, stuck or asking.
    pub standing: String,
    pub machine: Option<String>,
    pub started_by: Option<String>,
    /// The networks it is in: `orchestration.x`, `quest.a.b.c` and more.
    pub networks: Vec<String>,
    /// The orchestrations it leads itself.
    pub leads: Vec<String>,
}

impl Session {
    /// Whether it is working now, so that what slows its room slows it.
    pub fn working(&self) -> bool {
        self.standing == "moving"
    }

    /// Whether it is parked, and takes no turn wherever it sits.
    pub fn parked(&self) -> bool {
        self.standing == "dormant"
    }

    /// The orchestrations it is in, by name alone.
    fn orchestrations(&self) -> impl Iterator<Item = &str> {
        self.networks
            .iter()
            .filter_map(|network| network.strip_prefix(ORCHESTRATION))
    }

    /// The orchestrations it leads, by name alone.
    fn own(&self) -> impl Iterator<Item = &str> {
        self.leads
            .iter()
            .map(|led| led.strip_prefix(ORCHESTRATION).unwrap_or(led))
    }
}

/// The sessions among the node's cells, one cell a line; a line that
/// is no cell of a session is passed over.
pub fn sessions(cells: &str) -> Vec<Session> {
    cells
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter_map(|cell| session(&cell))
        .collect()
}

fn session(cell: &Value) -> Option<Session> {
    if cell["type"].as_str() != Some("session") {
        return None;
    }
    let words = |listed: &Value| -> Vec<String> {
        listed
            .as_array()
            .map(|all| {
                all.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    };
    Some(Session {
        name: cell["name"].as_str()?.to_owned(),
        standing: cell["standing"].as_str().unwrap_or_default().to_owned(),
        machine: cell["machine"].as_str().map(str::to_owned),
        started_by: cell["started_by"].as_str().map(str::to_owned),
        networks: words(&cell["networks"]),
        leads: words(&cell["leads"]),
    })
}

/// Adds to each of `cells` the orchestrations the presence of its name
/// among `presences` is in, and the one it heads, where the node names
/// neither. The node names a cell's orchestrations from the groups its
/// session lists, and the harness stops listing an orchestration's, so
/// a cell's lead is read from the roles its presence states, as the mesh
/// reads them into its groups (`Mesh::all`). A cell with no presence
/// here stands as the node said it.
pub fn with_roles(cells: &mut [Session], presences: &[Presence]) {
    for cell in cells {
        let named = |p: &&Presence| {
            p.addresses
                .first()
                .is_some_and(|first| first.eq_ignore_ascii_case(&cell.name))
        };
        for presence in presences.iter().filter(named) {
            let heard = presence.groups.iter().filter_map(|group| {
                let (kind, name) = group.split_at_checked(mesh::ORCHESTRATION.len())?;
                kind.eq_ignore_ascii_case(mesh::ORCHESTRATION)
                    .then(|| format!("{ORCHESTRATION}{}", name.to_lowercase()))
            });
            for network in heard {
                if !cell.networks.contains(&network) {
                    cell.networks.push(network);
                }
            }
            let own = presence
                .heads()
                .map(|own| format!("{ORCHESTRATION}{}", own.to_lowercase()));
            if let Some(own) = own.filter(|own| !cell.leads.contains(own)) {
                cell.leads.push(own);
            }
        }
    }
}

/// Each session under `lead`, by its name, with the session that leads
/// it: the lead of an orchestration it is in and doesn't lead itself,
/// the nearest to it where it is in several; else the one before it on
/// its quest's path, where that path passes through the lead; else the
/// session that started it, where that one is under the lead. A lead
/// that runs no session hears nothing, so the lead of them all stands
/// in for it.
pub fn led(cells: &[Session], lead: &str) -> BTreeMap<String, String> {
    let top = lead.to_lowercase();
    let running: BTreeSet<&str> = cells.iter().map(|cell| cell.name.as_str()).collect();
    let under = orchestrations_under(cells, &top);
    let mut out = BTreeMap::new();
    for cell in cells.iter().filter(|cell| cell.name != lead) {
        let own: BTreeSet<&str> = cell.own().collect();
        let above: Vec<&str> = cell
            .orchestrations()
            .filter(|name| under.contains(*name) && !own.contains(name))
            .collect();
        let hub = if above.is_empty() {
            cell.networks
                .iter()
                .filter_map(|network| before_on_path(network, &top, &cell.name))
                .next_back()
        } else {
            above
                .iter()
                .find(|name| **name != top.as_str())
                .or(above.first())
                .map(|name| name.to_uppercase())
        };
        let Some(hub) = hub else { continue };
        let heard = if running.contains(hub.as_str()) {
            hub
        } else {
            lead.to_owned()
        };
        out.insert(cell.name.clone(), heard);
    }
    started_under(cells, lead, &running, &mut out);
    out
}

/// The orchestrations under `top`, by name: its own, and each led by a
/// session that is in one already under it.
fn orchestrations_under(cells: &[Session], top: &str) -> BTreeSet<String> {
    let mut under = BTreeSet::from([top.to_owned()]);
    loop {
        let mut grew = false;
        for cell in cells {
            if !cell.orchestrations().any(|name| under.contains(name)) {
                continue;
            }
            for own in cell.own() {
                grew |= under.insert(own.to_owned());
            }
        }
        if !grew {
            return under;
        }
    }
}

/// The session before `name` on a quest's path that passes through
/// `top` on its way to it, as `quest.top.hub.name` names its hub.
fn before_on_path(network: &str, top: &str, name: &str) -> Option<String> {
    let path: Vec<&str> = network.split('.').collect();
    let (last, before) = path.split_last()?;
    let (first, between) = before.split_first()?;
    let through = *first == "quest" && between.contains(&top) && *last == name.to_lowercase();
    if !through {
        return None;
    }
    between.last().map(|hub| hub.to_uppercase())
}

/// Adds each session started by the lead, or by one already under it,
/// led by its starter where that one still runs a session, else by
/// whoever leads its starter.
fn started_under(
    cells: &[Session],
    lead: &str,
    running: &BTreeSet<&str>,
    out: &mut BTreeMap<String, String>,
) {
    loop {
        let mut grew = false;
        for cell in cells {
            let Some(starter) = cell.started_by.as_deref() else {
                continue;
            };
            let under = starter == lead || out.contains_key(starter);
            if cell.name == lead || out.contains_key(&cell.name) || !under {
                continue;
            }
            let heard = if running.contains(starter) {
                starter.to_owned()
            } else {
                out.get(starter).cloned().unwrap_or_else(|| lead.to_owned())
            };
            out.insert(cell.name.clone(), heard);
            grew = true;
        }
        if !grew {
            return;
        }
    }
}
