//! The cases of a cell's AI Spend (`cell_page.rs`), in a file of their
//! own beside the page's other cases: what the row and the figures
//! under it say of a day spend-watch read, of one it didn't, and while
//! the screen is shared.

use serde_json::{Value, json};

use crate::contract;
use crate::inputs::Inputs;

/// The figures read under AI Spend's row: Today, This Week, This Month
/// and Its Runs.
const FIGURES: [&str; 4] = ["spend:today", "spend:week", "spend:month", "spend:runs"];

/// The rows of `cell`'s page by the id of each.
fn page(inputs: &Inputs, cell: &str) -> impl Fn(&str) -> Value {
    let place = format!("cell/{cell}");
    let page = contract::made_of(inputs, &place, &[]);
    move |id: &str| page[&format!("row:{place}:{id}")]["row"].clone()
}

/// What AI Spend's row says on `cell`'s page, then each of `FIGURES`,
/// each as the words at its right.
fn spend(inputs: &Inputs, cell: &str) -> Vec<Value> {
    let row = page(inputs, cell);
    let said = |id: &str| {
        let side = row(id)["side"].clone();
        let said = side.as_array().expect("a side").iter();
        json!(said.map(|item| item["said"].clone()).collect::<Vec<_>>())
    };
    let rows = ["spend"].into_iter().chain(FIGURES);
    rows.map(said).collect()
}

/// The same of the cell spend-watch has figures for, and of one it
/// says nothing of.
fn both(inputs: &Inputs) -> (Vec<Value>, Vec<Value>) {
    (spend(inputs, "TIDE01"), spend(inputs, "SKIF01"))
}

/// What `cell`'s drawer says under `name`, in its glance or its fold:
/// the fact's words whole, and nothing where it holds no such fact.
fn fact(inputs: &Inputs, cell: &str, name: &str) -> Option<String> {
    let key = format!("drawer:cell:{cell}");
    let drawn = contract::made_of(inputs, "cells", &[&key]);
    let drawer = &drawn[&key]["drawer"];
    let held = ["facts", "nerd"].map(|part| drawer[part].as_array().cloned());
    let mut facts = held.into_iter().flatten().flatten();
    let said = facts.find(|fact| fact["name"] == name)?["said"].clone();
    said.as_str().map(str::to_owned)
}

/// What `cell`'s row in `lens` ends with where that is money, what its
/// drawer's Spent Today says, whole, and the amount its page's Today
/// says, each nothing where it says none.
fn amounts(inputs: &Inputs, lens: &str, cell: &str) -> [Option<String>; 3] {
    let money = |said: &&str| said.starts_with('$');
    let rows = contract::made_of(inputs, lens, &[]);
    let side = rows[&format!("row:{lens}:cell:{cell}")]["row"]["side"].clone();
    let items = side.as_array().cloned().unwrap_or_default();
    let mut row = items.iter().filter_map(|item| item["said"].as_str());
    let today = page(inputs, cell)("spend:today")["side"][0]["said"].clone();
    [
        row.rfind(money).map(str::to_owned),
        fact(inputs, cell, "Spent Today"),
        today.as_str().filter(money).map(str::to_owned),
    ]
}

/// `said` of the row and every figure.
fn every(said: &Value) -> Vec<Value> {
    vec![said.clone(); 1 + FIGURES.len()]
}

// A cell's row said "…" over a Today that said none, and "…" on a
// shared screen where a network's and a machine's say nothing.
#[test]
fn a_cells_spend_says_its_amounts_of_a_day_read_and_none_only_of_a_span_under_a_cent() {
    let (none, unread) = (json!(["none"]), json!(["\u{2026}"]));
    let read = ["$7.88 today", "$7.88", "$212", "$1,040", "councils $1.86"];
    assert_eq!(
        both(&contract::inputs()),
        (read.map(|said| json!([said])).to_vec(), every(&unread)),
        "of a day spend-watch read a cell says its amounts, and one it says nothing of \
         is unread, its month and its runs too: its spans name only those that spent \
         this month or in the last seven days"
    );
    let under = contract::inputs_but(|realm| {
        let spans = json!({"today": {"said": ""}, "week": {"said": ""}, "month": {"said": "$40"}});
        realm["spend"]["sessionsOver"]["s-skif01"] = spans;
    });
    assert_eq!(
        spend(&under, "SKIF01"),
        [&none, &none, &none, &json!(["$40"]), &none].map(Clone::clone),
        "a span it says in no words is none, on the row as on its Today, and beside a \
         Today that was read its runs are none"
    );
    let older = contract::inputs_but(|realm| {
        realm["spend"]["sessionsOver"] = json!({});
        realm["spend"]["helpers"] = Value::Null;
    });
    let days = ["$7.88 today", "$7.88", "\u{2026}", "\u{2026}", "\u{2026}"];
    assert_eq!(
        both(&older),
        (days.map(|said| json!([said])).to_vec(), every(&unread)),
        "a session only the day's book names says its day, read in its spans' stead, \
         and nothing of a week or a month, nor of runs the watch keeps no book of"
    );
}

