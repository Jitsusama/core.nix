//! The cases of `cell_page.rs`, in a file of their own so the two stay
//! short enough to read: a page as the contract writes it, what it lists
//! at the most, those it started, what holds a stuck cell, a quest held
//! to an id's shape, and an answer leading its drawer.

use super::*;
use crate::contract;

#[test]
fn a_cells_page_is_made_as_the_contract_writes_it() {
    let drawers = ["drawer:cell:TIDE01", "drawer:cell:TIDE01:plan"];
    contract::holds("cell/TIDE01", &drawers);
}

// It read «on heron · cell», the kind of thing he knew he had opened and
// not the address he would type to reach it.
#[test]
fn a_drawers_eyebrow_is_its_address_then_its_machine_as_written_or_its_address_alone() {
    const DRAWN: &str = "drawer:cell:TIDE01";
    let eyebrow = |inputs: &crate::inputs::Inputs| {
        let drawn = contract::made_of(inputs, "cell/TIDE01", &[DRAWN])[DRAWN]["drawer"].clone();
        (drawn["eyebrow"].clone(), drawn["eyebrowNames"].clone())
    };
    assert_eq!(
        eyebrow(&contract::inputs()),
        (json!("TIDE01 \u{b7} heron"), json!(true)),
        "two names from the world, which the shell sets as written"
    );
    let nowhere = contract::inputs_but(|realm| {
        realm["session"]["s-tide01"]["machine"] = Value::Null;
    });
    assert_eq!(
        eyebrow(&nowhere),
        (json!("TIDE01"), json!(true)),
        "its address alone where no machine is known, with no dot left over"
    );
}

#[test]
fn a_page_lists_twelve_networks_and_folds_the_rest_to_their_own_place() {
    let inputs = contract::inputs_but(|realm| {
        for at in 0..20 {
            let name = format!("repo.extra{at:02}");
            realm["network"][&name] = json!({"name": name, "shape": "repo",
                "short": name, "cells": ["TIDE01"]});
        }
    });
    let page = contract::made_of(&inputs, "cell/TIDE01", &[]);
    let under = |kind: &str| {
        let listed = page.values().filter(|record| {
            let row = &record["row"];
            row["kind"] == kind && row["parent"] == "row:cell/TIDE01:networks"
        });
        listed.map(|record| &record["row"]).collect::<Vec<_>>()
    };
    assert_eq!(
        under("network").len(),
        LISTED_MOST,
        "of twenty-three networks holding it the page lists twelve"
    );
    let folds = under("fold");
    assert_eq!(folds.len(), 1, "and one row stands for the rest");
    assert_eq!(
        (&folds[0]["name"], &folds[0]["acts"][0]["to"]),
        (&json!("11 More"), &json!("cell/TIDE01/networks")),
        "counting them, a step in to the place that lists them all"
    );
    let part = &page["row:cell/TIDE01:networks"]["row"]["side"];
    assert_eq!(
        part[1]["said"], "22 more",
        "the part still counts every one"
    );
    let all = contract::made_of(&inputs, "cell/TIDE01/networks", &[]);
    assert_eq!(all.len(), 23, "its place lists every network holding it");
    assert!(
        all.values().all(|record| {
            let row = &record["row"];
            row["depth"] == 0
                && row.get("parent").is_none()
                && row["place"] == "cell/TIDE01/networks"
        }),
        "each a row of that place, under nothing"
    );
    let few = contract::made("cell/TIDE01", &[]);
    assert!(
        !few.contains_key("row:cell/TIDE01:networks:rest"),
        "a cell in three networks has no fold of them"
    );
    assert!(
        contract::made("cell/TIDE01/cells", &[]).is_empty(),
        "and no other list is a place under a cell's page"
    );
}

/// The Cells part of TIDE01's page.
const CELLS: &str = "row:cell/TIDE01:cells";

