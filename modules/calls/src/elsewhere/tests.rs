//! What judge makes of the nodes' records, case by case.

use super::*;
use serde_json::json;

/// This machine's name, as the tests give it.
const HERE: &str = "cistern";

/// 2026-11-17T14:16:00Z, in seconds since the epoch.
const AT: i64 = 1_794_924_960;

/// A record measured at `measured_at`, declaring the call probe when
/// `declares_call`, its probes saying `reached`.
fn record(name: &str, measured_at: &str, declares_call: bool, reached: &Value) -> Value {
    let probes = if declares_call {
        json!({"call": {"run": ["a-call-is-on", "--here"]}})
    } else {
        json!({"home": {"run": ["probe"]}})
    };
    json!({"name": name, "measured_at": measured_at,
           "declared": {"probes": probes}, "reached": reached})
}

/// A fresh record of `name` declaring the call probe, saying a call is
/// on.
fn yes(name: &str) -> Value {
    record(name, NOW, true, &json!({"call": true}))
}

/// A node's answer holding `records`.
fn answer(records: &[Value]) -> Value {
    json!({"Ok": {"Machines": records}})
}

const NOW: &str = "2026-11-17T14:16:00.365918927Z";

#[test]
fn mycelium_times_are_read_as_seconds_since_the_epoch() {
    assert_eq!(seconds_of("1970-01-01T00:00:00Z"), Some(0), "the epoch");
    assert_eq!(
        seconds_of(NOW),
        Some(AT),
        "a node's measure, with its fraction"
    );
    assert_eq!(
        seconds_of("2024-02-29T23:59:59Z"),
        Some(1_709_251_199),
        "a leap day"
    );
    assert_eq!(
        seconds_of("9999-12-31T23:59:59Z"),
        Some(253_402_300_799),
        "the last second taken"
    );
    for unread in [
        "2026-11-17T14:16:00",
        "2026-11-17T14:16:00+01:00",
        "2026-13-17T14:16:00Z",
        "2026-11-17T24:16:00Z",
        "2026-11-17 14:16:00Z",
        "1969-12-31T23:59:59Z",
        "10000-01-01T00:00:00Z",
        "9223372036854775807-01-01T00:00:00Z",
        "",
    ] {
        assert_eq!(seconds_of(unread), None, "{unread:?} was read as a time");
    }
}

#[test]
fn only_a_literal_yes_in_a_fresh_record_is_a_call() {
    let heard = judge(&[answer(&[yes("skiff")])], HERE, AT + 30);
    assert_eq!(
        heard.calls,
        ["skiff"],
        "a fresh yes wasn't a call: {heard:?}"
    );
    for (reached, why) in [
        (json!({"call": false}), "a no"),
        (json!({"call": "true"}), "a string"),
        (json!({"call": 1}), "a number"),
    ] {
        let heard = judge(&[answer(&[record("skiff", NOW, true, &reached)])], HERE, AT);
        assert!(heard.calls.is_empty(), "{why} was a call: {heard:?}");
    }
    // A no is heard well, and only a no: health mends what it hears so.
    let no = judge(
        &[answer(&[record(
            "skiff",
            NOW,
            true,
            &json!({"call": false}),
        )])],
        HERE,
        AT,
    );
    assert_eq!(
        no.no_call,
        ["skiff"],
        "a fresh no wasn't heard well: {no:?}"
    );
    let untold = judge(
        &[answer(&[record("skiff", NOW, true, &json!({"call": 1}))])],
        HERE,
        AT,
    );
    assert!(
        untold.no_call.is_empty(),
        "a number was heard well: {untold:?}"
    );
}

#[test]
fn this_machines_own_record_is_passed_over() {
    let heard = judge(&[answer(&[yes(HERE)])], HERE, AT);
    assert_eq!(
        heard,
        Heard::default(),
        "its own call was heard as one elsewhere"
    );
}