// Two places never say different things of one reading: a cell its
// machine's Month counts as having spent nothing says none on its own
// page, and one that leaves the sum unread is unread there too.
#[test]
fn a_cell_its_machines_month_counts_as_nothing_says_none_on_its_own_page() {
    let now = contract::now_ms();
    let mut inputs = contract::inputs_but(|realm| {
        realm["spend"]["sessionsOverNames"] = json!("month");
        for id in [
            "s-void01", "s-chan01", "s-skif01", "s-hlog01", "s-dory01", "s-oldc01",
        ] {
            realm["session"][id]["presence"]["owner"]["startedAt"] = json!(now - 3_600_000);
        }
    });
    let month = |inputs: &Inputs, machine: &str| {
        let place = format!("machine/{machine}");
        let made = contract::made_of(inputs, &place, &[]);
        made[&format!("row:{place}:spend:month")]["row"]["side"][0]["said"].clone()
    };
    let (none, unread) = (every(&json!(["none"])), every(&json!(["\u{2026}"])));
    assert_eq!(
        (month(&inputs, "harbour"), spend(&inputs, "SKIF01")),
        (json!("$95+"), unread.clone()),
        "with no heartbeat to vouch for the watch the machine's month is a floor, \
         LAMP01's alone, and each span of a cell its book leaves out is unread"
    );
    contract::vouching(&mut inputs);
    assert_eq!(
        (month(&inputs, "harbour"), spend(&inputs, "SKIF01")),
        (json!("$95"), none),
        "vouched for, the watch's own machine sums its month with SKIF01 as nothing, \
         and SKIF01's own page says none of each span and of its runs"
    );
    assert_eq!(
        spend(&inputs, "OLDC01"),
        every(&json!(["none"])),
        "an ended cell there says none too: the watch read its log as it did the rest"
    );
    inputs.sharing = true;
    assert_eq!(
        spend(&inputs, "SKIF01"),
        every(&json!([])),
        "and nothing at all while the screen is shared"
    );
    inputs.sharing = false;
    assert_eq!(
        (month(&inputs, "dory"), spend(&inputs, "DORY01")),
        (json!("\u{2026}"), unread),
        "a cell on another machine leaves that machine's month unread, and its own \
         spans too"
    );
    let mut partly = contract::inputs_but(|realm| {
        realm["spend"]["sessionsOverNames"] = json!("month");
        realm["spend"]["sessionsOver"]["s-skif01"] = json!({"month": {"said": "$40"}});
        realm["session"]["s-skif01"]["presence"]["owner"]["startedAt"] = json!(now - 3_600_000);
    });
    contract::vouching(&mut partly);
    let dots = json!(["\u{2026}"]);
    assert_eq!(
        spend(&partly, "SKIF01"),
        [&dots, &dots, &dots, &json!(["$40"]), &dots].map(Clone::clone),
        "a cell the book names says what the book says of it: a span it leaves out \
         is unread, since the trust is only of a cell it doesn't name"
    );
    let mut today = contract::inputs_but(|realm| {
        realm["spend"]["sessionsOverNames"] = json!("month");
        realm["spend"]["sessions"]["s-skif01"] = json!("$3.00");
        for id in ["s-void01", "s-chan01", "s-skif01", "s-hlog01"] {
            realm["session"][id]["presence"]["owner"]["startedAt"] = json!(now - 3_600_000);
        }
    });
    contract::vouching(&mut today);
    assert_eq!(
        month(&today, "harbour"),
        json!("$95+"),
        "and its machine's month is short of it, a floor, though every other cell there \
         is read"
    );
    let day = [json!(["$3.00 today"]), json!(["$3.00"])];
    assert_eq!(
        spend(&today, "SKIF01"),
        [&day[0], &day[1], &dots, &dots, &json!(["none"])].map(Clone::clone),
        "a cell only the day's book names says its day, and its week and month are \
         unread: a book of spans that leaves out one that spent today is trusted of \
         nothing about it"
    );
    let mut held = contract::inputs_but(|realm| {
        realm["spend"]["sessionsOverNames"] = json!("month");
        realm["spend"]["hold"] = json!(true);
        realm["session"]["s-skif01"]["presence"]["owner"]["startedAt"] = json!(now - 3_600_000);
    });
    contract::vouching(&mut held);
    assert_eq!(
        spend(&held, "SKIF01"),
        every(&dots),
        "and of a day the watch read none of, as one on hold, nothing is trusted"
    );
}

