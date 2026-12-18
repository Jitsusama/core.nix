//! The cases of the three figures spend-watch's book of today keeps
//! of a cell (`day_figures.rs`) as its page says them under AI Spend:
//! Its Own, Its Runs and A Turn, each an amount where the watch serves
//! it, the mark with its cause where it is left out, and what its
//! Today says where the book names no such session. What rebuilding
//! its context cost is a fourth word of that book, and its case is
//! here beside them.

use serde_json::{Value, json};

use super::spend_tests::{fact, page};
use crate::contract;
use crate::inputs::Inputs;

/// What a run still going leaves out, which Its Runs' drawer ends with.
const GOING: &str = "a run still going is in neither its runs nor its Today until its agents end";

/// Why a floor of an id begun today is one.
const EARLIER: &str = "what a cell spent before its session began isn't counted";

/// Why a floor of a log the watch forgot is one.
const FORGOTTEN: &str = "the spend watch is reading its log again and hasn't reached its end: \
                         what it has read so far";

/// A session's day as the watch's book of today serves it
/// (`sessionsToday`): its own, its runs by kind and its last answer.
pub(super) fn day() -> Value {
    json!({
        "own": {"dollars": 2.64, "estimated": false, "floor": false, "said": "$2.64"},
        "runs": {"dollars": 1.86, "estimated": false, "said": "$1.86", "kinds": {
            "councils": {"dollars": 0.66, "estimated": false, "said": "$0.66"},
            "fleets": {"dollars": 1.2, "estimated": false, "said": "$1.20"}}},
        "turn": {"at": "2026-12-14T11:45:00Z", "list": 0.1637, "said": "$0.16"},
    })
}

/// A day whose own and whose runs are each under a cent, as the watch
/// writes either: it names a session that spent a cent today, so it
/// writes one of them so beside the other's amount, and the two are
/// together here only to say both in one page.
pub(super) fn idle() -> Value {
    json!({
        "own": {"dollars": 0.0, "estimated": false, "floor": false, "said": ""},
        "runs": {"dollars": 0.0, "estimated": false, "said": "", "kinds": {}},
    })
}

/// The contract's inputs, the watch's book of today saying `day` of
/// LAMP01, a cell on the watch's own machine.
fn near(day: Value) -> Inputs {
    contract::inputs_but(|realm| realm["spend"]["sessionsToday"]["s-lamp01"] = day)
}

/// What a far cell's runs wait on.
const ELSEWHERE: &str = "its runs are recorded on its own machine alone";

/// Why the runs served of a cell on another machine are a floor.
const CARRIED: &str = "it went on at another machine: the runs it started there are recorded \
                       there alone";

/// The three rows on `cell`'s page: Its Own, Its Runs and A Turn.
fn three(inputs: &Inputs, cell: &str) -> [Value; 3] {
    let row = page(inputs, cell);
    ["spend:own", "spend:runs", "spend:turn"].map(row)
}

/// What each of the three says at its right, and what its drawer's one
/// fact says, nothing where it has no drawer.
fn said(inputs: &Inputs, cell: &str) -> [(Value, Value); 3] {
    three(inputs, cell).map(|row| {
        let fact = row["drawer"]["facts"][0]["said"].clone();
        (row["side"][0]["said"].clone(), fact)
    })
}

