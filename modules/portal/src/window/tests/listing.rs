//! What is said of the cell shown, the list of buffers' own keys, and the buffers kept.

use super::*;

/// Whether a row of the window names the list at `title` with
/// `count` at its right.
/// The addresses a file of buffers lists, a line each, with
/// nothing of what each was, which is of the moment it was kept.
fn listed_in(kept: &std::path::Path) -> String {
    let kept = std::fs::read_to_string(kept).unwrap_or_default();
    let addresses = kept.lines().filter_map(|line| line.split('\t').next());
    addresses.flat_map(|address| [address, "\n"]).collect()
}

#[test]
fn ctrl_g_says_which_cell_is_shown_and_how_far_down_its_lines_his_cursor_is() {
    let mut opened = opened("printf 'at the gate'; sleep 30");
    opened.until("at the gate");
    let at = Instant::now();
    // A window of nine rows gives the cell seven, and its one
    // line is the first of them.
    opened.struck_at(KeyCode::Char('g'), KeyModifiers::CONTROL, at);
    notes(&opened, &["\"Gate on a Room\" [GATE01] 7 lines --14%--"]);
    opened.struck_at(KeyCode::Char('j'), KeyModifiers::NONE, at);
    notes(&opened, &[]);
    opened.struck_at(KeyCode::Char('g'), KeyModifiers::CONTROL, at);
    notes(&opened, &["\"Gate on a Room\" [GATE01] 7 lines --28%--"]);
    // With another key held beside Control it is another chord,
    // which names nothing.
    opened.struck_at(
        KeyCode::Char('g'),
        KeyModifiers::CONTROL | KeyModifiers::ALT,
        at,
    );
    let said = opened
        .window
        .modes
        .note
        .clone()
        .unwrap_or_default()
        .concat();
    assert!(!said.contains("GATE01"), "it named the cell: {said}");
}

#[test]
fn g_a_says_the_letter_under_his_cursor_and_its_number_as_his_editor_says_them() {
    let mut opened = opened("printf 'at the gate'; sleep 30");
    opened.until("at the gate");
    opened.type_in("0ga");
    notes(&opened, &["<a>  97,  Hex 61,  Octal 141"]);
    // The blank between two words has keys his editor types it
    // by, and his editor says them after its number.
    opened.type_in("llga");
    notes(&opened, &["< >  32,  Hex 20,  Oct 040, Digr SP"]);
    // A row nothing was written on is an empty line.
    opened.type_in("jga");
    notes(&opened, &["NUL"]);
    // It goes at his next key, as any note does.
    opened.type_in("k");
    notes(&opened, &[]);
}

#[test]
fn d_d_over_the_list_of_buffers_takes_its_row_off_the_list_and_closes_no_cell() {
    let mut opened = among_turns();
    // The gate, the rooms, the mirror and the lanes: one to four.
    buffered(&mut opened, &["ROOMS1", "MIRROR", "NEARBY"]);
    runs(&mut opened, "ls");
    assert!(lists(&opened, "Buffers", "4 of 4"), "{:?}", opened.rows());
    // The choice is on the gate, the one shown; a row down are
    // the rooms, which go with nothing asked.
    opened.type_in("jdd");
    assert!(lists(&opened, "Buffers", "3 of 3"), "{:?}", opened.rows());
    assert_eq!(row_of(&opened, "Rooms Link to Rooms"), "", "listed still");
    notes(&opened, &["buffer 2 deleted", "its cell runs on"]);
    assert!(!opened.window.modes.asks_an_end(), "the line asks");
    assert_eq!(opened.window.modes.mode, Mode::Listed(String::new()));
    // A count is that many rows from the chosen one, now the
    // mirror's, and past the list's end what rows there are: it
    // and the lanes.
    opened.type_in("5dd");
    assert!(lists(&opened, "Buffers", "1 of 1"), "{:?}", opened.rows());
    notes(&opened, &["2 buffers deleted", "their cells run on"]);
    let gate = row_of(&opened, "Gate on a Room");
    assert!(gate.contains("1 %a"), "{gate:?} isn't the one left");
    // No cell was closed by any of it, and none asked to be:
    // the node heard of the rows looked at and the cells opened.
    assert!(opened.closed.try_iter().next().is_none(), "a cell closed");
    let closes = |ask: &String| ask.starts_with("close");
    assert!(!opened.asked().iter().any(closes), "the node was asked");
}

