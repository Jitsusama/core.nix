//! The cases of `under.rs`: what a cell's page says the hyphae under
//! its own quest delivered and spent, and what a landing cost over the
//! two, from files as the harness's daily measure writes them.

use serde_json::{Value, json};

use crate::contract;
use crate::delivered::tests::{change, facts, file, saids};

const DELIVERED: &str = "row:cell/TIDE01:spend:delivered";
const UNDER: &str = "row:cell/TIDE01:spend:under-it";

/// What the measure says is under a quest: three hyphae read whole,
/// but for what `says` does.
fn under(says: Value) -> Value {
    let mut under = json!({"quests": 3, "here": 96, "said": 42, "live": 4, "merged": 1,
        "unknown": 0, "open": 2, "unread": 0, "whole": true});
    if let Value::Object(said) = says {
        under.as_object_mut().expect("an under").extend(said);
    }
    under
}

/// The measure's file of the contract's moment, one that counts what
/// is under a quest, saying of the tide cell's quest what `says` does
/// over a row read whole that spent $42 and landed nothing.
fn counting(says: Value) -> Value {
    let mut file = file(json!({"here": 12, "said": 30}));
    file["unplaced"] = json!(0);
    if let Value::Object(said) = says {
        file["rows"][0].as_object_mut().expect("a row").extend(said);
    }
    file
}

/// The tide cell's Delivered row and its Under It row, where the realm
/// is changed by `change`.
fn both_but(change: impl FnOnce(&mut Value)) -> (Value, Value) {
    let inputs = contract::inputs_but(change);
    let page = contract::made_of(&inputs, "cell/TIDE01", &[]);
    (page[DELIVERED]["row"].clone(), page[UNDER]["row"].clone())
}

/// The tide cell's Under It row where the measure's file is `file`.
fn beneath(file: Value) -> Value {
    both_but(|realm| realm["missions"] = file).1
}

/// What a landing costs as the tide cell's Delivered drawer says it,
/// where the measure's file is `file`; none where it says no such line.
fn landing(file: Value) -> Option<String> {
    let delivered = both_but(|realm| realm["missions"] = file).0;
    let costs = facts(&delivered).into_iter();
    let mut costs = costs.filter(|(name, _)| *name == "A Landing Costs");
    costs.next().map(|(_, said)| said.to_owned())
}

/// A row's side as one line, and its drawer's one fact where it has
/// only one.
fn alone(row: &Value) -> (String, Option<(String, String)>) {
    let facts = facts(row);
    let only = (facts.len() == 1).then(|| (facts[0].0.to_owned(), facts[0].1.to_owned()));
    (saids(row).join(" \u{b7} "), only)
}

#[test]
fn hyphae_read_whole_say_what_is_live_merged_and_open_under_the_quest() {
    let (delivered, row) = both_but(|_| ());
    assert_eq!(
        (
            &row["name"],
            &row["parent"],
            &row["kind"],
            &row["side"],
            &row["acts"]
        ),
        (
            &json!("Under It"),
            &json!("row:cell/TIDE01:spend"),
            &json!("figure"),
            &json!([
                {"said": "4 live", "keep": 3},
                {"said": "1 merged, not live", "keep": 2},
                {"said": "2 open", "keep": 1},
            ]),
            &json!([
                {"key": "verb:copy", "copy": "4 live \u{b7} 1 merged, not live \u{b7} 2 open"},
                {"key": "verb:details", "step": "drawer"},
            ]),
        ),
        "a figure under AI Spend, worded as Delivered is: the counts, the first kept \
         longest, copied whole"
    );
    assert_eq!(
        (&row["drawer"]["title"], facts(&row)),
        (
            &json!("Under It"),
            vec![
                ("Hyphae Under It", "3"),
                ("Live", "4 live"),
                ("Merged, Not Live", "1 merged, not live"),
                ("Open Changes", "2 open"),
                ("Spent Under It", "about $138"),
                ("Counted Over", "the last seven days, as of 2026-12-14"),
            ]
        ),
        "its drawer says how many hyphae, their counts, what they spent and the days \
         the counts are of"
    );
    assert_eq!(
        (
            delivered["order"].as_i64().zip(row["order"].as_i64()),
            facts(&delivered)[3..].to_vec()
        ),
        (
            Some((48128, 49152)),
            vec![
                ("Open Changes", "1 open"),
                ("A Landing Costs", "about $30"),
                ("Counted Over", "the last seven days, as of 2026-12-14"),
            ]
        ),
        "it is the row right after Delivered, whose drawer says what a landing cost: \
         $42 and $138 over two live and four"
    );
}

