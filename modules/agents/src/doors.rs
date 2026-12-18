//! The ask `doors`: where the things a row of AI Spend is of stand in
//! Agents. Spend-watch says each row of a cut by what it is a row of,
//! in its own words: a session by pi's id for it, a machine by the name
//! its logs are read under, a repository as the folder a session ran
//! in names one. None of those is a place here: a cell's page is keyed
//! by its address, which sessions of one hypha share and no id says,
//! and a repository's cells stand in a network the mesh names. So the
//! shell asks, for every such thing its rows hold at once, and draws a
//! door only on a row whose thing is answered with a place: one this
//! names none for stays a figure and offers no way that leads nowhere
//! (Joel, 2026-12-14: "drilling in/out and cross linking").
//!
//! Answered on the road a search takes (asks.rs), from a realm made
//! for the ask, so a thing is judged against the same records the
//! places are made from.

use std::collections::HashMap;

use serde_json::{Value, json};

use crate::named;
use crate::network_repository;
use crate::ready;
use crate::realm::Realm;

/// The ask's name.
pub const ASK: &str = "doors";

/// How many things of one kind an ask is answered of: a cut lists
/// twelve rows, so every cut of every period AI Spend holds asks well
/// under this, and an ask past it is answered of its first.
const MOST: usize = 256;

/// The things of `kind` that `said` asks of: each text that isn't
/// empty, [`MOST`] at the most.
fn asked<'a>(said: &'a Value, kind: &str) -> impl Iterator<Item = &'a str> {
    let all = said[kind].as_array().into_iter().flatten();
    all.filter_map(Value::as_str)
        .filter(|one| !one.is_empty())
        .take(MOST)
}

/// The names of the networks a repository's cells may stand in, the
/// likelier first, where `said` names a repository as spend-watch does
/// (its `logs::repo_of`):
/// a checkout by its host, owner and name, `github.com/joel/kelp`, or a
/// tree by its repository's folder and the zone under it,
/// `kelp/areas/tides`. The mesh names a repository's network by the
/// repository's name alone, however it is spelled there
/// (`network_repository.rs`), so a fork's cells and its upstream's stand
/// in the one network and this names it for either. Three parts whose
/// first holds a dot are spelled alike by a checkout, whose first is a
/// host, and by a tree of a repository such as `core.nix` with a zone
/// two deep, `core.nix/areas/kelp`. So both are named, the tree's
/// first: its first part is a repository the node holds a network of,
/// which no host is, and only where it holds none is the name read as
/// a checkout's. A name of one part is a folder's, and no repository's.
fn networks_of(said: &str) -> Vec<String> {
    let parts: Vec<&str> = said.split('/').collect();
    let names = match parts.as_slice() {
        [first, _, last] if first.contains('.') => vec![*first, *last],
        [first, _, ..] => vec![*first],
        _ => Vec::new(),
    };
    let spelled = names.into_iter().map(network_repository::spelled);
    spelled
        .filter(|spelling| !spelling.is_empty())
        .map(|spelling| format!("{}{spelling}", network_repository::NAMED))
        .collect()
}

/// Whether the node's records are no reading to answer from yet: its
/// networks not yet heard (named.rs), or its sessions' list not one,
/// read as Health's Cells reads it (surveyed.rs's `cells_read`): the
/// list as its watch left it stands while the node is away. A machine
/// that runs no node has neither watch, and is answered as it stands.
fn unread(realm: &Realm) -> bool {
    let inputs = realm.inputs;
    let cells_read = inputs.answered.sessions
        || (inputs.measured.away.is_some() && inputs.answered.sessions_left);
    named::unheard(realm) || !(realm.named.is_empty() || cells_read)
}

