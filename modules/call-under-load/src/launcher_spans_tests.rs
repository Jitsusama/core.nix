//! The tests of the spans beside the test call, kept apart from the
//! journal reader's own: they change with how the call's openings are
//! set against the span before, not with what the launcher writes.

use super::*;

/// Openings at `at` s, each taking its ms.
fn opened(at: &[f64], ms: f64) -> Vec<(f64, f64)> {
    at.iter().map(|at| (*at, ms)).collect()
}

#[test]
fn a_journal_not_read_whole_can_t_tell_but_keeps_its_spans() {
    // Three openings a side, the call's four times slower: worse,
    // when the journal was read whole.
    let mut opens = opened(&[910.0, 930.0, 950.0], 10.0);
    opens.extend(opened(&[1010.0, 1030.0, 1050.0], 40.0));
    let whole = Read {
        opens,
        ..Read::default()
    };
    let kept = written(&whole, 1000, 1100);
    assert_eq!(kept["worse"], json!(true), "{kept}");
    assert!(
        kept.get("unread").is_none(),
        "a whole read says nothing: {kept}"
    );
    let part = Read {
        unread: Some("journalctl ended with code 2".to_string()),
        ..whole
    };
    let kept = written(&part, 1000, 1100);
    assert_eq!(
        kept["worse"],
        Value::Null,
        "part of an hour can't tell: {kept}"
    );
    assert_eq!(kept["unread"], json!("journalctl ended with code 2"));
    assert_eq!(
        (
            kept["before"]["opens"].clone(),
            kept["during"]["opens"].clone()
        ),
        (json!(3), json!(3)),
        "the spans read are kept beside why: {kept}"
    );
}

#[test]
fn an_even_span_s_median_is_its_middle_two_s_mean() {
    let mut split = opened(&[910.0, 930.0, 950.0], 30.0);
    split.extend([
        (1010.0, 20.0),
        (1020.0, 20.0),
        (1030.0, 200.0),
        (1040.0, 200.0),
    ]);
    let seen = beside(&split, 1000, 1100);
    assert_eq!(seen.during.p50, Some(110.0));
    assert_eq!(
        seen.worse,
        Some(true),
        "half the call's openings ten times slower is worse"
    );
    assert_eq!(median(&[]), None);
    assert_eq!(median(&[3.0, 1.0, 2.0]), Some(2.0));
}

#[test]
fn the_call_s_span_is_set_against_the_same_span_before_it() {
    // The call ran from 1000 to 1100, so the span before is 900 to 1000.
    let opens = [
        (850.0, 900.0),
        (900.0, 20.0),
        (950.0, 25.0),
        (999.0, 30.0),
        (1000.0, 40.0),
        (1050.0, 42.0),
        (1100.0, 46.0),
        (1101.0, 900.0),
    ];
    let seen = beside(&opens, 1000, 1100);
    assert_eq!(
        seen.before,
        Span {
            opens: 3,
            p50: Some(25.0),
            p99: Some(30.0)
        }
    );
    assert_eq!(
        seen.during,
        Span {
            opens: 3,
            p50: Some(42.0),
            p99: Some(46.0)
        }
    );
    assert_eq!(
        seen.worse,
        Some(true),
        "a median of 42 ms against 25 before is past 1.5 times"
    );
    let mut even = opened(&[910.0, 930.0, 950.0], 30.0);
    even.extend(opened(&[1010.0, 1030.0, 1050.0], 45.0));
    assert_eq!(
        beside(&even, 1000, 1100).worse,
        Some(false),
        "45 ms against 30 ms is exactly 1.5 times, not past it"
    );
}

#[test]
fn one_slow_opening_on_either_side_doesn_t_decide_it() {
    let mut cold = opened(&[910.0, 930.0, 950.0], 30.0);
    cold.extend([(1010.0, 20.0), (1030.0, 20.0), (1050.0, 400.0)]);
    let seen = beside(&cold, 1000, 1100);
    assert_eq!(seen.during.p99, Some(400.0), "the slow opening still shows");
    assert_eq!(
        seen.worse,
        Some(false),
        "one cold opening during isn't the call"
    );
    let mut slowed = vec![(910.0, 30.0), (930.0, 30.0), (950.0, 400.0)];
    slowed.extend([(1010.0, 200.0), (1030.0, 210.0), (1050.0, 220.0)]);
    assert_eq!(
        beside(&slowed, 1000, 1100).worse,
        Some(true),
        "one slow opening before doesn't hide a call that slowed every one"
    );
}

#[test]
fn too_few_openings_on_either_side_can_t_be_told() {
    let full = opened(&[910.0, 930.0, 950.0], 30.0);
    let thin = opened(&[1010.0, 1050.0], 400.0);
    let short_during: Vec<_> = full.iter().chain(&thin).copied().collect();
    assert_eq!(
        beside(&short_during, 1000, 1100).worse,
        None,
        "two openings during, however slow, can't be told"
    );
    let thin_before = opened(&[910.0, 950.0], 30.0);
    let full_during = opened(&[1010.0, 1030.0, 1050.0], 400.0);
    let short_before: Vec<_> = thin_before.iter().chain(&full_during).copied().collect();
    assert_eq!(
        beside(&short_before, 1000, 1100).worse,
        None,
        "two openings before can't be told"
    );
    let none = beside(&[], 1000, 1100);
    assert_eq!(
        none.during,
        Span {
            opens: 0,
            p50: None,
            p99: None
        }
    );
    assert_eq!(none.worse, None, "no openings at all can't be told");
    let backwards = beside(&[(950.0, 30.0), (1050.0, 30.0)], 1100, 1000);
    assert_eq!(
        (
            backwards.before.opens,
            backwards.during.opens,
            backwards.worse
        ),
        (0, 0, None),
        "ends the wrong way round read as can't tell"
    );
}

#[test]
fn the_run_carries_the_spans_in_the_shape_its_readers_take() {
    let seen = beside(&[(950.0, 30.0)], 1000, 1100);
    assert_eq!(
        serde_json::to_value(&seen).unwrap(),
        json!({
            "before": {"opens": 1, "p50": 30.0, "p99": 30.0},
            "during": {"opens": 0, "p50": null, "p99": null},
            "worse": null,
        })
    );
}
