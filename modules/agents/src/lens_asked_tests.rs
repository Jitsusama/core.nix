//! The cases of `lens_asked.rs`, and of a lens made as one asks: what
//! a lens's name asks for, which cells a filter's words keep, which
//! way each order goes and where a cell with no such figure comes, the
//! row such a lens leads with, and what its headline offers Tab.

use serde_json::{Value, json};

use super::*;
use crate::contract;
use crate::inputs::Inputs;

/// The parts of a lens's name after `lens`.
fn parts(name: &str) -> Vec<String> {
    name.split('/').map(str::to_owned).collect()
}

/// The rows of `place` as made of `inputs`, in the order shown.
fn rows(inputs: &Inputs, place: &str) -> Vec<Value> {
    let made = contract::made_of(inputs, place, &[]);
    let mut rows: Vec<Value> = made
        .into_values()
        .filter(|record| record["kind"] == "row")
        .map(|record| record["row"].clone())
        .collect();
    rows.sort_by_key(|row| row["order"].as_i64());
    rows
}

/// The addresses of the cells `place` lists, in the order shown.
fn cells(inputs: &Inputs, place: &str) -> Vec<String> {
    let listed = rows(inputs, place);
    let cells = listed.iter().filter(|row| row["kind"] == "cell");
    cells
        .filter_map(|row| row["held"]["address"].as_str().map(str::to_owned))
        .collect()
}

/// The row a lens asked for a filter or an order leads with: its name
/// and what its side says.
fn leads(inputs: &Inputs, place: &str) -> (String, String) {
    let first = rows(inputs, place).into_iter().next().unwrap_or_default();
    assert_eq!(
        (&first["kind"], &first["key"]),
        (&json!("heading"), &json!(format!("row:{place}:asked"))),
        "{place} leads with the row that says what it was asked for"
    );
    let said = |value: &Value| value.as_str().unwrap_or_default().to_owned();
    (said(&first["name"]), said(&first["side"][0]["said"]))
}

#[test]
fn a_lenss_name_says_its_holder_then_its_filter_its_order_and_its_fold() {
    let name = parts("network/repo.kelp/filter/Heron  moving/sort/spend!/rest");
    let asked = Asked::of(&name).expect("a lens asked for both, and its fold");
    assert_eq!(
        (asked.holder, asked.filter.as_slice(), asked.folds),
        (
            &name[..2],
            &["heron".to_owned(), "moving".to_owned()][..],
            true
        ),
        "the holder's two parts, the words in lower case, and the fold last"
    );
    assert_eq!(
        asked.order,
        Some(Order {
            by: Figure::Spend,
            turned: true
        }),
        "a ! after the order turns it round"
    );
    let plain = parts("costliest");
    let asked = Asked::of(&plain).expect("a lens of a figure");
    assert!(
        asked.plain() && !asked.folds && asked.holder == &plain[..],
        "a lens named with neither is the lens as it was"
    );
    let named = parts("network/rest");
    assert!(
        Asked::of(&named).is_some_and(|asked| !asked.folds && asked.holder.len() == 2),
        "a network called rest is a holder, never a fold"
    );
    let filter = parts("machine/filter/sort/age");
    assert!(
        Asked::of(&filter).is_some_and(|asked| asked.filter.is_empty()
            && asked
                .order
                .is_some_and(|order| order.by == Figure::Age && !order.turned)),
        "nor is a machine called filter a filter"
    );
    for odd in [
        "costliest/filter",
        "costliest/filter/ ",
        "costliest/sort/weight",
        "costliest/sort/spend/filter/heron",
        "costliest/rest/rest",
        "standing",
    ] {
        assert!(
            Asked::of(&parts(odd)).is_none(),
            "{odd} names no lens: a filter of no word, an order of no figure, parts out of \
             their order or a holder half named"
        );
    }
    assert!(
        contract::made("lens/costliest/sort/weight", &[]).is_empty(),
        "and a lens that names none is served as no rows"
    );
}

