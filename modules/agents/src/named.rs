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

/// The answer to `said`: the network it names and that network's place,
/// or that no network goes by it. A name is matched letter for letter
/// as the node says it, since a place is named by it and another
/// spelling would be another place.
pub fn answer(realm: &Realm, said: &Value) -> Value {
    let name = said["network"].as_str().unwrap_or("");
    let held = !name.is_empty()
        && (realm.inputs.networks.records()).any(|(_, network)| network["name"] == name);
    if held {
        json!({"network": name, "place": ready::named(&["network", name])})
    } else {
        json!({ "network": null })
    }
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
            let asked = |name: Value| answer(&realm, &json!({"ask": ASK, "network": name}));
            assert_eq!(
                asked(json!("repo.kelp")),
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
                    asked(other.clone()),
                    json!({ "network": null }),
                    "{other} is no network's name, letter for letter"
                );
            }
        });
    }
}
