//! The cases of `lens.rs`, in a file of their own so the two stay short
//! enough to read: each lens as the contract writes it, the twelve it
//! shows and its fold, the figures a lens orders by, how full and what
//! a cell spent today on its row, and an ended cell's row.

use std::sync::Arc;
use std::time::Instant;

use serde_json::{Value, json};

use crate::contract;
use crate::holds::Wanted;
use crate::measured::Told;
use crate::standing::Standing;

#[test]
fn each_lens_is_made_as_the_contract_writes_it() {
    contract::holds("lens/standing/moving", &[]);
    contract::holds("lens/network/repo.kelp", &[]);
    contract::holds("lens/machine/heron", &[]);
}

// A stopped record that said no address, session or folder was a row
// with no name, keyed "cell:", that stepped in to the place "cell/".
#[test]
fn a_record_that_says_no_address_is_no_row_and_counts_in_no_place() {
    let blank = contract::inputs_but(|realm| {
        realm["session"]["s-blank"] = json!({
            "standing": "closed", "state": "ended", "here": true, "machine": "harbour",
            "changed": contract::now_ms() - 60_000});
    });
    for place in [
        "lens/standing/ended",
        "cells",
        "mycelium",
        "machine/harbour",
    ] {
        assert_eq!(
            contract::made_of(&blank, place, &[]),
            contract::made(place, &[]),
            "{place} is made as it is without that record"
        );
    }
}

#[test]
fn the_ended_lead_with_those_to_reopen_as_the_contract_writes_them() {
    contract::holds("lens/standing/ended", &[]);
}

/// The contract's one session to reopen is in a folder every machine
/// has, `/tmp`, since whether it's there is asked of the disk. This
/// one's folder is nowhere, and the node still holds its session,
/// ended.
#[test]
fn one_to_reopen_whose_folder_is_gone_warns_and_is_listed_once() {
    let mut inputs = contract::inputs();
    let lost = json!({"id": "s-oldc01", "cwd": "/nonexistent/charts",
        "title": "Old Charts", "address": "OLDC01"});
    let waiting = inputs
        .restore
        .as_mut()
        .map(|restore| &mut restore["sessions"]);
    waiting
        .and_then(Value::as_array_mut)
        .expect("the realm's sessions to reopen")
        .push(lost);
    let made = contract::made_of(&inputs, "lens/standing/ended", &[]);
    let said = |key: &str, field: &str| made.get(key).map(|record| record["row"][field].clone());
    assert_eq!(
        said("row:lens/standing/ended:reopen:s-oldc01", "hue"),
        Some(json!("alert")),
        "one whose folder is gone wears the alert"
    );
    assert_eq!(
        said("row:lens/standing/ended:reopen:s-moor01", "hue"),
        Some(json!("muted")),
        "and one whose folder is there doesn't"
    );
    assert!(
        !made.contains_key("row:lens/standing/ended:cell:OLDC01"),
        "a session to reopen that the node holds ended is listed once, to reopen"
    );
    assert_eq!(
        made["head:lens/standing/ended"]["head"]["said"], "2 to reopen",
        "and counted once"
    );
    assert_eq!(
        said("row:lens/standing/ended:act:reopen-all", "side"),
        Some(json!([{"said": "1 of 2", "keep": 2},
            {"said": "1 folder gone", "keep": 3, "hue": "alert"}])),
        "Reopen Them All says how many it can reopen and why not the rest"
    );
    let forget = |id: &str| {
        let acts = said(&format!("row:lens/standing/ended:reopen:{id}"), "acts");
        acts.map(|acts| acts[0].clone())
    };
    assert_eq!(
        forget("s-oldc01"),
        Some(
            json!({"key": "verb:agents:to-reopen:forget", "costly": false,
            "ask": {"ask": "forget", "session": "s-oldc01"}})
        ),
        "forgetting one that can't be reopened costs nothing, so it asks nothing first"
    );
    assert_eq!(
        forget("s-moor01"),
        Some(json!({"key": "verb:agents:to-reopen:forget",
            "ask": {"ask": "forget", "session": "s-moor01"}})),
        "while forgetting one that can be still asks, as its word says it does"
    );
}

