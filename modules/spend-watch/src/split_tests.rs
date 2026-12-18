//! The top of AI Spend as the socket serves it, each case through what
//! a pass's collection is served as (`ready::Served`), so a split made
//! and never served fails here.

use super::{ALL_TOLD, CALLS, MACHINES};
use crate::ready::{PLACE, QUIET, Served, Words};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn line(key: &str, name: &str, side: &str) -> Value {
    json!({"key": key, "name": name, "side": side, "copy": format!("{name}: {side}"),
        "role": "text"})
}

/// Rent as a pass says it of three machines, its day and its month
/// short of minutes that went uncounted.
fn rent() -> Value {
    json!({
        "rate": 12.4, "unpriced": false, "today": 38.2, "month": 1204.0,
        "uncounted": {"today": 7, "month": 300}, "hours": vec![0.5; 20],
        "machines": {
            "tern": {"rate": 4.0, "today": 12.2, "month": 400.0, "running": true},
            "kelp": {"rate": 8.0, "today": 25.0, "month": 800.0, "running": true},
            "wren": {"rate": 0.4, "today": 0.7, "month": 4.0, "running": false,
                "unpriced": true},
            "idle": {"rate": 0.0, "today": 0.001, "month": 0.0, "running": false},
        },
        "loose": 0.0, "seen": "2026-12-18T16:00:00Z", "from": "2026-12-01T00:00:00Z",
        "said": {"rate": "about $12.40 an hour", "today": "about $38+",
            "month": "about $1,204+"},
        "notes": [],
    })
}

/// A pass's collection: a finding that wants a look, today with a cut
/// behind it, yesterday, and `rent` where it's an object.
fn collection(rent: &Value) -> Value {
    let mut today = line("period:today", "Today", "about $960 \u{b7} ahead");
    today["mark"] = json!("date");
    today["drawn"] = json!({"eyebrow": "today", "title": "",
        "facts": [{"id": "cache", "label": "Cache", "value": "$3.00"}]});
    today["rows"] = json!([line("today/model", "By Model", "")]);
    let mut burn = line("finding:burn", "Burning Fast", "3\u{d7} usual");
    burn["role"] = json!("warning");
    let mut whole = json!({
        "now": [today, line("period:yesterday", "Yesterday", "$700")],
        "findings": [burn], "more": [], "quiet": [line("quiet:today", "Today", "ahead")],
        "shown": ["finding:burn", "period:today", "period:yesterday"], "summaryRows": [],
        "today": "about $960 today \u{b7} ahead",
        "todaySpent": {"dollars": 960.0, "estimated": true, "said": "about $960"},
    });
    if rent.is_object() {
        whole["rent"] = rent.clone();
    }
    whole
}

/// What a collection is served as, by key.
fn served(whole: &Value) -> BTreeMap<String, Value> {
    Served::default().take(whole, &Words::default())
}

/// The keys of a place's rows at its top level, in the order the
/// launcher places them.
fn top(told: &BTreeMap<String, Value>, place: &str) -> Vec<String> {
    let mut rows: Vec<&Value> = told
        .values()
        .map(|record| &record["row"])
        .filter(|row| row["place"] == place && row.get("parent").is_none())
        .collect();
    rows.sort_by_key(|row| row["order"].as_i64());
    let key = |row: &&Value| row["key"].as_str().unwrap_or_default().to_owned();
    rows.iter().map(key).collect()
}

fn row<'a>(told: &'a BTreeMap<String, Value>, key: &str) -> &'a Value {
    &told[key]["row"]
}