#[test]
fn a_filter_keeps_the_cells_on_every_thing_its_words_name() {
    let inputs = contract::inputs();
    assert_eq!(
        cells(&inputs, "lens/costliest/filter/heron"),
        ["REEF02", "NETS01", "TIDE01"],
        "a machine's name keeps the cells on it, in the lens's own order"
    );
    assert_eq!(
        leads(&inputs, "lens/costliest/filter/heron"),
        ("heron".to_owned(), "3 of 12".to_owned()),
        "and the lens says what it is filtered by and how many of its cells it holds"
    );
    assert_eq!(
        cells(&inputs, "lens/costliest/filter/heron moving"),
        ["REEF02", "TIDE01"],
        "a second word narrows to both"
    );
    assert_eq!(
        leads(&inputs, "lens/costliest/filter/Moving HERON"),
        ("moving \u{b7} heron".to_owned(), "2 of 12".to_owned()),
        "in whatever case and order they were typed, each said as it is called"
    );
    assert_eq!(
        cells(&inputs, "lens/machine/harbour/filter/lamps"),
        ["LAMP01"],
        "a network's short name keeps its cells among a machine's"
    );
    assert_eq!(
        leads(&inputs, "lens/machine/harbour/filter/lamps").0,
        "Lamps",
        "said by the title it was given"
    );
    assert_eq!(
        cells(&inputs, "lens/network/repo.kelp/filter/needs"),
        ["REEF01"],
        "and a standing's id those standing so"
    );
}

#[test]
fn a_repository_is_its_networks_cells_and_those_with_a_tree_of_it() {
    let inputs = contract::inputs();
    let kelp = cells(&inputs, "lens/costliest/filter/kelp");
    assert_eq!(
        kelp,
        [
            "REEF02", "NETS01", "LAMP02", "TIDE01", "REEF01", "KELP01", "DORY01"
        ],
        "the cells standing in the repository's network"
    );
    // A cell in no such network that cut a tree of the repository,
    // its name in the capitals its remote spells it with.
    let treed = contract::inputs_but(|realm| {
        realm["session"]["s-lamp01"]["presence"]["trees"] =
            json!([{"repo": "github:joel/Kelp", "branch": "wick", "key": "kelp-wick"}]);
        realm["session"]["s-void01"]["presence"]["trees"] =
            json!([{"repo": "local:Drift Wood", "branch": "main", "key": "drift"}]);
    });
    assert_eq!(
        cells(&treed, "lens/machine/harbour/filter/kelp"),
        ["LAMP01"],
        "and one with a tree of it, spelled as the mesh spells its network"
    );
    assert_eq!(
        cells(&treed, "lens/machine/harbour/filter/drift-wood"),
        ["VOID01"],
        "a repository no network is of is found by its trees alone"
    );
}

#[test]
fn a_network_whose_short_name_is_taken_goes_by_its_whole_name() {
    let inputs = contract::inputs_but(|realm| {
        realm["network"]["tree.kelp:joel/lamps"] = json!({
            "name": "tree.kelp:joel/lamps", "shape": "tree", "short": "lamps",
            "title": null, "cells": ["KELP01"], "machines": ["tern"]});
    });
    assert_eq!(
        cells(&inputs, "lens/costliest/filter/lamps"),
        ["LAMP02", "LAMP01"],
        "the short name stays the network's that had it"
    );
    // Its colon and its slash written as a part of a place's name writes them.
    let whole = crate::ready::named(&["lens", "costliest", "filter", "tree.kelp:joel/lamps"]);
    assert_eq!(
        (whole.as_str(), cells(&inputs, &whole)),
        (
            "lens/costliest/filter/tree.kelp%3Ajoel%2Flamps",
            vec!["KELP01".to_owned()]
        ),
        "and the second is named whole"
    );
}

