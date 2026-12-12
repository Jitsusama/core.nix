//! What could finish a command, and the lists of buffers and of every cell.

use super::*;

#[test]
fn the_menu_stands_over_the_word_at_the_caret_whatever_is_typed_after_it() {
    let mut opened = among_lanes();
    opened.type_in(":e LA x");
    opened.press(KeyCode::Left, KeyModifiers::NONE);
    opened.press(KeyCode::Left, KeyModifiers::NONE);
    // Tab finishes the word the caret stands after, and its
    // rows stand over that word as they do at a line's end.
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    let frame = opened.window.frame();
    assert_eq!(frame.row_text(14), ":e LANES2 x");
    let caret = frame.caret.expect("a caret");
    assert_eq!((caret.column, caret.row), (9, 14), "not after the word");
    let over = ["   LANES2  Lanes", "   NEARBY  lanes Are Woven"];
    assert_eq!(opened.rows()[10..12], over, "not over the word");
}

#[test]
fn what_could_finish_a_command_is_listed_over_the_line_which_says_what_normal_says() {
    let mut opened = among_lanes();
    let cell = opened.rows()[9..13].to_vec();
    // Nothing typed lists nothing, as his editor's line doesn't,
    // and the line's right names no command: it says what it
    // says in Normal.
    opened.type_in(":");
    let rows = opened.rows();
    assert_eq!(rows[9..13], cell[..], "an empty line listed something");
    assert_eq!(sides(&rows[13]), ("CMD", "W 1"));
    // A name being typed lists what it could be over the line,
    // a step of shade round the words, and the line under them
    // says what it says in Normal.
    opened.type_in("bu");
    let rows = opened.rows();
    let listed = ["", "  buffer   opens", "  buffers  lists", ""];
    assert_eq!(rows[9..13], listed);
    assert_eq!(sides(&rows[13]), ("CMD", "W 1"));
    assert_eq!(rows[14], ":bu");
    // A key of the menu's writes a row on the line and lights it.
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    let frame = opened.window.frame();
    let style = |row: u16| frame.get(1, row).style;
    assert_eq!(frame.row_text(14), ":buffer");
    assert_eq!(frame.row_text(10), listed[1], "the rows moved");
    assert_ne!(style(10), style(11), "the row written isn't lit");
    assert_eq!(style(11), style(12), "a row not written is lit");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(opened.rows()[9..13], cell[..], "the menu outlived the line");
    // The cells a command takes are listed as their name is
    // typed, over where one is written, and none is written.
    opened.type_in(":e LA");
    let rows = opened.rows();
    let cells = ["   LANES2  Lanes", "   NEARBY  lanes Are Woven"];
    assert_eq!(rows[10..12], cells, "not listed as typed");
    assert_eq!(rows[14], ":e LA");
    // A name none of them fits lists nothing, and says nothing.
    opened.type_in("zz");
    let rows = opened.rows();
    assert_eq!(rows[9..13], cell[..], "none fits and something is listed");
    assert_eq!(sides(&rows[13]).0, "CMD");
    opened.press(KeyCode::Backspace, KeyModifiers::NONE);
    opened.press(KeyCode::Backspace, KeyModifiers::NONE);
    assert_eq!(opened.rows()[10..12], cells, "not listed again");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    let rows = opened.rows();
    assert_eq!(rows[10..12], cells);
    assert_eq!(rows[14], ":e LANES2");
    assert_eq!(sides(&rows[13]), ("CMD", "W 1"));
}