/// The rows of those TIDE01 started on its `page`, under Cells, in
/// their order: where each stands in it, its kind, and the address of
/// its cell, or for the fold its name.
fn it_started(page: &std::collections::BTreeMap<String, Value>) -> Vec<(i64, String, String)> {
    let mut rows: Vec<(i64, String, String)> = page
        .iter()
        .filter(|(key, _)| key.starts_with("row:cell/TIDE01:started:"))
        .map(|(_, record)| &record["row"])
        .filter(|row| row["parent"] == CELLS && row["depth"] == 1)
        .map(|row| {
            let said = |field: &str| row.pointer(field).and_then(Value::as_str);
            (
                row["order"].as_i64().unwrap_or(0),
                said("/kind").unwrap_or("").to_owned(),
                said("/held/address")
                    .or(said("/name"))
                    .unwrap_or("")
                    .to_owned(),
            )
        })
        .collect();
    rows.sort();
    rows
}

#[test]
fn those_a_cell_started_are_listed_under_a_heading_of_their_own() {
    let few = contract::made("cell/TIDE01", &[]);
    let order = |id: &str| few[&format!("row:cell/TIDE01:{id}")]["row"]["order"].as_i64();
    let heading = &few["row:cell/TIDE01:heading:started"]["row"];
    assert_eq!(
        (&heading["kind"], &heading["name"], &heading["parent"]),
        (&json!("heading"), &json!("Started"), &json!(CELLS)),
        "those it started stand under a heading of their own"
    );
    assert!(
        order("started-by") < order("heading:started"),
        "after who started it"
    );
    let listed = it_started(&few);
    assert_eq!(
        (listed.iter())
            .map(|(_, kind, address)| (kind.as_str(), address.as_str()))
            .collect::<Vec<_>>(),
        [("cell", "NETS01"), ("cell", "REEF02")],
        "each live cell it orchestrates a cell's row, in the one order of cells, \
         apart from the same cell where it talks with it"
    );
    assert!(
        listed
            .iter()
            .all(|(at, ..)| Some(*at) > order("heading:started")),
        "under their heading"
    );
    let row = &few["row:cell/TIDE01:started:NETS01"]["row"];
    assert!(
        (row["acts"].as_array().into_iter().flatten())
            .any(|act| act["key"] == "verb:more" && act["to"] == "cell/NETS01"),
        "a door to that cell's page: {row}"
    );
    assert!(
        contract::made("cell/REEF02", &[])
            .keys()
            .all(|key| !key.contains(":started:") && !key.ends_with("heading:started")),
        "one that started none has no heading of them"
    );
    assert!(
        contract::made("cell/REEF02/started", &[]).is_empty(),
        "nor a place of them"
    );
}

#[test]
fn who_started_a_cell_is_the_cell_its_record_names_else_him_else_its_orchestrator() {
    let by = |address: &str| {
        let page = contract::made(&format!("cell/{address}"), &[]);
        page[&format!("row:cell/{address}:started-by")]["row"]["side"][0]["said"].clone()
    };
    assert_eq!(
        (by("TIDE01"), by("REEF02"), by("SKIF01")),
        (json!("you"), json!("Tide Tables"), json!("\u{2026}")),
        "him where the node read him asking; else the cell its presence says orchestrates it; \
         else unread"
    );
    let inputs = contract::inputs_but(|realm| {
        realm["session"]["s-reef02"]["started_by"] = json!("reef02");
        realm["session"]["s-nets01"]["presence"]["orchestratedBy"] = json!("nets01");
        for (session, started, leads) in [
            ("s-lamp02", "joel", "TIDE01"),
            ("s-chan01", "not an address", "TIDE01"),
            ("s-kelp01", "", "TIDE01"),
            ("s-hlog01", "", "Joel"),
            ("s-dory01", "", "you"),
            ("s-skif01", "", "person"),
            ("s-lamp01", "", "TIDE01"),
        ] {
            realm["session"][session]["started_by"] = json!(started);
            realm["session"][session]["presence"]["orchestratedBy"] = json!(leads);
        }
        realm["session"]["s-lamp01"]["asked_by"] = json!("person");
        realm["session"]["s-kelp01"]["made_by"] = json!("person");
        realm["session"]["s-void01"]["asked_by"] = json!({"cell": "REEF02"});
        realm["session"]["s-void01"]["presence"]["orchestratedBy"] = json!("TIDE01");
    });
    let by = |address: &str| {
        let page = contract::made_of(&inputs, &format!("cell/{address}"), &[]);
        page[&format!("row:cell/{address}:started-by")]["row"]["side"][0]["said"].clone()
    };
    assert_eq!(
        (by("REEF02"), by("NETS01")),
        (json!("Tide Tables"), json!("\u{2026}")),
        "no cell starts itself: its own address is passed over, in any case"
    );
    assert_eq!(
        (by("LAMP02"), by("CHAN01"), by("KELP01"), by("HLOG01")),
        (
            json!("JOEL"),
            json!("\u{2026}"),
            json!("Tide Tables"),
            json!("\u{2026}")
        ),
        "the record's starter names a cell and reads as him in no spelling; a word of the \
         book's of no address's shape names nobody, its orchestrator not standing in; one \
         whose maker alone says the person falls to its orchestrator; and a presence, the \
         session's own writing, can't say he started it"
    );
    assert_eq!(
        (by("DORY01"), by("SKIF01"), by("LAMP01"), by("VOID01")),
        (
            json!("YOU"),
            json!("\u{2026}"),
            json!("you"),
            json!("Reef Survey")
        ),
        "an address no cell goes by is said in capitals, never as the word for him; a \
         presence saying person names nobody; and the node's reading, of him or of a cell, \
         stands over what the presence names"
    );
}

