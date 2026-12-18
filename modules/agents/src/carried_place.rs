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
//! headline counts them by how they stand, as the old row's side did,
//! and those in a state the words don't know as so many more.
//! Fifty rows at the most: nothing searches the carries, so past that
//! the last row only says how many more the headline counted, in the
//! role of the worst among them.

use std::cmp::Reverse;
use std::collections::HashMap;

use serde_json::{Value, json};

use crate::health::carry_late;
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

/// Where `carry` comes among the rest: the ill, then one too long on
/// its way by Health's own rule of it, then the others, each newest
/// first.
fn rank(carry: &Value, now_ms: i64) -> u8 {
    if ill(carry) {
        0
    } else if carry_late(carry, now_ms) {
        1
    } else {
        2
    }
}

/// The role a rank's row wears, or none for one that went as it should.
fn role(rank: u8) -> Option<&'static str> {
    match rank {
        0 => Some("alert"),
        1 => Some("warning"),
        _ => None,
    }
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
    let called = |name: &str| realm.called(name).to_owned();
    let mut row = carries::listed(carry, (PLACE, &name), by, (words, &called));
    if let Some(role) = role(rank(carry, realm.now_ms)) {
        row["hue"] = json!(role);
    }
    // A door: the cell's page is another thing's own place.
    if let (Some(cell), Some(acts)) = (cell, row["acts"].as_array_mut()) {
        acts.push(cells_place::step(&cell_row::page(cell.session.address())));
    }
    row
}