#[test]
fn the_caret_on_the_line_stands_where_a_key_moved_it_and_the_list_waits_for_its_end() {
    let mut opened = among_lanes();
    let cell = opened.rows()[9..13].to_vec();
    let at = |opened: &Opened| {
        let caret = opened.window.frame().caret.expect("a caret");
        (caret.column, caret.row, caret.shape)
    };
    opened.type_in(":bu");
    assert_eq!(at(&opened), (3, 14, Shape::Bar));
    // Left takes it into the line, which reads whole under it,
    // and nothing is listed for a line's middle.
    opened.press(KeyCode::Left, KeyModifiers::NONE);
    assert_eq!(at(&opened), (2, 14, Shape::Bar));
    let rows = opened.rows();
    assert_eq!(rows[14], ":bu");
    assert_eq!(rows[9..13], cell[..], "listed for the line's middle");
    // A letter goes in where it stands, and what follows stays.
    opened.type_in("x");
    assert_eq!(opened.rows()[14], ":bxu");
    assert_eq!(at(&opened), (3, 14, Shape::Bar));
    // At the line's end again, what could finish it is listed.
    opened.press(KeyCode::Backspace, KeyModifiers::NONE);
    opened.press(KeyCode::End, KeyModifiers::NONE);
    let rows = opened.rows();
    let listed = ["", "  buffer   opens", "  buffers  lists", ""];
    assert_eq!(rows[9..13], listed);
    assert_eq!(at(&opened), (3, 14, Shape::Bar));
}

#[test]
fn the_finder_s_float_is_laid_over_the_rows_the_cell_has_and_no_fewer() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    let shade = Color::AnsiValue(1);
    opened.window.theme = Theme::of(&[("sunken", shade)], &[]);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "ls");
    // Thirteen rows are the cell's: four fifths of them, ten,
    // are the float's, in their middle.
    let frame = opened.window.frame();
    let shaded: Vec<u16> = (0..frame.rows)
        .filter(|row| frame.get(30, *row).style.ground == shade)
        .collect();
    assert_eq!(shaded, (1..=10).collect::<Vec<u16>>());
}

#[test]
fn tab_after_e_writes_each_cell_that_could_be_meant_and_return_opens_the_one_written() {
    let mut opened = among_lanes();
    // The cells whose names hold what's typed, as the list has
    // them, which is by name where none says a turn, each written
    // by its address with its name at the line's right.
    opened.type_in(":e LA");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_and_said(&opened, "e LANES2", "Lanes \u{b7} 1 of 2");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_and_said(&opened, "e NEARBY", "lanes Are Woven \u{b7} 2 of 2");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_and_said(&opened, "e LANES2", "Lanes \u{b7} 1 of 2");
    opened.press(KeyCode::BackTab, KeyModifiers::SHIFT);
    written_and_said(&opened, "e NEARBY", "lanes Are Woven \u{b7} 2 of 2");
    assert_eq!(opened.asked(), [""; 0], "going through the cells asked");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    asked_for_and_shown(&mut opened, "NEARBY");
    // An address begun is finished, whatever its case, and back
    // from what's typed is the last that fits.
    opened.type_in(":e mir");
    opened.press(KeyCode::BackTab, KeyModifiers::SHIFT);
    written_and_said(&opened, "e MIRROR", "The Mirror Builds \u{b7} 1 of 1");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // With nothing said every cell could be meant, the one shown
    // among them, a buffer or not, as the list has them: the one
    // that needs him first, and back from nothing the last by
    // name.
    opened.type_in(":e ");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_and_said(&opened, "e MIRROR", "The Mirror Builds \u{b7} 1 of 5");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in(":e ");
    opened.press(KeyCode::BackTab, KeyModifiers::SHIFT);
    written_and_said(&opened, "e ROOM07", "Room 7 Holds \u{b7} 5 of 5");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // What no cell fits lists nothing, and the line is left as
    // typed.
    opened.type_in(":e zebra");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_alone(&opened, "e zebra");
    // That nothing fits is said nowhere while it's typed, and a
    // letter more changes nothing: the line's right is the
    // counts' throughout, as in Normal.
    let line = &opened.rows()[13];
    assert!(line.ends_with("  W 1"), "{line:?}");
    opened.type_in("s");
    written_alone(&opened, "e zebras");
    let line = &opened.rows()[13];
    assert!(line.ends_with("  W 1"), "{line:?}");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // An address is begun from its start: letters from inside one
    // are no part of a name.
    opened.type_in(":e ate0");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_alone(&opened, "e ate0");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // An address begun fits its cell though no name holds it.
    opened.type_in(":e nea");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_and_said(&opened, "e NEARBY", "lanes Are Woven \u{b7} 1 of 1");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // A cell whose address starts with what's typed comes before
    // one whose name holds it, so Tab's first is the cell Return
    // alone would open.
    opened.type_in(":e room");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_and_said(&opened, "e ROOM07", "Room 7 Holds \u{b7} 1 of 2");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_and_said(&opened, "e GATE01", "Gate on a Room \u{b7} 2 of 2");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // And the cell at an address comes before one whose name
    // holds that address, though by name it's the later.
    node_says(&mut opened, &[says("HEIR01", "Heir of LANES2", "quiet")]);
    opened.type_in(":e lanes2");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_and_said(&opened, "e LANES2", "Lanes \u{b7} 1 of 2");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // Then a name that starts with what's typed, and last one
    // that holds it further in, though by name that's the first.
    opened.type_in(":e lanes");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_and_said(&opened, "e LANES2", "Lanes \u{b7} 1 of 3");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_and_said(&opened, "e NEARBY", "lanes Are Woven \u{b7} 2 of 3");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_and_said(&opened, "e HEIR01", "Heir of LANES2 \u{b7} 3 of 3");
}

