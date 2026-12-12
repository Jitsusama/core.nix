//! Normal's keys over a cell: slips, searches, jumps and marks.

use super::*;

/// Neovim's own word on what it says of a slip: each line the
/// keys typed, a tab, and the message it then held, read from
/// Neovim 0.12.6 with no configuration and the keys fed as typed.
const REFUSALS: &str = include_str!("../../modes/refusals.neovim.txt");

#[test]
fn a_slip_over_a_cell_is_said_in_neovim_s_own_letters() {
    let neovim = |keys: &str| {
        let of = |line: &'static str| line.strip_prefix(keys)?.strip_prefix('\t');
        let said = REFUSALS.lines().find_map(of);
        said.unwrap_or_else(|| panic!("no line of the file is of {keys}"))
    };
    // A buffer no number has, one no name answers, and a number
    // that is none, which is said the same of going and of deleting.
    let mut among = among_turns();
    buffered(&mut among, &["MIRROR", "NEARBY"]);
    let lines = [
        ("b 9", ":b<Space>9<CR>"),
        ("b zebra", ":b<Space>zebra<CR>"),
        ("bd zebra", ":bd<Space>zebra<CR>"),
        ("bd 9", ":bd<Space>9<CR>"),
        ("b 0", ":b<Space>0<CR>"),
        ("bd 0", ":bd<Space>0<CR>"),
        // A count before `:b` that no buffer has, nought among
        // them, is said otherwise than the same number after it.
        ("9b", ":9b<CR>"),
        ("0b", ":0b<CR>"),
        // And so is one before `:bd`.
        ("9bd", ":9bd<CR>"),
        ("0bd", ":0bd<CR>"),
        // Nought after `:bn`, and what is no number.
        ("bn 0", ":bn<Space>0<CR>"),
        ("bn x", ":bn<Space>x<CR>"),
        ("bn 2 3", ":bn<Space>2<Space>3<CR>"),
    ];
    for (line, keys) in lines {
        runs(&mut among, line);
        said_in_normal(&among, neovim(keys));
        // And nothing after it, as his editor says nothing more.
        notes(&among, &[neovim(keys)]);
    }
    // No buffer before this one, and a count no buffer has, which
    // that key says otherwise than `:b` does.
    let mut opened = opened("printf 'one two\\ntwo one\\none end'; sleep 30");
    opened.until("end");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    for (count, keys) in [("", "<C-^>"), ("9", "9<C-^>")] {
        opened.type_in(count);
        opened.press(KeyCode::Char('^'), KeyModifiers::CONTROL);
        assert_eq!(under(&opened), neovim(keys), "{keys}");
    }
    // `#` after `:e` with no buffer before, which his editor says
    // otherwise than it says that key.
    runs(&mut opened, "e#");
    assert_eq!(under(&opened), neovim(":e#<CR>"), ":e#");
    // A mark not set, nothing sought before, and a pattern the
    // cell holds nowhere.
    for keys in ["'a", "y'a", "n"] {
        opened.type_in(keys);
        assert_eq!(under(&opened), neovim(keys), "{keys}");
    }
    opened.type_in("/zz");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(under(&opened), neovim("/zz<CR>"), "/zz");
    // A count before `:b` that a buffer has opens it, as `:b`
    // with the number after it does.
    let mut among = among_turns();
    buffered(&mut among, &["MIRROR", "NEARBY"]);
    runs(&mut among, "2b");
    assert_eq!(among.asked(), ["join MIRROR"], "what :2b asks");
    // And one before `:bd` takes that buffer off the list, as
    // `:bd` with the number after it does.
    let mut among = among_turns();
    buffered(&mut among, &["MIRROR", "NEARBY"]);
    runs(&mut among, "2bd");
    notes(&among, &["buffer 2 deleted", "its cell runs on"]);
    assert_eq!(REFUSALS.lines().count(), 31, "a line no case reads");
}