#[test]
fn a_cells_spend_is_unsaid_while_shared_and_unread_of_a_day_nothing_read() {
    let (unread, unsaid) = (json!(["\u{2026}"]), json!([]));
    let mut shared = contract::inputs();
    shared.sharing = true;
    assert_eq!(
        both(&shared),
        (every(&unsaid), every(&unsaid)),
        "while the screen is shared no amount is said and none is: each row keeps its \
         place with nothing at its right"
    );
    let plain = contract::inputs();
    let (there, hidden) = (page(&plain, "TIDE01"), page(&shared, "TIDE01"));
    assert_eq!(
        (
            there("spend").get("graph").is_some(),
            hidden("spend").get("graph"),
            FIGURES.map(|id| hidden(id)["acts"].clone()),
        ),
        (true, None, FIGURES.map(|_| json!([]))),
        "nor does Return copy an amount while shared, or the row draw its hours"
    );
    // A hold writes its books empty; one that kept a day would still
    // have read none, by its finding as an older build says it or by
    // the key alone.
    let kept = json!({"s-tide01": "$9.00"});
    let book = json!({"v": 2, "sessionsOver": {}, "sessions": kept});
    let (mut held, mut held_by_key) = (contract::inputs(), contract::inputs());
    held.spend = Some(book.clone());
    held_by_key.spend = Some(book);
    if let Some(spend) = held.spend.as_mut() {
        spend["findings"] = json!([{"key": "held"}]);
    }
    if let Some(spend) = held_by_key.spend.as_mut() {
        spend["hold"] = json!(true);
    }
    let mut absent = contract::inputs();
    absent.spend = None;
    // A file with no cut by session is no day read, whatever else it
    // holds, as a network's and a machine's page take it.
    let mut bookless = contract::inputs();
    bookless.spend = Some(json!({"today": "$3 today", "sessions": {"s-tide01": "$9.00"}}));
    for (state, inputs) in [
        ("on hold", &held),
        ("on hold by its key", &held_by_key),
        ("absent", &absent),
        ("no book", &bookless),
    ] {
        assert_eq!(
            both(inputs),
            (every(&unread), every(&unread)),
            "a collection {state} read no day of these cells: unread, their runs too, \
             never none"
        );
    }
}

// The drawer said its Spent Today out of the day's book by a rule of
// its own: an amount beside a row that said none, and in the realm's
// own two books another amount than its row's.
#[test]
fn a_cells_row_its_drawer_and_its_pages_today_say_one_amount_or_none_of_them_does() {
    const COSTLIEST: &str = "lens/costliest";
    let all = |said: &str| [(); 3].map(|()| Some(said.to_owned()));
    let with = |said: &str, runs: &str| [said, runs, said].map(|said| Some(said.to_owned()));
    let inputs = contract::inputs();
    assert_eq!(
        ["TIDE01", "REEF02", "KELP01", "SKIF01"].map(|cell| amounts(&inputs, COSTLIEST, cell)),
        [
            with("$7.88", "$7.88 \u{b7} councils $1.86"),
            all("$12"),
            all("$3.00"),
            [None, None, None]
        ],
        "each says the span's word, whatever the day's book says beside it, its drawer \
         its runs after it, and none says a word of a cell the watch names nowhere"
    );
    let spanless = contract::inputs_but(|realm| realm["spend"]["sessionsOver"] = Value::Null);
    let held = contract::inputs_but(|realm| {
        realm["spend"]["findings"] = json!([{"key": "held"}]);
    });
    let mut shared = contract::inputs();
    shared.sharing = true;
    for (state, inputs) in [
        ("no cut by session", &spanless),
        ("on hold", &held),
        ("shared", &shared),
    ] {
        assert_eq!(
            amounts(inputs, COSTLIEST, "TIDE01"),
            [None, None, None],
            "of a collection {state} no amount is said on the row or the page, and the \
             drawer holds no Spent Today at all: not the unread mark, nor its runs alone"
        );
    }
    // The row's own rule: an ended cell's ends with no money, in the
    // one lens that lists it, and the glance beside it still says what
    // its page does.
    let ended = contract::inputs_but(|realm| {
        let spans = realm["spend"]["sessionsOver"]["s-tide01"].clone();
        realm["spend"]["sessionsOver"]["s-oldc01"] = spans;
    });
    assert_eq!(
        amounts(&ended, "lens/standing/ended", "OLDC01"),
        [None, Some("$7.88".to_owned()), Some("$7.88".to_owned())],
        "an ended cell's row says no money, and its drawer says the amount its page's \
         Today does"
    );
}

