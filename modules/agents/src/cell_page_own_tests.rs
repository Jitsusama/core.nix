//! The cases of what a cell's own harness says its calls cost
//! (`own_cost.rs`), on its page's AI Spend, in the sums a machine's
//! and a network's page make over it, and on its row in a list, in its
//! drawer's Spent Today and in the costliest lens: said where
//! spend-watch says no figure of the cell, a floor and never the whole.

use std::collections::BTreeSet;

use serde_json::{Value, json};

use super::spend_tests::{amounts, page};
use crate::clock;
use crate::contract;
use crate::drawer;
use crate::inputs::Inputs;

/// Why a read watch says no figure of a cell, and why one that read
/// no day does: what a cause its own harness adds to comes after.
const UNSAID: &str = "the spend watch's reading says no such figure of this cell";
const NO_READING: &str = "the spend watch has no reading now";

/// What a figure its own harness counts says in its drawer.
const OWN: &str = "its own calls at list price, as its harness counts them by its machine's \
                   clock: no run or side call is in it";

/// What a span its harness counts nothing over ends its cause with,
/// `span` as the cause says it, "this hour".
fn none(span: &str) -> String {
    format!(
        "its own calls cost nothing {span}, as its harness counts them; its runs and side \
         calls aren't counted"
    )
}

/// What a sum over one such cell ends its cause with: the same, of
/// how many.
fn none_counted(span: &str) -> String {
    format!(
        "1 of the rest say their own calls cost nothing {span}; their runs and side calls \
         aren't counted"
    )
}

/// What a span its harness says nothing of ends its cause with.
const OLDER: &str = "its harness is older than this figure";

/// What a sum that counts one such cell's floor ends its cause with.
const COUNTED: &str = "1 of the rest say what their own calls cost at list price, each by \
                       its machine's clock, counted here as a floor";

/// The contract's moment's date in UTC, as a usage says its day.
fn day() -> String {
    clock::text_of(contract::now_ms())
        .chars()
        .take(10)
        .collect()
}

/// A usage as the harness writes it once it has counted calls
/// (`harness/lib/mesh/usage.ts`), the tokens left out: today, the
/// hour, the week and the month, each ending at `until`.
fn counted(until: i64) -> Value {
    let (since, until) = (
        clock::text_of(contract::now_ms() - 1000),
        clock::text_of(until),
    );
    let span = |cost: f64| json!({"since": since, "until": until, "cost": cost});
    json!({
        "day": day(),
        "since": since,
        "until": until,
        "turns": {"today": 3},
        "pi.cost.usd": {
            "last": 0.1637, "today": 193.82,
            "hour": span(4.5), "week": span(810.0), "month": span(900.0),
        },
    })
}

/// The same of a session that has made no call yet (`noUsage`).
fn uncounted(until: i64) -> Value {
    json!({
        "day": day(),
        "until": clock::text_of(until),
        "turns": {"today": 0},
        "pi.cost.usd": {"today": 0},
    })
}

/// A cause in two parts, as a drawer dots them.
fn dotted(first: &str, then: &str) -> String {
    format!("{first} \u{b7} {then}")
}

/// The whole right side of the row `id` of `place` as `inputs` make
/// it, and nothing where they make no such row.
fn side_at(inputs: &Inputs, place: &str, id: &str) -> Value {
    let made = contract::made_of(inputs, place, &[]);
    let row = made.get(&format!("row:{place}:{id}"));
    row.map_or(Value::Null, |record| record["row"]["side"].clone())
}

/// What that row says first at its right.
fn said_at(inputs: &Inputs, place: &str, id: &str) -> Value {
    side_at(inputs, place, id)[0]["said"].clone()
}

/// The contract's inputs, with `usage` said by `session`'s presence.
fn using(session: &str, usage: Value) -> Inputs {
    contract::inputs_but(|realm| realm["session"][session]["presence"]["usage"] = usage)
}

/// What AI Spend says at its right on `cell`'s page, then its Today,
/// This Hour, Week, Month and A Turn.
fn sides(inputs: &Inputs, cell: &str) -> [Value; 6] {
    let row = page(inputs, cell);
    [
        "spend",
        "spend:today",
        "spend:hour",
        "spend:week",
        "spend:month",
        "spend:turn",
    ]
    .map(|id| row(id)["side"][0]["said"].clone())
}

