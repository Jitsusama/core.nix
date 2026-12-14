//! The next cell that needs him, by how long each has waited.

use crossterm::event::KeyEventKind;

use super::*;

#[test]
fn alt_n_inside_a_cell_opens_the_next_that_needs_him_with_the_keys_the_window_s() {
    let mut opened = opened_in(ONCE, (60, 15));
    opened.until("ready");
    opened.gives();
    let pressed = Instant::now() + Duration::from_secs(60);
    opened.struck_at(KeyCode::Char('n'), KeyModifiers::ALT, pressed);
    assert_eq!(
        opened.asked(),
        ["join MIRROR"],
        "the chord asked for no cell"
    );
    said_in_normal(&opened, "opening The Mirror Builds");
    opened.hears_joined("MIRROR", TWICE);
    opened.until("the mirror");
    shows_in_normal(&opened, "MIRROR");
    // Nothing typed reaches the cell opened until he gives it the
    // keys: a Return here would answer what he hasn't read.
    let read = pressed + Duration::from_secs(60);
    opened.struck_at(KeyCode::Char('n'), KeyModifiers::ALT, read);
    said_in_normal(&opened, "no other cell needs you");
    assert_eq!(
        opened.asked(),
        [""; 0],
        "the chord asked the node of no cell"
    );
    opened.pressed_at(KeyCode::Char('i'), read + Duration::from_secs(1));
    typed_at(&mut opened, "x", read + Duration::from_secs(2));
    typed_at(&mut opened, "y", read + Duration::from_secs(3));
    opened.until("got [x][y]");
}

#[test]
fn alt_n_goes_on_from_a_cell_he_didn_t_name_that_has_yet_to_draw() {
    let mut opened = came_in("sleep 30", (60, 15), Came::Needing);
    let late = Instant::now() + Duration::from_secs(60);
    opened.struck_at(KeyCode::Char('n'), KeyModifiers::ALT, late);
    assert_eq!(
        opened.asked(),
        ["join MIRROR"],
        "the chord was nobody's at a cell with nothing drawn"
    );
    assert_eq!(opened.window.modes.mode, Mode::Normal);
}

/// What the line under a window fourteen rows high says at its
/// right while the keys are the cell's.
fn at_rest(opened: &Opened) -> String {
    at_right(&opened.rows()[13]).to_owned()
}

#[test]
fn next_goes_round_to_no_cell_it_was_just_refused_and_the_line_counts_it_still() {
    let chord = (KeyCode::Char('n'), KeyModifiers::ALT);
    let mut opened = opened_in(ONCE, (60, 15));
    opened.until("ready");
    opened.gives();
    assert_eq!(at_rest(&opened), "W 1");
    let pressed = Instant::now() + Duration::from_secs(60);
    opened.struck_at(chord.0, chord.1, pressed);
    assert_eq!(opened.asked(), ["join MIRROR"], "the chord asked for it");
    opened.hears_refused("MIRROR");
    // Pressed again with nothing of his between, it goes round to
    // no cell it was just refused: the node is asked nothing.
    opened.struck_at(chord.0, chord.1, pressed + Duration::from_secs(60));
    assert_eq!(
        opened.asked(),
        [""; 0],
        "next asked again for the one cell that had just refused"
    );
    said_in_normal(&opened, "can't open any other cell that needs you");
    // With the keys the cell's again the mirror is counted still:
    // it needs him, whether or not it could be opened.
    opened.pressed_at(KeyCode::Char('i'), pressed + Duration::from_secs(120));
    assert_eq!(at_rest(&opened), "W 1");
    // The key still asks, and a cell that opens is shut no more.
    opened.struck_at(chord.0, chord.1, pressed + Duration::from_secs(180));
    assert_eq!(opened.asked(), ["join MIRROR"], "he asked for it anew");
    opened.hears_joined("MIRROR", TWICE);
    opened.until("the mirror");
    assert_eq!(
        opened.window.shut, [""; 0],
        "a cell that opened is still held to be one that can't"
    );
}

