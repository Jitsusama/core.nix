//! A cell or a buffer opened by name or number, deleted, and gone back to.

use super::*;

mod lost;

#[test]
fn a_cell_the_leader_s_n_was_refused_is_no_place_bp_goes_on_from() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "quiet")]);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    buffered(&mut opened, &["NEARBY", "MIRROR"]);
    opened.type_in(" n");
    assert_eq!(opened.asked(), ["join MIRROR"]);
    opened.hears_refused("MIRROR");
    // He is still on the gate, the first buffer, and the one
    // before it is round to the mirror, the last, refused or
    // not. Gone on from the mirror, it would be the lanes.
    runs(&mut opened, "bp");
    assert_eq!(opened.asked(), ["join MIRROR"]);
}

#[test]
fn a_silent_node_is_said_where_b_and_e_find_none_so_called() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let silent = Told::Node(Heard::Silent);
    opened.window.hear(silent).expect("it hears");
    for command in ["b", "e"] {
        runs(&mut opened, &format!("{command} zebra"));
        said_in_normal(&opened, "no word of the cells");
    }
    assert_eq!(opened.asked(), [""; 0], "a name no cell has asked");
    // Tab writes nothing where it finds none, with no note over
    // what's typed, and still writes one the node last told of.
    opened.type_in(":b zebra");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_alone(&opened, "b zebra");
    assert_eq!(at_right(&opened.rows()[13]), "the node isn't answering");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in(":e mir");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_and_said(&opened, "e MIRROR", "The Mirror Builds \u{b7} 1 of 1");
}

#[test]
fn a_bracket_and_b_pressed_again_go_on_past_a_buffer_that_can_t_be_opened() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "quiet")]);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    buffered(&mut opened, &["NEARBY", "MIRROR"]);
    opened.type_in("]b");
    assert_eq!(opened.asked(), ["join NEARBY"]);
    opened.hears_refused("NEARBY");
    // The bracket is no other key of his between the two: the
    // second goes on from the lanes to the mirror, as `:bn` run
    // again does.
    let later = Instant::now() + Duration::from_secs(2);
    opened.struck_at(KeyCode::Char(']'), KeyModifiers::NONE, later);
    opened.struck_at(KeyCode::Char('b'), KeyModifiers::NONE, later);
    assert_eq!(opened.asked(), ["join MIRROR"]);
    opened.hears_refused("MIRROR");
    // And the other bracket goes back from the mirror the same
    // way, round to none: both others are refused.
    let last = later + Duration::from_secs(2);
    opened.struck_at(KeyCode::Char('['), KeyModifiers::NONE, last);
    opened.struck_at(KeyCode::Char('b'), KeyModifiers::NONE, last);
    assert_eq!(
        opened.asked(),
        [""; 0],
        "a cell refused was asked for again"
    );
    said_in_normal(&opened, "can't open any other buffer");
}

#[test]
fn e_opens_the_cell_at_an_address_or_the_one_cell_a_name_fits() {
    let mut opened = among_lanes();
    // An address, whatever its case, of a cell that is no buffer.
    runs(&mut opened, "e nearby");
    asked_for_and_shown(&mut opened, "NEARBY");
    // The one name that starts with what's said, though another
    // holds it further in: Gate on a Room does.
    runs(&mut opened, "e room");
    asked_for_and_shown(&mut opened, "ROOM07");
    runs(&mut opened, "e la");
    said_in_normal(&opened, "more than one cell matches la");
    // A part of a name that no other cell's name holds.
    runs(&mut opened, "e builds");
    asked_for_and_shown(&mut opened, "MIRROR");
    // A whole name, though another cell's name holds it too.
    runs(&mut opened, "e lanes");
    asked_for_and_shown(&mut opened, "LANES2");
    // The cell shown already is asked for no more.
    runs(&mut opened, "edit Lanes");
    assert_eq!(opened.asked(), [""; 0], "the cell shown was asked for");
    shows_in_normal(&opened, "LANES2");
    // A part that more than one name holds, and one that none does.
    runs(&mut opened, "e o");
    said_in_normal(&opened, "more than one cell matches o");
    runs(&mut opened, "e zebra");
    // Which ends, as the other does, by the command that lists
    // the cells there are.
    said_in_normal(&opened, "no cell matches zebra \u{b7} :Ex lists them");
    assert_eq!(
        opened.asked(),
        [""; 0],
        "a name that fits no one cell asked"
    );
    // And Vim's name for the file he was in before this one.
    runs(&mut opened, "e#");
    asked_for_and_shown(&mut opened, "MIRROR");
}

