//! The cases of the place of a cell's turns (`place.rs`): what its rows
//! say of a page the spend watch answered, of each way it gave none,
//! and while the screen is shared.

use serde_json::{Value, json};

use super::super::{Answer, PAGE, Unsaid};
use super::brief;
use crate::contract;
use crate::inputs::Inputs;

/// The place of the contract's cell the watch answered of.
const PLACE: &str = "cell/TIDE01/turns";

/// The unread mark.
const MARK: &str = "\u{2026}";

/// The rows of `place` as made of `inputs`, in the order they are
/// drawn.
fn rows_of(inputs: &Inputs, place: &str) -> Vec<Value> {
    let made = contract::made_of(inputs, place, &[]);
    let mut rows: Vec<Value> = made.values().map(|record| record["row"].clone()).collect();
    rows.sort_by_key(|row| row["order"].as_i64());
    rows
}

/// The rows of the contract's cell's turns as made of `inputs`.
fn drawn(inputs: &Inputs) -> Vec<Value> {
    rows_of(inputs, PLACE)
}

/// The contract's realm with the watch's answer changed by `change`.
fn answered(change: impl FnOnce(&mut Value)) -> Inputs {
    contract::inputs_but(|realm| change(&mut realm["turns"]["answer"]))
}

/// The contract's realm with the watch having said `reply` of the
/// contract's cell and nothing before it.
fn replied(reply: &Value) -> Inputs {
    contract::inputs_but(|realm| realm["turns"]["answer"] = reply.clone())
}

/// What a row says at its right, each item's words.
fn side(row: &Value) -> Vec<&str> {
    let side = row["side"].as_array().into_iter().flatten();
    side.filter_map(|item| item["said"].as_str()).collect()
}

/// What a row's drawer says under `name`.
fn fact<'r>(row: &'r Value, name: &str) -> Option<&'r str> {
    let facts = row["drawer"]["facts"].as_array()?;
    facts.iter().find(|fact| fact["name"] == name)?["said"].as_str()
}

/// A row's id: its key after its place's.
fn id(row: &Value) -> &str {
    let key = row["key"].as_str().expect("a key");
    key.strip_prefix("row:cell/TIDE01/turns:").unwrap_or(key)
}

/// One turn as the watch answers it, at `at` with `dollars`.
fn turn(at: i64, dollars: f64) -> Value {
    json!({"at": at, "model": "claude-opus-4-7", "kind": "agent", "budget": "proxy",
        "dollars": dollars, "estimated": true,
        "tokens": {"input": 1, "output": 2, "cache_read": 3, "cache_write": 4}})
}

#[test]
fn the_contract_writes_a_cells_turns_as_made() {
    contract::holds(PLACE, &[]);
}

#[test]
fn a_page_is_what_its_turns_are_over_then_each_turn_then_earlier() {
    let rows = drawn(&contract::inputs());
    let ids: Vec<&str> = rows.iter().map(id).collect();
    assert_eq!(
        ids,
        [
            "over",
            "turn:1797249480000",
            "turn:1797249300000",
            "turn:1797247800000",
            "turn:1797247800000:2",
            "turn:1797246000000",
            "turn:1797244200000",
            "earlier",
        ],
        "newest first, a second turn of one millisecond keyed apart from the first"
    );
    let names: Vec<&str> = rows.iter().filter_map(|row| row["name"].as_str()).collect();
    assert_eq!(
        names,
        [
            "Model Calls",
            "Answer",
            "Answer",
            "Side Call",
            "Side Call",
            "Rebuild",
            "Answer",
            "Earlier"
        ],
        "each turn is named for what it was"
    );
    assert_eq!(
        side(&rows[0]),
        [
            "212 since {time}",
            "about $0.08 \u{b7} about $0.61 at the 95th"
        ],
        "how many the watch keeps and since when, then the median and the 95th"
    );
    assert_eq!(
        (&rows[0]["side"][0]["at"], &rows[0]["side"][0]["as"]),
        (&json!(1_796_731_200_000_i64), &json!("moment")),
        "the shell words the moment the watch says they are since"
    );
    assert_eq!(
        (&rows[1]["side"][0]["at"], side(&rows[1])),
        (
            &json!(1_797_249_480_000_i64),
            vec!["about $0.08", "opus-4-7"]
        ),
        "a turn says when, about what, and its model in few words"
    );
    let said = |name: &str| fact(&rows[1], name).map(str::to_owned);
    let facts = [
        "Model",
        "Budget",
        "Kind",
        "In",
        "Out",
        "Read From Cache",
        "Written To Cache",
    ];
    assert_eq!(
        facts.map(said),
        [
            "claude-opus-4-7",
            "Your AI proxy token",
            "agent",
            "12",
            "840",
            "148,200",
            "2,100"
        ]
        .map(|said| Some(said.to_owned())),
        "its drawer says the model whole, its budget as he calls it, its kind as logged \
         and each count of tokens"
    );
}

