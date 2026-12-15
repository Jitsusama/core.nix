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
    // Escape there leaves no open, and the window ends by it.
    let closes = "Esc closes the window";
    notes(&opened, &["opening Gate on a Room", closes]);
    // The node has nothing to join the gate by: the lanes are
    // a buffer too, and the line says both.
    let refused = refuses(&opened, "GATE01");
    let ended = opened.window.hear(refused).expect("it hears");
    assert_eq!(ended, None, "a buffer refused ended the window");
    assert_eq!(opened.asked(), ["join NEARBY"], "the buffer it turns on to");
    let cant = "GATE01 has nothing to join";
    notes(&opened, &[cant, "opening lanes Are Woven", closes]);
    // Nor the lanes: with no buffer left it ends as its join did.
    let refused = refuses(&opened, "NEARBY");
    let ended = opened.window.hear(refused).expect("it hears");
    assert!(
        matches!(ended, Some(Ended::Went { code: Some(0), .. })),
        "the window didn't end as its join did: {ended:?}"
    );
    assert_eq!(opened.asked(), [""; 0], "one refused was asked for again");
}

// A buffer the node refused long before the session ended was
// left out of the turn, so a window ended with a buffer it never
// asked for: each is asked for anew as a window turns.
#[test]
fn a_buffer_refused_before_the_session_ended_is_asked_for_anew_as_the_window_turns() {
    let mut opened = among_turns();
    buffered(&mut opened, &["ROOMS1", "NEARBY"]);
    runs(&mut opened, "b 3");
    assert_eq!(opened.asked(), ["join NEARBY"], "the lanes, asked for");
    let refused = refuses(&opened, "NEARBY");
    let ended = opened.window.hear(refused).expect("it hears");
    assert_eq!(ended, None, "a refused buffer ended the window");
    shows_the_cell(&opened, "GATE01");
    runs(&mut opened, "b 2");
    assert_eq!(opened.asked(), ["join ROOMS1"], "the rooms, asked for");
    opened.hears_joined("ROOMS1", "echo rooms again; read -r go; exit 0");
    opened.until("rooms again");
    falls_a_fourth_time(&mut opened);
    assert_eq!(opened.asked(), ["join GATE01"], "the turn to the gate");
    let refused = refuses(&opened, "GATE01");
    let ended = opened.window.hear(refused).expect("it hears");
    assert_eq!(ended, None, "the window ended with a buffer unasked");
    assert_eq!(opened.asked(), ["join NEARBY"], "the buffer it turns on to");
    opened.hears_joined("NEARBY", "echo at the lanes; sleep 30");
    let (_, ended) = opened.until("at the lanes");
    assert_eq!(ended, None, "the lanes ended the window as they came");
    shows_the_cell(&opened, "NEARBY");
}

// A join that can't start is no join either: the node answered
// with words to join by, and nothing here runs them.
#[test]
fn a_buffer_turned_to_whose_join_can_t_start_is_turned_on_from_too() {
    let mut opened = turning_to_the_gate();
    let gate = cells::at(&opened.window.held, "GATE01").expect("it's held");
    let words = vec!["no-such-program-for-a-portal".to_owned()];
    let unjoined = Told::Reach(Answered::Words(Box::new(gate), Ok(words)));
    let ended = opened.window.hear(unjoined).expect("it hears");
    assert_eq!(ended, None, "a join that couldn't start ended the window");
    assert_eq!(opened.asked(), ["join NEARBY"], "the buffer it turns on to");
    let cant = "couldn't join Gate on a Room";
    let closes = "Esc closes the window";
    notes(&opened, &[cant, "opening lanes Are Woven", closes]);
}
