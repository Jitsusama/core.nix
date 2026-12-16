//! What he types while the session shown is waited for: it is
//! kept, sent once a join made again shows something, and said
//! unsent where the wait ends with none.

use super::super::super::*;
use super::super::{WAITING, has_lasted, its_join_ends, journalled, until_its_join_ends};
use super::{
    AGAIN, alone_on_a_gate_that_ends_with, its_join_is_lost, joined_by_a_way_that_shows_nothing,
};

/// What the line says first of what a wait keeps.
const KEPT: &str = "kept to send";

// What he types while a session's end or a join lost is waited out
// went to a join that was gone with nothing said, and then was
// said to go nowhere: a session that takes up newer tools is gone
// for seconds, and what he typed in them went nowhere. It is kept,
// and the line says so and then what it says of the wait.
#[test]
fn a_key_typed_while_an_end_is_waited_out_is_kept_and_said_so() {
    let mut opened = alone_on_a_gate_that_ends_with(0);
    opened.window.leaves = crate::chords::leaving(true);
    opened.type_in("i");
    opened.window.joined.write(b"\n".to_vec());
    until_its_join_ends(&mut opened);
    opened.type_in("x");
    let ended = "Gate on a Room ended";
    let closes = "Esc, then :q closes";
    notes(&opened, &[KEPT, ended, WAITING, closes]);
    assert!(!in_normal(&opened), "a key kept took the keys");
    // And so over a join lost, which no session's end explains.
    let mut opened = alone_on_a_gate_that_ends_with(1);
    opened.type_in("i");
    its_join_is_lost(&mut opened, "Gate on a Room");
    opened.type_in("x");
    let lost = "the join to Gate on a Room ended";
    notes(&opened, &[KEPT, lost, AGAIN]);
}

/// Types two letters to the rooms as they are waited for, which
/// are kept, and wakes the window a second on, which asks for
/// the rooms. Gives when their join ended.
fn types_on_into_the_wait(opened: &mut Opened) -> Instant {
    opened.type_in("i");
    its_join_ends(opened);
    opened.type_in("on");
    notes(opened, &[KEPT, "Rooms Link to Rooms ended", WAITING]);
    let ended = Instant::now();
    let asks = woken_at(opened, ended + Duration::from_secs(1));
    assert_eq!(asks, None, "the wait ended the window");
    assert_eq!(opened.asked(), ["join ROOMS1"], "the rooms, asked for");
    ended
}

/// Hears what the window is told until the join shown has said
/// once that its screen changed.
fn until_its_screen_changes(opened: &mut Opened) {
    let mut changed = false;
    while !changed {
        let told = opened.told.recv_timeout(PATIENCE);
        let told = told.expect("the join shown never said its screen changed");
        changed = matches!(&told, Told::Cell(join, Said::Wakeup) if *join == opened.window.join);
        opened.window.hear(told).expect("it hears");
    }
}

// What a wait kept goes to the join made again as its screen
// first shows something, with no key of his and no look of the
// window's at its wait to send it: what he typed is with the
// session as he sees it back, and not a second after.
#[test]
fn what_a_wait_keeps_is_sent_as_its_session_first_shows() {
    let (heard, journal, folder) = crate::journal::tests::listening("drawn");
    let mut opened = on_rooms_that_end_with(3);
    opened.window.journal = journal;
    types_on_into_the_wait(&mut opened);
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    let script = "echo rooms begun; read -r word; echo heard $word; sleep 30";
    opened.hears_joined("ROOMS1", script);
    opened.until("heard on");
    notes(&opened, &["Rooms Link to Rooms ended", WAITING]);
    let said: Vec<String> = (0..2).map(|_| journalled(&heard)).collect();
    assert!(
        said[1].contains(" its join was sent 3 bytes typed in its wait\n"),
        "what was kept and sent was journalled as {said:?}"
    );
    crate::journal::tests::gone(&folder);
}

// A join made again that has said something and shows nothing is
// sent none of it: a session is read by its screen.
#[test]
fn what_a_wait_keeps_is_not_sent_to_a_screen_that_shows_nothing() {
    let mut opened = on_rooms_that_end_with(3);
    types_on_into_the_wait(&mut opened);
    opened.hears_joined("ROOMS1", "printf '\\033[?25l'; sleep 30");
    until_its_screen_changes(&mut opened);
    notes(&opened, &[KEPT, "Rooms Link to Rooms ended", WAITING]);
}

