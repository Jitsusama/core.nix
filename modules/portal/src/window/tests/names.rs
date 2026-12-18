//! A cell's name over its screen, the terminal's title, and what the journal keeps.

use super::*;

/// A window on the gate that has just come to show the rooms, by
/// `:e`, with when it heard them joined.
fn come_to_the_rooms(size: (u16, u16)) -> (Opened, Instant) {
    let mut opened = opened_in("echo ready; sleep 30", size);
    opened.until("ready");
    node_says(&mut opened, &all_turned(10));
    assert_eq!(
        opened.window.counts_on(),
        None,
        "a name stands with no cell come to"
    );
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "e ROOMS1");
    assert_eq!(opened.asked(), ["join ROOMS1"]);
    let heard = Instant::now();
    opened.hears_joined("ROOMS1", "echo at ROOMS1; sleep 30");
    (opened, heard)
}

/// The rows of the window drawn as the name over a cell is, where
/// no theme colours it: with the square's own colours swapped.
fn rows_named(opened: &Opened) -> Vec<u16> {
    let frame = opened.window.frame();
    let swapped = |row: u16| frame.get(0, row).style.looks.has(Looks::INVERSE);
    (0..frame.rows).filter(|row| swapped(*row)).collect()
}

#[test]
fn another_cell_s_name_stands_large_over_its_screen_a_moment_whatever_is_typed() {
    let (mut opened, heard) = come_to_the_rooms((60, 15));
    // Thirteen rows are the cell's: a band of four in their
    // middle, the name's letters set apart in it and centred, and
    // the address beneath, which a name alone doesn't tell him.
    let named = "R o o m s   L i n k   t o   R o o m s";
    let rows = opened.rows();
    assert_eq!(rows[5], format!("{}{named}", " ".repeat(11)));
    assert_eq!(rows[6], format!("{}ROOMS1", " ".repeat(27)));
    assert_eq!(rows_named(&opened), [4, 5, 6, 7]);
    let frame = opened.window.frame();
    let bold = |column, row| frame.get(column, row).style.looks.has(Looks::BOLD);
    assert!(bold(11, 5), "the name isn't bold");
    assert!(!bold(27, 6), "the address is as large as the name");
    // It stands a moment from when the cell was shown.
    let until = opened.window.wakes().expect("it's to be woken");
    let moment = Duration::from_millis(1500);
    assert!(until >= heard + moment, "it comes down too soon");
    assert!(until <= Instant::now() + moment, "it stands too long");
    // What else the window is to be woken for comes when it's due,
    // whichever of the two is the sooner.
    opened.type_in(" ");
    let verbs = opened.window.modes.wakes().expect("the leader waits");
    opened.window.names_the_cell(verbs);
    assert_eq!(opened.window.wakes(), Some(verbs), "the name is waited for");
    let before = verbs.checked_sub(moment * 2).expect("a time");
    opened.window.names_the_cell(before);
    let sooner = Some(before + moment);
    assert_eq!(opened.window.wakes(), sooner, "the verbs are waited for");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.window.named = Some(until);
    // No key puts it out, the keys he types then being the ones
    // it's there for, nor does a time short of its own.
    opened.type_in("j");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    let short = until.checked_sub(Duration::from_millis(1)).expect("a time");
    opened.window.hear(Told::Woke(short)).expect("it hears");
    assert_eq!(
        opened.rows()[5].trim(),
        named,
        "a key or a wake took it down"
    );
    // Its time takes it down, and the window asks to be woken no more.
    opened.window.hear(Told::Woke(until)).expect("it hears");
    assert_eq!(rows_named(&opened), [0u16; 0], "it stands past its moment");
    assert_eq!(opened.window.counts_on(), None, "woken for it still");
    // The moment is a second and a half, from when it's named.
    let at = Instant::now();
    opened.window.names_the_cell(at);
    assert_eq!(opened.window.wakes(), Some(at + moment));
    opened.until("at ROOMS1");
}

