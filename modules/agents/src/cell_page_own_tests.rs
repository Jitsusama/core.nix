//! The cases of what a cell's own harness says its calls cost
//! (`own_cost.rs`), on its page's AI Spend and in the sums a machine's
//! and a network's page make over it: said where spend-watch says no
//! figure of the cell, a floor and never the whole.

use serde_json::{Value, json};

use super::spend_tests::page;
use crate::clock;
use crate::contract;
use crate::inputs::Inputs;

/// What a figure its own harness counts says in its drawer.
const OWN: &str = "its own calls at list price, as its harness counts them by its machine's \
                   clock: no run or side call is in it, and the spend watch says no such \
                   figure of this cell";

/// What a span its harness says nothing of ends its cause with.
const OLDER: &str = "its harness is older than this figure";

/// What a sum that counts one such cell's floor ends its cause with.
const COUNTED: &str = "1 of the rest say what their own calls cost at list price, counted \
                       here as a floor";

/// A usage as a harness that counts what its calls cost writes it:
/// today, the hour and the week, each ending at `until`, and no month.
fn counted(until: i64) -> Value {
    let (since, until) = (
        clock::text_of(contract::now_ms() - 1000),
        clock::text_of(until),
    );
    let span = |cost: f64| json!({"since": since, "until": until, "cost": cost});
    json!({
        "until": until,
        "pi.cost.usd": {"last": 0.1637, "today": 193.82, "hour": span(4.5), "week": span(810.0)},
    })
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
            "\u{2026}",
            "about $0.16"
        ]
        .map(Value::from),
        "each span still running is a floor, one its harness says nothing of is unread, \
         and its last answer is an amount"
    );
    assert_eq!(
        ["spend", "spend:today", "spend:hour", "spend:week"]
            .map(|id| drawn(&running, "SKIF01", id)),
        [OWN; 4],
        "the part and each floor say what the figure is, a peek away"
    );
    let month = drawn(&running, "SKIF01", "spend:month");
    assert!(
        month.starts_with("the spend watch's reading says no such figure of this cell")
            && month.ends_with(OLDER),
        "a span neither says waits on both, and says so: {month}"
    );
    assert_eq!(
        (
            drawn(&running, "SKIF01", "spend:turn"),
            drawn(&running, "SKIF01", "spend:runs"),
            page(&running, "SKIF01")("spend:today")["acts"].clone(),
        ),
        (
            "its last answer at list price, as its harness counts it: no side call is in it"
                .to_owned(),
            "the spend watch's reading says no such figure of this cell".to_owned(),
            json!([
                {"key": "verb:copy", "copy": "about $194+"},
                {"key": "verb:details", "step": "drawer"},
            ]),
        ),
        "a turn says what it is, its runs wait on the watch, which alone counts them, \
         and a floor is copied and opens why"
    );
    contract::page_caused(&running, "cell/SKIF01");
}

// A figure its harness wrote of a span that has ended says nothing of
// the span now: the cell has said none since, so none of its own calls.
#[test]
fn a_span_that_ended_says_none_of_its_own_calls_and_an_older_harness_says_its_day_alone() {
    let now = contract::now_ms();
    let ended = using("s-skif01", counted(now));
    assert_eq!(
        sides(&ended, "SKIF01"),
        ["none", "none", "none", "none", "\u{2026}", "about $0.16"].map(Value::from),
        "a span that ended at now says none, and its last answer is still its last"
    );
    assert_eq!(
        ["spend", "spend:today"].map(|id| drawn(&ended, "SKIF01", id)),
        [OWN; 2],
        "and says that none is of its own calls alone"
    );
    // A harness from before `until` says the day it counts and no span
    // but today.
    let old = |day: String| {
        let cost = json!({"last": 0.1637, "today": 193.82});
        using("s-skif01", json!({"day": day, "pi.cost.usd": cost}))
    };
    let today: String = clock::text_of(now).chars().take(10).collect();
    let (on_its_day, later) = (old(today), old("2026-01-01".to_owned()));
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
                "\u{2026}",
                "\u{2026}",
                "about $0.16"
            ]
            .map(Value::from),
            vec![Value::from("\u{2026}"); 5],
        ),
        "today while its day is now's in UTC and no other span; of another day, nothing"
    );
    assert!(
        drawn(&later, "SKIF01", "spend:today").ends_with(OLDER)
            && drawn(&later, "SKIF01", "spend").ends_with(OLDER),
        "and the mark says its harness is older than a figure of today"
    );
    for inputs in [&ended, &on_its_day, &later] {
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
        "about $0.16",
        "and its last answer, which the watch says of no single cell"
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
            OLDER.to_owned(),
            "the spend watch says what a turn costs of no single cell yet".to_owned(),
        ),
        "a turn its harness doesn't count says so, and one of a cell that says no usage \
         waits on the watch"
    );
}

// A machine's and a network's AI Spend said the mark over cells the
// watch reads none of, and that it had read none of them, though each
// said what its own calls cost.
#[test]
fn a_sum_counts_what_a_cell_says_its_own_calls_cost_as_a_floor_and_says_so() {
    let now = contract::now_ms();
    let running = using("s-skif01", counted(now + 60_000));
    let plain = contract::inputs();
    // The watch says what another of harbour's cells spent over each
    // span, and nothing of any cell of the charts' network: the cell's
    // own is counted beside the one and alone in the other.
    let harbour = ["its cells about $198+", "about $5.40+", "about $841+"];
    let charts = ["about $194+ today", "about $4.50+", "about $810+"];
    for (place, floors) in [
        ("machine/harbour", harbour),
        ("network/repo.charts", charts),
    ] {
        let (made, before) = (
            contract::made_of(&running, place, &[]),
            contract::made_of(&plain, place, &[]),
        );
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
        assert_eq!(
            ["spend", "spend:hour", "spend:week"].map(said),
            floors.map(|floor| vec![floor.to_owned()]),
            "{place}: today and each span the cell says count its floor"
        );
        for id in ["spend", "spend:hour", "spend:week"] {
            assert!(
                why(id).ends_with(COUNTED),
                "{place}: {id} says how many say their own calls: {}",
                why(id)
            );
        }
        assert_eq!(
            row("spend:month"),
            before[&format!("row:{place}:spend:month")]["row"],
            "{place}: and a span the cell says nothing of is as it was"
        );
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
        realm["session"]["s-skif01"]["presence"]["usage"] = counted(now + 60_000);
    });
    let made = contract::made_of(&held, "machine/harbour", &[]);
    let hour = &made["row:machine/harbour:spend:hour"]["row"];
    let why = hour["drawer"]["facts"][0]["said"]
        .as_str()
        .unwrap_or_default();
    assert!(
        hour["side"] == json!([{"said": "about $4.50+"}])
            && why.starts_with("the spend watch has no reading now")
            && why.ends_with(COUNTED),
        "with no reading the floor is the cell's own, and says both: {hour}"
    );
    contract::page_caused(&held, "machine/harbour");
    contract::page_caused(&held, "cell/SKIF01");
}
