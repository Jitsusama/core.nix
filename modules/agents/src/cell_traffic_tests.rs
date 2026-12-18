//! The cases of `cell_traffic.rs`: what a node's reading says of a
//! session's traffic, and what the Traffic row of a cell's page and its
//! drawer say of it, over the contract's realm.

use std::time::Instant;

use serde_json::{Value, json};

use super::{Counted, Traffic, Unsaid};
use crate::contract;
use crate::inputs::Inputs;
use crate::uses::Used;

const PAGE: &str = "cell/TIDE01";
const ROW: &str = "row:cell/TIDE01:footprint:traffic";

/// Noon on 14 December 2026, when the contract's readings are made.
const NOON: i64 = 1_797_249_600_000;
const HOUR: i64 = 60 * 60 * 1000;

/// What a node says a session uses at noon, with `traffic` laid in it.
fn reading(traffic: &Value) -> Value {
    let mut uses = json!({
        "at": "2026-12-14T12:00:00Z", "since": "2026-12-14T08:00:00Z",
        "cpu_usec": 7, "memory_bytes": 2_000_000_000_u64,
        "memory_peak_bytes": 3_500_000_000_u64, "read_bytes": 1,
        "written_bytes": 2, "processes": 19,
    });
    for (key, said) in traffic.as_object().into_iter().flatten() {
        uses[key] = said.clone();
    }
    uses
}

/// Counts as a node says them, begun at `since`.
fn counts(since: &str, sent: u64, received: u64) -> Value {
    json!({"traffic": {
        "since": since, "received": received, "sent": sent,
        "received_here": 600_000_000_u64, "sent_here": 1_500_000_000_u64,
    }})
}

#[test]
fn a_reading_says_what_its_machines_firewall_counted() {
    let said = reading(&counts("2026-12-14T09:12:00Z", 1_200_000_000, 340_000_000));
    let used = Used::of(&said).expect("a reading");
    assert_eq!(
        used.traffic,
        Traffic::Counted(Counted {
            since: NOON - 2 * HOUR - 48 * 60 * 1000,
            read: NOON,
            sent: 1_200_000_000,
            received: 340_000_000,
            here: 2_100_000_000,
        }),
        "each way across the machine's edge, what stayed as one, and its own since"
    );
    let nought = json!({"traffic": {
        "since": "2026-12-14T09:12:00Z", "received": 0, "sent": 0,
        "received_here": 0, "sent_here": 0,
    }});
    let Traffic::Counted(counted) = Traffic::of(&reading(&nought), NOON) else {
        panic!("counts of nought are counts: {nought}");
    };
    assert_eq!(
        (counted.sent, counted.received, counted.here),
        (0, 0, 0),
        "a count that is nought is a true nought"
    );
}

#[test]
fn a_reading_with_no_count_says_why_in_the_nodes_word_or_is_older() {
    let cases = [
        ("uncounted", Unsaid::Uncounted),
        ("unread", Unsaid::Unread),
        ("stale", Unsaid::Stale),
        ("unseen", Unsaid::Unseen),
    ];
    for (word, why) in cases {
        let said = reading(&json!({ "traffic_unsaid": word }));
        assert_eq!(
            Traffic::of(&said, NOON),
            Traffic::Unsaid(why),
            "{word} is the node's word for it"
        );
    }
    assert_eq!(
        Traffic::of(&reading(&json!({})), NOON),
        Traffic::Older,
        "a node that says neither key is from before the figure"
    );
    let passed_on = json!({"traffic": null, "traffic_unsaid": null});
    assert_eq!(
        Traffic::of(&reading(&passed_on), NOON),
        Traffic::Older,
        "and so is one whose answer was passed on with nothing in either"
    );
}