#[test]
fn a_window_told_nothing_more_takes_the_name_down_itself_once_its_moment_is_over() {
    let (mut opened, heard) = come_to_the_rooms((60, 15));
    let mut frames = Frames::first(&mut opened.window).expect("it draws");
    let started = Timed::start();
    while !rows_named(&opened).is_empty() {
        assert!(
            started.within(PATIENCE),
            "the name stood until something else was heard: it {}",
            started.said(PATIENCE)
        );
        assert_eq!(turns(&mut frames, &mut opened), None);
    }
    assert!(frames.owed, "it came down in no frame the window owes");
    let stood = heard.elapsed();
    assert!(stood >= Duration::from_millis(1500), "it stood {stood:?}");
}

#[test]
fn a_window_he_comes_back_to_names_its_cell_again_for_its_moment() {
    let (mut opened, _) = come_to_the_rooms((60, 15));
    let until = opened.window.wakes().expect("it's to be woken");
    opened.window.hear(Told::Woke(until)).expect("it hears");
    assert_eq!(rows_named(&opened), [0u16; 0], "it stands past its moment");
    // Leaving the window names nothing: he isn't there to read it.
    let left = Told::Terminal(Event::FocusLost, Instant::now());
    opened.window.hear(left).expect("it hears");
    assert_eq!(rows_named(&opened), [0u16; 0], "it's named as he leaves");
    let counted = opened.window.counts_on();
    assert_eq!(counted, None, "a window left counts on a name");
    // Coming back names the cell as coming to it did, from when
    // the window heard he was back and for the same moment.
    let back = Instant::now();
    let came = Told::Terminal(Event::FocusGained, back);
    opened.window.hear(came).expect("it hears");
    let named = "R o o m s   L i n k   t o   R o o m s";
    assert_eq!(opened.rows()[5].trim(), named);
    assert_eq!(opened.rows()[6].trim(), "ROOMS1");
    assert_eq!(rows_named(&opened), [4, 5, 6, 7]);
    let over = back + Duration::from_millis(1500);
    assert_eq!(opened.window.wakes(), Some(over));
    opened.window.hear(Told::Woke(over)).expect("it hears");
    assert_eq!(rows_named(&opened), [0u16; 0], "it stands past its moment");
    // Under the finder it isn't drawn, as no name is, and stands
    // where the finder is put away within its moment.
    opened.finds();
    let again = Told::Terminal(Event::FocusGained, Instant::now());
    opened.window.hear(again).expect("it hears");
    assert_eq!(rows_named(&opened), [0u16; 0], "it shows beside the finder");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("ZZ");
    assert_eq!(rows_named(&opened), [4, 5, 6, 7]);
}

#[test]
fn a_window_names_the_cell_it_opens_on_and_no_cell_under_its_finder() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    // Held with nobody to tell it anything, it draws and is done.
    let (_, nobody) = mpsc::channel();
    let ended = Frames::held(&mut opened.window, &nobody, &mut String::new());
    assert_eq!(ended.expect("it draws"), Ended::Left);
    let rows = opened.rows();
    assert_eq!(rows[5].trim(), "G a t e   o n   a   R o o m");
    assert_eq!(rows[6].trim(), "GATE01");
    assert_eq!(rows_named(&opened), [4, 5, 6, 7]);
    // The finder's list names each cell, and the keys are its own.
    opened.finds();
    assert_eq!(rows_named(&opened), [0u16; 0], "it shows beside the finder");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(rows_named(&opened), [0u16; 0], "it shows beside the list");
    opened.type_in(":");
    let under = rows_named(&opened);
    assert_eq!(
        under, [0u16; 0],
        "it shows beside a list a command line is over"
    );
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // Put away within the name's moment, it leaves the name standing.
    opened.type_in("ZZ");
    assert_eq!(rows_named(&opened), [4, 5, 6, 7]);
    // The leader's verbs float over the same rows once they're named.
    opened.type_in(" ");
    assert_eq!(rows_named(&opened), [4, 5, 6, 7]);
    let verbs = opened.window.modes.wakes().expect("the leader waits");
    opened.window.hear(Told::Woke(verbs)).expect("it hears");
    assert!(opened.window.modes.lists(), "the verbs aren't named");
    assert_eq!(rows_named(&opened), [0u16; 0], "it shows beside the verbs");
}

