//! Cells' search: what's typed in, the cells it finds out, fifty at the
//! most. No place lists every cell, so a cell not among those Cells
//! shows is reached by typing, and an ended one too. Each found comes as
//! its whole row, since no watch serves a row for a cell that isn't
//! shown.
//!
//! A cell is found by the start of a word of its name first, then by
//! what names it (its address, quest, folder, machine and repositories),
//! then by the words of what it's for and of the line it tells its
//! peers, matched by the launcher's one matcher (ready-rows' fuzzy).
//! Within each, the better match first, then the one order of cells.
//! A closed orchestrator is no cell and stands in no place but under
//! Networks' fold, so it is found here too, by its name and its title,
//! as today's rows are: its row as Networks rests it, among the cells
//! by how well it is found and after a cell found as well. One whose
//! own cell the same words find, however that cell stands, is listed
//! as that cell and not again as closed; where they find the closed
//! one alone, as when its ended cell goes by another name, it is
//! listed closed. Those the harness lists are matched
//! as it names them, and only the ones found are made in to records,
//! since each record asks the disk of its folders.
//! Nothing is kept between searches: with five thousand cells a search
//! reads each once, and only the fifty it lists are made in to rows.

use std::collections::HashSet;

use ready_rows::fuzzy::{Item, Typed};
use serde_json::{Map, Value, json};

use crate::address::capitals;
use crate::cells_place::PLACE;
use crate::realm::{Cell, Realm};
use crate::{cell_row, mission, networks_place};

/// How many cells an answer lists at the most.
pub const FOUND_MOST: usize = 50;

/// What a cell is found by, the nearest to its name first.
fn found_by(realm: &Realm, cell: &Cell) -> [String; 3] {
    let session = cell.session;
    let presence = session.presence();
    let (title, folder) = session.named();
    let short =
        (realm.known.listed)(session.address()).map_or_else(String::new, |(short, _)| short);
    let repositories: Vec<&str> = presence
        .and_then(|presence| presence.get("trees"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|tree| tree["repo"].as_str())
        .collect();
    let addresses: Vec<&str> = session.addresses().collect();
    let works = presence
        .and_then(|presence| presence["worksOn"].as_str())
        .unwrap_or("");
    [
        format!("{title} {short}"),
        format!(
            "{} {} {folder} {} {}",
            addresses.join(" "),
            session.quest(),
            session.machine(),
            repositories.join(" ")
        ),
        format!("{} {works}", mission::purpose(session)),
    ]
}

/// One thing a search finds.
enum Found<'a> {
    Cell(&'a Cell<'a>),
    /// A closed orchestrator's record (closed.rs).
    Closed(Value),
}

/// What `typed` finds of the closed orchestrators, each by its name
/// and its title, which is as near as a cell's own name. `one` is an
/// orchestrator as the harness lists it, or as its record says it: the
/// two name it alike. One at the own address of a cell `listed` holds
/// is that cell's to be listed as, running, ended or out of reach: an
/// address a cell only lists after its own is a weaker claim, and a
/// cell the words don't find hides nothing.
fn closed_scored(listed: &HashSet<String>, one: &Value, typed: &Typed) -> Option<i32> {
    let said = |field: &str| one[field].as_str().unwrap_or("");
    if listed.contains(&capitals(said("address"))) {
        return None;
    }
    let named = match (said("short"), said("title")) {
        ("", "") => said("address").to_owned(),
        (short, title) => format!("{short} {title}"),
    };
    Item::of(&named).score(typed)
}

/// The closed orchestrators `typed` finds beside the `cells` it found,
/// each with how well.
fn closed_found<'a>(
    realm: &Realm,
    typed: &Typed,
    cells: &[(usize, i32, Found)],
) -> Vec<(usize, i32, Found<'a>)> {
    let listed: HashSet<String> = (cells.iter())
        .filter_map(|(_, _, one)| match one {
            Found::Cell(cell) => Some(capitals(cell.session.address())),
            Found::Closed(_) => None,
        })
        .collect();
    let found = |one: &Value| closed_scored(&listed, one, typed);
    let records = realm.inputs.closed_among(|one| found(one).is_some());
    (records.into_iter())
        .filter_map(|record| Some((0, found(&record["closed"])?, Found::Closed(record))))
        .collect()
}

/// The cells `typed` finds, each with the tier it is found at and how
/// well.
fn cells_found<'a>(realm: &'a Realm, typed: &Typed) -> Vec<(usize, i32, Found<'a>)> {
    (realm.cells().iter())
        .filter_map(|cell| {
            let (tier, score) = found_by(realm, cell)
                .iter()
                .enumerate()
                .find_map(|(tier, text)| Some((tier, Item::of(text).score(typed)?)))?;
            Some((tier, score, Found::Cell(cell)))
        })
        .collect()
}