#[test]
fn next_asks_again_for_a_cell_refused_once_he_has_pressed_any_other_key() {
    let chord = (KeyCode::Char('n'), KeyModifiers::ALT);
    let mut opened = opened_in(ONCE, (60, 15));
    opened.until("ready");
    let mut at = Instant::now() + Duration::from_secs(60);
    opened.struck_at(chord.0, chord.1, at);
    assert_eq!(opened.asked(), ["join MIRROR"], "the chord asked for it");
    opened.hears_refused("MIRROR");
    // Escape in Normal does nothing the window acts on, and is
    // something else he did all the same: the cell may open now.
    at += Duration::from_secs(60);
    opened.pressed_at(KeyCode::Esc, at);
    at += Duration::from_secs(60);
    opened.struck_at(chord.0, chord.1, at);
    assert_eq!(
        opened.asked(),
        ["join MIRROR"],
        "next asked nothing after another key of his"
    );
    opened.hears_refused("MIRROR");
    // A key let go is nothing he did, and the leader pressed
    // before its n is no other key: asked for by the two, the
    // cell just refused isn't asked for again.
    at += Duration::from_secs(60);
    let let_go = KeyEvent::new_with_kind(KeyCode::Esc, KeyModifiers::NONE, KeyEventKind::Release);
    let heard = Told::Terminal(Event::Key(let_go), at);
    opened.window.hear(heard).expect("it hears");
    opened.pressed_at(KeyCode::Char(' '), at);
    opened.pressed_at(KeyCode::Char('n'), at);
    assert_eq!(
        opened.asked(),
        [""; 0],
        "the leader's n asked again for the cell that had just refused"
    );
    said_in_normal(&opened, "can't open any other cell that needs you");
}

#[test]
fn next_says_none_needs_him_once_the_cell_it_was_refused_needs_him_no_more() {
    let chord = (KeyCode::Char('n'), KeyModifiers::ALT);
    let mut opened = opened_in(ONCE, (60, 15));
    opened.until("ready");
    let pressed = Instant::now() + Duration::from_secs(60);
    opened.struck_at(chord.0, chord.1, pressed);
    assert_eq!(opened.asked(), ["join MIRROR"], "the chord asked for it");
    opened.hears_refused("MIRROR");
    let moving = json!([says("MIRROR", "The Mirror Builds", "moving")]);
    let heard = Told::Node(Heard::Answer(json!({"changed": moving})));
    opened.window.hear(heard).expect("it hears");
    opened.struck_at(chord.0, chord.1, pressed + Duration::from_secs(60));
    assert_eq!(
        opened.asked(),
        [""; 0],
        "next asked for a cell that needs nothing"
    );
    said_in_normal(&opened, "no other cell needs you");
}

#[test]
fn the_waits_are_asked_as_who_needs_him_changes_and_the_list_is_laid_by_them() {
    let mut opened = opened_in(ONCE, (80, 15));
    opened.until("ready");
    opened.gives();
    // What it opened on was read before it opened.
    assert_eq!(opened.read(), [""; 0], "it asked for waits it was given");
    assert_eq!(at_rest(&opened), "W 1");
    let more = [
        says("GATE01", "Gate on a Room", "needs-you"),
        says("NEARBY", "lanes Are Woven", "needs-you"),
    ];
    node_says(&mut opened, &more);
    assert_eq!(opened.read(), ["GATE01 MIRROR NEARBY"]);
    // The line counts all three, which no answer of the node's
    // on how long each has waited changes.
    let others = "W 3";
    assert_eq!(at_rest(&opened), others);
    // A turn taken begins no wait and ends none.
    let turn = [json!({"key": "cell:MIRROR",
        "usage": {"last_turn": "2026-12-08T11:59:00.000Z"}})];
    node_says(&mut opened, &turn);
    assert_eq!(opened.read(), [""; 0], "a turn taken asked for the waits");
    let (mirror, gate, lanes) = (since("09:30:00"), since("10:00:00"), since("11:48:30"));
    let three = [
        ("MIRROR", &*mirror),
        ("GATE01", &*gate),
        ("NEARBY", &*lanes),
    ];
    opened.waits(&three);
    assert_eq!(at_rest(&opened), others);
    // A cell that titles itself anew has waited no less.
    let titled = [json!({"key": "cell:MIRROR",
        "title": "\u{3c0} - The Mirror Built - world"})];
    node_says(&mut opened, &titled);
    assert_eq!(opened.read(), [""; 0], "a title asked for the waits");
    assert_eq!(at_rest(&opened), others);
    // He answers the gate and it comes to need him again: the wait
    // read for it ended, so the three aren't read until the node
    // says since when it has waited now, though they are the
    // three the waits held were read for.
    node_says(&mut opened, &[says("GATE01", "Gate on a Room", "quiet")]);
    assert_eq!(opened.read(), ["MIRROR NEARBY"]);
    assert_eq!(at_rest(&opened), "W 2");
    node_says(
        &mut opened,
        &[says("GATE01", "Gate on a Room", "needs-you")],
    );
    assert_eq!(opened.read(), ["GATE01 MIRROR NEARBY"]);
    assert_eq!(at_rest(&opened), others);
    opened.waits(&three);
    assert_eq!(at_rest(&opened), others);
    // Another comes to need him. An answer for the three asked
    // before is old, and one that gives nothing leaves them unread
    // and is asked for again as the cells next change.
    let before = cells::wants(&opened.window.held);
    node_says(&mut opened, &[says("ZONES1", "Zones Open", "needs-you")]);
    assert_eq!(opened.read(), ["GATE01 MIRROR NEARBY ZONES1"]);
    let now = cells::wants(&opened.window.held);
    for answered in [
        Answered::Waited(before, Some(Waits::new())),
        Answered::Waited(now, None),
    ] {
        opened.window.hear(Told::Reach(answered)).expect("it hears");
        assert_eq!(at_rest(&opened), "W 4");
    }
    node_says(&mut opened, &turn);
    assert_eq!(opened.read(), ["GATE01 MIRROR NEARBY ZONES1"]);
    let zones = since("08:00:00");
    let four = [three[0], three[1], three[2], ("ZONES1", &*zones)];
    opened.waits(&four);
    assert_eq!(at_rest(&opened), "W 4");
    // The list is in the order they have waited, each row saying
    // how long.
    opened.finds();
    let rows = opened.rows();
    let first = rows.iter().position(|row| row.contains("Zones Open"));
    let first = first.expect("the one that has waited longest is listed");
    let listed = [
        ("Zones Open", "4 h  ZONES1"),
        ("The Mirror Built", "2 h  MIRROR"),
        ("Gate on a Room", "2 h  GATE01"),
        ("lanes Are Woven", "11 min  NEARBY"),
    ];
    for (row, (name, waited)) in rows[first..].iter().zip(listed) {
        assert!(
            row.contains(name) && row.trim_end().ends_with(waited),
            "{row:?} isn't {name}, waited {waited}"
        );
    }
}

