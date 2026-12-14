//! The places of Networks, Machines, Health and Footprint as the daemon
//! serves them: each is made from the realm (realm.rs) by reading it
//! once into the plain view their makers take (survey.rs), so a place
//! is worked out when its watch asks and never kept past it (ready.rs).
//!
//! A place is named by its parts: `networks` and a heading's fold
//! `networks/rest/<shape>`; `network/<name>` with its two lists;
//! `machines` with its folds; `machine/<name>` with its two lists;
//! `health` and `health/links`; `footprint` with its two lists.

use std::cell::OnceCell;
use std::collections::HashMap;

use serde_json::{Value, json};

use crate::health::{self, Signs};
use crate::mycelium::Part;
use crate::page::{self, Glance};
use crate::ready::Made;
use crate::realm::Realm;
use crate::session::Session;
use crate::survey::{Cell, Hold, Rent, Survey};
use crate::{
    cell_row, clock, footprint, machine_page, machines_place, network_page, networks_place,
};

/// A cell's name, as its row is named everywhere: what the harness
/// lists an orchestrator as, else its quest's title.
fn named(realm: &Realm, session: Session) -> String {
    let listed = (realm.known.listed)(session.address());
    let short = listed
        .map(|(short, _)| short)
        .filter(|short| !short.is_empty());
    short.unwrap_or_else(|| session.named().0)
}

/// What spend-watch says a machine is rented for, where it says.
fn rent(spend: Option<&Value>, machine: &str) -> Option<Rent> {
    let said = spend?.get("rent")?.get("machines")?.get(machine)?;
    Some(Rent {
        rate: said.get("rate")?.as_f64()?,
        today: said.get("today")?.as_f64()?,
    })
}

/// What spend-watch says a session spent today, and whether that is an
/// estimate: its cut by session, which a cell's own page reads too, so a
/// cell's spend is one figure wherever it is said.
fn spent(spend: Option<&Value>, session: &str) -> Option<(f64, bool)> {
    let said = spend?.get("sessionsOver")?.get(session)?.get("today")?;
    Some((
        said.get("dollars")?.as_f64()?,
        said.get("estimated")?.as_bool()?,
    ))
}

/// The acts an orchestration's row keeps of its lead's: every one that
/// does something, since stepping in and Peek are the row's own.
fn acts_of(realm: &Realm, lead: &str) -> Vec<Value> {
    let acts = realm.cell(lead).map(|cell| cell_row::acts_of(realm, cell));
    let acts = acts.unwrap_or_default().into_iter();
    acts.filter(|act| act.get("step").is_none()).collect()
}

/// Reads the realm once as the places take it and hands it to `read`.
fn surveying<R>(realm: &Realm, read: impl FnOnce(&Survey) -> R) -> R {
    let inputs = realm.inputs;
    let measured = &inputs.measured;
    let here = measured.here().and_then(|machine| machine["name"].as_str());
    let names: Vec<String> = realm
        .cells()
        .iter()
        .map(|cell| named(realm, cell.session))
        .collect();
    let cells: Vec<Cell> = realm
        .cells()
        .iter()
        .zip(&names)
        .map(|(cell, name)| Cell {
            address: cell.session.address(),
            name,
            session: cell.session.id(),
            // A session the node runs here may name no machine.
            machine: Some(cell.session.machine())
                .filter(|machine| !machine.is_empty())
                .or(here.filter(|_| cell.session.here()))
                .unwrap_or_default(),
            standing: cell.stands,
        })
        .collect();
    let mut holds = measured.told_holds.clone();
    let read_here = realm
        .cells()
        .iter()
        .filter_map(|cell| Some((cell.session.id().to_owned(), measured.hold(cell.session.0)?)));
    holds.extend(read_here);
    let mut slices: HashMap<String, Hold> = measured.told_slices.clone();
    slices.extend(
        here.zip(measured.slice())
            .map(|(here, slice)| (here.to_owned(), slice)),
    );
    let spend = inputs.spend.as_ref().filter(|_| !inputs.sharing);
    let today = clock::date_of(realm.now_ms);
    let landed = |address: &str| {
        let landings = inputs.landings.records().map(|(_, landing)| landing);
        landings
            .filter(|landing| {
                let by = landing["address"].as_str().unwrap_or_default();
                let at = clock::ms_of(&landing["at"]);
                by.eq_ignore_ascii_case(address) && at.is_some_and(|at| clock::date_of(at) == today)
            })
            .count()
    };
    let carries: Vec<Value> = inputs
        .carries
        .records()
        .map(|(_, one)| one.clone())
        .collect();
    let closed = inputs.closed();
    let signs = Signs {
        starts_stopped: inputs.stood.as_ref().map(|stood| stood.stopped),
        carries: Some(&carries),
        ..Signs::default()
    };
    let survey = Survey {
        spoken: &inputs.words.places,
        words: &inputs.words.agents,
        machines: measured
            .machines
            .records()
            .map(|(_, machine)| machine)
            .collect(),
        networks: inputs
            .networks
            .records()
            .map(|(_, network)| network)
            .collect(),
        cells: &cells,
        holds: &holds,
        slices: &slices,
        rent: &|machine| rent(spend, machine),
        spent: &|session| spent(spend, session),
        landed: &landed,
        acts_of: &|lead| acts_of(realm, lead),
        closed: &closed,
        busy_shares: &measured.busy_shares,
        signs: &signs,
        map: inputs.map.as_deref(),
        now: realm.now_ms,
        found: OnceCell::new(),
    };
    read(&survey)
}

