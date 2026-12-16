//! The tests of what a machine says its node of the realm itself
//! takes of it: the rates a measure makes of the counts its node
//! keeps beside its socket, what it says while those counts span
//! under a minute, when it says nothing, and how such a word is read
//! when another node says it.

use std::path::Path;

use serde_json::{Value, json};

use super::super::{Machine, Sources, measure, measure_in};
use super::says_what_it_was_built_from::{heard_from_text, said_with};

/// The bar a node at rest is held to, as it rides with the counts.
fn bar() -> Value {
    json!({"processor": 0.05, "read": 10_000_000, "written": 1_000_000})
}

/// The bar of a node whose machine had sessions busy: a share of one
/// core and bytes written a minute, each raised by those sessions.
fn raised(processor: f64, written: u64) -> Value {
    json!({"processor": processor, "read": 10_000_000, "written": written})
}

/// What a machine of the realm `work` says of its node where that
/// node keeps `counted` beside its socket, under `home`; null where
/// it says nothing.
fn node(home: &Path, counted: &str) -> Value {
    std::fs::write(home.join("work.node.json"), counted).expect("what its node keeps");
    said(home)
}

/// What a machine of the realm `work` whose node's socket lies under
/// `home` says of its node, as its record holds it.
fn said(home: &Path) -> Value {
    said_by(home, true)
}

/// [`said`], by a machine measured for itself (`own`) or to stand in
/// for another: the first counts what moves with the work beside it,
/// as a node measuring its own machine does.
fn said_by(home: &Path, own: bool) -> Value {
    let sources = Sources {
        reached: home.join("reached.json"),
        busy: own,
        ..Sources::nowhere()
    };
    let machine = measure_in("tern", "work", &sources);
    serde_json::to_value(machine).expect("a machine's record")["node"].clone()
}

/// This second, as the measure that reads the counts will read it or
/// a second after.
fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}

// A node that kept counts a minute apart for an hour has its machine
// say what it took over the last ten minutes of them: its share of
// one core, what it read and wrote a minute at storage, the read
// calls it made a minute and the bytes they gave back, and the most
// sessions busy at once; with them the memory it holds and the disk
// its state takes as the node last read each, what its links sent
// and received over the hour, and the bar it is held to, raised by
// the three sessions busy at once. A count older than ten minutes
// moves no rate, and one older than the hour no byte of its links.
#[test]
fn a_machine_says_what_its_node_took_over_the_ten_minutes_its_counts_span() {
    let home = tempfile::tempdir().expect("a folder");
    let at = now();
    let counted = json!({
        "since": at - 7_200,
        "memory": 1_760_000_000_u64,
        "disk": 912_000_000,
        "counts": [
            {"at": at - 4_000, "processor": 1, "read": 1, "written": 1, "read_calls": 1,
             "read_calls_bytes": 1, "sent": 5, "received": 7, "busy_sessions": 40},
            {"at": at - 3_600, "processor": 2, "read": 2, "written": 2, "read_calls": 2,
             "read_calls_bytes": 2, "sent": 1_000, "received": 2_000, "busy_sessions": 30},
            {"at": at - 900, "processor": 3, "read": 3, "written": 3, "read_calls": 3,
             "read_calls_bytes": 3, "sent": 2_000, "received": 3_000, "busy_sessions": 20},
            {"at": at - 600, "processor": 1_000_000_000_u64, "read": 1_000_000,
             "written": 4_000_000, "read_calls": 1_000, "read_calls_bytes": 10_000_000,
             "sent": 3_000, "received": 4_000, "busy_sessions": 1},
            {"at": at - 300, "processor": 60_000_000_000_u64, "read": 1_300_000,
             "written": 90_000_000, "read_calls": 3_000_000, "read_calls_bytes": 700_000_000,
             "sent": 4_000, "received": 5_000, "busy_sessions": 3},
            {"at": at, "processor": 119_200_000_000_u64, "read": 1_700_000,
             "written": 160_000_000, "read_calls": 7_001_000,
             "read_calls_bytes": 1_520_000_000, "sent": 52_001_000, "received": 9_002_000,
             "busy_sessions": 2},
        ],
    });
    assert_eq!(
        node(home.path(), &counted.to_string()),
        json!({
            "since": at - 7_200,
            "seconds": 600,
            "processor": 0.197,
            "read": 70_000,
            "written": 15_600_000,
            "read_calls": 700_000,
            "read_calls_bytes": 151_000_000,
            "memory": 1_760_000_000_u64,
            "sent": 52_000_000,
            "received": 9_000_000,
            "disk": 912_000_000,
            "busy_sessions": 3,
            "bar": raised(0.08, 1_750_000),
        }),
        "the rates of the last ten minutes, and the links' bytes of the hour"
    );
}