#[test]
fn a_quest_with_none_under_it_says_none_and_an_older_file_the_unread_mark() {
    let others = |realm: &mut Value| {
        realm["missions"] = counting(json!({"quest": "QEST-20261203-REEF02"}));
        realm["session"]["s-tide01"]["presence"]["questInfo"]["id"] = json!("QEST-20261203-REEF02");
    };
    let mut older = counting(json!({"under": under(json!({}))}));
    older.as_object_mut().expect("a file").remove("unplaced");
    let mut worded = counting(json!({"under": under(json!({}))}));
    worded["unplaced"] = json!("0");
    let made = [
        beneath(counting(json!({}))),
        beneath(counting(json!({"under": null}))),
        beneath(counting(
            json!({"under": under(json!({"quests": 0, "here": 0, "said": 0,
            "live": 0, "merged": 0, "open": 0}))}),
        )),
        beneath(older),
        beneath(worded),
        beneath(counting(json!({"quest": "QEST-20261203-REEF02"}))),
        both_but(|realm| realm["missions"] = Value::Null).1,
        both_but(others).1,
    ];
    let says = |side: &str, why: &str| {
        (
            side.to_owned(),
            Some(("Under It".to_owned(), why.to_owned())),
        )
    };
    let none = says("none", "no hypha was started for this one");
    let older = says("\u{2026}", "the daily measure is older than this figure");
    assert_eq!(
        made.each_ref().map(alone),
        [
            none.clone(),
            none.clone(),
            none,
            older.clone(),
            older,
            says(
                "not counted",
                "the daily measure says nothing of this hypha"
            ),
            says(
                "\u{2026}",
                "no daily measure of today or yesterday was read"
            ),
            says("not counted", "counted only for a cell on its own hypha"),
        ],
        "a file that counts what is under a quest and says nothing under this one, or \
         none in so many words, says none; one that counts no such thing at its top is \
         older than the figure, which is unread whatever its row says; a quest the file \
         leaves out, no file and a cell on a quest that isn't its own say what Delivered \
         does"
    );
    assert_eq!(
        made.each_ref().map(|row| row["acts"].clone()),
        std::array::from_fn::<_, 8, _>(|_| json!([{"key": "verb:details", "step": "drawer"}])),
        "a row that says no count opens its drawer and copies nothing"
    );
}

