//! The tests of a switch silent at home: since when its reader says, and
//! what net names worth a look once it has been for an hour, only on the
//! reader's own fresh word, and where eero lists it when it's taken
//! another address.

use serde_json::json;

use super::*;
use crate::model::{Source, carry_over};
use crate::sources::switch::{SCHEMA, read};

/// The hardware address the reader keeps as the switch's, and the address
/// it reads.
const KEPT: &str = "02:00:00:00:00:30";
const READS: &str = "10.0.0.30";

/// When each test's round is read.
const NOW: u64 = 1_794_700_000;

/// What the reader says where the switch's pages don't answer.
const SILENCE: &str = "its System Info page didn't answer: the connection failed";

/// The reader's report, read this minute, of a switch whose pages it has
/// heard unanswered since `since`, keeping `hardware`.
fn silent(since: u64, hardware: Option<&str>) -> Report {
    Report {
        schema: SCHEMA.into(),
        read_at: NOW,
        state: SourceState::Unreachable,
        reason: Some(SILENCE.into()),
        status: None,
        answered_at: None,
        since: Some(since),
        silent_for: Some(NOW.saturating_sub(since)),
        hardware: hardware.map(str::to_owned),
        address: Some(READS.into()),
    }
}

/// A box eero lists with the hardware address `mac` at `addresses`.
fn listed(mac: &str, addresses: &[&str]) -> Device {
    serde_json::from_value(json!({
        "id": format!("mac:{mac}"),
        "name": "TP-Link",
        "roles": [],
        "source": "eero",
        "macs": [mac],
        "addresses": addresses,
        "ports": [],
        "radios": [],
    }))
    .expect("a device")
}

#[test]
fn a_report_says_since_when_the_switch_is_silent_and_when_it_last_answered() {
    let report = Report {
        answered_at: Some(NOW - 7_200),
        ..silent(NOW - 7_140, Some(KEPT))
    };
    let (source, _) = read(Ok(report), NOW + 5, Some(5));
    assert_eq!(
        (source.since, source.read_at),
        (Some(NOW - 7_140), Some(NOW - 7_200)),
        "the source didn't take its silence from the reader's report"
    );
}

#[test]
fn net_keeps_its_own_later_last_answer_over_an_older_one_the_reader_kept() {
    let report = Report {
        answered_at: Some(NOW - 7_200),
        ..silent(NOW - 60, None)
    };
    let (mut source, _) = read(Ok(report), NOW, Some(5));
    let before = Source {
        read_at: Some(NOW - 120),
        ..source.clone()
    };
    carry_over(
        std::slice::from_mut(&mut source),
        &mut vec![(NOW - 60, before)],
        NOW,
    );
    assert_eq!(
        source.read_at,
        Some(NOW - 120),
        "a last answer the reader kept from before its restart beat net's later one"
    );
}

#[test]
fn no_last_answer_ahead_of_the_clock_is_taken_and_an_answer_says_its_own() {
    let ahead = Report {
        answered_at: Some(NOW + 600),
        ..silent(NOW + 60, None)
    };
    let (silent_now, _) = read(Ok(ahead), NOW, Some(5));
    assert_eq!(
        (silent_now.read_at, silent_now.since),
        (None, Some(NOW)),
        "a report dated ahead of the clock was taken as it said"
    );
    let later = Source {
        read_at: Some(NOW + 600),
        ..silent_now.clone()
    };
    for state in [SourceState::Answering, SourceState::Unreachable] {
        let mut source = Source {
            state,
            read_at: (state == SourceState::Answering).then_some(NOW),
            since: None,
            ..silent_now.clone()
        };
        carry_over(
            std::slice::from_mut(&mut source),
            &mut vec![(NOW - 60, later.clone())],
            NOW,
        );
        assert_eq!(
            source.read_at,
            (state == SourceState::Answering).then_some(NOW),
            "a source {state:?} took a last answer dated ahead of the clock"
        );
    }
    let mut answering = Source {
        state: SourceState::Answering,
        read_at: Some(NOW - 30),
        since: None,
        ..silent_now.clone()
    };
    let kept = Source {
        read_at: Some(NOW - 10),
        ..later
    };
    carry_over(
        std::slice::from_mut(&mut answering),
        &mut vec![(NOW - 60, kept)],
        NOW,
    );
    assert_eq!(
        answering.read_at,
        Some(NOW - 30),
        "an answer with its own reading took a later one kept before it"
    );
}