#[test]
fn e_and_b_open_a_cell_by_the_address_its_session_began_as() {
    let mut opened = among_lanes();
    // A sprout's answer named the lanes by their session's own
    // address, the last eight of its id; they go by their
    // quest's now, and the name he was given opens them still.
    let mut lanes = says("LANES2", "Lanes", "quiet");
    lanes["id"] = json!("01a24bc5-d650-77bd-8eba-c0d0b4a7ded3");
    node_says(&mut opened, std::slice::from_ref(&lanes));
    runs(&mut opened, "b B4A7DED3");
    said_in_normal(&opened, "E94: No matching buffer for B4A7DED3");
    runs(&mut opened, "e b4a7ded3");
    asked_for_and_shown(&mut opened, "LANES2");
    // A buffer by then, it is `:b`'s by that name as well.
    runs(&mut opened, "e GATE01");
    asked_for_and_shown(&mut opened, "GATE01");
    runs(&mut opened, "b B4A7DED3");
    asked_for_and_shown(&mut opened, "LANES2");
    // No part of it names the cell, as no part of an address does.
    runs(&mut opened, "e GATE01");
    asked_for_and_shown(&mut opened, "GATE01");
    runs(&mut opened, "e b4a7ded");
    said_in_normal(&opened, "no cell matches b4a7ded \u{b7} :Ex lists them");
    // A cell that goes by that address now is the one it names.
    let twin = says("B4A7DED3", "A Quest So Called", "quiet");
    node_says(&mut opened, std::slice::from_ref(&twin));
    runs(&mut opened, "e b4a7ded3");
    asked_for_and_shown(&mut opened, "B4A7DED3");
}

#[test]
fn b_opens_the_buffer_of_a_number_or_the_one_buffer_a_name_fits() {
    let mut opened = among_lanes();
    // The gate is the first buffer; the lanes, Lanes and the
    // room are the second, third and fourth. The mirror is a
    // cell the node holds and no buffer.
    buffered(&mut opened, &["NEARBY", "LANES2", "ROOM07"]);
    // A figure is a buffer's number: it opens no cell for having
    // it in its name, as Room 7 Holds does.
    runs(&mut opened, "b7");
    said_in_normal(&opened, "E86: Buffer 7 does not exist");
    assert_eq!(opened.asked(), [""; 0], "a figure asked for a cell");
    runs(&mut opened, "b 3");
    asked_for_and_shown(&mut opened, "LANES2");
    runs(&mut opened, "b2");
    asked_for_and_shown(&mut opened, "NEARBY");
    // The one name that starts with what's said, though another
    // holds it further in: Gate on a Room does.
    runs(&mut opened, "b room");
    asked_for_and_shown(&mut opened, "ROOM07");
    runs(&mut opened, "b la");
    notes(&opened, &["E93: More than one match for la"]);
    // A cell that is no buffer is none of `:b`'s to open.
    runs(&mut opened, "b builds");
    said_in_normal(&opened, "E94: No matching buffer for builds");
    runs(&mut opened, "b mirror");
    said_in_normal(&opened, "E94: No matching buffer for mirror");
    // A whole name, though another buffer's name holds it too.
    runs(&mut opened, "b lanes");
    asked_for_and_shown(&mut opened, "LANES2");
    // The buffer shown already is asked for no more.
    runs(&mut opened, "buffer Lanes");
    assert_eq!(opened.asked(), [""; 0], "the cell shown was asked for");
    shows_in_normal(&opened, "LANES2");
    runs(&mut opened, "b o");
    said_in_normal(&opened, "E93: More than one match for o");
    assert_eq!(
        opened.asked(),
        [""; 0],
        "a name that fits no one buffer asked"
    );
    // And Vim's name for the buffer he was in before this one.
    runs(&mut opened, "b#");
    asked_for_and_shown(&mut opened, "ROOM07");
}

/// What the line says while the session shown is waited for.
const WAITING: &str = "waiting 60 s for it to begin again";

/// Ends the join shown and hears the window wait for its session,
/// which a window this narrow says the first part of.
pub(super) fn its_join_ends(opened: &mut Opened) {
    opened.window.joined.write(b"\n".to_vec());
    let (_, ended) = opened.until("Rooms Link to Rooms ended");
    assert_eq!(ended, None, "a session's end ended the window");
    notes(opened, &["Rooms Link to Rooms ended", WAITING]);
}

/// Ends the join shown and wakes the window once its session has
/// been waited for as long as one is, with nothing come of it.
pub(super) fn its_join_ends_for_good(opened: &mut Opened) -> Option<Ended> {
    its_join_ends(opened);
    woken_at(opened, Instant::now() + Duration::from_secs(60))
}

