//! Which rows a realm's answer names of machines said off, and what
//! such a machine is to the others of its realm.

use super::tests::{holding, machine};
use super::*;

/// A row's own record put first in it: stopped on its provider's
/// word, last said at `7`.
const STOP: &str = r#""holds":0,"state":"stopped","stopped":{"since":1,"said":7,"by":"X"},"#;

/// A stop that says no time that reads is named only where its own
/// row crowds, as before every stop was named: the measure lets such
/// a stop stand over every carry, so one left of a machine idle as it
/// was stopped, by a build from before a stop said its time, read the
/// machine off each hour though another realm's link carried it
/// crowded, with no way out but the stop said again (round 000475,
/// F22).
#[test]
fn a_stop_that_says_no_time_is_named_only_where_its_own_row_crowds() {
    let untimed = STOP.replace(r#""said":7,"#, "");
    let at_the_epoch = STOP.replace(r#""said":7,"#, r#""said":0,"#);
    let rows = |mac: &str| {
        format!(
            r#"{{"Ok":{{"Machines":[{},{},{},{}{mac}]}}}}"#,
            holding(&machine("untimed-idle", "", 0), &untimed),
            holding(&machine("epoch-idle", "", 0), &at_the_epoch),
            holding(&machine("untimed-over", r#""cpu""#, 0), &untimed),
            holding(&machine("timed-idle", "", 0), STOP),
        )
    };
    let read = |answer: &str| {
        let named = crowded(answer).unwrap_or_default();
        let said = |c: &Crowded| (c.machine.clone(), c.crowds(), c.stop_said);
        named.iter().map(said).collect::<Vec<_>>()
    };
    assert_eq!(
        read(&rows(&format!(",{}", machine("mac", "", 10)))),
        [
            ("untimed-over".to_owned(), true, None),
            ("timed-idle".to_owned(), false, Some(7)),
        ],
        "a stop that says no time was named where its own row is over nothing, or \
         one over its room beside a machine with room wasn't"
    );
    assert_eq!(
        read(&rows("")),
        [("timed-idle".to_owned(), false, Some(7))],
        "with no machine having room, a stop that says no time was named"
    );
}

/// A machine its row says is off is no room for another. A stopped
/// record keeps the room its node last heard, so one idle as it was
/// stopped that took builds read as having room: a machine over its
/// room beside it alone was counted each hour, and its owner sent to
/// a machine that is off (round 000475, F21, F3, F17). One said
/// stopped by words it runs still under is room as before.
#[test]
fn a_machine_said_off_is_no_room_for_another() {
    let resting = STOP.replace(r#""X""#, r#""its link is let rest""#);
    let rows = |beside: &str| {
        format!(
            r#"{{"Ok":{{"Machines":[{},{}]}}}}"#,
            machine("laptop", r#""cpu""#, 0),
            holding(&machine("cloud", "", 8), beside),
        )
    };
    let read = |answer: &str| {
        let named = crowded(answer).unwrap_or_default();
        let said = |c: &Crowded| (c.machine.clone(), c.crowds(), c.roomy.clone());
        named.iter().map(said).collect::<Vec<_>>()
    };
    assert_eq!(
        read(&rows(STOP)),
        [("cloud".to_owned(), false, Vec::new())],
        "a machine said off, over nothing and taking builds as it stopped, was read \
         as room for a machine over its room"
    );
    assert_eq!(
        read(&rows(&resting)),
        [("laptop".to_owned(), true, vec!["cloud".to_owned()])],
        "a machine said stopped by words it runs still under was no longer room"
    );
}
