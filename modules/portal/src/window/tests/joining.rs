//! A cell joined in another's place, the keys read as it opens, and its notes.

use super::*;

#[test]
fn lines_he_reads_back_are_still_shown_once_the_cell_has_drawn_all_its_talk_again() {
    // A session draws all its talk again when a line above what
    // it shows has changed, clearing what scrolled off first.
    let mut opened = opened_in(
        "stty -echo; all=$(seq 60); echo \"$all\"; echo ready; read -r go; \
         printf '\\033[2J\\033[H\\033[3J%s\\nagain\\n' \"$all\"; sleep 30",
        (60, 15),
    );
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.press(KeyCode::Char('u'), KeyModifiers::CONTROL);
    opened.press(KeyCode::Char('u'), KeyModifiers::CONTROL);
    let was = opened.rows();
    assert_eq!(opened.window.joined.back(), 12, "how far back {was:?}");
    opened.told_until("again");
    // The line under them still says how far back they are.
    assert_eq!(at_left(&was[13]), "NOR 12 lines back", "the line: {was:?}");
    assert_eq!(opened.rows(), was);
}

#[test]
fn lines_he_reads_on_the_cell_s_newest_stay_shown_while_it_goes_on_and_the_line_says_so() {
    let mut opened = opened_in(
        "stty -echo; seq 30; echo ready; read -r go; seq 31 40; echo done; sleep 30",
        (60, 15),
    );
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("kk");
    let was = opened.rows();
    assert_eq!(
        at_left(&was[13]),
        "NOR",
        "the view isn't on the newest: {was:?}"
    );
    opened.told_until("done");
    let now = opened.rows();
    // The view went on the two lines that put his margin under
    // the 30 he's on, as his editor's window does, and no more.
    assert_eq!(now[..10], was[2..12], "the lines he was reading are gone");
    // The rows under them have what the cell wrote there.
    assert_eq!(was[12], "");
    assert_eq!(now[10..13], ["31", "32", "33"]);
    assert_eq!(at_left(&now[13]), "NOR 9 lines back");
    // And G is the cell's newest.
    opened.press(KeyCode::Char('G'), KeyModifiers::SHIFT);
    let now = opened.rows();
    assert_eq!((now[11].as_str(), at_left(&now[13])), ("done", "NOR"));
}

#[test]
fn a_search_typed_while_the_cell_goes_on_leaves_the_lines_he_reads_where_they_are() {
    let mut opened = opened_in(
        "stty -echo; seq 30; echo ready; read -r go; seq 31 40; echo done; sleep 30",
        (60, 15),
    );
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("kk/");
    let was = opened.rows();
    assert_eq!((was[10].as_str(), was[14].as_str()), ("30", "/"));
    assert_eq!(at_left(&was[13]), "CMD");
    opened.told_until("done");
    // The next 3 after the 30 he was on is the 31 the cell wrote
    // under what's shown, and not one sought from its newest: the
    // view goes after it only as far as keeps his margin under it.
    opened.type_in("3");
    let now = opened.rows();
    assert_eq!(now[..8], was[4..12], "the view went elsewhere");
    assert_eq!((now[8].as_str(), now[14].as_str()), ("31", "/3"));
    // Given up, he's on the 30 still, the lines where they were.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let now = opened.rows();
    assert_eq!(now[..12], was[..12], "given up, the lines moved");
    assert_eq!(at_left(&now[13]), "NOR 11 lines back");
    let caret = opened.window.frame().caret.expect("a cursor is shown");
    assert_eq!((caret.column, caret.row), (0, 10));
}