/// Holds the keys to be the cell's still, by a line typed to the
/// join made again, and the wait to be over: the while passing
/// turns to nothing and asks nothing.
fn types_on_with_its_wait_over(opened: &mut Opened) {
    assert!(!in_normal(opened), "the keys were taken from the cell");
    opened.type_in("on");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    opened.until("heard on");
    let long = Instant::now() + Duration::from_secs(60);
    assert_eq!(woken_at(opened, long), None, "it ended once joined");
    assert_eq!(opened.asked(), [""; 0], "a wait that was over asked");
}

/// The next entry the journal was sent of a wait for a session.
fn journalled(heard: &std::os::unix::net::UnixDatagram) -> String {
    let mut entries = std::iter::from_fn(|| crate::journal::tests::next(heard));
    let of_a_wait = |entry: &String| entry.contains(" its join ");
    entries.find(of_a_wait).unwrap_or_default()
}

/// Hears what the window is told until the join shown has ended.
pub(super) fn until_its_join_ends(opened: &mut Opened) {
    loop {
        let told = opened.told.recv_timeout(PATIENCE);
        let told = told.expect("the join shown never ended");
        let exit = matches!(told, Told::Cell(_, Said::Exit));
        let ended = opened.window.hear(told).expect("it hears");
        assert_eq!(ended, None, "the window ended while it waited");
        if exit {
            break;
        }
    }
}

#[test]
fn a_session_shown_that_begins_again_is_joined_again_where_it_was() {
    let (heard, journal, folder) = crate::journal::tests::listening("rejoined");
    let mut opened = on_rooms_that_end_with(3);
    opened.window.journal = journal;
    // The keys are the cell's, as they are while he types to it.
    opened.type_in("i");
    assert!(!in_normal(&opened), "i left the keys the window's");
    its_join_ends(&mut opened);
    let waits = journalled(&heard);
    assert!(
        waits.starts_with(
            "MESSAGE=over ROOMS1 (Rooms Link to Rooms) its join ended with 3: \
             waiting 60 s for it to begin again\n"
        ) && waits.ends_with(
            "\nPORTAL_CELL=ROOMS1\nPORTAL_NAME=Rooms Link to Rooms\n\
             PORTAL_REJOINED=ended with 3: waiting 60 s for it to begin again\n"
        ),
        "the wait was journalled as {waits:?}"
    );
    assert_eq!(opened.asked(), [""; 0], "the node was asked at once");
    // A second on the node is asked how the cell shown is joined,
    // and no other buffer is asked for.
    let ended = Instant::now();
    assert_eq!(woken_at(&mut opened, ended + Duration::from_secs(1)), None);
    assert_eq!(opened.asked(), ["join ROOMS1"]);
    opened.hears_joined(
        "ROOMS1",
        "echo rooms begun; read -r word; echo heard $word; sleep 30",
    );
    opened.until("rooms begun");
    // A join made a moment ago hasn't lasted: it is waited on, and
    // the window is to be woken for it within the second.
    let soon = ended + Duration::from_secs(2);
    assert_eq!(woken_at(&mut opened, soon), None, "it ended at a join");
    notes(&opened, &["Rooms Link to Rooms ended", WAITING]);
    let wakes = opened.window.wakes();
    assert!(
        wakes.is_some_and(|at| at <= soon + Duration::from_secs(1)),
        "the window isn't woken to look at its wait: {wakes:?}"
    );
    // The join has lasted: the session began again, and nothing
    // else moved under him.
    let lasted = soon + Duration::from_secs(2);
    assert_eq!(woken_at(&mut opened, lasted), None, "it ended once begun");
    notes(&opened, &["Rooms Link to Rooms began again"]);
    let began = journalled(&heard);
    assert!(
        began.contains("its join began again after ")
            && began.contains("\nPORTAL_REJOINED=began again after "),
        "the session begun again was journalled as {began:?}"
    );
    shows_the_cell(&opened, "ROOMS1");
    let before = opened
        .window
        .before
        .as_ref()
        .map(|cell| cell.address.as_str());
    assert_eq!(before, Some("GATE01"), "the buffer shown before changed");
    assert_eq!(opened.window.buffers.number("ROOMS1"), Some(2));
    types_on_with_its_wait_over(&mut opened);
    shows_the_cell(&opened, "ROOMS1");
    crate::journal::tests::gone(&folder);
}