#[test]
fn this_machines_own_record_is_known_by_its_name_as_written() {
    let heard = judge(&[answer(&[yes("joel's-box")])], "joel's-box", AT);
    assert_eq!(
        heard,
        Heard::default(),
        "its own record, under a name a host name can't hold, was heard as a peer's"
    );
    let heard = judge(&[answer(&[yes("-box")])], "-box", AT);
    assert_eq!(
        heard,
        Heard::default(),
        "its own record, under a name that holds to none, was heard as a peer's"
    );
    let heard = judge(&[answer(&[yes("joels-box")])], "joel's-box", AT);
    assert_eq!(
        heard,
        Heard {
            nameless_call: true,
            ..Heard::default()
        },
        "a peer whose name only holds to this machine's was taken for it, or named as it"
    );
}

#[test]
fn this_machines_own_record_is_known_by_its_host_name_up_to_the_first_dot() {
    // A node goes by its host name up to the first dot, not the last.
    for here in ["cistern.lan", "cistern.lan.example"] {
        let heard = judge(&[answer(&[yes(HERE)])], here, AT);
        assert_eq!(
            heard,
            Heard::default(),
            "its own record, its host name {here}, was heard as a peer's"
        );
    }
    // And a peer that can't be named apart from it is held to that name.
    let heard = judge(&[answer(&[yes(HERE), yes("cistern!")])], "cistern.lan", AT);
    assert_eq!(
        heard,
        Heard {
            nameless_call: true,
            ..Heard::default()
        },
        "a peer held to this machine's short name was named as it"
    );
    for written in ["cistern.lan", "cistern.lan!"] {
        let heard = judge(&[answer(&[yes(HERE), yes(written)])], "cistern.lan", AT);
        assert_eq!(
            heard,
            Heard {
                nameless_call: true,
                ..Heard::default()
            },
            "a peer written {written:?}, held to this machine's whole host name, was named"
        );
    }
    // Alone, too, written whole it is no record of this machine's own.
    let heard = judge(&[answer(&[yes("cistern.lan")])], "cistern.lan", AT);
    assert_eq!(
        heard,
        Heard {
            nameless_call: true,
            ..Heard::default()
        },
        "a lone record written as this machine's whole host name was passed over"
    );
    let heard = judge(&[answer(&[yes("cistern.lan")])], HERE, AT);
    assert_eq!(
        heard.calls,
        ["cistern.lan"],
        "a peer written as this machine with a domain was taken for it"
    );
}

