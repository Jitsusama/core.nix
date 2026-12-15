//! Which machines of a realm are room for one over its room.

use super::tests::machine;
use super::*;

/// A machine with room whose row says no name that reads is room
/// still, as one over its room with no such name is named still:
/// left out, a realm whose only room it was read as one with none,
/// and a machine over its room there was said to crowd nothing
/// (round 000513, F1, F6, F12, F18).
#[test]
fn a_machine_with_room_that_says_no_name_is_room_still() {
    let read = |name: &str| {
        let answer = format!(
            r#"{{"Ok":{{"Machines":[{},{}]}}}}"#,
            machine("laptop", r#""cpu""#, 0),
            machine("x", "", 4).replace(r#""name":"x""#, name),
        );
        let rows = crowded(&answer).unwrap_or_default();
        rows.iter()
            .map(|row| (row.crowds(), row.roomy.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        [r#""name":null"#, r#""name":7"#, r#""nome":"x""#].map(read),
        [(); 3].map(|()| vec![(true, vec![String::new()])]),
        "a machine with room whose name is null, a number or not said wasn't \
         counted as room, so the one over its room beside it crowded nothing"
    );
}