#[test]
fn a_finder_floated_before_the_waits_are_read_says_so_and_is_laid_by_them_once_they_are() {
    let mut opened = opened_in(ONCE, (80, 15));
    opened.until("ready");
    let more = [
        says("GATE01", "Gate on a Room", "needs-you"),
        says("NEARBY", "lanes Are Woven", "needs-you"),
    ];
    node_says(&mut opened, &more);
    opened.finds();
    let row = |opened: &Opened, name: &str| -> (usize, String) {
        let rows = opened.rows();
        let at = rows.iter().position(|row| row.contains(name));
        let at = at.unwrap_or_else(|| panic!("no row lists {name}"));
        (at, rows[at].trim_end().to_owned())
    };
    let three = [
        ("lanes Are Woven", "NEARBY"),
        ("Gate on a Room", "GATE01"),
        ("The Mirror Builds", "MIRROR"),
    ];
    for (name, address) in three {
        let (_, said) = row(&opened, name);
        assert!(
            said.ends_with(&format!("not read yet  {address}")),
            "{said:?} says a wait, or nothing, of one not read"
        );
    }
    // The node answers under the list: the lanes have waited
    // longest and the mirror least, which by name is last too, so
    // by name alone the gate would be first.
    let (lanes, gate, mirror) = (since("09:00:00"), since("10:00:00"), since("11:00:00"));
    opened.waits(&[
        ("NEARBY", &*lanes),
        ("GATE01", &*gate),
        ("MIRROR", &*mirror),
    ]);
    let (first, _) = row(&opened, three[0].0);
    for (below, ((name, address), waited)) in
        three.into_iter().zip(["3 h", "2 h", "1 h"]).enumerate()
    {
        let (at, said) = row(&opened, name);
        assert_eq!(at, first + below, "{name} isn't where its wait puts it");
        assert!(
            said.ends_with(&format!("{waited}  {address}")),
            "{said:?} doesn't say {name} waited {waited}"
        );
    }
    // The gate is answered and comes to need him again under the
    // list: the wait read for it ended, so its row says none of
    // it, and the rows whose waits go on say them still.
    node_says(&mut opened, &[says("GATE01", "Gate on a Room", "quiet")]);
    node_says(
        &mut opened,
        &[says("GATE01", "Gate on a Room", "needs-you")],
    );
    for (name, waited) in [
        ("Gate on a Room", "not read yet  GATE01"),
        ("lanes Are Woven", "3 h  NEARBY"),
    ] {
        let (_, said) = row(&opened, name);
        assert!(said.ends_with(waited), "{said:?} isn't {name}, {waited}");
    }
}