/// What Tide Tables' page says started it, its record first changed.
fn tide_started_by(change: &dyn Fn(&mut Value)) -> Value {
    let inputs = contract::inputs_but(|realm| change(&mut realm["session"]["s-tide01"]));
    let page = contract::made_of(&inputs, "cell/TIDE01", &[]);
    page["row:cell/TIDE01:started-by"]["row"]["side"][0]["said"].clone()
}

/// The same with the node reading `asker` as who asked and its presence
/// claiming Keep the Lamp Lit as its orchestrator, so what an asker or
/// a starter falls to shows.
fn tide_asked_by(asker: &Value, more: &dyn Fn(&mut Value)) -> Value {
    tide_started_by(&|one| {
        one["asked_by"] = asker.clone();
        one["presence"]["orchestratedBy"] = json!("LAMP01");
        more(one);
    })
}

#[test]
fn a_cell_the_node_read_asking_is_named_and_one_that_cant_be_names_nobody() {
    let tide = tide_started_by;
    let asked = |asker: Value, more: &dyn Fn(&mut Value)| tide_asked_by(&asker, more);
    let as_is = |_: &mut Value| {};
    assert_eq!(
        (
            tide(&|one| one["started_by"] = json!("REEF02")),
            asked(json!({"cell": "KELP01"}), &|one| one["started_by"] =
                json!("REEF02")),
            asked(json!({"cell": "KELP01"}), &as_is),
            asked(json!({"cell": "kelp01"}), &as_is),
        ),
        (
            json!("Reef Survey"),
            json!("Reef Survey"),
            json!("Kelp Count"),
            json!("Kelp Count")
        ),
        "a cell the book names is said over him, and over another cell the node read \
         asking; and the cell the node read asking is said over the orchestrator the \
         presence claims, in whatever case the node wrote its address"
    );
    let unnamed = [
        json!({"cell": "ABCDEFGHIJKLM"}),
        json!({"cell": "REEF02", "machine": "kestrel"}),
        json!({"cell": 7}),
        json!("Person"),
        json!(["cell", "REEF02"]),
    ];
    for asker in unnamed {
        assert_eq!(
            asked(asker.clone(), &as_is),
            json!("\u{2026}"),
            "an asker the node said that the page can name nobody from ({asker}), one past \
             an address's length or of a shape or spelling a later node writes, names \
             nobody: the presence's orchestrator doesn't stand in for the node's word"
        );
    }
    assert_eq!(
        (
            asked(json!({"cell": "tide01"}), &as_is),
            asked(Value::Null, &as_is),
        ),
        (json!("Keep the Lamp Lit"), json!("Keep the Lamp Lit")),
        "the cell itself asking is none, as sessions of one quest share an address; that \
         and no asker at all, as of a cell brought back, fall to the orchestrator the \
         presence names"
    );
}