// A cell is its address, and the watch keeps its books by pi's id: a
// cell alive since October whose id began today said that id's day as
// its week and its month (home's read of 15 December).
#[test]
fn a_span_an_id_began_inside_after_an_earlier_one_held_its_address_is_a_floor() {
    const COSTLIEST: &str = "lens/costliest";
    const WHY: &str = "what a cell spent before its session began isn't counted";
    let began = |ago: i64| {
        contract::inputs_but(|realm| {
            contract::resumed(realm, "s-reef02", contract::now_ms() - ago);
        })
    };
    let (half_hour, four_days) = (30 * 60 * 1000, 4 * 24 * 60 * 60 * 1000);
    let said = |inputs: &Inputs| spend(inputs, "REEF02");
    assert_eq!(
        (said(&began(half_hour)), said(&began(four_days))),
        (
            vec![
                json!(["$12+ today"]),
                json!(["$12+"]),
                json!(["$96+"]),
                json!(["$310+"]),
                json!(["\u{2026}"])
            ],
            vec![
                json!(["$12 today"]),
                json!(["$12"]),
                json!(["$96"]),
                json!(["$310+"]),
                json!(["none"])
            ],
        ),
        "an id begun today, in a week begun today, on a quest of the 4th says each span a \
         floor, and its runs unread beside them; one begun last week says its month alone so"
    );
    let now = u128::try_from(contract::now_ms()).unwrap_or(0);
    for (ago, amount) in [(half_hour, "$12+"), (four_days, "$12")] {
        let inputs = began(ago);
        let id = contract::id_begun(contract::now_ms() - ago);
        let known = inputs.knowing(now, |known| (known.spent)(&id));
        let said = || Some(amount.to_owned());
        assert_eq!(
            (amounts(&inputs, COSTLIEST, "REEF02"), known),
            ([said(), said(), said()], said()),
            "its row, its drawer, its page's Today and what every row is made knowing it \
             spent say the one amount, a floor only of an id begun today"
        );
    }
    let today = began(half_hour);
    let row = page(&today, "REEF02");
    let drawn = |id: &str| {
        let row = row(id);
        let acts = row["acts"].as_array().expect("its acts").iter();
        let acts = acts.map(|act| act["key"].clone()).collect::<Vec<_>>();
        (row["drawer"]["facts"][0]["said"].clone(), json!(acts))
    };
    assert_eq!(
        (
            drawn("spend:month"),
            drawn("spend:hour"),
            row("spend:week")["drawer"]["title"].clone()
        ),
        (
            (json!(WHY), json!(["verb:copy", "verb:details"])),
            (json!(WHY), json!(["verb:copy", "verb:details"])),
            json!("Week")
        ),
        "a floor's drawer says why under the figure's own name, with Peek after Copy"
    );
}

// A floor of nothing said "+" alone, and an id begun the day its quest
// was read as one an earlier id came before.
#[test]
fn a_floor_of_nothing_is_unread_and_an_id_of_its_quests_own_day_says_each_whole() {
    const COSTLIEST: &str = "lens/costliest";
    const WHY: &str = "what a cell spent before its session began isn't counted";
    let half_hour = 30 * 60 * 1000;
    let under = contract::inputs_but(|realm| {
        let id = contract::resumed(realm, "s-reef02", contract::now_ms() - half_hour);
        realm["spend"]["sessionsOver"][&id]["hour"] = json!({"dollars": 0.0, "said": ""});
        realm["spend"]["sessionsOver"][&id]["today"] = json!({"dollars": 0.0, "said": ""});
    });
    assert_eq!(
        (
            spend(&under, "REEF02")[..2].to_vec(),
            amounts(&under, COSTLIEST, "REEF02")
        ),
        (
            vec![json!(["\u{2026}"]), json!(["\u{2026}"])],
            [None, None, None]
        ),
        "a Today that is a floor of nothing is unread on the row and the figure, and no \
         amount on its row in a list or in its drawer"
    );
    let hour = page(&under, "REEF02")("spend:hour");
    assert_eq!(
        (
            &hour["side"][0]["said"],
            &hour["acts"],
            &hour["drawer"]["facts"][0]["said"]
        ),
        (
            &json!("\u{2026}"),
            &json!([{"key": "verb:details", "step": "drawer"}]),
            &json!(WHY)
        ),
        "a floor of nothing is no figure: the mark of one unread, with why and nothing to copy"
    );
    let unmoved = contract::inputs_but(|realm| {
        contract::resumed(realm, "s-reef02", contract::now_ms() - half_hour);
        realm["session"]["s-reef02"]["presence"]["questInfo"]["id"] = json!("QEST-20261214-REEF02");
    });
    assert_eq!(
        (
            spend(&unmoved, "REEF02"),
            page(&unmoved, "REEF02")("spend:month")["drawer"].clone()
        ),
        (spend(&contract::inputs(), "REEF02"), Value::Null),
        "an id begun the day its quest was is taken as its address's first, and says each whole"
    );
}