#[test]
fn d_over_rows_selected_in_the_list_of_buffers_unlists_each_the_one_shown_last() {
    let mut opened = among_turns();
    // The gate, shown, was come to from the mirror, the third.
    buffered(&mut opened, &["ROOMS1", "MIRROR"]);
    runs(&mut opened, "ls");
    let _looked = opened.asked();
    // The gate and the rooms are selected and go: the window
    // turns to the mirror, shown before the gate, still a buffer,
    // and as whatever opens a cell does, takes the list away.
    opened.type_in("Vjd");
    let asked = opened.asked();
    assert!(asked.contains(&"join MIRROR".to_owned()), "{asked:?}");
    notes(&opened, &["2 buffers deleted", "their cells run on"]);
    assert!(!opened.window.modes.selects_rows(), "rows are selected");
    opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
    opened.until("at MIRROR");
    shows_in_normal(&opened, "MIRROR");
    runs(&mut opened, "ls");
    assert!(lists(&opened, "Buffers", "1 of 1"), "{:?}", opened.rows());
    let mirror = row_of(&opened, "3 %a");
    assert!(mirror.contains("The Mirror Builds"), "{mirror:?} isn't it");
    assert!(opened.closed.try_iter().next().is_none(), "a cell closed");
}

#[test]
fn bd_with_no_name_is_the_chosen_row_s_over_the_list_of_buffers_and_else_the_one_shown() {
    let mut opened = among_turns();
    buffered(&mut opened, &["ROOMS1", "MIRROR"]);
    runs(&mut opened, "ls");
    // Two rows down from the gate, shown, is the mirror.
    opened.type_in("jj");
    runs(&mut opened, "bd");
    notes(&opened, &["buffer 3 deleted", "its cell runs on"]);
    assert!(lists(&opened, "Buffers", "2 of 2"), "{:?}", opened.rows());
    shows_the_cell(&opened, "GATE01");
    // Over the list of every cell a row is no buffer: with the
    // choice a row up from the gate's, `:bd` is still the gate's,
    // and the rooms take its place, the mirror a buffer no more.
    runs(&mut opened, "Ex");
    opened.type_in("k");
    let _looked = opened.asked();
    runs(&mut opened, "bd");
    let asked = opened.asked();
    assert!(asked.contains(&"join ROOMS1".to_owned()), "{asked:?}");
}

#[test]
fn the_realm_s_next_window_opens_with_the_buffers_the_last_kept_held_by_the_node_or_not() {
    let script = "echo ready; sleep 30";
    let (opens, state) = keeping("buffers", script, Came::Named);
    let kept = state.last("home").beside("buffers").expect("a file");
    let read = || listed_in(&kept);
    let mut opened = window_on(opens, (60, 15));
    opened.until("ready");
    assert_eq!(read(), "GATE01\n", "the cell opened on isn't kept");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "e MIRROR");
    asked_for_and_shown(&mut opened, "MIRROR");
    assert_eq!(read(), "GATE01\nMIRROR\n", "a cell opened isn't kept");
    drop(opened);
    // The next window, on the gate, has both, the gate shown.
    let next = |state: &State| Opens {
        last: state.last("home"),
        ..opens_on(script, Came::Named)
    };
    let mut opened = window_on(next(&state), (60, 15));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "ls");
    assert!(lists(&opened, "Buffers", "2 of 2"), "{:?}", opened.rows());
    let gate = row_of(&opened, "Gate on a Room");
    assert!(gate.contains("1 %a"), "{gate:?} isn't the one shown");
    let mirror = row_of(&opened, "The Mirror Builds");
    assert!(mirror.contains("2 #h"), "{mirror:?} isn't a buffer kept");
    // One taken off is kept off.
    runs(&mut opened, "bd 1");
    assert_eq!(read(), "MIRROR\n", "a buffer taken off is kept");
    drop(opened);
    // A cell the node doesn't hold, as none of his is just after
    // a reboot, is a buffer of the next window's still, as a
    // buffer of his editor's leaves its list by `:bd` alone: the
    // window numbers those kept from one, lists the cell it
    // opens on after them, and says the one not held gone, with
    // no mark of a buffer loaded.
    std::fs::write(&kept, "CLOSED\nMIRROR\n").expect("it's written");
    let mut opened = window_on(next(&state), (60, 15));
    opened.until("ready");
    assert_eq!(read(), "CLOSED\nMIRROR\nGATE01\n", "one not held is let go");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "ls");
    assert!(lists(&opened, "Buffers", "3 of 3"), "{:?}", opened.rows());
    let gate = row_of(&opened, "Gate on a Room");
    assert!(gate.contains("3 %a"), "{gate:?} isn't after those kept");
    let mirror = row_of(&opened, "The Mirror Builds");
    assert!(mirror.contains("2 #h"), "{mirror:?} isn't numbered anew");
    let closed = row_of(&opened, "CLOSED");
    assert!(closed.contains("1    gone"), "{closed:?} isn't said gone");
    // It is found again once the node holds it, as a cell begun
    // again after a boot is: under its name, a buffer hidden.
    node_says(&mut opened, &[says("CLOSED", "shut Doors Open", "quiet")]);
    opened.type_in("j");
    let closed = row_of(&opened, "CLOSED");
    assert!(closed.contains("1  h"), "{closed:?} isn't found again");
    assert!(!closed.contains("gone"), "{closed:?} is said gone still");
    runs(&mut opened, "b closed");
    let asked = opened.asked();
    assert!(asked.contains(&"join CLOSED".to_owned()), "{asked:?}");
}