#[test]
fn under_five_turns_only_the_count_is_said() {
    let few = answered(|answer| {
        answer["over"] = json!({"since": 1_797_244_200_000_i64, "count": 4});
    });
    let over = &drawn(&few)[0];
    assert_eq!(
        side(over),
        ["4 since {time}"],
        "the watch leaves the median and the 95th out under five turns, and so does the row"
    );
    assert_eq!(
        (fact(over, "Median"), fact(over, "Ninety-Fifth Percentile")),
        (None, None),
        "and its drawer says neither"
    );
    // A session wholly on a plan: the watch says each turn as nothing,
    // and so their median and 95th.
    let planned = answered(|answer| {
        answer["over"] = json!({"since": 1_797_244_200_000_i64, "count": 9,
            "median": 0.0, "p95": 0.0});
    });
    let over = &drawn(&planned)[0];
    assert_eq!(
        (
            side(over),
            fact(over, "Median"),
            fact(over, "Ninety-Fifth Percentile")
        ),
        (vec!["9 since {time}"], None, None),
        "a 95th of nothing is a plan's nought and no amount, so only the count is said"
    );
    let mostly = answered(|answer| {
        answer["over"] = json!({"since": 1_797_244_200_000_i64, "count": 9,
            "median": 0.0, "p95": 0.4});
    });
    assert_eq!(
        side(&drawn(&mostly)[0]),
        [
            "9 since {time}",
            "under a cent \u{b7} about $0.40 at the 95th"
        ],
        "where some turn came to something both are said, a median of nothing as under a cent"
    );
    let none = answered(|answer| {
        answer["turns"] = json!([]);
        answer["more"] = json!(false);
        answer["over"] = json!({"since": 1_796_731_200_000_i64, "count": 0});
    });
    let rows = drawn(&none);
    assert_eq!(
        (rows.len(), side(&rows[0])),
        (1, vec!["none"]),
        "a session the watch keeps no turn of says none, never nothing as a number"
    );
}

#[test]
fn a_cold_cache_is_marked_but_on_the_first_turn_kept_on_its_model() {
    let rows = drawn(&contract::inputs());
    let cold: Vec<&str> = rows
        .iter()
        .filter(|row| side(row).contains(&"cache cold"))
        .map(id)
        .collect();
    assert_eq!(
        cold,
        ["turn:1797249300000"],
        "only the turn that read nothing from the cache and wrote to it: one that wrote \
         nothing either, as a side call, held no cache to go cold"
    );
    let marked = &rows[2];
    assert_eq!(
        marked["side"][2],
        json!({"said": "cache cold", "hue": "warning", "keep": 2}),
        "said in the warning's role, as nothing else on the page is"
    );
    assert_eq!(
        fact(marked, "Cache"),
        Some("gone cold: it read nothing from the cache and wrote 151,000 tokens to it again"),
        "and its drawer says what going cold was"
    );
    assert_eq!(fact(&rows[1], "Cache"), None, "a warm turn says none of it");
    // The same turn as the oldest the watch keeps: the last of a page
    // with none older.
    let first = answered(|answer| {
        let cold = answer["turns"][1].clone();
        answer["turns"] = json!([answer["turns"][0].clone(), cold]);
        answer["more"] = json!(false);
    });
    let rows = drawn(&first);
    assert_eq!(
        (rows.len(), side(&rows[2]), fact(&rows[2], "Cache")),
        (3, vec!["about $0.97", "opus-4-7"], None),
        "the session's first kept turn had nothing to read, so it is no cache gone cold, \
         and with none older there is no Earlier"
    );
    // A side call on another model, logged ahead of the first answer:
    // a cache is a model's own, so that answer still had none to read.
    let ahead = answered(|answer| {
        let (cold, titles) = (answer["turns"][1].clone(), answer["turns"][2].clone());
        answer["turns"] = json!([cold, titles]);
        answer["more"] = json!(false);
    });
    assert_eq!(
        side(&drawn(&ahead)[1]),
        ["about $0.97", "opus-4-7"],
        "the first answer is no cache gone cold for a side call on another model before it"
    );
    // With an older turn on its own model kept, it had a cache to read.
    let after = answered(|answer| {
        let (warm, cold) = (answer["turns"][0].clone(), answer["turns"][1].clone());
        answer["turns"] = json!([cold, warm]);
        answer["more"] = json!(false);
    });
    assert!(
        side(&drawn(&after)[1]).contains(&"cache cold"),
        "a turn after another on its model went cold, on the watch's last page too"
    );
    // And the last of a page that older ones follow is not the first.
    let more = answered(|answer| {
        let cold = answer["turns"][1].clone();
        answer["turns"] = json!([answer["turns"][0].clone(), cold]);
    });
    assert!(
        side(&rows_of(&more, PLACE)[2]).contains(&"cache cold"),
        "a page's last turn is the first kept only where the watch keeps none older"
    );
}

