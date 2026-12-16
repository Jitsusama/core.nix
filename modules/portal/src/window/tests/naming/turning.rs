//! A window turning from a session that ended, where the buffer it
//! turns to can't be opened.

use super::super::ending::two_builds;
use super::super::*;
use super::{falls_a_fourth_time, its_join_ends_for_good};
use crate::door::{Came, Refusal};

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

/// What the line says of the rooms' end once that turn is over.
const ENDED: [&str; 3] = [
    "Rooms Link to Rooms ended",
    "waited for 3 times in 5 min, no more",
    ":bd 2 unlists it",
];

#[test]
fn a_buffer_turned_to_that_can_t_be_joined_is_turned_on_from_until_none_is_left() {
    let mut opened = turning_to_the_gate();
    // Escape there leaves the turn, and closes nothing.
    let leaves = "Esc leaves it";
    notes(&opened, &["opening Gate on a Room", leaves]);
    // The node has nothing to join the gate by: the lanes are
    // a buffer too, and the line says both.
    let refused = refuses(&opened, "GATE01");
    let ended = opened.window.hear(refused).expect("it hears");
    assert_eq!(ended, None, "a buffer refused ended the window");
    assert_eq!(opened.asked(), ["join NEARBY"], "the buffer it turns on to");
    let cant = "GATE01 has nothing to join";
    notes(&opened, &[cant, "opening lanes Are Woven", leaves]);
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
    let leaves = "Esc leaves it";
    notes(&opened, &[cant, opening, leaves, what, why]);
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
    Told::Reach(Answered::Silent(Box::new(cell), silent))
}

/// What a node that isn't answering is said by, and why.
const SILENT: &str = "the node isn't answering";
const SILENT_AT: &str = "the node isn't answering at /run/node.sock";
const AT: &str = "at /run/node.sock";
const REFUSED: &str = "Connection refused (os error 111)";

/// Asks the window from outside, as its door does, to show the
/// cell at `address`, and gives what its caller was told.
fn asks_outside(opened: &mut Opened, address: &str) -> Option<Result<Came, Refusal>> {
    let (answer, answered) = mpsc::channel();
    let asked = crate::door::Asked {
        address: address.to_owned(),
        by: None,
        at: Instant::now(),
        answer,
    };
    let asked = Told::Outside(crate::door::Outside::Show(asked));
    let ended = opened.window.hear(asked).expect("it hears");
    assert_eq!(ended, None, "an ask from outside ended the window");
    answered.try_recv().ok()
}

// A node that isn't answering refused no buffer, and is as silent
// for each one after: a turn that struck them all closed the
// window with every buffer under a node that was back seconds on.
#[test]
fn a_node_that_stops_answering_in_a_turn_strikes_no_buffer_and_is_asked_again() {
    let mut opened = turning_to_the_gate();
    let silent = unanswered(&opened, "GATE01");
    let before = Instant::now();
    let ended = opened.window.hear(silent).expect("it hears");
    let after = Instant::now();
    assert_eq!(ended, None, "a silent node ended the window");
    assert_eq!(opened.asked(), [""; 0], "it struck a buffer unrefused");
    let opening = "opening Gate on a Room";
    let leaves = "Esc leaves it";
    // The line says once that the node isn't answering, and last
    // where and why, as the failure had them.
    let held = [SILENT, opening, leaves, AT, REFUSED];
    notes(&opened, &held);
    // It is asked for again a second on, by a wake the window asks
    // for, and not before.
    let wakes = opened.window.rejoins.wakes();
    let next = wakes.expect("no wake is asked for its next ask");
    let second = Duration::from_secs(1);
    let apart = before + second <= next && next <= after + second;
    assert!(apart, "its next ask isn't a second on");
    let early = next.checked_sub(Duration::from_millis(1));
    let early = early.expect("an instant before its second");
    assert_eq!(woken_at(&mut opened, early), None, "a wake ended it");
    assert_eq!(opened.asked(), [""; 0], "asked again inside a second");
    assert_eq!(woken_at(&mut opened, next), None, "a wake ended it");
    assert_eq!(opened.asked(), ["join GATE01"], "the gate, asked again");
    // One ask at a time: none more while that one is unanswered,
    // and no wake is asked for.
    let wakes = opened.window.rejoins.wakes();
    assert_eq!(wakes, None, "a wake is asked for over its own ask");
    let later = next + Duration::from_secs(2);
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
    asks_outside(&mut opened, "NEARBY");
    assert_eq!(opened.asked(), ["join NEARBY"], "the lanes, asked for");
    let later = Instant::now() + Duration::from_secs(2);
    assert_eq!(woken_at(&mut opened, later), None, "a wake ended it");
    assert_eq!(opened.asked(), [""; 0], "the gate, asked for still");
}