#[test]
fn what_a_wait_keeps_is_sent_once_its_session_shows_again() {
    let (heard, journal, folder) = crate::journal::tests::listening("kept");
    let mut opened = on_rooms_that_end_with(3);
    opened.window.journal = journal;
    let ended = types_on_into_the_wait(&mut opened);
    opened.hears_joined(
        "ROOMS1",
        "echo rooms begun; read -r word; echo heard $word; sleep 30",
    );
    opened.until("rooms begun");
    // A key typed once the join shows goes after those kept, in
    // his order, before the window is next woken for its wait.
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    opened.until("heard on");
    // Nothing is kept now: the line says the wait alone, and a
    // key goes to the join as any does.
    notes(&opened, &["Rooms Link to Rooms ended", WAITING]);
    opened.type_in("z");
    notes(&opened, &["Rooms Link to Rooms ended", WAITING]);
    let soon = ended + Duration::from_secs(2);
    assert_eq!(woken_at(&mut opened, soon), None, "it ended at a join");
    let said: Vec<String> = (0..2).map(|_| journalled(&heard)).collect();
    assert!(
        said[1].contains(" its join was sent ") && said[1].contains(" bytes typed in its wait\n"),
        "what was kept and sent was journalled as {said:?}"
    );
    // The session began again as any does, and nothing is kept on.
    let lasted = has_lasted(soon, 2);
    assert_eq!(woken_at(&mut opened, lasted), None, "it ended once begun");
    notes(&opened, &["Rooms Link to Rooms began again"]);
    opened.type_in("x");
    notes(&opened, &["Rooms Link to Rooms began again"]);
    crate::journal::tests::gone(&folder);
}

// A join that shows nothing has joined nothing, and what he types
// to it went into a way that hung: it is kept as with no join,
// and the turn at the wait's end says that none of it was sent.
#[test]
fn what_a_wait_keeps_for_a_join_that_shows_nothing_is_said_unsent_as_it_turns() {
    let (heard, journal, folder) = crate::journal::tests::listening("unsent");
    let mut opened = on_rooms_that_end_with(0);
    opened.window.journal = journal;
    opened.type_in("i");
    its_join_ends(&mut opened);
    joined_by_a_way_that_shows_nothing(&mut opened, "ROOMS1");
    opened.type_in("xy");
    notes(&opened, &[KEPT, "Rooms Link to Rooms ended", WAITING]);
    let passed = Instant::now() + Duration::from_secs(60);
    assert_eq!(woken_at(&mut opened, passed), None, "it ended the window");
    assert_eq!(opened.asked(), ["join GATE01"], "it stayed on a blank join");
    opened.hears_joined("GATE01", "echo the gate now; sleep 30");
    opened.until("the gate now");
    let unsent = "nothing kept was sent";
    notes(
        &opened,
        &["Rooms Link to Rooms ended", unsent, ":bd 2 unlists it"],
    );
    let said: Vec<String> = (0..3).map(|_| journalled(&heard)).collect();
    assert!(
        said[2].contains(" its join was sent none of 2 bytes typed in its wait\n"),
        "what was kept and never sent was journalled as {said:?}"
    );
    crate::journal::tests::gone(&folder);
}

// A wait keeps so much and no more: what is typed past it is said
// to go nowhere, as all of it was before, and what is kept stays.
// It keeps nothing after a piece it had no room for, however
// short: what is sent is what he typed up to there, whole, and
// never that with a piece gone from its middle. Once that is
// sent the wait keeps again, should its join end once more.
#[test]
fn what_is_typed_past_what_a_wait_keeps_is_said_to_go_nowhere() {
    let (heard, journal, folder) = crate::journal::tests::listening("past");
    let mut opened = on_rooms_that_end_with(3);
    opened.window.journal = journal;
    opened.type_in("i");
    its_join_ends(&mut opened);
    opened.type_in(&"x".repeat(1023));
    notes(&opened, &[KEPT, "Rooms Link to Rooms ended", WAITING]);
    let sent = "nothing sent";
    for past in ["\u{e9}", "y"] {
        opened.type_in(past);
        notes(&opened, &[sent, "Rooms Link to Rooms ended", WAITING]);
    }
    let ended = Instant::now();
    let asks = woken_at(&mut opened, ended + Duration::from_secs(1));
    assert_eq!(asks, None, "the wait ended the window");
    assert_eq!(opened.asked(), ["join ROOMS1"], "the rooms, asked for");
    opened.hears_joined("ROOMS1", "echo rooms begun; read -r go; exit 3");
    // What was kept is sent as the join shows its first words,
    // and fills its screen as it is typed back, those words gone
    // off its top: the join is read by what was sent.
    opened.until("xxxx");
    let soon = ended + Duration::from_secs(2);
    assert_eq!(woken_at(&mut opened, soon), None, "it ended at a join");
    let said: Vec<String> = (0..2).map(|_| journalled(&heard)).collect();
    assert!(
        said[1].contains(" its join was sent 1023 bytes typed in its wait\n"),
        "what was kept and sent was journalled as {said:?}"
    );
    opened.window.joined.write(b"\n".to_vec());
    until_its_join_ends(&mut opened);
    opened.type_in("z");
    notes(&opened, &[KEPT, "Rooms Link to Rooms ended", WAITING]);
    crate::journal::tests::gone(&folder);
}

/// What the journal is told of the wait for the rooms once he
/// has left it with two bytes kept.
/// What the clipboard's thread says it held for the rooms.
fn held_for_the_rooms(opened: &mut Opened, held: clipboard::Held) {
    let held = Ok(held);
    let address = "ROOMS1".to_owned();
    let read = Told::Pasted(clipboard::Read { address, held });
    opened.window.hear(read).expect("it hears");
}

