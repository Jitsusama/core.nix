//! What a reading says, where an axis stands and what the pages of
//! `cadence axes` print.

use super::readings::Sources;
use super::*;
use terminal_kit::ink::Ink;

#[test]
fn figures_are_said_plainly() {
    assert_eq!(shown(7293.0, "$"), "$7,293");
    assert_eq!(shown(1_234_567.0, ""), "1,234,567");
    assert_eq!(shown(0.9, " min"), "0.9 min");
    assert_eq!(shown(56.4, "%"), "56%");
    assert_eq!(shown(3.0, ""), "3");
    let unread = Reading::new("turns making one tool call {}", None, "%", "QCXZEB");
    assert_eq!(unread.words(), "turns making one tool call: no reading yet");
}

#[test]
fn a_reading_says_what_it_is_and_where_from_naming_no_session() {
    let axes = read(&Sources::default());
    let readings: Vec<&Reading> = axes.iter().flat_map(|a| &a.readings).collect();
    let owners: std::collections::BTreeSet<&str> = readings
        .iter()
        .map(|r| r.owner)
        .filter(|o| !o.is_empty())
        .collect();
    let named: Vec<String> = readings
        .iter()
        .flat_map(|r| {
            owners
                .iter()
                .filter(|o| r.says.contains(*o) || r.from.contains(*o))
                .map(|o| format!("{} names {o}", r.says))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(
        named.is_empty(),
        "a session's address is in Joel's words, where the owner's title belongs: {named:?}"
    );
}

#[test]
fn a_count_of_one_says_its_thing_once() {
    let said = |says, n: f64| Reading::new(says, Some(n), "", "WCJQSG").words();
    assert_eq!(
        said("{} hyphae worked on with no live plan", 1.0),
        "1 hypha worked on with no live plan"
    );
    assert_eq!(said("{} hyphae at driving", 1.0), "1 hypha at driving");
    assert_eq!(said("{} crashes over the day", 1.0), "1 crash over the day");
    assert_eq!(
        said("{} core changes reached you", 1.0),
        "1 core change reached you"
    );
    assert_eq!(
        said("{} machine-wide out-of-memory kills", 1.0),
        "1 machine-wide out-of-memory kill"
    );
    assert_eq!(said("{} a day", 1.0), "1 a day");
    assert_eq!(
        said("{} crashes over the day", 2.0),
        "2 crashes over the day"
    );
    let share = Reading::new("{} of notices cleared", Some(1.0), "%", "2RCBOJ");
    assert_eq!(share.words(), "1% of notices cleared");
}

#[test]
fn a_figure_just_past_its_bar_is_said_finely_enough_to_show_it() {
    let said = |now: f64, bar| {
        Reading::new("merge to on {}", Some(now), " min", "80ECO2")
            .bar(bar)
            .words()
    };
    assert_eq!(
        said(18.1, Bar::AtMost(18.0)),
        "merge to on 18.1 min, at most 18 min"
    );
    assert_eq!(
        said(17.96, Bar::AtLeast(18.0)),
        "merge to on 17.96 min, at least 18 min"
    );
    assert_eq!(
        said(18.0, Bar::AtMost(18.0)),
        "merge to on 18 min, at most 18 min"
    );
    assert_eq!(
        said(26.6, Bar::AtMost(18.0)),
        "merge to on 27 min, at most 18 min"
    );
}

/// On 13 December the Spec page said «time lost to pi in the day's
/// worst moments 0.0 min, at most 0 min» and marked it out: under
/// three seconds lost, said to one place, read as none lost.
#[test]
fn a_figure_past_a_whole_bar_never_reads_as_that_bar() {
    let lost = |now: f64| {
        Reading::new(
            "time lost to pi in the day's worst moments {}",
            Some(now),
            " min",
            "85PKB2",
        )
        .bar(Bar::AtMost(0.0))
    };
    assert!(lost(0.04).out(), "a little lost wasn't read as out of spec");
    for (now, said) in [
        (0.04, "0.04 min"),
        (0.004, "0.004 min"),
        (0.000_04, "0.00004 min"),
        (0.0, "0 min"),
        (0.06, "0.1 min"),
        (1.3, "1.3 min"),
    ] {
        assert_eq!(
            lost(now).words(),
            format!("time lost to pi in the day's worst moments {said}, at most 0 min"),
            "{now} minutes lost was said as its bar, or not as plainly as it can be"
        );
    }
}

#[test]
fn an_axis_is_found_by_the_start_of_its_name() {
    let axes = read(&Sources::default());
    let found = |asked: &str| find(&axes, asked).map(|a| a.name);
    assert_eq!(found("time"), Some("time to done"));
    assert_eq!(found("Scale"), Some("scale"));
    assert_eq!(found(""), None);
    assert_eq!(found("nope"), None);
}

/// A reading of his that nothing counts yet.
fn nothing_counts(says: &'static str) -> Reading {
    Reading::new(says, None, "", crate::KEEPER)
        .bar(Bar::AtMost(0.0))
        .uncounted("nothing counts this yet")
        .his()
}

fn axes() -> Vec<Axis> {
    vec![
        Axis {
            name: "scale",
            findings: vec![open::Open {
                late: true,
                said: "ghosts rose · 85PKB2 · found 2026-11-11 · its owner not on it".into(),
            }],
            readings: vec![
                Reading::new("{} pi windows", Some(85.0), "", "OSPHT4")
                    .bar(Bar::AtMost(12.0))
                    .from("niri's windows")
                    .his(),
                Reading::new("{} ghosts", Some(3.0), "", "85PKB2").bar(Bar::AtMost(0.0)),
            ],
        },
        Axis {
            name: "time to done",
            findings: Vec::new(),
            readings: vec![
                Reading::new("VM wait {}", Some(0.4), " min", "5FWIUS")
                    .bar(Bar::AtMost(2.0))
                    .detail(Some("71 runs".into())),
            ],
        },
        Axis {
            name: "security",
            findings: Vec::new(),
            readings: vec![Reading::new("{} musts not on it", None, "", "ISXEG8")],
        },
        Axis {
            name: "polish",
            findings: Vec::new(),
            readings: vec![
                Reading::new("{} slow keys", Some(0.0), "", "Y2YBTS")
                    .bar(Bar::AtMost(0.0))
                    .his(),
            ],
        },
        Axis {
            name: "stress",
            findings: Vec::new(),
            readings: vec![
                Reading::new("{} asks waiting", Some(0.0), "", "WCJQSG")
                    .bar(Bar::AtMost(0.0))
                    .his(),
                Reading::new("{} complaints", None, "%", crate::KEEPER).his(),
                nothing_counts("{} nights cut short"),
            ],
        },
        Axis {
            name: "resources",
            findings: Vec::new(),
            readings: vec![
                Reading::new("{} a day", Some(9000.0), "$", "QCXZEB")
                    .bar(Bar::AtMost(1.0))
                    .detail(Some("yesterday $9,000".into()))
                    .held("its sources disagree"),
            ],
        },
        Axis {
            name: "quality",
            findings: Vec::new(),
            readings: vec![
                Reading::new("{} rough edges", Some(0.0), "", "Y2YBTS")
                    .bar(Bar::AtMost(1.0))
                    .his(),
                nothing_counts("{} surfaces that failed the design's checks"),
                nothing_counts("{} words out of place"),
            ],
        },
    ]
}

// The page's lines and its tally. An axis whose every reading that can
// be counted is his and in spec, beside readings nothing counts yet,
// is marked and says how many aren't counted: it is neither in spec
// nor read on a stand-in, and the tally says it apart. One of his
// unread beside such a reading is counted alone among those not read
// from his side, since one nothing counts was never to be read.
#[test]
fn the_page_marks_each_axis_out_and_names_its_owner() {
    let page = page(&axes(), "Wednesday 11 November · read 19:45", &Pen::plain());
    assert_eq!(
        page,
        "axes · Wednesday 11 November · read 19:45

✕ scale         85 pi windows, at most 12 · OSPHT4 · 1 more out · 1 finding open
◇ time to done  VM wait 0.4 min, at most 2 min · read on a stand-in
◇ security      no reading yet · ISXEG8
  polish        0 slow keys, at most 0
◇ stress        0 asks waiting, at most 0 · 1 more not read from your side
◇ resources     not agreed yet · QCXZEB
◇ quality       0 rough edges, at most 1 · 2 not counted yet

1 of 7 out of spec · 1 in spec · 2 read on a stand-in · 1 counted in part · 2 not read yet · cadence axes <axis> steps into one
"
    );
}

// Where an axis stands by its readings: one nothing counts yet never
// leaves it in spec, and says it counted in part only where every
// reading that can be counted is his and in spec. Beside a stand-in,
// or one of his unread, the axis is read on a stand-in as before; with
// one out it is out; and with nothing else read it is unread.
#[test]
fn an_axis_is_counted_in_part_only_where_all_that_can_be_counted_is_in_spec() {
    let his = |now: Option<f64>| {
        Reading::new("{} rough edges", now, "", "Y2YBTS")
            .bar(Bar::AtMost(1.0))
            .his()
    };
    let ours = Reading::new("{} ghosts", Some(0.0), "", "85PKB2").bar(Bar::AtMost(0.0));
    let stands = |readings: Vec<Reading>| {
        let axis = Axis {
            name: "quality",
            findings: Vec::new(),
            readings,
        };
        (axis.standing(), axis.uncounted())
    };
    let uncounted = || nothing_counts("{} surfaces");
    assert_eq!(
        [
            stands(vec![his(Some(0.0)), uncounted()]),
            stands(vec![his(Some(0.0))]),
            stands(vec![ours, uncounted()]),
            stands(vec![his(Some(0.0)), his(None), uncounted()]),
            stands(vec![his(Some(2.0)), uncounted()]),
            stands(vec![uncounted(), uncounted()]),
        ],
        [
            (Standing::Uncounted, 1),
            (Standing::InSpec, 0),
            (Standing::StandIn, 1),
            (Standing::StandIn, 1),
            (Standing::Out, 1),
            (Standing::Unread, 2),
        ],
        "an axis holding a reading nothing counts yet didn't stand where its other \
         readings put it"
    );
}

#[test]
fn an_axis_page_says_every_reading_and_where_it_comes_from() {
    let axes = axes();
    assert_eq!(
        axis_page(&axes[0], "read 19:45", &Pen::plain()),
        "scale · read 19:45

✕ 85 pi windows, at most 12 · OSPHT4
    from niri's windows
✕ 3 ghosts, at most 0 · 85PKB2
    a stand-in, read from our side rather than yours

found worse and not yet fixed
✕ ghosts rose · 85PKB2 · found 2026-11-11 · its owner not on it
"
    );
    assert_eq!(
        axis_page(&axes[5], "read 19:45", &Pen::plain()),
        "resources · read 19:45

◇ a day: not agreed yet · QCXZEB
    its sources disagree
",
        "a held figure showed on its axis's page"
    );
    assert_eq!(
        axis_page(&axes[2], "read 19:45", &Pen::plain()),
        "security · read 19:45

◇ musts not on it: no reading yet · ISXEG8
"
    );
}

#[test]
fn the_failed_mark_takes_the_slot_holding_the_alert_colour() {
    // The one theme cadence's tests name colours in, kept in a file of
    // its own since its colours are what's tested, not a look.
    let theme: serde_json::Value =
        serde_json::from_str(include_str!("../../tests/theme.json")).expect("the test theme reads");
    let axes = axes();
    let inked = axis_page(
        &axes[0],
        "read 19:45",
        &Pen::new(Ink::sixteen(), Some(&theme)),
    );
    // Its alert is nearest bright red's pigment, not red's slot.
    assert!(
        inked.starts_with("scale · read 19:45\n\n\u{1b}[91mx\u{1b}[0m 85 pi windows"),
        "the failed mark isn't the theme's, in its alert's slot:\n{inked:?}"
    );
    let plain = axis_page(
        &axes[0],
        "read 19:45",
        &Pen::new(Ink::plain(), Some(&theme)),
    );
    assert!(
        plain.contains("\nx 85 pi windows"),
        "a pipe's failed mark is inked:\n{plain:?}"
    );
}
