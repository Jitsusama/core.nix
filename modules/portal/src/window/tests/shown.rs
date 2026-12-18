//! The cell shown said to the shell and the journal, and keys before a cell draws.

use super::*;

/// A cell that says nothing until the file this gives is there, as
/// one on another machine says nothing until its dial is answered,
/// and from then is the cell that says the one line it read.
fn dialled(test: &str) -> (std::path::PathBuf, String) {
    let named = format!("portal-dialled-{test}-{}", std::process::id());
    let gate = std::env::temp_dir().join(named);
    let _ = std::fs::remove_file(&gate);
    let script = format!(
        "until [ -e '{}' ]; do sleep 0.05; done; {ONCE}",
        gate.display()
    );
    (gate, script)
}

/// The line the file of this portal's own holds, which says it
/// runs, in which terminal and on which cell; none where there's
/// no such file.
fn runs_on(state: &State) -> Option<String> {
    let named = std::process::id().to_string();
    std::fs::read_to_string(state.0.join("portal/open").join(named)).ok()
}

/// Has the window's terminal gain the focus and keep it as long
/// as makes that his look.
fn comes_to_look(opened: &mut Opened) {
    let came = Instant::now();
    let stood = Told::Woke(came + Duration::from_secs(2));
    for told in [Told::Terminal(Event::FocusGained, came), stood] {
        opened.window.hear(told).expect("it hears");
    }
}

#[test]
fn the_cell_shown_is_said_from_the_window_s_opening_and_only_while_he_looks_at_it() {
    let (opens, state) = showing("shows-looked", "echo ready; sleep 30", Came::Named);
    let mut opened = window_on(opens, (60, 9));
    // Before anything is heard: the shell may ask as it opens.
    assert_eq!(shown_under(&state, "kitty-4242").as_deref(), Some("GATE01"));
    assert_eq!(shown_under(&state, "GATE01").as_deref(), Some("GATE01"));
    assert_eq!(runs_on(&state).as_deref(), Some("4242 GATE01\n"));
    opened.until("ready");
    let lost = Told::Terminal(Event::FocusLost, Instant::now());
    opened.window.hear(lost).expect("it hears");
    assert_eq!(
        shown_under(&state, "kitty-4242"),
        None,
        "said while unlooked at"
    );
    assert_eq!(
        shown_under(&state, "GATE01"),
        None,
        "said while unlooked at"
    );
    // That the portal runs, and on the gate, is said all the same.
    assert_eq!(runs_on(&state).as_deref(), Some("4242 GATE01\n"));
    // What the cell says meanwhile doesn't say he is back.
    opened.window.joined.write(b"echo more\n".to_vec());
    opened
        .window
        .hear(Told::Node(Heard::Silent))
        .expect("it hears");
    assert_eq!(
        shown_under(&state, "kitty-4242"),
        None,
        "said by what it heard"
    );
    comes_to_look(&mut opened);
    assert_eq!(shown_under(&state, "kitty-4242").as_deref(), Some("GATE01"));
    assert_eq!(shown_under(&state, "GATE01").as_deref(), Some("GATE01"));
}