#[test]
fn a_starter_the_book_says_names_its_cell_or_nobody_and_one_unsaid_is_none() {
    let booked =
        |book: &Value, asker: Value| tide_asked_by(&asker, &|one| one["started_by"] = book.clone());
    let unbooked = [
        json!("ABCDEFGHIJKLM"),
        json!({"address": "ABCDEFGHIJKLM"}),
        json!({"cell": "REEF02"}),
        json!({"address": 7}),
        json!({"address": null}),
        json!({}),
        json!(7),
    ];
    for book in unbooked {
        assert_eq!(
            (
                booked(&book, Value::Null),
                booked(&book, json!({"cell": "tide01"})),
                booked(&book, json!({"cell": "KELP01"})),
                booked(&book, json!("person"))
            ),
            (
                json!("\u{2026}"),
                json!("\u{2026}"),
                json!("Kelp Count"),
                json!("you")
            ),
            "a starter the book holds that the page can name nobody from ({book}) names \
             nobody, the presence's orchestrator not standing in for it, whether the node \
             read nobody asking or the cell itself; what the node read of who asked, a cell \
             or him, is the node's word and is still said"
        );
    }
    let unsaid = [
        Value::Null,
        json!(""),
        json!({"address": ""}),
        json!("tide01"),
    ];
    for book in unsaid {
        assert_eq!(
            booked(&book, Value::Null),
            json!("Keep the Lamp Lit"),
            "a starter the book leaves out, says as empty or says as the cell itself ({book}) \
             is none said, so the orchestrator the presence names is said"
        );
    }
    assert_eq!(
        (
            booked(&json!({"address": "REEF02"}), Value::Null),
            booked(&json!({"address": "reef02"}), json!("person")),
        ),
        (json!("Reef Survey"), json!("Reef Survey")),
        "a starter the book writes as a record holding its address names its cell as a bare \
         address does, in whatever case, and over him"
    );
}

#[test]
fn listing_an_address_among_its_own_un_says_nobody_and_names_nobody() {
    // Tide Tables lists `listed` after its own address and claims Keep
    // the Lamp Lit as its orchestrator; a cell that needs him, so found
    // ahead of Tide Tables by an address both only list, lists it too.
    let by = |listed: &'static str, change: &dyn Fn(&mut Value)| {
        let inputs = contract::inputs_but(|realm| {
            let lists = |own: &str| json!([own, listed]);
            realm["session"]["s-reef01"]["presence"]["addresses"] = lists("REEF01");
            let tide = &mut realm["session"]["s-tide01"];
            tide["presence"]["addresses"] = lists("TIDE01");
            tide["presence"]["orchestratedBy"] = json!("LAMP01");
            tide["asked_by"] = Value::Null;
            change(tide);
        });
        let page = contract::made_of(&inputs, "cell/TIDE01", &[]);
        page["row:cell/TIDE01:started-by"]["row"]["side"][0]["said"].clone()
    };
    assert_eq!(
        (
            by("REEF02", &|one| one["asked_by"] = json!({"cell": "REEF02"})),
            by("REEF02", &|one| one["started_by"] = json!("REEF02")),
        ),
        (json!("Reef Survey"), json!("Reef Survey")),
        "a session can't un-say the cell that asked for it or the one its book names by \
         listing that address after its own"
    );
    assert_eq!(
        (
            by("OLDT01", &|one| one["asked_by"] = json!({"cell": "OLDT01"})),
            by("OLDT01", &|one| one["started_by"] = json!("OLDT01")),
        ),
        (json!("OLDT01"), json!("OLDT01")),
        "a starter no cell goes by is said as its address though sessions list it: neither \
         the lister's claimed orchestrator nor another that lists it stands in"
    );
}