#[test]
fn tab_after_b_and_bd_goes_through_the_buffers_alone_by_their_numbers() {
    let mut opened = among_turns();
    // The gate, the rooms and the mirror: one, two and three.
    // Every list of cells has the mirror first and the gate last.
    buffered(&mut opened, &["ROOMS1", "MIRROR"]);
    opened.type_in(":b ");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_and_said(&opened, "b GATE01", "Gate on a Room \u{b7} 1 of 3");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_and_said(&opened, "b ROOMS1", "Rooms Link to Rooms \u{b7} 2 of 3");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_and_said(&opened, "b MIRROR", "The Mirror Builds \u{b7} 3 of 3");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // With a word said, the buffer whose address starts with it,
    // then those whose names hold it, by number.
    opened.type_in(":b ro");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_and_said(&opened, "b ROOMS1", "Rooms Link to Rooms \u{b7} 1 of 3");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_and_said(&opened, "b GATE01", "Gate on a Room \u{b7} 2 of 3");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_and_said(&opened, "b MIRROR", "The Mirror Builds \u{b7} 3 of 3");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // The lanes are a cell and no buffer, so no Tab writes them.
    opened.type_in(":b nea");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_alone(&opened, "b nea");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // `:bd` is given the same, and Return unlists the one written.
    opened.type_in(":bd ");
    opened.press(KeyCode::BackTab, KeyModifiers::SHIFT);
    written_and_said(&opened, "bd MIRROR", "The Mirror Builds \u{b7} 3 of 3");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    said_in_normal(&opened, "buffer 3 deleted");
    assert_eq!(opened.asked(), [""; 0], "a buffer unlisted asked");
}

#[test]
fn ls_floats_the_list_of_buffers_with_the_keys_its_own_and_the_choice_on_the_one_shown() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "ls");
    assert_eq!(opened.window.modes.mode, Mode::Listed(String::new()));
    // The gate he opened the window on is the one buffer, and is
    // said as his editor says the one shown: its number, then
    // `%a`. The mirror is a cell the node holds and no buffer.
    let rows = opened.rows();
    assert!(lists(&opened, "Buffers", "1 of 1"), "no buffers: {rows:?}");
    let gate = row_of(&opened, "Gate on a Room");
    let numbered = " 1 %a Gate on a Room";
    assert!(gate.contains(numbered), "{gate:?} doesn't number the gate");
    assert_eq!(row_of(&opened, "The Mirror Builds"), "", "a cell listed");
    assert_eq!(opened.asked(), ["look GATE01"]);
    // Return there, the key that gets him past his editor's list,
    // puts the list away and leaves the keys the window's: what he
    // types next is a command, and the cell is sent none of it.
    let read = Instant::now() + Duration::from_secs(2);
    opened.returns(read);
    assert_eq!(opened.window.modes.mode, Mode::Normal);
    // The list gone, the session it looked at is watched no more.
    let away = ["look away"];
    assert_eq!(opened.asked(), away, "Return past the list asked");
    // His editor's other names for the command list them too.
    for names in ["buffers", "files"] {
        runs(&mut opened, names);
        assert!(lists(&opened, "Buffers", "1 of 1"), ":{names} lists none");
    }
}