/// What the drawer of the row `id` on `cell`'s page says first.
fn drawn(inputs: &Inputs, cell: &str, id: &str) -> String {
    let said = page(inputs, cell)(id)["drawer"]["facts"][0]["said"].clone();
    said.as_str().unwrap_or_default().to_owned()
}

// Spend-watch reads no log of a cell on a machine it isn't brought the
// logs of, and its page said the mark over every span, though its own
// harness counts what its calls cost and says so in its presence.
#[test]
fn a_cell_the_watch_says_no_figure_of_says_what_its_own_calls_cost_as_a_floor() {
    let now = contract::now_ms();
    let running = using("s-skif01", counted(now + 60_000));
    assert_eq!(
        sides(&running, "SKIF01"),
        [
            "about $194+ today",
            "about $194+",
            "about $4.50+",
            "about $810+",
            "about $900+",
            "about $0.16"
        ]
        .map(Value::from),
        "each span still running is a floor, and its last answer is an amount"
    );
    assert_eq!(
        [
            "spend",
            "spend:today",
            "spend:hour",
            "spend:week",
            "spend:month"
        ]
        .map(|id| drawn(&running, "SKIF01", id)),
        [(); 5].map(|()| dotted(UNSAID, OWN)),
        "the part and each floor say why the watch says none and what the figure is"
    );
    assert_eq!(
        (
            drawn(&running, "SKIF01", "spend:turn"),
            drawn(&running, "SKIF01", "spend:runs"),
            page(&running, "SKIF01")("spend:today")["acts"].clone(),
        ),
        (
            dotted(
                UNSAID,
                "its last answer at list price, as its harness counts it: no side call is in it"
            ),
            UNSAID.to_owned(),
            json!([
                {"key": "verb:copy", "copy": "about $194+"},
                {"key": "verb:details", "step": "drawer"},
            ]),
        ),
        "a turn says why the watch says none and what it is, its runs wait on the \
         watch, which alone counts them, and a floor is copied and opens why"
    );
    contract::page_caused(&running, "cell/SKIF01");
}

/// What a floor taken from the span `within` it ends its cause with,
/// each as the cause says it.
fn taken(span: &str, within: &str) -> String {
    format!(
        "its harness counts no more {span} than {within}, which is inside it and whose \
         count this is"
    )
}

// A cloud cell's harness said $104 of today and $90 of the week and the
// month, and its page said the three as counted: a week and a month
// below the day they hold (optimus, 2026-12-18).
#[test]
fn a_longer_span_says_no_floor_below_the_floor_of_a_span_inside_it() {
    let mut usage = counted(contract::now_ms() + 60_000);
    usage["pi.cost.usd"]["today"] = json!(104.0);
    usage["pi.cost.usd"]["week"]["cost"] = json!(90.0);
    usage["pi.cost.usd"]["month"]["cost"] = json!(90.0);
    let low = using("s-skif01", usage);
    assert_eq!(
        sides(&low, "SKIF01")[..5].to_vec(),
        [
            "about $104+ today",
            "about $104+",
            "about $4.50+",
            "about $104+",
            "about $104+"
        ]
        .map(Value::from)
        .to_vec(),
        "the week and the month say today's floor, each still a floor"
    );
    let own = dotted(UNSAID, OWN);
    assert_eq!(
        ["spend:today", "spend:week", "spend:month"].map(|id| drawn(&low, "SKIF01", id)),
        [
            own.clone(),
            dotted(&own, &taken("this week", "today")),
            dotted(&own, &taken("this month", "today"))
        ],
        "and each says last that it is today's count, which today's own drawer doesn't"
    );
    // A machine's sum over the cell reads the same floor.
    let (week, month) = (
        side_at(&low, "machine/harbour", "spend:week"),
        side_at(&low, "machine/harbour", "spend:month"),
    );
    let plain = using("s-skif01", counted(contract::now_ms() + 60_000));
    assert_ne!(
        (week, month),
        (
            side_at(&plain, "machine/harbour", "spend:week"),
            side_at(&plain, "machine/harbour", "spend:month")
        ),
        "its machine's week and month count $104 of it, not the $810 and $900 of \
         a usage that says more"
    );
    contract::page_caused(&low, "cell/SKIF01");
    // Where the watch says today and no longer span, the week and the
    // month are weighed against its today, which then speaks alone.
    let day = |week: f64| {
        let mut usage = counted(contract::now_ms() + 60_000);
        usage["pi.cost.usd"]["week"]["cost"] = json!(week);
        usage["pi.cost.usd"]["month"]["cost"] = json!(90.0);
        contract::inputs_but(|realm| {
            realm["session"]["s-skif01"]["presence"]["usage"] = usage.clone();
            realm["spend"]["sessions"]["s-skif01"] = json!("$1,250.00");
        })
    };
    let (under, over) = (day(90.0), day(1250.01));
    assert_eq!(
        (
            sides(&under, "SKIF01")[..5].to_vec(),
            sides(&over, "SKIF01")[3..5].to_vec()
        ),
        (
            [
                "$1,250.00 today",
                "$1,250.00",
                "about $4.50+",
                "$1,250.00+",
                "$1,250.00+"
            ]
            .map(Value::from)
            .to_vec(),
            ["about $1,250+", "about $1,250+"].map(Value::from).to_vec()
        ),
        "a week and a month its harness counts less over say the watch's today as a \
         floor, and its harness's where that counts a cent more"
    );
    let told = "this is what the spend watch says of today, which is inside it; no more is \
                known of this week";
    assert_eq!(
        drawn(&under, "SKIF01", "spend:week"),
        dotted(UNSAID, told),
        "and the floor says whose figure it is"
    );
    contract::page_caused(&under, "cell/SKIF01");
}