#[test]
fn a_repositorys_short_name_is_what_follows_the_last_slash_past_its_keys_place() {
    let short = |key: &str| {
        let inputs = contract::inputs_but(|realm| {
            realm["session"]["s-tide01"]["presence"]["trees"][0]["repo"] = json!(key);
        });
        let page = contract::made_of(&inputs, "cell/TIDE01", &[]);
        page["row:cell/TIDE01:repository"]["row"]["side"][0]["said"].clone()
    };
    assert_eq!(
        (
            short("github:joel/kelp"),
            short("local:tide:tables"),
            short("local:tables"),
            short("kelp")
        ),
        (
            json!("kelp"),
            json!("tide:tables"),
            json!("tables"),
            json!("kelp")
        ),
        "a folder's name keeps a colon in it, as the network of that repository is matched"
    );
}

#[test]
fn a_pages_headline_says_what_its_cells_row_does_how_full_first() {
    let head = contract::made("cell/KELP01", &[])["head:cell/KELP01"]["head"]["said"].clone();
    assert_eq!(
        head,
        json!("84% full \u{b7} answered \u{b7} quiet \u{b7} $3.00"),
        "the words its row says at its right wherever it is listed, in their order"
    );
}

#[test]
fn past_twelve_it_started_the_rest_fold_to_a_place_of_their_own() {
    let inputs = contract::inputs_but(|realm| {
        let like = realm["session"]["s-reef02"].clone();
        for at in 0..20 {
            let (session, address) = (format!("s-crew{at:02}"), format!("CREW{at:02}"));
            let mut one = like.clone();
            one["presence"]["addresses"] = json!([address]);
            one["presence"]["session"] = json!(session);
            realm["session"][&session] = one;
        }
    });
    let many = contract::made_of(&inputs, "cell/TIDE01", &[]);
    let listed = it_started(&many);
    assert_eq!(
        listed.iter().filter(|(_, kind, _)| kind == "cell").count(),
        LISTED_MOST,
        "of twenty-two it started the page lists twelve"
    );
    assert_eq!(
        listed.first().map(|(_, _, address)| address.as_str()),
        Some("NETS01"),
        "the most urgent first"
    );
    let fold = &many["row:cell/TIDE01:started:rest"]["row"];
    assert_eq!(
        (&fold["kind"], &fold["name"], &fold["acts"][0]["to"]),
        (
            &json!("fold"),
            &json!("10 More"),
            &json!("cell/TIDE01/started")
        ),
        "and one row stands for the rest, a step in to the place that lists them all"
    );
    assert_eq!(
        listed.last().map(|(_, kind, _)| kind.as_str()),
        Some("fold"),
        "after those listed"
    );
    let part = &many[CELLS]["row"]["side"];
    assert!(
        part.to_string().contains("started 22"),
        "the part still counts every one: {part}"
    );
    let all = contract::made_of(&inputs, "cell/TIDE01/started", &[]);
    assert_eq!(all.len(), 22, "its place lists every cell it started");
    assert!(
        all.iter().all(|(key, record)| {
            let row = &record["row"];
            key.starts_with("row:cell/TIDE01/started:cell:")
                && row["kind"] == "cell"
                && row["depth"] == 0
                && row.get("parent").is_none()
        }),
        "each a cell's row of that place, under nothing"
    );
}