#[test]
fn two_records_in_one_answer_written_as_this_machine_are_under_no_name() {
    // A node lists its own machine first and once, so two can only be from
    // a node that doesn't, two machines left at one name, either of them
    // this one: neither is passed over, in either order.
    let unseen = record(HERE, NOW, false, &json!({}));
    let no = record(HERE, NOW, true, &json!({"call": false}));
    for (records, why) in [
        ([yes(HERE), unseen.clone()], "a call then an unseen"),
        ([unseen, yes(HERE)], "an unseen then a call"),
    ] {
        let heard = judge(&[answer(&records)], HERE, AT);
        assert_eq!(
            heard,
            Heard {
                nameless_call: true,
                nameless: 1,
                here_twice: true,
                ..Heard::default()
            },
            "{why}, both written as this machine, weren't both under no name"
        );
    }
    for (records, why) in [
        ([yes(HERE), no.clone()], "a call then a no"),
        ([no.clone(), yes(HERE)], "a no then a call"),
    ] {
        let heard = judge(&[answer(&records)], HERE, AT);
        assert_eq!(
            heard,
            Heard {
                nameless_call: true,
                here_twice: true,
                ..Heard::default()
            },
            "{why}, both written as this machine, lost the call"
        );
    }
    // A stale one says nothing, but it is a second all the same, since
    // either may be this machine's, its own measure wedged; and so is one
    // whose time can't be read, counted as undated.
    let stale = record(HERE, "2026-11-17T14:00:00Z", true, &json!({"call": true}));
    let undated = record(HERE, "2099-01-01T00:00:00Z", true, &json!({}));
    let unread = record(HERE, "not a time", true, &json!({}));
    for (second, nameless, what) in [
        (stale, 0, "a stale record"),
        (undated, 1, "one dated ahead"),
        (unread, 1, "one whose time can't be read"),
    ] {
        for records in [[second.clone(), yes(HERE)], [yes(HERE), second.clone()]] {
            let heard = judge(&[answer(&records)], HERE, AT);
            assert_eq!(
                heard,
                Heard {
                    nameless_call: true,
                    nameless,
                    here_twice: true,
                    ..Heard::default()
                },
                "a call beside {what}, both written as this machine, wasn't under no name"
            );
        }
    }
    // Three are two past its own as much as two are one.
    let heard = judge(&[answer(&[no.clone(), no, yes(HERE)])], HERE, AT);
    assert_eq!(
        heard,
        Heard {
            nameless_call: true,
            here_twice: true,
            ..Heard::default()
        },
        "a call among three records written as this machine was lost"
    );
    // A lone record of its own whose time can't be read is passed over,
    // rather than counted undated and under no name, and a named peer's
    // call beside it heard.
    let unread = record(HERE, "not a time", true, &json!({"call": true}));
    let heard = judge(&[answer(&[unread, yes("skiff")])], HERE, AT);
    assert_eq!(
        heard,
        Heard {
            calls: vec!["skiff".to_owned()],
            ..Heard::default()
        },
        "a peer's call beside this machine's own undated record wasn't heard alone"
    );
    // Each realm's node lists it once, so two answers hold no peer.
    let heard = judge(&[answer(&[yes(HERE)]), answer(&[yes(HERE)])], HERE, AT);
    assert_eq!(
        heard,
        Heard::default(),
        "this machine, listed once in each of two realms, was heard as a peer"
    );
}

#[test]
fn this_machine_listed_twice_is_told_whatever_its_records_say_and_whichever_node_is_last() {
    // Two saying no call, or two gone stale, are a second all the same,
    // though nothing of theirs is counted.
    let no = record(HERE, NOW, true, &json!({"call": false}));
    let stale = record(HERE, "2026-11-17T14:00:00Z", true, &json!({"call": true}));
    for records in [[no.clone(), no], [stale.clone(), stale]] {
        assert_eq!(
            judge(&[answer(&records)], HERE, AT),
            Heard {
                here_twice: true,
                ..Heard::default()
            },
            "two records written as this machine, none a call, weren't told as it twice"
        );
    }
    // Listed twice by one node and once by the next, in either order, it is
    // still listed twice, so the last answer can't be what wins.
    let twice = answer(&[yes(HERE), yes(HERE)]);
    let once = answer(&[yes(HERE)]);
    for answers in [[twice.clone(), once.clone()], [once, twice]] {
        assert_eq!(
            judge(&answers, HERE, AT),
            Heard {
                nameless_call: true,
                here_twice: true,
                ..Heard::default()
            },
            "this machine, listed twice by one node and once by another, wasn't told as it twice"
        );
    }
}

#[test]
fn a_peer_named_as_this_machine_but_for_a_character_dropped_is_under_no_name() {
    for written in ["-cistern", "_cistern", ".cistern", "'cistern", "cis tern!"] {
        let heard = judge(&[answer(&[yes(written)])], HERE, AT);
        assert_eq!(
            heard,
            Heard {
                nameless_call: true,
                ..Heard::default()
            },
            "a peer written {written:?} on a call was taken for this machine, or named \
             as it"
        );
        let unseen = judge(
            &[answer(&[record(written, NOW, false, &json!({}))])],
            HERE,
            AT,
        );
        assert_eq!(
            unseen,
            Heard {
                nameless: 1,
                ..Heard::default()
            },
            "a peer written {written:?} declaring no call probe was passed over, or \
             named as this machine"
        );
    }
}

