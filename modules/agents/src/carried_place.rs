//! The place `carried`: every carry the node keeps, the sessions an
//! orchestrator or Joel carried to another machine in the last day, as
//! today's Carried row lists them (carries.rs), a place of its own so
//! Health's Carried steps in to it and the old top need not be read.
//!
//! A carry that is stuck or was refused leads in the alert's role, since
//! it is the one that may want him; the rest come newest first. Each is
//! named as its cell's row is where the realm holds the cell, and then
//! steps in to that cell's page. The headline counts them by how they
//! stand, as the old row's side did.

use std::cmp::Reverse;
use std::collections::HashMap;

use serde_json::{Value, json};

use crate::ready::{self, Made};
use crate::realm::Realm;
use crate::tally::Tally;
use crate::{carries, cell_row, cells_place, page};

/// The place's name.
pub const PLACE: &str = "carried";

/// Whether `carry` went wrong: stuck on its way, or refused.
fn ill(carry: &Value) -> bool {
    matches!(carry["state"].as_str(), Some("stuck" | "refused"))
}

/// The row of `carry`: today's row of it whole, named as its cell's row
/// where the realm holds the cell, which it then steps in to.
fn row(realm: &Realm, carry: &Value, titles: &HashMap<&str, &str>) -> Value {
    let words = &realm.inputs.words;
    let cell = carry["address"].as_str().and_then(|one| realm.cell(one));
    let name = cell.map_or_else(
        || carries::unnamed(carry, titles, words),
        |cell| cell_row::name(realm, cell),
    );
    let by = cell_row::carrier(realm, carry);
    let mut row = carries::listed(carry, PLACE, &name, by, words);
    if ill(carry) {
        row["hue"] = json!("alert");
    }
    // A door: the cell's page is another thing's own place.
    if let (Some(cell), Some(acts)) = (cell, row["acts"].as_array_mut()) {
        acts.push(cells_place::step(&cell_row::page(cell.session.address())));
    }
    row
}

/// Carried's rows and headline. It is made on a day of no carry too,
/// with no row, so its headline says none.
pub fn made(realm: &Realm, rest: &[String]) -> Option<Made> {
    if !rest.is_empty() {
        return None;
    }
    let words = &realm.inputs.words;
    let mut carries: Vec<&Value> = (realm.inputs.carries.records())
        .map(|(_, carry)| carry)
        .collect();
    carries.sort_by_key(|carry| (!ill(carry), Reverse(carry["at"].as_str().unwrap_or(""))));
    let titles: HashMap<&str, &str> = (realm.inputs.quests.records())
        .filter_map(|(_, quest)| Some((quest["id"].as_str()?, quest["title"].as_str()?)))
        .collect();
    let rows: Vec<Value> = carries
        .iter()
        .map(|carry| row(realm, carry, &titles))
        .collect();
    let side = carries::group_side(&carries, words);
    let said = if side.is_empty() {
        words.agents.word("none").to_owned()
    } else {
        Tally::said(&side)
    };
    let head = json!({"name": words.names.word("carried"), "said": said});
    Some(Made {
        rows: page::bounded(PLACE, rows, &words.places),
        beside: vec![ready::head(PLACE, &head)],
    })
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::PLACE;
    use crate::contract;

    #[test]
    fn carried_is_made_as_the_contract_writes_it() {
        contract::holds(PLACE, &[]);
    }

    /// The place's cell rows in order, each its key's end and its role.
    fn listed(inputs: &crate::inputs::Inputs) -> Vec<(String, Value)> {
        let made = contract::made_of(inputs, PLACE, &[]);
        let mut rows: Vec<(i64, String, Value)> = made
            .values()
            .map(|record| &record["row"])
            .filter_map(|row| {
                let key = row["key"].as_str()?.strip_prefix("row:carried:")?;
                Some((row["order"].as_i64()?, key.to_owned(), row["hue"].clone()))
            })
            .collect();
        rows.sort_by_key(|(order, ..)| *order);
        rows.into_iter().map(|(_, key, hue)| (key, hue)).collect()
    }

    #[test]
    fn a_carry_stuck_or_refused_leads_in_alert_and_the_rest_come_newest_first() {
        let inputs = contract::inputs_but(|realm| {
            realm["carry"]["s-dory01:2026-12-14T06:00:00.000Z"] = json!({"kind": "carry",
                "at": "2026-12-14T06:00:00.000Z", "by": "TIDE01", "session": "s-dory01",
                "address": "DORY01", "quest": "QEST-20261210-DORY01", "from": "dory",
                "to": "osprey", "why": "dory is going away", "state": "stuck",
                "stuck": "never answered from osprey"});
            realm["carry"]["s-hlog01:2026-12-14T08:00:00.000Z"] = json!({"kind": "carry",
                "at": "2026-12-14T08:00:00.000Z", "by": "person", "session": "s-hlog01",
                "address": "HLOG01", "quest": "QEST-20261201-HLOG01", "from": "harbour",
                "to": "skiff", "state": "refused", "refused": "skiff is out of reach"});
        });
        let rows = listed(&inputs);
        let (ill, well) = rows.split_at(2);
        assert_eq!(
            ill,
            [
                (
                    "s-hlog01:2026-12-14T08:00:00.000Z".to_owned(),
                    json!("alert")
                ),
                (
                    "s-dory01:2026-12-14T06:00:00.000Z".to_owned(),
                    json!("alert")
                ),
            ],
            "the refused and the stuck lead, the newer first, in the alert's role"
        );
        assert!(
            well.iter().all(|(_, hue)| hue == "program")
                && well
                    .windows(2)
                    .all(|pair| pair[0].0.split_once(':').map(|at| at.1)
                        > pair[1].0.split_once(':').map(|at| at.1)),
            "the rest follow newest first: {well:?}"
        );
        let made = contract::made_of(&inputs, PLACE, &[]);
        assert_eq!(
            made["head:carried"]["head"]["said"],
            "1 refused \u{b7} 1 stuck \u{b7} 1 on its way \u{b7} 1 arrived \u{b7} 1 back",
            "the headline counts them by how they stand, the ill first"
        );
    }

    #[test]
    fn a_day_of_no_carry_says_none_and_lists_nothing() {
        let inputs = contract::inputs_but(|realm| realm["carry"] = json!({}));
        let made = contract::made_of(&inputs, PLACE, &[]);
        assert_eq!(
            made.keys().collect::<Vec<_>>(),
            ["head:carried"],
            "the place is made with its headline alone"
        );
        assert_eq!(
            made["head:carried"]["head"],
            json!({"name": "Carried", "said": "none"}),
            "which says none"
        );
    }

    #[test]
    fn past_fifty_carries_the_rest_are_said_to_be_found() {
        let inputs = contract::inputs_but(|realm| {
            for at in 0..70 {
                let when = format!("2026-12-14T07:{:02}:{:02}.000Z", at / 60, at % 60);
                realm["carry"][format!("s-many{at:02}:{when}")] = json!({"kind": "carry",
                    "at": when, "by": "person", "session": format!("s-many{at:02}"),
                    "address": format!("MANY{at:02}"), "quest": "", "from": "harbour",
                    "to": "tern", "state": "back"});
            }
        });
        let made = contract::made_of(&inputs, PLACE, &[]);
        let rows = made.values().filter(|record| record["kind"] == "row");
        assert_eq!(rows.count(), 50, "an answer holds fifty rows at the most");
    }
}
