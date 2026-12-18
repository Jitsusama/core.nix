//! A cell that is its own record: one whose session has no screen
//! of pi's, which the node's reader has the window open by the
//! program that writes a record. What the window knows it by, what
//! its line says of it, where the keys that begin typing go and
//! what becomes of anything else sent it.

use std::sync::mpsc;

use super::super::naming::until_its_join_ends;
use super::said::{say, sent};
use super::*;
use crate::modes::Mode;
use crate::node::line::Say;

/// What stands in for the program that writes a record: it says
/// whose it is and then the one line it is given, so a line it was
/// never given is one it can still be seen to read.
const RECORD: &str = "echo all said in $1; read -r heard; echo record heard $heard; sleep 30";

/// What the row under the line says of such a cell.
const OWN: [&str; 2] = ["no screen of pi's: its record", "i opens your line to it"];

/// What the line says of something sent such a cell.
const UNSCREENED: &str = "this session has no screen of pi's";

/// The node's answer that the cell at `address` is opened as its
/// record: by the window's own program for one and its session.
pub(super) fn opens_as_its_record(opened: &Opened, address: &str) -> Told {
    let cell = cells::at(&opened.window.held, address).expect("it's held");
    let mut words = opened.window.recorded.program.clone();
    words.push(cell.session.clone());
    Told::Reach(Answered::Words(Box::new(cell), Ok(words)))
}

/// A window on the gate, the mirror its second buffer and shown,
/// opened as its own record, with what the window sends to be said
/// kept to read.
pub(super) fn on_its_record() -> (Opened, mpsc::Receiver<Say>) {
    let mut opened = recorded_by("echo the gate; sleep 30", RECORD);
    let (says, said) = mpsc::channel();
    opened.window.beheld.says = Some(says);
    runs(&mut opened, "e MIRROR");
    assert_eq!(opened.asked(), ["join MIRROR"], "the mirror, asked for");
    let record = opens_as_its_record(&opened, "MIRROR");
    opened.window.hear(record).expect("it hears");
    opened.until("all said in s2");
    (opened, said)
}

#[test]
fn a_cell_opened_by_the_record_s_program_is_its_own_record_and_the_line_says_so() {
    let (mut opened, _said) = on_its_record();
    assert!(opened.window.is_its_record(), "the mirror, joined so");
    assert_eq!(opened.window.rests(), Some(&OWN.map(str::to_owned)[..]));
    // The row under the line says it once nothing else is said
    // there, and the cell's record is no page over it.
    opened.type_in("gg");
    assert_eq!(opened.window.modes.note, None, "a note is said still");
    let rows = opened.rows();
    assert_eq!(rows[14], OWN.join(" \u{b7} "), "under the line");
    assert_eq!(opened.window.record_says(), None, "a page is over it");
    // A cell joined by any other words is its own screen, though
    // the window's program for a record opens them.
    runs(&mut opened, "b 1");
    opened.hears_joined("GATE01", "echo the gate; sleep 30");
    opened.until("the gate");
    assert!(!opened.window.is_its_record(), "the gate, a shell's");
    assert_eq!(opened.window.rests(), None, "the line under the gate");
    opened.type_in("i");
    assert_eq!(opened.window.modes.mode, Mode::Cell, "i at the gate");
}

#[test]
fn a_cell_that_is_its_own_record_is_said_looked_at_for_nothing_and_any_other_is_as_ever() {
    let (opens, state) = showing("shows-own", "echo the gate; sleep 30", Came::Named);
    let mut opened = window_on(opens, (60, 15));
    opened.until("the gate");
    opened.window.recorded.program = ["sh", "-c", RECORD, "sh"].map(str::to_owned).to_vec();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let said = |name: &str| shown_under(&state, name);
    let names = ["kitty-4242", "GATE01"];
    // The gate's screen is in front of him, and is said so.
    for name in names {
        assert_eq!(said(name).as_deref(), Some("GATE01"), "the gate, {name}");
    }
    // The mirror is shown as its record, whose page writes nothing
    // its session asks him: no look is said, so what it comes to
    // ask rings as it does from a cell he can't see.
    runs(&mut opened, "e MIRROR");
    let record = opens_as_its_record(&opened, "MIRROR");
    opened.window.hear(record).expect("it hears");
    opened.until("all said in s2");
    assert!(opened.window.is_its_record(), "the mirror, joined so");
    for name in names {
        assert_eq!(said(name), None, "its record said looked at, {name}");
    }
    // Nor with his line to it open, nor once he has said it.
    opened.type_in("i");
    let line = Mode::Command("Say ".to_owned());
    assert_eq!(opened.window.modes.mode, line, "i at its record");
    for name in names {
        assert_eq!(said(name), None, "said looked at from his line, {name}");
    }
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    for name in names {
        assert_eq!(said(name), None, "said looked at after his line, {name}");
    }
    // A cell with a screen shown after it is said as ever.
    runs(&mut opened, "b 1");
    opened.hears_joined("GATE01", "echo the gate; sleep 30");
    opened.until("the gate");
    for name in names {
        assert_eq!(
            said(name).as_deref(),
            Some("GATE01"),
            "the gate again, {name}"
        );
    }
}