#[test]
fn a_filter_that_keeps_nothing_says_so_in_words_and_is_never_an_empty_place() {
    let inputs = contract::inputs();
    let none = "lens/standing/moving/filter/harbour";
    assert_eq!(
        (cells(&inputs, none), rows(&inputs, none).len()),
        (Vec::new(), 1),
        "a machine none of the moving is on keeps no cell, and the lens holds one row"
    );
    assert_eq!(
        leads(&inputs, none),
        ("harbour".to_owned(), "none of 3".to_owned()),
        "which says what it was filtered by and that none of how many are"
    );
    let unknown = "lens/standing/moving/filter/heron nowhere";
    assert_eq!(
        leads(&inputs, unknown),
        (
            "no standing, machine, repository or network is called nowhere \u{b7} heron".to_owned(),
            "none of 3".to_owned()
        ),
        "and a word that names nothing is said so, with the word"
    );
    assert!(
        cells(&inputs, unknown).is_empty(),
        "never read as though it weren't typed"
    );
    let made = contract::made(none, &[]);
    assert_eq!(
        made[&format!("head:{none}")]["head"]["said"],
        "none",
        "its headline says none, as a list of no cell does"
    );
}

/// The contract's realm with three of its cells saying when they began
/// and two more when their last turn ended.
fn timed() -> Inputs {
    let now = contract::now_ms();
    contract::inputs_but(|realm| {
        let hour = 3_600_000;
        for (id, ago) in [("s-reef02", 2), ("s-tide01", 30), ("s-lamp01", 5)] {
            realm["session"][id]["presence"]["owner"]["startedAt"] = json!(now - ago * hour);
        }
        for (id, ago) in [("s-reef02", 1), ("s-kelp01", 20)] {
            realm["session"][id]["presence"]["usage"]["turns"]["last"]["at"] =
                json!(now - ago * 60_000);
        }
    })
}

#[test]
fn an_order_goes_most_first_and_turned_least_first_with_no_figure_last_either_way() {
    let inputs = timed();
    let ordered = |order: &str| cells(&inputs, &format!("lens/costliest/sort/{order}"));
    let plain = cells(&inputs, "lens/standing/quiet");
    assert_eq!(
        ordered("spend"),
        cells(&inputs, "lens/costliest"),
        "by spend is the costliest lens's own order"
    );
    let (spend, turned) = (ordered("spend"), ordered("spend!"));
    let amounts = spend.iter().position(|cell| cell == "KELP01");
    let amounts = amounts.expect("the last cell that says an amount") + 1;
    let mut cheapest: Vec<String> = spend[..amounts].to_vec();
    cheapest.reverse();
    assert_eq!(
        (&turned[..amounts], &turned[amounts..]),
        (&cheapest[..], &spend[amounts..]),
        "turned, those with an amount come cheapest first and the rest after, as they were"
    );
    assert_eq!(
        (&ordered("context")[..3], &ordered("context!")[..3]),
        (
            &[
                "KELP01".to_owned(),
                "TIDE01".to_owned(),
                "REEF01".to_owned()
            ][..],
            &[
                "TIDE01".to_owned(),
                "KELP01".to_owned(),
                "REEF01".to_owned()
            ][..]
        ),
        "the fullest context first, turned the emptiest, then those that say none"
    );
    assert_eq!(
        (&ordered("age")[..4], &ordered("age!")[..4]),
        (
            &["REEF02", "LAMP01", "TIDE01", "REEF01"].map(str::to_owned)[..],
            &["TIDE01", "LAMP01", "REEF02", "REEF01"].map(str::to_owned)[..]
        ),
        "the one begun last first, turned the oldest, then those that say no beginning"
    );
    assert_eq!(
        (&ordered("turn")[..4], &ordered("turn!")[..4]),
        (
            &["REEF02", "TIDE01", "KELP01", "REEF01"].map(str::to_owned)[..],
            &["KELP01", "TIDE01", "REEF02", "REEF01"].map(str::to_owned)[..]
        ),
        "the latest turn first, turned the longest since one, then those that say none"
    );
    assert_eq!(
        cells(&inputs, "lens/standing/quiet/sort/age"),
        plain,
        "and cells none of which says the figure keep the one order"
    );
    assert_eq!(
        leads(&inputs, "lens/costliest/filter/heron/sort/age!"),
        ("heron \u{b7} oldest first".to_owned(), "3 of 12".to_owned()),
        "the lens says which way it is ordered, after what it is filtered by"
    );
    assert_eq!(
        leads(&inputs, "lens/costliest/sort/turn"),
        ("latest turn first".to_owned(), "12 of 12".to_owned()),
        "and of an order alone, that it holds every cell"
    );
}