#[test]
fn a_focus_gained_is_his_look_once_it_has_stood_or_at_a_key_of_his_and_not_as_it_passes() {
    let (opens, state) = showing("shows-stood", "echo ready; sleep 30", Came::Named);
    let mut opened = window_on(opens, (60, 9));
    opened.until("ready");
    let mut hears = |told: Told| {
        opened.window.hear(told).expect("it hears");
        (shown_under(&state, "GATE01"), opened.window.wakes())
    };
    let began = Instant::now();
    let at = |ms: u64| began + Duration::from_millis(ms);
    // The focus passes over the window on its way to another, as
    // the pointer carries it where the focus follows the pointer.
    hears(Told::Terminal(Event::FocusLost, at(0)));
    let (shown, wakes) = hears(Told::Terminal(Event::FocusGained, at(1000)));
    assert_eq!(shown, None, "a focus just gained was said as his look");
    let woken = wakes.is_some_and(|wakes| wakes <= at(3000));
    assert!(woken, "it isn't woken to say his look: {wakes:?}");
    let moved = MouseEvent {
        kind: MouseEventKind::Moved,
        column: 3,
        row: 3,
        modifiers: KeyModifiers::NONE,
    };
    let (shown, _) = hears(Told::Terminal(Event::Mouse(moved), at(1500)));
    assert_eq!(shown, None, "the pointer crossing it was said as his look");
    hears(Told::Terminal(Event::FocusLost, at(2300)));
    let (shown, _) = hears(Told::Woke(at(3000)));
    assert_eq!(shown, None, "a focus that passed was said as his look");
    // One that stands is his look.
    hears(Told::Terminal(Event::FocusGained, at(5000)));
    let (shown, wakes) = hears(Told::Woke(at(6999)));
    assert_eq!(shown, None, "said before the focus had stood");
    assert_eq!(wakes, Some(at(7000)), "when it's woken to say his look");
    let (shown, _) = hears(Told::Woke(at(7000)));
    assert_eq!(shown.as_deref(), Some("GATE01"), "a focus that stood");
    // And a key of his is one at once, as he presses it: one let
    // go reaches a window that took the focus over a key held.
    hears(Told::Terminal(Event::FocusLost, at(8000)));
    hears(Told::Terminal(Event::FocusGained, at(9000)));
    let mut key = KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE);
    key.kind = crossterm::event::KeyEventKind::Release;
    let (shown, _) = hears(Told::Terminal(Event::Key(key), at(9050)));
    assert_eq!(shown, None, "a key let go was said as his look");
    key.kind = crossterm::event::KeyEventKind::Press;
    let (shown, _) = hears(Told::Terminal(Event::Key(key), at(9100)));
    assert_eq!(shown.as_deref(), Some("GATE01"), "a key of his");
}

#[test]
fn the_journal_says_each_time_what_the_shell_is_told_of_where_he_looks_changes() {
    let (heard, journal, folder) = journal::tests::listening("looks");
    let (opens, _state) = showing("shows-journalled", "echo ready; sleep 30", Came::Named);
    let mut opened = window_on(opens, (60, 9));
    opened.window.journal = journal;
    opened.until("ready");
    let next = || journal::tests::next(&heard);
    // What the window hears with the keys its terminal's all
    // along changes nothing told, and nothing is said.
    let ends = Told::Node(Heard::Ends(json!({})));
    opened.window.hear(ends).expect("it hears");
    assert_eq!(next(), None, "said with nothing changed");
    let lost = Told::Terminal(Event::FocusLost, Instant::now());
    opened.window.hear(lost).expect("it hears");
    let left = next().expect("the keys leaving");
    assert!(
        left.starts_with("MESSAGE=says he looks at no cell, the keys gone: GATE01 (")
            && left.ends_with("\nPORTAL_LOOKS=no\nPORTAL_KEYS=no\n"),
        "the keys leaving was said as {left:?}"
    );
    let lost = Told::Terminal(Event::FocusLost, Instant::now());
    opened.window.hear(lost).expect("it hears");
    assert_eq!(next(), None, "the keys gone still was said again");
    // The keys come back before his look has stood, and are said
    // as they do: one that passes is told from none that came.
    let here = "MESSAGE=says he looks at no cell, the keys here: GATE01 (";
    let came = Told::Terminal(Event::FocusGained, Instant::now());
    opened.window.hear(came).expect("it hears");
    let back = next().unwrap_or_default();
    assert!(
        back.starts_with(here) && back.ends_with("\nPORTAL_LOOKS=no\nPORTAL_KEYS=yes\n"),
        "the keys coming back was said as {back:?}"
    );
    let lost = Told::Terminal(Event::FocusLost, Instant::now());
    opened.window.hear(lost).expect("it hears");
    let passed = next().unwrap_or_default();
    assert!(
        passed.starts_with("MESSAGE=says he looks at no cell, the keys gone: GATE01 ("),
        "the keys passing on was said as {passed:?}"
    );
    comes_to_look(&mut opened);
    let back = next().unwrap_or_default();
    assert!(back.starts_with(here), "the keys back was said as {back:?}");
    let looks = next().unwrap_or_default();
    assert!(
        looks.starts_with("MESSAGE=says he looks at GATE01 (")
            && looks.ends_with("\nPORTAL_LOOKS=yes\nPORTAL_KEYS=yes\n"),
        "his look once it stood was said as {looks:?}"
    );
    assert_eq!(next(), None, "more was said than changed");
    journal::tests::gone(&folder);
}