#[test]
fn what_holds_a_cell_stuck_is_said_on_its_row_its_page_and_its_drawer() {
    let now = contract::now_ms();
    let until = now - 7 * 60_000;
    let ordered = now - 3_600_000;
    let mut inputs = contract::inputs_but(|realm| {
        realm["session"]["s-tide01"]["presence"]["waits"] = json!([{"job": "j7",
            "label": "cargo test --lib", "until": clock::text_of(until)}]);
    });
    inputs.carries.took(&json!({"records": [
        {"key": "carry:s-reef02:1", "kind": "carry", "at": clock::text_of(ordered),
         "by": "TIDE01", "session": "s-reef02", "address": "REEF02", "from": "heron",
         "to": "tern", "why": "it needs the camera", "state": "stuck",
         "stuck": "tern never answered"},
        {"key": "carry:s-lamp02:1", "kind": "carry", "at": clock::text_of(ordered),
         "by": "person", "session": "s-lamp02", "address": "LAMP02", "from": "osprey",
         "to": "tern", "state": "refused", "refused": "tern has no room"}]}));
    let lens = contract::made_of(&inputs, "lens/standing/stuck", &[]);
    let row = |address: &str| {
        let key = format!("row:lens/standing/stuck:cell:{address}");
        lens.get(&key).map(|record| &record["row"])
    };
    let late = row("TIDE01").expect("one whose job is past its time is stuck");
    assert_eq!(
        (&late["note"], &late["side"]),
        (
            &json!([{"said": "past its time"}, {"as": "lasted", "at": until}]),
            &json!([{"said": "stuck", "hue": "warning", "keep": 2},
                {"as": "lasted", "at": until}, {"said": "$7.88", "keep": 1}])
        ),
        "its row says so and since when, in words that stand, and never the job's label"
    );
    assert_eq!(
        row("REEF02").map(|row| &row["note"]),
        Some(&json!([{"said": "carried to tern by Tide Tables \u{b7} tern never answered"}])),
        "a carry stuck is noted as Carried's own row notes it"
    );
    assert_eq!(
        row("REEF02").map(|row| &row["side"][1]),
        Some(&json!({"as": "lasted", "at": ordered})),
        "since it was ordered"
    );
    assert!(
        row("LAMP02").is_none(),
        "one whose carry was refused never left, and isn't stuck"
    );
    assert_eq!(
        row("NETS01").map(|row| &row["note"]),
        Some(&json!([{"said": "waits on Tide Tables's answer"}])),
        "the node's own reason is said as it words it"
    );
    let page = contract::made_of(&inputs, "cell/TIDE01", &["drawer:cell:TIDE01"]);
    assert_eq!(
        page["row:cell/TIDE01:waiting-on"]["row"]["side"][0]["said"], "cargo test --lib",
        "its page says which job"
    );
    let facts = &page["drawer:cell:TIDE01"]["drawer"]["facts"];
    assert!(
        (facts.as_array().into_iter().flatten())
            .any(|fact| *fact == json!({"name": "Waiting On", "said": "cargo test --lib"})),
        "and so does its drawer: {facts}"
    );
}

#[test]
fn a_quest_of_no_ids_shape_is_no_quest_on_the_page_or_its_row() {
    let said = "QEST-1\nrm -rf ~";
    let inputs = contract::inputs_but(|realm| {
        for session in ["s-tide01", "s-oldc01"] {
            realm["session"][session]["presence"]["questInfo"]["id"] = json!(said);
        }
    });
    let page = contract::made_of(&inputs, "cell/TIDE01", &[]);
    let side = |id: &str| &page[&format!("row:cell/TIDE01:{id}")]["row"]["side"];
    assert_eq!(side("quest-id")[0]["said"], "none", "its id isn't said");
    let quest = &page["row:cell/TIDE01:quest"]["row"];
    assert!(
        !quest.to_string().contains("rm -rf"),
        "nor copied, nor stepped in to: {quest}"
    );
    let lens = contract::made_of(&inputs, "lens/standing/moving", &[]);
    let row = &lens["row:lens/standing/moving:cell:TIDE01"]["row"];
    let acts = row["acts"].as_array().expect("a cell's row has acts");
    assert_eq!(
        acts.last(),
        Some(&json!({"key": "verb:copy", "copy": "TIDE01"})),
        "Copy It copies its address, as for a cell on no quest"
    );
    let ended = contract::made_of(&inputs, "lens/standing/ended", &[]);
    let row = &ended["row:lens/standing/ended:cell:OLDC01"]["row"];
    assert_eq!(
        row["held"]["quest"], "",
        "and a reopening is told of no quest"
    );
    let whole = contract::made("lens/standing/moving", &[]);
    assert_eq!(
        whole["row:lens/standing/moving:cell:TIDE01"]["row"]["acts"]
            .as_array()
            .and_then(|acts| acts.last()),
        Some(&json!({"key": "verb:copy", "copy": "QEST-20261203-TIDE01"})),
        "an id of an id's shape is copied whole"
    );
}