// A node whose counts span under a minute is judged by nobody: its
// machine says no rate at all, and still says since when it runs,
// how long it counted, what it holds, the sessions busy and the bar.
// From a minute counted the rates are said.
#[test]
fn counts_that_span_under_a_minute_say_no_rate() {
    let home = tempfile::tempdir().expect("a folder");
    let at = now();
    let counts = |span: i64| {
        json!({
            "since": at - span,
            "memory": 40_000_000,
            "counts": [
                {"at": at - span, "processor": 0, "read": 0, "written": 0, "read_calls": 0,
                 "read_calls_bytes": 0, "sent": 0, "busy_sessions": 1},
                {"at": at, "processor": 6_000_000_000_u64, "read": 3_000, "written": 6_000,
                 "read_calls": 60, "read_calls_bytes": 9_000, "sent": 500, "busy_sessions": 0},
            ],
        })
        .to_string()
    };
    assert_eq!(
        node(home.path(), &counts(59)),
        json!({
            "since": at - 59, "seconds": 59, "memory": 40_000_000, "sent": 500,
            "busy_sessions": 1, "bar": raised(0.06, 1_250_000),
        }),
        "a second short of a minute, so no rate, and none said as nought"
    );
    assert_eq!(
        node(home.path(), &counts(60)),
        json!({
            "since": at - 60, "seconds": 60, "processor": 0.1, "read": 3_000, "written": 6_000,
            "read_calls": 60, "read_calls_bytes": 9_000, "memory": 40_000_000, "sent": 500,
            "busy_sessions": 1, "bar": raised(0.06, 1_250_000),
        }),
        "a minute counted, so each rate of it"
    );
    let first = json!({
        "since": at,
        "memory": 40_000_000,
        "counts": [{"at": at, "processor": 5, "read": 5, "sent": 5, "busy_sessions": 4}],
    });
    assert_eq!(
        node(home.path(), &first.to_string()),
        json!({
            "since": at, "seconds": 0, "memory": 40_000_000, "busy_sessions": 4,
            "bar": raised(0.09, 2_000_000),
        }),
        "one count alone spans nothing: no rate and no byte of its links"
    );
}

// A node is held to its bar whatever runs on its machine, and says
// that bar already raised, so no reader works it out: 5% of one core
// and 1 MB written a minute at rest, and 1% of a core and 0.25 MB
// more for each session busy at once over the seconds counted, to
// 15% and 5 MB at the most. What it may read stays 10 MB a minute. A
// node that read no session's presence says the bar of one at rest,
// and a count that read none takes nothing from one that did. So
// many busy that their share would pass what a count holds say the
// most, never a share begun again from nought.
#[test]
fn the_bar_a_node_says_is_raised_by_each_busy_session_and_no_further_than_ruled() {
    let home = tempfile::tempdir().expect("a folder");
    let at = now();
    let bar_with = |busy: Option<u64>| {
        let mut count = json!({"at": at, "processor": 5});
        if let Some(busy) = busy {
            count["busy_sessions"] = json!(busy);
        }
        let counted = json!({"since": at, "counts": [count]});
        node(home.path(), &counted.to_string())["bar"].clone()
    };
    assert_eq!(bar_with(None), bar(), "no presence read: the bar at rest");
    assert_eq!(bar_with(Some(0)), bar(), "none busy: the bar at rest");
    for (busy, processor, written) in [
        (1, 0.06, 1_250_000),
        (4, 0.09, 2_000_000),
        (10, 0.15, 3_500_000),
        (11, 0.15, 3_750_000),
        (16, 0.15, 5_000_000),
        (17, 0.15, 5_000_000),
        (429_496_730, 0.15, 5_000_000),
        (4_000_000_000, 0.15, 5_000_000),
    ] {
        assert_eq!(
            bar_with(Some(busy)),
            raised(processor, written),
            "with {busy} busy at once"
        );
    }
    let counted = json!({
        "since": at - 120,
        "counts": [
            {"at": at - 120, "processor": 0, "busy_sessions": 2},
            {"at": at - 60, "processor": 1},
            {"at": at, "processor": 2},
        ],
    });
    let said = node(home.path(), &counted.to_string());
    assert_eq!(
        (&said["busy_sessions"], &said["bar"]),
        (&json!(2), &raised(0.07, 1_500_000)),
        "two counts that read no presence take nothing from the one that did"
    );
}