// A figure its harness wrote of a span that has ended says nothing of
// the span now, and one that has made no call counts nothing: neither
// is none, since what the cell's runs cost is unknown. The page said
// none of such a cell while its machine's sum said the mark.
#[test]
fn a_span_its_harness_counts_nothing_over_waits_and_an_older_harness_says_its_day_alone() {
    let now = contract::now_ms();
    let ended = using("s-skif01", counted(now));
    let fresh = using("s-skif01", uncounted(now + 60_000));
    let plain = contract::inputs();
    assert_eq!(
        (
            sides(&ended, "SKIF01")[..5].to_vec(),
            sides(&ended, "SKIF01")[5].clone()
        ),
        (vec![Value::from("\u{2026}"); 5], Value::from("about $0.16")),
        "a span that ended at now is unread, and its last answer is still its last"
    );
    assert_eq!(
        sides(&fresh, "SKIF01").to_vec(),
        vec![Value::from("\u{2026}"); 6],
        "a cell that has made no call says no span, and no turn"
    );
    for inputs in [&ended, &fresh] {
        assert_eq!(
            [
                "spend",
                "spend:today",
                "spend:hour",
                "spend:week",
                "spend:month"
            ]
            .map(|id| drawn(inputs, "SKIF01", id)),
            ["today", "today", "this hour", "this week", "this month"]
                .map(|span| dotted(UNSAID, &none(span))),
            "and each says its harness counts nothing, after why the watch says none"
        );
        let made = contract::made_of(inputs, "machine/harbour", &[]);
        let why = &made["row:machine/harbour:spend:hour"]["row"]["drawer"]["facts"][0]["said"];
        assert!(
            why.as_str()
                .is_some_and(|why| why.ends_with(&none_counted("this hour"))),
            "its machine's sum says the same of it, in the same words: {why}"
        );
        // A sum counts no floor of nothing, so it says what it did
        // before the cell said any usage.
        for place in ["machine/harbour", "network/repo.charts"] {
            for id in ["spend", "spend:hour", "spend:week", "spend:month"] {
                assert_eq!(
                    side_at(inputs, place, id),
                    side_at(&plain, place, id),
                    "{place}: {id} counts nothing of a cell whose harness counts nothing"
                );
            }
        }
    }
    assert_eq!(
        drawn(&fresh, "SKIF01", "spend:turn"),
        dotted(
            UNSAID,
            "its harness has not said what an answer of its cost yet"
        ),
        "a harness that counts cost and has counted no answer is not older than a turn"
    );
    // A harness from before `until` says the day it counts and no span
    // but today, which the week and the month hold.
    let old = |day: String| {
        let cost = json!({"last": 0.1637, "today": 193.82});
        using("s-skif01", json!({"day": day, "pi.cost.usd": cost}))
    };
    let (on_its_day, later) = (old(day()), old("2026-01-01".to_owned()));
    assert_eq!(
        (
            sides(&on_its_day, "SKIF01"),
            sides(&later, "SKIF01")[..5].to_vec()
        ),
        (
            [
                "about $194+ today",
                "about $194+",
                "\u{2026}",
                "about $194+",
                "about $194+",
                "about $0.16"
            ]
            .map(Value::from),
            vec![Value::from("\u{2026}"); 5],
        ),
        "today while its day is now's in UTC, the week and the month as its floor, and \
         no hour; of another day, nothing"
    );
    assert_eq!(
        drawn(&on_its_day, "SKIF01", "spend:week"),
        dotted(&dotted(UNSAID, OWN), &taken("this week", "today")),
        "a week it has no word of says whose count its floor is"
    );
    assert!(
        drawn(&later, "SKIF01", "spend:today").ends_with(OLDER)
            && drawn(&later, "SKIF01", "spend").ends_with(OLDER),
        "and the mark says its harness is older than a figure of today"
    );
    for inputs in [&ended, &fresh, &on_its_day, &later] {
        contract::page_caused(inputs, "cell/SKIF01");
    }
}