// Its Own said the mark of a figure the watch gave in words alone, Its
// Runs those words, and A Turn only what its harness counted.
#[test]
fn the_three_figures_of_a_day_are_said_as_the_watch_serves_them() {
    let served = near(day());
    let [own, runs, turn] = three(&served, "LAMP01");
    let copies = |said: &str| json!({"key": "verb:copy", "copy": said});
    let peek = json!({"key": "verb:details", "step": "drawer"});
    let steps = json!({"key": "verb:more", "step": "rows", "to": "cell/LAMP01/turns"});
    assert_eq!(
        (&own["side"], &own["acts"], own.get("drawer")),
        (&json!([{"said": "$2.64"}]), &json!([copies("$2.64")]), None),
        "its own is whole: an amount Return copies, with nothing to say why"
    );
    assert_eq!(
        (&runs["side"], &runs["acts"], &runs["drawer"]),
        (
            &json!([{"said": "$1.86"}]),
            &json!([copies("$1.86"), peek]),
            &json!({"title": "Its Runs", "facts": [{"name": "Its Runs", "said": format!(
                "fleets $1.20 \u{b7} councils $0.66 \u{b7} {GOING}"
            )}]}),
        ),
        "its runs say what they cost together, and their drawer each kind, costliest \
         first, then the known wrong"
    );
    assert_eq!(
        (&turn["side"], &turn["acts"], &turn["drawer"]["facts"]),
        (
            &json!([{"said": "$0.16"}]),
            &json!([steps, copies("$0.16"), peek]),
            &json!([{
                "name": "A Turn",
                "said": "its last answer at list price, as the spend watch's ledger holds \
                         it \u{b7} {time}",
                "at": 1_797_248_700_000_i64,
                "as": "moment",
            }]),
        ),
        "its turn is the ledger's, whatever its harness counts, its drawer says what \
         it is and when it answered, and Return steps in to its turns one by one"
    );
    let none = near(idle());
    assert_eq!(
        said(&none, "LAMP01")[..2],
        [(json!("none"), Value::Null), (json!("none"), json!(GOING))],
        "a day that says it spent under a cent and started no run says none of each, \
         its runs still saying what none leaves out"
    );
    let mut shared = near(day());
    shared.sharing = true;
    assert_eq!(
        three(&shared, "LAMP01").map(|row| (row["side"].clone(), row["acts"].clone())),
        [json!([]), json!([]), json!([steps])].map(|acts| (json!([]), acts)),
        "while the screen is shared none of the three says an amount, or opens why: A \
         Turn still steps in to its turns, which say no amount there"
    );
    for inputs in [&served, &none, &shared] {
        contract::page_caused(inputs, "cell/LAMP01");
    }
}