#[test]
fn normal_searches_the_cell_as_vim_does_and_says_of_it_what_vim_would() {
    let mut opened = opened("printf 'one two\\ntwo one\\none end'; sleep 30");
    opened.until("end");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let stands = |opened: &Opened| {
        let caret = opened.window.frame().caret.expect("a cursor is shown");
        (caret.column, caret.row)
    };
    let from = stands(&opened);
    // What's typed is under the line with the caret, and each
    // match of it shows as it's typed.
    opened.type_in("/tw");
    assert_eq!(at_left(&opened.rows()[7]), "CMD");
    assert_eq!(opened.rows()[8], "/tw");
    assert_eq!(stands(&opened), (3, 8), "the caret isn't after it");
    assert_eq!(lit(&opened), [(4, 0), (5, 0), (0, 1), (1, 1)]);
    // Escape gives the search up: nothing lit, the cursor back.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!((stands(&opened), lit(&opened)), (from, vec![]));
    // Return keeps it, and going round an end is said as Vim says.
    opened.type_in("/tw");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(stands(&opened), (4, 0));
    // The line's right says the place, as his editor's line says
    // it there, and the row under it what it notes.
    let round = "search hit BOTTOM, continuing at TOP";
    assert_eq!(sides(&opened.rows()[7]), ("NOR", "1 of 2"));
    assert_eq!(under(&opened), round);
    opened.type_in("n");
    assert_eq!(stands(&opened), (0, 1));
    assert_eq!(sides(&opened.rows()[7]), ("NOR", "2 of 2"));
    assert_eq!(
        opened.rows()[7].find("search hit"),
        None,
        "it went round no end"
    );
    opened.type_in("N");
    assert_eq!(stands(&opened), (4, 0));
    opened.type_in("N");
    let round = "search hit TOP, continuing at BOTTOM";
    assert_eq!(sides(&opened.rows()[7]), ("NOR", "2 of 2"));
    assert_eq!(under(&opened), round);
    // A count goes that many matches on, and says the end a step
    // of it went round.
    opened.type_in("2n");
    assert_eq!(stands(&opened), (0, 1));
    let round = "search hit BOTTOM, continuing at TOP";
    assert_eq!(sides(&opened.rows()[7]), ("NOR", "2 of 2"));
    assert_eq!(under(&opened), round, "a count");
    // What matches nothing leaves the cursor and says so.
    opened.type_in("?zz");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(stands(&opened), (0, 1));
    assert_eq!(under(&opened), "E486: Pattern not found: zz");
    // `:noh` puts the matches out until the pattern is sought again.
    opened.type_in("?tw");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(lit(&opened).len(), 4);
    opened.type_in(":noh");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(lit(&opened), vec![]);
    assert_eq!(
        opened.rows()[7].find(" of "),
        None,
        "put out, a place is said"
    );
    opened.type_in("n");
    assert_eq!(lit(&opened).len(), 4);
}

#[test]
fn a_count_before_capital_g_or_g_g_goes_to_the_line_of_that_number_in_its_column() {
    let mut opened = opened("printf 'one two\\nthree four\\nfive\\nsix seven'; sleep 30");
    opened.until("seven");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let stands = |opened: &Opened| {
        let caret = opened.window.frame().caret.expect("a cursor is shown");
        (caret.column, caret.row)
    };
    // Normal first stands a square past the cell's last letter.
    assert_eq!(stands(&opened), (9, 3));
    // The count waits with the g, neither said, and the pair
    // goes to the line of that number in the cursor's column.
    opened.type_in("2g");
    assert_eq!(under(&opened), "", "2 g was said while it waits");
    opened.type_in("g");
    assert_eq!(stands(&opened), (9, 1), "2 g g");
    // On a shorter line it's on the last letter, and a longer one
    // after gives the column back.
    opened.type_in("3G");
    assert_eq!(stands(&opened), (3, 2), "3 G");
    opened.type_in("4G");
    assert_eq!(stands(&opened), (8, 3), "4 G");
    // Past the last line it's the last the screen has, as G alone.
    opened.type_in("99G");
    assert_eq!(stands(&opened), (0, 6), "99 G");
    opened.type_in("1G");
    assert_eq!(stands(&opened), (6, 0), "1 G");
    opened.type_in("G");
    assert_eq!(stands(&opened), (0, 6), "G");
    opened.type_in("gg");
    assert_eq!(stands(&opened), (6, 0), "g g");
    // A number alone on the command line is its line too, and `$`
    // the last, as his editor's: nought is the first, and a number
    // no line has is the last. A sign and a number is that many
    // lines on or back, in the column `j` and `k` keep, and of
    // two with a comma between it is the second.
    let lines = [
        ("3", (3, 2)),
        ("4", (8, 3)),
        ("99999999999", (0, 6)),
        ("0", (6, 0)),
        ("$", (0, 6)),
        ("1", (6, 0)),
        ("+2", (3, 2)),
        ("-", (9, 1)),
        ("2,4", (8, 3)),
        ("-99", (6, 0)),
        ("1,$", (0, 6)),
    ];
    for (line, stood) in lines {
        runs(&mut opened, line);
        assert_eq!(stands(&opened), stood, ":{line}");
        assert_eq!(under(&opened), "", "what :{line} says");
    }
}