#[test]
fn traffic_in_a_shape_not_read_here_costs_that_figure_alone() {
    let whole = json!({
        "since": "2026-12-14T09:12:00Z", "received": 1, "sent": 2,
        "received_here": 3, "sent_here": 4,
    });
    assert!(
        matches!(
            Traffic::of(&reading(&json!({ "traffic": whole })), NOON),
            Traffic::Counted(_)
        ),
        "the five keys whole are counts, so each case below fails for its one fault"
    );
    // Each key missing alone, then each in a shape that is not its own:
    // none may be read as nought, or as the hold's own since.
    let less = |key: &str| {
        let mut traffic = whole.clone();
        traffic.as_object_mut().expect("counts").remove(key);
        json!({ "traffic": traffic })
    };
    let with = |key: &str, said: Value| {
        let mut traffic = whole.clone();
        traffic[key] = said;
        json!({ "traffic": traffic })
    };
    let misshapen = [
        less("since"),
        less("sent"),
        less("received"),
        less("sent_here"),
        less("received_here"),
        with("since", json!(1_797_239_520)),
        with("since", json!("this morning")),
        with("sent", json!("2")),
        with("received", json!(-1)),
        with("sent_here", json!(4.5)),
        with("received_here", Value::Null),
        json!({"traffic": "much"}),
        json!({"traffic_unsaid": "throttled"}),
        json!({"traffic_unsaid": 4}),
    ];
    for said in misshapen {
        let used = Used::of(&reading(&said)).expect("the rest of the reading is read");
        assert_eq!(
            (used.traffic, used.memory),
            (Traffic::Misread, Some(2_000_000_000)),
            "{said} is a figure that can't be read, never one of nought"
        );
    }
}

#[test]
fn a_count_beside_a_cause_is_the_count() {
    let mut both = counts("2026-12-14T09:12:00Z", 5, 7);
    both["traffic_unsaid"] = json!("stale");
    assert!(
        matches!(
            Traffic::of(&reading(&both), NOON),
            Traffic::Counted(Counted {
                sent: 5,
                received: 7,
                ..
            })
        ),
        "a node that says a count says it, whatever it says beside it: {both}"
    );
}

/// The contract's realm with no `traffic` on TIDE01's readings, and
/// `said` laid on each in its place.
fn says(said: &Value) -> Inputs {
    contract::inputs_using("s-tide01", |uses| {
        let uses = uses.as_object_mut().expect("a reading");
        uses.remove("traffic");
        for (key, said) in said.as_object().into_iter().flatten() {
            uses.insert(key.clone(), said.clone());
        }
    })
}

/// What TIDE01's Traffic row says: its side's words, what Return
/// copies, and its drawer's facts as each one's name and words.
fn row(inputs: &Inputs) -> (Vec<Value>, Value, Vec<(Value, Value)>) {
    let page = contract::made_of(inputs, PAGE, &[]);
    let row = &page[ROW]["row"];
    let each = |listed: &Value| -> Vec<Value> { listed.as_array().cloned().unwrap_or_default() };
    let side = each(&row["side"]);
    let side = side.iter().map(|item| item["said"].clone());
    let acts = each(&row["acts"]);
    let copied = acts.iter().find(|act| act["key"] == "verb:copy");
    let facts = each(&row["drawer"]["facts"]);
    let facts = facts
        .iter()
        .map(|fact| (fact["name"].clone(), fact["said"].clone()));
    (
        side.collect(),
        copied.map_or(Value::Null, |act| act["copy"].clone()),
        facts.collect(),
    )
}

/// A drawer's facts, each a name and what it says.
fn facts(said: &[(&str, &str)]) -> Vec<(Value, Value)> {
    let fact = |(name, said): &(&str, &str)| (json!(name), json!(said));
    said.iter().map(fact).collect()
}