// What he puts or pastes in that wait is his words as what he
// types is, and was said to go nowhere, no clipboard read for it.
// The clipboard is read as over a session that runs, and what it
// held is kept behind what he typed before it came: its words,
// a picture being carried nowhere and said as it was.
#[test]
fn what_is_put_while_an_end_is_waited_out_is_kept_behind_what_he_typed() {
    let (heard, journal, folder) = crate::journal::tests::listening("put");
    let mut opened = on_rooms_that_end_with(3);
    opened.window.journal = journal;
    opened.window.clipboard.with = Some("reads-it");
    its_join_ends(&mut opened);
    opened.type_in("p");
    let asked = opened.copied.try_iter().map(|ask| (ask.address, ask.times));
    let asked: Vec<(String, u32)> = asked.collect();
    let once = [("ROOMS1".to_owned(), 1)];
    assert_eq!(asked, once, "a put in a wait asked the clipboard");
    let (ends, bytes) = ("png", b"\x89PNG".to_vec());
    held_for_the_rooms(&mut opened, clipboard::Held::Picture { ends, bytes });
    let sent = "nothing sent";
    notes(&opened, &[sent, "Rooms Link to Rooms ended", WAITING]);
    assert_eq!(opened.sent.try_iter().count(), 0, "a picture was sent");
    opened.type_in("i");
    opened.type_in("on");
    held_for_the_rooms(&mut opened, clipboard::Held::Words("e\n".to_owned()));
    notes(&opened, &[KEPT, "Rooms Link to Rooms ended", WAITING]);
    let asks = woken_at(&mut opened, Instant::now() + Duration::from_secs(1));
    assert_eq!(asks, None, "the wait ended the window");
    let script = "echo rooms begun; read -r word; echo heard $word; sleep 30";
    opened.hears_joined("ROOMS1", script);
    opened.until("heard one");
    let said: Vec<String> = (0..2).map(|_| journalled(&heard)).collect();
    assert!(
        said[1].contains(" its join was sent 4 bytes typed in its wait\n"),
        "what was typed, put and sent was journalled as {said:?}"
    );
    crate::journal::tests::gone(&folder);
}

// A join made again that shows nothing was pasted into, ahead of
// what he typed and its wait kept: a paste is kept there as a key
// is, the line saying so.
#[test]
fn what_is_pasted_over_a_join_that_shows_nothing_is_kept() {
    let mut opened = on_rooms_that_end_with(0);
    its_join_ends(&mut opened);
    joined_by_a_way_that_shows_nothing(&mut opened, "ROOMS1");
    held_for_the_rooms(&mut opened, clipboard::Held::Words("stray".to_owned()));
    notes(&opened, &[KEPT, "Rooms Link to Rooms ended", WAITING]);
}

const LEFT: &str = "MESSAGE=over ROOMS1 (Rooms Link to Rooms) its join was sent none of 2 bytes";

/// Types two bytes to the rooms as they are waited for, and goes
/// to the gate, the other buffer, which is asked for.
fn leaves_the_wait_with_two_kept(opened: &mut Opened) {
    opened.type_in("i");
    its_join_ends(opened);
    opened.type_in("on");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(opened, "b 1");
}

// A wait he left for another buffer is over, and what it kept
// went with it unsaid: the journal is told that none was sent.
#[test]
fn what_a_wait_he_left_kept_is_journalled_as_unsent() {
    let (heard, journal, folder) = crate::journal::tests::listening("left");
    let mut opened = on_rooms_that_end_with(3);
    opened.window.journal = journal;
    leaves_the_wait_with_two_kept(&mut opened);
    asked_for_and_shown(&mut opened, "GATE01");
    let later = Instant::now() + Duration::from_secs(1);
    assert_eq!(woken_at(&mut opened, later), None, "it ended where he went");
    let said: Vec<String> = (0..2).map(|_| journalled(&heard)).collect();
    assert!(
        said[1].starts_with(&format!("{LEFT} typed in its wait\n")),
        "what a wait he left kept was journalled as {said:?}"
    );
    crate::journal::tests::gone(&folder);
}

// So is the journal told where the cell he went to ends before
// the window next looks at its wait, whose own wait takes its place.
#[test]
fn what_a_wait_that_gave_way_kept_is_journalled_as_unsent() {
    let (heard, journal, folder) = crate::journal::tests::listening("gave");
    let mut opened = on_rooms_that_end_with(3);
    opened.window.journal = journal;
    leaves_the_wait_with_two_kept(&mut opened);
    assert_eq!(opened.asked(), ["join GATE01"], "the gate, asked for");
    opened.hears_joined("GATE01", "echo at the gate; exit 3");
    until_its_join_ends(&mut opened);
    let said: Vec<String> = (0..3).map(|_| journalled(&heard)).collect();
    assert!(
        said[1].starts_with("MESSAGE=over GATE01 ")
            && said[2].starts_with(&format!("{LEFT} typed in its wait\n")),
        "what a wait that gave way kept was journalled as {said:?}"
    );
    crate::journal::tests::gone(&folder);
}