#[test]
fn a_cell_in_line_says_its_place_where_another_says_it_is_moving() {
    let made = contract::made("lens/standing/moving", &[]);
    let said = |address: &str| {
        let row = &made[&format!("row:lens/standing/moving:cell:{address}")]["row"];
        (row["side"][0].clone(), row["held"]["standing"].clone())
    };
    assert_eq!(
        said("LAMP02"),
        (json!({"said": "2nd in line", "keep": 2}), json!("moving")),
        "one waiting its turn in the machine's queue says where it stands in it"
    );
    assert_eq!(
        said("TIDE01"),
        (json!({"said": "moving", "keep": 2}), json!("moving")),
        "and one at work says it is moving"
    );
}

#[test]
fn a_cell_in_line_that_needs_him_or_says_no_place_keeps_its_standings_word() {
    let first = |inputs: &crate::inputs::Inputs, place: &str| {
        let made = contract::made_of(inputs, place, &[]);
        made[&format!("row:{place}:cell:LAMP02")]["row"]["side"][0]["said"].clone()
    };
    let asks = contract::inputs_but(|realm| {
        realm["session"]["s-lamp02"]["presence"]["wants"] = json!({"kind": "question",
            "prompt": "which lamp?", "since": "2026-12-14T11:59:00.000Z"});
    });
    assert_eq!(
        first(&asks, &crate::cells_place::lens(Standing::Needs)),
        "needs you",
        "one that needs him says so, though its job waits in line"
    );
    let unplaced = contract::inputs_but(|realm| {
        for job in realm["job"].as_object_mut().into_iter().flatten() {
            if job.1["owner"]["session"] == "s-lamp02" {
                job.1.as_object_mut().map(|job| job.remove("place"));
            }
        }
    });
    assert_eq!(
        first(&unplaced, &crate::cells_place::lens(Standing::Moving)),
        "moving",
        "a waiting job that says no place gives no place in line to say"
    );
    // A waiting job that says 0 beside one that says a place.
    let beside = contract::inputs_but(|realm| {
        realm["job"]["j-beacon"]["place"] = json!(5);
        realm["job"]["a-first"] = json!({"state": "waiting", "place": 0,
            "owner": {"session": "s-lamp02"}});
    });
    assert_eq!(
        first(&beside, &crate::cells_place::lens(Standing::Moving)),
        "5th in line",
        "a place of 0 is none, and the nearest place another says is said"
    );
    let queue = |inputs: &crate::inputs::Inputs| {
        let page = contract::made_of(inputs, "cell/LAMP02", &[]);
        page["row:cell/LAMP02:queue"]["row"]["side"][0]["said"].clone()
    };
    assert_eq!(
        (queue(&contract::inputs()), queue(&unplaced)),
        (json!("2nd in line"), json!("none")),
        "its page says the place its job says, and none where it says none"
    );
}

#[test]
fn a_cell_past_four_fifths_of_its_context_says_how_full_first() {
    let nearly = json!({"context": {"used": 900_000, "limit": 1_000_000}});
    let inputs = contract::inputs_but(|realm| {
        for session in ["s-lamp01", "s-oldc01", "s-dory01"] {
            realm["session"][session]["presence"]["usage"] = nearly.clone();
        }
    });
    let side = |stands: Standing, address: &str| {
        let place = crate::cells_place::lens(stands);
        let made = contract::made_of(&inputs, &place, &[]);
        made[&format!("row:{place}:cell:{address}")]["row"]["side"].clone()
    };
    let quiet = side(Standing::Quiet, "KELP01");
    assert_eq!(
        (&quiet[0], &quiet[1]["said"]),
        (
            &json!({"said": "84% full", "keep": 4, "hue": "warning"}),
            &json!("answered")
        ),
        "how full leads, at the highest keep, ahead of an answer unread"
    );
    let needs = side(Standing::Needs, "LAMP01");
    assert_eq!(
        (&needs[0]["said"], &needs[1]["said"]),
        (&json!("90% full"), &json!("needs you")),
        "of one that needs him too, whose row wears its standing's ink"
    );
    assert_eq!(
        (
            &side(Standing::Ended, "OLDC01")[0]["said"],
            &side(Standing::Unreachable, "DORY01")[0]["said"]
        ),
        (&json!("ended"), &json!("out of reach")),
        "one ended or out of reach says none"
    );
    assert_eq!(
        side(Standing::Quiet, "SKIF01")[0]["said"],
        "quiet",
        "nor does one with room left"
    );
}