#[test]
fn the_row_says_what_crossed_its_machines_edge_and_since_when() {
    let inputs = contract::inputs();
    let (side, copied, drawer) = row(&inputs);
    assert_eq!(
        side,
        [
            json!("1.20 GB out"),
            json!("340 MB in"),
            json!("since {time}")
        ],
        "sent then received, and the moment its counts began"
    );
    assert_eq!(
        copied,
        json!("1.20 GB out \u{b7} 340 MB in"),
        "Return copies the two counts as one line"
    );
    assert_eq!(
        drawer,
        facts(&[
            ("Left Its Machine", "1.20 GB"),
            ("Came From Outside", "340 MB"),
            (
                "Stayed On Its Machine",
                "2.10 GB \u{b7} mostly its model calls, through its machine's relay"
            ),
            ("Counted Since", "{time}"),
            ("A Day At This Rate", "10.3 GB out \u{b7} 2.91 GB in"),
        ]),
        "each count, what stayed as one figure, since when, and a day at this rate"
    );
    let page = contract::made_of(&inputs, PAGE, &[]);
    let row = &page[ROW]["row"];
    let began = NOON - 2 * HOUR - 48 * 60 * 1000;
    assert_eq!(
        (&row["side"][2]["at"], &row["side"][2]["as"]),
        (&json!(began), &json!("moment")),
        "the shell words its since as a moment"
    );
    assert_eq!(
        (&row["drawer"]["facts"][3]["at"], &row["drawer"]["title"]),
        (&json!(began), &json!("Traffic")),
        "and Counted Since is that moment, in a drawer under the row's name"
    );
    let peeks = row["acts"].as_array().into_iter().flatten();
    assert_eq!(
        peeks.filter(|act| act["step"] == "drawer").count(),
        1,
        "one act opens its drawer: {}",
        row["acts"]
    );
}

#[test]
fn a_day_at_this_rate_is_said_only_once_an_hour_is_counted() {
    let named = |inputs: &Inputs| -> Vec<Value> {
        let (_, _, drawer) = row(inputs);
        drawer.into_iter().map(|(name, _)| name).collect()
    };
    let rate = json!("A Day At This Rate");
    let young = says(&counts("2026-12-14T11:00:01Z", 1_200_000_000, 340_000_000));
    assert!(
        !named(&young).contains(&rate),
        "a second short of an hour says no day: {:?}",
        named(&young)
    );
    let (side, ..) = row(&young);
    assert_eq!(
        side[..2],
        [json!("1.20 GB out"), json!("340 MB in")],
        "and its counts are said all the same"
    );
    let hour = says(&counts("2026-12-14T11:00:00Z", 1_000_000_000, 500_000_000));
    let (_, _, drawer) = row(&hour);
    assert_eq!(
        drawer.last(),
        Some(&(rate.clone(), json!("24.0 GB out \u{b7} 12.0 GB in"))),
        "an hour's counts are a day's at twenty-four times"
    );
    // Over an hour ahead, so a span read by its size alone would say one.
    let ahead = says(&counts("2026-12-14T13:00:30Z", 1, 2));
    assert!(
        !named(&ahead).contains(&rate),
        "counts begun after their reading say no rate: {:?}",
        named(&ahead)
    );
}

#[test]
fn a_count_of_nought_is_said_as_nought() {
    let nought = says(&json!({"traffic": {
        "since": "2026-12-14T09:12:00Z", "received": 0, "sent": 0,
        "received_here": 0, "sent_here": 0,
    }}));
    let (side, copied, drawer) = row(&nought);
    assert_eq!(
        side[..2],
        [json!("0 B out"), json!("0 B in")],
        "a count the node says is 0 is a true 0"
    );
    assert_eq!(copied, json!("0 B out \u{b7} 0 B in"));
    assert_eq!(
        drawer,
        facts(&[
            ("Left Its Machine", "0 B"),
            ("Came From Outside", "0 B"),
            ("Stayed On Its Machine", "0 B"),
            ("Counted Since", "{time}"),
            ("A Day At This Rate", "0 B out \u{b7} 0 B in"),
        ]),
        "in its drawer too, each fact still there, and nought stayed is mostly nothing"
    );
}

