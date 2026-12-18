//! A newer portal installed, and how a window ends.

use super::*;

/// A folder of programs in `state` whose `portal` is a link to
/// the first of two builds, and what has it name the second,
/// as an update does.
pub(super) fn two_builds(state: &State) -> (PathBuf, impl Fn()) {
    let (bin, store) = (state.0.join("bin"), state.0.join("store"));
    std::fs::create_dir_all(&bin).expect("a folder of programs");
    for build in ["one", "two"] {
        std::fs::create_dir_all(store.join(build)).expect("a build's folder");
        std::fs::write(store.join(build).join("portal"), build).expect("a program");
    }
    let link = bin.join("portal");
    std::os::unix::fs::symlink(store.join("one/portal"), &link).expect("its link");
    let updates = move || {
        std::fs::remove_file(&link).expect("the link is taken");
        std::os::unix::fs::symlink(store.join("two/portal"), &link).expect("its link");
    };
    (bin, updates)
}

#[test]
fn a_newer_portal_installed_is_said_at_the_line_s_right_and_to_the_journal() {
    let state = State::of("window-newer");
    let (bin, updates) = two_builds(&state);
    let mut opened = opened_in("echo the gate; sleep 30", (100, 15));
    opened.until("the gate");
    let (heard, journal, folder) = journal::tests::listening("newer");
    opened.window.journal = journal;
    opened.window.newer = Newer::among(Some(bin.into_os_string()));
    let bottom = |opened: &Opened| opened.rows()[13].clone();
    assert!(
        !bottom(&opened).contains("newer"),
        "said of its own program"
    );
    // An update has `portal` name another file, and the next
    // thing the window hears has it read so.
    updates();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let said = bottom(&opened);
    assert!(said.ends_with("  newer ostiole: :restart"), "{said:?}");
    let entries: Vec<_> = std::iter::from_fn(|| journal::tests::next(&heard)).collect();
    let of_it = |entry: &&String| entry.starts_with("MESSAGE=a newer portal is installed: ");
    let [entry] = entries.iter().filter(of_it).collect::<Vec<_>>()[..] else {
        panic!("it wasn't journalled once: {entries:?}");
    };
    assert!(
        entry.contains("/store/two/portal\n"),
        "{entry:?} names no file"
    );
    // It stands at his next key, and is journalled no more.
    opened.type_in("jk");
    let stood = bottom(&opened).ends_with("newer ostiole: :restart");
    assert!(stood, "it went");
    let again = std::iter::from_fn(|| journal::tests::next(&heard)).any(|entry| of_it(&&entry));
    assert!(!again, "journalled a second time");
    journal::tests::gone(&folder);
}

#[test]
fn a_newer_portal_takes_this_one_s_place_once_he_is_away_with_nothing_to_miss() {
    let state = State::of("window-renewed");
    let (bin, updates) = two_builds(&state);
    let mut opened = opened_in("seq 1 40; echo the gate; sleep 30", (100, 15));
    opened.until("the gate");
    opened.window.named = None;
    let lost = Instant::now();
    let mut at = lost + focus::AWAY;
    // With the portal it opened with installed, it stays.
    left_at(&mut opened, lost);
    assert_eq!(opened.window.wakes(), Some(at), "no look");
    assert_eq!(woken_at(&mut opened, at), None, "with none newer");
    opened.window.newer = Newer::among(Some(bin.into_os_string()));
    updates();
    // Each thing of his it holds keeps it.
    opened.type_in("5");
    stays(&mut opened, lost, &mut at, "with a count typed");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("g");
    stays(&mut opened, lost, &mut at, "with a pair's first key typed");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("\"+");
    stays(&mut opened, lost, &mut at, "with a register named");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("gg");
    stays(&mut opened, lost, &mut at, "back up the cell's lines");
    opened.type_in("G:res");
    stays(&mut opened, lost, &mut at, "with a command half typed");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // The way out of a cell half pressed is a key that waits.
    opened.gives();
    opened.press(KeyCode::Char('\\'), KeyModifiers::CONTROL);
    stays(&mut opened, lost, &mut at, "with the way out half pressed");
    opened.press(KeyCode::Char('n'), KeyModifiers::CONTROL);
    assert!(!opened.window.types_to_the_cell(), "the keys stayed its");
    opened.window.opening = Some("ROOMS1".to_owned());
    stays(&mut opened, lost, &mut at, "with a cell asked for");
    opened.window.opening = None;
    opened.window.buffers.wants("GATE01", "GATE01");
    stays(&mut opened, lost, &mut at, "with a buffer wanted");
    opened.window.buffers.unwants();
    opened.window.named = Some(at + focus::AWAY);
    stays(&mut opened, lost, &mut at, "with the cell's name standing");
    opened.window.named = None;
    // A key of his says he is there, whatever the terminal said:
    // he is looked for again only as long after it as a window
    // left in front is.
    left_at(&mut opened, lost);
    opened.pressed_at(KeyCode::Char('l'), at);
    let still = at + focus::STILL;
    assert_eq!(opened.window.wakes(), Some(still), "its look at his key");
    at += Duration::from_secs(60);
    assert_eq!(woken_at(&mut opened, at), None, "it began again at his key");
    // Away, and nothing held: the newer one takes its place.
    left_at(&mut opened, at);
    let early = at + focus::AWAY.saturating_sub(Duration::from_secs(1));
    assert_eq!(woken_at(&mut opened, early), None, "before he was away");
    let renewed = woken_at(&mut opened, at + focus::AWAY);
    let standing = Ended::Renewed {
        typing: false,
        front: false,
    };
    assert_eq!(renewed, Some(standing), "it stayed, or gave the keys");
}