// Two places never say different things of one reading: where the
// watch says a figure of the cell, its own harness's is not said.
#[test]
fn where_the_watch_says_a_figure_it_alone_speaks_and_a_shared_screen_is_told_no_amount() {
    let now = contract::now_ms();
    let mut both = using("s-tide01", counted(now + 60_000));
    assert_eq!(
        sides(&both, "TIDE01")[..5],
        sides(&contract::inputs(), "TIDE01")[..5],
        "a cell the watch says each span of says the watch's, whatever its harness counts"
    );
    assert_eq!(
        sides(&both, "TIDE01")[5],
        "$0.16",
        "and its last answer, which the watch's ledger holds"
    );
    // Nor does its machine count the harness's beside the watch's.
    let plain = contract::inputs();
    for id in [
        "spend",
        "spend:hour",
        "spend:week",
        "spend:month",
        "spend:cell:TIDE01",
    ] {
        assert_eq!(
            side_at(&both, "machine/heron", id),
            side_at(&plain, "machine/heron", id),
            "machine/heron: {id} says the watch's figure alone of a cell it names"
        );
    }
    // The day's book alone names a cell's today, in words: its page
    // says those, so no sum or list takes its harness's in their place.
    let day_alone = |usage: Value| {
        contract::inputs_but(|realm| {
            realm["spend"]["sessionsOver"]["s-tide01"] = Value::Null;
            realm["session"]["s-tide01"]["presence"]["usage"] = usage;
        })
    };
    let (worded, before) = (day_alone(counted(now + 60_000)), day_alone(Value::Null));
    assert_eq!(
        (
            sides(&worded, "TIDE01")[1].clone(),
            sides(&worded, "TIDE01")[2].clone(),
            side_at(&worded, "machine/heron", "spend"),
            side_at(&worded, "machine/heron", "spend:cell:TIDE01"),
        ),
        (
            Value::from("$7.88"),
            Value::from("about $4.50+"),
            side_at(&before, "machine/heron", "spend"),
            Value::Null,
        ),
        "a today the day's book words is the watch's on its page, in its machine's sum \
         and among its costliest, and an hour no book says is its harness's"
    );
    both.sharing = true;
    let mut shared = using("s-skif01", counted(now + 60_000));
    shared.sharing = true;
    assert_eq!(
        [sides(&both, "TIDE01"), sides(&shared, "SKIF01")],
        [[const { Value::Null }; 6], [const { Value::Null }; 6]],
        "while the screen is shared no amount is said, a floor and a turn neither"
    );
    let harbour = contract::made_of(&shared, "machine/harbour", &[]);
    assert!(
        !harbour.contains_key("row:machine/harbour:spend:cell:SKIF01"),
        "nor is the cell listed among its machine's costliest by that floor"
    );
    let mut bare = contract::inputs();
    bare.sharing = true;
    for place in ["machine/harbour", "network/repo.charts"] {
        for id in ["spend", "spend:hour", "spend:week", "spend:month"] {
            assert_eq!(
                side_at(&shared, place, id),
                side_at(&bare, place, id),
                "{place}: {id} says no sum of floors on a shared screen"
            );
        }
    }
    // A usage that counts no cost is of a harness older than a turn's.
    let costless = using("s-skif01", json!({"context": {"used": 1, "limit": 2}}));
    assert_eq!(
        (
            sides(&costless, "SKIF01")[5].clone(),
            drawn(&costless, "SKIF01", "spend:turn"),
            drawn(&contract::inputs(), "SKIF01", "spend:turn"),
        ),
        (
            Value::from("\u{2026}"),
            dotted(UNSAID, OLDER),
            UNSAID.to_owned(),
        ),
        "a turn its harness doesn't count says so after why the watch says none, and \
         one of a cell that says no usage says the watch's cause alone"
    );
}