/// The answer to a search ask, without its id: what its `words` find of
/// Cells, the best first, as the keys of at most `FOUND_MOST` (or the
/// `most` it says, where that's fewer) with each one's row beside them
/// by key, how many were found in all, and the grade the launcher's
/// searches answer with. An ask of another place is refused, saying so.
pub fn answer(realm: &Realm, said: &Value) -> Value {
    let words = said["words"].as_str().unwrap_or("");
    let place = said["place"].as_str().unwrap_or(PLACE);
    if place != PLACE {
        return json!({
            "words": words,
            "error": {"code": "unknown-place", "message": format!("no place {place:?} here")},
        });
    }
    let most = said["most"]
        .as_u64()
        .and_then(|most| usize::try_from(most).ok())
        .filter(|most| *most > 0)
        .map_or(FOUND_MOST, |most| most.min(FOUND_MOST));
    let typed = Typed::of(words);
    let mut found: Vec<(usize, i32, Found)> = Vec::new();
    if !typed.is_empty() {
        found = cells_found(realm, &typed);
        let closed = closed_found(realm, &typed, &found);
        found.extend(closed);
    }
    // A stable sort, so those alike keep the one order of cells, and a
    // closed orchestrator follows a cell found as well.
    found.sort_by(|one, other| one.0.cmp(&other.0).then(other.1.cmp(&one.1)));
    let said = &realm.inputs.words;
    let rows: Vec<Value> = (found.iter().take(most))
        .map(|(_, _, one)| match one {
            Found::Cell(cell) => cell_row::row(realm, cell, PLACE, None),
            Found::Closed(record) => {
                networks_place::rested(&said.agents, &said.places, PLACE, record)
            }
        })
        .collect();
    let keys: Vec<&str> = rows.iter().filter_map(|row| row["key"].as_str()).collect();
    let by_key: Map<String, Value> = rows
        .iter()
        .filter_map(|row| Some((row["key"].as_str()?.to_owned(), row.clone())))
        .collect();
    json!({
        "keys": keys, "rows": by_key, "found": found.len(),
        "grade": if keys.is_empty() { 3 } else { 0 }, "words": words,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract;

    /// What typing `words` in Cells finds of the contract's realm, by
    /// address, with how many it found in all.
    fn finds(words: &str) -> (Vec<String>, u64) {
        let inputs = contract::inputs();
        let now = contract::now_ms();
        let answer = inputs.knowing(0, |known| {
            answer(
                &Realm::of(&inputs, known, now),
                &json!({"ask": "search", "place": "cells", "words": words}),
            )
        });
        let keys = answer["keys"]
            .as_array()
            .expect("an answer lists keys")
            .iter()
            .filter_map(Value::as_str)
            .filter_map(|key| key.rsplit(':').next())
            .map(str::to_owned)
            .collect();
        (keys, answer["found"].as_u64().unwrap_or(0))
    }

    #[test]
    fn a_cell_is_found_by_its_name_before_what_names_it_before_what_it_is_for() {
        assert_eq!(
            finds("reef").0,
            ["REEF01", "REEF02"],
            "two named for the reef, in the one order"
        );
        assert_eq!(
            finds("lamp").0,
            ["LAMP01", "LAMP02"],
            "one named for the lamp, once, before one whose address says it"
        );
        assert_eq!(finds("slip").0, ["DORY01"], "by what it works on");
        assert_eq!(finds("tern").0, ["KELP01"], "by its machine");
        assert_eq!(
            finds("oldc").0,
            ["OLDC01"],
            "an ended cell too, by its address"
        );
        assert_eq!(finds("kelp").1, 7, "every cell in a folder is found by it");
        assert_eq!(finds("  ").1, 0, "nothing typed finds nothing");
        assert_eq!(
            finds("zzz").0,
            Vec::<String>::new(),
            "nor does a word of none"
        );
    }

    #[test]
    fn a_closed_orchestration_is_found_by_its_name_and_its_title_as_it_rests() {
        let mut inputs = contract::inputs();
        inputs.orchestrators = Some(json!({"orchestrators": [
            {"quest": "QEST-MOORNG", "address": "MOORNG", "title": "Winter Moorings",
                "short": "Lamplight"},
            {"quest": "QEST-20261201-TIDE01", "address": "TIDE01", "title": "Tide Tables",
                "short": "Tides"},
        ]}));
        inputs.knowing(0, |known| {
            let realm = Realm::of(&inputs, known, contract::now_ms());
            let found = |words: &str| answer(&realm, &json!({"place": "cells", "words": words}));
            let by_name = found("lamplight");
            assert_eq!(by_name["keys"], json!(["row:cells:closed:MOORNG"]));
            let row = &by_name["rows"]["row:cells:closed:MOORNG"];
            assert_eq!(
                (&row["place"], &row["kind"], &row["name"], &row["thing"]),
                (
                    &json!("cells"),
                    &json!("closed-orchestrator"),
                    &json!("Lamplight"),
                    &json!("orchestrator:MOORNG")
                ),
                "its row as Networks rests it, keyed under Cells: {row}"
            );
            assert_eq!(
                (&row["side"][0]["said"], &row["held"]["closed"]["quest"]),
                (&json!("closed"), &json!("QEST-MOORNG")),
                "saying it is closed, with the record the shell reopens it from"
            );
            assert_eq!(
                found("moorings")["keys"],
                json!(["row:cells:closed:MOORNG"]),
                "by its title too"
            );
            let lamps: Vec<String> = (found("lamp")["keys"].as_array().into_iter().flatten())
                .filter_map(|key| Some(key.as_str()?.rsplit(':').next()?.to_owned()))
                .collect();
            assert_eq!(
                lamps,
                ["LAMP01", "MOORNG", "LAMP02"],
                "among the cells by how well it is found: before one found by its address"
            );
            assert_eq!(
                found("tides")["keys"],
                json!(["row:cells:cell:TIDE01"]),
                "an orchestrator whose session runs is its cell, never one closed"
            );
        });
    }

    #[test]
    fn a_closed_orchestrator_follows_a_cell_found_as_well_and_is_never_its_own_cell_twice() {
        // The ended cell lists the closed one's address after its own,
        // which is no claim to be it.
        let mut inputs = contract::inputs_but(|realm| {
            realm["session"]["s-oldc01"]["presence"]["addresses"] = json!(["OLDC01", "BEACON"]);
        });
        // One named letter for letter as a cell is, so the two are
        // found as well as each other; one whose ended session the
        // realm still holds, with a title its cell doesn't go by; and
        // one the harness gives no name.
        inputs.orchestrators = Some(json!({"orchestrators": [
            {"quest": "QEST-BEACON", "address": "BEACON", "title": "", "short": "Light the Beacon"},
            {"quest": "QEST-20261101-OLDC01", "address": "OLDC01", "title": "Winter Stores",
                "short": "Old Charts"},
            {"quest": "QEST-NONAME", "address": "NONAME"},
        ]}));
        inputs.knowing(0, |known| {
            let realm = Realm::of(&inputs, known, contract::now_ms());
            let found = |words: &str| answer(&realm, &json!({"place": "cells", "words": words}));
            assert_eq!(
                found("light the beacon")["keys"],
                json!(["row:cells:cell:LAMP02", "row:cells:closed:BEACON"]),
                "the cell first, of two found alike"
            );
            let charts = found("old charts");
            assert_eq!(
                (&charts["keys"], &charts["found"]),
                (&json!(["row:cells:cell:OLDC01"]), &json!(1)),
                "one whose ended cell the words find is listed once, as its cell"
            );
            assert_eq!(
                found("winter stores")["keys"],
                json!(["row:cells:closed:OLDC01"]),
                "by words its cell doesn't go by it is still found, as closed"
            );
            assert_eq!(
                found("noname")["keys"],
                json!(["row:cells:closed:NONAME"]),
                "one with no name is found by its address"
            );
        });
    }

    #[test]
    fn only_the_closed_orchestrators_asked_for_are_made_in_to_records() {
        let mut inputs = contract::inputs();
        inputs.orchestrators = Some(json!({"orchestrators": [
            {"quest": "QEST-MOORNG", "address": "MOORNG", "title": "Winter Moorings"},
            {"quest": "QEST-BEACON", "address": "BEACON", "title": "Light the Beacon"},
        ]}));
        let made = |wanted: &dyn Fn(&Value) -> bool| -> Vec<Value> {
            (inputs.closed_among(wanted).iter())
                .map(|record| record["closed"]["address"].clone())
                .collect()
        };
        assert_eq!(made(&|_| true), [json!("MOORNG"), json!("BEACON")]);
        assert_eq!(
            made(&|one| one["address"] == "BEACON"),
            [json!("BEACON")],
            "only the one asked for is made in to a record"
        );
        assert_eq!(
            made(&|_| false),
            Vec::<Value>::new(),
            "and none asked for makes none"
        );
    }

    #[test]
    fn an_answer_holds_each_found_cells_row_and_refuses_another_place() {
        let inputs = contract::inputs();
        let now = contract::now_ms();
        inputs.knowing(0, |known| {
            let realm = Realm::of(&inputs, known, now);
            let found = answer(&realm, &json!({"place": "cells", "words": "void"}));
            assert_eq!(found["keys"], json!(["row:cells:cell:VOID01"]));
            assert_eq!(
                found["rows"]["row:cells:cell:VOID01"]["name"], "The Void",
                "its row comes with the answer"
            );
            assert_eq!(
                (&found["grade"], &found["words"]),
                (&json!(0), &json!("void"))
            );
            let none = answer(&realm, &json!({"place": "cells", "words": "zzz"}));
            assert_eq!(none["grade"], 3, "nothing found grades as nothing");
            let other = answer(&realm, &json!({"place": "quests", "words": "void"}));
            assert_eq!(other["error"]["code"], "unknown-place");
        });
    }
}