// Its runs said none, or a whole, beside a Today that was a floor, and
// the costliest cells under a machine's sum said the cell's day whole.
#[test]
fn a_floored_todays_runs_and_its_figure_on_its_machines_page_are_floors_too() {
    let inputs = contract::inputs_but(|realm| {
        let id = contract::resumed(realm, "s-tide01", contract::now_ms() - 30 * 60 * 1000);
        realm["spend"]["helpers"][&id] = realm["spend"]["helpers"]["s-tide01"].clone();
    });
    let floor = |said: &str| Some(said.to_owned());
    assert_eq!(
        (
            spend(&inputs, "TIDE01")[4].clone(),
            amounts(&inputs, "lens/costliest", "TIDE01")
        ),
        (
            json!(["councils $1.86+"]),
            [
                floor("$7.88+"),
                floor("$7.88+ \u{b7} councils $1.86+"),
                floor("$7.88+")
            ]
        ),
        "what went on its runs is a floor on its page and in its drawer, as its Today is"
    );
    let made = contract::made_of(&inputs, "machine/heron", &[]);
    let side =
        |cell: &str| made[&format!("row:machine/heron:spend:cell:{cell}")]["row"]["side"].clone();
    assert_eq!(
        (side("TIDE01"), side("REEF02")),
        (json!([{"said": "$7.88+"}]), json!([{"said": "$12"}])),
        "and its figure among its machine's costliest is the floor, beside a cell's whole"
    );
}

// A sum counted each cell by its current id, so a cell whose address
// an earlier id held left its sum short of that id, said as whole.
#[test]
fn a_sum_over_a_cell_an_earlier_id_held_the_address_of_is_a_floor_that_says_so() {
    const WHY: &str = "what a cell spent before its session began isn't counted";
    const HALF_HOUR: i64 = 30 * 60 * 1000;
    const DAY: i64 = 48 * HALF_HOUR;
    let began = |cell: &'static str, ago: i64| {
        contract::inputs_but(|realm| {
            contract::resumed(realm, cell, contract::now_ms() - ago);
        })
    };
    // What Month says on a machine's page, its drawer's fact and how
    // many acts it has.
    let month = |inputs: &Inputs, machine: &str| {
        let place = format!("machine/{machine}");
        let made = contract::made_of(inputs, &place, &[]);
        let row = &made[&format!("row:{place}:spend:month")]["row"];
        let acts = row["acts"].as_array().map_or(0, Vec::len);
        let fact = row["drawer"]["facts"][0]["said"].clone();
        (row["side"][0]["said"].clone(), fact, acts)
    };
    assert_eq!(
        [HALF_HOUR, 4 * DAY, 20 * DAY].map(|ago| month(&began("s-tide01", ago), "heron")),
        [
            (json!("$1,590+"), json!(WHY), 2),
            (json!("$1,590+"), json!(WHY), 2),
            (json!("$1,590"), Value::Null, 1)
        ],
        "an id begun today or last week began inside the month, and one begun last month \
         didn't: where every cell is read the drawer says the one cause"
    );
    assert_eq!(
        month(&began("s-lamp01", HALF_HOUR), "harbour"),
        (
            json!("$95+"),
            json!(format!(
                "of the cells here, the spend watch has read 1 of 5 \u{b7} nothing says it \
                 still runs \u{b7} {WHY}"
            )),
            2
        ),
        "beside cells the watch hasn't read, it is said last"
    );
    let made = contract::made_of(&began("s-tide01", HALF_HOUR), "machine/heron", &[]);
    let said = |id: &str| made[&format!("row:machine/heron:{id}")]["row"]["side"].clone();
    assert_eq!(
        [said("spend:hour"), said("spend:week")],
        [json!([{"said": "$6.15+"}]), json!([{"said": "$380+"}])],
        "each sum over a cell whose id began inside the span is a floor"
    );
    let week = contract::made_of(&began("s-tide01", 4 * DAY), "machine/heron", &[]);
    assert_eq!(
        week["row:machine/heron:spend:week"]["row"]["side"],
        json!([{"said": "$380"}]),
        "and one over a span that began after the id did is whole"
    );
    let spend = said("spend");
    let last = spend.as_array().and_then(|side| side.last()).cloned();
    assert_eq!(
        last.map(|item| item["said"].clone()),
        Some(json!("its cells $31+")),
        "and so is what its cells spent today"
    );
}

