//! Which rows a realm's answer names of machines said off, and what
//! such a machine is to the others of its realm.

use super::tests::{holding, machine};
use super::*;

/// A row's own record put first in it: stopped on its provider's
/// word, last said at `7`.
const STOP: &str = r#""holds":0,"state":"stopped","stopped":{"since":1,"said":7,"by":"X"},"#;

/// Every stop is named, one that says no time that reads too, and
/// says whether its own row crowds: which stop stands over which
/// carry is the measure's to say, which reads every realm and knows
/// the hour. Named only where its own row crowds, a stop with no
/// time said nothing beside a carry that says no time either, and
/// the machine was counted each hour where every doubt goes to the
/// stop; and one counted past such a stop said nothing of it (round
/// 000484, F1, F2, F14). The first of them took builds as it was
/// stopped, and is no room for the one over its room (F8, F16).
#[test]
fn a_stop_that_says_no_time_is_named_as_every_stop_is_and_says_whether_it_crowds() {
    let untimed = STOP.replace(r#""said":7,"#, "");
    let at_the_epoch = STOP.replace(r#""said":7,"#, r#""said":0,"#);
    let rows = |mac: &str| {
        format!(
            r#"{{"Ok":{{"Machines":[{},{},{},{}{mac}]}}}}"#,
            holding(&machine("untimed-idle", "", 8), &untimed),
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
            ("untimed-idle".to_owned(), false, None),
            ("epoch-idle".to_owned(), false, None),
            ("untimed-over".to_owned(), true, None),
            ("timed-idle".to_owned(), false, Some(7)),
        ],
        "a stop that says no time wasn't named where its own row is over nothing, or \
         one over its room beside a machine with room wasn't said to crowd"
    );
    assert_eq!(
        read(&rows("")),
        [
            ("untimed-idle".to_owned(), false, None),
            ("epoch-idle".to_owned(), false, None),
            ("untimed-over".to_owned(), false, None),
            ("timed-idle".to_owned(), false, Some(7)),
        ],
        "with no machine having room, a stop that says no time wasn't named, or one \
         was said to crowd: beside one that took builds as it stopped too, which is \
         off and no room"
    );
}

/// A machine its row says is off is no room for another. A stopped
/// record keeps the room its node last heard, so one idle as it was
/// stopped that took builds read as having room: a machine over its
/// room beside it alone was counted each hour, and its owner sent to
/// a machine that is off (round 000475, F21, F3, F17). One said
/// stopped by words it runs still under is room as before. A stop
/// that says no time is off as one that says its time is: a node
/// places nothing on a stopped machine whatever its record says of
/// when (round 000484, F8, F16). The machine over its room is named
/// all the same, as one that doesn't crowd, for what its node holds
/// (F20).
#[test]
fn a_machine_said_off_is_no_room_for_another() {
    let resting = STOP.replace(r#""X""#, r#""its link is let rest""#);
    let untimed = STOP.replace(r#""said":7,"#, "");
    assert!(
        !untimed.contains("said"),
        "the stop's record no longer says its time as this case takes it out"
    );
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
    let no_room = [
        ("laptop".to_owned(), false, Vec::new()),
        ("cloud".to_owned(), false, Vec::new()),
    ];
    assert_eq!(
        [STOP, &untimed].map(|stop| read(&rows(stop))),
        [no_room.clone(), no_room],
        "a machine said off, over nothing and taking builds as it stopped, was read \
         as room for a machine over its room, its stop saying its time or none"
    );
    assert_eq!(
        read(&rows(&resting)),
        [("laptop".to_owned(), true, vec!["cloud".to_owned()])],
        "a machine said stopped by words it runs still under was no longer room"
    );
}
