//! What the terminal is asked for and hands over: first keys, the mouse, Normal's block.

use super::*;

#[test]
fn an_ask_writes_none_of_its_control_characters_to_his_terminal() {
    let chord = (KeyCode::Char('n'), KeyModifiers::ALT);
    let mut opened = opened_in(ONCE, (80, 15));
    opened.until("ready");
    opened.gives();
    // The words are another machine's, and a session's to write:
    // an escape that clears, a bell, the one-byte start of a
    // sequence and a return to the row's start among them.
    let mut lanes = says("NEARBY", "lanes Are Woven", "needs-you");
    lanes["asks"] = json!("\u{1b}[2J\u{7}Weave\u{9b}31m them\rnow?");
    node_says(&mut opened, &[lanes]);
    opened.waits(&[]);
    opened.struck_at(chord.0, chord.1, Instant::now() + Duration::from_secs(60));
    opened.hears_joined("NEARBY", "echo at NEARBY; sleep 30");
    opened.until("at NEARBY");
    // What's left of each is its letters, which are words.
    said_in_normal(&opened, "[2JWeave31m themnow?");
    assert_eq!(opened.rows()[0], "at NEARBY", "the ask cleared the cell");
}

#[test]
fn what_s_typed_as_a_window_opens_with_the_finder_over_a_cell_is_nobody_s() {
    let before = Instant::now();
    let mut opened = came_in(ONCE, (60, 15), Came::Listed);
    // Return would give the cell under the float the keys, and the
    // letters would narrow the list he hasn't read.
    typed_at(&mut opened, "no", before);
    assert_eq!(
        opened.window.modes.mode,
        Mode::Find(String::new()),
        "what was typed before the finder could be read was the finder's"
    );
    // What's typed once he could have read it is the finder's.
    let later = Instant::now() + Duration::from_secs(60);
    opened.pressed_at(KeyCode::Char('g'), later);
    assert_eq!(opened.window.modes.mode, Mode::Find("g".to_owned()));
}

#[test]
fn what_the_terminal_held_as_the_reading_started_is_read_as_then_and_the_rest_as_now() {
    let began = Instant::now();
    let mut held = true;
    let mut read = Vec::new();
    // Two things waited as the reading started, then nothing did,
    // and what waits after that was typed after it.
    for (waiting, after) in [(true, 1), (true, 2), (false, 3), (true, 4)] {
        let now = began + Duration::from_secs(after);
        let at = read_at(&mut held, waiting, began, now);
        read.push(at.duration_since(began).as_secs());
    }
    assert_eq!(
        read,
        [0, 0, 3, 4],
        "what was typed ahead and what was typed after aren't told apart"
    );
}

#[test]
fn what_s_typed_as_a_window_opens_on_a_cell_he_named_is_his_from_the_first_key() {
    let before = Instant::now();
    let mut opened = came_in(ONCE, (60, 9), Came::Named);
    opened.until("ready");
    // He named the cell, so nothing waits on his reading it: the
    // keys are Normal's, whose i gives the cell the rest.
    typed_at(&mut opened, "ino", before);
    let (rows, _) = opened.until("got [");
    assert!(rows.iter().any(|row| row == "got [no]"), "{rows:?}");
}

#[test]
fn a_smaller_window_gives_the_cell_a_smaller_room() {
    let mut opened = opened("trap 'stty size' WINCH; stty size; while :; do sleep 1; done");
    opened.until("7 60");
    opened.gives();
    opened
        .window
        .hear(Told::Terminal(Event::Resize(50, 7), Instant::now()))
        .expect("it hears");
    opened.until("5 50");
    let frame = opened.window.frame();
    assert_eq!((frame.columns, frame.rows), (50, 7));
    assert_eq!(frame.row_text(5), format!("INS{}W 1", " ".repeat(44)));
    assert_eq!(frame.row_text(6), "", "the row under the line");
}

