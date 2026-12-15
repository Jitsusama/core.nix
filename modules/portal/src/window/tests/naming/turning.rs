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

// Why a buffer couldn't be opened was said in a note the turn's
// own took the place of before a frame drew it, so the journal
// and `:messages`, which keep what is drawn, never held it: the
// turn's note keeps it, after what he can do.
#[test]
fn a_turn_s_note_keeps_why_the_buffer_before_it_couldn_t_be_opened() {
    let (heard, journal, folder) = crate::journal::tests::listening("turned-on");
    let mut opened = turning_to_the_gate();
    opened.window.journal = journal;
    let gate = cells::at(&opened.window.held, "GATE01").expect("it's held");
    let what = "no session is held for GATE01 at the socket its machine named";
    let why = "its machine let the session go";
    let refused = Failure::new(Exit::NotFound, what).because(why);
    let refused = Told::Reach(Answered::Words(Box::new(gate), Err(refused)));
    let ended = opened.window.hear(refused).expect("it hears");
    assert_eq!(ended, None, "a buffer refused ended the window");
    let cant = "can't open Gate on a Room";
    let opening = "opening lanes Are Woven";
    let closes = "Esc closes the window";
    notes(&opened, &[cant, opening, closes, what, why]);
    // Sixty columns hold the first two, whole.
    opened.window.draw().expect("it draws");
    let rows = opened.rows();
    let row = rows.last().map(|row| row.trim()).unwrap_or_default();
    let whole = row.starts_with(cant) && row.ends_with(opening);
    assert!(whole, "the row under the line: {row:?}");
    // The journal and `:messages` hold why, each as it was drawn.
    let entries = std::iter::from_fn(|| crate::journal::tests::next(&heard));
    let said: Vec<_> = entries.collect();
    let journalled = said.iter().any(|entry| entry.contains(why));
    assert!(journalled, "the journal holds no why: {said:?}");
    let kept: Vec<_> = opened.window.recorded.told.words(None).collect();
    let read_back = kept.iter().any(|note| note.contains(why));
    assert!(read_back, "`:messages` holds no why: {kept:?}");
    crate::journal::tests::gone(&folder);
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

/// What a window hears of the cell at `address` from a node that
/// isn't answering: no word of it, and why none came.
fn unanswered(opened: &Opened, address: &str) -> Told {
    let cell = cells::at(&opened.window.held, address).expect("it's held");
    let silent = Failure::new(Exit::Unavailable, SILENT_AT).because(REFUSED);
    Told::Reach(Answered::Words(Box::new(cell), Err(silent)))
}

/// What a node that isn't answering is said by, and why.
const SILENT: &str = "the node isn't answering";
const SILENT_AT: &str = "the node isn't answering at /run/node.sock";
const REFUSED: &str = "Connection refused (os error 111)";

// A node that isn't answering refused no buffer, and is as silent
// for each one after: a turn that struck them all closed the
// window with every buffer under a node that was back seconds on.
#[test]
fn a_node_that_stops_answering_in_a_turn_strikes_no_buffer_and_is_asked_again() {
    let mut opened = turning_to_the_gate();
    let silent = unanswered(&opened, "GATE01");
    let ended = opened.window.hear(silent).expect("it hears");
    assert_eq!(ended, None, "a silent node ended the window");
    assert_eq!(opened.asked(), [""; 0], "it struck a buffer unrefused");
    let opening = "opening Gate on a Room";
    let closes = "Esc closes the window";
    let held = [SILENT, opening, closes, SILENT_AT, REFUSED];
    notes(&opened, &held);
    let wakes = opened.window.rejoins.wakes();
    assert!(wakes.is_some(), "no wake is asked for its next ask");
    // It is asked for again a second on, and not before.
    let heard = Instant::now();
    assert_eq!(woken_at(&mut opened, heard), None, "a wake ended it");
    assert_eq!(opened.asked(), [""; 0], "asked again inside a second");
    let later = heard + Duration::from_secs(2);
    assert_eq!(woken_at(&mut opened, later), None, "a wake ended it");
    assert_eq!(opened.asked(), ["join GATE01"], "the gate, asked again");
    // One ask at a time: none more while that one is unanswered.
    let later = later + Duration::from_secs(2);
    assert_eq!(woken_at(&mut opened, later), None, "a wake ended it");
    assert_eq!(opened.asked(), [""; 0], "asked over its own ask");
    // Still silent, it is held as before and asked once more.
    let silent = unanswered(&opened, "GATE01");
    let ended = opened.window.hear(silent).expect("it hears");
    assert_eq!(ended, None, "a node still silent ended the window");
    notes(&opened, &held);
    let later = Instant::now() + Duration::from_secs(2);
    assert_eq!(woken_at(&mut opened, later), None, "a wake ended it");
    assert_eq!(opened.asked(), ["join GATE01"], "the gate, a third time");
    // Once the node answers, the gate opens as the turn meant.
    opened.hears_joined("GATE01", "echo at the gate; sleep 30");
    let (_, ended) = opened.until("at the gate");
    assert_eq!(ended, None, "the gate ended the window as it came");
    shows_the_cell(&opened, "GATE01");
}

#[test]
fn a_buffer_refused_once_its_node_answers_again_is_turned_on_from() {
    let mut opened = turning_to_the_gate();
    let silent = unanswered(&opened, "GATE01");
    let ended = opened.window.hear(silent).expect("it hears");
    assert_eq!(ended, None, "a silent node ended the window");
    let later = Instant::now() + Duration::from_secs(2);
    assert_eq!(woken_at(&mut opened, later), None, "a wake ended it");
    assert_eq!(opened.asked(), ["join GATE01"], "the gate, asked again");
    let refused = refuses(&opened, "GATE01");
    let ended = opened.window.hear(refused).expect("it hears");
    assert_eq!(ended, None, "a refusal ended the window");
    assert_eq!(opened.asked(), ["join NEARBY"], "the buffer it turns on to");
    // The gate is refused now, and held for no longer.
    let later = later + Duration::from_secs(2);
    assert_eq!(woken_at(&mut opened, later), None, "a wake ended it");
    assert_eq!(opened.asked(), [""; 0], "a buffer refused was asked again");
}

// An ask from outside that takes the turn for another cell ends
// the hold: the buffer held is asked for no more.
#[test]
fn a_turn_held_that_another_cell_takes_asks_for_its_buffer_no_more() {
    let mut opened = turning_to_the_gate();
    let silent = unanswered(&opened, "GATE01");
    let ended = opened.window.hear(silent).expect("it hears");
    assert_eq!(ended, None, "a silent node ended the window");
    let (answer, _answered) = mpsc::channel();
    let asked = crate::door::Asked {
        address: "NEARBY".to_owned(),
        by: None,
        at: Instant::now(),
        answer,
    };
    let ended = opened.window.hear(Told::Outside(asked)).expect("it hears");
    assert_eq!(ended, None, "an ask from outside ended the window");
    assert_eq!(opened.asked(), ["join NEARBY"], "the lanes, asked for");
    let later = Instant::now() + Duration::from_secs(2);
    assert_eq!(woken_at(&mut opened, later), None, "a wake ended it");
    assert_eq!(opened.asked(), [""; 0], "the gate, asked for still");
}

// Outside a turn nothing rides on the open, and he asks again
// himself: it is said as any failure is and asked no more.
#[test]
fn a_node_that_stops_answering_outside_a_turn_is_said_and_asked_no_more() {
    let mut opened = among_turns();
    buffered(&mut opened, &["ROOMS1"]);
    runs(&mut opened, "b 2");
    assert_eq!(opened.asked(), ["join ROOMS1"], "the rooms, asked for");
    let silent = unanswered(&opened, "ROOMS1");
    let ended = opened.window.hear(silent).expect("it hears");
    assert_eq!(ended, None, "a silent node ended the window");
    let cant = "can't open Rooms Link to Rooms";
    notes(&opened, &[cant, SILENT_AT, REFUSED]);
    let later = Instant::now() + Duration::from_secs(2);
    assert_eq!(woken_at(&mut opened, later), None, "a wake ended it");
    assert_eq!(opened.asked(), [""; 0], "asked again with no turn held");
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
    // And last, why it couldn't, in the system's own words.
    let note = opened.window.modes.note.as_deref().unwrap_or_default();
    let (why, said) = note.split_last().expect("a note");
    assert_eq!(said, [cant, "opening lanes Are Woven", closes], "the line");
    assert!(!why.is_empty(), "it says no why: {note:?}");
}