/// A cell's row's whole side in a place, so a case that says none
/// holds every item of it and not only that no amount is among them.
fn side(inputs: &crate::inputs::Inputs, place: &str, address: &str) -> Vec<Value> {
    let made = contract::made_of(inputs, place, &[]);
    let side = &made[&format!("row:{place}:cell:{address}")]["row"]["side"];
    side.as_array().cloned().unwrap_or_default()
}

/// The items of a side that say money.
fn amounts(side: &[Value]) -> Vec<Value> {
    let money = |item: &&Value| item["said"].as_str().is_some_and(|said| said.contains('$'));
    side.iter().filter(money).cloned().collect()
}

#[test]
fn a_cells_row_ends_with_what_it_spent_today_where_spend_watch_says_so() {
    let inputs = contract::inputs_but(|realm| {
        let over = &mut realm["spend"]["sessionsOver"];
        over["s-oldc01"] = over["s-tide01"].clone();
        over["s-skif01"] = json!({"today": {"dollars": 0.004, "said": ""}});
    });
    // The same realm with spend-watch saying nothing at all, nor
    // TIDE01's own harness what its calls cost.
    let bare = contract::inputs_but(|realm| {
        realm["spend"] = Value::Null;
        realm["session"]["s-tide01"]["presence"]["usage"]["pi.cost.usd"] = Value::Null;
    });
    let moving = crate::cells_place::lens(Standing::Moving);
    let (quiet, ended) = (
        crate::cells_place::lens(Standing::Quiet),
        crate::cells_place::lens(Standing::Ended),
    );
    let last = json!({"said": "$7.88", "keep": 1});
    let mut with = side(&bare, &moving, "TIDE01");
    with.push(last);
    assert_eq!(
        side(&inputs, &moving, "TIDE01"),
        with,
        "spend-watch's own figure, last on the side at the lowest keep"
    );
    for (place, address) in [(&quiet, "SKIF01"), (&quiet, "VOID01"), (&ended, "OLDC01")] {
        assert_eq!(
            side(&inputs, place, address),
            side(&bare, place, address),
            "none of a day under a cent, of one the watch says nothing of, or of one ended"
        );
    }
    let costly = side(&inputs, "lens/costliest", "TIDE01");
    assert_eq!(
        (amounts(&costly), costly.last()),
        (
            vec![json!({"said": "$7.88", "keep": 3})],
            Some(&json!({"said": "$7.88", "keep": 3}))
        ),
        "the costliest lens says it once, held longer"
    );
    // The memory before it is at the lowest keep a row says, and the
    // shell gives way the earlier of two alike, so the money says one
    // under it to go first there too.
    let heavy = side(&inputs, "lens/heaviest", "TIDE01");
    let ends: Vec<_> = heavy
        .iter()
        .rev()
        .take(2)
        .map(|item| &item["keep"])
        .collect();
    assert_eq!(
        (amounts(&heavy), ends),
        (
            vec![json!({"said": "$7.88", "keep": 0})],
            vec![&json!(0), &json!(1)]
        ),
        "the heaviest after what it holds, and the first to give way still"
    );
    let mut shared = contract::inputs();
    shared.sharing = true;
    assert_eq!(
        side(&shared, &moving, "TIDE01"),
        side(&bare, &moving, "TIDE01"),
        "and no amount while the screen is shared"
    );
}

