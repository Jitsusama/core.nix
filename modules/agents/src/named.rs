//! The ask `named`: whether a name is a network's, and the place of
//! that network's page. The shell asks it when something outside names
//! a network (`qs ipc call launcher network <name>`), so it need hold
//! no list of every network to know one: it walks to the place the
//! answer names, or says there is none.
//!
//! Answered by the loop from the realm it has just made, on the road a
//! search takes (asks.rs), so a name is judged against the same records
//! the places are made from.

use serde_json::{Value, json};

use crate::ready;
use crate::realm::Realm;

/// The ask's name.
pub const ASK: &str = "named";

/// The name `said` asks by, where it is one: text that isn't empty.
/// An ask with none is answered as no network's without the loop.
pub fn asked(said: &Value) -> Option<&str> {
    said["network"].as_str().filter(|name| !name.is_empty())
}

/// The answer to `said`: the network it names and that network's place,
/// or that no network goes by it. A name is matched letter for letter
/// as the node says it, since a place is named by it and another
/// spelling would be another place. Until the node has said anything
/// (`unheard`) the answer is that it can't be told yet, never that
/// there is none.
pub fn answer(realm: &Realm, said: &Value) -> Value {
    let name = asked(said).unwrap_or("");
    let mut networks = realm.inputs.networks.records();
    let held = !name.is_empty() && networks.any(|(_, network)| network["name"] == name);
    if held {
        json!({"network": name, "place": ready::named(&["network", name])})
    } else if !name.is_empty() && unheard(realm) {
        json!({"network": name, "error": {"code": "unread",
            "message": "the node's networks aren't read yet"}})
    } else {
        json!({ "network": null })
    }
}

/// Whether this machine's node is yet to say anything: it runs one,
/// and neither a network nor a machine of it is held. A node says its
/// own machine from its first answer on, so once one is held, no
/// network held is a mycelium with none, as a machine with no node has
/// none: either is answered as no network's, however long it is asked.
fn unheard(realm: &Realm) -> bool {
    let inputs = realm.inputs;
    !realm.named.is_empty()
        && inputs.networks.records().next().is_none()
        && inputs.measured.machines.records().next().is_none()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract;

    #[test]
    fn a_networks_name_answers_its_place_and_any_other_none() {
        let inputs = contract::inputs();
        let now = contract::now_ms();
        inputs.knowing(0, |known| {
            let realm = Realm::of(&inputs, known, now);
            let named = |name: Value| answer(&realm, &json!({"ask": ASK, "network": name}));
            assert_eq!(
                named(json!("repo.kelp")),
                json!({"network": "repo.kelp", "place": "network/repo.kelp"}),
                "a name the node says is a network's, with the place of its page"
            );
            for other in [
                json!("Repo.Kelp"),
                json!("kelp"),
                json!(""),
                json!(7),
                Value::Null,
            ] {
                assert_eq!(
                    named(other.clone()),
                    json!({ "network": null }),
                    "{other} is no network's name, letter for letter"
                );
            }
        });
    }

    #[test]
    fn a_name_with_a_colon_or_a_slash_answers_its_place_as_it_is_watched() {
        const NAME: &str = "tree.kelp:jitsusama/tides";
        let inputs = contract::inputs_but(|realm| {
            realm["network"][NAME] = json!({"name": NAME, "shape": "tree", "cells": []});
        });
        inputs.knowing(0, |known| {
            let realm = Realm::of(&inputs, known, contract::now_ms());
            assert_eq!(
                answer(&realm, &json!({"ask": ASK, "network": NAME})),
                json!({"network": NAME, "place": "network/tree.kelp%3Ajitsusama%2Ftides"}),
                "the place is the name written as a place's part is"
            );
        });
    }

    #[test]
    fn until_the_node_has_said_anything_a_name_cant_be_told_yet() {
        let unheard = contract::inputs_but(|realm| {
            realm["network"] = json!({});
            realm["machine"] = json!({});
        });
        let no_networks = contract::inputs_but(|realm| realm["network"] = json!({}));
        let asked = json!({"ask": ASK, "network": "repo.kelp"});
        let said = |inputs: &crate::inputs::Inputs, node: &'static str| {
            inputs.knowing(0, |known| {
                let realm = Realm::of(inputs, known, contract::now_ms()).named(node);
                answer(&realm, &asked)
            })
        };
        let yet = said(&unheard, "tide");
        assert_eq!(
            (&yet["network"], &yet["error"]["code"]),
            (&json!("repo.kelp"), &json!("unread")),
            "with nothing heard of the node it isn't answered as none: {yet}"
        );
        assert_eq!(
            said(&no_networks, "tide"),
            json!({ "network": null }),
            "a node that has spoken and holds no network has none by that name"
        );
        assert_eq!(
            said(&unheard, ""),
            json!({ "network": null }),
            "and a machine that runs no node has no network to name, however long it waits"
        );
    }
}