#[test]
fn the_buffers_a_window_takes_up_say_at_his_first_look_which_come_back_and_which_ended() {
    let script = "echo ready; sleep 30";
    let (opens, state) = keeping("buffers-after-a-boot", script, Came::Named);
    let kept = state.last("home").beside("buffers").expect("a file");
    let mut opened = window_on(opens, (80, 15));
    opened.until("ready");
    opened.window.clock = || NOW;
    assert_eq!(opened.states(), 0, "asked with every buffer's cell held");
    // What the window before kept, read just after a boot: the
    // node holds the gate's cell alone. A test's window is handed
    // what it asks the node by only once it is open, so the
    // buffers are taken up again here, as its opening takes them.
    let was = |address: &str, name: &str, session: &str| {
        format!(
            "{address}\tname={name}\tquest=\tsession={session}\tseen={}\n",
            NOW - 3600
        )
    };
    let before = [
        was("NEARBY", "lanes Are Woven", "s1"),
        was("ROOMS1", "Rooms Link", "s2"),
        was("SPENT1", "spent Rooms Close", "s3"),
    ];
    std::fs::write(&kept, before.concat()).expect("it's written");
    opened.window.takes_up_buffers();
    assert_eq!(
        opened.states(),
        1,
        "the node wasn't asked how their sessions stand as they were taken up"
    );
    // Its answer comes before any key of his can: two it brings
    // back, one not begun yet and one asked for, and one that
    // ended by itself.
    let stand = json!([
        {"key": "session:s1", "kind": "session", "state": "ended", "machine": "kestrel",
            "at": "2026-12-08T11:40:00.000Z",
            "returning": {"state": "waits", "was": "h1", "why": "it waits its turn"}},
        {"key": "session:s2", "kind": "session", "state": "ended", "machine": "kestrel",
            "at": "2026-12-08T11:40:00.000Z", "returning": {"state": "asked", "was": "h2"}},
        {"key": "session:s3", "kind": "session", "state": "ended", "machine": "kestrel",
            "at": "2026-12-08T11:48:00.000Z"},
    ]);
    let heard = Told::Reach(Answered::States(stand.as_array().cloned()));
    opened.window.hear(heard).expect("it hears");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "ls");
    assert!(lists(&opened, "Buffers", "4 of 4"), "{:?}", opened.rows());
    for (address, says) in [
        ("NEARBY", "waits to start"),
        ("ROOMS1", "starting again"),
        ("SPENT1", "ended 12 min"),
    ] {
        let row = row_of(&opened, address);
        assert!(row.contains(&format!("{says}  {address}")), "{row:?}");
    }
    // And his look asks nothing more, the answer under a minute
    // old: no row waits on one to say what it is.
    assert_eq!(opened.states(), 0, "asked again at his first look");
}