#[test]
fn a_cells_row_says_an_amount_only_of_a_day_read_and_orders_by_the_book_that_said_it() {
    let moving = crate::cells_place::lens(Standing::Moving);
    // A session only the day's book names says its day, as its page
    // does; a file with no cut by session read no day, whatever its
    // book of days holds, and the row ends with no amount of the
    // watch's: with what TIDE01's own harness counts, as its page says
    // a floor there.
    let days = contract::inputs_but(|realm| realm["spend"]["sessionsOver"] = json!({}));
    let spanless = contract::inputs_but(|realm| realm["spend"]["sessionsOver"] = Value::Null);
    // A watch on hold that still names the session read no day either.
    let held = contract::inputs_but(|realm| {
        realm["spend"]["findings"] = json!([{"key": "held"}]);
    });
    let floor = vec![json!({"said": "about $6.42+", "keep": 1})];
    assert_eq!(
        [&days, &spanless, &held].map(|inputs| amounts(&side(inputs, &moving, "TIDE01"))),
        [
            vec![json!({"said": "$7.88", "keep": 1})],
            floor.clone(),
            floor
        ],
        "by the day's own word where its spans don't name it, and of a day the file \
         didn't read or a hold's no amount of the watch's: its own harness's floor"
    );
    // One only the day's book names has no amount to order by: the
    // costliest lens lists it, after every cell with one.
    let named = contract::inputs_but(|realm| {
        realm["spend"]["sessionsOver"]
            .as_object_mut()
            .expect("the realm's spans are a book")
            .remove("s-tide01");
    });
    let listed = contract::made_of(&named, "lens/costliest", &[]);
    let order = |address: &str| {
        listed[&format!("row:lens/costliest:cell:{address}")]["row"]["order"].as_i64()
    };
    assert!(
        order("KELP01") < order("TIDE01") && order("TIDE01") < order("CHAN01"),
        "it follows the least amount said and leads those of whom nothing is read: {:?}",
        [order("KELP01"), order("TIDE01"), order("CHAN01")]
    );
    assert_eq!(
        amounts(&side(&named, "lens/costliest", "TIDE01")),
        vec![json!({"said": "$7.88", "keep": 3})],
        "and says its day's word there"
    );
}

#[test]
fn an_ended_cell_says_when_it_closed_and_where_it_ran() {
    let inputs = contract::inputs_but(|realm| {
        let ended = &mut realm["session"]["s-oldc01"];
        ended["at"] = json!("2026-12-14T11:00:00.000Z");
        ended["presence"]["repo"] = json!("joel/charts");
    });
    let made = contract::made_of(&inputs, "lens/standing/ended", &[]);
    let row = &made["row:lens/standing/ended:cell:OLDC01"]["row"];
    assert_eq!(
        (&row["side"], &row["note"]),
        (
            &json!([{"said": "ended", "keep": 2},
                {"as": "moment", "at": 1_797_246_000_000_i64}]),
            &json!([{"said": "harbour \u{b7} joel/charts"}])
        ),
        "when its record says it closed, as a moment, and its machine and repository"
    );
}

#[test]
fn an_ended_cell_that_went_by_a_live_ones_address_answered_nothing() {
    let inputs = contract::inputs_but(|realm| {
        let mut twin = realm["session"]["s-oldc01"].clone();
        twin["presence"]["addresses"] = json!(["KELP01"]);
        twin["presence"]["session"] = json!("s-oldk01");
        realm["session"]["s-oldk01"] = twin;
    });
    let made = contract::made_of(&inputs, "lens/standing/ended", &[]);
    let row = &made["row:lens/standing/ended:cell:KELP01"]["row"];
    assert_eq!(
        row["side"][0]["said"], "ended",
        "the unread answer is the live cell's, and the ended one's row says none: {row}"
    );
    let live = &contract::made_of(&inputs, "cells", &[])["row:cells:cell:KELP01"]["row"];
    assert_eq!(
        live["side"][1]["said"], "answered",
        "while the live one still says it answered, after how full it is"
    );
    // The same of a talk still on its way to the live one.
    let inputs = contract::inputs_but(|realm| {
        let mut twin = realm["session"]["s-oldc01"].clone();
        twin["presence"]["addresses"] = json!(["KELP01"]);
        twin["presence"]["session"] = json!("s-oldk01");
        realm["session"]["s-oldk01"] = twin;
        let lines = &mut realm["talk"]["KELP01/talk-1797249000000"]["lines"];
        lines.as_array_mut().expect("the talk's lines").truncate(1);
    });
    let made = contract::made_of(&inputs, "lens/standing/ended", &[]);
    let row = &made["row:lens/standing/ended:cell:KELP01"]["row"];
    let live = &contract::made_of(&inputs, "cells", &[])["row:cells:cell:KELP01"]["row"];
    assert_eq!(
        (&row["side"][0]["said"], &live["side"][1]["said"]),
        (&json!("ended"), &json!("delivered")),
        "how far his talk has come is the live cell's to say, never the ended one's"
    );
}