// A cell the book is trusted to have left out for spending nothing
// says none on its page, so its harness's floor is in no sum or list.
#[test]
fn a_cell_the_book_is_trusted_to_have_left_out_says_none_whatever_its_harness_counts() {
    let now = contract::now_ms();
    let mut vouched = contract::inputs_but(|realm| {
        for id in ["s-void01", "s-chan01", "s-skif01", "s-hlog01"] {
            realm["session"][id]["presence"]["owner"]["startedAt"] = json!(now - 3_600_000);
        }
        realm["session"]["s-skif01"]["presence"]["usage"] = counted(now + 60_000);
    });
    contract::vouching(&mut vouched);
    assert_eq!(
        sides(&vouched, "SKIF01")[1..5].to_vec(),
        vec![Value::from("none"); 4],
        "the watch's none stands on its page over every span"
    );
    assert_eq!(
        ["spend", "spend:hour", "spend:week", "spend:month"].map(|id| said_at(
            &vouched,
            "machine/harbour",
            id
        )),
        ["its cells $4.50", "$0.90", "$31", "$95"].map(Value::from),
        "so its machine's sums are the watch's whole, with no floor beside them"
    );
    assert_eq!(
        side_at(&vouched, "machine/harbour", "spend:cell:SKIF01"),
        Value::Null,
        "and it is not among its machine's costliest"
    );
}

// A machine's and a network's AI Spend said the mark over cells the
// watch reads none of, and that it had read none of them, though each
// said what its own calls cost.
#[test]
fn a_sum_counts_what_a_cell_says_its_own_calls_cost_as_a_floor_and_says_so() {
    let now = contract::now_ms();
    // Its harness has counted a call this hour and this week, and none
    // over the month it says nothing of, which holds today all the
    // same.
    let mut usage = counted(now + 60_000);
    usage["pi.cost.usd"]["month"] = Value::Null;
    let running = using("s-skif01", usage.clone());
    // The watch says what another of harbour's cells spent over each
    // span, and nothing of any cell of the charts' network: the cell's
    // own is counted beside the one and alone in the other.
    let harbour = [
        "its cells about $198+",
        "about $5.40+",
        "about $841+",
        "about $289+",
    ];
    let charts = [
        "about $194+ today",
        "about $4.50+",
        "about $810+",
        "about $194+",
    ];
    for (place, floors) in [
        ("machine/harbour", harbour),
        ("network/repo.charts", charts),
    ] {
        let made = contract::made_of(&running, place, &[]);
        let row = |id: &str| made[&format!("row:{place}:{id}")]["row"].clone();
        let said = |id: &str| -> Vec<String> {
            let side = row(id)["side"].as_array().cloned().unwrap_or_default();
            let said = side.iter().filter_map(|item| item["said"].as_str());
            said.map(str::to_owned).collect()
        };
        let why = |id: &str| {
            let said = row(id)["drawer"]["facts"][0]["said"].clone();
            said.as_str().unwrap_or_default().to_owned()
        };
        let ids = ["spend", "spend:hour", "spend:week", "spend:month"];
        assert_eq!(
            ids.map(said),
            floors.map(|floor| vec![floor.to_owned()]),
            "{place}: today and each span the cell says count its floor, and the month \
             it counts nothing over counts today's, which it holds"
        );
        for id in ids {
            assert!(
                why(id).ends_with(COUNTED),
                "{place}: {id} says how many say their own calls: {}",
                why(id)
            );
        }
        assert_eq!(
            said("spend:cell:SKIF01"),
            ["about $194+"],
            "{place}: the cell is among its costliest by the floor the sum counts"
        );
        contract::page_caused(&running, place);
    }
    // A collection that read no day says no figure it holds, and the
    // cell's own stands.
    let held = contract::inputs_but(|realm| {
        realm["spend"]["findings"] = json!([{"key": "held"}]);
        realm["session"]["s-skif01"]["presence"]["usage"] = usage.clone();
    });
    let made = contract::made_of(&held, "machine/harbour", &[]);
    let hour = &made["row:machine/harbour:spend:hour"]["row"];
    let why = hour["drawer"]["facts"][0]["said"]
        .as_str()
        .unwrap_or_default();
    assert!(
        hour["side"] == json!([{"said": "about $4.50+"}])
            && why.starts_with(NO_READING)
            && why.ends_with(COUNTED),
        "with no reading the floor is the cell's own, and says both: {hour}"
    );
    assert_eq!(
        (
            said_at(&held, "machine/harbour", "spend"),
            said_at(&held, "network/repo.charts", "spend"),
            drawn(&held, "SKIF01", "spend:today"),
        ),
        (
            Value::from("its cells about $194+"),
            Value::from("about $194+ today"),
            dotted(NO_READING, OWN),
        ),
        "and today is the cell's own on both pages, its drawer saying of the watch \
         only that it has no reading"
    );
    contract::page_caused(&held, "machine/harbour");
    contract::page_caused(&held, "cell/SKIF01");
}