#[test]
fn an_under_not_read_whole_says_a_floor_of_those_live_or_the_unread_mark() {
    let short = beneath(counting(json!({"under": under(json!({"whole": false,
        "unknown": 2, "unread": 3, "merged": 0}))})));
    assert_eq!(
        (saids(&short), &short["acts"], facts(&short)),
        (
            vec!["4+ live"],
            &json!([{"key": "verb:details", "step": "drawer"}]),
            vec![
                ("Hyphae Under It", "3"),
                ("Live", "4+ live"),
                ("Open Changes", "2 open"),
                (
                    "Not Known",
                    "2 merged where no machine's build could be read"
                ),
                (
                    "Not Read Yet",
                    "3 proposed and not read from their host yet"
                ),
                ("Read in Part", "not every hypha under it was read whole"),
                ("Spent Under It", "about $138"),
                ("Counted Over", "the last seven days, as of 2026-12-14"),
            ]
        ),
        "the four known live are said as a floor, which is not copied and which its \
         drawer says as a floor too, with what is known, what isn't and that it is in \
         part"
    );
    let misshapen = [
        json!({"whole": false}),
        json!({"whole": null}),
        json!({"whole": "true"}),
        json!({"unknown": 1}),
        json!({"unread": 2}),
        json!({"open": "2"}),
        json!({"quests": null}),
        json!({"here": null}),
        json!({"said": "42"}),
        json!({"here": -1}),
    ];
    let said = |says: Value| saids(&beneath(counting(json!({"under": under(says)})))).join("");
    assert_eq!(
        misshapen.map(said),
        ["4+ live"; 10],
        "an under that doesn't say whole as true, one that says it and counts a change \
         unknown or unread, and one that leaves a count or an amount out are each read \
         as not whole: the four known live are a floor, and nothing is said of those \
         merged or open"
    );
    let none_known = [
        json!({"live": null}),
        json!({"whole": false, "live": 0}),
        json!({"unknown": 3, "live": 0}),
        // A row in a loop of hyphae, each under the next: nothing
        // beneath it is counted, and it isn't whole.
        json!({"whole": false, "quests": 0, "live": 0, "merged": 0, "open": 0}),
    ];
    assert_eq!(
        none_known.map(said),
        ["\u{2026}"; 4],
        "one not whole with none known live, a row in a loop among them, says the \
         unread mark: never none live, and never none"
    );
    let placed = beneath(counting(json!({"under": under(json!({"unknown": 1}))})));
    assert!(
        facts(&placed)
            .iter()
            .all(|(name, _)| *name != "Read in Part"),
        "an under the measure read all of isn't said to be in part for a change it \
         can't place"
    );
    let looped = beneath(counting(json!({"under": under(json!({"whole": false,
        "quests": 0, "here": 0, "said": 0, "live": 0, "merged": 0, "open": 0}))})));
    assert_eq!(
        facts(&looped),
        vec![
            ("Read in Part", "not every hypha under it was read whole"),
            ("Counted Over", "the last seven days, as of 2026-12-14"),
        ],
        "of a row in a loop the drawer says that it is in part: no count of hyphae \
         that reads as none under it, and no amount of none"
    );
}

#[test]
fn an_under_is_read_whole_only_as_an_object_that_says_every_count() {
    let said = |says: Value| saids(&beneath(counting(json!({"under": under(says)})))).join("");
    let counts = ["quests", "merged", "unknown", "open", "unread"];
    assert_eq!(
        counts.map(|count| said(json!({count: null}))),
        ["4+ live"; 5],
        "an under that leaves any one count out is not whole, so those live are a floor"
    );
    let no_under = [json!("3"), json!(7), json!(true), json!([]), json!({})];
    let rows = no_under.map(|under| beneath(counting(json!({"under": under}))));
    let in_part = || {
        (
            "\u{2026}".to_owned(),
            vec![
                ("Read in Part", "not every hypha under it was read whole"),
                ("Counted Over", "the last seven days, as of 2026-12-14"),
            ],
        )
    };
    assert_eq!(
        rows.each_ref().map(|row| (saids(row).join(""), facts(row))),
        std::array::from_fn::<_, 5, _>(|_| in_part()),
        "an under that is no object, or one that says nothing, is read in part with \
         none known live: the unread mark, never none"
    );
}