#[test]
fn a_row_says_the_figure_it_is_ordered_by_after_how_it_stands() {
    let inputs = timed();
    let now = contract::now_ms();
    let side = |place: &str, address: &str| {
        let listed = rows(&inputs, place);
        let row = listed.iter().find(|row| row["held"]["address"] == address);
        row.map(|row| row["side"].clone()).unwrap_or_default()
    };
    let plain = side("lens/costliest", "TIDE01");
    let figured = |order: &str, said: Value| {
        let mut with = side("lens/standing/moving", "TIDE01");
        let at = with.as_array().map_or(0, |side| side.len() - 1);
        if let Some(side) = with.as_array_mut() {
            side.insert(at, said);
        }
        assert_eq!(
            side(&format!("lens/standing/moving/sort/{order}"), "TIDE01"),
            with,
            "by {order}, the figure stands after how long it has stood and ahead of its money"
        );
    };
    figured("context", json!({"said": "29% full", "keep": 3}));
    figured(
        "age",
        json!({"at": now - 30 * 3_600_000, "as": "ago", "said": "begun {time} ago", "keep": 3}),
    );
    figured(
        "turn",
        json!({"at": 1_797_249_060_000_i64, "as": "ago", "said": "last turn {time} ago",
            "keep": 3}),
    );
    assert_eq!(
        side("lens/standing/moving/sort/spend", "TIDE01"),
        plain,
        "by spend its money is said once, held longer, as the costliest lens says it"
    );
    let full = side("lens/standing/quiet/sort/context", "KELP01");
    let fulls = full.as_array().into_iter().flatten();
    assert_eq!(
        fulls.filter(|item| item["said"] == "84% full").count(),
        1,
        "a row that leads with how full it is says it once: {full}"
    );
    assert_eq!(
        side("lens/standing/quiet/sort/age", "KELP01"),
        side("lens/standing/quiet", "KELP01"),
        "and one with no such figure says nothing of it, never nought"
    );
}

#[test]
fn neither_changes_what_a_cells_row_does() {
    let inputs = contract::inputs();
    let row = |place: &str| {
        let listed = rows(&inputs, place);
        let found = listed
            .into_iter()
            .find(|row| row["held"]["address"] == "REEF01");
        found.expect("the cell's row")
    };
    let (plain, asked) = (
        row("lens/network/repo.kelp"),
        row("lens/network/repo.kelp/filter/osprey/sort/age"),
    );
    for field in ["acts", "held", "thing", "drawer", "name", "note", "kind"] {
        assert_eq!(asked[field], plain[field], "its {field}");
    }
    assert_eq!(
        asked["key"], "row:lens/network/repo.kelp/filter/osprey/sort/age:cell:REEF01",
        "and it is keyed by the place asked for"
    );
}

#[test]
fn the_ended_filtered_leaves_out_the_sessions_to_reopen_which_are_no_cells() {
    let inputs = contract::inputs();
    let kinds = |place: &str| -> Vec<String> {
        let listed = rows(&inputs, place);
        let keys = listed.iter().filter_map(|row| row["key"].as_str());
        let ids = keys.filter_map(|key| key.strip_prefix(&format!("row:{place}:")));
        ids.filter_map(|id| id.split(':').next().map(str::to_owned))
            .collect()
    };
    assert_eq!(
        kinds("lens/standing/ended/filter/harbour"),
        ["asked", "cell"],
        "the row asked for and the ended cell, and none to reopen"
    );
    assert_eq!(
        kinds("lens/standing/ended/sort/age"),
        ["asked", "act", "reopen", "cell"],
        "an order alone keeps them leading, as the lens does"
    );
}