/// What the watch's book by quest says REEF02's quest spent: more than
/// its session's id did over each span.
fn reefs_quest() -> (&'static str, Value) {
    let over =
        |dollars: f64, said: &str| json!({"dollars": dollars, "estimated": false, "said": said});
    let spans = json!({
        "hour": over(3.0, "$3.00"), "today": over(20.0, "$20"),
        "week": over(140.0, "$140"), "month": over(500.0, "$500")});
    ("QEST-20261204-REEF02", spans)
}

// A cell was read by its newest session's id, so its spans were that
// session's alone; the watch now keeps a book by quest, which sums a
// quest's own spend whatever ids spent it.
#[test]
fn a_cell_on_its_own_quest_is_read_by_that_quest_whatever_ids_spent() {
    const HALF_HOUR: i64 = 30 * 60 * 1000;
    let inputs = contract::inputs_but(|realm| {
        contract::resumed(realm, "s-reef02", contract::now_ms() - HALF_HOUR);
        contract::by_quest(realm, &[reefs_quest()]);
        // A helper on the reef's quest keeps its own id's figure.
        realm["session"]["s-nets01"]["presence"]["questInfo"]["id"] = json!(reefs_quest().0);
    });
    assert_eq!(
        (
            spend(&inputs, "REEF02"),
            page(&inputs, "REEF02")("spend:month")["drawer"].clone()
        ),
        (
            vec![
                json!(["$20 today"]),
                json!(["$20"]),
                json!(["$140"]),
                json!(["$500"]),
                json!(["\u{2026}"])
            ],
            Value::Null
        ),
        "its quest's figures, whole, though its id began today after an earlier one; its \
         runs, which the watch says by its id alone, stay a floor"
    );
    let now = u128::try_from(contract::now_ms()).unwrap_or(0);
    let id = contract::id_begun(contract::now_ms() - HALF_HOUR);
    let said = || Some("$20".to_owned());
    assert_eq!(
        (
            amounts(&inputs, "lens/costliest", "REEF02"),
            inputs.knowing(now, |known| (known.spent)(&id))
        ),
        ([said(), said(), said()], said()),
        "its row, its drawer and what every row is made knowing it spent say the quest's too"
    );
    assert_eq!(
        spend(&inputs, "NETS01")[..2].to_vec(),
        vec![json!(["$11 today"]), json!(["$11"])],
        "a cell on another's quest is read by its own id"
    );
    let with_runs = contract::inputs_but(|realm| {
        let id = contract::resumed(realm, "s-tide01", contract::now_ms() - HALF_HOUR);
        realm["spend"]["helpers"][&id] = realm["spend"]["helpers"]["s-tide01"].clone();
        contract::by_quest(realm, &[("QEST-20261203-TIDE01", reefs_quest().1)]);
    });
    assert_eq!(
        amounts(&with_runs, "lens/costliest", "TIDE01")[1],
        Some("$20 \u{b7} councils $1.86+".to_owned()),
        "a drawer's Spent Today is the quest's, whole, and its runs the id's, a floor"
    );
    let made = contract::made_of(&inputs, "machine/heron", &[]);
    let row = |id: &str| made[&format!("row:machine/heron:{id}")]["row"].clone();
    let side = |id: &str| row(id)["side"].clone();
    let last = |side: Value| side.as_array().and_then(|side| side.last()).cloned();
    assert_eq!(
        (
            [side("spend:hour"), side("spend:week"), side("spend:month")],
            row("spend:month")["drawer"].clone(),
            last(side("spend")).map(|item| item["said"].clone()),
            side("spend:cell:REEF02")
        ),
        (
            [
                json!([{"said": "$7.10"}]),
                json!([{"said": "$424"}]),
                json!([{"said": "$1,780"}])
            ],
            Value::Null,
            Some(json!("its cells $39")),
            json!([{"said": "$20"}])
        ),
        "and each sum over it is whole, summed by its quest, as its figure among the \
         machine's costliest is"
    );
}