/// The answer to `said`: under `doors`, each session, machine and
/// repository asked of that Agents has a place for, with that place. A
/// session is a cell's by pi's id for it, where the page its address
/// names is made of that very session: sessions of one hypha share an
/// address (session.rs), so an ended one's id would else open the page
/// of the live one that came after it. A machine is one the node names
/// so, letter for letter; and a repository is the one whose network
/// the node holds ([`networks_of`]). A thing asked of that has none is
/// left out, which is the answer that it has none. Until the node's
/// networks and sessions are read ([`unread`]) the whole can't be told
/// yet, never that there is none; its machines have no such word, so
/// one asked of before they are first heard is answered as having none.
pub fn answer(realm: &Realm, said: &Value) -> Value {
    if unread(realm) {
        return json!({"doors": null, "error": {"code": "unread",
            "message": "the node's records aren't read yet"}});
    }
    // The first kept, so a live cell is found before an ended one of
    // the same id, as the realm orders them.
    let mut cells = HashMap::new();
    for cell in realm.cells() {
        let id = cell.session.id();
        if !id.is_empty() {
            cells.entry(id).or_insert(cell.session.address());
        }
    }
    let sessions: Vec<Value> = asked(said, "sessions")
        .filter_map(|id| {
            let address = cells.get(id)?;
            let paged = realm.cell(address)?.session.id() == id;
            paged.then(|| {
                json!({"session": id, "address": address,
                "place": ready::named(&["cell", address])})
            })
        })
        .collect();
    let held = |name: &str| {
        let mut machines = realm.inputs.measured.machines.records();
        machines.any(|(_, machine)| machine["name"] == name)
    };
    let machines: Vec<Value> = asked(said, "machines")
        .filter(|name| held(name))
        .map(|name| json!({"machine": name, "place": ready::named(&["machine", name])}))
        .collect();
    let repositories: Vec<Value> = asked(said, "repositories")
        .filter_map(|repository| {
            let held = |network: &String| {
                realm.inputs.networks.records().any(|(_, record)| {
                    record["name"] == network.as_str() && record["shape"] == "repository"
                })
            };
            let network = networks_of(repository).into_iter().find(held)?;
            Some(json!({"repository": repository, "network": network,
                "place": ready::named(&["network", &network])}))
        })
        .collect();
    json!({"doors": {"sessions": sessions, "machines": machines, "repositories": repositories}})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract;

    /// The contract's realm asked `said`.
    fn asked_of(inputs: &crate::inputs::Inputs, node: &'static str, said: &Value) -> Value {
        inputs.knowing(0, |known| {
            let realm = Realm::of(inputs, known, contract::now_ms()).named(node);
            answer(&realm, said)
        })
    }

    fn contract_says(said: &Value) -> Value {
        asked_of(&contract::inputs(), "tide", said)
    }

    #[test]
    fn a_session_leads_to_its_cells_page_by_its_id_and_one_agents_holds_none_of_to_nothing() {
        let said = contract_says(&json!({"ask": ASK,
            "sessions": ["s-tide01", "s-gone-long-ago", "s-oldc01", "", 7]}));
        assert_eq!(
            said["doors"]["sessions"],
            json!([
                {"session": "s-tide01", "address": "TIDE01", "place": "cell/TIDE01"},
                {"session": "s-oldc01", "address": "OLDC01", "place": "cell/OLDC01"},
            ]),
            "a live cell and an ended one the node still holds each have a page; a session \
             no record holds, and what is no id at all, have no door"
        );
    }

    #[test]
    fn an_ended_session_whose_address_a_live_one_took_leads_to_no_page_of_anothers() {
        let inputs = contract::inputs_but(|realm| {
            let mut before = realm["session"]["s-oldc01"].clone();
            before["presence"]["addresses"] = json!(["TIDE01"]);
            before["presence"]["session"] = json!("s-tide00");
            realm["session"]["s-tide00"] = before;
        });
        let said = asked_of(
            &inputs,
            "tide",
            &json!({"ask": ASK, "sessions": ["s-tide00", "s-tide01"]}),
        );
        assert_eq!(
            said["doors"]["sessions"],
            json!([{"session": "s-tide01", "address": "TIDE01", "place": "cell/TIDE01"}]),
            "the page that address names is the live session's, so the ended one that \
             spent stays a figure rather than open a page made of another"
        );
    }

    #[test]
    fn a_machine_leads_to_its_page_only_by_the_name_the_node_says() {
        let said = contract_says(&json!({"ask": ASK,
            "machines": ["heron", "Heron", "elsewhere", "claude (no machine)"]}));
        assert_eq!(
            said["doors"]["machines"],
            json!([{"machine": "heron", "place": "machine/heron"}]),
            "letter for letter, as a place is named by it"
        );
    }

    #[test]
    fn a_repository_leads_to_the_network_its_cells_stand_in() {
        let said = contract_says(&json!({"ask": ASK, "repositories": [
            "github.com/joel/kelp", "kelp/areas/tides", "charts/zone",
            "github.com/joel/lamps", "kelp", "world/areas/kelp", "github.com//",
        ]}));
        let to_kelp = |repository: &str| {
            json!({"repository": repository, "network": "repo.kelp",
            "place": "network/repo.kelp"})
        };
        assert_eq!(
            said["doors"]["repositories"],
            json!([
                to_kelp("github.com/joel/kelp"),
                to_kelp("kelp/areas/tides"),
                {"repository": "charts/zone", "network": "repo.charts",
                    "place": "network/repo.charts"},
            ]),
            "a checkout by its name and a tree by its repository's folder; none for a \
             repository no cell works in, a folder's bare name, a tree of another \
             repository whose zone ends alike, or a name with nothing in it"
        );
    }

    #[test]
    fn a_repository_spelled_otherwise_than_its_network_still_finds_it() {
        let inputs = contract::inputs_but(|realm| {
            realm["network"]["repo.core-nix"] =
                json!({"name": "repo.core-nix", "shape": "repository", "cells": []});
            realm["network"]["repo.tides"] =
                json!({"name": "repo.tides", "shape": "group", "cells": []});
        });
        let said = asked_of(
            &inputs,
            "tide",
            &json!({"ask": ASK, "repositories": ["github.com/Joel/Core.nix",
                "github.com/joel/tides", "core.nix/areas/kelp", "core.nix/zone"]}),
        );
        let to_core = |repository: &str| {
            json!({"repository": repository, "network": "repo.core-nix",
            "place": "network/repo.core-nix"})
        };
        assert_eq!(
            said["doors"]["repositories"],
            json!([
                to_core("github.com/Joel/Core.nix"),
                to_core("core.nix/areas/kelp"),
                to_core("core.nix/zone"),
            ]),
            "spelled as the mesh spells a network's part; a network of another shape that \
             only goes by such a name is no repository's; and a tree of a repository \
             whose name holds a dot is its own, never the one its zone ends as, though \
             kelp has a network too"
        );
    }

    #[test]
    fn an_ask_of_nothing_answers_nothing_and_one_too_long_its_first() {
        assert_eq!(
            contract_says(&json!({"ask": ASK})),
            json!({"doors": {"sessions": [], "machines": [], "repositories": []}}),
            "nothing asked of has no door"
        );
        let mut many: Vec<Value> = (1..MOST).map(|at| json!(format!("s-none-{at}"))).collect();
        many.extend([json!("s-tide01"), json!("s-oldc01")]);
        let said = contract_says(&json!({"ask": ASK, "sessions": many}));
        assert_eq!(
            said["doors"]["sessions"],
            json!([{"session": "s-tide01", "address": "TIDE01", "place": "cell/TIDE01"}]),
            "the last of the most an ask holds is answered of, and the one past it isn't"
        );
    }

    #[test]
    fn until_the_node_has_answered_no_door_is_said_to_be_none() {
        let ask = json!({"ask": ASK, "sessions": ["s-tide01"]});
        let mut no_networks = contract::inputs();
        no_networks.networks_read = false;
        let mut no_sessions = contract::inputs();
        no_sessions.answered.sessions = false;
        for (unheard, what) in [(&no_networks, "networks"), (&no_sessions, "sessions")] {
            let said = asked_of(unheard, "tide", &ask);
            assert_eq!(
                (&said["doors"], &said["error"]["code"]),
                (&Value::Null, &json!("unread")),
                "with its {what} unread it can't be told yet, which is not that there \
                 is none: {said}"
            );
        }
        // The list as the sessions' watch left it stands while the node
        // is away, as the places made from it do.
        no_sessions.answered.sessions_left = true;
        no_sessions.measured.away = Some(contract::now_ms());
        let away = asked_of(&no_sessions, "tide", &ask);
        assert_eq!(
            away["doors"]["sessions"][0]["place"], "cell/TIDE01",
            "a node away leaves its last list to answer from: {away}"
        );
        assert_eq!(
            asked_of(&no_sessions, "", &ask)["error"],
            Value::Null,
            "and a machine that runs no node has no watch to wait for"
        );
    }
}