#[test]
fn a_name_too_long_to_set_apart_is_said_plain_and_a_short_window_says_what_fits() {
    // Twenty-six squares hold the name whole, not set apart.
    let (mut opened, _) = come_to_the_rooms((30, 15));
    assert_eq!(
        opened.rows()[5],
        format!("{}Rooms Link to Rooms", " ".repeat(5))
    );
    let mut sized = |columns: u16, rows: u16| {
        let resized = Told::Terminal(Event::Resize(columns, rows), Instant::now());
        opened.window.hear(resized).expect("it hears");
        (opened.rows(), rows_named(&opened))
    };
    // Set apart it is thirty-seven squares, which takes forty-one
    // with the two left clear at each side.
    let (rows, _) = sized(41, 15);
    assert_eq!(rows[5], "  R o o m s   L i n k   t o   R o o m s");
    let (rows, _) = sized(40, 15);
    assert_eq!(rows[5].trim(), "Rooms Link to Rooms");
    // Fewer than it takes whole hold it cut, as a name is cut anywhere.
    let (rows, named) = sized(20, 15);
    let cut = terminal_kit::layout::cut("Rooms Link to Rooms", 16);
    assert_eq!(rows[5].trim(), cut, "it isn't cut to the window less four");
    assert!(cut.ends_with('\u{2026}'), "sixteen squares held it whole");
    assert_eq!(named, [4, 5, 6, 7]);
    // A screen of fewer than four rows has the name on its first
    // and the address beneath, and a screen of one row the name.
    let (rows, named) = sized(30, 5);
    assert_eq!(
        rows[..2],
        ["     Rooms Link to Rooms", "            ROOMS1"]
    );
    assert_eq!(named, [0, 1, 2]);
    let (rows, named) = sized(30, 3);
    assert_eq!(rows[0], "     Rooms Link to Rooms");
    assert_eq!(named, [0]);
    // A window with no row over the line's two is the cell's own,
    // with none for a name.
    let (rows, named) = sized(30, 2);
    assert_eq!((rows.len(), named), (2, vec![]), "a row was found for it");
}

#[test]
fn the_name_over_a_cell_is_drawn_in_the_theme_s_accent_where_it_has_one() {
    let (mut opened, _) = come_to_the_rooms((60, 15));
    let (accent, on_accent) = (Color::Rgb { r: 1, g: 2, b: 3 }, Color::Black);
    opened.window.theme = Theme::of(&[("accent", accent), ("on_accent", on_accent)], &[]);
    let frame = opened.window.frame();
    for (column, row) in [(0, 4), (11, 5), (27, 6), (59, 7)] {
        let style = frame.get(column, row).style;
        assert_eq!(
            (style.ink, style.ground),
            (on_accent, accent),
            "{column} {row}"
        );
    }
    let beside = frame.get(0, 3).style;
    assert_eq!(beside.ground, Color::Reset, "the band is a row too tall");
}

#[test]
fn a_selection_the_cell_draws_over_ends_and_the_line_says_why() {
    let script = "printf 'one two\\nthree'; read -r go; printf '\\033[2J\\033[Hnew'; sleep 30";
    let mut opened = opened(script);
    opened.until("three");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
    assert_eq!(sides(&opened.rows()[7]), ("V-L", "1 line"));
    opened.window.joined.write(b"\n".to_vec());
    // The screen shows what the cell drew a moment before the
    // window hears that it did, so the line's word is waited for.
    opened.until("changed under");
    // He's still shown the lines he was selecting on, which the
    // cell's clearing put above what it shows now.
    assert_eq!(opened.rows()[..2], ["one two", "three"]);
    let line = opened.rows().swap_remove(7);
    assert_eq!(
        at_left(&line),
        "NOR 2 lines back",
        "it's named selecting still"
    );
    let changed = "the screen changed under what was selected";
    assert_eq!(under(&opened), changed);
    assert_eq!(lit(&opened), vec![]);
    // A key on its way to the selection as it went types nothing.
    opened.press(KeyCode::Char('o'), KeyModifiers::NONE);
    assert!(in_normal(&opened), "o for a selection gone took the keys");
    let spent = format!("o once more \u{b7} {changed}");
    assert_eq!(under(&opened), spent, "o wasn't named beside why it went");
    // A window made narrower takes one too, with the same word.
    opened.type_in("k0v");
    assert_eq!(lit(&opened), [(0, 0)]);
    let narrower = Event::Resize(50, 9);
    opened
        .window
        .hear(Told::Terminal(narrower, Instant::now()))
        .expect("it hears");
    assert!(in_normal(&opened), "it's named selecting still");
    assert_eq!(under(&opened), changed);
    assert!(!opened.window.joined.selects(), "the screen holds it still");
}