// A book by quest that leaves a quest out says nothing of it: its cell
// is read by its id as before, and is none only where that book too
// says it names the month's spenders.
#[test]
fn a_quest_the_book_by_quest_leaves_out_is_read_by_its_sessions_id() {
    const HALF_HOUR: i64 = 30 * 60 * 1000;
    let resumed = |quests: bool| {
        contract::inputs_but(|realm| {
            contract::resumed(realm, "s-reef02", contract::now_ms() - HALF_HOUR);
            if quests {
                contract::by_quest(realm, &[]);
            }
        })
    };
    assert_eq!(
        (
            spend(&resumed(true), "REEF02"),
            spend(&resumed(true), "REEF02")[1].clone()
        ),
        (spend(&resumed(false), "REEF02"), json!(["$12+"])),
        "its id's figures, a floor of each span the id began inside, as under a watch \
         that keeps no book by quest"
    );
    let quiet = |change: fn(&mut Value)| {
        let mut inputs = contract::inputs_but(|realm| {
            let began = contract::now_ms() - 2 * HALF_HOUR;
            realm["session"]["s-skif01"]["presence"]["owner"]["startedAt"] = json!(began);
            change(realm);
        });
        contract::vouching(&mut inputs);
        spend(&inputs, "SKIF01")[1].clone()
    };
    assert_eq!(
        [
            quiet(|_| {}),
            quiet(|realm| contract::by_quest(realm, &[])),
            quiet(|realm| {
                contract::by_quest(realm, &[]);
                realm["spend"]["questsOverNames"] = Value::Null;
            }),
            quiet(|realm| {
                contract::by_quest(realm, &[]);
                realm["spend"]["questsOverNames"] = Value::Null;
                let presence = &mut realm["session"]["s-skif01"]["presence"];
                presence["questInfo"]["id"] = json!("QEST-20261204-REEF02");
            }),
            quiet(|realm| contract::by_quest(realm, &[("QEST-20261208-SKIF01", reefs_quest().1)])),
        ],
        [
            json!(["none"]),
            json!(["none"]),
            json!(["\u{2026}"]),
            json!(["none"]),
            json!(["\u{2026}"])
        ],
        "a cell no book names, whose log the watch surely read, spent none; under a \
         book by quest that doesn't say it names the month's spenders that is unread, \
         unless the cell is on another's quest, which that book says nothing of; and \
         where the book by quest names its quest, some session spent on it, so its \
         spend is unread, never none"
    );
    let read_of = |change: fn(&mut Value)| {
        let mut inputs = contract::inputs_but(|realm| {
            let began = contract::now_ms() - 2 * HALF_HOUR;
            realm["session"]["s-skif01"]["presence"]["owner"]["startedAt"] = json!(began);
            change(realm);
        });
        contract::vouching(&mut inputs);
        let made = contract::made_of(&inputs, "machine/harbour", &[]);
        made["row:machine/harbour:spend:month"]["row"]["drawer"]["facts"][0]["said"].clone()
    };
    assert_eq!(
        [
            read_of(|realm| contract::by_quest(realm, &[])),
            read_of(|realm| {
                contract::by_quest(realm, &[]);
                realm["spend"]["questsOverNames"] = Value::Null;
            }),
        ],
        [
            json!("of the cells here, the spend watch has read 2 of 5"),
            json!("of the cells here, the spend watch has read 1 of 5")
        ],
        "and a sum over it counts it read only where its own page says none"
    );
    let unread =
        |cell: &str, change: fn(&mut Value)| spend(&contract::inputs_but(change), cell)[1].clone();
    assert_eq!(
        [
            unread("REEF02", |realm| {
                contract::by_quest(realm, &[reefs_quest()]);
                for book in ["sessionsOver", "sessions"] {
                    realm["spend"][book]["s-reef02"] = Value::Null;
                }
            }),
            unread("TIDE01", |realm| {
                contract::by_quest(realm, &[("QEST-20261203-TIDE01", json!({}))]);
            }),
        ],
        [json!(["\u{2026}"]), json!(["\u{2026}"])],
        "a quest named from another session's log says nothing of a session no book \
         by session names, whose log the watch may never be brought; and a quest \
         named with no figure is unread, never the day's book's figure of its session"
    );
}

// The watch said when it last read every log in its collection, which
// it then wrote again at every pass; it says so in its status.
#[test]
fn the_watchs_last_whole_read_is_its_statuss_where_that_says_one() {
    let today = |status: Value, collection: Value| {
        let mut inputs = contract::inputs_but(|realm| {
            let began = contract::now_ms() - 60 * 60 * 1000;
            realm["session"]["s-skif01"]["presence"]["owner"]["startedAt"] = json!(began);
            realm["spend"]["logsReadAt"] = collection;
        });
        contract::vouching_read(&mut inputs, status);
        spend(&inputs, "SKIF01")[1].clone()
    };
    let (fresh, stale) = (json!("2026-12-14T11:58:30Z"), json!("2026-12-14T11:00:00Z"));
    let (none, unread) = (json!(["none"]), json!(["\u{2026}"]));
    assert_eq!(
        [
            today(fresh.clone(), Value::Null),
            today(fresh.clone(), stale.clone()),
            today(stale, fresh.clone()),
            today(Value::Null, fresh.clone()),
            today(json!(1_797_249_510), fresh),
            today(Value::Null, Value::Null),
        ],
        [
            none.clone(),
            none.clone(),
            unread.clone(),
            none.clone(),
            none,
            unread
        ],
        "a cell no book names is none by the status's read, whatever the collection \
         says beside it; by the collection's where the status says none in text, as a \
         watch of before does; and unread where neither says one"
    );
}