#[test]
fn a_session_most_of_a_minute_in_beginning_again_is_joined_again_where_it_was() {
    let mut opened = on_rooms_that_end_with(3);
    its_join_ends(&mut opened);
    // Slower than any session timed beginning again, and waited
    // for still: the node is asked of its cell and of no other.
    let slow = Instant::now() + Duration::from_secs(50);
    assert_eq!(woken_at(&mut opened, slow), None, "its end ended it");
    assert_eq!(
        opened.asked(),
        ["join ROOMS1"],
        "it turned from a session that was beginning again"
    );
    opened.hears_joined("ROOMS1", "echo rooms begun late; sleep 30");
    opened.until("rooms begun late");
    let lasted = slow + Duration::from_secs(3);
    assert_eq!(woken_at(&mut opened, lasted), None, "it ended once begun");
    notes(&opened, &["Rooms Link to Rooms began again"]);
    shows_the_cell(&opened, "ROOMS1");
}

#[test]
fn a_join_made_again_that_ends_is_waited_on_and_the_while_then_turns_as_an_end_did() {
    let (heard, journal, folder) = crate::journal::tests::listening("unjoined");
    let mut opened = on_rooms_that_end_with(0);
    opened.window.journal = journal;
    opened.type_in("/again");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    its_join_ends(&mut opened);
    let waits = journalled(&heard);
    assert!(waits.contains(" its join ended with 0: "), "{waits:?}");
    let ended = Instant::now();
    assert_eq!(woken_at(&mut opened, ended + Duration::from_secs(1)), None);
    assert_eq!(opened.asked(), ["join ROOMS1"]);
    // Before the next second nothing more is asked.
    assert_eq!(woken_at(&mut opened, ended + Duration::from_secs(1)), None);
    assert_eq!(opened.asked(), [""; 0], "it asked twice in a second");
    // What the node said of the session that ended joins nothing,
    // and fails as no session's end does.
    opened.hears_joined("ROOMS1", "echo no such hold; exit 7");
    until_its_join_ends(&mut opened);
    shows_the_cell(&opened, "ROOMS1");
    // Words that come while a join made again runs start no other.
    let join = opened.window.join;
    assert_eq!(woken_at(&mut opened, ended + Duration::from_secs(2)), None);
    assert_eq!(opened.asked(), ["join ROOMS1"], "it wasn't asked again");
    opened.hears_joined("ROOMS1", "echo rooms once more; read -r go; exit 0");
    opened.hears_joined("ROOMS1", "echo rooms twice; sleep 30");
    assert_eq!(opened.window.join, join + 1, "two joins were made at once");
    opened.until("rooms once more");
    // What he last searched for is the window's still, and the end
    // of the join before is no end of this one.
    let sought = opened.window.joined.sought();
    assert_eq!(sought.as_deref(), Some("again"), "his search went");
    assert_eq!(opened.window.went, None, "it ended as the one before");
    opened.window.joined.write(b"\n".to_vec());
    until_its_join_ends(&mut opened);
    // Short of the while it waits still.
    assert_eq!(woken_at(&mut opened, ended + Duration::from_secs(50)), None);
    assert_eq!(
        opened.asked(),
        ["join ROOMS1"],
        "it turned before the while"
    );
    // The while has passed and no join lasted: the other buffer.
    let passed = Instant::now() + Duration::from_secs(60);
    assert_eq!(
        woken_at(&mut opened, passed),
        None,
        "its end ended the window"
    );
    opened.until("opening Gate on a Room");
    assert_eq!(opened.asked(), ["join GATE01"]);
    let never = journalled(&heard);
    assert!(
        never.contains(" its join didn't begin again after ")
            && never.contains("\nPORTAL_REJOINED=didn't begin again after "),
        "a session that never began again was journalled as {never:?}"
    );
    crate::journal::tests::gone(&folder);
    opened.hears_joined("GATE01", "echo the gate again; sleep 30");
    opened.until("the gate again");
    notes(&opened, &["Rooms Link to Rooms ended", ":bd 2 unlists it"]);
    // The wait went with it: no later wake asks for the rooms.
    let long = Instant::now() + Duration::from_secs(60);
    assert_eq!(woken_at(&mut opened, long), None, "it ended once turned");
    assert_eq!(opened.asked(), [""; 0], "a wait that was over asked");
    // The node then says the rooms' session ended, which he was
    // told as the window turned from it: it is said no second time.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let gone = Told::Node(Heard::Answer(json!({"gone": ["cell:ROOMS1"]})));
    opened.window.hear(gone).expect("it hears");
    node_says(&mut opened, &[]);
    let ended = json!({"key": "session:ROOMS1", "kind": "session", "state": "ended",
        "machine": "kestrel", "at": "2026-12-08T11:48:00.000Z"});
    let said = Told::Reach(Answered::States(Some(vec![ended])));
    opened.window.hear(said).expect("it hears");
    let became = opened
        .window
        .buffers
        .was("ROOMS1")
        .and_then(|was| was.became);
    assert!(became.is_some(), "the node's word of its end wasn't taken");
    assert_eq!(opened.window.modes.note, None, "an end said twice");
}