#[test]
fn the_journal_says_each_time_the_keys_change_hands_and_by_what() {
    let (heard, journal, folder) = journal::tests::listening("handed");
    let mut opened = opened("seq 40; echo ready; sleep 30");
    opened.window.journal = journal;
    opened.until("ready");
    let next = || journal::tests::next(&heard);
    let hands = |entry: Option<String>| {
        let entry = entry.expect("an entry");
        let fields = entry
            .split_once("PORTAL_TYPES_TO=")
            .expect("whose they are");
        fields.1.to_owned()
    };
    // A window opens with the keys its own, and a key that
    // leaves them so says nothing.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(next(), None, "said with the keys whose they were");
    opened.gives();
    let his = "the cell\nPORTAL_BY=a key\nPORTAL_HIS=yes\n";
    assert_eq!(hands(next()), his, "the keys given by his key");
    // What the window hears that he didn't press changes
    // nothing, and the wheel turned back takes the keys to read
    // by, which is said to be the pointer's doing.
    opened
        .window
        .hear(Told::Node(Heard::Ends(json!({}))))
        .expect("it hears");
    assert_eq!(next(), None, "said with nothing changed");
    opened.points(MouseEventKind::ScrollUp, 2);
    let his = "the window\nPORTAL_BY=the pointer\nPORTAL_HIS=yes\n";
    assert_eq!(hands(next()), his, "the keys taken by the wheel");
    opened.points(MouseEventKind::ScrollDown, 2);
    assert_eq!(next(), None, "the wheel turned on said the keys moved");
    journal::tests::gone(&folder);
}

// A node started again under an open window hangs up and answers
// again within seconds, which the line shows only for as long and
// to nobody who isn't looking: whether the window heard it go and
// come back, and how long its counts stood unsaid, is read from
// the journal afterwards.
#[test]
fn the_journal_says_once_that_the_node_fell_silent_and_after_how_long_it_answers_again() {
    let (heard, journal, folder) = journal::tests::listening("node-silent");
    let mut opened = opened("echo ready; sleep 30");
    opened.window.journal = journal;
    opened.until("ready");
    let next = || journal::tests::next(&heard);
    let said = |node: &str| format!("PRIORITY=6\nSYSLOG_IDENTIFIER=portal\nPORTAL_NODE={node}\n");
    let silent = |opened: &mut Opened| {
        let hung_up = Told::Node(Heard::Silent);
        opened.window.hear(hung_up).expect("it hears");
    };
    // A node that goes on answering is no news.
    node_says(&mut opened, &[]);
    assert_eq!(next(), None, "said of a node that never fell silent");
    // It hangs up and is asked again until it answers: the
    // silence is said as it begins, and not at each ask after.
    silent(&mut opened);
    let fell = format!("MESSAGE=the node isn't answering\n{}", said("silent"));
    assert_eq!(next(), Some(fell.clone()), "the silence beginning");
    silent(&mut opened);
    assert_eq!(next(), None, "a node still silent was said again");
    // Seven seconds on it answers, said with how long that was,
    // and what it says after that is no news again.
    opened.window.clock = || NOW + 7;
    node_says(&mut opened, &[]);
    let back = "MESSAGE=the node answers again after 7 s\n";
    let after = |seconds: u8| format!("{}PORTAL_NODE_SILENT={seconds}\n", said("answers"));
    assert_eq!(next(), Some(format!("{back}{}", after(7))), "its answering");
    node_says(&mut opened, &[]);
    assert_eq!(next(), None, "a node still answering was said again");
    // A clock set back meanwhile says no time gone the wrong way.
    silent(&mut opened);
    assert_eq!(next(), Some(fell), "a second silence beginning");
    opened.window.clock = || NOW;
    node_says(&mut opened, &[]);
    let back = "MESSAGE=the node answers again after 0 s\n";
    assert_eq!(next(), Some(format!("{back}{}", after(0))), "its answering");
    journal::tests::gone(&folder);
}