/// What `cell`'s row ends with in the lens `place`, whole.
fn ends(inputs: &Inputs, place: &str, cell: &str) -> Value {
    let side = side_at(inputs, place, &format!("cell:{cell}"));
    side.as_array()
        .and_then(|side| side.last())
        .cloned()
        .unwrap_or_default()
}

/// What Spent Today says in the drawer served beside `cell`'s row in
/// Agents' own list, and whether the watch's spark of its hours is
/// drawn on it; nothing where the drawer holds no such fact.
fn served(inputs: &Inputs, cell: &str) -> Option<(String, bool)> {
    let keys = BTreeSet::from([drawer::key(cell)]);
    let drawn = inputs.drawers_of(&keys, clock_of(contract::now_ms()));
    let facts = drawn.first()?["drawer"]["facts"].as_array()?.clone();
    let fact = facts.iter().find(|fact| fact["label"] == "Spent Today")?;
    Some((
        fact["value"].as_str()?.to_owned(),
        fact["figure"].is_object(),
    ))
}

/// A reading's time as a making takes it.
fn clock_of(now: i64) -> u128 {
    u128::try_from(now).unwrap_or_default()
}

// A cell on a machine whose logs the watch isn't brought said a floor
// on its page and nothing on its row, in its drawer or in the costliest
// lens, which listed it after every cell the watch reads however much
// its own calls had cost.
#[test]
fn a_cells_row_its_drawer_and_the_costliest_lens_say_the_floor_its_page_does() {
    const COSTLIEST: &str = "lens/costliest";
    const QUIET: &str = "lens/standing/quiet";
    let now = contract::now_ms();
    let mut usage = counted(now + 60_000);
    usage["pi.cost.usd"]["today"] = json!(5.0);
    let running = contract::inputs_but(|realm| {
        realm["session"]["s-skif01"]["presence"]["usage"] = usage.clone();
        // A run the watch names of a cell it says no day of is no part
        // of what its harness counts.
        realm["spend"]["helpers"]["s-skif01"] = json!([{"on": "councils", "spent": "$4.00"}]);
        // Nor is a day's drawing the watch kept of it.
        realm["spend"]["sessionsToday"]["s-skif01"] =
            json!({"graph": {"shape": "spark", "values": [0, 1.0], "warn": false}});
        // The node may hold a closed record of the session beside it,
        // whose usage is what it had counted before it ran again.
        let mut before = realm["session"]["s-skif01"].clone();
        before["standing"] = json!("closed");
        before["presence"]["usage"]["pi.cost.usd"]["today"] = json!(2.0);
        realm["session"]["s-skif01-before"] = before;
    });
    assert_eq!(
        amounts(&running, COSTLIEST, "SKIF01"),
        [(); 3].map(|()| Some("about $5.00+".to_owned())),
        "its row, its drawer's Spent Today and its page's Today say the one floor, the \
         drawer with no run beside it"
    );
    assert_eq!(
        (
            ends(&running, QUIET, "SKIF01"),
            ends(&running, COSTLIEST, "SKIF01"),
            running.knowing(0, |known| (known.spent)("s-skif01")),
        ),
        (
            json!({"said": "about $5.00+", "keep": 1}),
            json!({"said": "about $5.00+", "keep": 3}),
            None,
        ),
        "last on its row at the lowest keep, held longer where the lens orders by it, \
         and no floor of a span weighed long before its day began"
    );
    let known = running.knowing(clock_of(now), |known| (known.spent)("s-skif01"));
    assert_eq!(
        (
            known,
            served(&running, "SKIF01"),
            served(&running, "TIDE01").map(|(_, spark)| spark)
        ),
        (
            Some("about $5.00+".to_owned()),
            Some(("about $5.00+".to_owned(), false)),
            Some(true)
        ),
        "and a session's row in Agents' own list is made knowing the same floor, of the \
         record that runs and not a closed one of its id, its drawer there saying it \
         without the spark the watch draws of a day it read"
    );
    let listed = contract::made_of(&running, COSTLIEST, &[]);
    let order =
        |cell: &str| listed[&format!("row:{COSTLIEST}:cell:{cell}")]["row"]["order"].as_i64();
    let ordered = ["REEF02", "TIDE01", "SKIF01", "KELP01", "CHAN01"].map(order);
    assert!(
        ordered.is_sorted() && ordered.iter().all(Option::is_some),
        "the lens orders a floor of $5.00 among the watch's figures, after $12 and \
         $7.88 and ahead of $3.00 and of a cell nothing is read of: {ordered:?}"
    );
}