#[test]
fn a_panic_on_the_window_s_own_thread_is_said_and_doesn_t_end_the_process() {
    // What a panic says to this process's other tests is put back
    // once this one has looked, since the window's own is left set
    // by a thread that panicked.
    let before = panic::take_hook();
    // What stands in for the hook that says a panic notes that it
    // was asked to, so the window's is seen to hand it on.
    let spoken = Arc::new(AtomicBool::new(false));
    let speaks = Arc::clone(&spoken);
    panic::set_hook(Box::new(move |_| speaks.store(true, Ordering::SeqCst)));
    let (tell, told) = mpsc::channel();
    let broke = panic::catch_unwind(|| {
        let _hooked = Hooked::set(tell);
        panic!("the window's thread broke, as this test means it to");
    });
    let said = told.try_recv();
    panic::set_hook(before);
    assert!(
        broke.is_err(),
        "the panic never reached the one waiting on the window"
    );
    assert!(
        spoken.load(Ordering::SeqCst),
        "what broke was never said: the hook before the window's wasn't asked"
    );
    assert!(
        matches!(said, Ok(Told::Broke)),
        "the window wasn't told a thread broke"
    );
}

#[test]
fn a_line_wrapped_past_three_rows_is_read_in_parts_and_a_wide_letter_once() {
    // Two hundred letters fill three of the window's rows of sixty
    // and twenty squares of a fourth; the letters after them are
    // each two squares wide.
    let long = "z".repeat(200);
    let script = format!("echo {long}; echo '\u{65e5}\u{672c}\u{8a9e} ok'; sleep 30");
    let mut opened = opened(&script);
    opened.until("ok");
    assert_eq!(
        opened.window.last_said(),
        format!(
            "{}; {}; \u{65e5}\u{672c}\u{8a9e} ok",
            &long[..180],
            &long[180..]
        ),
        "a line had no end, or a wide letter was read twice"
    );
}

#[test]
fn a_join_s_last_words_are_its_newest_three_lines_with_a_wrapped_one_whole() {
    // Thirty lines, then one that fills the window's sixty columns
    // to the last and ends there, one too long for them that wraps
    // at a space, and one more.
    let full = "x".repeat(60);
    let long = format!("{} stopped answering", "y".repeat(59));
    let script = format!(
        "i=1; while [ $i -le 30 ]; do echo line $i; i=$((i+1)); done; \
         echo {full}; echo '{long}'; echo last; sleep 30"
    );
    let mut opened = opened(&script);
    opened.until("last");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.press(KeyCode::Char('g'), KeyModifiers::NONE);
    opened.press(KeyCode::Char('g'), KeyModifiers::NONE);
    assert_eq!(
        opened.window.frame().row_text(0),
        "line 1",
        "the window isn't scrolled back"
    );
    assert_eq!(
        opened.window.last_said(),
        format!("{full}; {long}; last"),
        "not the newest three lines, each whole and none run into the next"
    );
}

#[test]
fn a_cell_s_title_reaches_the_window_s_terminal() {
    let mut opened = opened("printf '\\033]0;its title\\007'; sleep 30");
    // With no mark for the portal in the theme, the words alone,
    // and no space before them.
    opened.until_written("\u{1b}]0;its title\u{7}");
}

#[test]
fn a_title_opens_with_the_theme_s_mark_for_the_portal_and_a_space() {
    // A mark of the test's own, so none is spelt here that the
    // theme might change: the house.
    let script = "printf '\\033]0;its title\\007'; read -r go; printf '\\033]0;\\007'; sleep 30";
    let mut opened = opened(script);
    opened.window.theme = Theme::of(&[], &[("portal", "\u{2302}")]);
    // Before the cell's program says a title through the join, the
    // one the node holds for it, pi's letter and its folder kept.
    opened.window.title_by_the_cell().expect("it's written");
    opened.until_written("\u{1b}]0;\u{2302} π - Gate on a Room - core.nix\u{7}");
    opened.until_written("\u{1b}]0;\u{2302} its title\u{7}");
    // A title of no words is the mark alone, with no space after.
    opened.gives();
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    opened.until_written("\u{1b}]0;\u{2302}\u{7}");
    // A cell the node holds no title for is titled by its name.
    opened.window.held.took(&json!({"records": [
        {"key": "cell:GATE01", "kind": "cell", "type": "session", "name": "GATE01",
            "title": "", "id": "s1", "standing": "moving"},
    ]}));
    opened.window.title_by_the_cell().expect("it's written");
    opened.until_written("\u{1b}]0;\u{2302} Gate on a Room\u{7}");
}

