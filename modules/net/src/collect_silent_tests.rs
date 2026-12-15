//! The tests of a switch said silent as net's daemon collects a minute:
//! only on its reader's own fresh word, in a report net takes, never for
//! a reader stopped, absent or left over from a lid shut away.

use super::tests::{NOW, contract};
use super::*;
use crate::model::ConcernKind;

/// What `record` says of a silent switch, if anything.
fn silent(record: Network) -> Option<String> {
    (record.concerns.into_iter())
        .find(|concern| concern.kind == ConcernKind::Unanswered)
        .map(|concern| concern.says)
}

/// The contract with its reader's report, `age` seconds standing, saying
/// the switch's pages haven't answered for an hour, keeping the box eero
/// lists as its gateway at 10.0.0.1.
fn reported(age: u64) -> Said {
    let mut said = contract();
    if let Ok(report) = &mut said.switch {
        (report.state, report.status) = (SourceState::Unreachable, None);
        report.reason = Some("its System Info page didn't answer: it timed out".into());
        report.since = Some(NOW - switch::SILENT_FOR);
        report.silent_for = Some(switch::SILENT_FOR);
        report.hardware = Some("02:00:00:00:00:21".into());
    }
    said.switch_age = Some(age);
    said
}

#[test]
fn a_switch_its_reader_says_silent_an_hour_at_home_is_said_where_eero_lists_it() {
    let said = silent(network(reported(3), NOW));
    assert!(
        said.as_deref()
            .is_some_and(|says| says.contains("at 10.0.0.1, not at 10.0.0.30")),
        "the switch silent an hour, which eero lists elsewhere, was said as {said:?}"
    );
}

#[test]
fn a_reader_stopped_away_or_a_report_left_from_before_a_lid_shut_says_no_silence() {
    let mut away = reported(3);
    away.modem = Err("its System Info page didn't answer: it timed out".into());
    let mut other = reported(3);
    if let Ok(report) = &mut other.switch {
        report.schema = "net.switch/0".into();
    }
    for (case, said, now) in [
        ("stopped", reported(switch::SILENT_FOR), NOW),
        ("left from before a lid shut away", reported(3), NOW + 600),
        ("away, with no modem answering", away, NOW),
        ("of another schema", other, NOW),
    ] {
        assert_eq!(
            silent(network(said, now)),
            None,
            "a reader {case} was said as a switch to mend"
        );
    }
}

#[test]
fn a_minute_worked_out_again_keeps_the_silent_switch_once() {
    let mut record = network(reported(3), NOW);
    room::work_out(&mut record);
    room::work_out(&mut record);
    let kept = (record.concerns.iter())
        .filter(|concern| concern.kind == ConcernKind::Unanswered)
        .count();
    assert_eq!(
        kept, 1,
        "working a minute out again didn't keep the silent switch once"
    );
}

#[test]
fn a_machine_with_no_reader_never_says_the_switch_silent() {
    let mut kept = Vec::new();
    let mut unread = None;
    for minute in 0..=61 {
        let mut said = contract();
        said.switch = Err("its reader's report isn't there".into());
        let mut record = carried(said, NOW + minute * 60, &mut kept);
        room::work_out(&mut record);
        unread = silent(record);
    }
    assert_eq!(
        unread, None,
        "a switch with no reader an hour was said as one to mend"
    );
}