/// The contract's realm with the answer KELP01 gave read by him.
fn answer_read() -> crate::inputs::Inputs {
    contract::inputs_but(|realm| {
        let lines = &mut realm["talk"]["KELP01/talk-1797249000000"]["lines"];
        lines
            .as_array_mut()
            .expect("the fixture's talk has lines")
            .push(json!({"stage": "read", "by": "joel", "at": "2026-12-14T11:55:00.000Z"}));
    })
}

#[test]
fn a_drawer_leads_with_what_he_asked_and_its_answer_and_names_one_unread() {
    const DRAWN: &str = "drawer:cell:KELP01";
    let drawn = |inputs: &crate::inputs::Inputs| {
        contract::made_of(inputs, "cell/KELP01", &[DRAWN])[DRAWN]["drawer"].clone()
    };
    let led = |drawer: &Value| -> Vec<(Value, Value)> {
        let facts = drawer["facts"].as_array().into_iter().flatten();
        facts
            .take(2)
            .map(|fact| (fact["name"].clone(), fact["said"].clone()))
            .collect()
    };
    let talk = [
        (json!("You Asked"), json!("is the kelp bed charted?")),
        (
            json!("Its Answer"),
            json!("Yes, to the north mark. \u{b7} {time}"),
        ),
    ];
    let unread = drawn(&contract::inputs());
    assert_eq!(
        led(&unread),
        talk,
        "what he asked and its answer lead its facts"
    );
    assert_eq!(
        (&unread["facts"][1]["as"], &unread["facts"][1]["at"]),
        (&json!("moment"), &json!(1_797_249_120_000_i64)),
        "and the answer says when it came, for the shell to word"
    );
    assert_eq!(
        unread["reads"], "talk-1797249000000",
        "and the drawer names the talk a stay on it reads"
    );
    let read = drawn(&answer_read());
    assert_eq!(led(&read), talk, "an answer he read still leads");
    assert!(
        read.get("reads").is_none(),
        "and names nothing left to read: {read}"
    );
    // After how full it is, which leads any row past four-fifths.
    let row = |inputs: &crate::inputs::Inputs| {
        contract::made_of(inputs, "cells", &[])["row:cells:cell:KELP01"]["row"]["side"][1]["said"]
            .clone()
    };
    assert_eq!(
        (row(&contract::inputs()), row(&answer_read())),
        (json!("answered"), json!("quiet")),
        "its row says that it answered ahead of how it stands, until he has read it"
    );
}

#[test]
fn a_talk_still_on_its_way_says_how_far_it_has_come_on_its_row_and_in_its_drawer() {
    const DRAWN: &str = "drawer:cell:KELP01";
    let inputs = contract::inputs_but(|realm| {
        let lines = &mut realm["talk"]["KELP01/talk-1797249000000"]["lines"];
        let lines = lines.as_array_mut().expect("the fixture's talk has lines");
        lines.truncate(1);
        lines.push(json!({"stage": "reading", "at": "2026-12-14T11:51:00.000Z"}));
    });
    let drawer = contract::made_of(&inputs, "cell/KELP01", &[DRAWN])[DRAWN]["drawer"].clone();
    let led: Vec<(&Value, &Value)> = (drawer["facts"].as_array().into_iter().flatten())
        .take(2)
        .map(|fact| (&fact["name"], &fact["said"]))
        .collect();
    assert_eq!(
        led,
        [
            (&json!("You Asked"), &json!("is the kelp bed charted?")),
            (&json!("How It Went"), &json!("reading \u{b7} {time}"))
        ],
        "what he asked leads its facts with how far it has come: {drawer}"
    );
    assert!(
        drawer.get("reads").is_none(),
        "with no answer yet there is nothing a stay reads: {drawer}"
    );
    let row = &contract::made_of(&inputs, "cells", &[])["row:cells:cell:KELP01"]["row"];
    assert_eq!(
        row["side"][1],
        json!({"said": "reading", "keep": 3}),
        "its row says the stage ahead of how it stands, so what he said is seen to have landed"
    );
}