#[test]
fn a_lenss_headline_offers_what_would_narrow_it_and_the_four_orders() {
    let head = |place: &str| contract::made(place, &[])[&format!("head:{place}")]["head"].clone();
    let offered = |place: &str| -> Vec<(String, String, String, String)> {
        let filters = head(place)["filters"].clone();
        let said = |one: &Value, field: &str| one[field].as_str().unwrap_or("?").to_owned();
        let each = filters.as_array().into_iter().flatten();
        each.map(|one| {
            (
                said(one, "value"),
                said(one, "field"),
                said(one, "note"),
                said(one, "side"),
            )
        })
        .collect()
    };
    let own = |value: &str, field: &str, note: &str, side: &str| {
        (
            value.to_owned(),
            field.to_owned(),
            note.to_owned(),
            side.to_owned(),
        )
    };
    assert_eq!(
        offered("lens/machine/heron"),
        [
            own("stuck", "standing", "stuck", "1"),
            own("moving", "standing", "moving", "2"),
        ],
        "each value some of its cells are on and not all: never its own machine, nor the \
         repository and the networks that hold all three"
    );
    let all = offered("lens/costliest");
    let fields: Vec<&str> = all.iter().map(|one| one.1.as_str()).collect();
    let mut in_order = fields.clone();
    in_order.sort_by_key(|field| {
        ["standing", "machine", "repository", "network"]
            .iter()
            .position(|one| one == field)
    });
    assert_eq!(
        fields, in_order,
        "standings, machines, repositories, then networks"
    );
    assert!(
        all.contains(&own("harbour", "machine", "harbour", "5"))
            && all.contains(&own("kelp", "repository", "kelp", "7"))
            && all.contains(&own("lamps", "network", "Lamps", "2")),
        "each with the word typed for it, what it is called and how many it keeps: {all:?}"
    );
    let machines: Vec<&str> = all
        .iter()
        .filter(|one| one.1 == "machine")
        .map(|one| one.0.as_str())
        .collect();
    assert_eq!(
        machines,
        ["harbour", "heron", "osprey", "dory", "tern"],
        "of a kind, the one on the most cells first, then by its word"
    );
    let narrowed = offered("lens/costliest/filter/heron");
    assert!(
        !narrowed.iter().any(|one| one.1 == "machine") && !narrowed.is_empty(),
        "a lens filtered offers what would narrow it further, never what it holds: \
         {narrowed:?}"
    );
    assert_eq!(
        head("lens/standing/moving")["sorts"],
        json!([
            {"value": "spend", "note": "costliest first"},
            {"value": "context", "note": "fullest first"},
            {"value": "age", "note": "newest first"},
            {"value": "turn", "note": "latest turn first"},
        ]),
        "and the four orders, each saying which way it goes"
    );
    assert_eq!(
        head("lens/costliest/filter/heron")["said"],
        "1 stuck \u{b7} 2 of 3 moving",
        "its line counts the cells it holds"
    );
}

#[test]
fn a_lens_asked_for_is_made_as_the_contract_writes_it() {
    // The two the contract writes for the shell's own cases: one
    // filtered and ordered, and one whose filter keeps no cell.
    contract::holds("lens/standing/moving/filter/heron/sort/age", &[]);
    contract::holds("lens/standing/moving/filter/harbour", &[]);
}

#[test]
fn only_the_heaviest_in_its_own_order_shows_what_cells_use() {
    for (place, shows) in [
        ("lens/heaviest", true),
        ("lens/heaviest/rest", true),
        ("lens/heaviest/filter/heron", true),
        ("lens/heaviest/filter/heron/rest", true),
        ("lens/heaviest/sort/age", false),
        ("lens/costliest/filter/heaviest", false),
        ("cells", false),
    ] {
        assert_eq!(crate::lens::shows_uses(place), shows, "{place}");
    }
}