#[test]
fn the_costliest_come_first_as_the_contract_writes_them() {
    contract::holds("lens/costliest", &[]);
}

#[test]
fn the_heaviest_come_first_as_the_contract_writes_them() {
    contract::holds("lens/heaviest", &[]);
}

/// The holds are read only while a maker says a place shows one,
/// so a place that shows them and stops saying so would show them
/// as they last stood, with nothing to say they had gone stale.
#[test]
fn the_holds_are_asked_for_by_the_heaviest_and_a_cells_page_alone() {
    let mut inputs = contract::inputs();
    let mut asks = |place: &str| {
        let wanted = Arc::new(Wanted::default());
        inputs
            .measured
            .hear(Told::Reads(Arc::clone(&wanted)), Instant::now());
        let made = contract::made_of(&inputs, place, &[]);
        assert!(!made.is_empty(), "{place} is made");
        wanted.wanted_at(Instant::now())
    };
    for place in ["lens/costliest", "lens/standing/moving", "cells"] {
        assert!(!asks(place), "{place} shows no hold, and asked for them");
    }
    for place in ["lens/heaviest", "lens/heaviest/rest", "cell/TIDE01"] {
        assert!(asks(place), "{place} shows a hold, and didn't ask for them");
    }
}

#[test]
fn a_budgets_cells_are_listed_as_the_contract_writes_them() {
    contract::holds("lens/budget/proxy", &[]);
}

// Draws On It: the cells spend-watch says draw on a budget, by each
// session's whole id, costliest first as the lens of the costliest is.
#[test]
fn a_budget_lists_the_living_cells_that_draw_on_it_and_no_other() {
    let keys = |inputs: &crate::inputs::Inputs, place: &str| -> Vec<String> {
        let made = contract::made_of(inputs, place, &[]);
        let mut rows: Vec<(i64, String)> = made
            .values()
            .filter(|record| record["row"]["kind"] == "cell")
            .filter_map(|record| {
                let key = record["key"].as_str()?.rsplit_once(':')?.1.to_owned();
                Some((record["row"]["order"].as_i64()?, key))
            })
            .collect();
        rows.sort();
        rows.into_iter().map(|(_, key)| key).collect()
    };
    let inputs = contract::inputs();
    assert_eq!(
        keys(&inputs, "lens/budget/proxy"),
        ["TIDE01", "REEF01"],
        "those that draw on it, the one that spent the most today first"
    );
    assert_eq!(
        keys(&inputs, "lens/budget/plan"),
        Vec::<String>::new(),
        "a budget no cell draws on lists none"
    );
    let ended = contract::inputs_but(|realm| {
        realm["budgets"]["sessions"]["s-oldc01"] = json!("proxy");
    });
    assert_eq!(
        keys(&ended, "lens/budget/proxy"),
        ["TIDE01", "REEF01"],
        "one that ended is in no budget's list, as it is in no machine's"
    );
    let mut unread = contract::inputs();
    for unsaid in [None, Some(json!({"v": 1, "budgets": []}))] {
        unread.budgets = unsaid;
        assert!(
            contract::made_of(&unread, "lens/budget/proxy", &[]).is_empty(),
            "with no book of who draws on what there is no such place, never an empty list"
        );
    }
    let mut shared = contract::inputs();
    shared.sharing = true;
    let listed = contract::made_of(&shared, "lens/budget/proxy", &[]);
    let said: String = listed.values().map(Value::to_string).collect();
    assert!(
        listed.len() == 3 && !said.contains('$'),
        "shared, the same cells under its head and no amount: {said}"
    );
}

#[test]
fn only_the_lens_ordered_by_what_each_cell_uses_and_its_fold_show_it() {
    for (name, shows) in [
        ("lens/heaviest", true),
        ("lens/heaviest/rest", true),
        ("lens/costliest", false),
        ("lens/heaviest/more", false),
        ("lens/machine/heaviest", false),
        ("heaviest", false),
    ] {
        assert_eq!(
            super::shows_uses(name),
            shows,
            "whether {name} lists cells by what each uses"
        );
    }
}