/// Ends the rooms' join four times in as many minutes, its session
/// begun again after each of three and waited for: the fourth end
/// turns the window as an end did before any was waited for.
pub(super) fn falls_a_fourth_time(opened: &mut Opened) {
    for round in 1..=3 {
        its_join_ends(opened);
        let ended = Instant::now();
        let asks = woken_at(opened, ended + Duration::from_secs(1));
        assert_eq!(asks, None, "wait {round} ended the window");
        assert_eq!(opened.asked(), ["join ROOMS1"], "wait {round} asked");
        let begins = format!("echo rooms round {round}; read -r go; exit 0");
        opened.hears_joined("ROOMS1", &begins);
        opened.until(&format!("rooms round {round}"));
        let lasted = Instant::now() + Duration::from_secs(3);
        let began = woken_at(opened, lasted);
        assert_eq!(began, None, "the join of wait {round} ended the window");
        notes(opened, &["Rooms Link to Rooms began again"]);
    }
    opened.window.joined.write(b"\n".to_vec());
    opened.until("opening Gate on a Room");
}

#[test]
fn a_session_that_falls_at_each_start_is_waited_for_three_times_and_then_turned_from() {
    let (heard, journal, folder) = crate::journal::tests::listening("often");
    let mut opened = on_rooms_that_end_with(0);
    opened.window.journal = journal;
    // Its fourth end turns the window, and the line says why.
    falls_a_fourth_time(&mut opened);
    assert_eq!(opened.asked(), ["join GATE01"], "a fourth wait began");
    // Three waits and what each came to, and then this.
    let said: Vec<String> = (0..7).map(|_| journalled(&heard)).collect();
    let last = &said[6];
    assert!(
        last.contains(" its join ended with 0: waited for 3 times in 5 min, no more\n")
            && last.ends_with(
                "\nPORTAL_REJOINED=ended with 0: waited for 3 times in 5 min, no more\n"
            ),
        "an end waited for no more was journalled as {last:?}, after {said:?}"
    );
    crate::journal::tests::gone(&folder);
    opened.hears_joined("GATE01", "echo the gate again; sleep 30");
    opened.until("the gate again");
    let often = "waited for 3 times in 5 min, no more";
    let unlists = ":bd 2 unlists it";
    notes(&opened, &["Rooms Link to Rooms ended", often, unlists]);
    let long = Instant::now() + Duration::from_secs(60);
    assert_eq!(woken_at(&mut opened, long), None, "it ended once turned");
    assert_eq!(opened.asked(), [""; 0], "an end not waited for asked");
}

#[test]
fn a_cell_he_left_or_said_to_close_is_waited_for_no_more() {
    // He goes to another buffer while the session is waited for.
    let mut opened = on_rooms_that_end_with(0);
    its_join_ends(&mut opened);
    runs(&mut opened, "b 1");
    asked_for_and_shown(&mut opened, "GATE01");
    // Words for the cell he left join nothing over the one shown,
    // and neither do words for the one shown, which isn't the
    // one waited for.
    let join = opened.window.join;
    opened.hears_joined("ROOMS1", "echo rooms begun; sleep 30");
    assert_eq!(opened.window.join, join, "a cell he left was joined");
    opened.hears_joined("GATE01", "echo the gate once more; sleep 30");
    assert_eq!(opened.window.join, join, "the cell shown was joined again");
    shows_the_cell(&opened, "GATE01");
    let later = Instant::now() + Duration::from_secs(1);
    assert_eq!(woken_at(&mut opened, later), None, "it ended where he went");
    assert_eq!(opened.asked(), [""; 0], "a cell he left was asked for");
    // He unlists the other buffer while the session is waited for:
    // once the while has passed the window ends as its join did.
    let mut opened = on_rooms_that_end_with(0);
    its_join_ends(&mut opened);
    runs(&mut opened, "bd 1");
    let ended = woken_at(&mut opened, Instant::now() + Duration::from_secs(60));
    assert!(
        matches!(ended, Some(Ended::Went { code: Some(0), .. })),
        "the window didn't end as its join did: {ended:?}"
    );
    // He closes the cell shown from a list: its end is his word.
    let mut opened = on_rooms_that_end_with(0);
    let asked = closes_the_rooms_he_is_on(&mut opened);
    assert_eq!(asked, ["join GATE01"], "a cell he closed was waited for");
}