#[test]
fn a_held_title_put_back_can_t_end_the_title_early() {
    // The cell keeps the title it found, sets its own, and puts
    // back what it found, which was none: the title the node holds
    // for the cell stands in.
    let script = "read -r go; printf '\\033[22;0t\\033]0;its own\\007\\033[23;0t'; \
        printf '\\033]0;done\\007'; sleep 30";
    let mut opened = opened(script);
    let more = "π - Gate\u{7}\u{1b}]52;c;bm8=\u{7} on a Room - core.nix";
    opened.window.held.took(&json!({"records": [
        {"key": "cell:GATE01", "kind": "cell", "type": "session", "name": "GATE01",
            "title": more, "id": "s1", "standing": "moving"},
    ]}));
    opened.gives();
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    // The whole sequence, so neither the cell's name in its place
    // nor an escape let through with the bell dropped would pass.
    opened.until_written("\u{1b}]0;π - Gate]52;c;bm8= on a Room - core.nix\u{7}");
    opened.until_written("done");
}

#[test]
fn a_mark_the_theme_s_file_spells_with_more_in_it_can_t_end_the_title_early() {
    let mut opened = opened("sleep 30");
    let more = "\u{2302}\u{7}\u{1b}]52;c;bm8=\u{7}";
    opened.window.theme = Theme::of(&[], &[("portal", more)]);
    opened.window.title_by_the_cell().expect("it's written");
    opened.until_written("\u{1b}]0;\u{2302}]52;c;bm8= π - Gate on a Room - core.nix\u{7}");
}

#[test]
fn what_a_cell_copies_reaches_the_clipboard_and_nothing_is_read_out_of_it() {
    // It copies "hello", asks what the clipboard holds, and says
    // whatever it was answered.
    let script = "printf '\\033]52;c;aGVsbG8=\\007\\033]52;c;?\\007'; \
        read -r -t 1 answer; printf 'heard[%s]' \"$answer\"; sleep 30";
    let mut opened = opened(script);
    let written = opened.until_written("aGVsbG8=");
    assert!(
        written.contains("52;c;aGVsbG8="),
        "what it copied didn't go to the clipboard: {written:?}"
    );
    let (rows, _) = opened.until("heard[");
    assert_eq!(rows[0], "heard[]", "the clipboard was read out to the cell");
}