#[test]
fn what_a_cell_last_chose_is_peeked_at_from_its_plan() {
    const DRAWN: &str = "drawer:cell:TIDE01:plan";
    let page = contract::made("cell/TIDE01", &[DRAWN]);
    let plan = &page["row:cell/TIDE01:plan"]["row"];
    assert_eq!(
        (&plan["drawer"], &plan["acts"][0]),
        (
            &json!(DRAWN),
            &json!({"key": "verb:details", "step": "drawer"})
        ),
        "Plan's row names its drawer and is peeked at first"
    );
    assert_eq!(
        page[DRAWN]["drawer"],
        json!({"title": "Plan", "facts": [{"name": "Journey", "words": true,
            "said": "Take the tide gauge's readings over the almanac's"}]}),
        "which says the newest line of its quest's Journey"
    );
    let unsaid = contract::inputs_but(|realm| {
        let doing = &mut realm["session"]["s-tide01"]["presence"]["doing"];
        doing
            .as_object_mut()
            .expect("it says what it does")
            .remove("chose");
    });
    let page = contract::made_of(&unsaid, "cell/TIDE01", &[DRAWN]);
    let plan = &page["row:cell/TIDE01:plan"]["row"];
    assert!(
        !page.contains_key(DRAWN)
            && plan.get("drawer").is_none()
            && plan["acts"][0]["key"] == "verb:copy",
        "a record that says no choice has no drawer to peek at: {plan}"
    );
}

#[test]
fn a_page_keeps_its_rows_whatever_its_cell_has_to_say() {
    let inputs = contract::inputs();
    let now = contract::now_ms();
    inputs.knowing(0, |known| {
        let realm = Realm::of(&inputs, known, now);
        let ids = |address: &str| -> Vec<String> {
            let made = made(&realm, &[address.to_owned()]).expect("a cell's page");
            made.rows
                .iter()
                .filter(|row| row["kind"] == "part" || row["kind"] == "figure")
                .filter_map(|row| Some(row["key"].as_str()?.rsplit_once(':')?.1.to_owned()))
                .collect()
        };
        assert_eq!(
            ids("TIDE01"),
            ids("OLDC01"),
            "a moving cell and an ended one have the same parts and figures"
        );
        assert!(
            made(&realm, &["NONE99".to_owned()]).is_none(),
            "no page for a cell the realm doesn't hold"
        );
        assert!(made(&realm, &[]).is_none(), "nor for no cell");
        assert!(
            made(&realm, &["tide01".to_owned()]).is_none() && drawer(&realm, "tide01").is_none(),
            "nor by another spelling of its address, which its keys wouldn't be told by"
        );
    });
}

// A door from a landing opens `cell/<ADDRESS>` by the address alone (the
// shell's Doors.qml), and sessions of one quest go by one address, so the
// session that landed may have ended with another now at it. The page is
// then the living one's, and its head and its drawer's eyebrow, where he
// reads first, say whose it is, so it can't be taken for the one that
// landed (B3QV1X, 2026-12-15).
#[test]
fn a_page_an_ended_session_also_went_by_is_the_living_ones_and_says_so_first() {
    const DRAWN: &str = "drawer:cell:TIDE01";
    const HEAD: &str = "head:cell/TIDE01";
    let shared = contract::inputs_but(|realm| {
        realm["session"]["s-oldc01"]["presence"]["addresses"] = json!(["TIDE01"]);
    });
    let page = contract::made_of(&shared, "cell/TIDE01", &[DRAWN]);
    assert_eq!(
        page[HEAD]["head"],
        json!({"name": "Tide Tables", "said": "moving \u{b7} $7.88"}),
        "the head names the living session and says how it stands, never the ended one's"
    );
    assert_eq!(
        page[DRAWN]["drawer"]["eyebrow"],
        json!("TIDE01 \u{b7} heron"),
        "and its eyebrow says where the living one runs, not the ended one's machine"
    );
    assert_eq!(
        page.len(),
        contract::made("cell/TIDE01", &[DRAWN]).len(),
        "and it holds as many rows as the living one's page with nobody else at its address"
    );
}