#[test]
fn a_turn_said_as_nothing_on_a_budget_that_is_no_plan_is_under_a_cent() {
    // The watch says a turn on a key as nothing, and not estimated,
    // where its list price is nothing and nothing has billed.
    let free = |answer: &mut Value| {
        answer["turns"][0]["dollars"] = json!(0.0);
        answer["turns"][0]["estimated"] = json!(false);
    };
    let metered = contract::inputs_but(|realm| {
        realm["budgets"]["budgets"][0]["kind"] = json!("plan");
        realm["budgets"]["budgets"][1]["kind"] = json!("cap");
        free(&mut realm["turns"]["answer"]);
    });
    let rows = drawn(&metered);
    assert_eq!(
        (side(&rows[1]), side(&rows[6])),
        (
            vec!["under a cent", "opus-4-7"],
            vec!["Your plan", "opus-4-7"]
        ),
        "a budget its file says is no plan is never said as a plan's turn, and a plan's is"
    );
    let unsaid = answered(free);
    assert_eq!(
        side(&drawn(&unsaid)[1]),
        ["Your AI proxy token", "opus-4-7"],
        "where the file says no kind the turn says its budget, and never nothing alone"
    );
}

#[test]
fn a_plans_turn_says_the_plan_and_a_small_one_that_it_is_under_a_cent() {
    let rows = drawn(&contract::inputs());
    let plan = &rows[6];
    assert_eq!(
        (side(plan), fact(plan, "Amount")),
        (vec!["Your plan", "opus-4-7"], Some("Your plan")),
        "a turn that drew on a plan says the plan by his name for it"
    );
    let whole = rows.iter().map(Value::to_string).collect::<String>();
    assert!(
        !whole.contains("$0\"") && !whole.contains("$0.00"),
        "and no turn says nothing as an amount: {whole}"
    );
    assert_eq!(
        (side(&rows[3]), fact(&rows[3], "Amount")),
        (vec!["under a cent", "haiku-4-5"], Some("under a cent")),
        "under half a cent says so, where the figures would round it to nothing"
    );
    // A budget the budgets file doesn't name is said as the watch
    // names it, and so is every one before the file is read.
    let mut unread = contract::inputs();
    unread.budgets = None;
    assert_eq!(
        side(&rows_of(&unread, PLACE)[6]),
        ["plan", "opus-4-7"],
        "with no budgets read the plan goes by the watch's name for it"
    );
}

#[test]
fn a_shared_screen_shows_no_amount_and_keeps_the_rest() {
    let mut shared = contract::inputs();
    shared.sharing = true;
    let rows = drawn(&shared);
    let whole = rows.iter().map(Value::to_string).collect::<String>();
    for amount in [
        "$",
        "under a cent",
        "about",
        "95th",
        "Percentile",
        "Median",
        "Amount",
        "add up",
    ] {
        assert!(
            !whole.contains(amount),
            "a shared screen says {amount} of a turn: {whole}"
        );
    }
    assert_eq!(rows.len(), 8, "every row stays");
    assert_eq!(
        (side(&rows[6]), fact(&rows[6], "Budget")),
        (vec!["opus-4-7"], Some("Your plan")),
        "a plan's turn says no plan where its amount would be, and its budget stays a fact"
    );
    assert_eq!(
        side(&rows[0]),
        ["212 since {time}"],
        "how many and since when stay"
    );
    assert_eq!(
        (
            &rows[2]["side"][0]["at"],
            side(&rows[2]),
            fact(&rows[2], "Written To Cache"),
            &rows[2]["acts"][0],
        ),
        (
            &json!(1_797_249_300_000_i64),
            vec!["cache cold", "opus-4-7"],
            Some("151,000"),
            &json!({"key": "verb:copy", "copy": "opus-4-7"}),
        ),
        "a turn keeps when, its cache gone cold, its model and its tokens, and copies no amount"
    );
}

