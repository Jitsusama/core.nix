//! The tests of a switch silent at home: since when its reader says, and
//! what net names worth a look once it has been for an hour.

use super::*;

/// When each test's round is read.
const NOW: u64 = 1_794_700_000;

fn source(name: &str, state: SourceState, since: Option<u64>) -> Source {
    Source {
        name: name.into(),
        what: String::new(),
        state,
        read_at: None,
        since,
        reason: None,
        carrying: false,
    }
}

/// The modem answering, so at home, and the switch `state` since `since`.
fn home(state: SourceState, since: u64) -> Vec<Source> {
    vec![
        source(modem::ID, SourceState::Answering, None),
        source(NAME, state, Some(since)),
    ]
}

#[test]
fn a_report_says_since_when_the_switch_is_silent_and_when_it_last_answered() {
    let report = Report {
        schema: SCHEMA.into(),
        read_at: NOW,
        state: SourceState::Unreachable,
        reason: Some("its System Info page didn't answer".into()),
        status: None,
        answered_at: Some(NOW - 7_200),
        since: Some(NOW - 7_140),
    };
    let (source, _) = read(Ok(report), NOW + 5, Some(5));
    assert_eq!(
        (source.since, source.read_at),
        (Some(NOW - 7_140), Some(NOW - 7_200)),
        "the source didn't take its silence from the reader's report"
    );
}

#[test]
fn a_switch_silent_an_hour_at_home_is_worth_a_look_with_its_cure() {
    let silent = unanswered(&home(SourceState::Unreachable, NOW - 2 * SILENT_FOR), NOW);
    assert_eq!(
        silent,
        Some(Concern {
            kind: ConcernKind::Unanswered,
            device: NAME.into(),
            on: None,
            other: None,
            says: "The switch hasn't answered for 2 h; its pages can stop while it still \
                   switches, and turning it off and on at its plug mends that."
                .into(),
        }),
        "a switch silent two hours at home wasn't said as it should be"
    );
}

#[test]
fn no_switch_is_worth_a_look_short_of_an_hour_away_or_signed_out() {
    let short = home(SourceState::Unreachable, NOW - SILENT_FOR + 1);
    let mut away = home(SourceState::Unreachable, NOW - 2 * SILENT_FOR);
    away[0].state = SourceState::Unreachable;
    let signed_out = home(SourceState::SignedOut, NOW - 2 * SILENT_FOR);
    for (case, sources) in [
        ("short of an hour", short),
        ("away, the modem silent too", away),
        ("signed out, which wants a password", signed_out),
    ] {
        assert_eq!(
            unanswered(&sources, NOW),
            None,
            "a switch {case} was named worth a look"
        );
    }
}

#[test]
fn a_silent_switch_comes_after_the_line_and_before_a_slow_cable() {
    use ConcernKind::{Fills, Lost, Slow, Unanswered};
    let concern = |kind| Concern {
        kind,
        device: String::new(),
        on: None,
        other: None,
        says: String::new(),
    };
    let kinds: Vec<ConcernKind> = crate::model::worst_first(vec![
        concern(Slow),
        concern(Unanswered),
        concern(Fills),
        concern(Lost),
    ])
    .into_iter()
    .map(|concern| concern.kind)
    .collect();
    assert_eq!(
        kinds,
        vec![Lost, Fills, Unanswered, Slow],
        "a silent switch stood out of its reach's place"
    );
}