// Where the account rents, the top of how things stand is three rows of
// today's in order: today's own row, key, cuts and all, named for the
// model calls and saying the day in its side; the machines, rent's day
// and month as floors where rent says them short, with a door to the
// agents daemon's Machines and no idle figure; and the two summed, a
// floor where either is. A finding that wants a look still comes first.
// What today's row copies and its drawer's title say its new name too,
// lest a pasted «Today: …» read as the day's whole, and the row is
// still found by the word «today», which its name no longer says.
#[test]
fn the_top_of_spend_is_three_rows_of_today_in_order() {
    let told = served(&collection(&rent()));
    assert_eq!(
        top(&told, PLACE),
        [
            "row:spend:finding:burn",
            CALLS,
            MACHINES,
            ALL_TOLD,
            "row:spend:period:yesterday"
        ],
        "the three rows don't stand in order where today's row stood"
    );
    let calls = row(&told, CALLS);
    assert_eq!(calls["name"], "Model Calls");
    assert_eq!(
        calls["side"],
        json!([{"said": "about $960 today \u{b7} ahead"}])
    );
    assert_eq!(
        calls["keywords"],
        json!(["today"]),
        "today's row is no longer found by the word its name said"
    );
    assert_eq!(calls["glyph"], "date", "today's row is otherwise as it was");
    assert_eq!(
        calls["acts"][0]["copy"], "Model Calls today: about $960 \u{b7} ahead",
        "what the row copies still says its old name"
    );
    assert_eq!(
        calls["drawer"]["title"], "Model Calls",
        "the row's drawer is still headed by its old name"
    );
    assert_eq!(calls["drawer"]["facts"][0]["said"], "$3.00");
    assert_eq!(
        row(&told, "row:spend:today/model")["parent"],
        CALLS,
        "today's cuts are no longer behind its row"
    );
    let machines = row(&told, MACHINES);
    assert_eq!(machines["name"], "Machines");
    assert_eq!(
        machines["side"],
        json!([{"said": "about $38+ today"}, {"said": "about $1,204+ this month"}])
    );
    assert_eq!(
        machines["held"],
        json!({"marked": true, "place": "agents:machines"})
    );
    assert_eq!(machines["note"], "about $12.40 an hour");
    assert_eq!(machines["depth"], 0);
    assert_eq!(
        machines["acts"],
        json!([{"key": "verb:copy",
            "copy": "Machines: about $38+ today, about $1,204+ this month"}])
    );
    assert_eq!(
        machines["drawer"],
        json!({"eyebrow": "today \u{b7} rent", "title": "Machines", "body": "", "facts": [
            {"name": "kelp", "said": "about $25+"},
            {"name": "tern", "said": "about $12+"},
            {"name": "wren", "said": "about $0.70+"},
        ]}),
        "the drawer isn't each machine's day, largest first, none under half a cent"
    );
    let text = machines.to_string().to_lowercase();
    assert!(
        !text.contains("idle"),
        "Machines says something of idle: {text}"
    );
    let all = row(&told, ALL_TOLD);
    assert_eq!(all["name"], "All Told");
    assert_eq!(all["side"], json!([{"said": "about $998+ today"}]));
    assert_eq!(all["note"], "model calls and machines");
}

// Rent unread, by its mark or by saying no hour, says the unread mark
// with why and never nought: no figure, no drawer, and the whole is the
// model calls alone, as a floor.
#[test]
fn rent_unread_says_the_mark_with_why_and_never_nought() {
    let why = "The hours kept can't be summed: disk I/O error.";
    let marked = json!({"unread": true, "rate": null, "today": 0.0, "month": 0.0,
        "hours": [], "machines": {}, "loose": 0.0, "seen": "", "from": "",
        "said": {"rate": "", "today": "", "month": ""}, "notes": [why]});
    let mut unmarked = marked.clone();
    unmarked["unread"] = Value::Null;
    for rent in [marked, unmarked] {
        let told = served(&collection(&rent));
        let machines = row(&told, MACHINES);
        assert_eq!(machines["side"], json!([{"said": "\u{2026}"}]), "of {rent}");
        assert_eq!(machines["note"], why);
        assert_eq!(
            machines.get("drawer"),
            None,
            "rent unread has no machine to say"
        );
        assert_eq!(machines["held"]["place"], "agents:machines");
        let text = machines.to_string();
        assert!(!text.contains('$'), "rent unread says an amount: {text}");
        let all = row(&told, ALL_TOLD);
        assert_eq!(all["side"], json!([{"said": "about $960+ today"}]));
        assert_eq!(
            all["note"],
            "model calls alone: the machines' rent is unread"
        );
    }
}