#[test]
fn turns_that_cant_be_said_say_the_mark_and_why() {
    let cases = [
        (
            json!({"error": {"code": "not-answering", "message": "no pass yet"}}),
            "the spend watch has priced no pass yet",
        ),
        (
            json!({"error": {"code": "not-done", "message": "history unread"}}),
            "the spend watch couldn't read its history",
        ),
        (
            json!({"error": {"code": "unknown-ask", "message": "no such ask"}}),
            "the spend watch is older than this figure",
        ),
        (
            json!({"error": {"code": "bad-ask", "message": "a limit is a whole number"}}),
            "the spend watch refused the ask",
        ),
        (
            json!({"turns": [], "more": false}),
            "the spend watch's answer couldn't be read",
        ),
    ];
    for (reply, why) in cases {
        let inputs = replied(&reply);
        let rows = drawn(&inputs);
        assert_eq!(rows.len(), 1, "{reply} leaves one row");
        assert_eq!(
            (side(&rows[0]), fact(&rows[0], "Model Calls")),
            (vec![MARK], Some(why)),
            "{reply} says the mark, with why in its drawer"
        );
        contract::page_caused(&inputs, PLACE);
    }
    // Each way the ask itself can fail, which no line of the watch's
    // says.
    let failed = [
        (
            Unsaid::Unreached,
            "the spend watch can't be reached on this machine",
        ),
        (
            Unsaid::Silent,
            "the spend watch took the ask and didn't answer",
        ),
    ];
    for (unsaid, why) in failed {
        let inputs = contract::inputs();
        let answer = Answer::Unsaid(unsaid);
        inputs.turns.answered("TIDE01", "s-tide01", answer);
        let rows = drawn(&inputs);
        assert_eq!(
            (rows.len(), side(&rows[0]), fact(&rows[0], "Model Calls")),
            (1, vec![MARK], Some(why)),
            "{unsaid:?} says the mark, with why in its drawer"
        );
        contract::page_caused(&inputs, PLACE);
    }
    // Nothing held of the cell: its place is watched ahead of the step
    // into it, and asked only as it is shown.
    let unasked = contract::inputs_but(|realm| {
        realm.as_object_mut().expect("a realm").remove("turns");
    });
    let rows = drawn(&unasked);
    assert_eq!(
        (rows.len(), side(&rows[0]), fact(&rows[0], "Model Calls")),
        (1, vec![MARK], Some("the spend watch is being asked")),
        "before any answer the row holds its place with the mark"
    );
    contract::page_caused(&unasked, PLACE);
    // Held of the session that had the address before: not this one's.
    let taken = contract::inputs_but(|realm| realm["turns"]["session"] = json!("s-before"));
    assert_eq!(
        side(&rows_of(&taken, PLACE)[0]),
        [MARK],
        "turns read of another session at the address are never said of this one"
    );
}

#[test]
fn a_session_the_watch_holds_no_log_of_says_so_in_words() {
    let refusal = json!({"error": {"code": "no-session", "message": "no log of it"}});
    let far = replied(&refusal);
    let rows = drawn(&far);
    assert_eq!(
        (rows.len(), side(&rows[0]), fact(&rows[0], "Model Calls")),
        (
            1,
            vec!["not counted"],
            Some("the spend watch here holds no log of this cell, which runs on heron")
        ),
        "no figure exists, so words and never the mark; a cell on another machine says \
         whose watch has its log"
    );
    let here = contract::inputs_but(|realm| {
        realm["turns"] = json!({"address": "SKIF01", "session": "s-skif01", "answer": refusal});
    });
    let rows = rows_of(&here, "cell/SKIF01/turns");
    assert_eq!(
        (side(&rows[0]), fact(&rows[0], "Model Calls")),
        (
            vec!["not counted"],
            Some("the spend watch holds no log of this cell")
        ),
        "a cell on this machine says only that the watch holds no log of it"
    );
    // A cell whose presence says no session id: the watch keeps its
    // logs by that id, so it holds none, and is asked for nothing.
    let nameless = contract::inputs_but(|realm| {
        let presence = realm["session"]["s-skif01"]["presence"].as_object_mut();
        presence.expect("a presence").remove("session");
    });
    let (stirs, stirred) = std::sync::mpsc::sync_channel(1);
    nameless.turns.stirred_by(stirs);
    let rows = rows_of(&nameless, "cell/SKIF01/turns");
    assert_eq!(
        (side(&rows[0]), stirred.try_recv().ok()),
        (vec!["not counted"], None),
        "a cell that says no session id is not counted, and never said to be being asked"
    );
}