#[test]
fn normal_mode_is_named_stands_a_block_on_the_cell_and_closes_by_colon_q() {
    let mut opened = opened("printf 'one two'; sleep 30");
    opened.until("one two");
    // While the keys are the cell's the line names that.
    opened.gives();
    assert_eq!(at_left(&opened.rows()[7]), "INS");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let frame = opened.window.frame();
    // Normal is named as every mode is, in three capitals.
    assert_eq!(at_left(&frame.row_text(7)), "NOR");
    assert_eq!(at_right(&frame.row_text(7)), "W 1");
    // His editor's Normal over a terminal: a block that doesn't
    // blink, standing where the cell's own cursor was.
    let stands = Caret {
        column: 7,
        row: 0,
        shape: Shape::Block,
        blinks: false,
    };
    assert_eq!(frame.caret, Some(stands), "normal stands no block");
    opened.press(KeyCode::Char(':'), KeyModifiers::NONE);
    opened.press(KeyCode::Char('q'), KeyModifiers::NONE);
    let frame = opened.window.frame();
    // Nor over a command, whose colon says where the keys go.
    assert_eq!(at_left(&frame.row_text(7)), "CMD");
    assert_eq!(frame.row_text(8), ":q");
    // The row was the window's before he typed: the cell is the
    // size it was, and nothing it shows moved.
    assert_eq!(opened.window.joined.size().rows, 7, "the cell was resized");
    assert_eq!(frame.row_text(0), "one two");
    assert_eq!(
        frame.caret.map(|caret| (caret.column, caret.row)),
        Some((2, 8)),
        "the caret isn't after what's typed"
    );
    assert_eq!(
        opened.press(KeyCode::Enter, KeyModifiers::NONE),
        Some(Ended::Left)
    );
}

#[test]
fn a_join_that_ends_by_itself_ends_the_window_with_its_code() {
    let mut opened = opened("echo first; echo going; exit 3");
    let started = Timed::start();
    loop {
        if let Ok(told) = opened.told.recv_timeout(Duration::from_millis(100))
            && let Some(ended) = opened.window.hear(told).expect("it hears")
        {
            assert_eq!(
                ended,
                Ended::Went {
                    code: Some(3),
                    said: "first; going".to_owned()
                }
            );
            break;
        }
        assert!(
            started.within(PATIENCE),
            "the window never ended with its cell: it {}",
            started.said(PATIENCE)
        );
    }
}

#[test]
fn the_terminal_is_asked_for_what_the_cell_asks_of_its_own() {
    // The cell asks for kitty's keyboard with a key's release.
    let mut opened = opened("printf '\\033[>3u'; printf asked; sleep 30");
    opened.until("asked");
    opened.window.draw().expect("it draws");
    assert!(
        opened
            .window
            .asked
            .contains(KeyboardEnhancementFlags::REPORT_EVENT_TYPES),
        "the window's terminal wasn't asked for releases"
    );
    // Telling keys apart and a key's release, as kitty's protocol
    // numbers the two: 1 and 2.
    let written = String::from_utf8_lossy(&opened.window.out).into_owned();
    assert!(
        written.contains("\u{1b}[>3u"),
        "the ask never reached the terminal: {written:?}"
    );
    assert_eq!(opened.window.cell.standing, Standing::Moving);
}

#[test]
fn a_cell_that_asked_for_kitty_s_keys_is_typed_to_in_them() {
    // It asks to be told keys apart, then says the seven bytes it
    // reads after the escape's own. Its echo is off before it
    // says it asked: left to the read, a key pressed between the
    // two was said back by the terminal as well.
    let script = "stty -echo; printf '\\033[>1u'; printf asked; IFS= read -r -s -n 7 key; \
        printf ' got%s' \"${key#?}\"; sleep 30";
    let mut opened = opened(script);
    opened.until("asked");
    opened.gives();
    opened.press(KeyCode::Enter, KeyModifiers::SHIFT);
    let (rows, _) = opened.until("got");
    assert_eq!(
        rows[0], "asked got[13;2u",
        "Shift+Return wasn't spelt apart"
    );
}

/// A cell that asks its terminal for the mouse as pi does, and
/// says each `long` bytes it's sent after their escape's own: a
/// wheel at a column and a row under ten is ten bytes long, and a
/// button there nine.
fn pointed_at(long: usize) -> String {
    format!(
        "stty -echo; printf '\\033[?1000h\\033[?1006h'; printf asked; \
        while IFS= read -r -s -n {long} sent; do printf ' got%s' \"${{sent#?}}\"; done"
    )
}

