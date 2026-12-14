//! The place `carried`: every carry the node keeps, the sessions an
//! orchestrator or Joel carried to another machine in the last day, as
//! today's Carried row lists them (carries.rs), a place of its own so
//! Health's Carried steps in to it and the old top need not be read.
//!
//! A carry that is stuck or was refused leads in the alert's role, since
//! it is the one that may want him; then one too long on its way, in
//! the warning's, which is what Health's Carried calls worth a look; the
//! rest come newest first. Each is named as its cell's row is where the
//! realm holds the cell, and then steps in to that cell's page. The
//! headline counts them by how they stand, as the old row's side did.
//! Fifty rows at the most: nothing searches the carries, so past that
//! the last row only says how many more the headline counted.

use std::cmp::Reverse;
use std::collections::HashMap;

use serde_json::{Value, json};

use crate::health::CARRY_LATE_MS;
use crate::ready::{self, Made};
use crate::realm::Realm;
use crate::tally::Tally;
use crate::{carries, cell_row, cells_place, clock, page};

/// The place's name.
pub const PLACE: &str = "carried";

/// Whether `carry` went wrong: stuck on its way, or refused.
fn ill(carry: &Value) -> bool {
    matches!(carry["state"].as_str(), Some("stuck" | "refused"))
}

/// Whether `carry` has been on its way longer than Health's Carried
/// lets one be before it calls it worth a look.
fn late(carry: &Value, now_ms: i64) -> bool {
    let ordered = clock::ms_of(&carry["at"]);
    matches!(carry["state"].as_str(), Some("ordered" | "carrying"))
        && ordered.is_some_and(|at| now_ms.saturating_sub(at) > CARRY_LATE_MS)
}

/// Where `carry` comes among the rest: the ill, then the late, then
/// the others, each newest first.
fn rank(carry: &Value, now_ms: i64) -> u8 {
    if ill(carry) {
        0
    } else if late(carry, now_ms) {
        1
    } else {
        2
    }
}