/// The parts of a place's name after its first, as words to match.
fn parts(rest: &[String]) -> Vec<&str> {
    rest.iter().map(String::as_str).collect()
}

/// `networks`, and `networks/rest/<shape>`.
#[must_use]
pub fn networks(realm: &Realm, rest: &[String]) -> Option<Made> {
    surveying(realm, |survey| match parts(rest).as_slice() {
        [] => Some(networks_place::place(survey)),
        ["rest", shape] => Some(networks_place::rest(survey, shape)),
        _ => None,
    })
}

/// `network/<name>`, and the networks it bridges to and the machines it
/// runs on, each a list of its own. Its page shows what its cells hold
/// of this machine, so the agents' slice is read while it is watched.
#[must_use]
pub fn network(realm: &Realm, rest: &[String]) -> Option<Made> {
    realm.inputs.measured.wants_holds();
    surveying(realm, |survey| match parts(rest).as_slice() {
        [name] => network_page::place(survey, name),
        [name, "networks"] => network_page::networks(survey, name),
        [name, "machines"] => network_page::machines(survey, name),
        _ => None,
    })
}

/// `machines`, and its folds.
#[must_use]
pub fn machines(realm: &Realm, rest: &[String]) -> Option<Made> {
    surveying(realm, |survey| match parts(rest).as_slice() {
        [] => Some(machines_place::place(survey)),
        ["idle"] => Some(machines_place::idle(survey)),
        ["away"] => Some(machines_place::away(survey)),
        ["holding"] => Some(machines_place::holding(survey)),
        _ => None,
    })
}

/// `machine/<name>`, and the networks it feeds and the machines it
/// links to, each a list of its own. Its page shows what the agents'
/// slice takes of it, so the slice is read while it is watched.
#[must_use]
pub fn machine(realm: &Realm, rest: &[String]) -> Option<Made> {
    realm.inputs.measured.wants_holds();
    surveying(realm, |survey| match parts(rest).as_slice() {
        [name] => machine_page::place(survey, name),
        [name, "networks"] => machine_page::networks(survey, name),
        [name, "machines"] => machine_page::machines(survey, name),
        _ => None,
    })
}

/// The drawer of the network `name`, what Details opens on its row.
#[must_use]
pub fn network_drawer(realm: &Realm, name: &str) -> Option<Value> {
    surveying(realm, |survey| network_page::drawer(survey, name))
}

/// The drawer of the machine `name`, what Details opens on its row.
#[must_use]
pub fn machine_drawer(realm: &Realm, name: &str) -> Option<Value> {
    surveying(realm, |survey| {
        machine_page::drawer(survey, name, realm.named)
    })
}

/// `health`, and the links it steps in to.
#[must_use]
pub fn health(realm: &Realm, rest: &[String]) -> Option<Made> {
    surveying(realm, |survey| match parts(rest).as_slice() {
        [] => Some(health::place(survey)),
        ["links"] => Some(health::links(survey)),
        _ => None,
    })
}

/// `footprint`, and what each machine takes and holds on disk. It shows
/// what each cell holds of this machine, so the agents' slice is read
/// while it is watched.
#[must_use]
pub fn footprint(realm: &Realm, rest: &[String]) -> Option<Made> {
    realm.inputs.measured.wants_holds();
    surveying(realm, |survey| match parts(rest).as_slice() {
        [] => Some(footprint::place(survey)),
        ["machines"] => Some(footprint::machines(survey)),
        ["disk"] => Some(footprint::holds(survey)),
        _ => None,
    })
}