#[test]
fn a_switch_silent_an_hour_at_home_is_worth_a_look_with_its_cure() {
    let report = silent(NOW - 2 * SILENT_FOR, None);
    assert_eq!(
        unanswered(Some(&report), true, &[], NOW + 60),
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
    // The hour is the rounds heard, so a silence dated anew from ahead of
    // the clock, as one stepped back leaves it, is still said by its count.
    let stepped = Report {
        since: Some(NOW + 60),
        ..report
    };
    assert!(
        unanswered(Some(&stepped), true, &[], NOW + 60).is_some(),
        "an hour heard went unsaid for a silence dated from ahead of the clock"
    );
}

#[test]
fn no_switch_is_worth_a_look_but_on_its_readers_fresh_word_of_an_hour_at_home() {
    let hours = NOW - 2 * SILENT_FOR;
    let changed = |change: fn(&mut Report)| {
        let mut said = silent(hours, None);
        change(&mut said);
        said
    };
    for (case, report, home, now) in [
        (
            "short of an hour",
            silent(NOW - SILENT_FOR + 1, None),
            true,
            NOW,
        ),
        (
            "away, the modem silent too",
            silent(hours, None),
            false,
            NOW,
        ),
        (
            "signed out, which wants a password",
            changed(|said| said.state = SourceState::SignedOut),
            true,
            NOW,
        ),
        (
            "with a stranger at its address",
            changed(|said| said.reason = Some("its address answers from another".into())),
            true,
            NOW,
        ),
        (
            "reported before a lid shut away",
            silent(hours, None),
            true,
            NOW + FRESH + 1,
        ),
        (
            "begun hours back but heard for less than an hour of it",
            changed(|said| said.silent_for = Some(SILENT_FOR - 60)),
            true,
            NOW,
        ),
        (
            "reported ahead of the clock",
            silent(hours, None),
            true,
            NOW - 1,
        ),
        (
            "from a reader that counts no silence",
            changed(|said| said.silent_for = None),
            true,
            NOW,
        ),
    ] {
        assert_eq!(
            unanswered(Some(&report), home, &[], now),
            None,
            "a switch {case} was named worth a look"
        );
    }
    assert_eq!(
        unanswered(None, true, &[], NOW),
        None,
        "a switch with no report net took was named worth a look"
    );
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

#[test]
fn a_switch_eero_lists_elsewhere_is_said_there_rather_than_mended_at_its_plug() {
    let devices = [
        listed("02:00:00:00:00:21", &["10.0.0.1"]),
        listed(KEPT, &["fe80::30", "10.0.0.31"]),
    ];
    let report = silent(NOW - 2 * SILENT_FOR, Some(KEPT));
    assert_eq!(
        unanswered(Some(&report), true, &devices, NOW).map(|concern| concern.says),
        Some(
            "The switch hasn't answered for 2 h; eero lists its hardware address at 10.0.0.31, \
             not at 10.0.0.30, the one its reader is set to read, though any box may claim it."
                .into()
        ),
        "a moved switch was said as one its plug mends"
    );
}

#[test]
fn no_switch_is_said_moved_where_eero_lists_it_where_its_reader_reads_or_nowhere() {
    for (case, hardware, devices) in [
        (
            "at the reader's address",
            Some(KEPT),
            vec![listed(KEPT, &[READS])],
        ),
        (
            "unlisted",
            Some(KEPT),
            vec![listed("02:00:00:00:00:21", &["10.0.0.31"])],
        ),
        (
            "listed with no address",
            Some(KEPT),
            vec![listed(KEPT, &[])],
        ),
        (
            "listed at no IPv4 address",
            Some(KEPT),
            vec![listed(KEPT, &["fe80::30"])],
        ),
        ("with no box kept", None, vec![listed(KEPT, &["10.0.0.31"])]),
    ] {
        assert_eq!(
            moved(&silent(NOW - 2 * SILENT_FOR, hardware), &devices),
            None,
            "a switch {case} was said moved"
        );
    }
}

#[test]
fn only_a_reason_saying_its_pages_didnt_answer_is_quiet() {
    let with = |state, reason: &str| Report {
        state,
        reason: Some(reason.into()),
        ..silent(NOW, None)
    };
    assert!(
        quiet(&with(SourceState::Unreachable, SILENCE)),
        "a page unanswered wasn't quiet"
    );
    assert!(
        quiet(&with(
            SourceState::Unreachable,
            "its sign-in didn't answer: it timed out"
        )),
        "a sign-in unanswered wasn't quiet"
    );
    for (case, report) in [
        ("signed out", with(SourceState::SignedOut, SILENCE)),
        (
            "a password held back",
            with(
                SourceState::Unreachable,
                "no hardware address is listed for its address",
            ),
        ),
    ] {
        assert!(!quiet(&report), "a switch {case} was said quiet");
    }
}