// Linux alone lists a process where this looks for the join left.
#[cfg(target_os = "linux")]
#[test]
fn the_cell_chosen_is_joined_in_this_one_s_place_and_the_join_left_is_heard_no_more() {
    let mut opened = opened_in("echo ready $$; exec sleep 30", (60, 15));
    let (rows, _) = opened.until("ready");
    let left = rows[0].trim_start_matches("ready ").to_owned();
    assert!(
        left.parse::<u32>().is_ok() && !crate::cell::gone(&left),
        "the join didn't say its process: {left:?}"
    );
    opened.finds();
    opened.type_in("mirror");
    let chose = Instant::now();
    opened.returns(chose);
    said_in_normal(&opened, "opening The Mirror Builds");
    assert_eq!(
        opened.asked().last().map(String::as_str),
        Some("join MIRROR")
    );
    // The node's answer, as the thread that asks one would say it:
    // of the cell as it stood when it was asked for.
    let joined = joins(
        &opened,
        "MIRROR",
        "echo the mirror; read -r word; echo got [$word]; sleep 30",
    );
    // A key let go, and the window's focus, are no key pressed; and
    // what the node says of another cell is of nothing asked.
    let let_go = KeyEvent::new_with_kind(
        KeyCode::Char('f'),
        KeyModifiers::NONE,
        crossterm::event::KeyEventKind::Release,
    );
    for event in [Event::Key(let_go), Event::FocusLost, Event::FocusGained] {
        let said = Told::Terminal(event, Instant::now());
        opened.window.hear(said).expect("it hears");
    }
    let other = refuses(&opened, "GATE01");
    opened.window.hear(other).expect("it hears");
    assert!(
        under(&opened).starts_with("opening The Mirror Builds"),
        "the cell asked for was given up for nothing Joel pressed: {:?}",
        opened.rows()
    );
    // The node says the mirror quiet before it says how it's joined.
    let moved = json!({"changed": [{"key": "cell:MIRROR", "standing": "quiet"}]});
    let heard = Told::Node(Heard::Answer(moved));
    opened.window.hear(heard).expect("it hears");
    opened.window.hear(joined).expect("it hears");
    let (rows, ended) = opened.until("the mirror");
    assert_eq!(ended, None, "the join left ended the window as it hung up");
    assert_eq!(rows[0], "the mirror");
    let shown = &opened.window.cell;
    assert_eq!(
        (shown.name.as_str(), shown.standing),
        ("The Mirror Builds", Standing::Quiet),
        "the cell now shown isn't as the node holds it"
    );
    assert_eq!(
        rows[13], "NOR",
        "the line said more than the mode with no cell needing him"
    );
    // Return still held from choosing it is nobody's, by the
    // clock of the keys and not of how long the cell took: it's
    // typed into neither cell, and gives this one no keys as a
    // Return pressed in Normal would.
    opened.returns(chose + Duration::from_millis(200));
    opened.returns(chose + Duration::from_millis(225));
    assert_eq!(
        opened.window.modes.mode,
        Mode::Normal,
        "Return held gave the cell opened the keys"
    );
    opened.gives();
    opened.type_in("x");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    let (rows, _) = opened.until("got [");
    assert_eq!(
        rows[1..3],
        ["x", "got [x]"],
        "Return held was typed into the cell opened"
    );
    let written = String::from_utf8_lossy(&opened.window.aside).into_owned();
    assert!(
        written.contains("]0;π - The Mirror Builds - world\u{7}"),
        "the terminal's title still names the cell left"
    );
    // The join left is hung up on and goes, the cell it joined
    // running on wherever it's held.
    let started = Timed::start();
    while !crate::cell::gone(&left) {
        assert!(
            started.within(PATIENCE),
            "the join left, {left}, was never hung up on: it {}",
            started.said(PATIENCE)
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    // What the join left says of its own end is nothing to the
    // window now.
    let left = opened
        .window
        .hear(Told::Cell(0, Said::Exit))
        .expect("it hears");
    assert_eq!(left, None, "a join the window left ended it");
}

#[test]
fn a_cell_with_nothing_to_join_is_said_on_the_line_and_the_window_stays() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.finds();
    opened.type_in("mirror");
    let chose = Instant::now();
    opened.returns(chose);
    let refused = refuses(&opened, "MIRROR");
    opened.window.hear(refused).expect("it hears");
    // Return still held neither wipes what's said nor goes back.
    opened.returns(chose + Duration::from_millis(200));
    let rows = opened.rows();
    assert_eq!(rows[0], "ready", "the window left its cell");
    assert!(
        names_normal(&rows[13]) && rows[14].ends_with("MIRROR has nothing to join"),
        "{:?}",
        &rows[13..]
    );
}

/// A window 50 columns wide that has asked, through the finder,
/// for a cell whose name runs longer than a note keeps of it.
fn asked_for_a_long_name() -> Opened {
    let mut opened = opened_in("echo ready; sleep 30", (50, 15));
    opened.until("ready");
    let long = json!({"changed": [{"key": "cell:MIRROR",
        "title": "\u{3c0} - The Mirror Builds Each Night And Polishes Itself - world"}]});
    opened
        .window
        .hear(Told::Node(Heard::Answer(long)))
        .expect("it hears");
    opened.finds();
    opened.type_in("mirror");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    opened
}

#[test]
fn a_note_s_first_part_is_short_enough_for_a_line_that_sheds_the_rest() {
    let mut opened = asked_for_a_long_name();
    let leaves = "opening The Mirror Builds Each\u{2026} \u{b7} Esc leaves it";
    assert_eq!(under(&opened), leaves);
    // A failure whose own first words run long is said after a
    // short part, which is all a line this wide keeps of it.
    let cell = cells::at(&opened.window.held, "MIRROR").expect("it's held");
    let silent = "the node isn't answering at /run/user/1000/mycelium/work.sock";
    let failure = Failure::new(Exit::Unavailable, silent).because("it said nothing");
    let refused = Answered::Words(Box::new(cell), Err(failure));
    opened.window.hear(Told::Reach(refused)).expect("it hears");
    assert_eq!(under(&opened), "can't open The Mirror Builds Each\u{2026}");
    assert_eq!(
        opened.window.modes.note.as_deref().map(<[String]>::len),
        Some(3),
        "the failure's own words were dropped from a wider line"
    );
}

#[test]
fn a_failed_open_cut_by_a_narrow_line_says_it_failed_before_it_names_the_cell() {
    let mut opened = asked_for_a_long_name();
    let cell = cells::at(&opened.window.held, "MIRROR").expect("it's held");
    let failure = Failure::new(Exit::Unavailable, "").because("it said nothing");
    let refused = Answered::Words(Box::new(cell), Err(failure));
    opened.window.hear(Told::Reach(refused)).expect("it hears");
    let narrowed = Told::Terminal(Event::Resize(30, 15), Instant::now());
    opened.window.hear(narrowed).expect("it hears");
    // A row too narrow cuts a note from its end, so a name that
    // led would be all that's left of it, and would read as the
    // cell he had come to.
    assert_eq!(under(&opened), "can't open The Mirror Builds\u{2026}");
}

#[test]
fn a_key_is_timed_by_when_the_terminal_read_it_whenever_the_window_hears_it() {
    let mut opened = opened(TWICE);
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let gave = Instant::now();
    opened.returns(gave);
    opened.returns(gave + Duration::from_millis(200));
    // Heard at once, and pressed two seconds on by the terminal's
    // clock: a Return of its own, with no key between. The cell
    // reads two lines, so one Return too many would show.
    opened.returns(gave + Duration::from_secs(2));
    opened.type_in("x");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    opened.until("got [][x]");
}

#[test]
fn return_pressed_again_as_a_cell_opens_is_typed_into_neither_cell_and_it_still_opens() {
    // Pressed again while a slow node is waited on, and held; or
    // pressed as the cell appears, long after it was chosen.
    for waited in [true, false] {
        let (mut opened, now) = chose_the_mirror_long_ago();
        let again = if waited {
            opened.returns(now + Duration::from_secs(2));
            now + Duration::from_secs(2)
        } else {
            now
        };
        let joined = joins(&opened, "MIRROR", TWICE);
        opened.window.hear(joined).expect("it hears");
        // Every Return read in the half second after the cell
        // appears is nobody's, the second as the first: none
        // gives the cell the keys, as Return in Normal would.
        for wait in [100, 400] {
            opened.returns(again + Duration::from_millis(wait));
        }
        assert_eq!(
            opened.window.modes.mode,
            Mode::Normal,
            "a Return he couldn't have meant for it gave the cell the keys"
        );
        // Long after, Return alone is Normal's, and gives the cell
        // the keys with nothing typed into it. The answer was
        // timed by the machine's clock and this by the test's, so
        // it's a minute on: no stall of the test passes that.
        opened.returns(again + Duration::from_secs(60));
        assert_eq!(opened.window.modes.mode, Mode::Cell, "Return gave no keys");
        for line in ["x", "y"] {
            opened.type_in(line);
            opened.press(KeyCode::Enter, KeyModifiers::NONE);
        }
        opened.until("got [x][y]");
    }
}

#[test]
fn its_escape_read_just_after_a_cell_opens_sends_it_nothing_typed_on_and_escape_takes_the_keys() {
    // A paste made while the cell opened, and what's typed on from
    // it past the answer; or a paste just after the answer, then
    // the cell's Escape, Shift+Escape, pressed a moment late for
    // the cell he saw, and what he typed on for that cell.
    let paste = Event::Paste("p\nq\n".to_owned());
    for ahead in [true, false] {
        let (mut opened, now) = chose_the_mirror_long_ago();
        let (pasted, typed) = if ahead {
            (
                now,
                [KeyCode::Char('s'), KeyCode::Char('i'), KeyCode::Enter],
            )
        } else {
            (
                now + Duration::from_millis(100),
                [KeyCode::Esc, KeyCode::Char('i'), KeyCode::Enter],
            )
        };
        let hears_pasted = |opened: &mut Opened| {
            let pasted = Told::Terminal(paste.clone(), pasted);
            opened.window.hear(pasted).expect("it hears");
        };
        if ahead {
            hears_pasted(&mut opened);
        }
        opened.hears_joined("MIRROR", TWICE);
        if !ahead {
            hears_pasted(&mut opened);
        }
        for (nth, code) in (2..).zip(typed) {
            let held = match code {
                KeyCode::Esc => KeyModifiers::SHIFT,
                _ => KeyModifiers::NONE,
            };
            opened.struck_at(code, held, now + Duration::from_millis(100) * nth);
        }
        // None of it gave the cell the keys, though an i was
        // among it. A minute on, by the keys' clock, i does, and
        // the cell has what he types and nothing from before.
        assert_eq!(opened.window.modes.mode, Mode::Normal, "{typed:?}");
        opened.pressed_at(KeyCode::Char('i'), now + Duration::from_secs(60));
        opened.type_in("a");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        opened.type_in("b");
        opened.press(KeyCode::Enter, KeyModifiers::NONE);
        opened.until("got [a][b]");
    }
    // Escape reaches no cell, nor do Ctrl+\ and Ctrl+N, so
    // they're heard whenever they're read, even on from a
    // Shift+Escape that came late: taken for nothing, what follows
    // would be typed into a cell he believes he took the keys from.
    let late = (KeyCode::Esc, KeyModifiers::SHIFT);
    let takes = (KeyCode::Esc, KeyModifiers::NONE);
    let first = (KeyCode::Char('\\'), KeyModifiers::CONTROL);
    let second = (KeyCode::Char('n'), KeyModifiers::CONTROL);
    for leaves in [&[takes][..], &[late, takes], &[late, first, second]] {
        let (mut opened, now) = chose_the_mirror_long_ago();
        opened.hears_joined("MIRROR", TWICE);
        for (nth, (code, modifiers)) in (1..).zip(leaves) {
            opened.struck_at(*code, *modifiers, now + Duration::from_millis(100) * nth);
        }
        shows_in_normal(&opened, "MIRROR");
    }
    // The two keys split by the node's answer take the keys too.
    let (mut opened, now) = chose_the_mirror_long_ago();
    opened.struck_at(first.0, first.1, now);
    opened.hears_joined("MIRROR", TWICE);
    opened.struck_at(second.0, second.1, now + Duration::from_millis(100));
    shows_in_normal(&opened, "MIRROR");
}

#[test]
fn the_keys_that_leave_a_cell_both_read_before_it_opens_keep_the_keys_from_it() {
    let (mut opened, now) = chose_the_mirror_long_ago();
    opened.struck_at(KeyCode::Char('\\'), KeyModifiers::CONTROL, now);
    let then = now + Duration::from_millis(50);
    opened.struck_at(KeyCode::Char('n'), KeyModifiers::CONTROL, then);
    opened.hears_joined("MIRROR", TWICE);
    shows_in_normal(&opened, "MIRROR");
    // What he types on is the window's, however long after.
    opened.pressed_at(KeyCode::Char('q'), now + Duration::from_secs(60));
    said_in_normal(&opened, "q does nothing \u{b7} :q closes");
    // Shift+Escape while it opens calls it off as Escape does: the
    // cell is left unopened, and a late answer swaps nothing in.
    for held in [KeyModifiers::NONE, KeyModifiers::SHIFT] {
        let (mut opened, now) = chose_the_mirror_long_ago();
        opened.struck_at(KeyCode::Esc, held, now);
        opened.hears_joined("MIRROR", TWICE);
        counts_in_normal(&opened, "W 1");
        assert_eq!(
            opened.window.cell.address, "GATE01",
            "the cell left unopened was swapped in"
        );
    }
}

#[test]
fn a_note_of_the_counts_gives_way_once_they_change_and_no_other_note_does() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    let hears = |opened: &mut Opened, address: &str, standing: &str| {
        let changed = json!({"changed": [says(address, "Trains Move", standing)]});
        let heard = Told::Node(Heard::Answer(changed));
        opened.window.hear(heard).expect("it hears");
    };
    hears(&mut opened, "MIRROR", "quiet");
    opened.leads('n');
    said_in_normal(&opened, "no other cell needs you");
    // A cell that only moves changes no count, and the note stays.
    hears(&mut opened, "MOVING", "moving");
    said_in_normal(&opened, "no other cell needs you");
    // The need moves from the cell shown to another in one answer:
    // as many need him, and the note is old all the same.
    hears(&mut opened, "GATE01", "needs-you");
    opened.type_in(" n");
    said_in_normal(&opened, "no other cell needs you");
    let moved = json!({"changed": [
        says("GATE01", "Trains Move", "quiet"),
        says("NEARBY", "Trains Move", "needs-you"),
    ]});
    let swapped = Told::Node(Heard::Answer(moved));
    opened.window.hear(swapped).expect("it hears");
    counts_in_normal(&opened, "W 1");
    hears(&mut opened, "NEARBY", "quiet");
    opened.type_in(" n");
    said_in_normal(&opened, "no other cell needs you");
    // The cell shown moving again changes nothing said there.
    hears(&mut opened, "GATE01", "moving");
    said_in_normal(&opened, "no other cell needs you");
    // The node gone silent is no count at all, and is said.
    let silent = Told::Node(Heard::Silent);
    opened.window.hear(silent).expect("it hears");
    counts_in_normal(&opened, "the node isn't answering");
    opened.type_in(" n");
    said_in_normal(&opened, "no word on who needs you");
    // It answers, and one has come to need him: that's the news.
    hears(&mut opened, "NEARBY", "needs-you");
    counts_in_normal(&opened, "W 1");
    // While a command is typed the line says who needs him as
    // it does in Normal, and no command (Joel, 2026-12-11: "i
    // don't like how the needs you part of the bar changes
    // wheter i am in insert, normal or ex mode").
    opened.type_in(":");
    let line = &opened.rows()[13];
    assert!(line.ends_with("  W 1"), "{line:?}");
    hears(&mut opened, "LISTS1", "needs-you");
    let line = &opened.rows()[13];
    assert!(line.ends_with("  W 2"), "{line:?}");
    // A note that says nothing of the counts stays whatever they
    // do: that there's no cell to go back to.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in(" b");
    hears(&mut opened, "LISTS1", "quiet");
    said_in_normal(&opened, "E23: No alternate file");
}

