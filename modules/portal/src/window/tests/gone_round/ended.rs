//! A buffer whose session ends while he is on another: what the row
//! under the line says of it, and what the journal is told of it
//! and of a buffer taken off the list.

use std::os::unix::net::UnixDatagram;

use super::super::*;

/// A window on the gate, the lanes its second buffer and the rooms
/// its third, and the journal it tells from here on.
fn on_the_gate_of_three(test: &str) -> (Opened, UnixDatagram) {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    let lanes = says("NEARBY", "lanes Are Woven", "quiet");
    node_says(&mut opened, &[lanes, says("ROOMS1", "Rooms Link", "quiet")]);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    buffered(&mut opened, &["NEARBY", "ROOMS1"]);
    let (heard, journal, _folder) = journal::tests::listening(test);
    opened.window.journal = journal;
    (opened, heard)
}

/// What the journal was told of buffers since it was last read, an
/// entry each, whole.
fn told(heard: &UnixDatagram) -> Vec<String> {
    let entries = std::iter::from_fn(|| journal::tests::next(heard));
    let of_buffers = |entry: &String| entry.starts_with("MESSAGE=buffer ");
    entries.filter(of_buffers).collect()
}

/// An entry of the buffer of `number` at `address`, called `name`,
/// as the journal keeps `how` it went with it.
fn entry(number: u32, (address, name): (&str, &str), how: &str) -> String {
    format!(
        "MESSAGE=buffer {number} {address} ({name}): {how}\nPRIORITY=6\n\
         SYSLOG_IDENTIFIER=portal\nPORTAL_CELL={address}\nPORTAL_NAME={name}\n\
         PORTAL_BUFFER={number}\nPORTAL_BECAME={how}\n"
    )
}

/// Hears the node let go the cells at `addresses`.
fn lets_go(opened: &mut Opened, addresses: &[&str]) {
    let cells: Vec<String> = addresses.iter().map(|at| format!("cell:{at}")).collect();
    let gone = Told::Node(Heard::Answer(json!({ "gone": cells })));
    opened.window.hear(gone).expect("it hears");
    node_says(opened, &[]);
}

/// Hears the node say the sessions at `addresses` ended.
fn says_ended(opened: &mut Opened, addresses: &[&str]) {
    let ended = |address: &&str| {
        json!({"key": format!("session:{address}"), "kind": "session", "state": "ended",
            "machine": "kestrel", "at": "2026-12-08T11:48:00.000Z"})
    };
    let states = addresses.iter().map(ended).collect();
    let heard = Told::Reach(Answered::States(Some(states)));
    opened.window.hear(heard).expect("it hears");
}

#[test]
fn a_buffer_whose_session_ends_while_he_is_on_another_is_said_once_and_journalled() {
    let (mut opened, heard) = on_the_gate_of_three("buffer-ended");
    let (lanes, rooms) = (("NEARBY", "lanes Are Woven"), ("ROOMS1", "Rooms Link"));
    let ended = "its session ended";
    // The rooms end while a note of his stands, which stays: the
    // journal alone is told.
    let his = vec!["a note of his".to_owned()];
    opened.window.modes.note = Some(his.clone());
    lets_go(&mut opened, &["ROOMS1"]);
    says_ended(&mut opened, &["ROOMS1"]);
    assert_eq!(
        opened.window.modes.note,
        Some(his),
        "his note was written over"
    );
    assert_eq!(told(&heard), [entry(3, rooms, ended)], "the rooms' end");
    // He is on the gate still as the lanes end: the row under the
    // line says which, and what says more of it. The rooms' end is
    // an old one by now.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    lets_go(&mut opened, &["NEARBY"]);
    says_ended(&mut opened, &["ROOMS1", "NEARBY"]);
    notes(&opened, &["lanes Are Woven ended", ":b 2 says what it was"]);
    assert_eq!(told(&heard), [entry(2, lanes, ended)], "the lanes' end");
    // Said again by the node, neither is said again.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    says_ended(&mut opened, &["ROOMS1", "NEARBY"]);
    assert_eq!(opened.window.modes.note, None, "an end said twice");
    assert_eq!(told(&heard), [""; 0], "an end journalled twice");
    // Which buffer left the list is read in the journal too.
    runs(&mut opened, "bd 2");
    let off = entry(2, lanes, "taken off the list");
    assert_eq!(told(&heard), [off], "the lanes taken off the list");
}

#[test]
fn buffers_whose_sessions_end_together_are_said_by_how_many() {
    let (mut opened, heard) = on_the_gate_of_three("buffers-ended");
    lets_go(&mut opened, &["NEARBY", "ROOMS1"]);
    says_ended(&mut opened, &["NEARBY", "ROOMS1"]);
    notes(&opened, &["2 buffers ended", ":ls lists them"]);
    let (lanes, rooms) = (("NEARBY", "lanes Are Woven"), ("ROOMS1", "Rooms Link"));
    let ended = "its session ended";
    let each = [entry(2, lanes, ended), entry(3, rooms, ended)];
    assert_eq!(told(&heard), each, "each end, by its number");
}
