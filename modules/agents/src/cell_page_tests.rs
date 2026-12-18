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
        // The node counts a carry stuck half an hour after its order.
        realm["session"]["s-reef02"]["stuck"] = json!({"why": "carry-stuck",
            "since": ordered + 1_800_000, "by": "node", "of": "tern never answered"});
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
        Some(&json!([{"said": "carried to petrel by Tide Tables \u{b7} tern never answered"}])),
        "a carry the node says is stuck is noted as Carried's own row notes it"
    );
    assert_eq!(
        row("REEF02").map(|row| &row["side"][1]),
        Some(&json!({"as": "lasted", "at": ordered})),
        "since it was ordered, as Carried says, and not since the node counted it stuck"
    );
    assert!(
        row("LAMP02").is_none(),
        "one whose carry was refused never left, and isn't stuck"
    );
    assert_eq!(
        row("NETS01").map(|row| &row["note"]),
        Some(&json!([{
            "said": "a question of its goes unanswered \u{b7} [4c1d09aa] to TIDE01"
        }])),
        "its session's own reason is said in the place's words, then what it is stuck on"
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
    let said = "a question of its goes unanswered \u{b7} [4c1d09aa] to TIDE01";
    let page = contract::made_of(&inputs, "cell/NETS01", &["drawer:cell:NETS01"]);
    assert_eq!(
        page["row:cell/NETS01:waiting-on"]["row"]["side"][0]["said"], said,
        "a reason its session says is the same sentence on its page, never its key"
    );
    let facts = &page["drawer:cell:NETS01"]["drawer"]["facts"];
    assert!(
        (facts.as_array().into_iter().flatten())
            .any(|fact| *fact == json!({"name": "Waiting On", "said": said})),
        "and in its drawer: {facts}"
    );
}

/// What the page of the cell at `address` says it waits on, what its
/// drawer's Waiting On says, and the side of its Since.
fn waits_and_since(inputs: &crate::inputs::Inputs, address: &str) -> (Value, Value, Value) {
    let drawn = format!("drawer:cell:{address}");
    let page = contract::made_of(inputs, &format!("cell/{address}"), &[&drawn]);
    let side = |id: &str| page[&format!("row:cell/{address}:{id}")]["row"]["side"].clone();
    let facts = page[&drawn]["drawer"]["facts"].as_array().cloned();
    let mut facts = facts.unwrap_or_default().into_iter();
    let fact = facts.find(|fact| fact["name"] == "Waiting On");
    (
        side("waiting-on")[0]["said"].clone(),
        fact.map_or(Value::Null, |fact| fact["said"].clone()),
        side("since"),
    )
}

// A cell whose session said `peer-silent` read «stuck» on its row while
// its page and its drawer said only the line its strip waits on, and
// its Since a bare «…» beside a row that said since when (XY9H5C at
// Joel's laptop, 2026-12-17).
#[test]
fn what_holds_a_stuck_cell_leads_what_its_strip_says_it_waits_on() {
    let said = "a question of its goes unanswered \u{b7} [4c1d09aa] to TIDE01";
    let strip = |text: &str| {
        contract::inputs_but(|realm| {
            realm["session"]["s-nets01"]["presence"]["strip"] =
                json!({"waitingOn": {"text": text, "at": "2026-12-14T11:41:00.000Z"}});
        })
    };
    let (page, drawer, since) = waits_and_since(&strip("the tide tables"), "NETS01");
    assert_eq!(
        page,
        json!(format!("{said} \u{b7} the tide tables")),
        "its page leads with the sentence its row notes, then its strip's own line"
    );
    assert_eq!(
        drawer,
        json!(format!("{said} \u{b7} the tide tables \u{b7} {{time}}")),
        "and so does its drawer, ahead of when its strip said that"
    );
    assert_eq!(
        since,
        json!([{"as": "moment", "at": 1_797_248_880_000_i64}]),
        "Since says the moment its row's lasted counts from"
    );
    let (page, drawer, _) = waits_and_since(&strip(said), "NETS01");
    assert_eq!(
        (page, drawer),
        (json!(said), json!(format!("{said} \u{b7} {{time}}"))),
        "a strip that says the same thing is said once"
    );
}