#[test]
fn hyphae_under_it_that_landed_nothing_say_none_live_and_never_none() {
    let nothing = json!({"live": 0, "merged": 0, "open": 0});
    let row = beneath(counting(json!({"under": under(nothing)})));
    assert_eq!(
        (saids(&row), facts(&row)[..2].to_vec(), &row["acts"][0]),
        (
            vec!["none live"],
            vec![("Hyphae Under It", "3"), ("Live", "none live")],
            &json!({"key": "verb:copy", "copy": "none live"}),
        ),
        "three hyphae read whole with nothing landed say none live, on the row and in \
         its drawer: none is said only where no hypha is under it"
    );
    let beside = beneath(counting(json!({"whole": false, "under": under(json!({}))})));
    assert_eq!(
        saids(&beside),
        vec!["4 live", "1 merged, not live", "2 open"],
        "an under read whole says its counts beside a quest's own row read in part"
    );
    let spent = |here: f64| {
        let amounts = json!({"here": here, "said": 0});
        let row = beneath(counting(json!({"under": under(amounts)})));
        let mut facts = facts(&row).into_iter();
        facts.any(|(name, _)| name == "Spent Under It")
    };
    assert_eq!(
        [spent(0.004), spent(0.005)],
        [false, true],
        "an amount is said from half a cent, and under that it is none"
    );
}

#[test]
fn a_landing_costs_what_both_spent_over_what_both_have_live() {
    let live =
        |count: i64| -> Vec<Value> { (0..count).map(|at| change("reef#1", at, None)).collect() };
    let over = |row: Value, beneath: Option<Value>| {
        let mut file = counting(row);
        if let Some(beneath) = beneath {
            file["rows"][0]["under"] = under(beneath);
        }
        landing(file)
    };
    let mut older = counting(json!({"live": live(2), "under": under(json!({}))}));
    older.as_object_mut().expect("a file").remove("unplaced");
    let said = [
        over(json!({"live": live(2)}), Some(json!({}))),
        over(json!({}), Some(json!({}))),
        over(json!({"live": live(2)}), None),
        over(
            json!({"live": live(8)}),
            Some(json!({"live": 13, "here": 0.5, "said": 0})),
        ),
        over(json!({"here": 0, "said": 0, "live": live(1)}), None),
    ];
    assert_eq!(
        said.map(Option::unwrap_or_default),
        ["about $30", "about $45", "about $21", "about $2.02", ""],
        "$42 and $138 over two live and four; over the four under it alone; with \
         nothing under it, its own $42 over its own two; an amount under ten dollars \
         to the cent; and an amount of nothing is left out"
    );
    let unsaid = [
        landing(older),
        over(json!({"live": live(2), "whole": false}), Some(json!({}))),
        over(json!({"live": live(2), "unread": 1}), Some(json!({}))),
        over(json!({"live": live(2)}), Some(json!({"whole": false}))),
        over(json!({"live": live(2)}), Some(json!({"unknown": 1}))),
        over(json!({}), Some(json!({"live": 0}))),
        over(json!({}), None),
        over(json!({"live": live(2), "here": null}), Some(json!({}))),
        over(json!({"live": live(2), "said": "30"}), None),
    ];
    assert_eq!(
        unsaid,
        [const { None }; 9],
        "nothing is said of a file older than the figure, of a quest or an under not \
         read whole, where nothing of either is live, or where the quest's row says an \
         amount as none: never a mark, and never a nought"
    );
}

#[test]
fn no_amount_is_said_while_the_screen_is_shared() {
    let mut inputs = contract::inputs();
    inputs.sharing = true;
    let page = contract::made_of(&inputs, "cell/TIDE01", &[]);
    let (delivered, row) = (&page[DELIVERED]["row"], &page[UNDER]["row"]);
    let named = |row: &Value| -> Vec<String> {
        let names = facts(row).into_iter().map(|(name, _)| name.to_owned());
        names.collect()
    };
    assert_eq!(
        (saids(row), named(row), named(delivered)[3..].to_vec()),
        (
            vec!["4 live", "1 merged, not live", "2 open"],
            [
                "Hyphae Under It",
                "Live",
                "Merged, Not Live",
                "Open Changes",
                "Counted Over"
            ]
            .map(str::to_owned)
            .to_vec(),
            ["Open Changes", "Counted Over"].map(str::to_owned).to_vec(),
        ),
        "the counts stand, and neither drawer says what was spent or what a landing cost"
    );
    let said = serde_json::to_string(&[delivered, row]).expect("the rows are written");
    assert!(!said.contains('$'), "no amount in either row: {said}");
}