/// The networks holding the cell at `address`, each its row in `place`
/// under the row at `parent`, in the order a heading of Networks keeps
/// (a cell's page, `cell_page.rs`).
#[must_use]
pub fn networks_of(realm: &Realm, address: &str, place: &str, parent: &str) -> Vec<Value> {
    surveying(realm, |survey| {
        let cell = survey.cells.iter().find(|cell| cell.address == address);
        let holding = cell.map_or_else(Vec::new, |cell| survey.networks_of(cell));
        let mut rows = networks_place::listed(survey, place, holding);
        for row in &mut rows {
            row["parent"] = json!(parent);
            row["depth"] = json!(1);
        }
        rows
    })
}

/// The row of the machine `name` in `place`, as Machines lists it, or
/// none where the node lists no machine by that name.
#[must_use]
pub fn machine_row(realm: &Realm, name: &str, place: &str) -> Option<Value> {
    surveying(realm, |survey| {
        let rows = machines_place::listed(survey, place, &[name]);
        rows.into_iter().next()
    })
}

/// A place at a glance as the top's row of it says it (mycelium.rs):
/// its side and graph, the mark and role of something wrong where its
/// glance says a role, and that line as the fact it gives the drawers.
fn part(realm: &Realm, word: &str, glance: Glance) -> Part {
    let name = realm.inputs.words.names.word(word);
    let mut fact = json!({"name": name, "said": glance.said()});
    if let Some(hue) = glance.hue {
        fact["hue"] = json!(hue);
    }
    Part {
        side: glance.side,
        graph: glance.graph,
        glyph: glance.hue.map(|_| page::CAUTION),
        hue: glance.hue,
        facts: vec![fact],
    }
}

/// Networks, on the top.
#[must_use]
pub fn networks_part(realm: &Realm) -> Part {
    surveying(realm, |survey| {
        part(realm, "networks", networks_place::glance(survey))
    })
}

/// Machines, on the top.
#[must_use]
pub fn machines_part(realm: &Realm) -> Part {
    surveying(realm, |survey| {
        part(realm, "machines", machines_place::glance(survey))
    })
}

/// Footprint, on the top.
#[must_use]
pub fn footprint_part(realm: &Realm) -> Part {
    surveying(realm, |survey| {
        part(realm, "footprint", footprint::glance(survey))
    })
}

/// Health, on the top.
#[must_use]
pub fn health_part(realm: &Realm) -> Part {
    surveying(realm, |survey| {
        part(realm, "health", health::glance(survey))
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::contract;
    use crate::realm::Realm;

    #[test]
    fn a_machines_row_is_made_for_another_place_as_machines_lists_it() {
        let inputs = contract::inputs();
        inputs.knowing(0, |known| {
            let realm = Realm::of(&inputs, known, contract::now_ms());
            let row = super::machine_row(&realm, "heron", "cell/TIDE01").expect("heron's row");
            assert_eq!(row["key"], json!("row:cell/TIDE01:machine:heron"));
            assert_eq!(row["place"], json!("cell/TIDE01"));
            assert_eq!(row["name"], json!("heron"));
            assert_eq!(
                row["acts"][0]["to"],
                json!("machine/heron"),
                "it steps in to the machine's own page"
            );
            assert!(
                super::machine_row(&realm, "kestrel", "cell/TIDE01").is_none(),
                "no row for a machine the node doesn't list"
            );
        });
    }

    #[test]
    fn networks_reads_as_the_contract_writes_it() {
        contract::holds("networks", &[]);
    }

    #[test]
    fn a_networks_page_reads_as_the_contract_writes_it() {
        contract::holds("network/ties.reef02", &["drawer:network:ties.reef02"]);
    }

    #[test]
    fn machines_reads_as_the_contract_writes_it() {
        contract::holds("machines", &[]);
    }

    #[test]
    fn a_machines_page_reads_as_the_contract_writes_it() {
        contract::holds("machine/heron", &["drawer:machine:heron"]);
    }

    #[test]
    fn health_reads_as_the_contract_writes_it() {
        contract::holds("health", &[]);
    }

    #[test]
    fn footprint_reads_as_the_contract_writes_it() {
        contract::holds("footprint", &[]);
    }
}
