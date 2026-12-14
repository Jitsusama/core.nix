//! The cases of `cell_page.rs`, in a file of their own so the two stay
//! short enough to read: a page as the contract writes it, what it lists
//! at the most, what holds a stuck cell, and a quest held to an id's
//! shape.

use super::*;
use crate::contract;

#[test]
fn a_cells_page_is_made_as_the_contract_writes_it() {
    contract::holds("cell/TIDE01", &["drawer:cell:TIDE01"]);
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
                {"as": "lasted", "at": until}])
        ),
        "its row says so and since when, in words that stand, and never the job's label"
    );
    assert_eq!(
        row("REEF02").map(|row| &row["note"]),
        Some(&json!([{"said": "carried to tern by Tide Tables \u{b7} tern never answered"}])),
        "a carry stuck is noted as Carried's own row notes it"
    );
    assert_eq!(
        row("LAMP02").map(|row| (&row["note"], &row["side"][1])),
        Some((
            &json!([{"said": "refused to go to tern \u{b7} tern has no room"}]),
            &json!({"as": "lasted", "at": ordered})
        )),
        "and one refused likewise, since it was ordered"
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