#[test]
fn a_wheel_scrolls_a_cell_s_own_lines_and_the_keys_are_the_window_s() {
    let mut opened = opened("seq 40; echo ready; sleep 30");
    opened.until("ready");
    opened.points(MouseEventKind::ScrollUp, 2);
    assert_eq!(
        opened.window.joined.back(),
        3,
        "the wheel didn't scroll three lines back"
    );
    assert_eq!(
        opened.window.modes.mode,
        Mode::Normal,
        "lines scrolled back are read with the cell's keys"
    );
    opened.points(MouseEventKind::ScrollDown, 2);
    assert_eq!(
        opened.window.joined.back(),
        0,
        "the wheel didn't scroll on to the newest"
    );
}

#[test]
fn a_wheel_over_a_cell_that_asked_for_the_mouse_is_sent_to_it_where_it_turned() {
    let mut opened = opened(&pointed_at(10));
    opened.until("asked");
    opened.gives();
    opened.points(MouseEventKind::ScrollUp, 2);
    let (rows, _) = opened.until("got");
    assert_eq!(rows[0], "asked got[<64;5;3M", "the wheel wasn't the cell's");
    // The window's own line is under the cell's last row, where a
    // wheel turned on it is read as turned.
    opened.points(MouseEventKind::ScrollDown, 7);
    let (rows, _) = opened.until("7M");
    assert_eq!(
        rows[0], "asked got[<64;5;3M got[<65;5;7M",
        "a wheel on the window's line wasn't turned on the cell's last row"
    );
    assert_eq!(opened.window.modes.mode, Mode::Cell, "the keys moved");
    assert_eq!(opened.window.joined.back(), 0, "the window scrolled too");
}

#[test]
fn a_button_on_the_window_s_own_line_is_nobody_s() {
    let mut opened = opened(&pointed_at(9));
    opened.until("asked");
    opened.gives();
    let left = MouseEventKind::Down(MouseButton::Left);
    opened.points(left, 7);
    opened.points(left, 1);
    let (rows, _) = opened.until("got");
    assert_eq!(
        rows[0], "asked got[<0;5;2M",
        "the cell wasn't sent the button pressed on it alone"
    );
}

#[test]
fn the_left_button_pressed_over_a_cell_in_normal_puts_the_block_under_it() {
    // A cell that asked for the mouse, as pi does: the keys the
    // window's, the button is too, and the cell is sent nothing.
    let mut opened = opened(&format!("printf 'one two\\nthree\\n'; {}", pointed_at(9)));
    opened.until("asked");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let left = MouseEventKind::Down(MouseButton::Left);
    let stands = |opened: &Opened| {
        let caret = opened.window.frame().caret.expect("a cursor is shown");
        (caret.column, caret.row)
    };
    opened.points(left, 0);
    assert_eq!(stands(&opened), (4, 0), "the block isn't where he pressed");
    opened.points(left, 1);
    assert_eq!(stands(&opened), (4, 1), "nor on the row under it");
    // What was selected is put out, on the screen as in the modes.
    opened.type_in("v");
    assert!(opened.window.joined.selects(), "v selected nothing");
    opened.points(left, 0);
    assert!(!opened.window.joined.selects(), "a click left it lit");
    assert_eq!(stands(&opened), (4, 0), "the block didn't go with it");
    opened.points(left, 1);
    // On the window's own line the button is nobody's.
    opened.points(left, 7);
    assert_eq!(stands(&opened), (4, 1), "the window's line moved it");
    assert_eq!(opened.window.modes.mode, Mode::Normal, "the keys moved");
    // The keys the cell's again, a button is the cell's, and it
    // was told of none of those.
    opened.type_in("i");
    opened.points(left, 1);
    let (rows, _) = opened.until("got");
    assert_eq!(rows[2], "asked got[<0;5;2M", "the cell heard a click");
}