#[test]
fn star_and_hash_seek_the_word_under_the_cursor_and_say_where_none_is() {
    let mut opened = opened("printf 'one two\\ntones one\\n\\none end'; sleep 30");
    opened.until("end");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let stands = |opened: &Opened| {
        let caret = opened.window.frame().caret.expect("a cursor is shown");
        (caret.column, caret.row)
    };
    // Past the last word of its line there's none to seek, said
    // as his editor says it.
    opened.type_in("*");
    assert_eq!(under(&opened), "E348: No string under cursor");
    assert_eq!((stands(&opened), lit(&opened)), ((7, 3), vec![]));
    // On a word it's sought whole: the one in tones isn't lit.
    opened.type_in("bb*");
    assert_eq!(stands(&opened), (0, 0));
    let round = "search hit BOTTOM, continuing at TOP";
    assert_eq!(sides(&opened.rows()[7]), ("NOR", "1 of 3"));
    assert_eq!(under(&opened), round);
    assert_eq!(lit(&opened).len(), 9);
    assert!(!lit(&opened).contains(&(1, 1)), "a part of tones is lit");
    // A count goes that many on, # goes back, and n goes on as #.
    opened.type_in("2*");
    assert_eq!(stands(&opened), (0, 3));
    opened.type_in("#");
    assert_eq!(stands(&opened), (6, 1));
    assert_eq!(sides(&opened.rows()[7]), ("NOR", "2 of 3"));
    opened.type_in("n");
    assert_eq!(stands(&opened), (0, 0));
}

#[test]
fn a_word_star_or_hash_sought_is_recalled_on_the_search_line_as_his_editor_writes_it() {
    let mut opened = opened("printf 'one two\\ntones one\\n\\none end'; sleep 30");
    opened.until("end");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let stands = |opened: &Opened| {
        let caret = opened.window.frame().caret.expect("a cursor is shown");
        (caret.column, caret.row)
    };
    let recalled = |opened: &mut Opened, line: &str| {
        opened.type_in(line);
        opened.press(KeyCode::Up, KeyModifiers::NONE);
        opened.rows()[8].clone()
    };
    // Past the last word of its line nothing was sought, so
    // there is nothing to recall.
    opened.type_in("*");
    assert_eq!(recalled(&mut opened, "/"), "/");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // The word `*` sought is written with its ends marked, as
    // Neovim 0.12.6 keeps it, and sought so from the line: the
    // one in tones is passed over.
    opened.type_in("bb*");
    assert_eq!(stands(&opened), (0, 0));
    assert_eq!(recalled(&mut opened, "/"), r"/\<one\>");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!((stands(&opened), under(&opened)), ((6, 1), String::new()));
    // After g the word is kept bare, and is the newest: `#`
    // keeps as `*` does.
    opened.type_in("g#");
    assert_eq!(stands(&opened), (1, 1));
    assert_eq!(recalled(&mut opened, "?"), "?one");
    opened.press(KeyCode::Up, KeyModifiers::NONE);
    assert_eq!(opened.rows()[8], r"?\<one\>");
}

#[test]
fn what_star_sought_of_a_selection_is_recalled_on_the_search_line_and_sought_as_written() {
    let mut opened = opened("printf 'a.b axb\\na.b end'; sleep 30");
    opened.until("end");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let stands = |opened: &Opened| {
        let caret = opened.window.frame().caret.expect("a cursor is shown");
        (caret.column, caret.row)
    };
    // The last line's a.b selected: `*` goes round to the first
    // line's, and what it sought is kept as Neovim 0.12.6 writes
    // it, after its mark for letter for letter.
    opened.type_in("0v2l*");
    assert_eq!(stands(&opened), (0, 0));
    opened.type_in("/");
    opened.press(KeyCode::Up, KeyModifiers::NONE);
    assert_eq!(opened.rows()[8], r"/\Va.b");
    // Sought from the line its dot is a dot: axb is passed over.
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!((stands(&opened), under(&opened)), ((0, 1), String::new()));
    // More than one line sought nothing, so nothing newer is
    // kept.
    opened.type_in("Vk*?");
    opened.press(KeyCode::Up, KeyModifiers::NONE);
    assert_eq!(opened.rows()[8], r"?\Va.b");
}