#[test]
fn a_window_too_small_for_the_float_says_the_leader_s_verbs_whole_under_its_line() {
    // A window with no room for them even so says what it would
    // with no leader waiting, and not a line emptied for them.
    let mut narrow = opened_in("echo ready; sleep 30", (30, 9));
    narrow.until("ready");
    narrow.press(KeyCode::Esc, KeyModifiers::NONE);
    let rested = narrow.rows()[7].clone();
    let led = Instant::now();
    narrow.pressed_at(KeyCode::Char(' '), led);
    narrow
        .window
        .hear(Told::Woke(led + language::which_key()))
        .expect("it hears");
    assert_eq!(narrow.rows()[7], rested, "the line gave way to nothing");
    assert_eq!(narrow.rows()[8], "", "a part of the verbs was said");
    // With room for them all they're said whole on the row under
    // the line, which says what it did.
    for columns in [60, 55] {
        let mut opened = opened_in("echo ready; sleep 30", (columns, 9));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let led = Instant::now();
        opened.pressed_at(KeyCode::Char(' '), led);
        let verbs = [
            "b back",
            "f find",
            "n next",
            "w close",
            "? keys",
            "i insides",
        ];
        let verbs = verbs.join(" \u{b7} ");
        let rested = opened.rows()[7].clone();
        assert_ne!(opened.rows()[8], verbs, "they were said at once");
        opened
            .window
            .hear(Told::Woke(led + language::which_key()))
            .expect("it hears");
        let rows = opened.rows();
        assert_eq!(
            (&rows[7], &rows[8]),
            (&rested, &verbs),
            "the row under the line"
        );
        assert_eq!(rows[1..7], [""; 6], "a float was drawn with no room");
        // A verb ends it, and the row says what it did.
        opened.press(KeyCode::Char('b'), KeyModifiers::NONE);
        assert_eq!(opened.rows()[8], "E23: No alternate file");
    }
}