#[test]
fn a_stuck_cell_always_says_what_holds_it_and_since_never_guesses() {
    let until = contract::now_ms() - 7 * 60_000;
    let late = contract::inputs_but(|realm| {
        realm["session"]["s-tide01"]["presence"]["waits"] =
            json!([{"job": "j7", "until": clock::text_of(until)}]);
    });
    let (page, drawer, since) = waits_and_since(&late, "TIDE01");
    assert_eq!(
        (page, drawer),
        (
            json!("a job it waits on is past its time"),
            json!("a job it waits on is past its time")
        ),
        "a late job that has no label is still said, in the place's words"
    );
    assert_eq!(
        since,
        json!([{"as": "moment", "at": until}]),
        "and it stands since the job's time ended"
    );
    let stuck = |stuck: Value| {
        let inputs = contract::inputs_but(|realm| {
            realm["session"]["s-nets01"]["presence"]["stuck"] = stuck;
        });
        waits_and_since(&inputs, "NETS01")
    };
    let (page, _, since) = stuck(json!({"by": "session", "since": "soon"}));
    assert_eq!(
        (page, since),
        (
            json!("it says it is stuck, and not why"),
            json!([{"said": "\u{2026}"}])
        ),
        "one that says no reason says so, and a time it writes that can't be read is unread"
    );
    let (_, _, since) = stuck(json!({"by": "session", "why": "peer-silent"}));
    assert_eq!(
        since,
        json!([{"said": "not said"}]),
        "one whose record holds no such time says so in words"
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
fn a_drawer_leads_with_what_he_asked_and_its_answer() {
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
    let read = drawn(&answer_read());
    assert_eq!(led(&read), talk, "an answer he read still leads");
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

// The plan has a cell lead to its heavy work; the rows said how much it
// ran and where it stood in line, and led nowhere.
#[test]
fn a_cells_heavy_work_leads_to_the_queue_and_none_leads_nowhere() {
    let steps = |address: &str, id: &str| {
        let place = format!("cell/{address}");
        let row = contract::made(&place, &[])[&format!("row:{place}:{id}")]["row"].clone();
        let said = row["side"][0]["said"].clone();
        (
            said,
            row["acts"][0]["key"].clone(),
            row["acts"][0]["to"].clone(),
        )
    };
    for (id, said) in [("runs", "1 waiting"), ("queue", "2nd in line")] {
        assert_eq!(
            steps("LAMP02", id),
            (json!(said), json!("verb:more"), json!("queue")),
            "{id}: a cell with work in the queue steps to the queue first"
        );
        assert_eq!(
            steps("TIDE01", id),
            (json!("none"), json!("verb:copy"), Value::Null),
            "{id}: a cell with none there copies what it says and steps nowhere"
        );
    }
}

// A cell's tree, who started it and its runs were figures that led
// nowhere, and its Landed led to every cell's landings.
#[test]
fn what_a_cells_page_names_leads_to_its_own_place_and_none_leads_nowhere() {
    let row = |address: &str, id: &str| {
        let place = format!("cell/{address}");
        contract::made(&place, &[])[&format!("row:{place}:{id}")]["row"].clone()
    };
    // Where its step in leads: its own rows where it names no place.
    let leads = |address: &str, id: &str| {
        let row = row(address, id);
        let acts = row["acts"].as_array().cloned().unwrap_or_default();
        let step = acts.into_iter().find(|act| act["step"] == "rows");
        step.map(|step| step["to"].as_str().unwrap_or("its rows").to_owned())
    };
    let to = |place: &str| Some(place.to_owned());
    assert_eq!(
        (leads("TIDE01", "tree"), leads("REEF02", "tree")),
        (to("repository/github%3Ajoel%2Fkelp"), None),
        "a tree leads to its repository in Code, and a cell with none leads nowhere"
    );
    assert_eq!(
        (
            leads("REEF02", "started-by"),
            row("REEF02", "started-by")["thing"].clone()
        ),
        (to("cell/TIDE01"), json!("cell:TIDE01")),
        "a cell another started leads to that cell's page, a door as any cell's row is"
    );
    assert_eq!(
        (leads("TIDE01", "started-by"), leads("REEF01", "started-by")),
        (None, None),
        "one Joel started, and one whose start isn't read, name no cell to lead to"
    );

    assert_eq!(
        (leads("TIDE01", "spend:runs"), leads("REEF02", "spend:runs")),
        (to("runs"), None),
        "runs that cost something lead to Runs, and runs unread lead nowhere"
    );
    assert_eq!(
        (leads("TIDE01", "landed"), leads("NETS01", "landed")),
        (to("its rows"), None),
        "Landed leads to this cell's landings under it, never to every cell's, and a \
         cell that landed nothing leads nowhere"
    );
    let page = contract::made("cell/TIDE01", &[]);
    let mut under: Vec<(i64, &str, &str)> = page
        .values()
        .map(|record| &record["row"])
        .filter(|row| row["parent"] == "row:cell/TIDE01:landed")
        .filter_map(|row| {
            let (order, name) = (row["order"].as_i64()?, row["name"].as_str()?);
            Some((order, name, row["acts"][0]["to"].as_str()?))
        })
        .collect();
    under.sort_unstable();
    assert_eq!(
        under
            .iter()
            .map(|(_, name, to)| (*name, *to))
            .collect::<Vec<_>>(),
        [
            (
                "Print the spring tides",
                "landing/s-tide01 kelp#41 2026-12-14T11%3A10%3A00Z"
            ),
            (
                "Print the neap tides",
                "landing/s-tide01 kelp#40 2026-12-13T13%3A00%3A00Z"
            ),
        ],
        "each of its landings is a row, the newest first, that leads to its own in Landed"
    );
}