#[test]
fn star_while_selecting_seeks_what_s_selected_and_ends_the_selection() {
    let mut opened = opened("printf 'one two\\ntones one\\n\\none end'; sleep 30");
    opened.until("end");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let stands = |opened: &Opened| {
        let caret = opened.window.frame().caret.expect("a cursor is shown");
        (caret.column, caret.row)
    };
    let ended = |opened: &Opened| {
        opened.window.modes.selects().is_none() && !opened.window.joined.selects()
    };
    // The first two letters of the last line's `one`: sought on
    // from them and round, and found in `tones` too.
    opened.type_in("bbvl*");
    assert_eq!(stands(&opened), (0, 0));
    assert!(ended(&opened), "* left the selection standing");
    let round = "search hit BOTTOM, continuing at TOP";
    assert_eq!(sides(&opened.rows()[7]), ("NOR", "1 of 4"));
    assert_eq!(under(&opened), round);
    opened.type_in("n");
    assert_eq!(stands(&opened), (1, 1));
    // `#` seeks them back, after a count that many.
    opened.type_in("vl2#");
    assert_eq!(stands(&opened), (0, 3));
    assert!(ended(&opened), "# left the selection standing");
    // More than one line isn't sought, and the line says so.
    opened.type_in("Vk*");
    assert_eq!(under(&opened), "can't search for more than one line");
    assert_eq!(stands(&opened), (0, 2));
    assert!(ended(&opened), "* over two lines left them selected");
}

#[test]
fn f_and_t_wait_for_a_letter_and_go_to_it_on_the_line_and_semicolon_goes_again() {
    let mut opened = opened("printf 'one two one\\na.b.c x'; sleep 30");
    // Not the x alone, which the line's own «next» holds.
    opened.until("c x");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let stands = |opened: &Opened| {
        let caret = opened.window.frame().caret.expect("a cursor is shown");
        (caret.column, caret.row)
    };
    opened.type_in("k0");
    assert_eq!(stands(&opened), (0, 0));
    // The key waits with its count, and neither is said.
    opened.type_in("2f");
    assert_eq!(under(&opened), "", "2 f was said while it waits");
    assert_eq!(stands(&opened), (0, 0));
    opened.type_in("o");
    assert_eq!(stands(&opened), (8, 0));
    assert_ne!(under(&opened), "2f");
    // Again the other way, and the same way past the line's last.
    opened.type_in(",");
    assert_eq!(stands(&opened), (6, 0));
    opened.type_in(";;");
    assert_eq!(stands(&opened), (8, 0));
    // Up to a letter while selecting, the selection standing, and
    // again past the one the cursor then stands beside.
    opened.type_in("0vt.");
    assert_eq!(stands(&opened), (0, 0));
    opened.type_in("jt.");
    assert_eq!(stands(&opened), (0, 1));
    opened.type_in(";");
    assert_eq!(stands(&opened), (2, 1));
    assert_eq!(opened.window.modes.selects(), Some(Span::Letters));
}

#[test]
fn percent_goes_to_a_bracket_s_other_end_and_after_a_count_that_far_down_the_lines() {
    let mut opened = opened("printf 'f(a,\\n  [b],\\n  c) x'; sleep 30");
    // Not the x alone, which the line's own «next» holds.
    opened.until("c) x");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let stands = |opened: &Opened| {
        let caret = opened.window.frame().caret.expect("a cursor is shown");
        (caret.column, caret.row)
    };
    opened.type_in("0");
    assert_eq!(stands(&opened), (0, 2));
    opened.type_in("%");
    assert_eq!(stands(&opened), (1, 0));
    opened.type_in("%");
    assert_eq!(stands(&opened), (3, 2));
    // After a count it's the key to that percent of the lines,
    // the column kept, and says nothing once it's spent.
    opened.type_in("1%");
    assert_eq!(stands(&opened), (3, 0));
    assert_ne!(under(&opened), "1");
    // While selecting it takes the selection's end.
    opened.type_in("0v%");
    assert_eq!(stands(&opened), (3, 2));
    assert_eq!(opened.window.modes.selects(), Some(Span::Letters));
}