#[test]
fn a_cell_that_asks_is_told_where_the_focus_is_as_it_asks_and_once_as_it_changes() {
    let hears = |opened: &mut Opened, event: Event| {
        let told = Told::Terminal(event, Instant::now());
        opened.window.hear(told).expect("it hears");
    };
    // Asked with the focus the window's all along, which no
    // terminal says again: the cell is told all the same. What
    // it is told its own terminal echoes, a control spelt out.
    let asks = "printf '\\033[?1004h'; sleep 30";
    let mut opened = window_on(opens_on(asks, Came::Named), (60, 9));
    opened.until("^[[I");
    // The terminal saying what it said last is nothing new.
    for event in [
        Event::FocusGained,
        Event::FocusLost,
        Event::FocusLost,
        Event::FocusGained,
    ] {
        hears(&mut opened, event);
    }
    let (rows, _) = opened.until("^[[I^[[O^[[I");
    let twice = |row: &String| row.contains("^[[I^[[I") || row.contains("^[[O^[[O");
    assert!(!rows.iter().any(twice), "told twice over: {rows:?}");
    // One that hasn't asked is told nothing, and is told where
    // the focus is as it asks: gone, here.
    let later = "read -r go; printf '\\033[?1004h'; echo asked; sleep 30";
    let mut opened = window_on(opens_on(later, Came::Named), (60, 9));
    hears(&mut opened, Event::FocusLost);
    opened.window.joined.write(b"go\n".to_vec());
    let (rows, _) = opened.until("^[[O");
    assert!(
        !rows.iter().any(|row| row.contains("^[[I")),
        "told of a focus it never had: {rows:?}"
    );
    // One that stops asking and asks again, as a harness begun
    // again does, is told again though nothing changed. Each
    // word it says is one no other row holds, the cell's name
    // under it among them: read before the cell said it, the
    // line below was ended before the cell was told.
    let again = "printf '\\033[?1004h'; read -r go; printf '\\033[?1004l'; echo unasked; \
                 read -r go; printf '\\033[?1004h'; echo anew; read -r told; \
                 echo heard ${#told}; sleep 30";
    let mut opened = window_on(opens_on(again, Came::Named), (60, 9));
    opened.until("^[[I");
    opened.window.joined.write(b"go\n".to_vec());
    opened.until("unasked");
    hears(&mut opened, Event::FocusGained);
    opened.window.joined.write(b"go\n".to_vec());
    opened.until("anew");
    hears(&mut opened, Event::FocusGained);
    // Three letters say the focus is its terminal's: its line
    // ended, it says how many it was told.
    opened.window.joined.write(b"\n".to_vec());
    let (rows, _) = opened.until("heard");
    let told = rows.iter().any(|row| row.contains("heard 3"));
    assert!(told, "not told as it asked again: {rows:?}");
}

#[test]
fn a_cell_he_didn_t_name_is_said_under_the_terminal_s_name_alone_as_is_the_next_shown() {
    let (opens, state) = showing("shows-moved", "echo ready; sleep 30", Came::Listed);
    let mut opened = window_on(opens, (60, 15));
    opened.until("ready");
    assert_eq!(shown_under(&state, "kitty-4242").as_deref(), Some("GATE01"));
    assert_eq!(shown_under(&state, "GATE01"), None, "a cell he didn't name");
    // The cell the window comes to be on while the focus is away
    // is the one it runs on, and none he is said to look at.
    let lost = Told::Terminal(Event::FocusLost, Instant::now());
    opened.window.hear(lost).expect("it hears");
    // Typed once he could have read the list.
    typed_at(
        &mut opened,
        "mirror",
        Instant::now() + Duration::from_secs(60),
    );
    opened.hears_joined("MIRROR", "echo the mirror; sleep 30");
    assert_eq!(
        opened.window.cell.address, "MIRROR",
        "the finder opened none"
    );
    assert_eq!(runs_on(&state).as_deref(), Some("4242 MIRROR\n"));
    assert_eq!(shown_under(&state, "kitty-4242"), None, "said unlooked at");
    comes_to_look(&mut opened);
    assert_eq!(shown_under(&state, "kitty-4242").as_deref(), Some("MIRROR"));
    assert_eq!(shown_under(&state, "MIRROR"), None, "nor is this one named");
    // Nothing is said once it ends.
    drop(opened);
    assert_eq!(runs_on(&state), None, "a window gone is said to run");
}

#[test]
fn a_window_whose_join_ends_by_itself_says_no_cell_shown() {
    let script = "echo ready; read -r go; exit 3";
    let (opens, state) = showing("shows-ended", script, Came::Named);
    let mut opened = window_on(opens, (60, 9));
    opened.until("ready");
    assert_eq!(shown_under(&state, "GATE01").as_deref(), Some("GATE01"));
    opened.window.joined.write(b"\n".to_vec());
    let (_, ended) = opened.until("what no cell says");
    assert!(ended.is_some(), "the join didn't end");
    assert_eq!(
        shown_under(&state, "kitty-4242"),
        None,
        "an ended one was said"
    );
    assert_eq!(shown_under(&state, "GATE01"), None, "an ended one was said");
}

