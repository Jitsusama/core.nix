//! A buffer whose session ends while he is on another: what the row
//! under the line says of it, what the journal is told of it and
//! of a buffer taken off the list, and how the line counts it
//! until he has looked at it.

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

/// Wakes the window once an end it has heard by now has stood as
/// long as the row holds one from him, a minute, and a second on.
fn it_has_stood(opened: &mut Opened) {
    let on = Instant::now() + Duration::from_secs(61);
    assert_eq!(woken_at(opened, on), None, "a wake ended the window");
}

/// Hears the node say the sessions at `addresses` ended, days
/// before any case here runs.
fn says_ended(opened: &mut Opened, addresses: &[&str]) {
    says_ended_at(opened, addresses, "2026-12-08T11:48:00.000Z");
}

/// Hears the node say the sessions at `addresses` ended `at` that
/// instant.
fn says_ended_at(opened: &mut Opened, addresses: &[&str], at: &str) {
    let ended = |address: &&str| {
        json!({"key": format!("session:{address}"), "kind": "session", "state": "ended",
            "machine": "kestrel", "at": at})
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
    // The rooms end while a note of his stands, which stays once
    // their end has stood: the journal alone is told.
    let his = vec!["a note of his".to_owned()];
    opened.window.modes.note = Some(his.clone());
    lets_go(&mut opened, &["ROOMS1"]);
    says_ended(&mut opened, &["ROOMS1"]);
    it_has_stood(&mut opened);
    assert_eq!(
        opened.window.modes.note,
        Some(his),
        "his note was written over"
    );
    assert_eq!(told(&heard), [entry(3, rooms, ended)], "the rooms' end");
    // He is on the gate still as the lanes end: the row under the
    // line says which, and what says more of it, once that end
    // has stood and no sooner. The rooms' end is an old one by now.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    lets_go(&mut opened, &["NEARBY"]);
    says_ended(&mut opened, &["ROOMS1", "NEARBY"]);
    assert_eq!(opened.window.modes.note, None, "an end said as it came");
    it_has_stood(&mut opened);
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
    it_has_stood(&mut opened);
    notes(&opened, &["2 buffers ended", ":ls lists them"]);
    let (lanes, rooms) = (("NEARBY", "lanes Are Woven"), ("ROOMS1", "Rooms Link"));
    let ended = "its session ended";
    let each = [entry(2, lanes, ended), entry(3, rooms, ended)];
    assert_eq!(told(&heard), each, "each end, by its number");
}

/// Hears the node say the session at `address` ended and what it
/// does about bringing it back, as it says of every session of a
/// machine that started again.
fn says_returning(opened: &mut Opened, address: &str, returning: &str) {
    let state = json!({"key": format!("session:{address}"), "kind": "session",
        "state": "ended", "machine": "kestrel", "at": "2026-12-08T11:48:00.000Z",
        "returning": {"state": returning}});
    let heard = Told::Reach(Answered::States(Some(vec![state])));
    opened.window.hear(heard).expect("it hears");
}

/// A machine that starts again ends every session it ran, and its
/// node says of each that it ended and that it is brought back. He
/// starts his machines again at every update: said and counted as
/// ended, every buffer of his would be, each time, minutes before
/// it came back.
#[test]
fn a_session_the_node_brings_back_is_no_end_until_the_node_lets_it_go() {
    let (mut opened, heard) = on_the_gate_of_three("buffer-returns");
    opened.window.theme = marked();
    let rooms = ("ROOMS1", "Rooms Link");
    lets_go(&mut opened, &["ROOMS1"]);
    for returning in ["waits", "asked"] {
        says_returning(&mut opened, "ROOMS1", returning);
        let note = &opened.window.modes.note;
        assert_eq!(*note, None, "one that {returning} said ended");
        assert_eq!(told(&heard), [""; 0], "one that {returning} journalled");
        assert_eq!(counted(&mut opened), "", "one that {returning} counted");
    }
    // The node keeps it no more: now it has ended, and is said so.
    says_returning(&mut opened, "ROOMS1", "let-go");
    it_has_stood(&mut opened);
    notes(&opened, &["Rooms Link ended", ":b 3 says what it was"]);
    let ended = [entry(3, rooms, "its session ended")];
    assert_eq!(told(&heard), ended, "the end of one let go");
    assert_eq!(counted(&mut opened), "# 1", "one let go");
}

/// The window's theme with a mark for what stopped, which the
/// count of ended buffers wears.
fn marked() -> Theme {
    let marks = [
        ("separator", "\u{b7}"),
        ("waitsOnJoel", "W"),
        ("stopped", "#"),
    ];
    Theme::of(&[], &marks)
}

/// What the line counts of ended buffers once no note stands in
/// the counts' place, from its mark on; nothing where it counts
/// none.
fn counted(opened: &mut Opened) -> String {
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let rows = opened.rows();
    let line = &rows[rows.len() - 2];
    let count = line.split_once('#').map(|(_, count)| format!("#{count}"));
    count.unwrap_or_default()
}

#[test]
fn an_ended_buffer_is_counted_on_the_line_until_he_looks_at_it_or_takes_it_off() {
    let (mut opened, _heard) = on_the_gate_of_three("buffer-counted");
    opened.window.theme = marked();
    assert_eq!(counted(&mut opened), "", "none ended and one is counted");
    lets_go(&mut opened, &["NEARBY", "ROOMS1"]);
    says_ended(&mut opened, &["NEARBY", "ROOMS1"]);
    assert_eq!(counted(&mut opened), "# 2", "the two that ended");
    // He asks for the rooms and is told what they were: that is
    // his look at them.
    runs(&mut opened, "b 3");
    assert_eq!(counted(&mut opened), "# 1", "one he has looked at since");
    // Said ended again by the node, neither is a new end.
    says_ended(&mut opened, &["NEARBY", "ROOMS1"]);
    assert_eq!(counted(&mut opened), "# 1", "an old end counted anew");
    // The lanes leave the list, and the count with them.
    runs(&mut opened, "bd 2");
    assert_eq!(counted(&mut opened), "", "a buffer off the list counted");
}

#[test]
fn a_session_that_begins_again_is_counted_no_more_and_anew_at_its_next_end() {
    let (mut opened, _heard) = on_the_gate_of_three("buffer-begun-again");
    opened.window.theme = marked();
    let rooms = || says("ROOMS1", "Rooms Link", "quiet");
    lets_go(&mut opened, &["ROOMS1"]);
    says_ended(&mut opened, &["ROOMS1"]);
    assert_eq!(counted(&mut opened), "# 1", "the rooms' end");
    // The node holds the rooms again: nothing ended that stands.
    node_says(&mut opened, &[rooms()]);
    assert_eq!(counted(&mut opened), "", "one that began again");
    // Its next end he looks at, and the one after is news again.
    lets_go(&mut opened, &["ROOMS1"]);
    says_ended(&mut opened, &["ROOMS1"]);
    runs(&mut opened, "b 3");
    assert_eq!(counted(&mut opened), "", "an end he has looked at");
    node_says(&mut opened, &[rooms()]);
    lets_go(&mut opened, &["ROOMS1"]);
    says_ended(&mut opened, &["ROOMS1"]);
    assert_eq!(counted(&mut opened), "# 1", "an end after his look");
}

#[test]
fn a_buffer_he_was_on_as_its_session_ended_is_not_counted() {
    let mut opened = on_rooms_that_end_with(0);
    opened.window.theme = marked();
    let closed = naming::its_join_ends_for_good(&mut opened);
    assert_eq!(closed, None, "the window closed as its join ended");
    opened.until("opening Gate on a Room");
    let asked = opened.asked();
    assert!(asked.contains(&"join GATE01".to_owned()), "{asked:?}");
    opened.hears_joined("GATE01", "echo the gate again; sleep 30");
    opened.until("the gate again");
    // The window said the rooms ended as it turned from them: the
    // node's word of it after is of an end he watched, said on no
    // row again.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    lets_go(&mut opened, &["ROOMS1"]);
    says_ended(&mut opened, &["ROOMS1"]);
    let said = opened.window.modes.note.clone();
    assert_eq!(said, None, "an end he watched is said again");
    let became = opened
        .window
        .buffers
        .was("ROOMS1")
        .and_then(|was| was.became);
    assert!(became.is_some(), "the node's word of its end wasn't taken");
    assert_eq!(counted(&mut opened), "", "an end he watched is counted");
}

/// The list shows which ended and says of none what it was: his
/// coming to it is no look at any. Return on a row asks for that
/// buffer as its number does.
#[test]
fn the_list_alone_is_no_look_and_return_on_an_ended_buffers_row_is_one() {
    let (mut opened, _heard) = on_the_gate_of_three("buffer-listed");
    opened.window.theme = marked();
    lets_go(&mut opened, &["NEARBY", "ROOMS1"]);
    says_ended(&mut opened, &["NEARBY", "ROOMS1"]);
    runs(&mut opened, "ls");
    assert_eq!(counted(&mut opened), "# 2", "the list alone was a look");
    runs(&mut opened, "ls");
    opened.type_in("jj");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    let said = opened.window.modes.note.clone().unwrap_or_default();
    assert_eq!(said[..1], ["no cell: Rooms Link"], "Return on its row");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(counted(&mut opened), "# 1", "Return on its row is no look");
}

/// The sessions a machine's restart ends and its node then won't
/// bring back are the ones he most needs told of, and the line
/// says of each why the node holds none: asking for one is his
/// look at it, as at any that ended.
#[test]
fn asking_for_a_buffer_the_node_won_t_bring_back_is_his_look_at_it() {
    for (returning, why) in [("let-go", "let go"), ("failed", "not brought back")] {
        let journal = format!("buffer-{returning}");
        let (mut opened, _heard) = on_the_gate_of_three(&journal);
        opened.window.theme = marked();
        lets_go(&mut opened, &["ROOMS1"]);
        says_returning(&mut opened, "ROOMS1", returning);
        assert_eq!(counted(&mut opened), "# 1", "one the node {why}");
        runs(&mut opened, "b 3");
        let said = opened.window.modes.note.clone().unwrap_or_default();
        assert_eq!(said[..2], ["no cell: Rooms Link", why], "what it was");
        assert_eq!(counted(&mut opened), "", "his look at one {why}");
    }
}

/// The window waits a minute for a session to begin again before
/// it turns from its buffer, and the node may say the end inside
/// that minute: he is on the buffer still, watching it.
#[test]
fn an_end_the_node_says_while_the_window_waits_on_it_is_one_he_watched() {
    let mut opened = on_rooms_that_end_with(0);
    opened.window.theme = marked();
    naming::its_join_ends(&mut opened);
    lets_go(&mut opened, &["ROOMS1"]);
    says_ended(&mut opened, &["ROOMS1"]);
    let counts = opened.window.unlooked();
    assert_eq!(counts, 0, "an end he is watching is counted");
    let closed = woken_at(&mut opened, Instant::now() + Duration::from_secs(60));
    assert_eq!(closed, None, "the window closed as its wait ended");
    opened.until("opening Gate on a Room");
    opened.hears_joined("GATE01", "echo the gate again; sleep 30");
    opened.until("the gate again");
    says_ended(&mut opened, &["ROOMS1"]);
    assert_eq!(counted(&mut opened), "", "an end he watched is counted");
}

/// A clock that stands a minute into 2027.
fn a_minute_in() -> i64 {
    crate::cells::seconds("2027-01-01T00:01:00Z").unwrap_or_default()
}

/// A clock that stands where 2027 begins.
fn as_2027_began() -> i64 {
    crate::cells::seconds("2027-01-01T00:00:00Z").unwrap_or_default()
}

/// A clock that stands 42 s into 2027.
fn most_of_a_minute_in() -> i64 {
    crate::cells::seconds("2027-01-01T00:00:42Z").unwrap_or_default()
}

/// Wakes a window that waits for the rooms once its minute has
/// run out, by a clock a minute into 2027, and hears it turn to
/// the gate.
fn turns_to_the_gate(opened: &mut Opened) {
    opened.window.clock = a_minute_in;
    let closed = woken_at(opened, Instant::now() + Duration::from_secs(60));
    assert_eq!(closed, None, "the window closed as its wait ended");
    opened.until("opening Gate on a Room");
    opened.hears_joined("GATE01", "echo the gate again; sleep 30");
    opened.until("the gate again");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
}

/// A window that turned to the gate from the second of its
/// buffers, whose session ended as 2027 began, by the clock then,
/// and did not begin again inside the window's minute, by the
/// clock as that ran out; the line's counts are marked.
fn turned_from_one_that_ended() -> Opened {
    let mut opened = on_rooms_that_end_with(0);
    opened.window.theme = marked();
    opened.window.clock = as_2027_began;
    naming::its_join_ends(&mut opened);
    turns_to_the_gate(&mut opened);
    opened
}

/// The end he watched is the one the node puts no more than half
/// a minute past the end of the join the window turned from, by
/// this machine's clock: a second more and it is another end.
#[test]
fn an_end_is_the_one_he_watched_up_to_thirty_seconds_past_its_join_s_end() {
    for (second, counts) in [("30", ""), ("31", "# 1")] {
        let mut opened = turned_from_one_that_ended();
        lets_go(&mut opened, &["ROOMS1"]);
        let at = format!("2027-01-01T00:00:{second}.000Z");
        says_ended_at(&mut opened, &["ROOMS1"], &at);
        let counted = counted(&mut opened);
        assert_eq!(counted, counts, "an end {second} s past its join's");
    }
}

/// A session that begins again inside the window's wait and falls
/// again is watched to that fall: the end he watched is the one
/// the node puts no more than half a minute past it, however long
/// before it the wait began.
#[test]
fn a_join_made_again_that_falls_in_the_wait_is_watched_to_its_own_end() {
    for (at, counts) in [("00:01:12", ""), ("00:01:13", "# 1")] {
        let mut opened = on_rooms_that_end_with(0);
        opened.window.theme = marked();
        opened.window.clock = as_2027_began;
        naming::its_join_ends(&mut opened);
        let asks = woken_at(&mut opened, Instant::now() + Duration::from_secs(1));
        assert_eq!(asks, None, "the wait ended the window");
        // Its session begins again 42 s on and falls at once.
        opened.window.clock = most_of_a_minute_in;
        opened.hears_joined("ROOMS1", "echo rooms once more; exit 0");
        naming::until_its_join_ends(&mut opened);
        turns_to_the_gate(&mut opened);
        lets_go(&mut opened, &["ROOMS1"]);
        let said = format!("2027-01-01T{at}.000Z");
        says_ended_at(&mut opened, &["ROOMS1"], &said);
        let counted = counted(&mut opened);
        assert_eq!(counted, counts, "an end at {at}, its join's at 00:00:42");
    }
}

/// A join that ends by his own word to close its cell is waited
/// for by nothing, and the window turns from it at once: the end
/// he watched is still the one the node puts no more than half a
/// minute past that, by this machine's clock.
#[test]
fn an_end_by_his_word_is_the_one_he_watched_up_to_thirty_seconds_past_it() {
    let closes = |opened: &mut Opened| {
        naming::closes_the_rooms_he_is_on(opened);
    };
    watched_for_thirty_seconds_past(closes, "his word");
}

/// A cell waited for too often of late is waited for no more:
/// the window turns at its next end as by his word, and the end
/// he watched is likewise the one the node puts no more than half
/// a minute past that.
#[test]
fn an_end_waited_for_no_more_is_the_one_he_watched_up_to_thirty_seconds_past_it() {
    watched_for_thirty_seconds_past(naming::falls_a_fourth_time, "its fourth end");
}

/// Holds that a window `turned` from the rooms with no wait, by a
/// clock a minute into 2027, watched the end the node puts half a
/// minute past that and no later one.
fn watched_for_thirty_seconds_past(turned: fn(&mut Opened), how: &str) {
    for (second, counts) in [("30", ""), ("31", "# 1")] {
        let mut opened = on_rooms_that_end_with(0);
        opened.window.theme = marked();
        opened.window.clock = a_minute_in;
        turned(&mut opened);
        opened.hears_joined("GATE01", "echo the gate again; sleep 30");
        opened.until("the gate again");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        lets_go(&mut opened, &["ROOMS1"]);
        let at = format!("2027-01-01T00:01:{second}.000Z");
        says_ended_at(&mut opened, &["ROOMS1"], &at);
        let counted = counted(&mut opened);
        assert_eq!(counted, counts, "an end {second} s past {how}");
    }
}

/// A buffer the window turned from as its session ended is none
/// it turns to again. One he has opened himself since is as any
/// other: the session beside it that ends is waited for, where a
/// window with no buffer to turn to would end with it.
#[test]
fn a_buffer_he_opens_again_is_one_the_window_may_turn_to() {
    let mut opened = turned_from_one_that_ended();
    opened.asked();
    runs(&mut opened, "b 2");
    asked_for_and_shown(&mut opened, "ROOMS1");
    runs(&mut opened, "b 1");
    let asked = opened.asked();
    assert_eq!(asked, ["join GATE01"], "the gate wasn't asked for");
    opened.hears_joined("GATE01", "echo the gate thrice; read -r go; exit 0");
    opened.until("the gate thrice");
    opened.window.joined.write(b"\n".to_vec());
    let (_, ended) = opened.until("Gate on a Room ended");
    assert_eq!(ended, None, "it had no buffer left to turn to");
}

/// The row said that the session ended as the wait for it began.
/// Once a key of his has cleared that, the node's word of the
/// same end is said on no row again, and is none to count.
#[test]
fn an_end_said_as_its_wait_began_is_said_on_no_row_again() {
    let mut opened = on_rooms_that_end_with(0);
    naming::its_join_ends(&mut opened);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(opened.window.modes.note, None, "Escape left a note");
    lets_go(&mut opened, &["ROOMS1"]);
    says_ended(&mut opened, &["ROOMS1"]);
    let said = opened.window.modes.note.clone();
    assert_eq!(said, None, "an end he is watching, said again");
    assert_eq!(opened.window.unlooked(), 0, "and counted");
}

/// A session that begins again too late for the window's wait is
/// held by its node again all the same, and its next end comes
/// while he is on another buffer: the window turned from that
/// buffer once, and this end is still none he watched.
#[test]
fn a_session_that_began_again_late_and_ends_behind_him_is_said_and_counted() {
    let mut opened = turned_from_one_that_ended();
    // The node held that cell throughout, its session begun
    // again, and lets it go years after the window turned.
    lets_go(&mut opened, &["ROOMS1"]);
    says_ended_at(&mut opened, &["ROOMS1"], "2099-12-08T11:48:00.000Z");
    it_has_stood(&mut opened);
    let said = opened.window.modes.note.clone().unwrap_or_default();
    let ended = ["Rooms Link to Rooms ended", ":b 2 says what it was"];
    assert_eq!(said, ended, "an end long after the one he watched");
    assert_eq!(counted(&mut opened), "# 1", "that end on the line");
}

/// A join lost is made again where it is, and the row says the
/// join ended, not the session. The node's word that the session
/// ended, inside that wait, is of an end no row has said: it is
/// counted for the window that comes after this one.
#[test]
fn an_end_the_node_says_while_a_join_lost_is_made_again_is_none_he_watched() {
    let mut opened = on_rooms_that_end_with(1);
    let long = Instant::now().checked_sub(Duration::from_secs(10));
    opened
        .window
        .rejoins
        .made(long.expect("a clock ten seconds old"));
    opened.window.joined.write(b"\n".to_vec());
    let (_, ended) = opened.until("the join to Rooms Link to Rooms ended");
    assert_eq!(ended, None, "a join lost ended the window");
    lets_go(&mut opened, &["ROOMS1"]);
    says_ended(&mut opened, &["ROOMS1"]);
    let counts = opened.window.unlooked();
    assert_eq!(counts, 1, "an end no row said, counted as looked at");
}

/// A buffer asked for while its node is just back is waited for,
/// and what the window says of it once the wait is given up comes
/// at no key of his, who may not be looking: the count stands
/// until a key of his is answered with what the buffer was.
#[test]
fn what_the_window_says_late_of_a_buffer_he_asked_for_is_no_look_of_his() {
    let (mut opened, _heard) = on_the_gate_of_three("buffer-said-late");
    opened.window.theme = marked();
    lets_go(&mut opened, &["ROOMS1"]);
    says_ended(&mut opened, &["ROOMS1"]);
    let gate = says("GATE01", "Gate on a Room", "quiet");
    let back = |opened: &mut Opened| {
        let holds = Heard::Answer(json!({"records": [&gate]}));
        opened.window.hear(Told::Node(holds)).expect("it hears");
    };
    // The node is started again, and holds the gate alone.
    let silent = Told::Node(Heard::Silent);
    opened.window.hear(silent).expect("it hears");
    back(&mut opened);
    runs(&mut opened, "b 3");
    notes(&opened, &["Rooms Link isn't up yet", "opens when it is"]);
    // Five minutes on the wait is given up, and the line says why
    // the buffer has no cell, unasked.
    opened.window.clock = || NOW + 300;
    back(&mut opened);
    let said = opened.window.modes.note.clone().unwrap_or_default();
    assert_eq!(said[..1], ["no cell: Rooms Link"], "the wait given up");
    assert_eq!(counted(&mut opened), "# 1", "a row at no key of his");
    runs(&mut opened, "b 3");
    assert_eq!(counted(&mut opened), "", "his asking, answered");
}

/// A step to the next buffer asks for it as its number does, and
/// is answered with what it was where the node says it let it go,
/// though the node is just back and the rest are waited for.
#[test]
fn a_step_to_a_buffer_the_node_let_go_is_his_look_at_it() {
    let (mut opened, _heard) = on_the_gate_of_three("buffer-stepped-to");
    opened.window.theme = marked();
    lets_go(&mut opened, &["NEARBY", "ROOMS1"]);
    let silent = Told::Node(Heard::Silent);
    opened.window.hear(silent).expect("it hears");
    let gate = says("GATE01", "Gate on a Room", "quiet");
    let holds = Heard::Answer(json!({"records": [&gate]}));
    opened.window.hear(Told::Node(holds)).expect("it hears");
    says_returning(&mut opened, "NEARBY", "let-go");
    assert_eq!(counted(&mut opened), "# 1", "one the node let go");
    opened.type_in("]b");
    let said = opened.window.modes.note.clone().unwrap_or_default();
    let was = ["no cell: lanes Are Woven", "let go"];
    assert_eq!(said[..2], was, "what the step is answered");
    assert_eq!(counted(&mut opened), "", "his step to one let go");
}

#[test]
fn a_look_at_an_ended_buffer_is_kept_for_the_realms_next_window() {
    let state = State::of("buffer-looked");
    let on_the_gate = || {
        let opens = Opens {
            theme: marked(),
            last: state.last("work"),
            ..opens_on("echo ready; sleep 30", Came::Named)
        };
        let mut opened = window_on(opens, (60, 15));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened
    };
    let mut opened = on_the_gate();
    let lanes = says("NEARBY", "lanes Are Woven", "quiet");
    node_says(&mut opened, &[lanes, says("ROOMS1", "Rooms Link", "quiet")]);
    buffered(&mut opened, &["NEARBY", "ROOMS1"]);
    lets_go(&mut opened, &["NEARBY", "ROOMS1"]);
    says_ended(&mut opened, &["NEARBY", "ROOMS1"]);
    runs(&mut opened, "b 3");
    assert_eq!(counted(&mut opened), "# 1", "one he has looked at since");
    drop(opened);
    // The realm's next window reads both ends where the list is
    // kept, and which of them he has looked at beside it.
    let mut next = on_the_gate();
    node_says(&mut next, &[]);
    assert_eq!(counted(&mut next), "# 1", "a look the next window lost");
    // What the node first answers it forgets no look that stands.
    says_ended(&mut next, &["NEARBY", "ROOMS1"]);
    assert_eq!(counted(&mut next), "# 1", "a look its first answer lost");
}

// A session ends and begins again each time its harness is loaded
// anew, four seconds apart on his laptop, and the row said each in
// turn: an end that was none, and then its taking back. One that
// begins again before its end has stood is said on no row, then
// or after, and the journal is told of both as they come.
#[test]
fn a_session_that_begins_again_before_its_end_has_stood_is_said_on_no_row() {
    let (mut opened, heard) = on_the_gate_of_three("buffer-loaded-anew");
    let rooms = ("ROOMS1", "Rooms Link");
    lets_go(&mut opened, &["ROOMS1"]);
    says_ended(&mut opened, &["ROOMS1"]);
    assert_eq!(opened.window.modes.note, None, "an end said as it came");
    let ended = [entry(3, rooms, "its session ended")];
    assert_eq!(told(&heard), ended, "the rooms' end");
    // Woken sooner, for the moment its cell's name stands, it says
    // nothing of the end yet, and is next to be woken to say it,
    // within the minute: nothing else of its own wakes it so soon.
    let soon = Instant::now() + Duration::from_secs(5);
    assert_eq!(woken_at(&mut opened, soon), None, "a wake ended it");
    assert_eq!(opened.window.modes.note, None, "an end said too soon");
    let wakes = opened.window.wakes();
    let stands = Instant::now() + Duration::from_secs(60);
    assert!(
        wakes.is_some_and(|at| at <= stands),
        "the window isn't woken to say an end that stood: {wakes:?}"
    );
    node_says(&mut opened, &[says("ROOMS1", "Rooms Link", "quiet")]);
    assert_eq!(opened.window.modes.note, None, "its coming back said");
    let began = [entry(3, rooms, "its session began again")];
    assert_eq!(told(&heard), began, "the rooms, back");
    it_has_stood(&mut opened);
    assert_eq!(opened.window.modes.note, None, "an end said late");
    // Its next end is held anew, and said once it has stood.
    lets_go(&mut opened, &["ROOMS1"]);
    says_ended(&mut opened, &["ROOMS1"]);
    it_has_stood(&mut opened);
    notes(&opened, &["Rooms Link ended", ":b 3 says what it was"]);
}

// An end he looked at before it had stood told him what the buffer
// was, and one whose buffer he took off the list is of no buffer
// he keeps: the row says neither once the minute is up.
#[test]
fn an_end_he_looked_at_or_unlisted_before_it_stood_is_said_on_no_row() {
    let (mut opened, _heard) = on_the_gate_of_three("buffer-end-looked-at");
    lets_go(&mut opened, &["NEARBY", "ROOMS1"]);
    says_ended(&mut opened, &["NEARBY", "ROOMS1"]);
    runs(&mut opened, "b 3");
    runs(&mut opened, "bd 2");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(opened.window.modes.note, None, "Escape left a note");
    it_has_stood(&mut opened);
    assert_eq!(opened.window.modes.note, None, "an end he knew of, said");
}

// An end that has stood is one the row said, and the row said of
// its coming back nothing: the word of an end stood there over a
// session that ran, and the journal read as a buffer lost for good.
#[test]
fn a_buffer_whose_session_begins_again_is_said_so_and_journalled() {
    let (mut opened, heard) = on_the_gate_of_three("buffer-began-again");
    let (lanes, rooms) = (("NEARBY", "lanes Are Woven"), ("ROOMS1", "Rooms Link"));
    let held = |(address, name): (&str, &str)| says(address, name, "quiet");
    let began = "its session began again";
    lets_go(&mut opened, &["ROOMS1"]);
    says_ended(&mut opened, &["ROOMS1"]);
    it_has_stood(&mut opened);
    notes(&opened, &["Rooms Link ended", ":b 3 says what it was"]);
    told(&heard);
    // The node holds the rooms again: the word of their end goes.
    node_says(&mut opened, &[held(rooms)]);
    notes(&opened, &["Rooms Link began again"]);
    assert_eq!(told(&heard), [entry(3, rooms, began)], "the rooms, back");
    // Held still, it is said no more.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    node_says(&mut opened, &[held(rooms)]);
    assert_eq!(opened.window.modes.note, None, "one back said twice");
    assert_eq!(told(&heard), [""; 0], "one back journalled twice");
    // More than one are said by how many, where their ends were.
    lets_go(&mut opened, &["NEARBY", "ROOMS1"]);
    says_ended(&mut opened, &["NEARBY", "ROOMS1"]);
    it_has_stood(&mut opened);
    notes(&opened, &["2 buffers ended", ":ls lists them"]);
    told(&heard);
    node_says(&mut opened, &[held(lanes), held(rooms)]);
    notes(&opened, &["2 buffers began again"]);
    let each = [entry(2, lanes, began), entry(3, rooms, began)];
    assert_eq!(told(&heard), each, "each one back, by its number");
    // A note of his stays, and the journal alone is told.
    lets_go(&mut opened, &["ROOMS1"]);
    says_ended(&mut opened, &["ROOMS1"]);
    told(&heard);
    let his = vec!["a note of his".to_owned()];
    opened.window.modes.note = Some(his.clone());
    node_says(&mut opened, &[held(rooms)]);
    assert_eq!(opened.window.modes.note, Some(his), "his note went");
    assert_eq!(told(&heard), [entry(3, rooms, began)], "the rooms, back");
    // With no note on the row it is said there all the same.
    lets_go(&mut opened, &["ROOMS1"]);
    says_ended(&mut opened, &["ROOMS1"]);
    it_has_stood(&mut opened);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    node_says(&mut opened, &[held(rooms)]);
    notes(&opened, &["Rooms Link began again"]);
}

// The session shown that ended and is held again is waited for,
// and the line of that wait says once its join is made again: as
// a buffer the row says nothing of it, though no note stands.
#[test]
fn the_session_shown_held_again_is_said_by_its_wait_and_not_as_a_buffer() {
    let mut opened = on_rooms_that_end_with(0);
    naming::its_join_ends(&mut opened);
    lets_go(&mut opened, &["ROOMS1"]);
    says_ended(&mut opened, &["ROOMS1"]);
    opened.window.modes.note = None;
    let rooms = says("ROOMS1", "Rooms Link to Rooms", "quiet");
    node_says(&mut opened, &[rooms]);
    assert_eq!(opened.window.modes.note, None, "said as a buffer");
}