// An ask from outside for the very buffer held asks the node
// nothing, as for any cell that is opening already: the hold is
// the turn's still and asks at its own second, so one ask is out
// at a time and the buffer comes as the turn's.
#[test]
fn a_turn_held_whose_buffer_is_asked_for_from_outside_asks_for_it_once() {
    let mut opened = turning_to_the_gate();
    let silent = unanswered(&opened, "GATE01");
    let ended = opened.window.hear(silent).expect("it hears");
    assert_eq!(ended, None, "a silent node ended the window");
    asks_outside(&mut opened, "GATE01");
    assert_eq!(opened.asked(), [""; 0], "asked by the ask from outside");
    let later = Instant::now() + Duration::from_secs(2);
    assert_eq!(woken_at(&mut opened, later), None, "a wake ended it");
    assert_eq!(opened.asked(), ["join GATE01"], "the hold's own ask");
    let later = later + Duration::from_secs(2);
    assert_eq!(woken_at(&mut opened, later), None, "a wake ended it");
    assert_eq!(opened.asked(), [""; 0], "asked over an ask that is out");
}

// An answer for the buffer held that comes while the hold waits
// its second, as one to an ask sent before the hold does, ends
// the hold: the buffer it opened is asked for no more.
#[test]
fn a_turn_held_whose_buffer_is_answered_for_asks_for_it_no_more() {
    let mut opened = turning_to_the_gate();
    let silent = unanswered(&opened, "GATE01");
    let ended = opened.window.hear(silent).expect("it hears");
    assert_eq!(ended, None, "a silent node ended the window");
    opened.hears_joined("GATE01", "echo at the gate; sleep 30");
    let (_, ended) = opened.until("at the gate");
    assert_eq!(ended, None, "the gate ended the window as it came");
    let wakes = opened.window.rejoins.wakes();
    assert_eq!(wakes, None, "a wake is asked for a buffer shown");
    let later = Instant::now() + Duration::from_secs(2);
    assert_eq!(woken_at(&mut opened, later), None, "a wake ended it");
    assert_eq!(opened.asked(), [""; 0], "a buffer shown was asked for");
}

// The node's answer that a buffer's machine is out of reach comes
// under the exit its own silence does, and is of that buffer alone:
// held as silence, it kept the window from every buffer after it
// for as long as that machine was away.
#[test]
fn a_buffer_whose_machine_is_out_of_reach_is_turned_on_from_and_not_held() {
    let mut opened = turning_to_the_gate();
    let gate = cells::at(&opened.window.held, "GATE01").expect("it's held");
    let unreached = Failure::new(Exit::Unavailable, "GATE01's machine isn't answering")
        .because("the node can't reach kestrel, where its session runs");
    let told = Told::Reach(Answered::Words(Box::new(gate), Err(unreached)));
    let ended = opened.window.hear(told).expect("it hears");
    assert_eq!(ended, None, "a machine out of reach ended the window");
    assert_eq!(opened.asked(), ["join NEARBY"], "the buffer it turns on to");
}