#[test]
fn a_cell_is_kept_as_where_he_was_once_it_has_the_keys_and_not_while_he_looks_at_it() {
    let (opens, state) = keeping("listed", "echo ready; sleep 30", Came::Listed);
    let mut opened = window_on(opens, (60, 15));
    opened.until("ready");
    assert_eq!(
        kept_under(&state),
        None,
        "a cell the portal guessed at, the finder over it, was kept"
    );
    // Typed once he could have read the list, and each key after
    // it long enough after the one before.
    let chose = Instant::now() + Duration::from_secs(60);
    let [took, gave] = [2, 4].map(|after| chose + Duration::from_secs(after));
    typed_at(&mut opened, "mirror", chose);
    assert_eq!(kept_under(&state), None, "a cell not yet shown was kept");
    opened.hears_joined("MIRROR", "echo the mirror; sleep 30");
    // He chose it, so it's where he is, the keys the window's.
    assert_eq!(opened.window.modes.mode, Mode::Normal);
    assert_eq!(kept_under(&state).as_deref(), Some("MIRROR"));
    // Back shows the gate and keeps the keys with the window: he
    // reads it, and has yet to be in it.
    opened.struck_at(KeyCode::Esc, KeyModifiers::NONE, took);
    opened.pressed_at(KeyCode::Char(' '), took);
    opened.pressed_at(KeyCode::Char('b'), took);
    opened.hears_joined("GATE01", "echo the gate; sleep 30");
    assert_eq!(opened.window.cell.address, "GATE01", "back went nowhere");
    assert_eq!(
        kept_under(&state).as_deref(),
        Some("MIRROR"),
        "a cell he only looked at was kept"
    );
    opened.pressed_at(KeyCode::Char('i'), gave);
    assert_eq!(kept_under(&state).as_deref(), Some("GATE01"));
}

#[test]
fn the_cell_of_work_he_started_is_where_he_was_from_when_it_is_shown() {
    let (opens, state) = keeping("sprouted", "echo ready; sleep 30", Came::Named);
    let mut opened = window_on(opens, (60, 15));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "Sprout mend it");
    hears_sprouted(&mut opened, Ok(started(Some("nearby"))));
    assert_eq!(kept_under(&state).as_deref(), Some("GATE01"));
    // The cell of his new work opens with the keys the window's,
    // and he asked for it by starting it: a bare portal after
    // he quits from it opens on it, and floats no finder over a
    // guess.
    node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "quiet")]);
    asked_for_and_shown(&mut opened, "NEARBY");
    assert_eq!(opened.window.modes.mode, Mode::Normal);
    assert_eq!(kept_under(&state).as_deref(), Some("NEARBY"));
    // A cell `:b` shows is one he reads, as it was.
    runs(&mut opened, "b 1");
    asked_for_and_shown(&mut opened, "GATE01");
    let kept = kept_under(&state);
    assert_eq!(kept.as_deref(), Some("NEARBY"), "a cell he only looked at");
}

#[test]
fn a_cell_he_named_is_where_he_was_from_the_window_s_opening() {
    let (opens, state) = keeping("named", "echo ready; sleep 30", Came::Named);
    let mut opened = window_on(opens, (60, 9));
    assert_eq!(kept_under(&state).as_deref(), Some("GATE01"));
    // Another window of the realm's gives its own cell the keys;
    // this one, given them again, is where he was last.
    state.last("home").keep("MIRROR");
    opened.until("ready");
    assert_eq!(
        kept_under(&state).as_deref(),
        Some("MIRROR"),
        "what the cell said was taken for his going to it"
    );
    opened.gives();
    assert_eq!(kept_under(&state).as_deref(), Some("GATE01"));
    // So is this one once he comes back to its window, the keys
    // its cell's all the while he was in the other.
    state.last("home").keep("MIRROR");
    let focus = Told::Terminal(Event::FocusGained, Instant::now());
    opened.window.hear(focus).expect("it hears");
    assert_eq!(
        kept_under(&state).as_deref(),
        Some("GATE01"),
        "the window he came back to wasn't where he was"
    );
}

#[test]
fn a_cell_whose_join_ends_by_itself_is_where_he_was_no_more() {
    let script = "echo ready; read -r go; exit 3";
    let (opens, state) = keeping("ended", script, Came::Named);
    let mut opened = window_on(opens, (60, 9));
    opened.until("ready");
    assert_eq!(kept_under(&state).as_deref(), Some("GATE01"));
    opened.window.joined.write(b"\n".to_vec());
    let (_, ended) = opened.until("what no cell says");
    assert!(
        matches!(ended, Some(Ended::Went { code: Some(3), .. })),
        "the join didn't end as it was told to: {ended:?}"
    );
    // The next bare portal would be put in a cell whose join has
    // just failed, with no finder to leave it by.
    assert_eq!(kept_under(&state), None, "a cell that ended was kept");
}