#[test]
fn the_window_is_woken_at_the_time_it_asked_for_where_nothing_else_comes_first() {
    let (tell, told) = mpsc::channel();
    let soon = Instant::now() + Duration::from_millis(20);
    let woke = heard_next(&told, Some(soon));
    let Some(Told::Woke(at)) = woke else {
        panic!("it wasn't woken");
    };
    assert!(at >= soon, "it was woken early");
    // A time already come is said before what waits to be heard.
    tell.send(Told::Stop).expect("the window listens");
    let due = heard_next(&told, Some(Instant::now()));
    assert!(matches!(due, Some(Told::Woke(_))), "what waited came first");
    // What comes first is heard first, and with no time asked for
    // it waits for it; with nobody left to tell it, it's done.
    let later = Instant::now() + Duration::from_secs(60);
    let first = heard_next(&told, Some(later));
    assert!(matches!(first, Some(Told::Stop)), "it waited out its time");
    tell.send(Told::Deaf).expect("the window listens");
    let only = heard_next(&told, None);
    assert!(matches!(only, Some(Told::Deaf)), "it heard nothing");
    drop(tell);
    assert!(heard_next(&told, Some(later)).is_none(), "it waited on");
    assert!(heard_next(&told, None).is_none(), "it waited on nobody");
}