// Sessions of one quest share its address, and each was summed by its
// own id; read by the quest, each says the quest's whole figure.
#[test]
fn sessions_of_one_quest_read_by_it_are_summed_and_listed_once() {
    let inputs = contract::inputs_but(|realm| {
        contract::by_quest(realm, &[reefs_quest()]);
        let addresses = realm["session"]["s-reef02"]["presence"]["addresses"].clone();
        let presence = &mut realm["session"]["s-nets01"]["presence"];
        presence["questInfo"]["id"] = json!(reefs_quest().0);
        presence["addresses"] = addresses;
    });
    let made = contract::made_of(&inputs, "machine/heron", &[]);
    let row = |id: &str| made[&format!("row:machine/heron:{id}")].clone();
    let side = |id: &str| row(id)["row"]["side"].clone();
    let last = |side: Value| side.as_array().and_then(|side| side.last()).cloned();
    let order = |id: &str| row(id)["row"]["order"].as_i64();
    // Two rows of one key are one record, so the list's length is read
    // from where its last row stands under the part.
    let (tide, reef) = (order("spend:cell:TIDE01"), order("spend"));
    assert_eq!(
        (
            [side("spend:hour"), side("spend:week"), side("spend:month")],
            last(side("spend")).map(|item| item["said"].clone()),
            tide.zip(reef).map(|(tide, reef)| tide - reef)
        ),
        (
            [
                json!([{"said": "$7.10"}]),
                json!([{"said": "$352"}]),
                json!([{"said": "$1,540"}])
            ],
            Some(json!("its cells $28")),
            Some(10240)
        ),
        "the quest's figure once in each sum, and once among the costliest, so the \
         next cell stands where the list's second row does"
    );
}

/// What `cell`'s drawer says rebuilding its context cost, then what
/// its page's Context Rebuilt says at its right and what Return on it
/// copies.
fn rebuilt(inputs: &Inputs, cell: &str) -> (Option<String>, Value, Value) {
    let row = page(inputs, cell)("rebuilt");
    let each = |list: &Value, field: &str| {
        let list = list.as_array().expect("a list").iter();
        json!(list.map(|item| item[field].clone()).collect::<Vec<_>>())
    };
    (
        fact(inputs, cell, "Context Rebuilt"),
        each(&row["side"], "said"),
        each(&row["acts"], "copy"),
    )
}

// A cell's page said "…" of Context Rebuilt always, beside a drawer
// that said its dollars, and the drawer read them whatever the day.
#[test]
fn a_cells_page_and_its_drawer_say_one_reading_of_what_rebuilding_cost() {
    let said = |said: &str| (None, json!([said]), json!([said]));
    let unread = (None, json!(["\u{2026}"]), json!([]));
    // As the watch writes a session that spent today and rebuilt under
    // a cent: named in its book of today, in no words.
    let inputs = contract::inputs_but(|realm| {
        realm["spend"]["sessionsToday"]["s-reef02"] = json!({"rebuilt": ""});
        // And one it names with no word of rebuilding at all, as a
        // watch from before that word would.
        realm["spend"]["sessionsToday"]["s-nets01"] = json!({"graph": null});
    });
    assert_eq!(
        ["TIDE01", "REEF02", "NETS01", "KELP01", "SKIF01"].map(|cell| rebuilt(&inputs, cell)),
        [
            (Some("$1.20".to_owned()), json!(["$1.20"]), json!(["$1.20"])),
            said("none"),
            unread.clone(),
            unread.clone(),
            unread.clone(),
        ],
        "both say the watch's amount, which Return copies; one its book of today says \
         in no words is none on its page and no fact in its drawer; one it names with \
         no word of rebuilding, and one it doesn't name, in the spans or nowhere, is \
         unread"
    );
    let spanless = contract::inputs_but(|realm| realm["spend"]["sessionsOver"] = Value::Null);
    let held = contract::inputs_but(|realm| {
        realm["spend"]["findings"] = json!([{"key": "held"}]);
    });
    let dayless = contract::inputs_but(|realm| realm["spend"]["sessionsToday"] = Value::Null);
    let mut shared = contract::inputs();
    shared.sharing = true;
    assert_eq!(
        [&spanless, &held, &dayless, &shared].map(|inputs| rebuilt(inputs, "TIDE01")),
        [
            unread.clone(),
            unread.clone(),
            unread,
            (None, json!([]), json!([]))
        ],
        "of a file with no cut by session, a hold's or one with no book of today the \
         page is unread and the drawer holds no such fact, and while shared neither \
         says a thing and Return copies none"
    );
}