#[test]
fn normal_scrolls_back_through_what_the_cell_said_and_g_returns_to_its_newest() {
    let script = "i=1; while [ $i -le 30 ]; do echo line $i; i=$((i+1)); done; sleep 30";
    let mut opened = opened(script);
    let (rows, _) = opened.until("line 30");
    assert_eq!(rows[5], "line 30", "the cell's newest isn't at its foot");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.press(KeyCode::Char('u'), KeyModifiers::CONTROL);
    let frame = opened.window.frame();
    assert_eq!(
        frame.row_text(5),
        "line 27",
        "half a screen back is 3 of 7 rows"
    );
    assert!(
        frame.row_text(7).contains("3 lines back"),
        "the line doesn't say how far back: {:?}",
        frame.row_text(7)
    );
    opened.press(KeyCode::Char('e'), KeyModifiers::CONTROL);
    assert_eq!(
        opened.window.frame().row_text(5),
        "line 28",
        "Ctrl+E goes on a line"
    );
    opened.press(KeyCode::Char('g'), KeyModifiers::NONE);
    opened.press(KeyCode::Char('g'), KeyModifiers::NONE);
    assert_eq!(opened.window.frame().row_text(0), "line 1", "gg is the top");
    opened.press(KeyCode::Char('G'), KeyModifiers::SHIFT);
    assert_eq!(
        opened.window.frame().row_text(5),
        "line 30",
        "G is the newest"
    );
}

#[test]
fn g_v_selects_again_what_was_last_selected_on_the_cell_or_the_line_says_why_not() {
    let mut opened = opened("printf 'one two\\nthree four\\nfive'; sleep 30");
    opened.until("five");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("gv");
    assert_eq!(under(&opened), "nothing selected here yet");
    assert_eq!(lit(&opened), vec![], "it lit something all the same");
    // One by letters that Escape ended, from wherever he's gone.
    opened.type_in("2k0vej");
    let was = lit(&opened);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("jgv");
    assert_eq!(sides(&opened.rows()[7]), ("VIS", "2 lines"));
    assert_eq!(lit(&opened), was);
    // The keys move the end the cursor was at.
    opened.type_in("k");
    assert_eq!(sides(&opened.rows()[7]), ("VIS", "3 characters"));
    // One by lines that y ended is by lines again, over what the
    // copy left lit.
    opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
    opened.type_in("jygv");
    assert_eq!(sides(&opened.rows()[7]), ("V-L", "2 lines"));
    assert_eq!(lit(&opened).len(), 8 + 11);
    // And Escape ends it as it ends any.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(at_left(&opened.rows()[7]), "NOR");
    assert_eq!(lit(&opened), vec![], "ended, it's lit still");
}

#[test]
fn y_and_a_mark_s_key_copies_up_to_the_mark_and_says_why_where_there_s_none() {
    let mut opened = opened("printf 'one two\\nthree four\\nfive'; sleep 30");
    opened.until("five");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let wrote = |opened: &Opened, before: usize| {
        String::from_utf8_lossy(&opened.window.aside[before..]).into_owned()
    };
    let stands = |opened: &Opened| {
        let caret = opened.window.frame().caret.expect("a cursor is shown");
        (caret.column, caret.row)
    };
    // With no such place nothing is copied and why is said.
    let before = opened.window.aside.len();
    opened.type_in("y'a");
    assert_eq!(under(&opened), "E20: Mark not set");
    opened.type_in("y``");
    assert_eq!(under(&opened), "no jump made here yet");
    let nothing = wrote(&opened, before);
    assert!(!nothing.contains("\u{1b}]52;"), "copied: {nothing:?}");
    // The keys from the second line's second letter, with the
    // last line's third marked, and what the clipboard is handed
    // after them in OSC 52: "hree four", a line's end and "fi"
    // by a backtick, the last two lines whole by a quote, and
    // from the first line to where `gg` jumped from the first
    // two. Before the mark the cursor stays where it is.
    opened.type_in("0llmak0l");
    let copies = [
        ("y`a", "aHJlZSBmb3VyCmZp", (1, 1)),
        ("y'a", "dGhyZWUgZm91cgpmaXZlCg==", (1, 1)),
        ("ggy''", "b25lIHR3bwp0aHJlZSBmb3VyCg==", (1, 0)),
    ];
    for (keys, copied, rests) in copies {
        let before = opened.window.aside.len();
        opened.type_in(keys);
        let wrote = wrote(&opened, before);
        let asked = format!("\u{1b}]52;c;{copied}\u{1b}\\");
        assert!(wrote.contains(&asked), "{keys} wrote {wrote:?}");
        assert_eq!(stands(&opened), rests, "after {keys}");
        assert!(!lit(&opened).is_empty(), "{keys} lit nothing");
        assert_eq!(sides(&opened.rows()[7]).0, "NOR", "the mode after {keys}");
    }
    // Up to the square he stands on there's nothing, which is said.
    let before = opened.window.aside.len();
    opened.type_in("mby`b");
    let nothing = wrote(&opened, before);
    assert!(!nothing.contains("\u{1b}]52;"), "copied: {nothing:?}");
    assert_eq!(under(&opened), "nothing there to yank");
}