#[test]
fn next_goes_to_the_cell_that_has_waited_longest_and_on_round_them() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    let more = [
        says("GATE01", "Gate on a Room", "needs-you"),
        says("NEARBY", "lanes Are Woven", "needs-you"),
        says("ZONES1", "Zones Open", "needs-you"),
    ];
    node_says(&mut opened, &more);
    // By name they go the gate, the lanes, the mirror, the zones;
    // the lanes have waited longest and the mirror least, and the
    // zones' session says no time.
    let (lanes, gate, mirror) = (since("09:00:00"), since("10:00:00"), since("11:00:00"));
    opened.waits(&[
        ("NEARBY", &*lanes),
        ("GATE01", &*gate),
        ("MIRROR", &*mirror),
    ]);
    let goes = |opened: &mut Opened, next: &str| {
        opened.leads('n');
        assert_eq!(opened.asked(), [format!("join {next}")]);
        opened.hears_joined(next, &format!("echo at {next}; sleep 30"));
        opened.until(&format!("at {next}"));
    };
    // From the gate, shown, on to the mirror, the one that says no
    // time and round to the lanes.
    for next in ["MIRROR", "ZONES1", "NEARBY", "GATE01"] {
        goes(&mut opened, next);
    }
    // He answers the gate, which then waits no more: from it next
    // goes to the one that has waited longest, not on to the mirror,
    // nor to the zones for being named after it.
    node_says(&mut opened, &[says("GATE01", "Gate on a Room", "quiet")]);
    opened.waits(&[("NEARBY", &*lanes), ("MIRROR", &*mirror)]);
    goes(&mut opened, "NEARBY");
}

#[test]
fn next_goes_round_those_that_need_him_and_the_line_counts_the_others_over_each() {
    let chord = (KeyCode::Char('n'), KeyModifiers::ALT);
    let mut opened = opened_in(ONCE, (60, 15));
    opened.until("ready");
    opened.gives();
    // Three need him, this one among them. By name they go Gate on
    // a Room, Lanes Are Woven, The Mirror Builds; by address, or as
    // the node holds them, the mirror comes before the lanes.
    let more = json!([
        says("GATE01", "Gate on a Room", "needs-you"),
        says("NEARBY", "lanes Are Woven", "needs-you"),
    ]);
    let heard = Told::Node(Heard::Answer(json!({"changed": more})));
    opened.window.hear(heard).expect("it hears");
    // None says since when it has waited, so by name they go.
    opened.waits(&[]);
    let others = "W 3";
    assert_eq!(at_rest(&opened), others);
    let mut at = Instant::now();
    for (place, next) in [(2, "NEARBY"), (3, "MIRROR")] {
        at += Duration::from_secs(60);
        opened.struck_at(chord.0, chord.1, at);
        assert_eq!(
            opened.asked(),
            [format!("join {next}")],
            "next from the place before {place}"
        );
        opened.hears_joined(next, &format!("echo at {next}; sleep 30"));
        opened.until(&format!("at {next}"));
        at += Duration::from_secs(60);
        opened.pressed_at(KeyCode::Char('i'), at);
        assert_eq!(
            at_rest(&opened),
            others,
            "the others said over {next}, which next went on to"
        );
    }
}

#[test]
fn a_cell_that_needs_him_says_what_it_asks_as_it_is_opened_until_his_next_key() {
    let chord = (KeyCode::Char('n'), KeyModifiers::ALT);
    let mut opened = opened_in(ONCE, (80, 15));
    opened.until("ready");
    opened.gives();
    // Two others need him: the lanes ask in words, over two lines,
    // and the mirror says nothing of what it asks.
    let mut lanes = says("NEARBY", "lanes Are Woven", "needs-you");
    lanes["asks"] = json!("Weave them now,\nor after the gate?");
    node_says(&mut opened, &[lanes]);
    opened.waits(&[]);
    let mut at = Instant::now() + Duration::from_secs(60);
    opened.struck_at(chord.0, chord.1, at);
    assert_eq!(opened.asked(), ["join NEARBY"]);
    opened.hears_joined("NEARBY", "echo at NEARBY; sleep 30");
    opened.until("at NEARBY");
    said_in_normal(&opened, "Weave them now, or after the gate?");
    // It's a note: his next key has read it, and the line says
    // what it says of the cells again.
    at += Duration::from_secs(60);
    opened.pressed_at(KeyCode::Char('i'), at);
    assert_eq!(at_rest(&opened), "W 2");
    // A cell whose ask the node holds no words for says none.
    at += Duration::from_secs(60);
    opened.struck_at(chord.0, chord.1, at);
    assert_eq!(opened.asked(), ["join MIRROR"]);
    opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
    opened.until("at MIRROR");
    let line = &opened.rows()[13];
    assert!(in_normal(&opened), "the keys aren't the window's: {line:?}");
    assert_eq!(at_right(line), "W 2");
}