/// Carried's rows and headline. It is made on a day of no carry too,
/// with no row, so its headline says none, and "…" until the node has
/// answered its carries.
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
    // The first not shown is the worst of them, as they are ranked, so
    // the row that stands for them wears its role: an ill one under it
    // is not said in the muted's.
    if let Some(worst) = carries.get(shown) {
        let count = (carries.len() - shown).to_string();
        let name = words.agents.fill("moreCount", &[("count", &count)]);
        let hue = role(rank(worst, realm.now_ms)).unwrap_or("muted");
        rows.push(page::heading(PLACE, "more", &name).with("hue", hue).made());
    }
    let mut side = carries::group_side(&carries, words);
    // One in a state these words don't know is counted in no group:
    // beside those that are it is so many more, and a day of only such
    // says how many there were, never none.
    let unworded = (carries.iter())
        .filter(|carry| !carries::worded(carry))
        .count();
    if unworded > 0 && !side.is_empty() {
        let more = words
            .agents
            .fill("more", &[("count", &unworded.to_string())]);
        side.push(json!({"said": more, "keep": 1}));
    }
    // None is said only of a list that is a reading of now, as Health
    // judges its Carried: the node's watch of its carries has answered
    // and its watch of its machines is not away. Else an empty list is
    // not a day of no carry. A list last heard keeps its counts, as
    // every headline keeps its line while the node is away.
    let inputs = realm.inputs;
    let read = inputs.answered.carries && inputs.measured.away.is_none();
    let said = if carries.is_empty() && !read {
        words.agents.word("unread").to_owned()
    } else if carries.is_empty() {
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
        // It said none of a node yet to answer its carries.
        let mut unanswered = inputs;
        unanswered.answered.carries = false;
        let made = contract::made_of(&unanswered, PLACE, &[]);
        assert_eq!(
            made["head:carried"]["head"]["said"], "\u{2026}",
            "and is unread until the node's watch of its carries has answered"
        );
        let mut silent = contract::inputs_but(|realm| realm["carry"] = json!({}));
        silent.measured.away = Some(contract::now_ms() - 90_000);
        let made = contract::made_of(&silent, PLACE, &[]);
        assert_eq!(
            made["head:carried"]["head"]["said"], "\u{2026}",
            "and while the node's watch of its machines is away, as Health's Carried is"
        );
        let mut away = contract::inputs();
        away.answered.carries = false;
        let last = contract::made_of(&away, PLACE, &[]);
        assert_eq!(
            last["head:carried"]["head"]["said"], "1 on its way \u{b7} 1 arrived \u{b7} 1 back",
            "a list last heard keeps its counts while that watch is away"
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
    fn beside_carries_the_words_know_one_in_no_such_state_is_counted_as_more() {
        let inputs = contract::inputs_but(|realm| {
            realm["carry"]["s-chan01:2026-12-14T10:00:00.000Z"] = json!({"kind": "carry",
                "at": "2026-12-14T10:00:00.000Z", "by": "person", "session": "s-chan01",
                "address": "CHAN01", "quest": "", "from": "harbour", "to": "heron",
                "state": "drifting"});
        });
        let made = contract::made_of(&inputs, PLACE, &[]);
        assert_eq!(
            (made.len(), &made["head:carried"]["head"]["said"]),
            (
                5,
                &json!("1 on its way \u{b7} 1 arrived \u{b7} 1 back \u{b7} 1 more")
            ),
            "four rows under a headline that counts all four"
        );
    }

    #[test]
    fn a_carry_that_names_no_address_or_no_carrier_is_no_cells() {
        // A cell that says no address is in the realm, for the carry
        // to be wrongly matched to.
        let inputs = contract::inputs_but(|realm| {
            let skiff = &mut realm["session"]["s-skif01"];
            skiff["presence"]["addresses"] = json!([]);
            skiff["address"] = json!("");
            realm["carry"] = json!({"s-lost01:2026-12-14T11:58:00.000Z": {"kind": "carry",
                "at": "2026-12-14T11:58:00.000Z", "by": "", "session": "s-lost01",
                "address": "", "quest": "", "from": "harbour", "to": "tern",
                "state": "ordered"}});
        });
        let made = contract::made_of(&inputs, PLACE, &[]);
        let row = &made["row:carried:s-lost01:2026-12-14T11:58:00.000Z"]["row"];
        assert_eq!(
            (&row["name"], &row["acts"]),
            (&json!("A Session on Its Way"), &json!([])),
            "named as no cell's and stepping in to none: {row}"
        );
        let note = row["note"].to_string();
        assert!(
            !note.contains("Skiff"),
            "nor is it said to be carried by the cell that says no address: {note}"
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

    /// The realm's three carries and `many` more that came back, each a
    /// second after the last from 07:00, the first of them `first`.
    fn with_more(many: usize, first: &str) -> crate::inputs::Inputs {
        contract::inputs_but(|realm| {
            for at in 0..many {
                let when = format!("2026-12-14T07:{:02}:{:02}.000Z", at / 60, at % 60);
                let state = if at == 0 { first } else { "back" };
                realm["carry"][format!("s-many{at:02}:{when}")] = json!({"kind": "carry",
                    "at": when, "by": "person", "session": format!("s-many{at:02}"),
                    "address": format!("MANY{at:02}"), "quest": "", "from": "harbour",
                    "to": "tern", "state": state});
            }
        })
    }

    /// The place's rows in order, each its key less the place.
    fn keys(inputs: &crate::inputs::Inputs) -> Vec<(String, Value)> {
        let made = contract::made_of(inputs, PLACE, &[]);
        let mut rows: Vec<&Value> = (made.values())
            .filter(|record| record["kind"] == "row")
            .map(|record| &record["row"])
            .collect();
        rows.sort_by_key(|row| row["order"].as_i64());
        let key = |row: &Value| {
            row["key"]
                .as_str()
                .map(|key| key["row:carried:".len()..].to_owned())
        };
        (rows.into_iter())
            .filter_map(|row| Some((key(row)?, row.clone())))
            .collect()
    }

    #[test]
    fn past_fifty_carries_the_last_row_says_how_many_more_and_promises_no_search() {
        // The oldest of the seventy is stuck, older than all but one
        // of the seventy-three, so a cut made before the ranking
        // would hide it.
        let inputs = with_more(70, "stuck");
        let rows = keys(&inputs);
        assert_eq!(rows.len(), 50, "an answer holds fifty rows at the most");
        assert_eq!(
            (rows[0].0.as_str(), &rows[0].1["hue"]),
            ("s-many00:2026-12-14T07:00:00.000Z", &json!("alert")),
            "the ill one leads though all but one of seventy-three are newer"
        );
        assert_eq!(
            rows[48].0, "s-many24:2026-12-14T07:00:24.000Z",
            "then the newest of the rest, forty-nine carries in all"
        );
        let (key, last) = &rows[49];
        assert_eq!(
            (
                key.as_str(),
                &last["kind"],
                &last["name"],
                &last["hue"],
                &last["acts"]
            ),
            (
                "heading:more",
                &json!("heading"),
                &json!("24 More"),
                &json!("muted"),
                &json!([])
            ),
            "then how many more of the seventy-three, with no act"
        );
        let made = contract::made_of(&inputs, PLACE, &[]);
        assert_eq!(
            made["head:carried"]["head"]["said"],
            "1 stuck \u{b7} 1 on its way \u{b7} 1 arrived \u{b7} 70 back",
            "and the headline still counts every one"
        );
    }

    #[test]
    fn fifty_carries_are_all_listed_and_one_more_folds_two() {
        let fifty = keys(&with_more(47, "back"));
        assert_eq!(
            (fifty.len(), fifty[49].1["kind"].clone()),
            (50, json!("carry")),
            "fifty carries are fifty rows, the last a carry"
        );
        let more = keys(&with_more(48, "back"));
        assert_eq!(
            (more.len(), &more[49].1["name"]),
            (50, &json!("2 More")),
            "and one more leaves forty-nine and a row for the two"
        );
    }

    #[test]
    fn where_more_ill_than_fit_the_last_row_wears_their_role() {
        let inputs = contract::inputs_but(|realm| {
            for at in 0..60 {
                let when = format!("2026-12-14T07:00:{at:02}.000Z");
                realm["carry"][format!("s-many{at:02}:{when}")] = json!({"kind": "carry",
                    "at": when, "by": "person", "session": format!("s-many{at:02}"),
                    "address": format!("MANY{at:02}"), "quest": "", "from": "harbour",
                    "to": "tern", "state": "refused", "refused": "tern is full"});
            }
        });
        let rows = keys(&inputs);
        assert_eq!(
            (&rows[49].1["name"], &rows[49].1["hue"]),
            (&json!("14 More"), &json!("alert")),
            "eleven refused are among those it stands for, so it isn't muted"
        );
    }

    #[test]
    fn where_only_the_late_are_past_the_cut_the_last_row_wears_the_warning() {
        let inputs = contract::inputs_but(|realm| {
            realm["carry"] = json!({});
            for at in 0..60 {
                let when = format!("2026-12-14T07:00:{at:02}.000Z");
                realm["carry"][format!("s-many{at:02}:{when}")] = json!({"kind": "carry",
                    "at": when, "by": "person", "session": format!("s-many{at:02}"),
                    "address": format!("MANY{at:02}"), "quest": "", "from": "harbour",
                    "to": "tern", "state": "carrying"});
            }
        });
        let rows = keys(&inputs);
        assert_eq!(
            (&rows[49].1["name"], &rows[49].1["hue"]),
            (&json!("11 More"), &json!("warning")),
            "eleven five hours on their way are under it, and none ill"
        );
    }
}