#[test]
fn y_before_h_copies_the_lines_from_a_row_of_the_view_to_the_cursor_s() {
    let mut opened = opened("printf 'one two\\nthree four\\nfive'; sleep 30");
    opened.until("five");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // The keys, what the clipboard is handed after them in OSC 52
    // and where the cursor rests: from the second line's second
    // letter the first two lines, whole, and the cursor a line up;
    // from the third line to the view's second row the last two.
    let copies = [
        ("gg0jlyH", "b25lIHR3bwp0aHJlZSBmb3VyCg==", (1, 0)),
        ("gg0jjy2H", "dGhyZWUgZm91cgpmaXZlCg==", (0, 1)),
    ];
    for (keys, copied, rests) in copies {
        let before = opened.window.aside.len();
        opened.type_in(keys);
        let wrote = String::from_utf8_lossy(&opened.window.aside[before..]).into_owned();
        let asked = format!("\u{1b}]52;c;{copied}\u{1b}\\");
        assert!(wrote.contains(&asked), "{keys} wrote {wrote:?}");
        let caret = opened.window.frame().caret.expect("a cursor is shown");
        assert_eq!((caret.column, caret.row), rests, "after {keys}");
        assert!(!lit(&opened).is_empty(), "{keys} lit nothing");
    }
}

/// The row the cursor is on, by the line a V lights.
fn lit_row(opened: &mut Opened) -> Option<u16> {
    opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
    let row = lit(opened).first().map(|(_, row)| *row);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    row
}

#[test]
fn m_and_a_letter_names_the_cursor_s_place_and_a_quote_and_the_letter_goes_back_to_it() {
    let mut opened = opened("printf 'one two\\nthree four\\nfive'; sleep 30");
    opened.until("five");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("'a");
    assert_eq!(under(&opened), "E20: Mark not set");
    opened.type_in("makk");
    assert_eq!(lit_row(&mut opened), Some(0));
    opened.type_in("'a");
    assert_eq!(lit_row(&mut opened), Some(2));
    // Going to it was a jump, from the first line.
    opened.type_in("``");
    assert_eq!(lit_row(&mut opened), Some(0));
    // And with a mark's key after it, m keeps where he is as one.
    opened.type_in("jm'k''");
    assert_eq!(lit_row(&mut opened), Some(1));
}

#[test]
fn the_keys_through_the_places_jumped_from_go_there_or_the_line_says_why_not() {
    let mut opened = opened("printf 'one two\\nthree four\\nfive'; sleep 30");
    opened.until("five");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("''");
    assert_eq!(under(&opened), "no jump made here yet");
    let said = opened.window.modes.note.as_deref().map(<[String]>::len);
    assert_eq!(said, Some(1), "one line of why");
    opened.press(KeyCode::Char('o'), KeyModifiers::CONTROL);
    assert_eq!(under(&opened), "no older place jumped from");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    assert_eq!(under(&opened), "no newer place jumped from");
    // The keys given to the cell take the view to its newest,
    // which is no jump of his.
    opened.type_in("kki");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("``");
    assert_eq!(under(&opened), "no jump made here yet");
    // To the first line is one, and back from it another.
    opened.type_in("gg");
    assert_eq!(lit_row(&mut opened), Some(0));
    opened.type_in("''");
    assert_eq!(lit_row(&mut opened), Some(2));
    opened.press(KeyCode::Char('o'), KeyModifiers::CONTROL);
    assert_eq!(lit_row(&mut opened), Some(0));
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    assert_eq!(lit_row(&mut opened), Some(2));
    // A selection's end goes where the cursor does.
    opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
    opened.press(KeyCode::Char('o'), KeyModifiers::CONTROL);
    assert_eq!(sides(&opened.rows()[7]), ("V-L", "3 lines"));
}