// Escape closed the window with every buffer it held where it
// turned from a session that ended, the one place Escape closed
// anything of his. It leaves the turn as it leaves any open: the
// window stays on the session that ended, as his editor keeps a
// terminal's buffer whose job ended, and the keys are his.
#[test]
fn escape_as_a_window_turns_leaves_the_turn_and_the_window_stays_on_what_ended() {
    let mut opened = turning_to_the_gate();
    let state = State::of("window-left-on-an-end");
    opened.window.where_he_was = state.last("home");
    // A buffer wanted since before the turn, as by its number.
    opened.window.buffers.wants("GATE01", "ROOMS1");
    let ended = opened.press(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(ended, None, "Escape as it turned ended the window");
    let on = opened.window.cell.address.clone();
    assert_eq!(on, "ROOMS1", "the cell it stays on");
    let wanted = opened.window.buffers.wanted();
    assert_eq!(wanted, None, "a buffer was wanted past his Escape");
    // The line says what it would have over the gate.
    notes(&opened, &ENDED);
    let mode = &opened.window.modes.mode;
    assert_eq!(*mode, Mode::Normal, "whose the keys are");
    // The gate's answer comes for an open he left: nothing opens.
    opened.hears_joined("GATE01", "echo the gate again; sleep 30");
    let on = opened.window.cell.address.clone();
    assert_eq!(on, "ROOMS1", "an open he left was shown");
    // The keys are his: a command is typed.
    let ended = opened.press(KeyCode::Char(':'), KeyModifiers::NONE);
    assert_eq!(ended, None, "a key after it ended the window");
    let typing = matches!(opened.window.modes.mode, Mode::Command(_));
    assert!(typing, "the key after Escape wasn't his");
    // And what he types to the session that ended ends nothing.
    let keys = [KeyCode::Esc, KeyCode::Char('i'), KeyCode::Char('x')];
    let ended = keys.map(|key| opened.press(key, KeyModifiers::NONE));
    assert_eq!(ended, [None, None, None], "typing to it ended the window");
    assert_eq!(opened.asked(), [""; 0], "a key there asked the node");
    // Nor is it where he was: no bare portal opens on such a one.
    let kept = kept_under(&state);
    assert_eq!(kept, None, "a session that ended was where he was");
}

// A newer portal takes a window's place while he is away from it,
// and one begun on a session that ended joins nothing and closes:
// the window he kept by Escape would go at no key of his, and with
// the update that ends sessions and installs a newer portal at once.
#[test]
fn a_window_left_on_a_session_that_ended_is_not_handed_to_a_newer_portal() {
    let state = State::of("window-renewed-on-an-end");
    let (bin, updates) = two_builds(&state);
    let mut opened = turning_to_the_gate();
    opened.window.newer = Newer::among(Some(bin.into_os_string()));
    updates();
    let ended = opened.press(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(ended, None, "Escape as it turned ended the window");
    let left = Instant::now();
    left_at(&mut opened, left);
    opened.window.named = None;
    let later = left + focus::AWAY + Duration::from_secs(1);
    let went = woken_at(&mut opened, later);
    assert_eq!(went, None, "it went to a portal that would join nothing");
}

// A join cut is told the shell as its window ends, which offers the
// cell again. A turn completed tells it of none, and nor does one
// he left by Escape, however much later the window ends: the line
// said the end.
#[test]
fn a_turn_left_by_escape_tells_the_shell_of_no_join_cut_after() {
    let mut opened = on_rooms_that_end_with(3);
    assert_eq!(its_join_ends_for_good(&mut opened), None, "its end");
    opened.until("opening Gate on a Room");
    assert_eq!(opened.window.cut, Some(3), "the cut, as it turns");
    let ended = opened.press(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(ended, None, "Escape as it turned ended the window");
    assert_eq!(opened.window.cut, None, "a cut kept past his Escape");
}

// While a turn is held the window hears no key but Escape, as
// while any buffer opens, and Escape leaves the turn there too:
// the buffer it was held for is asked for no more.
#[test]
fn a_turn_held_hears_no_key_but_escape_which_leaves_it_and_closes_nothing() {
    let mut opened = turning_to_the_gate();
    let silent = unanswered(&opened, "GATE01");
    let ended = opened.window.hear(silent).expect("it hears");
    assert_eq!(ended, None, "a silent node ended the window");
    let held = opened.window.modes.note.clone();
    let ended = opened.press(KeyCode::Char(':'), KeyModifiers::NONE);
    assert_eq!(ended, None, "a key in the hold ended the window");
    assert_eq!(opened.window.modes.note, held, "a key moved the line");
    assert_eq!(opened.asked(), [""; 0], "a key in the hold asked the node");
    let ended = opened.press(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(ended, None, "Escape in the hold ended the window");
    notes(&opened, &ENDED);
    // What he typed blind in the hold holds no key of his after.
    let ended = opened.press(KeyCode::Char(':'), KeyModifiers::NONE);
    assert_eq!(ended, None, "a key after the hold ended the window");
    let typing = matches!(opened.window.modes.mode, Mode::Command(_));
    assert!(typing, "the key after the hold wasn't his");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // The hold is over with the turn: no second on asks again.
    let later = Instant::now() + Duration::from_secs(2);
    assert_eq!(woken_at(&mut opened, later), None, "a wake ended it");
    assert_eq!(opened.asked(), [""; 0], "a turn he left was asked for");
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
    let leaves = "Esc leaves it";
    // And last, why it couldn't, in the system's own words.
    let note = opened.window.modes.note.as_deref().unwrap_or_default();
    let (why, said) = note.split_last().expect("a note");
    assert_eq!(said, [cant, "opening lanes Are Woven", leaves], "the line");
    assert!(!why.is_empty(), "it says no why: {note:?}");
}

/// A window he kept by Escape on the rooms, whose session ended.
fn left_on_the_rooms() -> Opened {
    let mut opened = turning_to_the_gate();
    let ended = opened.press(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(ended, None, "Escape as it turned ended the window");
    notes(&opened, &ENDED);
    opened
}

/// What the line says of the rooms while they are asked for again.
const ASKING: [&str; 2] = ["Rooms Link to Rooms ended", "asking for it again"];

/// What it says first once nothing came of that.
const NEVER: &str = "Rooms Link to Rooms didn't begin again";

// A window he kept by Escape on a session that ended showed that
// screen for good: its own number named the buffer he was in and
// asked nothing, though the session was back. It is asked for
// again, and joined where it is.
#[test]
fn a_session_that_ended_and_is_shown_still_is_asked_for_again_by_its_number() {
    let (heard, journal, folder) = crate::journal::tests::listening("asked-again");
    let mut opened = left_on_the_rooms();
    opened.window.journal = journal;
    runs(&mut opened, "b 2");
    assert_eq!(opened.asked(), ["join ROOMS1"], "the rooms, asked for");
    notes(&opened, &ASKING);
    let asked = super::journalled(&heard);
    assert!(
        asked.contains(" its join was asked for again\n")
            && asked.ends_with("\nPORTAL_REJOINED=was asked for again\n"),
        "the ask was journalled as {asked:?}"
    );
    // One ask is out at a time: no second on asks again.
    let soon = Instant::now() + Duration::from_secs(2);
    assert_eq!(woken_at(&mut opened, soon), None, "a wake ended it");
    assert_eq!(opened.asked(), [""; 0], "asked over its own ask");
    // Nor does his asking for it again while it is asked for.
    runs(&mut opened, "b 2");
    assert_eq!(opened.asked(), [""; 0], "asked for twice at once");
    opened.hears_joined(
        "ROOMS1",
        "echo rooms once more; read -r word; echo heard $word; sleep 30",
    );
    opened.until("rooms once more");
    // It is joined where it is: the buffer before it stays that.
    shows_the_cell(&opened, "ROOMS1");
    let before = opened.window.before.as_ref();
    let before = before.map(|cell| cell.address.as_str());
    assert_eq!(before, Some("GATE01"), "the buffer shown before changed");
    // The join made hears what he types before it has lasted.
    opened.type_in("ion");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    opened.until("heard on");
    let lasted = Instant::now() + Duration::from_secs(3);
    assert_eq!(woken_at(&mut opened, lasted), None, "it ended once begun");
    notes(&opened, &["Rooms Link to Rooms began again"]);
    let began = super::journalled(&heard);
    assert!(
        began.contains(" its join began again after "),
        "the session begun again was journalled as {began:?}"
    );
    crate::journal::tests::gone(&folder);
    // It is a session that ended no more.
    let rests = opened.window.rests_on_an_end();
    assert!(!rests, "a session begun again is one that ended still");
    assert_eq!(opened.asked(), [""; 0], "a wait that was over asked");
}

// A join made for one he asked for that shows nothing has joined
// nothing yet: it is asked for still, however long that join
// hangs, and ends with it.
#[test]
fn a_session_asked_for_again_whose_join_shows_nothing_is_asked_for_still() {
    let mut opened = left_on_the_rooms();
    runs(&mut opened, "b 2");
    assert_eq!(opened.asked(), ["join ROOMS1"], "the rooms, asked for");
    opened.hears_joined("ROOMS1", "sleep 30");
    let long = Instant::now() + Duration::from_secs(61);
    assert_eq!(woken_at(&mut opened, long), None, "a wake ended it");
    notes(&opened, &ASKING);
    assert!(opened.window.rests_on_an_end(), "a blank join began it");
}

// What the node says of a session that isn't there is said at
// once, and the window stays where it is: he asked, and nothing
// moves for the answer.
#[test]
fn a_session_asked_for_again_that_its_node_refuses_is_said_so_and_the_window_stays() {
    let mut opened = left_on_the_rooms();
    runs(&mut opened, "b 2");
    assert_eq!(opened.asked(), ["join ROOMS1"], "the rooms, asked for");
    let refused = refuses(&opened, "ROOMS1");
    let ended = opened.window.hear(refused).expect("it hears");
    assert_eq!(ended, None, "a refusal ended the window");
    let refusal = [NEVER, "ROOMS1 has nothing to join"];
    notes(&opened, &refusal);
    shows_the_cell(&opened, "ROOMS1");
    let rests = opened.window.rests_on_an_end();
    assert!(rests, "a session refused is one that ended no more");
    // It is asked for no more, and no wake turns the window.
    let later = Instant::now() + Duration::from_secs(61);
    assert_eq!(woken_at(&mut opened, later), None, "a wake ended it");
    assert_eq!(opened.asked(), [""; 0], "one refused was asked for again");
    notes(&opened, &refusal);
    // He asks again himself, by its name as by its number.
    runs(&mut opened, "e ROOMS1");
    assert_eq!(opened.asked(), ["join ROOMS1"], "asked by its name");
    // A node that isn't answering is said as it is of any open.
    let silent = unanswered(&opened, "ROOMS1");
    let ended = opened.window.hear(silent).expect("it hears");
    assert_eq!(ended, None, "a silent node ended the window");
    notes(&opened, &[NEVER, SILENT_AT, REFUSED]);
    // What comes of an ask once he has asked for another buffer
    // is said nowhere: the line is that open's, and says its key.
    runs(&mut opened, "b 2");
    runs(&mut opened, "b 3");
    assert_eq!(opened.asked(), ["join ROOMS1", "join NEARBY"], "both asked");
    let refused = refuses(&opened, "ROOMS1");
    let ended = opened.window.hear(refused).expect("it hears");
    assert_eq!(ended, None, "a refusal ended the window");
    notes(&opened, &["opening lanes Are Woven", "Esc leaves it"]);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // And so is a join that can't start, in the system's words.
    runs(&mut opened, "b 2");
    assert_eq!(opened.asked(), ["join ROOMS1"], "asked once more");
    let rooms = cells::at(&opened.window.held, "ROOMS1").expect("it's held");
    let words = vec!["no-such-program-for-a-portal".to_owned()];
    let unjoined = Told::Reach(Answered::Words(Box::new(rooms), Ok(words)));
    let ended = opened.window.hear(unjoined).expect("it hears");
    assert_eq!(ended, None, "a join that couldn't start ended the window");
    let note = opened.window.modes.note.as_deref().unwrap_or_default();
    let [never, why] = note else {
        panic!("the line says no why: {note:?}");
    };
    assert_eq!(never, NEVER, "what the line says first");
    assert!(!why.is_empty(), "it says an empty why");
}

// The node's words for a session that ended join nothing, and a
// join made by them ends as it starts: that is no session to wait
// a minute for at each end, so it is said and asked for no more.
#[test]
fn a_session_asked_for_again_whose_join_ends_is_said_so_and_asked_for_no_more() {
    let mut opened = left_on_the_rooms();
    runs(&mut opened, "b 2");
    assert_eq!(opened.asked(), ["join ROOMS1"], "the rooms, asked for");
    opened.hears_joined("ROOMS1", "echo no such hold; exit 7");
    super::until_its_join_ends(&mut opened);
    notes(&opened, &[NEVER]);
    shows_the_cell(&opened, "ROOMS1");
    let rests = opened.window.rests_on_an_end();
    assert!(rests, "a join that ended is a session begun again");
    let later = Instant::now() + Duration::from_secs(2);
    assert_eq!(woken_at(&mut opened, later), None, "a wake ended it");
    assert_eq!(opened.asked(), [""; 0], "a join that ended was asked for");
}

// An ask the node never answers is held to the while any wait is,
// and words that come after it join nothing he had given up on.
#[test]
fn a_session_asked_for_again_with_no_word_in_a_minute_is_said_so_and_joined_no_more() {
    let (heard, journal, folder) = crate::journal::tests::listening("asked-in-vain");
    let mut opened = left_on_the_rooms();
    opened.window.journal = journal;
    let asked = Instant::now();
    runs(&mut opened, "b 2");
    assert_eq!(opened.asked(), ["join ROOMS1"], "the rooms, asked for");
    let short = asked + Duration::from_secs(50);
    assert_eq!(woken_at(&mut opened, short), None, "a wake ended it");
    notes(&opened, &ASKING);
    let passed = asked + Duration::from_secs(61);
    assert_eq!(woken_at(&mut opened, passed), None, "the while ended it");
    notes(&opened, &[NEVER, "no word of it in 60 s"]);
    // The journal says how long it was asked for.
    let said = [super::journalled(&heard), super::journalled(&heard)];
    crate::journal::tests::gone(&folder);
    let never = " its join didn't begin again after 60 s\n";
    assert!(said[1].contains(never), "it was journalled as {said:?}");
    shows_the_cell(&opened, "ROOMS1");
    let join = opened.window.join;
    opened.hears_joined("ROOMS1", "echo rooms too late; sleep 30");
    assert_eq!(opened.window.join, join, "words he gave up on joined it");
}

// What he typed to a session that ended went to a join that was
// gone, and nothing said so: the line does, and how it is asked
// for again.
#[test]
fn a_key_typed_to_a_session_that_ended_and_is_shown_still_is_said_to_go_nowhere() {
    let mut opened = left_on_the_rooms();
    opened.type_in("ix");
    let ended = "Rooms Link to Rooms ended";
    notes(&opened, &["nothing sent", ended, ":b 2 asks for it again"]);
    assert_eq!(opened.asked(), [""; 0], "a key there asked the node");
    // While it is asked for the line says that in its place.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "b 2");
    assert_eq!(opened.asked(), ["join ROOMS1"], "the rooms, asked for");
    opened.type_in("ix");
    notes(&opened, &["nothing sent", ended, "asking for it again"]);
}

/// What the line says of anything sent to the rooms once ended.
const UNSENT: [&str; 3] = [
    "nothing sent",
    "Rooms Link to Rooms ended",
    ":b 2 asks for it again",
];

// A put or a paste over a session that ended went to a join that
// was gone, a picture to its machine for nothing to read it: no
// clipboard is read for it, and what one held for it goes nowhere.
#[test]
fn a_put_or_a_paste_over_a_session_that_ended_goes_nowhere_and_is_said() {
    let mut opened = left_on_the_rooms();
    // Its session ran on another machine, and this window runs at
    // a desk whose clipboard it reads.
    let mut rooms = turned("ROOMS1", "Rooms Link to Rooms", "moving", 20);
    rooms["machine"] = json!("kestrel");
    node_says(&mut opened, &[rooms]);
    opened.window.clipboard.here = crossing::here::Here::named("wren");
    opened.window.clipboard.with = Some("reads-it");
    opened.type_in("p");
    notes(&opened, &UNSENT);
    opened.window.modes.note = None;
    opened.type_in("i");
    opened.press(KeyCode::Char('v'), KeyModifiers::CONTROL);
    notes(&opened, &UNSENT);
    let read = opened.copied.try_iter().count();
    assert_eq!(read, 0, "a clipboard was read for it");
    // What one held for it, asked before its end, is put nowhere.
    let picture = clipboard::Held::Picture {
        ends: "png",
        bytes: b"\x89PNG".to_vec(),
    };
    for held in [clipboard::Held::Words("stray\n".to_owned()), picture] {
        opened.window.modes.note = None;
        let address = "ROOMS1".to_owned();
        let held = Ok(held);
        let read = Told::Pasted(clipboard::Read { address, held });
        opened.window.hear(read).expect("it hears");
        notes(&opened, &UNSENT);
    }
    let sent = opened.sent.try_iter().count();
    assert_eq!(sent, 0, "a picture was sent to its machine");
}

// And what he types over that session's own record went to the
// same join: it is said as over the session's screen.
#[test]
fn a_key_typed_over_the_record_of_a_session_that_ended_is_said_to_go_nowhere() {
    let mut opened = left_on_the_rooms();
    let record = "echo all said in $1; sleep 30";
    opened.window.recorded.program = ["sh", "-c", record, "sh"].map(str::to_owned).to_vec();
    runs(&mut opened, "Record");
    let (_, ended) = opened.until("all said in");
    assert_eq!(ended, None, "the record ended the window");
    let sent = vec![Does::Send(b"this\n".to_vec())];
    let rest = opened.window.recording(sent);
    assert_eq!(rest, [], "what was sent went on");
    notes(&opened, &UNSENT);
}

// Return on its row in a list asks for it as its number does, and
// so does an ask from outside, which is told that it is opening:
// told that it was shown, its caller took a session that ended
// for one he could type to.
#[test]
fn a_session_that_ended_and_is_shown_still_is_asked_for_again_from_a_list_and_from_outside() {
    let mut opened = left_on_the_rooms();
    opened.type_in(" f");
    opened.type_in("rooms");
    opened.asked();
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    let asked = opened.asked();
    let joins = asked.iter().any(|asked| asked == "join ROOMS1");
    assert!(joins, "Return on its row asked for no join: {asked:?}");
    notes(&opened, &ASKING);
    assert_eq!(opened.window.modes.mode, Mode::Normal, "whose the keys are");
    let mut opened = left_on_the_rooms();
    let came = asks_outside(&mut opened, "ROOMS1");
    assert_eq!(opened.asked(), ["join ROOMS1"], "asked for from outside");
    let opening = Some(Ok(Came::Opening));
    assert_eq!(came, opening, "what its caller was told");
    let [ended, asking] = ASKING;
    notes(&opened, &[ended, asking, "asked from outside"]);
    // While the window turns from it still, the turn is all that
    // keeps the window: an ask for it goes on as it did.
    let mut opened = turning_to_the_gate();
    let came = asks_outside(&mut opened, "ROOMS1");
    assert_eq!(opened.asked(), [""; 0], "asked for in its own turn");
    assert_eq!(came, Some(Ok(Came::Shown)), "what its caller was told");
}

// A line a caller has the window say as it turns takes nothing
// from the line of the turn, which names the one key it hears
// then: the caller's line is said after it. Any other note it
// replaces, as each note replaces the one before.
#[test]
fn a_line_said_from_outside_as_the_window_turns_keeps_the_line_of_the_turn() {
    let mut opened = turning_to_the_gate();
    let says_outside = |opened: &mut Opened, words: &str| {
        let (answer, answered) = mpsc::channel();
        let line = crate::door::Line {
            words: words.to_owned(),
            by: None,
            at: Instant::now(),
            answer,
        };
        let said = Told::Outside(crate::door::Outside::Say(line));
        let ended = opened.window.hear(said).expect("it hears");
        assert_eq!(ended, None, "a line said from outside ended the window");
        assert_eq!(answered.try_recv(), Ok(Ok(())), "what its caller is told");
    };
    let turns = ["opening Gate on a Room", "Esc leaves it"];
    // A second takes the place of the first, and not of the turn's.
    for words in ["nothing else needs you", "the gate is coming"] {
        says_outside(&mut opened, words);
        let said = ["said from outside", words];
        notes(&opened, &[turns, said].concat());
    }
    // And the key it names leaves the turn still, for a line that
    // is no cell's as it opens: the next said takes its place.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(opened.window.opening, None, "Escape left no turn");
    notes(&opened, &ENDED);
    says_outside(&mut opened, "the gate never came");
    notes(&opened, &["said from outside", "the gate never came"]);
}