/// Twice in a quarter of an hour (14 December 2026) he came to a
/// cell that waited on him and typed his answer with the keys
/// still the window's: its first letters went to chords that are
/// not here. The row names the key that types to the cell after
/// what the cell asks as he comes to it. A key refused over it
/// says what his editor says, as it did, with nothing after it.
#[test]
fn a_cell_that_waits_on_him_names_the_key_that_types_to_it_as_he_comes_to_it() {
    let types = "i types to the cell";
    let mut opened = opened_in(ONCE, (80, 15));
    opened.until("ready");
    opened.gives();
    let mut lanes = says("NEARBY", "lanes Are Woven", "needs-you");
    lanes["asks"] = json!("Weave them now?");
    node_says(&mut opened, &[lanes]);
    opened.waits(&[]);
    let mut at = Instant::now() + Duration::from_secs(60);
    opened.struck_at(KeyCode::Char('n'), KeyModifiers::ALT, at);
    opened.hears_joined(
        "NEARBY",
        "echo at NEARBY; read -r a; echo got [$a]; sleep 30",
    );
    opened.until("at NEARBY");
    let asks = format!("Weave them now? \u{b7} {types}");
    assert_eq!(under(&opened), asks, "the ask as he comes to its cell");
    // A letter that would change the page, and a chord that is
    // none of the window's: each says what it said, and no more.
    let unchanged = "E21: Cannot make changes, 'modifiable' is off";
    for (keys, said) in [("x", unchanged), ("dx", "d x not here")] {
        for letter in keys.chars() {
            at += Duration::from_secs(1);
            opened.pressed_at(KeyCode::Char(letter), at);
        }
        assert_eq!(under(&opened), said, "what {keys} is refused with");
        assert!(in_normal(&opened), "{keys} took the keys from the window");
    }
    // And the key named does type to the cell.
    at += Duration::from_secs(1);
    opened.pressed_at(KeyCode::Char('i'), at);
    typed_at(&mut opened, "now", at + Duration::from_secs(1));
    opened.until("got [now]");
}

/// Both times the cell's ask was longer than his window had room
/// for beside the key's name (56 squares and over 120, in a window
/// of 74), so the row said the ask and named no key. It is the
/// ask that is cut, at a whole word, and the key is named whatever
/// the ask's length.
#[test]
fn an_ask_too_long_for_the_row_is_cut_and_the_key_that_types_still_named() {
    let cut = "Shall I land the change that renames the three old\u{2026}";
    let asks = format!("{cut} \u{b7} i types to the cell");
    assert_eq!(
        asked_at_length(74),
        asks,
        "a long ask as he comes to its cell"
    );
}

/// A window with room for under sixteen squares of the ask beside
/// the key's name says the ask alone, as it did: what the cell
/// wants of him came first.
#[test]
fn a_window_too_narrow_for_an_ask_and_the_key_says_the_ask_alone() {
    let least = "Shall I land\u{2026} \u{b7} i types to the cell";
    assert_eq!(
        asked_at_length(38),
        least,
        "with sixteen squares for the ask"
    );
    let alone = "Shall I land the change that renames\u{2026}";
    assert_eq!(
        asked_at_length(37),
        alone,
        "with fifteen squares for the ask"
    );
}

/// What the row under the line says as he comes to a cell whose ask
/// is far longer than a window of `columns` has room for.
fn asked_at_length(columns: u16) -> String {
    let mut opened = opened_in(ONCE, (columns, 15));
    opened.until("ready");
    opened.gives();
    let mut lanes = says("NEARBY", "lanes Are Woven", "needs-you");
    lanes["asks"] = json!(
        "Shall I land the change that renames the three old words across the node, \
         the launcher and the map, or hold it for your read?"
    );
    node_says(&mut opened, &[lanes]);
    opened.waits(&[]);
    let at = Instant::now() + Duration::from_secs(60);
    opened.struck_at(KeyCode::Char('n'), KeyModifiers::ALT, at);
    opened.hears_joined("NEARBY", "echo at NEARBY; sleep 30");
    opened.until("at NEARBY");
    under(&opened)
}