#[test]
fn what_s_typed_at_a_cell_he_didn_t_name_before_it_draws_reaches_no_cell_however_late() {
    // One that needs him, and the one he was in last.
    for (came, test) in [(Came::Needing, "late"), (Came::Back, "late-back")] {
        let (gate, script) = dialled(test);
        let began = Instant::now();
        let mut opened = came_in(&script, (60, 9), came);
        // A minute after the window opened, at a screen still
        // empty: an i among it gives the cell no keys.
        typed_at(&mut opened, "ino", began + Duration::from_secs(60));
        assert_eq!(opened.window.modes.mode, Mode::Normal, "an i typed blind");
        std::fs::write(&gate, "").expect("the gate opened");
        opened.until_drawn();
        let _ = std::fs::remove_file(&gate);
        // Half a second after it drew with nothing typed, the keys
        // are his, and i gives them to the cell.
        typed_at(&mut opened, "iyes", Instant::now() + Duration::from_secs(1));
        let (rows, _) = opened.until("got [");
        assert!(
            rows.iter().any(|row| row == "got [yes]"),
            "what was typed before the cell {came:?} opened drew anything reached it: {rows:?}"
        );
    }
}

#[test]
fn what_s_typed_as_a_cell_he_didn_t_name_first_draws_reaches_no_cell() {
    let (gate, script) = dialled("drawn");
    let mut opened = came_in(&script, (60, 9), Came::Needing);
    // The window opened a minute ago by the keys' clock, and
    // nothing has been typed at it since.
    let opened_at = Instant::now().checked_sub(Duration::from_secs(60));
    let opened_at = opened_at.expect("a clock a minute old");
    opened.window.modes.opened_unnamed(opened_at);
    std::fs::write(&gate, "").expect("the gate opened");
    opened.until_drawn();
    let _ = std::fs::remove_file(&gate);
    // Read just as the cell drew, which he can't yet have read.
    typed_at(&mut opened, "ino", Instant::now());
    assert_eq!(opened.window.modes.mode, Mode::Normal, "an i typed blind");
    typed_at(&mut opened, "iyes", Instant::now() + Duration::from_secs(1));
    let (rows, _) = opened.until("got [");
    assert!(
        rows.iter().any(|row| row == "got [yes]"),
        "what was typed as the cell first drew reached it: {rows:?}"
    );
}

#[test]
fn the_keys_are_his_to_take_from_a_cell_that_hasn_t_drawn_and_his_from_then() {
    // By Escape, or by the two keys the line names where the
    // window's terminal can't tell Escape from the one with Shift.
    let escape = [(KeyCode::Esc, KeyModifiers::NONE)];
    let two = [
        (KeyCode::Char('\\'), KeyModifiers::CONTROL),
        (KeyCode::Char('n'), KeyModifiers::CONTROL),
    ];
    for takes in [&escape[..], &two] {
        let mut opened = came_in("sleep 30", (60, 9), Came::Needing);
        let late = Instant::now() + Duration::from_secs(60);
        // Until he does, what closes a window is dropped as all
        // he types is, though the keys are the window's.
        typed_at(&mut opened, ":q", late);
        assert!(opened.window.unread, "what he typed blind was heard");
        for (code, held) in takes {
            opened.struck_at(*code, *held, late);
        }
        assert!(
            !opened.window.unread && opened.window.modes.mode == Mode::Normal,
            "the keys couldn't be taken at a cell with nothing drawn by {takes:?}"
        );
        for letter in ":q".chars() {
            opened.pressed_at(KeyCode::Char(letter), late);
        }
        let key = Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        let ended = opened.window.hear(Told::Terminal(key, late));
        assert_eq!(
            ended.expect("it hears"),
            Some(Ended::Left),
            "a window on a cell that never drew couldn't be closed"
        );
    }
}