/// Closes the rooms, the cell shown, from a list by his word, and
/// ends their join: gives what the window asked of its node then.
pub(super) fn closes_the_rooms_he_is_on(opened: &mut Opened) -> Vec<String> {
    opened.finds();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    for _ in 0..4 {
        if !opened.rested_on().contains("Rooms Link to Rooms") {
            opened.press(KeyCode::Down, KeyModifiers::NONE);
        }
    }
    opened.type_in("dd");
    opened.returns(Instant::now());
    assert_eq!(opened.closes(), ["ROOMS1"], "the rooms weren't closed");
    opened.asked();
    opened.window.joined.write(b"\n".to_vec());
    until_its_join_ends(opened);
    opened.asked()
}

#[test]
fn a_session_that_ends_leaves_the_window_on_another_buffer_and_stays_listed() {
    // As a session that ended ends its join, and as one let go.
    for code in [0, 3] {
        let mut opened = on_rooms_that_end_with(code);
        assert_eq!(its_join_ends_for_good(&mut opened), None);
        let (_, ended) = opened.until("opening Gate on a Room");
        assert_eq!(
            ended, None,
            "a session's end closed a window of two buffers"
        );
        assert!(
            opened.asked().contains(&"join GATE01".to_owned()),
            "the buffer shown before wasn't asked for"
        );
        opened.hears_joined("GATE01", "echo the gate again; sleep 30");
        opened.until("the gate again");
        assert_eq!(opened.window.cell.address, "GATE01");
        assert!(names_normal(&opened.rows()[13]), "{:?}", opened.rows()[13]);
        notes(&opened, &["Rooms Link to Rooms ended", ":bd 2 unlists it"]);
        // The one that ended is a buffer still, so its row says
        // what it was until he unlists it.
        assert_eq!(opened.window.buffers.number("ROOMS1"), Some(2));
    }
}

#[test]
fn a_window_ends_as_its_join_did_where_no_other_buffer_opens_or_the_join_failed() {
    let went_with = |ended: Option<Ended>, code: i32| {
        assert!(
            matches!(ended, Some(Ended::Went { code: Some(ended), .. }) if ended == code),
            "the window didn't end as its join did: {ended:?}"
        );
    };
    // The node has nothing to join the other buffer by.
    let mut opened = on_rooms_that_end_with(0);
    assert_eq!(its_join_ends_for_good(&mut opened), None);
    opened.until("opening Gate on a Room");
    let refused = refuses(&opened, "GATE01");
    went_with(opened.window.hear(refused).expect("it hears"), 0);
    // The other buffer's session ends too: the one that ended
    // first is listed still, and isn't gone back to.
    let mut opened = on_rooms_that_end_with(0);
    assert_eq!(its_join_ends_for_good(&mut opened), None);
    opened.until("opening Gate on a Room");
    opened.asked();
    opened.hears_joined("GATE01", "echo the gate again; read -r go; exit 0");
    opened.until("the gate again");
    opened.window.joined.write(b"\n".to_vec());
    let (_, ended) = opened.until("what no cell says");
    went_with(ended, 0);
    assert_eq!(opened.asked(), [""; 0], "a buffer that ended was asked for");
    // Escape leaves the other buffer unopened.
    let mut opened = on_rooms_that_end_with(3);
    assert_eq!(its_join_ends_for_good(&mut opened), None);
    opened.until("opening Gate on a Room");
    went_with(opened.press(KeyCode::Esc, KeyModifiers::NONE), 3);
    // A join that failed says why on its screen, which the end
    // carries: no other buffer is shown over it.
    let mut opened = on_rooms_that_end_with(1);
    opened.window.joined.write(b"\n".to_vec());
    let (_, ended) = opened.until("what no cell says");
    went_with(ended, 1);
    assert_eq!(
        opened.asked(),
        [""; 0],
        "a failed join asked for another buffer"
    );
}