// The rule of these places: the mark only of a figure that exists and
// can't be said, with its true cause, and never none of one unknown.
#[test]
fn a_figure_the_watch_leaves_out_says_the_mark_and_its_true_cause() {
    let mark = json!("\u{2026}");
    let silent = |realm: &mut Value| {
        realm["session"]["s-tide01"]["presence"]["usage"] = Value::Null;
    };
    // The watch reads runs from its own machine's table alone, so its
    // book of runs in words names none a far session started: what it
    // words of one is its own turns as a swarm's agent, which its own
    // counts. Its Runs said those as a floor of runs it never started.
    let far = contract::inputs_but(|realm| {
        realm["spend"]["sessionsToday"]["s-tide01"]["runs"] = Value::Null;
        realm["spend"]["sessionsToday"]["s-tide01"]["turn"] = Value::Null;
        realm["spend"]["helpers"]["s-tide01"] = json!([{"on": "swarms", "spent": "$6.02"}]);
        silent(realm);
    });
    assert_eq!(
        said(&far, "TIDE01"),
        [
            (json!("$6.02"), Value::Null),
            (mark.clone(), json!(ELSEWHERE)),
            (
                mark.clone(),
                json!("the spend watch's ledger holds no turn of it")
            ),
        ],
        "a day with its own and no runs is a far cell's, whatever the book of runs in \
         words says of its session, and one with no turn is of a ledger that holds \
         none, where its harness says no usage either"
    );
    assert_eq!(
        fact(&far, "TIDE01", "Spent Today"),
        Some("$7.88".to_owned()),
        "and its drawer names no kind of run beside Spent Today, as its page names none"
    );
    let older = contract::inputs_but(|realm| {
        realm["spend"]["sessionsToday"]["s-tide01"] = json!({"rebuilt": "$1.20"});
        silent(realm);
    });
    let aged = (
        mark.clone(),
        json!("the spend watch is older than this figure"),
    );
    assert_eq!(
        said(&older, "TIDE01"),
        [
            aged.clone(),
            (json!("councils $1.86"), Value::Null),
            aged.clone()
        ],
        "a day with no figure of its own was written by a watch from before the three: \
         its own and its turn wait on it, and its runs are said as that watch words them"
    );
    let bookless = contract::inputs_but(|realm| {
        realm["spend"]["sessionsToday"]["s-tide01"] = json!({"rebuilt": "$1.20"});
        realm["spend"]["helpers"] = Value::Null;
    });
    assert_eq!(
        said(&bookless, "TIDE01")[1],
        aged,
        "and its runs wait on it too where it keeps no book of them in words"
    );
    let counted = contract::inputs_but(|realm| {
        realm["spend"]["sessionsToday"]["s-tide01"]["turn"] = Value::Null;
    });
    assert_eq!(
        said(&counted, "TIDE01")[2],
        (
            json!("about $0.16"),
            json!(
                "the spend watch's ledger holds no turn of it \u{b7} its last answer at \
                 list price, as its harness counts it: no side call is in it"
            )
        ),
        "a turn the ledger holds none of is its harness's, after why the watch says none"
    );
    for inputs in [&far, &older, &bookless, &counted] {
        contract::page_caused(inputs, "cell/TIDE01");
    }
    // A cause the collection gives is of the collection, which a
    // shared screen says nothing of: A Turn opened why it said none.
    // A Turn still steps in to its turns, which say no amount there.
    let steps = json!([{"key": "verb:more", "step": "rows", "to": "cell/TIDE01/turns"}]);
    for mut inputs in [far, older, counted] {
        inputs.sharing = true;
        assert_eq!(
            three(&inputs, "TIDE01").map(|row| {
                (
                    row["side"].clone(),
                    row["acts"].clone(),
                    row.get("drawer").cloned(),
                )
            }),
            [json!([]), json!([]), steps.clone()].map(|acts| (json!([]), acts, None)),
            "while the screen is shared a figure left out says no amount, no mark and \
             no cause, as one served says no amount"
        );
    }
}

// The book of today names each session that spent a cent today, so
// one it leaves out that the spans name spent under a cent: Its Runs
// said the mark of a cell whose runs the watch counts, and none is
// said of no cell whose runs it doesn't.
#[test]
fn a_cell_the_spans_name_that_spent_under_a_cent_today_says_none_only_of_runs_it_counts() {
    let quiet = |key: &'static str| {
        move |realm: &mut Value| {
            realm["spend"]["sessionsOver"][key] = json!({
                "hour": {"dollars": 0.0, "estimated": false, "said": ""},
                "today": {"dollars": 0.0, "estimated": false, "said": ""},
                "week": {"dollars": 3.0, "estimated": false, "said": "$3.00"},
                "month": {"dollars": 3.0, "estimated": false, "said": "$3.00"},
            });
            realm["spend"]["sessions"][key] = Value::Null;
            realm["spend"]["sessionsToday"][key] = Value::Null;
            realm["spend"]["helpers"][key] = Value::Null;
        }
    };
    let near = contract::inputs_but(quiet("s-lamp01"));
    assert_eq!(
        said(&near, "LAMP01")[..2],
        [(json!("none"), Value::Null), (json!("none"), json!(GOING))],
        "on the watch's own machine its Today counts its runs, so both are none, its \
         runs still saying what none leaves out"
    );
    let far = contract::inputs_but(quiet("s-tide01"));
    assert_eq!(
        said(&far, "TIDE01")[..2],
        [
            (json!("none"), Value::Null),
            (json!("\u{2026}"), json!(ELSEWHERE))
        ],
        "a far cell's own is none with its Today, and its runs, which no figure of the \
         watch's counts, are the mark"
    );
    let resumed = contract::inputs_but(|realm| {
        quiet("s-lamp01")(realm);
        let id = contract::resumed(realm, "s-lamp01", contract::now_ms() - 30 * 60 * 1000);
        realm["spend"]["sessionsToday"][&id] = Value::Null;
    });
    assert_eq!(
        said(&resumed, "LAMP01")[..2],
        [(); 2].map(|()| (json!("\u{2026}"), json!(EARLIER))),
        "and an id begun today after an earlier one says none of neither: each is a \
         floor of nothing, short of what the earlier id spent"
    );
    for (inputs, cell) in [(&near, "LAMP01"), (&far, "TIDE01"), (&resumed, "LAMP01")] {
        contract::page_caused(inputs, &format!("cell/{cell}"));
    }
}