#[test]
fn the_keys_he_took_and_gave_back_to_a_cell_not_yet_drawn_type_into_it() {
    let (gate, script) = dialled("given");
    let mut opened = came_in(&script, (60, 9), Came::Needing);
    let late = Instant::now() + Duration::from_secs(60);
    opened.struck_at(KeyCode::Esc, KeyModifiers::NONE, late);
    opened.pressed_at(KeyCode::Char('i'), late + Duration::from_secs(1));
    // He knows the screen is empty and types at it all the same:
    // the keys are his, and the cell reads the line when it joins.
    typed_at(&mut opened, "mine", late + Duration::from_secs(2));
    std::fs::write(&gate, "").expect("the gate opened");
    let (rows, _) = opened.until("got [");
    let _ = std::fs::remove_file(&gate);
    assert!(
        rows.iter().any(|row| row == "got [mine]"),
        "what he typed once the keys were his didn't reach the cell: {rows:?}"
    );
}

#[test]
fn a_cell_that_first_draws_while_the_keys_are_the_window_s_holds_no_key_of_his() {
    let (gate, script) = dialled("taken");
    let mut opened = came_in(&script, (60, 9), Came::Needing);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(opened.window.modes.mode, Mode::Normal);
    std::fs::write(&gate, "").expect("the gate opened");
    opened.until_drawn();
    let _ = std::fs::remove_file(&gate);
    // Typed the moment it drew: the keys are the window's, so
    // nothing waits on his having read the cell.
    for letter in ":q".chars() {
        opened.pressed_at(KeyCode::Char(letter), Instant::now());
    }
    let key = Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    let ended = opened.window.hear(Told::Terminal(key, Instant::now()));
    assert_eq!(
        ended.expect("it hears"),
        Some(Ended::Left),
        "the window's own keys were held as a cell's are when it first draws"
    );
}

#[test]
fn a_key_the_terminal_held_heard_after_the_first_draw_shortens_no_half_second() {
    let mut opened = came_in(ONCE, (60, 9), Came::Needing);
    opened.until_drawn();
    let drew = Instant::now();
    let began = drew.checked_sub(Duration::from_secs(60));
    let began = began.expect("a clock a minute old");
    // Held by the terminal from as the window began, on a start
    // that took a minute, and heard only after the cell drew.
    opened.pressed_at(KeyCode::Char('y'), began);
    // What's typed as the cell draws is still typed at a screen
    // he can't have read.
    typed_at(&mut opened, "ino", drew);
    assert_eq!(opened.window.modes.mode, Mode::Normal, "an i typed blind");
    typed_at(&mut opened, "iyes", drew + Duration::from_secs(60));
    let (rows, _) = opened.until("got [");
    assert!(
        rows.iter().any(|row| row == "got [yes]"),
        "the half second was counted from before the cell drew: {rows:?}"
    );
}

#[test]
fn what_a_join_writes_that_draws_nothing_leaves_the_cell_unread() {
    let (gate, script) = dialled("silent");
    // As a join's own program sets its terminal up before its
    // session draws: a mode set, which shows nothing.
    let script = format!("printf '\\033[?2004h'; {script}");
    let mut opened = came_in(&script, (60, 9), Came::Needing);
    let pasting = alacritty_terminal::term::TermMode::BRACKETED_PASTE;
    let started = Timed::start();
    while !opened.window.joined.mode().contains(pasting) {
        assert!(
            started.within(PATIENCE),
            "the cell never set its mode: it {}",
            started.said(PATIENCE)
        );
        opened.hears_for(Duration::from_millis(100));
    }
    // The screen has the mode a moment before the window hears
    // that the cell wrote.
    for _ in 0..3 {
        opened.hears_for(Duration::from_millis(100));
    }
    assert!(
        opened.window.unread,
        "a mode set was taken for a cell he could read"
    );
    typed_at(&mut opened, "ino", Instant::now() + Duration::from_secs(60));
    assert_eq!(opened.window.modes.mode, Mode::Normal, "an i typed blind");
    std::fs::write(&gate, "").expect("the gate opened");
    opened.until_drawn();
    let _ = std::fs::remove_file(&gate);
    typed_at(&mut opened, "iyes", Instant::now() + Duration::from_secs(1));
    let (rows, _) = opened.until("got [");
    assert!(
        rows.iter().any(|row| row == "got [yes]"),
        "what was typed at a screen still empty reached the cell: {rows:?}"
    );
}