#[test]
fn a_buffer_turned_to_that_can_t_be_joined_is_turned_on_from_until_none_is_left() {
    // The gate, the rooms and the lanes: on the rooms, whose
    // session ends for good, the window turns to the gate.
    let mut opened = among_turns();
    buffered(&mut opened, &["ROOMS1", "NEARBY"]);
    runs(&mut opened, "b 2");
    assert_eq!(opened.asked(), ["join ROOMS1"], "the rooms, asked for");
    opened.hears_joined("ROOMS1", "echo rooms again; read -r go; exit 0");
    opened.until("rooms again");
    falls_a_fourth_time(&mut opened);
    assert_eq!(opened.asked(), ["join GATE01"], "the turn to the gate");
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

#[test]
fn bd_takes_a_buffer_off_the_list_and_asks_the_node_nothing_of_its_cell() {
    let mut opened = among_turns();
    // The gate, the rooms and the mirror: one, two and three.
    buffered(&mut opened, &["ROOMS1", "MIRROR"]);
    runs(&mut opened, "bd 2");
    said_in_normal(&opened, "buffer 2 deleted");
    assert_eq!(opened.asked(), [""; 0], "a buffer unlisted asked");
    // Its number is no buffer's from then, and it is gone past.
    runs(&mut opened, "b 2");
    said_in_normal(&opened, "E86: Buffer 2 does not exist");
    runs(&mut opened, "bn");
    asked_for_and_shown(&mut opened, "MIRROR");
    // By a name, of one that isn't shown.
    runs(&mut opened, "bdelete gate");
    said_in_normal(&opened, "buffer 1 deleted");
    assert_eq!(opened.asked(), [""; 0], "a buffer unlisted asked");
    // Its cell runs on, and opened again is a buffer with a
    // number none had before.
    runs(&mut opened, "e ROOMS1");
    asked_for_and_shown(&mut opened, "ROOMS1");
    runs(&mut opened, "b 4");
    assert_eq!(opened.asked(), [""; 0], "the cell shown was asked for");
    shows_in_normal(&opened, "ROOMS1");
    // What names no buffer, or more than one, unlists none.
    runs(&mut opened, "bd 9");
    notes(&opened, &["E516: No buffers were deleted"]);
    runs(&mut opened, "bd zebra");
    said_in_normal(&opened, "E94: No matching buffer for zebra");
    runs(&mut opened, "bd lanes");
    said_in_normal(&opened, "E94: No matching buffer for lanes");
    runs(&mut opened, "bd o");
    notes(&opened, &["E93: More than one match for o"]);
    runs(&mut opened, "bp");
    asked_for_and_shown(&mut opened, "MIRROR");
}

#[test]
fn bd_of_the_buffer_shown_shows_the_one_before_it_or_else_the_first_of_the_others() {
    let mut opened = among_turns();
    // The gate, shown, was come to from the mirror, the third.
    buffered(&mut opened, &["ROOMS1", "MIRROR"]);
    runs(&mut opened, "bd");
    asked_for_and_shown(&mut opened, "MIRROR");
    // The gate, shown before the mirror, is a buffer no more, so
    // the first of the others takes the mirror's place.
    runs(&mut opened, "bd");
    asked_for_and_shown(&mut opened, "ROOMS1");
    // With no other the cell stays shown, and is no buffer.
    runs(&mut opened, "bd");
    said_in_normal(&opened, "buffer 2 deleted");
    assert_eq!(
        opened.window.modes.note.as_deref().map(<[String]>::len),
        Some(2),
        "nothing beside it says no other is left to show"
    );
    shows_the_cell(&opened, "ROOMS1");
    runs(&mut opened, "bd");
    said_in_normal(&opened, "no buffer: Rooms Link to Rooms");
    runs(&mut opened, "bn");
    said_in_normal(&opened, "no other buffer");
    runs(&mut opened, "bf");
    said_in_normal(&opened, "no buffer");
    runs(&mut opened, "bl");
    said_in_normal(&opened, "no buffer");
    assert_eq!(opened.asked(), [""; 0], "no buffer asked for a cell");
}

#[test]
fn ctrl_and_caret_goes_to_the_cell_shown_before_and_after_a_count_to_that_buffer() {
    let mut opened = among_turns();
    // Where it opens none it stands on the cell and says so, a
    // selection ended as any note that stands there ends one.
    opened.type_in("v");
    opened.press(KeyCode::Char('^'), KeyModifiers::CONTROL);
    said_in_normal(&opened, "E23: No alternate file");
    assert_eq!(opened.asked(), [""; 0], "back asked the node of no cell");
    runs(&mut opened, "e NEARBY");
    asked_for_and_shown(&mut opened, "NEARBY");
    runs(&mut opened, "e MIRROR");
    asked_for_and_shown(&mut opened, "MIRROR");
    // Each press is one of its own, read well after the last.
    let start = Instant::now();
    let after = |seconds: u64| start + Duration::from_secs(seconds);
    opened.struck_at(KeyCode::Char('^'), KeyModifiers::CONTROL, after(2));
    asked_for_and_shown(&mut opened, "NEARBY");
    // A terminal that says the key as the 6 it is on says it so.
    opened.struck_at(KeyCode::Char('6'), KeyModifiers::CONTROL, after(4));
    asked_for_and_shown(&mut opened, "MIRROR");
    // After a count it is the buffer of that number, as `:b` is.
    opened.pressed_at(KeyCode::Char('1'), after(6));
    opened.struck_at(KeyCode::Char('^'), KeyModifiers::CONTROL, after(6));
    asked_for_and_shown(&mut opened, "GATE01");
    opened.pressed_at(KeyCode::Char('7'), after(8));
    opened.struck_at(KeyCode::Char('6'), KeyModifiers::CONTROL, after(8));
    said_in_normal(&opened, "E92: Buffer 7 not found");
    assert_eq!(opened.asked(), [""; 0], "a number no buffer has asked");
    // And one that says the Shift the caret takes beside it.
    let both = KeyModifiers::CONTROL | KeyModifiers::SHIFT;
    opened.struck_at(KeyCode::Char('^'), both, after(10));
    asked_for_and_shown(&mut opened, "MIRROR");
    // The number of the buffer shown, the third, stays on it, a
    // selection standing as it stood.
    opened.pressed_at(KeyCode::Char('v'), after(12));
    opened.pressed_at(KeyCode::Char('3'), after(12));
    opened.struck_at(KeyCode::Char('^'), KeyModifiers::CONTROL, after(12));
    let selects = opened.window.modes.selects();
    assert!(selects.is_some(), "the buffer shown ended a selection");
    assert_eq!(opened.asked(), [""; 0], "the buffer shown was asked for");
}

#[test]
fn ctrl_and_caret_over_a_list_leaves_it_for_the_cell_before_and_stays_where_none_opens() {
    let mut opened = among_turns();
    // Each press is one of its own, read well after the last.
    let start = Instant::now() + Duration::from_secs(60);
    let after = |seconds: u64| start + Duration::from_secs(seconds);
    let caret = KeyCode::Char('^');
    let six = KeyCode::Char('6');
    let one_of_one = |opened: &Opened| lists(opened, "Buffers", "1 of 1");
    // With no cell shown before this one the list stays up and
    // says so, as his editor's stays under its error.
    runs(&mut opened, "ls");
    let _looked = opened.asked();
    opened.struck_at(caret, KeyModifiers::CONTROL, after(2));
    notes(&opened, &["E23: No alternate file"]);
    assert!(one_of_one(&opened), "{:?}", opened.rows());
    // So it does under a count no buffer has, and under a command
    // that opens none.
    opened.pressed_at(KeyCode::Char('7'), after(4));
    opened.struck_at(six, KeyModifiers::CONTROL, after(4));
    notes(&opened, &["E92: Buffer 7 not found"]);
    assert!(one_of_one(&opened), "{:?}", opened.rows());
    runs(&mut opened, "bn");
    notes(&opened, &["no other buffer", ":e opens a cell"]);
    assert!(one_of_one(&opened), "{:?}", opened.rows());
    assert_eq!(opened.window.modes.mode, Mode::Listed(String::new()));
    let joins = |ask: &String| ask.starts_with("join");
    assert!(!opened.asked().iter().any(joins), "a cell was asked for");
    // The number of the buffer shown leaves the list for it.
    opened.pressed_at(KeyCode::Char('1'), after(6));
    opened.struck_at(caret, KeyModifiers::CONTROL, after(6));
    shows_in_normal(&opened, "GATE01");
    assert!(!one_of_one(&opened), "the list floats still");
    assert!(!opened.asked().iter().any(joins), "a cell was asked for");
    // With a cell shown before, the key leaves the list for it.
    runs(&mut opened, "e NEARBY");
    asked_for_and_shown(&mut opened, "NEARBY");
    runs(&mut opened, "ls");
    let _looked = opened.asked();
    opened.struck_at(caret, KeyModifiers::CONTROL, after(8));
    left_the_list_for(&mut opened, "GATE01");
    assert!(
        !lists(&opened, "Buffers", "2 of 2"),
        "the list floats still"
    );
    // Over the list of every cell too, where after a count it is
    // the buffer of that number.
    runs(&mut opened, "Ex");
    let _looked = opened.asked();
    opened.pressed_at(KeyCode::Char('2'), after(10));
    opened.struck_at(six, KeyModifiers::CONTROL, after(10));
    left_the_list_for(&mut opened, "NEARBY");
}