#[test]
fn no_count_says_words_where_none_exists_and_the_mark_where_one_cant_be_said() {
    let mark = "\u{2026}";
    let cases = [
        (
            json!({"traffic_unsaid": "uncounted"}),
            "not counted",
            "its machine's firewall counts no traffic",
        ),
        (
            json!({"traffic_unsaid": "unseen"}),
            "none counted",
            "its machine's firewall had counted nothing of it when it last wrote its counts",
        ),
        (
            json!({"traffic_unsaid": "unread"}),
            mark,
            "its machine's counts are in a shape this can't read",
        ),
        (
            json!({"traffic_unsaid": "stale"}),
            mark,
            "its machine stopped writing its counts",
        ),
        (
            json!({}),
            mark,
            "its machine's node is older than this figure",
        ),
        (
            json!({"traffic": "much"}),
            mark,
            "its machine's node says it in a shape that isn't read here",
        ),
    ];
    for (said, words, why) in cases {
        let inputs = says(&said);
        let (side, copied, drawer) = row(&inputs);
        assert_eq!(side, [json!(words)], "{said}");
        assert_eq!(
            drawer,
            facts(&[("Traffic", why)]),
            "its drawer says why under its own name: {said}"
        );
        // Words are copied, and the mark never is.
        let returned = if words == mark {
            Value::Null
        } else {
            json!(words)
        };
        assert_eq!(copied, returned, "{said}");
        contract::page_caused(&inputs, PAGE);
    }
}

/// The contract's realm with `record` set on TIDE01's session and none
/// of the node's answers naming it.
fn unnamed(record: &Value) -> Inputs {
    contract::inputs_unlisted("s-tide01", record, 0)
}

#[test]
fn a_cell_on_another_machine_says_the_traffic_its_node_answered() {
    let machine = contract::realm()["session"]["s-tide01"]["machine"].clone();
    let machine = machine.as_str().expect("TIDE01's machine").to_owned();
    let mut far = unnamed(&json!({"held": "h-tide01"}));
    let asked = ["s-tide01".to_owned()];
    let shown = [(machine.clone(), asked.to_vec())].into();
    let uses = &mut far.measured.uses;
    uses.asked(&shown, Instant::now(), crate::holds::PACE);
    let said = reading(&counts("2026-12-14T09:12:00Z", 5, 7));
    let reply = json!({"Ok": {"Uses": {"s-tide01": said}}});
    uses.hear(crate::uses_far::answer(
        &machine,
        &asked,
        Some(&reply),
        Instant::now(),
    ));
    let (side, ..) = row(&far);
    assert_eq!(
        side[..2],
        [json!("5 B out"), json!("7 B in")],
        "a far cell's traffic rides with the answer brought from its node"
    );
}

#[test]
fn a_cell_with_no_reading_says_not_counted_or_waits_on_its_node() {
    let apart = "nothing on its machine counts one cell's traffic apart";
    for record in [json!({"host": "7f"}), json!({})] {
        let (side, _, drawer) = row(&unnamed(&record));
        assert_eq!(
            (side, drawer),
            (vec![json!("not counted")], facts(&[("Traffic", apart)])),
            "a cell nothing counts apart has no traffic counted apart: {record}"
        );
    }
    let (side, _, drawer) = row(&unnamed(&json!({"standing": "closed"})));
    assert_eq!(
        (side, drawer),
        (
            vec![json!("not counted")],
            facts(&[("Traffic", "its node says nothing of a cell that has ended")])
        ),
        "an ended cell's node says nothing of it"
    );
    let far = unnamed(&json!({"held": "h-tide01"}));
    let (side, copied, drawer) = row(&far);
    assert_eq!(
        (side, copied, drawer),
        (
            vec![json!("\u{2026}")],
            Value::Null,
            facts(&[(
                "Traffic",
                "its machine's node is asked only while its page is open"
            )])
        ),
        "a figure its node hasn't been asked for waits on what the rest wait on"
    );
    contract::page_caused(&far, PAGE);
}