#[test]
fn a_window_left_in_front_goes_once_nothing_of_his_has_reached_it_for_fifteen_minutes() {
    let state = State::of("window-renewed-in-front");
    let (bin, updates) = two_builds(&state);
    let mut opened = opened_in("echo the gate; sleep 30", (100, 15));
    opened.until("the gate");
    opened.window.named = None;
    opened.window.newer = Newer::among(Some(bin.into_os_string()));
    updates();
    // Its terminal never says the focus went: he left it in front.
    let second = Duration::from_secs(1);
    let key = Instant::now();
    opened.pressed_at(KeyCode::Char('l'), key);
    let short = key + focus::STILL.saturating_sub(second);
    assert_eq!(woken_at(&mut opened, short), None, "before he was still");
    // The pointer and a paste put it off as a key does.
    let wheel = MouseEvent {
        kind: MouseEventKind::ScrollDown,
        column: 0,
        row: 0,
        modifiers: KeyModifiers::NONE,
    };
    let reaches = [Event::Mouse(wheel), Event::Paste(String::new())];
    let mut at = short;
    for reached in reaches {
        let said = format!("{reached:?}");
        let ended = opened.window.hear(Told::Terminal(reached, at));
        assert_eq!(ended.expect("it hears"), None, "{said} ended the window");
        let look = at + focus::STILL;
        assert_eq!(opened.window.wakes(), Some(look), "its look after {said}");
        at = look.checked_sub(second).expect("a time");
        assert_eq!(woken_at(&mut opened, at), None, "it went a second early");
    }
    // Still that long, and nothing held: the newer one takes its
    // place, and is told this one had the focus.
    let renewed = woken_at(&mut opened, at + second);
    let in_front = Ended::Renewed {
        typing: false,
        front: true,
    };
    assert_eq!(renewed, Some(in_front), "it stayed, or said it was left");
}

#[test]
fn a_window_left_typing_to_its_cell_goes_too_and_says_the_keys_were_the_cell_s() {
    let state = State::of("window-renewed-typing");
    let (bin, updates) = two_builds(&state);
    let mut opened = opened_in("echo the gate; sleep 30", (100, 15));
    opened.until("the gate");
    opened.window.named = None;
    opened.window.newer = Newer::among(Some(bin.into_os_string()));
    updates();
    opened.gives();
    opened.type_in("half a thought");
    let lost = Instant::now();
    left_at(&mut opened, lost);
    let early = lost + focus::AWAY.saturating_sub(Duration::from_secs(1));
    assert_eq!(woken_at(&mut opened, early), None, "before he was away");
    let renewed = woken_at(&mut opened, lost + focus::AWAY);
    let typing = Ended::Renewed {
        typing: true,
        front: false,
    };
    assert_eq!(renewed, Some(typing), "it stayed, or took the keys");
}

#[test]
fn a_window_he_reads_a_record_in_stays_though_a_newer_portal_is_installed() {
    let state = State::of("window-renewed-record");
    let (bin, updates) = two_builds(&state);
    let mut opened = recorded_by("echo the gate; sleep 30", "echo all said in $1; sleep 30");
    records(&mut opened);
    opened.window.named = None;
    opened.window.newer = Newer::among(Some(bin.into_os_string()));
    updates();
    let lost = Instant::now();
    let mut at = lost + focus::AWAY;
    assert!(opened.window.reads_a_record(), "no record is read");
    stays(&mut opened, lost, &mut at, "over a record");
    // The record closed, the same look finds nothing held.
    runs(&mut opened, "q");
    back_at_the_gate(&mut opened, ":q");
    opened.window.named = None;
    left_at(&mut opened, lost);
    let renewed = woken_at(&mut opened, at + Duration::from_secs(60));
    let standing = Ended::Renewed {
        typing: false,
        front: false,
    };
    assert_eq!(renewed, Some(standing), "it stayed at the cell");
}

