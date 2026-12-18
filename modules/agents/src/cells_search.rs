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
//! one alone, as when its ended cell goes by another name, or find its
//! cell past those the answer lists, it is listed closed. Those the harness lists are matched
//! as it names them, and only the ones found are made in to records,
//! since each record asks the disk of its folders.
//! With five thousand cells a search reads each once, and only the fifty
//! it lists are made in to rows. Between searches only what each cell
//! is found by is kept, made ready to match (readied.rs), so a letter
//! typed scores the cells and makes none of their texts again.

mod readied;

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, PoisonError};

use ready_rows::fuzzy::{Item, Typed};
use serde_json::{Map, Value, json};

use crate::address::{capitals, shaped};
use crate::cells_place::PLACE;
use crate::closed::Resume;
use crate::inputs::Inputs;
use crate::realm::{Cell, Realm};
use crate::session::Session;
use crate::{cell_row, closed, mission, networks_place};

pub use self::readied::Readied;

/// How many cells an answer lists at the most.
pub const FOUND_MOST: usize = 50;

/// What a cell is found by, the nearest to its name first; `short` is
/// the short name the harness lists it by, or "", and `called` what its
/// machine is called, said so or not (called.rs), or "", which finds it
/// as its machine's whole name does.
fn found_by(cell: &Cell, (short, called): (&str, &str)) -> [String; 3] {
    let session = cell.session;
    let presence = session.presence();
    let (title, folder) = session.named();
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
    let machine = session.machine();
    let called = Some(called).filter(|called| *called != machine);
    [
        format!("{title} {short}"),
        format!(
            "{} {} {folder} {} {machine} {}",
            addresses.join(" "),
            session.quest(),
            called.unwrap_or(""),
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

/// One thing found, with the tier it is found at and how well.
type Hit<'a> = (usize, i32, Found<'a>);

/// The better found first: the nearer tier, then the better match.
fn best_first(one: &Hit, other: &Hit) -> Ordering {
    one.0.cmp(&other.0).then(other.1.cmp(&one.1))
}

/// What a closed orchestrator is found by: its name and its title, which
/// is as near as a cell's own name. `one` is an orchestrator as the
/// harness lists it, or as its record says it: the two name it alike.
fn closed_named(one: &Value) -> String {
    let said = |field: &str| one[field].as_str().unwrap_or("");
    match (said("short"), said("title")) {
        ("", "") => said("address").to_owned(),
        (short, title) => format!("{short} {title}"),
    }
}

/// How well `typed` finds the closed orchestrator `one`.
fn closed_scored(one: &Value, typed: &Typed) -> Option<i32> {
    Item::of(&closed_named(one)).score(typed)
}

/// Which of the closed orchestrators `scored` (each its address in
/// capitals and how well it is found) are listed closed beside the
/// `cells` found, best first, where the answer lists `most`: all but
/// one whose own cell is among those listed. Running, ended or out of
/// reach, that cell is what it is listed as; an address a cell only
/// lists after its own is a weaker claim, and a cell the words don't
/// find, or find past the cut, hides nothing. A closed one kept comes
/// ahead of the cells found less well and so can put one past the cut,
/// whose own closed one is then kept too: worked through until none
/// moves, which is soon, since each round only keeps more.
fn kept(scored: &[(String, i32)], cells: &[Hit], most: usize) -> HashMap<String, i32> {
    let own = |one: &Found| match one {
        Found::Cell(cell) => capitals(cell.session.address()),
        Found::Closed(_) => String::new(),
    };
    let mut kept: HashMap<String, i32> = HashMap::new();
    loop {
        // A closed one is found at the nearest tier, and follows a
        // cell found as well.
        let ahead = |tier: usize, score: i32| {
            let better = |other: &&i32| tier > 0 || **other > score;
            kept.values().filter(better).count()
        };
        let listed: HashSet<String> = (cells.iter().take(most).enumerate())
            .filter(|(at, (tier, score, _))| at + ahead(*tier, *score) < most)
            .map(|(_, (_, _, one))| own(one))
            .collect();
        let next: HashMap<String, i32> = (scored.iter())
            .filter(|(address, _)| !listed.contains(address))
            .cloned()
            .collect();
        if next.len() == kept.len() {
            return next;
        }
        kept = next;
    }
}

/// The addresses of the `most` of the closed orchestrators `kept` that
/// an answer lists first: the best found, then as closed.rs orders the
/// records it makes, the last live first (`last_live`, by quest) and
/// then as the harness `listed` them. So the ones made in to records
/// are the ones an answer of them all would lead with, and no more
/// than it can list, however many are found as well as each other.
fn nearest(
    listed: &[Value],
    kept: &HashMap<String, i32>,
    last_live: impl Fn(&str) -> i64,
    most: usize,
) -> HashSet<String> {
    let mut ranked: Vec<(i32, i64, usize, String)> = (listed.iter().enumerate())
        .filter_map(|(given, one)| {
            let address = capitals(one["address"].as_str()?);
            let score = *kept.get(&address)?;
            let quest = one["quest"].as_str().unwrap_or("");
            Some((score, last_live(quest), given, address))
        })
        .collect();
    ranked.sort_unstable_by(|one, other| (other.0, other.1, one.2).cmp(&(one.0, one.1, other.2)));
    (ranked.into_iter().take(most))
        .map(|(.., address)| address)
        .collect()
}

/// The orchestrators the harness lists, or none.
fn listed(inputs: &Inputs) -> &[Value] {
    (inputs.orchestrators.as_ref())
        .and_then(|said| said.get("orchestrators")?.as_array())
        .map_or(&[][..], Vec::as_slice)
}

/// The closed orchestrators `typed` finds, each its address in capitals
/// and how well it is found, each name made ready as `readied` keeps
/// it.
fn closed_scores(realm: &Realm, typed: &Typed, readied: &mut Readied) -> Vec<(String, i32)> {
    let inputs = realm.inputs;
    let listed = listed(inputs);
    readied.closed_within(listed.len());
    // Closed as closed.rs has it: one whose session runs or is parked
    // is no closed one, and is counted as none.
    let live = closed::live(inputs.sessions.records().map(|(_, one)| Session(one)));
    (listed.iter())
        .filter_map(|one| {
            let address = one["address"].as_str()?;
            if !shaped(address) || live.contains(address) {
                return None;
            }
            Some((capitals(address), readied.closed_scored(one, typed)?))
        })
        .collect()
}

/// The closed orchestrators `typed` finds (`scored`, by `closed_scores`)
/// that are listed closed beside the `cells` it found, best first, and
/// how many an answer of every row would list, which is the same
/// however many rows are asked for: those whose own cell the words
/// don't find. Only those that can come within the `most` the answer
/// lists are made in to records, since each record asks the disk of its
/// folders.
fn closed_found<'a>(
    realm: &Realm,
    (typed, scored): (&Typed, &[(String, i32)]),
    cells: &[Hit],
    most: usize,
) -> (Vec<Hit<'a>>, usize) {
    let inputs = realm.inputs;
    let listed = listed(inputs);
    let rested = kept(scored, cells, usize::MAX).len();
    let kept = kept(scored, cells, most);
    // None kept at this cut means none rested at any: a wider cut
    // only drops more, each beside its own cell listed.
    if kept.is_empty() {
        return (Vec::new(), rested);
    }
    // When each quest was last live, read once for all that are kept.
    let lived: HashMap<&str, i64> = (inputs.quests.records())
        .filter_map(|(_, one)| Some((one["id"].as_str()?, Resume::of(one).at)))
        .collect();
    let last_live = |quest: &str| lived.get(quest).copied().unwrap_or(0);
    let near = nearest(listed, &kept, last_live, most);
    let wanted = |one: &Value| {
        let address = one["address"].as_str().map(capitals);
        address.is_some_and(|address| near.contains(&address))
    };
    let made = (inputs.closed_among(wanted).into_iter())
        .filter_map(|record| {
            let score = closed_scored(&record["closed"], typed)?;
            Some((0, score, Found::Closed(record)))
        })
        .collect();
    (made, rested)
}

/// The answer to a search ask as [`answer_keeping`] gives it, keeping
/// nothing for the next.
pub fn answer(realm: &Realm, said: &Value) -> Value {
    answer_keeping(realm, said, &Mutex::new(Readied::default()))
}

/// The answer to a search ask, without its id: what its `words` find of
/// Cells, the best first, as the keys of at most `FOUND_MOST` (or the
/// `most` it says, where that's fewer) with each one's row beside them
/// by key, how many were found in all, and the grade the launcher's
/// searches answer with. An ask of another place is refused, saying so.
/// What each cell is found by is read from `readied` and kept there,
/// held only while the cells are scored: no row is made holding it.
pub fn answer_keeping(realm: &Realm, said: &Value, readied: &Mutex<Readied>) -> Value {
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
    let (mut found, mut total): (Vec<Hit>, usize) = (Vec::new(), 0);
    if !typed.is_empty() {
        // Stable sorts, so those alike keep the one order of cells, and
        // a closed orchestrator follows a cell found as well.
        let scored = {
            let mut readied = readied.lock().unwrap_or_else(PoisonError::into_inner);
            found = readied.cells_found(realm, &typed);
            closed_scores(realm, &typed, &mut readied)
        };
        found.sort_by(best_first);
        let (closed, rested) = closed_found(realm, (&typed, &scored), &found, most);
        total = found.len() + rested;
        found.extend(closed);
        found.sort_by(best_first);
    }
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
        "keys": keys, "rows": by_key, "found": total,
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
        assert_eq!(finds("tern").0, ["KELP01"], "by its machine's whole name");
        assert_eq!(
            finds("petrel").0,
            ["KELP01"],
            "and by what that machine's node calls it, which its rows say"
        );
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
    fn a_closed_orchestrator_is_listed_after_a_cell_found_as_well_and_not_beside_its_own() {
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
                found("beacon")["keys"],
                json!([
                    "row:cells:cell:LAMP02",
                    "row:cells:closed:BEACON",
                    "row:cells:cell:OLDC01"
                ]),
                "a cell found that only lists its address after its own hides no closed one"
            );
            assert_eq!(
                found("noname")["keys"],
                json!(["row:cells:closed:NONAME"]),
                "one with no name is found by its address"
            );
        });
    }

    /// What `words` find of `inputs` where the answer lists `most`.
    fn asked(inputs: &crate::inputs::Inputs, words: &str, most: u64) -> Value {
        inputs.knowing(0, |known| {
            let realm = Realm::of(inputs, known, contract::now_ms());
            answer(
                &realm,
                &json!({"place": "cells", "words": words, "most": most}),
            )
        })
    }

    #[test]
    fn a_closed_one_kept_can_put_another_cell_past_the_cut_whose_own_is_then_kept() {
        let mut inputs = contract::inputs_but(|realm| {
            let mut twin = realm["session"]["s-oldc01"].clone();
            twin["presence"]["addresses"] = json!(["OLDC02"]);
            twin["presence"]["session"] = json!("s-oldc02");
            realm["session"]["s-oldc02"] = twin;
        });
        // The two ended cells, each found by its address, in the one
        // order of cells.
        let cells = asked(&inputs, "oldc", 3)["keys"].clone();
        let address = |at: usize| {
            let key = cells[at].as_str().unwrap_or("");
            key.rsplit(':').next().unwrap_or("").to_owned()
        };
        let (first, second) = (address(0), address(1));
        // Each one's closed orchestrator and one more, all found alike
        // by a name, which is nearer than an address.
        inputs.orchestrators = Some(json!({"orchestrators": [
            {"quest": "QEST-FIRST", "address": first, "title": "Oldc Stores"},
            {"quest": "QEST-ANNEXE", "address": "ANNEXE", "title": "Oldc Annexe"},
            {"quest": "QEST-SECOND", "address": second, "title": "Oldc Garret"},
        ]}));
        let wide = asked(&inputs, "oldc", 3);
        assert_eq!(
            (&wide["keys"], &wide["found"]),
            (
                &json!([
                    "row:cells:closed:ANNEXE",
                    format!("row:cells:cell:{first}"),
                    format!("row:cells:cell:{second}")
                ]),
                &json!(3)
            ),
            "with room for both cells each is listed as its cell"
        );
        let narrow = asked(&inputs, "oldc", 2);
        assert_eq!(
            (&narrow["keys"], &narrow["found"]),
            (
                &json!([
                    format!("row:cells:closed:{first}"),
                    "row:cells:closed:ANNEXE"
                ]),
                &json!(3)
            ),
            "the one kept puts the second cell past the cut, whose closed one puts the first \
             past it too: each is then found closed, and as many are found as with room"
        );
    }

    #[test]
    fn a_closed_one_comes_ahead_of_a_cell_found_by_its_name_only_where_found_better() {
        let mut inputs = contract::inputs();
        // OLDC01's ended cell is named «Old Charts», so "chart" begins a
        // word of its name; each of these says the word whole, which is
        // found better.
        inputs.orchestrators = Some(json!({"orchestrators": [
            {"quest": "QEST-20261101-OLDC01", "address": "OLDC01", "title": "Chart Annex"},
            {"quest": "QEST-CHARTR", "address": "CHARTR", "title": "Chart Room"},
            {"quest": "QEST-CHARTL", "address": "CHARTL", "title": "Chart Loft"},
        ]}));
        // REEF01's cell says the word whole too and leads; a cell is
        // listed ahead of a closed one found as well.
        let wide = asked(&inputs, "chart", 4);
        let narrow = asked(&inputs, "chart", 3);
        assert_eq!(
            (
                &wide["keys"],
                &narrow["keys"],
                (&wide["found"], &narrow["found"])
            ),
            (
                &json!([
                    "row:cells:cell:REEF01",
                    "row:cells:closed:CHARTR",
                    "row:cells:closed:CHARTL",
                    "row:cells:cell:OLDC01"
                ]),
                &json!([
                    "row:cells:cell:REEF01",
                    "row:cells:closed:OLDC01",
                    "row:cells:closed:CHARTR"
                ]),
                (&json!(8), &json!(8))
            ),
            "the two found better come ahead of its cell, which a cut of four still lists; \
             a cut of three puts it past, so it is listed closed, and as many are found"
        );
    }

    #[test]
    fn of_closed_ones_found_alike_the_last_live_are_made_and_listed_first() {
        let mut inputs = contract::inputs();
        inputs.orchestrators = Some(json!({"orchestrators": [
            {"quest": "QEST-EBB1", "address": "EBB001", "title": "Ebb Tide One"},
            {"quest": "QEST-EBB2", "address": "EBB002", "title": "Ebb Tide Two"},
            {"quest": "QEST-EBB3", "address": "EBB003", "title": "Ebb Tide Three"},
        ]}));
        inputs.quests.took(&json!({"records": [
            {"key": "quest:QEST-EBB2", "id": "QEST-EBB2",
                "resume": {"at": "2026-12-13T09:00:00.000Z"}},
            {"key": "quest:QEST-EBB3", "id": "QEST-EBB3",
                "resume": {"at": "2026-12-14T09:00:00.000Z"}},
        ]}));
        let found = asked(&inputs, "ebb", 2);
        assert_eq!(
            (&found["keys"], &found["found"]),
            (
                &json!(["row:cells:closed:EBB003", "row:cells:closed:EBB002"]),
                &json!(3)
            ),
            "the last live first, as Networks rests them; one never live comes last"
        );
        let made = inputs.knowing(0, |known| {
            let realm = Realm::of(&inputs, known, contract::now_ms());
            let typed = Typed::of("ebb");
            let scored = closed_scores(&realm, &typed, &mut Readied::default());
            let (made, rested) = closed_found(&realm, (&typed, &scored), &[], 2);
            (made.len(), rested)
        });
        assert_eq!(
            made,
            (2, 3),
            "of the three found, only the two the answer lists are made in to records"
        );
    }

    #[test]
    fn an_orchestrator_whose_session_runs_or_that_says_no_address_is_none_closed() {
        let mut inputs = contract::inputs();
        inputs.orchestrators = Some(json!({"orchestrators": [
            {"quest": "QEST-ZEBRA", "address": "TIDE01", "title": "Zebra Crossing"},
            {"quest": "QEST-STRIPE", "address": "not an address", "title": "Zebra Stripes"},
        ]}));
        let found = asked(&inputs, "zebra", 50);
        assert_eq!(
            (&found["keys"], &found["found"]),
            (&json!([]), &json!(0)),
            "neither is listed, and neither is counted as found"
        );
    }

    #[test]
    fn no_more_closed_ones_are_made_than_an_answer_lists_though_found_alike() {
        let listed = json!([
            {"address": "ebb001", "quest": "QEST-1"},
            {"address": "EBB002", "quest": "QEST-2"},
            {"address": "EBB003", "quest": "QEST-3"},
            {"address": "EBB004", "quest": "QEST-4"},
            {"address": "EBB005", "quest": "QEST-5"},
        ]);
        let listed = listed.as_array().map_or(&[][..], Vec::as_slice);
        let kept: HashMap<String, i32> = [
            ("EBB001", 10),
            ("EBB002", 10),
            ("EBB003", 10),
            ("EBB004", 20),
        ]
        .into_iter()
        .map(|(address, score)| (address.to_owned(), score))
        .collect();
        let last_live = |quest: &str| if quest == "QEST-3" { 9 } else { 0 };
        let made = |most: usize| {
            let mut made: Vec<String> = nearest(listed, &kept, last_live, most)
                .into_iter()
                .collect();
            made.sort_unstable();
            made
        };
        assert_eq!(
            (made(2), made(3), made(9)),
            (
                vec!["EBB003".to_owned(), "EBB004".to_owned()],
                vec![
                    "EBB001".to_owned(),
                    "EBB003".to_owned(),
                    "EBB004".to_owned()
                ],
                vec![
                    "EBB001".to_owned(),
                    "EBB002".to_owned(),
                    "EBB003".to_owned(),
                    "EBB004".to_owned()
                ],
            ),
            "the best found, then the last live, then as the harness lists them; none not kept"
        );
    }

    #[test]
    fn a_closed_orchestrator_whose_cell_falls_past_the_cut_is_listed_closed() {
        let mut inputs = contract::inputs();
        // Two closed ones whose names say an address. The words find
        // OLDC01's ended cell by that address, which is less near than
        // either's name, so both closed ones come ahead of it.
        inputs.orchestrators = Some(json!({"orchestrators": [
            {"quest": "QEST-20261101-OLDC01", "address": "OLDC01", "title": "Oldc01 Stores"},
            {"quest": "QEST-ARCHIV", "address": "ARCHIV", "short": "Oldc01 Archive"},
        ]}));
        inputs.knowing(0, |known| {
            let realm = Realm::of(&inputs, known, contract::now_ms());
            let found = |most: u64| {
                answer(
                    &realm,
                    &json!({"place": "cells", "words": "oldc01", "most": most}),
                )
            };
            let within = found(2);
            assert_eq!(
                (&within["keys"], &within["found"]),
                (
                    &json!(["row:cells:closed:ARCHIV", "row:cells:cell:OLDC01"]),
                    &json!(2)
                ),
                "its cell within the cut is what it is listed as"
            );
            let past = found(1);
            assert_eq!(
                (&past["keys"], &past["found"]),
                (&json!(["row:cells:closed:OLDC01"]), &json!(2)),
                "its cell past the cut hides nothing, so it is found closed, the first of the \
                 two found alike as the harness lists them; as many are found as with room"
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