/// The row of `carry`: today's row of it whole, named as its cell's row
/// where the realm holds the cell, which it then steps in to.
fn row(realm: &Realm, carry: &Value, titles: &HashMap<&str, &str>) -> Value {
    let words = &realm.inputs.words;
    // A carry that names no address is no cell's: the realm's lookup
    // would hand it whichever cell goes by none.
    let address = carry["address"].as_str().filter(|one| !one.is_empty());
    let cell = address.and_then(|one| realm.cell(one));
    let name = cell.map_or_else(
        || carries::unnamed(carry, titles, words),
        |cell| cell_row::name(realm, cell),
    );
    let by = cell_row::carrier(realm, carry);
    let mut row = carries::listed(carry, PLACE, &name, by, words);
    match rank(carry, realm.now_ms) {
        0 => row["hue"] = json!("alert"),
        1 => row["hue"] = json!("warning"),
        _ => {}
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
    carries.sort_by_key(|carry| {
        let at = Reverse(carry["at"].as_str().unwrap_or(""));
        (rank(carry, realm.now_ms), at)
    });
    let titles: HashMap<&str, &str> = (realm.inputs.quests.records())
        .filter_map(|(_, quest)| Some((quest["id"].as_str()?, quest["title"].as_str()?)))
        .collect();
    let shown = if carries.len() > page::MOST_FOLDED {
        page::MOST_FOLDED - 1
    } else {
        carries.len()
    };
    let mut rows: Vec<Value> = (carries.iter().take(shown))
        .map(|carry| row(realm, carry, &titles))
        .collect();
    if carries.len() > shown {
        let count = (carries.len() - shown).to_string();
        let name = words.agents.fill("moreCount", &[("count", &count)]);
        let more = page::heading(PLACE, "more", &name).with("hue", "muted");
        rows.push(more.made());
    }
    let side = carries::group_side(&carries, words);
    // One in a state these words don't know is counted in no group,
    // so a day of only such says how many there were, never none.
    let said = if carries.is_empty() {
        words.agents.word("none").to_owned()
    } else if side.is_empty() {
        let count = carries.len().to_string();
        words.agents.fill("todayCount", &[("count", &count)])
    } else {
        Tally::said(&side)
    };
    let head = json!({"name": words.names.word("carried"), "said": said});
    Some(Made {
        rows,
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
    fn the_ill_lead_in_alert_then_the_late_in_warning_and_the_rest_newest_first() {
        let inputs = contract::inputs_but(|realm| {
            // The stuck one is the newer, so newest first among the ill
            // is told from refused before stuck.
            realm["carry"]["s-dory01:2026-12-14T08:00:00.000Z"] = json!({"kind": "carry",
                "at": "2026-12-14T08:00:00.000Z", "by": "TIDE01", "session": "s-dory01",
                "address": "DORY01", "quest": "QEST-20261210-DORY01", "from": "dory",
                "to": "osprey", "why": "dory is going away", "state": "stuck",
                "stuck": "never answered from osprey"});
            realm["carry"]["s-hlog01:2026-12-14T06:00:00.000Z"] = json!({"kind": "carry",
                "at": "2026-12-14T06:00:00.000Z", "by": "person", "session": "s-hlog01",
                "address": "HLOG01", "quest": "QEST-20261201-HLOG01", "from": "harbour",
                "to": "skiff", "state": "refused", "refused": "skiff is out of reach"});
            // Twenty minutes on its way, past Health's ten.
            realm["carry"]["s-chan01:2026-12-14T11:40:00.000Z"] = json!({"kind": "carry",
                "at": "2026-12-14T11:40:00.000Z", "by": "person", "session": "s-chan01",
                "address": "CHAN01", "quest": "", "from": "harbour", "to": "heron",
                "state": "carrying"});
        });
        let rows = listed(&inputs);
        let led: Vec<(&str, &Value)> = rows.iter().map(|(key, hue)| (key.as_str(), hue)).collect();
        assert_eq!(
            led,
            [
                ("s-dory01:2026-12-14T08:00:00.000Z", &json!("alert")),
                ("s-hlog01:2026-12-14T06:00:00.000Z", &json!("alert")),
                ("s-chan01:2026-12-14T11:40:00.000Z", &json!("warning")),
                ("s-gull01:2026-12-14T11:58:00.000Z", &json!("program")),
                ("s-kelp01:2026-12-14T09:30:00.000Z", &json!("program")),
                ("s-skif01:2026-12-13T20:00:00.000Z", &json!("program")),
            ],
            "the ill lead newest first in alert, then one too long on its way in warning, \
             then the rest newest first, one just ordered among them"
        );
        let made = contract::made_of(&inputs, PLACE, &[]);
        assert_eq!(
            made["head:carried"]["head"]["said"],
            "1 refused \u{b7} 1 stuck \u{b7} 2 on their way \u{b7} 1 arrived \u{b7} 1 back",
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
    fn a_carry_in_a_state_no_word_knows_is_listed_and_counted_never_none() {
        let inputs = contract::inputs_but(|realm| {
            realm["carry"] = json!({"s-kelp01:2026-12-14T09:30:00.000Z": {"kind": "carry",
                "at": "2026-12-14T09:30:00.000Z", "by": "person", "session": "s-kelp01",
                "address": "KELP01", "quest": "", "from": "harbour", "to": "tern",
                "state": "drifting"}});
        });
        let made = contract::made_of(&inputs, PLACE, &[]);
        assert_eq!(
            (made.len(), &made["head:carried"]["head"]["said"]),
            (2, &json!("1 today")),
            "its row stands under a headline that counts it"
        );
    }

    #[test]
    fn a_carry_of_no_cell_here_goes_by_its_quests_title() {
        let mut inputs = contract::inputs();
        inputs
            .quests
            .took(&json!({"records": [{"key": "quest:QEST-20261214-GULL01",
            "id": "QEST-20261214-GULL01", "title": "Gull Watch"}]}));
        let made = contract::made_of(&inputs, PLACE, &[]);
        let row = &made["row:carried:s-gull01:2026-12-14T11:58:00.000Z"]["row"];
        assert_eq!(
            (&row["name"], &row["acts"]),
            (&json!("Gull Watch"), &json!([])),
            "named by its quest where the realm holds no such cell, with no page to step in to"
        );
    }

    #[test]
    fn past_fifty_carries_the_last_row_says_how_many_more_and_promises_no_search() {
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
        let mut rows: Vec<&Value> = (made.values())
            .filter(|record| record["kind"] == "row")
            .map(|record| &record["row"])
            .collect();
        rows.sort_by_key(|row| row["order"].as_i64());
        assert_eq!(rows.len(), 50, "an answer holds fifty rows at the most");
        let last = rows[49];
        assert_eq!(
            (&last["kind"], &last["name"], &last["hue"], &last["acts"]),
            (
                &json!("heading"),
                &json!("24 More"),
                &json!("muted"),
                &json!([])
            ),
            "forty-nine carries, then how many more of the seventy-three, with no act"
        );
        assert_eq!(
            made["head:carried"]["head"]["said"], "1 on its way \u{b7} 1 arrived \u{b7} 71 back",
            "and the headline still counts every one"
        );
    }
}