#[test]
fn under_a_name_that_holds_to_none_a_call_counts_and_each_silent_record_is_counted() {
    let nameless = json!({"measured_at": NOW, "declared": {"probes": {"call": {}}},
                          "reached": {"call": true}});
    let calls = [
        (yes("...--"), "dots and dashes"),
        (yes("_"), "an underscore"),
        (yes("\u{1b}\u{7}"), "no host name's letter"),
        (yes(""), "an empty name"),
        (nameless, "no name at all"),
    ];
    // Here too under a name that holds to none, or none read at all.
    for here in [HERE, "-box", ""] {
        for (said, under) in &calls {
            let heard = judge(&[answer(std::slice::from_ref(said))], here, AT);
            assert_eq!(
                heard,
                Heard {
                    nameless_call: true,
                    ..Heard::default()
                },
                "a call under {under}, heard on {here:?}, went unheard, so a switch \
                 would cut it, or was counted elsewhere too"
            );
        }
    }
    // What else is said under no name is counted, by record, there
    // being no name to count machines by, and no call said is none.
    let heard = judge(
        &[answer(&[
            record("_", NOW, false, &json!({})),
            record("-.", NOW, true, &json!({"call": false})),
            record("--", NOW, true, &json!({})),
            record("..", "2099-01-01T00:00:00Z", true, &json!({})),
        ])],
        HERE,
        AT,
    );
    assert_eq!(
        heard,
        Heard {
            nameless: 3,
            ..Heard::default()
        },
        "an unseen, untold or undated record under no name went uncounted, or a \
         no was counted"
    );
}

#[test]
fn nameless_calls_count_once_and_take_no_named_machines_place() {
    let no_name = json!({"measured_at": NOW, "declared": {"probes": {"call": {}}},
                         "reached": {"call": true}});
    let mut first = vec![yes("-a"), yes("")];
    let unseen = |n: usize| record(&format!("m{n:02}"), NOW, false, &json!({}));
    first.extend((0..MACHINES_AT_MOST).map(unseen));
    let second = [
        no_name,
        record("_", NOW, false, &json!({})),
        yes("skiff"),
        yes("..."),
    ];
    let heard = judge(&[answer(&first), answer(&second)], HERE, AT);
    assert_eq!(
        heard,
        Heard {
            calls: vec!["skiff".to_owned()],
            nameless_call: true,
            unseen: (0..MACHINES_AT_MOST).map(|n| format!("m{n:02}")).collect(),
            nameless: 1,
            ..Heard::default()
        },
        "nameless calls across two realms weren't one, or took a named machine's place"
    );
}

#[test]
fn a_probe_declared_with_no_yes_or_no_is_untold() {
    for (reached, why) in [
        (json!({}), "no reading"),
        (json!(null), "no probes reached"),
        (json!({"call": "true"}), "a string"),
    ] {
        let heard = judge(&[answer(&[record("skiff", NOW, true, &reached)])], HERE, AT);
        assert_eq!(heard.untold, ["skiff"], "{why} wasn't untold: {heard:?}");
    }
}

#[test]
fn a_machine_declaring_no_call_probe_is_unseen_rather_than_a_wait() {
    let heard = judge(
        &[answer(&[record(
            "skiff",
            NOW,
            false,
            &json!({"home": true}),
        )])],
        HERE,
        AT,
    );
    assert_eq!(
        heard,
        Heard {
            unseen: vec!["skiff".to_owned()],
            ..Heard::default()
        },
        "a machine with no call probe wasn't named unseen alone"
    );
}