#[test]
fn each_note_its_line_shows_him_is_in_the_journal_once_its_frame_is_drawn() {
    let (heard, journal, folder) = journal::tests::listening("window");
    let mut opened = among_turns();
    opened.window.journal = journal;
    opened.window.journal.opened(&opened.window.cell);
    let began = journal::tests::next(&heard).expect("the opening");
    assert!(
        began.starts_with("MESSAGE=opened on GATE01 (Gate on a Room)\n"),
        "the window's opening was said as {began:?}"
    );
    // A frame that says nothing new of the line tells the journal
    // nothing.
    opened.window.draw().expect("it draws");
    assert_eq!(journal::tests::next(&heard), None, "a frame with no note");
    // A command that is none says so on the line, and those words
    // are the journal's once the frame that shows them is drawn,
    // however many frames show them after.
    runs(&mut opened, "nonesuch");
    let unknown = "E492: Not an editor command: nonesuch";
    notes(&opened, &[unknown]);
    assert_eq!(
        journal::tests::next(&heard),
        None,
        "said before it was shown"
    );
    opened.window.draw().expect("it draws");
    opened.window.draw().expect("it draws");
    let said = journal::tests::next(&heard).expect("the note");
    assert!(
        said.ends_with(&format!("\nPORTAL_SAID={unknown}\n")),
        "the line's note was said as {said:?}"
    );
    assert_eq!(journal::tests::next(&heard), None, "a note said twice");
    // That note came at Return on a line he typed, which is his
    // words and named by no key. One a key of the window's own
    // drew is said with the key: his editor's words for a change
    // that can't be made name none.
    assert!(!said.contains("PORTAL_KEY"), "a typed line's key: {said:?}");
    opened.type_in("x");
    // What the window hears before its next frame that leaves the
    // note as it stands leaves the note its key.
    let took = opened.window.hear(Told::Took(Ok(()))).expect("it hears");
    assert_eq!(took, None, "a frame taken ended the window");
    opened.window.draw().expect("it draws");
    let unchanged = "E21: Cannot make changes, 'modifiable' is off";
    let said = journal::tests::next(&heard).expect("the note");
    let keyed =
        format!("MESSAGE=over GATE01 (Gate on a Room) at the key x the line said: {unchanged}\n");
    assert!(
        said.starts_with(&keyed),
        "the key's note was said as {said:?}"
    );
    assert!(
        said.ends_with("\nPORTAL_KEY=x\n"),
        "its key was said as {said:?}"
    );
    // A key that goes to the cell is his words there, and the
    // note it clears is no news: the journal says the keys are
    // the cell's now, and names none of them.
    opened.type_in("i");
    opened.type_in("s");
    opened.window.draw().expect("it draws");
    let typed = journal::tests::next(&heard).expect("whose the keys are");
    assert!(
        typed.ends_with("\nPORTAL_TYPES_TO=the cell\nPORTAL_BY=a key\nPORTAL_HIS=yes\n"),
        "a key typed to the cell was said as {typed:?}"
    );
    assert_eq!(
        journal::tests::next(&heard),
        None,
        "a key typed to the cell"
    );
    journal::tests::gone(&folder);
}

#[test]
fn a_line_he_ran_is_at_up_in_the_realm_s_next_window_and_its_file_failing_is_journalled() {
    let (opens, state) = keeping("history", "echo ready; sleep 30", Came::Named);
    let mut opened = window_on(opens, (60, 14));
    runs(&mut opened, "nonesuch");
    opened.type_in("/ready");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    drop(opened);
    let next = Opens {
        last: state.last("home"),
        ..opens_on("echo ready; sleep 30", Came::Named)
    };
    let mut opened = window_on(next, (60, 14));
    opened.type_in(":");
    opened.press(KeyCode::Up, KeyModifiers::NONE);
    let ran = Mode::Command("nonesuch".to_owned());
    assert_eq!(opened.window.modes.mode, ran, "the last window's line");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // What it sought is at Up on the search line, and no line.
    opened.type_in("?");
    opened.press(KeyCode::Up, KeyModifiers::NONE);
    let (typed, back) = ("ready".to_owned(), true);
    let sought = Mode::Search { typed, back };
    assert_eq!(opened.window.modes.mode, sought, "what it sought");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // The file gone, and a link in its place into a folder that
    // isn't there: the next line he runs can't be written, which
    // no line tells him and the journal is told once.
    let (heard, journal, folder) = journal::tests::listening("history");
    opened.window.journal = journal;
    let file = state.0.join("portal/history/home");
    std::fs::remove_file(&file).expect("the file kept");
    std::os::unix::fs::symlink(state.0.join("no folder/home"), &file).expect("a link");
    let mut said = Vec::new();
    for line in ["nonesuch", "nor this"] {
        runs(&mut opened, line);
        opened.window.draw().expect("it draws");
        said.extend(std::iter::from_fn(|| journal::tests::next(&heard)));
    }
    let of_the_file = |entry: &&String| entry.contains("the command line's history at ");
    let failed: Vec<_> = said.iter().filter(of_the_file).collect();
    let [failed] = failed.as_slice() else {
        panic!("the file's failing wasn't said once: {said:?}");
    };
    assert!(
        failed.contains("/portal/history/home wasn't written: "),
        "{failed:?} doesn't say what failed"
    );
    let words = "Something the ostiole keeps couldn't be read or written";
    let weighed = "\nPRIORITY=3\nSYSLOG_IDENTIFIER=portal\n";
    let pain = format!("OWN_PAIN=failed\nOWN_PAIN_WORDS={words}\n");
    assert!(
        failed.ends_with(&format!("{weighed}{pain}")),
        "{failed:?} isn't weighed as a failure and said as a pain"
    );
    journal::tests::gone(&folder);
}