#[test]
fn the_line_says_typing_is_dropped_until_a_cell_not_yet_drawn_shows() {
    let (gate, script) = dialled("said");
    let mut opened = came_in(&script, (100, 9), Came::Needing);
    let waits = "typing is dropped until Gate on a Room shows \u{b7} \
                 Esc takes the keys";
    // The keys are the window's in name only: the line names
    // Normal, and the row under it says that nothing typed does
    // anything yet.
    let line = opened.rows()[7].clone();
    assert!(names_normal(&line), "{line:?}");
    assert_eq!(under(&opened), waits);
    // Once he takes the keys nothing waits, and the line says who
    // needs him as it does in Normal.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let line = opened.rows()[7].clone();
    assert_eq!(
        line,
        format!("NOR{}W 1", " ".repeat(94)),
        "the line says a wait in Normal"
    );
    opened.press(KeyCode::Char('i'), KeyModifiers::NONE);
    assert_eq!(
        at_right(&opened.rows()[7]),
        "W 1",
        "the line says a wait that is over"
    );
    std::fs::write(&gate, "").expect("the gate opened");
    opened.until("ready");
    let _ = std::fs::remove_file(&gate);
}

#[test]
fn the_line_says_the_wait_in_a_window_as_wide_as_a_terminal_opens_and_in_half_of_one() {
    let dropped = "typing is dropped until Gate on a Room shows";
    let whole = format!("{dropped} \u{b7} Esc takes the keys");
    // Eighty squares is what a terminal opens at; sixty has room
    // for what he must know and not for the key.
    for (columns, said) in [(80, whole.as_str()), (60, dropped)] {
        let opened = came_in("sleep 30", (columns, 9), Came::Needing);
        assert_eq!(
            under(&opened),
            said,
            "the wait as said in {columns} squares"
        );
    }
    // A long name is cut, so the words about typing are never
    // the part that's shed, nor at eighty squares the key: it's
    // the only way out of a join that never draws. A name with no
    // word to cut at is said to the last square it may have.
    let worded = "A Name Far Too Long to Be Said Whole on a Narrow Line";
    let unbroken = "a-name-far-too-long-to-be-said-whole-on-any-line";
    for (columns, long, begins, ends) in [
        (
            80,
            unbroken,
            "a-name-far\u{2026}",
            "on-any-line shows \u{b7} Esc takes the keys",
        ),
        (60, unbroken, "a-name-far\u{2026}", "on-any-line shows"),
        (60, worded, "A Name Far", "\u{2026} shows"),
    ] {
        let mut opened = came_in("sleep 30", (columns, 9), Came::Needing);
        let renamed = json!([says("GATE01", long, "moving")]);
        let heard = Told::Node(Heard::Answer(json!({"changed": renamed})));
        opened.window.hear(heard).expect("it hears");
        let line = under(&opened);
        assert!(
            line.starts_with(&format!("typing is dropped until {begins}")) && line.ends_with(ends),
            "a long name left the line of {columns} squares saying {line:?}"
        );
    }
    // A terminal that can't tell Shift+Escape from Escape is named
    // the longer chord it delivers, and the name gives it the room.
    let mut opened = came_in("sleep 30", (80, 9), Came::Needing);
    opened.window.leaves = chords::leaving(false);
    let renamed = json!([says("GATE01", unbroken, "moving")]);
    let heard = Told::Node(Heard::Answer(json!({"changed": renamed})));
    opened.window.hear(heard).expect("it hears");
    let line = under(&opened);
    assert_eq!(
        line,
        "typing is dropped until a-nam\u{2026}y-line shows \u{b7} \
         Ctrl+\\ Ctrl+N takes the keys",
        "the longer chord left the line saying something else"
    );
    // In Insert it's the chord the line names after the mode.
    let mut opened = opened_in("sleep 30", (80, 9));
    opened.gives();
    opened.window.leaves = chords::leaving(false);
    let line = opened.rows()[7].clone();
    assert!(
        at_left(&line).starts_with("INS Ctrl+\\ Ctrl+N normal"),
        "the line in Insert says {line:?}"
    );
}

#[test]
fn the_line_says_the_wait_no_longer_once_the_cell_has_drawn() {
    let (gate, script) = dialled("shown");
    let mut opened = came_in(&script, (100, 9), Came::Needing);
    assert!(
        under(&opened).contains("typing is dropped until Gate on a Room shows"),
        "the wait isn't said before the cell draws: {:?}",
        opened.rows()
    );
    std::fs::write(&gate, "").expect("the gate opened");
    opened.until_drawn();
    let _ = std::fs::remove_file(&gate);
    assert_eq!(
        at_right(&opened.rows()[7]),
        "W 1",
        "the line says a wait that is over"
    );
}
