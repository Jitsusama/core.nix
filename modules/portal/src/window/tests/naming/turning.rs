//! A window turning from a session that ended, where the buffer it
//! turns to can't be opened.

use super::super::*;
use super::falls_a_fourth_time;

/// A window on the rooms, whose session ends for good, with the gate
/// and the lanes its other buffers: it turns to the gate.
fn turning_to_the_gate() -> Opened {
    let mut opened = among_turns();
    buffered(&mut opened, &["ROOMS1", "NEARBY"]);
    runs(&mut opened, "b 2");
    assert_eq!(opened.asked(), ["join ROOMS1"], "the rooms, asked for");
    opened.hears_joined("ROOMS1", "echo rooms again; read -r go; exit 0");
    opened.until("rooms again");
    falls_a_fourth_time(&mut opened);
    assert_eq!(opened.asked(), ["join GATE01"], "the turn to the gate");
    opened
}

#[test]
fn a_buffer_turned_to_that_can_t_be_joined_is_turned_on_from_until_none_is_left() {
    let mut opened = turning_to_the_gate();
    // The node has nothing to join the gate by: the lanes are
    // a buffer too, and the line says both.
    let refused = refuses(&opened, "GATE01");
    let ended = opened.window.hear(refused).expect("it hears");
    assert_eq!(ended, None, "a buffer refused ended the window");
    assert_eq!(opened.asked(), ["join NEARBY"], "the buffer it turns on to");
    let cant = "GATE01 has nothing to join";
    notes(&opened, &[cant, "opening lanes Are Woven", "Esc leaves it"]);
    // Nor the lanes: with no buffer left it ends as its join did.
    let refused = refuses(&opened, "NEARBY");
    let ended = opened.window.hear(refused).expect("it hears");
    assert!(
        matches!(ended, Some(Ended::Went { code: Some(0), .. })),
        "the window didn't end as its join did: {ended:?}"
    );
    assert_eq!(opened.asked(), [""; 0], "one refused was asked for again");
}