#[test]
fn a_window_that_took_another_s_place_says_so_and_is_without_the_focus() {
    let mut opened = opened_in("echo the gate; sleep 30", (100, 15));
    opened.until("the gate");
    let began = Instant::now();
    let (heard, journal, folder) = journal::tests::listening("began-again");
    opened.window.journal = journal;
    opened
        .window
        .began_again(began, Some("0a1b2c3d".to_owned()), false, false);
    notes(
        &opened,
        &[
            "the ostiole began again on a newer build",
            "0a1b2c3d",
            "marks, registers and jumps are new",
        ],
    );
    assert_eq!(opened.window.wakes(), Some(began + focus::AWAY), "its look");
    assert!(!opened.window.focus.has, "it took the focus");
    assert!(!opened.window.types_to_the_cell(), "it gave the keys");
    assert_eq!(journal::tests::next(&heard), None, "keys not given, said");
    // One that took the place of a window left typing has the
    // keys the cell's as that one had, and says so as a thing
    // kept: no key of his made it so, and no word says he typed.
    opened.window.began_again(began, None, true, false);
    assert!(opened.window.types_to_the_cell(), "the keys weren't given");
    let unnamed = opened.window.modes.note.as_ref().map(Vec::len);
    assert_eq!(unnamed, Some(2), "a build made up, or nothing said");
    assert!(!opened.window.focus.has, "it took the focus with the keys");
    let said = journal::tests::next(&heard).unwrap_or_default();
    let whose = " the keys stay the cell's, as the portal before it left them\n";
    assert!(said.contains(whose), "the journal heard {said:?}");
    let fields = "\nPORTAL_TYPES_TO=the cell\nPORTAL_BY=the portal before it\nPORTAL_HIS=no\n";
    assert!(said.ends_with(fields), "its fields were {said:?}");
    assert!(
        !said.contains("he types"),
        "its own start read as his: {said:?}"
    );
    journal::tests::gone(&folder);
    // His next key is the cell's: nothing is taken as a command.
    opened.type_in(":q");
    assert!(opened.window.types_to_the_cell(), "a key was the window's");
    // One that took the place of a window left in front has the
    // focus as that one had, and looks again as one in front does.
    opened.window.named = None;
    opened.window.began_again(began, None, false, true);
    assert!(opened.window.focus.has, "it gave the focus up");
    assert_eq!(
        opened.window.wakes(),
        Some(began + focus::STILL),
        "its look"
    );
}

#[test]
fn only_an_end_that_starts_another_portal_says_so_and_whether_of_itself() {
    let began = |ended: Ended| ended.starts_another();
    assert_eq!(began(Ended::Again), Some(Began::Asked), "at his word");
    for (typing, front) in [(false, false), (true, false), (false, true), (true, true)] {
        let renewed = Ended::Renewed { typing, front };
        let away = Began::Away { typing, front };
        assert_eq!(began(renewed), Some(away), "of itself");
    }
    for stays in [Ended::Left, Ended::Stopped, Ended::Lost] {
        assert_eq!(stays.starts_another(), None, "{stays:?} started one");
    }
}

#[test]
fn a_window_s_end_is_weighed_for_the_journal_by_whether_he_asked_for_it() {
    let went = |code, said: &str| {
        Ok(Ended::Went {
            code,
            said: said.to_owned(),
        })
    };
    let ends: [(io::Result<Ended>, Weight, &str); 11] = [
        (Ok(Ended::Left), Weight::Said, "he closed it"),
        (Ok(Ended::Again), Weight::Said, "he started it again"),
        (
            Ok(Ended::Renewed {
                typing: true,
                front: false,
            }),
            Weight::Said,
            "it started again by itself, a newer one installed and its terminal out of focus five \
             minutes",
        ),
        (
            Ok(Ended::Renewed {
                typing: false,
                front: true,
            }),
            Weight::Said,
            "it started again by itself, a newer one installed and nothing of his in fifteen \
             minutes",
        ),
        (Ok(Ended::Stopped), Weight::Said, "a signal stopped it"),
        (
            Ok(Ended::Lost),
            Weight::Failed,
            "its terminal could no longer be read",
        ),
        (
            Ok(Ended::Broke),
            Weight::Failed,
            "one of the ostiole's own threads broke",
        ),
        (
            went(Some(0), "bye"),
            Weight::Said,
            "its join ended with 0, last saying: bye",
        ),
        (
            went(Some(7), "no session answers"),
            Weight::Odd,
            "its join ended with 7, last saying: no session answers",
        ),
        (
            went(None, ""),
            Weight::Odd,
            "its join ended by a signal, last saying: ",
        ),
        (
            Err(io::Error::other("no terminal")),
            Weight::Failed,
            "it couldn't be held: no terminal",
        ),
    ];
    for (ended, weight, how) in ends {
        assert_eq!(
            journalled(&ended),
            (weight, how.to_owned()),
            "for {ended:?}"
        );
    }
}