#[test]
fn a_record_gone_stale_is_no_call() {
    for (measured_at, why) in [
        ("2026-11-17T14:12:59Z", "a record past three minutes old"),
        ("2026-11-17T14:00:00Z", "a record a quarter hour old"),
    ] {
        for declares_call in [true, false] {
            let heard = judge(
                &[answer(&[record(
                    "skiff",
                    measured_at,
                    declares_call,
                    &json!({"call": false}),
                )])],
                HERE,
                AT,
            );
            assert_eq!(heard, Heard::default(), "{why} counted: {heard:?}");
        }
    }
    let heard = judge(
        &[answer(&[record(
            "skiff",
            "2026-11-17T14:12:59Z",
            true,
            &json!({"call": true}),
        )])],
        HERE,
        AT,
    );
    assert_eq!(heard, Heard::default(), "a stale yes counted: {heard:?}");
    let heard = judge(
        &[answer(&[record(
            "skiff",
            "2026-11-17T14:13:00Z",
            true,
            &json!({"call": true}),
        )])],
        HERE,
        AT,
    );
    assert_eq!(heard.calls, ["skiff"], "a yes just fresh wasn't a call");
}

#[test]
fn a_record_dated_ahead_or_with_no_time_is_undated() {
    for (measured_at, why) in [
        ("2026-11-17T14:17:01Z", "a record from the future"),
        ("not a time", "a record with no time"),
        (
            "999999999999999999-11-17T14:16:00Z",
            "a record from a year past any calendar",
        ),
    ] {
        for declares_call in [true, false] {
            let heard = judge(
                &[answer(&[record(
                    "skiff",
                    measured_at,
                    declares_call,
                    &json!({"call": true}),
                )])],
                HERE,
                AT,
            );
            assert_eq!(
                heard,
                Heard {
                    undated: vec!["skiff".to_owned()],
                    ..Heard::default()
                },
                "{why} wasn't undated alone"
            );
        }
    }
    let heard = judge(
        &[answer(&[record(
            "skiff",
            "2026-11-17T14:17:00Z",
            true,
            &json!({"call": true}),
        )])],
        HERE,
        AT,
    );
    assert_eq!(heard.calls, ["skiff"], "a yes a minute ahead wasn't a call");
}

#[test]
fn a_name_keeps_only_a_host_names_letters() {
    let heard = judge(
        &[answer(&[
            record("sk\u{1b}]52;c;aGk=\u{7}iff", NOW, false, &json!({})),
            record("\u{1b}\u{7}", NOW, false, &json!({})),
            record("pu\u{202e}n\u{200b}t", NOW, false, &json!({})),
            record("<0>dinghy, skiff", NOW, false, &json!({})),
            record("v2s-gcp.node_1", NOW, false, &json!({})),
            record("sk\u{456}ff\u{5d0}\u{ff11}", NOW, false, &json!({})),
            record("...--", NOW, false, &json!({})),
            record("-.yawl", NOW, false, &json!({})),
            record("_ketch", NOW, false, &json!({})),
        ])],
        HERE,
        AT,
    );
    assert_eq!(
        heard.unseen,
        [
            "0dinghyskiff",
            "punt",
            "sk52caGkiff",
            "skff",
            "v2s-gcp.node_1"
        ],
        "a name kept what a host name holds none of, lost what it holds, \
         or one not opening with a letter or digit was named"
    );
    assert_eq!(
        heard.nameless, 4,
        "a record whose name holds to none went uncounted"
    );
}

#[test]
fn a_long_name_is_cut_at_a_host_names_most() {
    let long = "s".repeat(10_000);
    let heard = judge(
        &[answer(&[record(&long, NOW, false, &json!({}))])],
        HERE,
        AT,
    );
    assert_eq!(
        heard.unseen,
        ["s".repeat(64)],
        "a name wasn't cut at 64 characters"
    );
}

#[test]
fn records_past_the_most_machines_go_unnamed_but_a_call_among_them_counts() {
    let mut records: Vec<Value> = (0..100)
        .map(|n| record(&format!("m{n:03}"), NOW, false, &json!({})))
        .collect();
    records.push(record("skiff", NOW, true, &json!({"call": true})));
    let heard = judge(&[answer(&records)], HERE, AT);
    assert_eq!(heard.calls, ["skiff"], "a call past the most went unheard");
    assert_eq!(
        heard.unseen.len(),
        MACHINES_AT_MOST,
        "more machines were named than the most"
    );
    assert_eq!(
        heard.unnamed,
        100 - MACHINES_AT_MOST,
        "the records passed over weren't counted"
    );
}