#[test]
fn keys_that_begin_typing_at_a_cell_that_is_its_own_record_open_his_line_to_it() {
    let (mut opened, said) = on_its_record();
    let line = Mode::Command("Say ".to_owned());
    let mirror = [say("MIRROR", "The Mirror Builds", "mend it")];
    // Each key is read well after the Return before it, which
    // read sooner would be that Return held on, and nobody's.
    let mut at = Instant::now();
    for begins in [KeyCode::Char('i'), KeyCode::Char('a'), KeyCode::Enter] {
        at += Duration::from_secs(5);
        opened.pressed_at(begins, at);
        assert_eq!(opened.window.modes.mode, line, "after {begins:?}");
        assert!(!opened.window.types_to_the_cell(), "{begins:?} gave keys");
        // What he types is his line to that cell, and Return says it.
        typed_at(&mut opened, "mend it", at);
        assert_eq!(sent(&said), mirror, "what {begins:?} and words said");
        assert!(in_normal(&opened), "the keys after {begins:?} and Return");
    }
    // Over a page of its own session too, which stays.
    runs(&mut opened, "Record");
    assert!(opened.window.record_says().is_some(), "no page shown");
    at += Duration::from_secs(5);
    opened.pressed_at(KeyCode::Char('i'), at);
    assert_eq!(opened.window.modes.mode, line, "i over its own page");
    assert!(opened.window.record_says().is_some(), "i took the page");
    typed_at(&mut opened, "mend it", at);
    assert_eq!(sent(&said), mirror, "his line over its own page");
    runs(&mut opened, "q");
    // Under the window's own page the cell is shown first, as any
    // is, and his line opens to it as the same key is heard.
    runs(&mut opened, "messages");
    opened.until("all said in --notes");
    at += Duration::from_secs(5);
    opened.pressed_at(KeyCode::Char('i'), at);
    assert_eq!(opened.window.record_says(), None, "the messages stayed");
    assert_eq!(opened.window.modes.mode, line, "i over the messages");
}

#[test]
fn what_is_sent_a_cell_that_is_its_own_record_goes_nowhere_and_the_line_says_so() {
    let (mut opened, _said) = on_its_record();
    let says = ":Say tells it your words";
    let sends = |opened: &mut Opened, bytes: &[u8]| {
        let rest = opened.window.recording(vec![Does::Send(bytes.to_vec())]);
        assert_eq!(rest, [], "what was sent went on to its screen");
    };
    sends(&mut opened, b"this\n");
    notes(&opened, &["nothing sent", UNSCREENED, says]);
    // Its Escape cancels nothing, which no words would have either.
    sends(&mut opened, &[0x1b]);
    notes(&opened, &["nothing cancelled", UNSCREENED]);
    // So it is under a page of its own session, which a cell with
    // a screen is sent through.
    runs(&mut opened, "Record");
    assert!(opened.window.record_says().is_some(), "no page shown");
    sends(&mut opened, b"this\n");
    notes(&opened, &["nothing sent", UNSCREENED, says]);
    runs(&mut opened, "q");
    assert_eq!(opened.window.record_says(), None, ":q kept the page");
    // The program was given none of it: the first line it reads is
    // one handed it now.
    opened.window.joined.write(b"that\n".to_vec());
    opened.until("record heard that");
}

#[test]
fn a_cell_that_is_its_own_record_keeps_a_record_s_rows_and_is_read_from_its_first() {
    // More lines than a cell's screen keeps, each of one row.
    let long = "i=1; while [ $i -le 10100 ]; do echo line $i; i=$((i+1)); done; \
                printf 'all said in %s' \"$1\"; sleep 30";
    let mut opened = recorded_by("echo the gate; sleep 30", long);
    runs(&mut opened, "e MIRROR");
    let record = opens_as_its_record(&opened, "MIRROR");
    opened.window.hear(record).expect("it hears");
    opened.until("all said in s2");
    opened.type_in("gg");
    assert_eq!(opened.rows()[0], "line 1", "the first row from its top");
}

#[test]
fn a_join_made_again_by_the_record_s_program_is_the_cell_s_own_record() {
    // A lone window whose join has run a while and then ends is
    // joined again where it was, by the words the node says then.
    let mut opened = opened_in("echo ready; read -r go; exit 1", (60, 15));
    opened.until("ready");
    opened.window.recorded.program = ["sh", "-c", RECORD, "sh"].map(str::to_owned).to_vec();
    node_says(
        &mut opened,
        &[turned("GATE01", "Gate on a Room", "moving", 10)],
    );
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let long = Instant::now().checked_sub(Duration::from_secs(10));
    opened
        .window
        .rejoins
        .made(long.expect("a clock ten seconds old"));
    opened.window.joined.write(b"\n".to_vec());
    until_its_join_ends(&mut opened);
    assert!(!opened.window.is_its_record(), "one joined by a shell");
    let asks = woken_at(&mut opened, Instant::now() + Duration::from_secs(1));
    assert_eq!(asks, None, "the wait for a join ended the window");
    assert_eq!(opened.asked(), ["join GATE01"], "its cell, asked for");
    let record = opens_as_its_record(&opened, "GATE01");
    opened.window.hear(record).expect("it hears");
    // The node names the gate's session by its address there.
    opened.until("all said in GATE01");
    assert!(opened.window.is_its_record(), "the gate, joined again so");
}