// A row and a drawer keep no place for a mark: where its page's Today
// says the mark, none or nothing, they say nothing, as before.
#[test]
fn a_row_and_a_drawer_say_no_floor_where_the_cells_page_says_none() {
    const COSTLIEST: &str = "lens/costliest";
    let now = contract::now_ms();
    let plain = contract::inputs();
    let running = counted(now + 60_000);
    let mut shared = using("s-skif01", running.clone());
    shared.sharing = true;
    let mut vouched = contract::inputs_but(|realm| {
        for id in ["s-void01", "s-chan01", "s-skif01", "s-hlog01"] {
            realm["session"][id]["presence"]["owner"]["startedAt"] = json!(now - 3_600_000);
        }
        realm["session"]["s-skif01"]["presence"]["usage"] = running.clone();
    });
    contract::vouching(&mut vouched);
    // A harness from before `until` says its day and no span.
    let older = json!({
        "day": "2026-12-13",
        "pi.cost.usd": {"last": 0.1637, "today": 193.82},
    });
    let under = contract::inputs_but(|realm| {
        realm["session"]["s-skif01"]["presence"]["usage"] = running.clone();
        realm["spend"]["sessionsOver"]["s-skif01"] =
            json!({"today": {"dollars": 0.004, "said": ""}});
    });
    // Each is named here and listed by reference: a realm's inputs are
    // too large to stand six to an array.
    let over = using("s-skif01", counted(now));
    let unused = using("s-skif01", uncounted(now + 60_000));
    let older = using("s-skif01", older);
    for (why, inputs) in [
        (
            "a day the watch read and says under a cent of, whose page says none",
            &under,
        ),
        ("a day that ended at now", &over),
        ("a harness that has counted no call", &unused),
        ("an older harness whose day isn't today", &older),
        ("a shared screen", &shared),
        (
            "a cell the watch is trusted to have left out, whose page says none",
            &vouched,
        ),
    ] {
        assert_eq!(
            (
                amounts(inputs, COSTLIEST, "SKIF01"),
                ends(inputs, COSTLIEST, "SKIF01"),
                inputs.knowing(clock_of(now), |known| (known.spent)("s-skif01")),
                served(inputs, "SKIF01"),
            ),
            (
                [None, None, None],
                ends(&plain, COSTLIEST, "SKIF01"),
                None,
                None
            ),
            "{why}: no amount on its row or in its drawer, in Agents' own list either, \
             and its row ends as one of a cell that says no usage"
        );
    }
    // The row's own rule holds of a floor as of the watch's figure: an
    // ended cell's row says no money, and its drawer what its page does.
    let ended = using("s-oldc01", running);
    assert_eq!(
        amounts(&ended, "lens/standing/ended", "OLDC01"),
        [
            None,
            Some("about $194+".to_owned()),
            Some("about $194+".to_owned())
        ],
        "an ended cell's row says no money, and its drawer the floor its page's Today does"
    );
}