// A floor where a part is known: a log the watch forgot and hasn't
// read again to its end, and an id begun today after an earlier one.
#[test]
fn a_log_read_short_and_an_id_begun_today_say_floors_with_why() {
    let forgot = |said: &str| {
        let mut day = day();
        day["own"] = json!({"dollars": 1.0, "estimated": false, "floor": true, "said": said});
        near(day)
    };
    assert_eq!(
        [
            said(&forgot("$1.00+"), "LAMP01")[0].clone(),
            said(&forgot(""), "LAMP01")[0].clone()
        ],
        [
            (json!("$1.00+"), json!(FORGOTTEN)),
            (json!("\u{2026}"), json!(FORGOTTEN))
        ],
        "a log read short of its end is a floor, marked once, and the mark where what \
         was read is under a cent: never none"
    );
    let begun = contract::now_ms() - 30 * 60 * 1000;
    let resumed = contract::inputs_but(|realm| {
        let id = contract::resumed(realm, "s-tide01", begun);
        realm["spend"]["sessionsToday"][&id]["runs"] = day()["runs"].clone();
    });
    assert_eq!(
        said(&resumed, "TIDE01"),
        [
            (json!("$6.02+"), json!(EARLIER)),
            (
                json!("$1.86+"),
                json!(format!(
                    "fleets $1.20+ \u{b7} councils $0.66+ \u{b7} {CARRIED} \u{b7} {EARLIER} \u{b7} \
                     {GOING}"
                ))
            ),
            (
                json!("$0.16"),
                json!(
                    "its last answer at list price, as the spend watch's ledger holds it \
                     \u{b7} {time}"
                )
            ),
        ],
        "its own and its runs are floors of an id begun today after an earlier one, each \
         kind with them, and a turn is one answer, whole"
    );
    contract::page_caused(&resumed, "cell/TIDE01");
    // A floor of nothing is no none: the earlier id may have spent.
    let idle = contract::inputs_but(|realm| {
        let id = contract::resumed(realm, "s-tide01", begun);
        let day = &mut realm["spend"]["sessionsToday"][&id];
        (day["own"], day["runs"]) = (idle()["own"].clone(), idle()["runs"].clone());
    });
    assert_eq!(
        said(&idle, "TIDE01")[..2],
        [
            (json!("\u{2026}"), json!(EARLIER)),
            (
                json!("\u{2026}"),
                json!(format!("{CARRIED} \u{b7} {EARLIER} \u{b7} {GOING}"))
            ),
        ],
        "and where such an id's own or its runs are under a cent each is the mark, \
         with why: never none"
    );
    contract::page_caused(&idle, "cell/TIDE01");
}