#[test]
fn the_terminal_is_asked_for_the_mouse_and_for_drags_once_the_cell_asks_for_them() {
    let script = "printf first; read -r go; printf '\\033[?1002h'; printf asked; sleep 30";
    let mut opened = opened(script);
    opened.until("first");
    opened.gives();
    opened.window.draw().expect("it draws");
    let written = String::from_utf8_lossy(&opened.window.out).into_owned();
    for asks in ["\u{1b}[?1000h", "\u{1b}[?1006h"] {
        assert!(
            written.contains(asks),
            "the window's terminal wasn't asked {asks:?}: {written:?}"
        );
    }
    assert!(
        !written.contains("\u{1b}[?1002h"),
        "drags were asked for a cell that asked for none: {written:?}"
    );
    // What it has asked already it doesn't ask with each frame.
    let drawn = opened.window.out.len();
    opened.window.draw().expect("it draws");
    let again = String::from_utf8_lossy(&opened.window.out[drawn..]).into_owned();
    assert!(
        !again.contains("\u{1b}[?1000h"),
        "the mouse was asked for again with nothing changed: {again:?}"
    );
    let drawn = opened.window.out.len();
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    opened.until("asked");
    opened.window.draw().expect("it draws");
    let written = String::from_utf8_lossy(&opened.window.out[drawn..]).into_owned();
    assert!(
        written.contains("\u{1b}[?1002h"),
        "the cell's drags were never asked of the terminal: {written:?}"
    );
}

#[test]
fn normal_s_block_goes_over_the_cell_by_vim_s_keys_and_a_count_and_i_gives_it_up() {
    let mut opened = opened("printf 'one two\\nthree four\\nfive'; sleep 30");
    opened.until("five");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let stands = |opened: &Opened| {
        let caret = opened.window.frame().caret.expect("a cursor is shown");
        assert_eq!(
            (caret.shape, caret.blinks),
            (Shape::Block, false),
            "Normal's cursor is no steady block"
        );
        (caret.column, caret.row)
    };
    assert_eq!(stands(&opened), (4, 2), "it starts where the cell's was");
    for (typed, wanted) in [
        ("2k", (4, 0)),
        ("0e", (2, 0)),
        ("j$", (9, 1)),
        ("bh", (5, 1)),
    ] {
        opened.type_in(typed);
        assert_eq!(stands(&opened), wanted, "{typed} went elsewhere");
    }
    // A count that waits for its key is said nowhere, as his
    // editor says none with its `showcmd` off.
    opened.type_in("3");
    assert_eq!(under(&opened), "", "a count that waits is said");
    opened.type_in("l");
    assert_eq!(stands(&opened), (8, 1), "3l went elsewhere");
    assert_eq!(under(&opened), "", "a count spent is said");
    // The keys the cell's again, the cursor is the cell's own, after
    // its last word and not where the block was left. Where it
    // rested is no cursor read before the first key: that one is the
    // window's, left wherever the cell's was as the window last
    // heard it draw, which a frame can show a moment before.
    opened.type_in("i");
    let caret = opened.window.frame().caret.expect("a cursor is shown");
    let at = (caret.column, caret.row);
    assert_eq!(at, (4, 2), "the cursor isn't the cell's own");
}

#[test]
fn what_he_typed_too_long_to_say_back_is_cut_and_not_left_unsaid() {
    let mut opened = opened("printf 'one two\\ntwo one\\none end'; sleep 30");
    opened.until("end");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // Each note is wider than a row of 60 columns: left unsaid,
    // Return would seem a key the portal hadn't taken.
    let cases = [
        (
            "/the gate that builds on a room was never here",
            "E486: Pattern not found: the gate that builds on a room was\u{2026}",
        ),
        (
            "/a(nd a pattern too long to be read as one where it is said",
            "Not a pattern: a(nd a pattern too long to be read as one\u{2026}",
        ),
        (
            ":write the whole of this screen down to a file somewhere",
            "E492: Not an editor command: write the whole of this screen\u{2026}",
        ),
        (
            ":q and then a good deal more than fits on so narrow a line",
            "E488: Trailing characters: and then a good deal more than\u{2026}",
        ),
    ];
    for (typed, said) in cases {
        opened.type_in(typed);
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(under(&opened), said, "{typed}");
    }
    // Where it has the room it's said whole, as his editor says it.
    let mut wide = opened_in("echo ready; sleep 30", (100, 9));
    wide.until("ready");
    wide.press(KeyCode::Esc, KeyModifiers::NONE);
    wide.type_in(cases[0].0);
    wide.press(KeyCode::Enter, KeyModifiers::NONE);
    let whole = "E486: Pattern not found: the gate that builds on a room was never here";
    assert_eq!(under(&wide), whole);
}