#[test]
fn a_machine_named_before_the_most_keeps_its_strongest_record_after() {
    let first: Vec<Value> = (0..MACHINES_AT_MOST)
        .map(|n| record(&format!("m{n:03}"), NOW, false, &json!({})))
        .collect();
    let later = answer(&[
        record("m000", NOW, true, &json!({})),
        record("quiet", NOW, true, &json!({"call": false})),
    ]);
    let heard = judge(&[answer(&first), later], HERE, AT);
    assert_eq!(
        heard.untold,
        ["m000"],
        "a machine already named lost its later realm's stronger record"
    );
    assert_eq!(
        heard.unnamed, 0,
        "a machine past the most on no call was counted as unnamed"
    );
}

#[test]
fn a_machine_past_the_most_counts_once_by_its_strongest_record() {
    let first: Vec<Value> = (0..MACHINES_AT_MOST)
        .map(|n| record(&format!("m{n:03}"), NOW, false, &json!({})))
        .collect();
    let work = answer(&[
        record("over", NOW, false, &json!({})),
        record("both", NOW, false, &json!({})),
        record("late", NOW, true, &json!({})),
    ]);
    let home = answer(&[
        record("over", NOW, false, &json!({})),
        record("both", NOW, true, &json!({"call": false})),
        record("late", NOW, true, &json!({"call": true})),
    ]);
    let heard = judge(&[answer(&first), work, home], HERE, AT);
    assert_eq!(heard.calls, ["late"], "a call past the most went unheard");
    assert_eq!(
        heard.unnamed, 1,
        "a machine past the most was counted by each record, not once by its strongest"
    );
}

#[test]
fn a_machine_in_two_realms_is_named_once_by_its_strongest_record() {
    let personal = answer(&[record("skiff", NOW, false, &json!({}))]);
    let work = answer(&[record("skiff", NOW, true, &json!({"call": true}))]);
    let heard = judge(&[personal, work], HERE, AT);
    assert_eq!(
        heard,
        Heard {
            calls: vec!["skiff".to_owned()],
            ..Heard::default()
        },
        "a call in one realm didn't win over unseen in the other"
    );
    let heard = judge(
        &[
            answer(&[record("skiff", NOW, true, &json!({}))]),
            answer(&[record("skiff", NOW, true, &json!({"call": false}))]),
        ],
        HERE,
        AT,
    );
    assert_eq!(
        heard,
        Heard {
            no_call: vec!["skiff".to_owned()],
            ..Heard::default()
        },
        "a fresh no didn't win over untold"
    );
    // The stronger first, so the last record can't be what wins.
    let heard = judge(
        &[
            answer(&[record("skiff", NOW, true, &json!({"call": true}))]),
            answer(&[record("skiff", NOW, false, &json!({}))]),
        ],
        HERE,
        AT,
    );
    assert_eq!(heard.calls, ["skiff"], "a later realm's weaker record won");
    let first: Vec<Value> = (0..MACHINES_AT_MOST)
        .map(|n| record(&format!("m{n:03}"), NOW, false, &json!({})))
        .collect();
    let heard = judge(
        &[
            answer(&first),
            answer(&[record("over", NOW, true, &json!({"call": false}))]),
            answer(&[record("over", NOW, false, &json!({}))]),
        ],
        HERE,
        AT,
    );
    assert_eq!(
        heard.unnamed, 0,
        "past the most, a later realm's weaker record won"
    );
}

#[test]
fn an_answer_that_isnt_a_list_of_machines_says_nothing() {
    let heard = judge(
        &[json!({"Err": "no such realm"}), json!("Machines")],
        HERE,
        AT,
    );
    assert_eq!(heard, Heard::default());
}