// Two places never say different things of one reading: a cell the
// book of today doesn't name says of its own what its Today says.
#[test]
fn a_cell_the_book_of_today_doesnt_name_says_of_its_own_what_its_today_does() {
    let today_and_own = |inputs: &Inputs, cell: &str| {
        let row = page(inputs, cell);
        ["spend:today", "spend:own"].map(|id| {
            let row = row(id);
            let fact = row["drawer"]["facts"][0]["said"].clone();
            (row["side"].clone(), fact)
        })
    };
    let held = contract::inputs_but(|realm| {
        realm["spend"]["findings"] = json!([{"key": "held"}]);
    });
    let [today, own] = today_and_own(&held, "TIDE01");
    assert_eq!(
        (&own, &today.0),
        (&today, &json!([{"said": "about $6.42+"}])),
        "of a day nothing read, the floor its harness counts is its Today and its own \
         alike, with the one cause: that floor is its own calls alone"
    );
    let [today, own] = today_and_own(&contract::inputs(), "SKIF01");
    assert_eq!(
        (&own, &today.0),
        (&today, &json!([{"said": "\u{2026}"}])),
        "a cell the watch says nothing of waits on its own for the cause its Today does"
    );
    let [today, own] = today_and_own(&contract::inputs(), "REEF02");
    assert_eq!(
        (today.0, own),
        (
            json!([{"said": "$12"}]),
            (
                json!([{"said": "\u{2026}"}]),
                json!("the spend watch's reading says no such figure of this cell")
            )
        ),
        "and beside a Today the watch says, its own is the mark: the reading says no \
         such figure of the cell"
    );
}

// The watch's book of runs in words names a swarm's agent's own turns
// as a run of its own, where its figures count them the agent's own:
// the drawer said that run beside a page that said none.
#[test]
fn a_cells_drawer_says_the_kinds_of_run_its_page_does() {
    let spent = |inputs: &Inputs| fact(inputs, "LAMP01", "Spent Today");
    let todays = |realm: &mut Value, day: Value| {
        realm["spend"]["sessions"]["s-lamp01"] = json!("$4.50");
        realm["spend"]["sessionsToday"]["s-lamp01"] = day;
        realm["spend"]["helpers"]["s-lamp01"] = json!([{"on": "swarms", "spent": "$4.50"}]);
    };
    // As the watch writes a swarm's agent: its turns its own, and no
    // run of its starting.
    let mut swarmed = idle();
    swarmed["own"] = json!({"dollars": 4.5, "estimated": false, "floor": false,
        "said": "$4.50"});
    let agent = contract::inputs_but(|realm| todays(realm, swarmed));
    let [own, runs, _] = said(&agent, "LAMP01");
    assert_eq!(
        (spent(&agent), own.0, runs.0),
        (Some("$4.50".to_owned()), json!("$4.50"), json!("none")),
        "an agent the book of runs words as a swarm of its own spent its Today as its \
         own and started no run, on its page and in its drawer alike"
    );
    let started = contract::inputs_but(|realm| todays(realm, day()));
    assert_eq!(
        spent(&started),
        Some("$4.50 \u{b7} fleets $1.20 \u{b7} councils $0.66".to_owned()),
        "and one that started runs says in its drawer the kinds its page's drawer does"
    );
    let older = contract::inputs_but(|realm| todays(realm, json!({"graph": null})));
    assert_eq!(
        (spent(&older), said(&older, "LAMP01")[1].0.clone()),
        (
            Some("$4.50 \u{b7} swarms $4.50".to_owned()),
            json!("swarms $4.50")
        ),
        "under a watch older than the figures both still say its book of runs in words"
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
    // The mark's one act is the peek at why, which copies nothing.
    let unread = (None, json!(["\u{2026}"]), json!([null]));
    let why = |inputs: &Inputs, cell: &str| {
        page(inputs, cell)("rebuilt")["drawer"]["facts"][0]["said"].clone()
    };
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
    assert_eq!(
        why(&inputs, "NETS01"),
        json!("the spend watch's reading says no such figure of this cell"),
        "a mark of a day the watch read says its reading gives no such figure of the cell"
    );
    let spanless = contract::inputs_but(|realm| realm["spend"]["sessionsOver"] = Value::Null);
    let held = contract::inputs_but(|realm| {
        realm["spend"]["findings"] = json!([{"key": "held"}]);
    });
    let dayless = contract::inputs_but(|realm| realm["spend"]["sessionsToday"] = Value::Null);
    let mut shared = contract::inputs();
    shared.sharing = true;
    assert_eq!(
        why(&held, "TIDE01"),
        json!("the spend watch has no reading now"),
        "and a mark of a watch that read no day says so"
    );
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