// Past twelve machines the drawer names the twelve that cost most today
// and counts the rest in one fact, with their day summed. Under a day
// counted whole, a machine the table has no rate for something of is
// still a floor, and so is the rest's sum where one of them is.
#[test]
fn machines_past_twelve_are_counted_as_the_rest() {
    let mut rent = rent();
    let machines: serde_json::Map<String, Value> = (1..=15)
        .map(|at| {
            let today = f64::from(at);
            (
                format!("m{at:02}"),
                json!({"rate": 1.0, "today": today, "month": today}),
            )
        })
        .collect();
    rent["machines"] = machines.into();
    rent["machines"]["m15"]["unpriced"] = json!(true);
    rent["machines"]["m02"]["unpriced"] = json!(true);
    rent["uncounted"] = json!({"today": 0, "month": 0});
    rent["said"] = json!({"rate": "about $15 an hour", "today": "about $120",
        "month": "about $120"});
    let told = served(&collection(&rent));
    let facts = row(&told, MACHINES)["drawer"]["facts"].as_array().cloned();
    let facts = facts.expect("the drawer's facts");
    let names: Vec<&str> = facts
        .iter()
        .filter_map(|fact| fact["name"].as_str())
        .collect();
    assert_eq!(
        names,
        [
            "m15", "m14", "m13", "m12", "m11", "m10", "m09", "m08", "m07", "m06", "m05", "m04",
            "3 more"
        ]
    );
    assert_eq!(
        facts[0]["said"], "about $15+",
        "a machine short of a rate isn't said as a floor"
    );
    assert_eq!(
        facts[1]["said"], "about $14",
        "a day counted whole is no floor"
    );
    assert_eq!(
        facts[12]["said"], "about $6.00+",
        "the rest's days, summed, a floor since one of them is"
    );
}

// A day rent counted whole is said without the floor's mark, in the sum
// too; and a day that counted nothing is said as nought, a floor unless
// every minute of it was counted under a list that speaks of now.
#[test]
fn a_floor_is_said_only_where_rent_says_its_day_short() {
    let mut rent = rent();
    rent["uncounted"] = json!({"today": 0, "month": 0});
    rent["said"]["today"] = json!("about $38");
    let told = served(&collection(&rent));
    assert_eq!(
        row(&told, MACHINES)["side"][0],
        json!({"said": "about $38 today"})
    );
    assert_eq!(
        row(&told, ALL_TOLD)["side"],
        json!([{"said": "about $998 today"}])
    );
    rent["today"] = json!(0.0);
    rent["machines"] = json!({});
    rent["said"]["today"] = json!("");
    let told = served(&collection(&rent));
    assert_eq!(
        row(&told, MACHINES)["side"][0],
        json!({"said": "$0.00 today"})
    );
    assert_eq!(
        row(&told, MACHINES).get("drawer"),
        None,
        "no machine cost a cent"
    );
    assert_eq!(
        row(&told, ALL_TOLD)["side"],
        json!([{"said": "about $960 today"}])
    );
    rent["uncounted"] = json!({"today": 40, "month": 0});
    let told = served(&collection(&rent));
    assert_eq!(
        row(&told, MACHINES)["side"][0],
        json!({"said": "$0.00+ today"})
    );
    assert_eq!(
        row(&told, ALL_TOLD)["side"],
        json!([{"said": "about $960+ today"}])
    );
    // With every minute counted but no list within the hour to speak
    // of now, as a last sample over an hour old read just past
    // midnight, nought is still a floor.
    rent["uncounted"] = json!({"today": 0, "month": 0});
    rent["rate"] = Value::Null;
    let told = served(&collection(&rent));
    assert_eq!(
        row(&told, MACHINES)["side"][0],
        json!({"said": "$0.00+ today"})
    );
}

// The split stands only where the collection says rent and a pass made
// it. An account that rents nothing keeps its one row of today as it
// was; a watch on hold keeps its one row; the list shown while the
// screen is shared has none of the three, each being an amount; and a
// collection that says no figure of the day's model calls, as an older
// watch's, has no sum to say.
#[test]
fn the_split_stands_only_over_rent_a_pass_wrote() {
    let told = served(&collection(&Value::Null));
    assert_eq!(
        top(&told, PLACE),
        [
            "row:spend:finding:burn",
            CALLS,
            "row:spend:period:yesterday"
        ]
    );
    assert_eq!(row(&told, CALLS)["name"], "Today");
    assert_eq!(
        row(&told, CALLS)["side"],
        json!([{"said": "about $960 \u{b7} ahead"}])
    );
    let mut held = collection(&rent());
    held["hold"] = json!(true);
    let told = served(&held);
    assert_eq!(
        row(&told, CALLS)["name"],
        "Today",
        "a hold's collection was split"
    );
    assert!(
        !told.contains_key(MACHINES),
        "a hold's collection was split"
    );
    let told = served(&collection(&rent()));
    assert_eq!(top(&told, QUIET), ["row:spend-quiet:quiet:today"]);
    let mut older = collection(&rent());
    older["todaySpent"] = Value::Null;
    let told = served(&older);
    assert_eq!(
        top(&told, PLACE),
        [
            "row:spend:finding:burn",
            CALLS,
            MACHINES,
            "row:spend:period:yesterday"
        ]
    );
}