#[test]
fn a_buffer_the_node_holds_no_cell_for_is_listed_gone_opens_nothing_and_goes_by_dd() {
    let script = "echo ready; sleep 30";
    let (opens, state) = keeping("buffers-gone", script, Came::Named);
    let kept = state.last("home").beside("buffers").expect("a file");
    let read = || listed_in(&kept);
    std::fs::create_dir_all(kept.parent().expect("a folder")).expect("it's made");
    let before = "CLOSED\nSTALE1\nSPENT1\nENDED1\nMIRROR\n";
    std::fs::write(&kept, before).expect("it's written");
    let mut opened = window_on(opens, (60, 17));
    opened.until("ready");
    assert_eq!(
        read(),
        format!("{before}GATE01\n"),
        "one not held is let go"
    );
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "ls");
    assert!(lists(&opened, "Buffers", "6 of 6"), "{:?}", opened.rows());
    let _looked = opened.asked();
    // On its row no session is watched, there being none, and
    // Return opens nothing and asks the node nothing.
    opened.type_in("gg");
    assert_eq!(opened.asked(), ["look away"], "a cell not held was watched");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    notes(&opened, &["nothing to open: CLOSED is gone"]);
    assert_eq!(opened.asked(), [""; 0], "a cell not held was asked for");
    // By its address it is said gone as by its number, though a
    // buffer the node holds is called by a name that holds it.
    node_says(&mut opened, &[says("MIRROR", "the Closed Mirror", "quiet")]);
    runs(&mut opened, "b closed");
    notes(&opened, &["gone: CLOSED"]);
    assert_eq!(opened.asked(), [""; 0], "another was opened for it");
    // `dd` on its row takes it off for good, and says of no cell
    // that it runs on; nor do rows that are each gone.
    opened.type_in("dd");
    notes(&opened, &["buffer 1 deleted"]);
    assert_eq!(read(), "STALE1\nSPENT1\nENDED1\nMIRROR\nGATE01\n");
    opened.type_in("2dd");
    notes(&opened, &["2 buffers deleted"]);
    assert_eq!(read(), "ENDED1\nMIRROR\nGATE01\n", "they are kept off");
    // Of rows one of which the node holds, that one's runs on.
    opened.type_in("2dd");
    notes(&opened, &["2 buffers deleted", "their cells run on"]);
    assert_eq!(read(), "GATE01\n", "they are kept off");
    assert!(lists(&opened, "Buffers", "1 of 1"), "{:?}", opened.rows());
}

#[test]
fn the_realm_s_next_window_goes_back_to_the_cell_its_last_one_left_him_on() {
    let script = "echo ready; sleep 30";
    let state = State::of("window-alternate");
    let next = |state: &State, on: &str| {
        let mut opens = opens_on(script, Came::Named);
        opens.cell = cells::at(&opens.held, on).expect("it's held");
        opens.last = state.last("home");
        let mut opened = window_on(opens, (60, 15));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened
    };
    let caret = |opened: &mut Opened, seconds: u64| {
        let at = Instant::now() + Duration::from_secs(seconds);
        opened.struck_at(KeyCode::Char('^'), KeyModifiers::CONTROL, at);
    };
    // A window he opened and went nowhere from is the one he was
    // last in: the next, on another cell, goes back to its cell.
    drop(next(&state, "GATE01"));
    let mut opened = next(&state, "MIRROR");
    caret(&mut opened, 60);
    asked_for_and_shown(&mut opened, "GATE01");
    caret(&mut opened, 62);
    asked_for_and_shown(&mut opened, "MIRROR");
    drop(opened);
    // The next window opens on the gate: the mirror, which the
    // last one showed, is the cell before it.
    let mut opened = next(&state, "GATE01");
    runs(&mut opened, "ls");
    let mirror = row_of(&opened, "The Mirror Builds");
    assert!(mirror.contains("2 #h"), "{mirror:?} isn't the one before");
    let _looked = opened.asked();
    caret(&mut opened, 60);
    left_the_list_for(&mut opened, "MIRROR");
    caret(&mut opened, 62);
    asked_for_and_shown(&mut opened, "GATE01");
    drop(opened);
    // One that opens on the cell the last showed goes back to the
    // one that window showed before it.
    let mut opened = next(&state, "GATE01");
    caret(&mut opened, 60);
    asked_for_and_shown(&mut opened, "MIRROR");
    caret(&mut opened, 62);
    asked_for_and_shown(&mut opened, "GATE01");
    // A cell taken off the list since is none to go back to.
    runs(&mut opened, "bd 2");
    drop(opened);
    let mut opened = next(&state, "GATE01");
    caret(&mut opened, 60);
    said_in_normal(&opened, "E23: No alternate file");
    let asked = opened.asked();
    assert_eq!(asked, [""; 0], "a cell that is no buffer was asked for");
}