#[test]
fn earlier_asks_the_page_before_the_last_turn_and_says_how_its_ask_stands() {
    let inputs = contract::inputs();
    let earlier = drawn(&inputs).pop().expect("a last row");
    assert_eq!(
        (&earlier["kind"], &earlier["acts"]),
        (
            &json!("act"),
            &json!([{"key": "verb:agent:earlier", "ask":
                {"ask": "turns", "address": "TIDE01", "before": 1_797_244_200_000_i64}}])
        ),
        "Return asks the turns before the page's last, by its moment as the watch gave it"
    );
    assert_eq!(
        side(&earlier),
        [""; 0],
        "and says nothing while none is out"
    );
    let kept = &inputs.turns;
    assert_eq!(
        kept.earlier("TIDE01", 1_797_244_200_000),
        Some("s-tide01".to_owned()),
        "the press is taken of the page held"
    );
    let asking = drawn(&inputs).pop().expect("a last row");
    assert_eq!(
        (side(&asking), fact(&asking, "Earlier")),
        (vec![MARK], Some("the spend watch is being asked")),
        "while its ask is out it says the mark"
    );
    assert_eq!(
        (&asking["acts"][0]["key"], &asking["acts"][1]["step"]),
        (&json!("verb:agent:earlier"), &json!("drawer")),
        "Return still asks, and why is a peek away"
    );
    let silent = super::super::Answer::Unsaid(super::super::Unsaid::Silent);
    kept.took_earlier("TIDE01", 1_797_244_200_000, silent);
    let unanswered = drawn(&inputs);
    assert_eq!(
        (
            unanswered.len(),
            fact(unanswered.last().expect("a last row"), "Earlier")
        ),
        (8, Some("the spend watch took the ask and didn't answer")),
        "an ask not answered leaves the page standing and says why on Earlier"
    );
}

#[test]
fn a_full_page_is_fifty_rows() {
    let full = answered(|answer| {
        let asked = i64::try_from(PAGE).expect("a page's size");
        let turns = (0..asked).map(|nth| turn(1_797_249_480_000 - nth * 60_000, 0.05));
        answer["turns"] = turns.collect();
    });
    assert_eq!(
        drawn(&full).len(),
        50,
        "what they are over, the turns a page asks the watch for and Earlier are the \
         fifty rows a list holds at the most"
    );
}

#[test]
fn a_models_name_is_said_in_few_words() {
    assert_eq!(
        [
            "claude-opus-4-7",
            "claude-haiku-4-5-20251001",
            "gpt-5",
            "claude-3-opus"
        ]
        .map(brief),
        ["opus-4-7", "haiku-4-5", "gpt-5", "3-opus"],
        "without its maker's name and the day it was cut, and whole where it has neither"
    );
}

#[test]
fn a_turn_on_a_cells_page_steps_in_to_its_turns() {
    let page = contract::made_of(&contract::inputs(), "cell/TIDE01", &[]);
    let acts = &page["row:cell/TIDE01:spend:turn"]["row"]["acts"];
    assert_eq!(
        acts,
        &json!([
            {"key": "verb:more", "step": "rows", "to": PLACE},
            {"key": "verb:copy", "copy": "$0.16"},
            {"key": "verb:details", "step": "drawer"},
        ]),
        "Return steps in to the turns one by one, and its copy and its peek stay"
    );
    // A cell nothing is known of spending still leads there, where the
    // watch is asked of it.
    let page = contract::made_of(&contract::inputs(), "cell/SKIF01", &[]);
    assert_eq!(
        page["row:cell/SKIF01:spend:turn"]["row"]["acts"][0],
        json!({"key": "verb:more", "step": "rows", "to": "cell/SKIF01/turns"}),
        "whatever the row itself says"
    );
}