#[test]
fn explore_floats_the_list_of_every_cell_and_return_on_one_makes_it_a_buffer() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "Ex");
    assert_eq!(opened.window.modes.mode, Mode::Listed(String::new()));
    assert!(lists(&opened, "Cells", "2 of 2"), "{:?}", opened.rows());
    // No cell is said by a number there: a buffer's is `:ls`'s.
    let gate = row_of(&opened, "Gate on a Room");
    assert!(!gate.contains("%a"), "{gate:?} numbers a cell");
    // The mirror needs him and so is listed first; the choice is
    // on the gate, the cell shown, a row below it.
    assert_eq!(opened.asked(), ["look GATE01"]);
    // Going through the cells makes none a buffer: with the
    // choice on the mirror, `:ls` over the list still has one.
    opened.type_in("k");
    assert_eq!(opened.asked(), ["look MIRROR"]);
    runs(&mut opened, "ls");
    assert!(lists(&opened, "Buffers", "1 of 1"), "{:?}", opened.rows());
    // `:Explore` over that list is the cells again, and Return
    // on the mirror opens it.
    runs(&mut opened, "Explore");
    opened.type_in("k");
    let _looked = opened.asked();
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(opened.asked(), ["look away", "join MIRROR"]);
    opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
    opened.until("at MIRROR");
    // So it is the second buffer and the one shown, and the gate
    // is the one before it, said as his editor says them.
    let later = Instant::now() + Duration::from_secs(2);
    opened.struck_at(KeyCode::Esc, KeyModifiers::NONE, later);
    opened.pressed_at(KeyCode::Char(':'), later);
    opened.pressed_at(KeyCode::Char('l'), later);
    opened.pressed_at(KeyCode::Char('s'), later);
    opened.returns(later);
    assert!(lists(&opened, "Buffers", "2 of 2"), "{:?}", opened.rows());
    let gate = row_of(&opened, "Gate on a Room");
    assert!(gate.contains("1 #h"), "{gate:?} isn't the one before");
    let mirror = row_of(&opened, "The Mirror Builds");
    assert!(mirror.contains("2 %a"), "{mirror:?} isn't the one shown");
    // What's typed over the list narrows it, as it does any, and
    // `:bd` over it leaves the list up with one buffer fewer.
    opened.pressed_at(KeyCode::Char('/'), later);
    opened.pressed_at(KeyCode::Char('g'), later);
    opened.pressed_at(KeyCode::Char('a'), later);
    assert_eq!(row_of(&opened, "The Mirror Builds"), "", "not narrowed");
    opened.struck_at(KeyCode::Char('u'), KeyModifiers::CONTROL, later);
    opened.pressed_at(KeyCode::Esc, later);
    opened.pressed_at(KeyCode::Char(':'), later);
    opened.pressed_at(KeyCode::Char('b'), later);
    opened.pressed_at(KeyCode::Char('d'), later);
    opened.pressed_at(KeyCode::Char('1'), later);
    opened.returns(later + Duration::from_secs(2));
    assert_eq!(row_of(&opened, "Gate on a Room"), "", "listed still");
    assert!(lists(&opened, "Buffers", "1 of 1"), "{:?}", opened.rows());
}