#[test]
fn the_leader_s_n_goes_on_to_the_next_cell_that_needs_him_and_b_back_to_the_one_before() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.leads('b');
    said_in_normal(&opened, "E23: No alternate file");
    assert_eq!(opened.asked(), [""; 0], "back asked the node of no cell");
    // The mirror needs him. Refused, it isn't the cell shown, so
    // there is still no cell before this one.
    opened.type_in(" n");
    assert_eq!(opened.asked(), ["join MIRROR"]);
    said_in_normal(&opened, "opening The Mirror Builds");
    // The one key heard while it opens is said beside it, where
    // the line has the room.
    let note = ["opening The Mirror Builds", "Esc leaves it"].map(str::to_owned);
    assert_eq!(opened.window.modes.note.as_deref(), Some(&note[..]));
    opened.hears_refused("MIRROR");
    said_in_normal(&opened, "MIRROR has nothing to join");
    opened.type_in(" b");
    said_in_normal(&opened, "E23: No alternate file");
    // Asked for again, the letter is let go and tapped once more,
    // long after, while the node is waited on: that asks nothing
    // new and leaves it opening.
    let asked = Instant::now();
    opened.type_in(" n");
    assert_eq!(opened.asked(), ["join MIRROR"]);
    // Typed ahead of the node's answer, the keys that would give
    // the cell left its keys and a line reach neither cell.
    opened.type_in("iz");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    let let_go = KeyEvent::new_with_kind(
        KeyCode::Char('n'),
        KeyModifiers::NONE,
        crossterm::event::KeyEventKind::Release,
    );
    let soon = asked + Duration::from_millis(80);
    let heard = Told::Terminal(Event::Key(let_go), soon);
    opened.window.hear(heard).expect("it hears");
    let again = asked + Duration::from_secs(2);
    opened.pressed_at(KeyCode::Char('n'), again);
    assert_eq!(opened.asked(), [""; 0], "n again asked anew");
    said_in_normal(&opened, "opening The Mirror Builds");
    opened.hears_joined("MIRROR", TWICE);
    opened.until("the mirror");
    // The keys stay the window's, and the letter still held says
    // nothing over the cell opened.
    for wait in [200, 225] {
        opened.pressed_at(KeyCode::Char('n'), again + Duration::from_millis(wait));
    }
    shows_in_normal(&opened, "MIRROR");
    // So nothing reached the cell until i gave it the keys, once
    // what was typed ahead had paused.
    opened.pressed_at(KeyCode::Char('i'), again + Duration::from_secs(2));
    opened.type_in("x");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    opened.type_in("y");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    opened.until("got [x][y]");
    // No other cell needs him now.
    opened.leads('n');
    said_in_normal(&opened, "no other cell needs you");
    assert_eq!(opened.asked(), [""; 0], "next asked the node of no cell");
    // Back is the cell shown before, and back again is this one:
    // the same key goes between the two.
    opened.type_in(" b");
    assert_eq!(opened.asked(), ["join GATE01"]);
    let joined = joins(&opened, "GATE01", "echo the gate; sleep 30");
    opened.window.hear(joined).expect("it hears");
    opened.until("the gate");
    shows_in_normal(&opened, "GATE01");
    opened.type_in(" b");
    assert_eq!(opened.asked(), ["join MIRROR"]);
    // A cell the node has let go is said gone by the name it had,
    // and nothing is asked.
    let joined = joins(&opened, "MIRROR", "echo the mirror again; sleep 30");
    opened.window.hear(joined).expect("it hears");
    opened.until("the mirror again");
    let gone = json!({"gone": ["cell:GATE01"]});
    let heard = Told::Node(Heard::Answer(gone));
    opened.window.hear(heard).expect("it hears");
    opened.type_in(" b");
    said_in_normal(&opened, "gone: Gate on a Room");
    assert_eq!(
        opened.asked(),
        [""; 0],
        "back asked the node of a cell gone"
    );
}