// Counts fall a moment over a minute apart, so the ten minutes take
// in a count made up to half a minute late and say how long they
// came to; one older still moves no rate. A share of a core is said
// in the whole thousandths it comes to and never rounded up, so one
// said under the bar is under it: 4.96% is said as 4.9%, not as 5%.
#[test]
fn counts_made_a_moment_late_are_still_the_ten_minutes_and_a_share_is_never_rounded_up() {
    let home = tempfile::tempdir().expect("a folder");
    let at = now();
    let counted = json!({
        "since": at - 900,
        "counts": [
            {"at": at - 640, "processor": 0, "read": 0},
            {"at": at - 605, "processor": 1_000, "read": 6_050},
            {"at": at, "processor": 30_008_001_000_u64, "read": 12_100},
        ],
    });
    assert_eq!(
        node(home.path(), &counted.to_string()),
        json!({
            "since": at - 900, "seconds": 605, "processor": 0.049, "read": 600,
            "bar": bar(),
        }),
        "the rates of the 605 seconds its last ten counts span"
    );
}

// A clock set back leaves counts dated later than those made after
// them. No span can be made across the setting, so the rates are of
// the counts made since it, each later than the one before.
#[test]
fn counts_made_before_a_clock_was_set_back_move_no_rate() {
    let home = tempfile::tempdir().expect("a folder");
    let at = now();
    let counted = json!({
        "since": at - 300,
        "counts": [
            {"at": at - 30, "processor": 0, "read": 0, "busy_sessions": 9},
            {"at": at - 60, "processor": 3_000_000_000_u64, "read": 300, "busy_sessions": 2},
            {"at": at, "processor": 9_000_000_000_u64, "read": 900, "busy_sessions": 1},
        ],
    });
    assert_eq!(
        node(home.path(), &counted.to_string()),
        json!({
            "since": at - 300, "seconds": 60, "processor": 0.1, "read": 600,
            "busy_sessions": 2, "bar": raised(0.07, 1_500_000),
        }),
        "the minute counted since the clock was set, and nothing from before it"
    );
}

// A count its node couldn't read is left out of what the machine
// says, never said as nought: one the newest count lacks, one the
// oldest of the ten minutes lacks, and one that went backwards, as a
// count begun again would. The rest are said.
#[test]
fn a_count_not_read_is_left_out_and_the_rest_are_said() {
    let home = tempfile::tempdir().expect("a folder");
    let at = now();
    let counted = json!({
        "since": at - 600,
        "counts": [
            {"at": at - 600, "processor": 0, "written": 900, "read_calls": 50, "sent": 9_000},
            {"at": at, "processor": 30_000_000_000_u64, "read": 700, "written": 100,
             "read_calls": 1_050, "sent": 8_000},
        ],
    });
    assert_eq!(
        node(home.path(), &counted.to_string()),
        json!({
            "since": at - 600, "seconds": 600, "processor": 0.05, "read_calls": 100,
            "bar": bar(),
        }),
        "no read without its older count, nothing written or sent backwards, no memory unread"
    );
}

// A link whose end was built before it counted what it receives
// says none, and a node leaves a count's received out while one
// such link is up, since its sum would say too little. So a count
// between the hour's ends that lacks it leaves what was received
// unsaid, though both ends hold it; what was sent is said. A count
// older than the hour that lacks it holds nothing back.
#[test]
fn a_count_between_that_lacks_what_was_received_leaves_it_unsaid() {
    let home = tempfile::tempdir().expect("a folder");
    let at = now();
    let counted = json!({
        "since": at - 120,
        "counts": [
            {"at": at - 120, "sent": 0, "received": 0},
            {"at": at - 60, "sent": 100},
            {"at": at, "sent": 300, "received": 500},
        ],
    });
    assert_eq!(
        node(home.path(), &counted.to_string()),
        json!({"since": at - 120, "seconds": 120, "sent": 300, "bar": bar()}),
        "what was sent, and nothing received across a count that lacks it"
    );
    let counted = json!({
        "since": at - 4_000,
        "counts": [
            {"at": at - 4_000, "sent": 0},
            {"at": at - 120, "sent": 50, "received": 200},
            {"at": at, "sent": 300, "received": 500},
        ],
    });
    assert_eq!(
        node(home.path(), &counted.to_string()),
        json!({
            "since": at - 4_000, "seconds": 120, "sent": 250, "received": 300,
            "bar": bar(),
        }),
        "what was received in the hour, whatever a count before it lacks"
    );
}

// A machine says nothing of its node where the node keeps no counts,
// where what it keeps isn't its counts, where it keeps none in them,
// and once it has stopped keeping them: its newest count three
// minutes old still speaks, and one a second older says nothing,
// never what was once so; nor do counts dated further ahead of the
// clock than that, which would else never grow old. Nor does a
// machine measured to stand in for another say the counts of the
// node beside it.
#[test]
fn a_node_that_keeps_no_counts_or_stopped_keeping_them_says_nothing() {
    let home = tempfile::tempdir().expect("a folder");
    assert_eq!(said(home.path()), Value::Null, "no counts kept at all");
    for unread in [
        "",
        "counts",
        "[1, 2]",
        "{\"since\": 5}",
        "{\"since\": 5, \"counts\": []}",
    ] {
        assert_eq!(
            node(home.path(), unread),
            Value::Null,
            "{unread:?} is no node's counts"
        );
    }
    let kept = |age: i64| {
        let at = now() - age;
        let counts = json!([{"at": at - 60, "processor": 0}, {"at": at, "processor": 600}]);
        json!({"since": at - 60, "counts": counts}).to_string()
    };
    assert_eq!(
        node(home.path(), &kept(175))["seconds"],
        json!(60),
        "counts kept inside three minutes still speak"
    );
    assert_eq!(
        said_by(home.path(), false),
        Value::Null,
        "though not for a machine that only stands in for another"
    );
    assert_eq!(
        node(home.path(), &kept(181)),
        Value::Null,
        "counts no longer kept say nothing"
    );
    assert_eq!(
        node(home.path(), &kept(-185)),
        Value::Null,
        "nor do counts dated ahead of the clock that reads them"
    );
    assert_eq!(
        serde_json::to_value(measure("tern", &Sources::nowhere())).expect("a record")["node"],
        Value::Null,
        "nor does a measure of no realm, which reads no node's counts"
    );
}

// What another node says its machine's node takes is kept and said
// again as it was heard, a key this build doesn't know passed over;
// a word in no shape known here is read as none said, and costs the
// record nothing else.
#[test]
fn what_a_node_takes_is_said_again_as_heard_and_one_in_no_shape_known_costs_only_itself() {
    let whole = json!({
        "since": 1_797_390_000, "seconds": 600, "processor": 0.197, "read": 70_000,
        "written": 15_600_000, "read_calls": 700_000, "read_calls_bytes": 151_000_000,
        "memory": 1_760_000_000_u64, "sent": 52_000_000, "received": 9_000_000,
        "disk": 912_000_000, "busy_sessions": 3, "bar": bar(),
    });
    let few = json!({"since": 1_797_390_000, "seconds": 12});
    for said in [&whole, &few] {
        assert_eq!(
            &heard_from_text("node", &said.to_string()),
            said,
            "a word in the shape known here is kept as it was said"
        );
    }
    let newer = json!({"since": 1_797_390_000, "seconds": 12, "threads": 9});
    assert_eq!(
        heard_from_text("node", &newer.to_string()),
        few,
        "a key a newer node adds is passed over"
    );
    for unknown in [
        json!(0.197),
        json!("busy"),
        json!([1, 2]),
        json!({"since": "then"}),
        json!({"since": 1, "seconds": 1, "processor": "most of one"}),
        json!({"since": 1, "seconds": 1, "processor": -0.5}),
        json!({"since": 1, "seconds": 1, "bar": 0.05}),
        json!({"since": 1, "seconds": 1, "bar": {"processor": -1.0, "read": 1, "written": 1}}),
    ] {
        assert_eq!(
            heard_from_text("node", &unknown.to_string()),
            Value::Null,
            "{unknown} is no word known here, and the machine is read all the same"
        );
    }
    let read = |word: &str| -> Machine {
        serde_json::from_str(&said_with("node", word)).expect("a record read all the same")
    };
    for unknown in [
        "0.197",
        "{\"since\": 1, \"seconds\": 1, \"processor\": -0.5}",
    ] {
        assert_eq!(
            read(unknown).misread,
            ["node"],
            "{unknown} is noted as a word of its node this build didn't read"
        );
    }
    let few = "{\"since\": 1, \"seconds\": 1}";
    for known in [few, "null"] {
        assert!(
            read(known).misread.is_empty(),
            "and {known} is no word misread"
        );
    }
}
