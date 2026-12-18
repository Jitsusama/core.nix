//! The clipboard pasted and put into a cell.

use crossterm::event::KeyEventKind;

use super::*;

mod keyed;

/// Has the node's watch of its cells say the gate runs on
/// `machine`: its record field for field as a node said a
/// session's cell on 12 December 2026, which names its machine,
/// never says whether that is the node's own, and comes with no
/// session's record beside it.
fn the_gate_runs_on(opened: &mut Opened, machine: &str) {
    let cell = json!({"key": "cell:GATE01", "kind": "cell", "type": "session",
        "name": "GATE01", "title": "π - Gate on a Room - core.nix", "id": "s1",
        "standing": "moving", "machine": machine, "cwd": "/home/joel/src/core.nix",
        "heard": 1_797_085_628_185_i64, "networks": ["repo.core-nix"],
        "quest": "QEST-20261212-GATE01", "since": "2026-12-12T01:34:04.26Z",
        "usage": {"last_turn": "2026-12-12T14:27:08.181Z"}});
    let heard = Told::Node(Heard::Answer(json!({"changed": [cell]})));
    opened.window.hear(heard).expect("it hears");
}

/// Has the node say it runs on the wren and the gate's session on
/// another machine, and this window run on a desk whose clipboard
/// it can read.
fn runs_afar_from_a_desk(opened: &mut Opened) {
    the_gate_runs_on(opened, "kes\u{1b}trel\n");
    opened.window.clipboard.here = crossing::here::Here::named("wren");
    opened.window.clipboard.with = Ok("reads-it");
}

/// Ctrl+V as the window's terminal says it, pressed, held on
/// or let go.
fn ctrl_v(opened: &mut Opened, kind: KeyEventKind) {
    let mut key = KeyEvent::new(KeyCode::Char('v'), KeyModifiers::CONTROL);
    key.kind = kind;
    let heard = Told::Terminal(Event::Key(key), Instant::now());
    opened.window.hear(heard).expect("it hears");
}

/// What the clipboard's thread says it held for a cell.
fn held_for(opened: &mut Opened, address: &str, held: Result<clipboard::Held, String>) {
    let address = address.to_owned();
    let read = clipboard::Read { address, held };
    opened.window.hear(Told::Pasted(read)).expect("it hears");
}

/// A cell that says the first `count` bytes it is sent, each by
/// its number: Ctrl+V is 026 and x is 170.
fn says_its_bytes(count: u8) -> String {
    let says = format!("dd bs=1 count={count} 2>/dev/null | od -An -to1");
    format!("stty raw -echo; echo ready; {says}; sleep 30")
}

#[test]
fn ctrl_v_over_a_cell_afar_is_the_window_s_with_a_clipboard_to_read_or_none() {
    let mut opened = opened(&says_its_bytes(2));
    opened.until("ready");
    opened.gives();
    runs_afar_from_a_desk(&mut opened);
    // Over a cell on another machine it is the window's, pressed
    // once however long it is held, and the clipboard here is
    // asked for by the cell he pressed it over.
    for kind in [
        KeyEventKind::Press,
        KeyEventKind::Repeat,
        KeyEventKind::Release,
    ] {
        ctrl_v(&mut opened, kind);
    }
    let asked: Vec<clipboard::Ask> = opened.copied.try_iter().collect();
    let (with, address, times) = ("reads-it", "GATE01".to_owned(), 1);
    let ask = clipboard::Ask {
        with,
        address,
        times,
    };
    assert_eq!(asked, [ask]);
    assert_eq!(opened.window.modes.note, None, "a key taken said something");
    // On no desk there is none to read, and pi on that machine
    // would read one he never copied to: the key is the window's
    // still, and the row says nothing was pasted and why.
    opened.window.clipboard.with = Err(clipboard::Unread::Desk);
    ctrl_v(&mut opened, KeyEventKind::Press);
    let unread = "the ostiole reads no clipboard where it runs";
    notes(&opened, &["nothing pasted", unread]);
    opened.type_in("xx");
    let (rows, _) = opened.until("170");
    let heard = rows.iter().any(|row| row.trim() == "170 170");
    assert!(heard, "the cell heard the key the window took: {rows:?}");
    assert_eq!(opened.copied.try_iter().count(), 0, "a clipboard was read");
}

/// What the row says after «nothing pasted» in a window run
/// through ssh: why, and what puts words in all the same.
const OVER_SSH: [&str; 2] = [
    "over ssh the ostiole can't read the clipboard you copied to",
    "your terminal's own paste puts words in while the cell has the keys",
];

#[test]
fn ctrl_v_through_ssh_is_the_window_s_over_any_cell_and_says_why_nothing_was_pasted() {
    let mut opened = opened(&says_its_bytes(1));
    opened.until("ready");
    opened.gives();
    // Through ssh the cell beside the window runs on a machine he
    // isn't at too, whichever the node says is its own or before
    // it has said: pi's own paste there reads a clipboard he never
    // copied to, and did nothing unsaid.
    opened.window.clipboard.with = Err(clipboard::Unread::Ssh);
    for kind in [
        KeyEventKind::Press,
        KeyEventKind::Repeat,
        KeyEventKind::Release,
    ] {
        ctrl_v(&mut opened, kind);
    }
    notes(&opened, &["nothing pasted", OVER_SSH[0], OVER_SSH[1]]);
    assert_eq!(opened.copied.try_iter().count(), 0, "a clipboard was read");
    // Held on or let go, it says nothing again.
    opened.window.modes.note = None;
    ctrl_v(&mut opened, KeyEventKind::Repeat);
    ctrl_v(&mut opened, KeyEventKind::Release);
    let note = opened.window.modes.note.take();
    assert_eq!(note, None, "a key held on or let go said it again");
    opened.type_in("x");
    let (rows, _) = opened.until("170");
    let heard = rows.iter().any(|row| row.trim() == "170");
    assert!(heard, "the cell heard the key the window took: {rows:?}");
}

#[test]
fn ctrl_v_on_no_desk_over_a_cell_on_this_machine_is_the_cell_s_own_key_unsaid() {
    let mut opened = opened(&says_its_bytes(1));
    opened.until("ready");
    opened.gives();
    // No Wayland desktop and no ssh, a cell the node says runs
    // beside it: pi's own paste reads the clipboard he copied to.
    the_gate_runs_on(&mut opened, "wren");
    opened.window.clipboard.here = crossing::here::Here::named("wren");
    opened.window.clipboard.with = Err(clipboard::Unread::Desk);
    ctrl_v(&mut opened, KeyEventKind::Press);
    opened.until("026");
    assert_eq!(
        opened.window.modes.note, None,
        "a key sent on said something"
    );
}

#[test]
fn ctrl_v_over_a_cell_on_this_machine_reads_no_clipboard_and_reaches_the_cell() {
    let mut opened = opened(&says_its_bytes(1));
    opened.until("ready");
    opened.gives();
    // A desk with a clipboard, and a cell whose record names
    // the machine the node says is its own, each with bytes a
    // name on one line doesn't hold: the two are laid alike.
    runs_afar_from_a_desk(&mut opened);
    opened.window.clipboard.here = crossing::here::Here::named(" wr\u{1b}en\n");
    the_gate_runs_on(&mut opened, "wren\r\n");
    ctrl_v(&mut opened, KeyEventKind::Press);
    opened.until("026");
    assert_eq!(opened.copied.try_iter().count(), 0, "a clipboard was read");
}

#[test]
fn until_the_node_says_which_machine_is_its_own_no_cell_is_taken_as_afar() {
    let mut opened = opened(&says_its_bytes(2));
    opened.until("ready");
    opened.gives();
    // The cell's record names another machine, and the node has
    // yet to say which is its own: the key is the cell's.
    runs_afar_from_a_desk(&mut opened);
    opened.window.clipboard.here = crossing::here::Here::default();
    ctrl_v(&mut opened, KeyEventKind::Press);
    // A picture `p` read then is sent nowhere, and the row says
    // that, not that the cell runs here.
    let (ends, bytes) = ("png", b"\x89PNG\r\n\x1a\n".to_vec());
    let picture = || clipboard::Held::Picture {
        ends,
        bytes: bytes.clone(),
    };
    held_for(&mut opened, "GATE01", Ok(picture()));
    let unsaid = "the node hasn't said yet which machine this one is";
    notes(
        &opened,
        &["nothing pasted", unsaid, "Ctrl+V sends it again"],
    );
    // A node that refused to list its machines never will say:
    // the key stays the cell's, and the row says no key mends it.
    opened.window.clipboard.here = crossing::here::Here::unlisted();
    ctrl_v(&mut opened, KeyEventKind::Press);
    let (rows, _) = opened.until("026 026");
    let heard = rows.iter().any(|row| row.trim() == "026 026");
    assert!(heard, "the cell heard other than the key twice: {rows:?}");
    assert_eq!(opened.copied.try_iter().count(), 0, "a clipboard was read");
    held_for(&mut opened, "GATE01", Ok(picture()));
    let unsaid = "the node doesn't say which machine this one is";
    let unmended = "nothing you do here mends it";
    notes(&opened, &["nothing pasted", unsaid, unmended]);
    assert_eq!(opened.sent.try_iter().count(), 0, "a picture was sent");
}

#[test]
fn a_cell_whose_record_names_no_machine_is_taken_as_beside_the_portal() {
    let mut opened = opened(&says_its_bytes(1));
    opened.until("ready");
    opened.gives();
    // A desk with a clipboard, a node that has said which machine
    // is its own, and the cell as the window began with it: its
    // record names no machine, as a team's doesn't.
    opened.window.clipboard.here = crossing::here::Here::named("wren");
    opened.window.clipboard.with = Ok("reads-it");
    ctrl_v(&mut opened, KeyEventKind::Press);
    opened.until("026");
    assert_eq!(opened.copied.try_iter().count(), 0, "a clipboard was read");
}

#[test]
fn words_the_clipboard_held_are_pasted_into_the_cell_he_pressed_ctrl_v_over() {
    let mut opened = opened("echo ready; read -r a; echo got [$a]; sleep 30");
    opened.until("ready");
    opened.gives();
    runs_afar_from_a_desk(&mut opened);
    ctrl_v(&mut opened, KeyEventKind::Press);
    let words = clipboard::Held::Words("one \u{1b}two\n".to_owned());
    held_for(&mut opened, "GATE01", Ok(words));
    opened.until("got [one two]");
    assert_eq!(
        opened.window.modes.note, None,
        "a paste that went said something"
    );
}

#[test]
fn a_paste_that_puts_nothing_in_the_cell_says_why_under_the_bar() {
    let mut opened = opened("echo ready; read -r a; echo got [$a]; sleep 30");
    opened.until("ready");
    opened.gives();
    runs_afar_from_a_desk(&mut opened);
    // A picture that didn't reach the cell's machine says why,
    // in the words of the thread that carried it, and what
    // could be done is a part a row this narrow leaves out.
    let (afar, again) = ("the picture wasn't taken in 33 s", "Ctrl+V sends it again");
    held_for(&mut opened, "GATE01", Err(format!("{afar}; {again}")));
    notes(&opened, &["nothing pasted", afar, again]);
    assert_eq!(
        under(&opened).trim(),
        format!("nothing pasted \u{b7} {afar}"),
        "the row under the bar"
    );
    // Another's words passed on in a why stay whole, whatever
    // they hold: only what follows the last `; ` is parted.
    let (refused, unmended) = (
        "its machine refused it: \"no room; say `df`\"",
        "nothing you do here mends it",
    );
    held_for(&mut opened, "GATE01", Err(format!("{refused}; {unmended}")));
    notes(&opened, &["nothing pasted", refused, unmended]);
    // Nothing copied is said as his editor says it.
    held_for(&mut opened, "GATE01", Ok(clipboard::Held::Nothing));
    notes(&opened, &["E353: Nothing in register +"]);
    // A clipboard that couldn't be read says why.
    let why = "the clipboard hadn't answered in 5 s";
    held_for(&mut opened, "GATE01", Err(why.to_owned()));
    notes(&opened, &["nothing pasted", why]);
    // Words read for a cell he has since left are pasted into no
    // other: the cell shown never hears them.
    let words = || Ok(clipboard::Held::Words("stray\n".to_owned()));
    held_for(&mut opened, "MIRROR", words());
    notes(
        &opened,
        &["nothing pasted", "MIRROR is no longer the cell shown"],
    );
    // A thread that has gone is said, since it reads nothing.
    let (gone, _) = mpsc::channel();
    opened.window.clipboard.asks = gone;
    ctrl_v(&mut opened, KeyEventKind::Press);
    let gone = "the thread that reads the clipboard has gone";
    notes(&opened, &["nothing pasted", gone]);
    // None of it reached the cell, which still waits on a line.
    opened.type_in("kept");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    opened.until("got [kept]");
}

#[test]
fn a_picture_the_clipboard_held_is_sent_to_the_cell_s_machine_and_its_path_pasted() {
    let mut opened = opened("echo ready; read -r a; echo got [$a]; sleep 30");
    opened.until("ready");
    opened.gives();
    runs_afar_from_a_desk(&mut opened);
    let (ends, bytes) = ("png", b"\x89PNG\r\n\x1a\n".to_vec());
    let picture = || clipboard::Held::Picture {
        ends,
        bytes: bytes.clone(),
    };
    // It is sent for the session of the cell he pressed over,
    // to the machine the node names on one line, and the row
    // under the bar says it is on its way and to which.
    held_for(&mut opened, "GATE01", Ok(picture()));
    let asked: Vec<crossing::Ask> = opened.sent.try_iter().collect();
    let sent = crossing::Ask {
        address: "GATE01".to_owned(),
        session: "s1".to_owned(),
        machine: "kestrel".to_owned(),
        ends,
        bytes: bytes.clone(),
    };
    assert_eq!(asked, [sent]);
    let sending = "sending the picture to kestrel";
    notes(&opened, &[sending]);
    assert_eq!(under(&opened).trim(), sending, "the row");
    // The path it lies at there is typed as pi's paste types
    // one, and the row says no more that it is on its way.
    let lies = "/tmp/pi-pasted/s1/pi-clipboard-0c9d8b2e.png";
    held_for(
        &mut opened,
        "GATE01",
        Ok(clipboard::Held::Words(lies.to_owned())),
    );
    assert_eq!(opened.window.modes.note, None, "it still says it is sent");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    opened.until(&format!("got [{lies}]"));
    // A picture for a cell he has since left is sent nowhere.
    held_for(&mut opened, "MIRROR", Ok(picture()));
    notes(
        &opened,
        &["nothing pasted", "MIRROR is no longer the cell shown"],
    );
    // Nor is one where the thread has gone.
    let (gone, _) = mpsc::channel();
    opened.window.clipboard.sends = gone;
    held_for(&mut opened, "GATE01", Ok(picture()));
    let gone = "the thread that sends a picture has gone";
    notes(&opened, &["nothing pasted", gone, ":restart starts it"]);
    assert_eq!(opened.sent.try_iter().count(), 0, "a picture was sent");
}

#[test]
fn the_machine_a_picture_goes_to_is_named_on_the_row_whole_or_not_at_all() {
    let mut opened = opened("echo ready; sleep 30");
    opened.until("ready");
    opened.gives();
    runs_afar_from_a_desk(&mut opened);
    let (ends, bytes) = ("png", b"\x89PNG\r\n\x1a\n".to_vec());
    // The window is 60 squares wide and the words before the name
    // take 23 of them. A name the row has no room for is left off
    // it whole, never said by half, since half a machine's name
    // may be another's: the row still says the picture is on its
    // way, and it is sent to the machine by its whole name.
    for (letters, fits) in [(37, true), (38, false), (300, false)] {
        let name: String = "wren-".chars().cycle().take(letters).collect();
        the_gate_runs_on(&mut opened, &name);
        let picture = clipboard::Held::Picture {
            ends,
            bytes: bytes.clone(),
        };
        held_for(&mut opened, "GATE01", Ok(picture));
        let asked: Vec<crossing::Ask> = opened.sent.try_iter().collect();
        let to: Vec<&str> = asked.iter().map(|ask| &*ask.machine).collect();
        assert_eq!(to, [&*name], "the machine it was sent to");
        let sending = format!("sending the picture to {name}");
        notes(&opened, &[&sending]);
        let row = if fits {
            &*sending
        } else {
            "sending the picture\u{2026}"
        };
        assert_eq!(under(&opened).trim(), row, "a name of {letters} letters");
    }
}

#[test]
fn words_read_once_the_cell_s_record_is_what_he_reads_are_pasted_nowhere() {
    let cell = "echo the gate; read -r a; echo got [$a]; sleep 30";
    let mut opened = recorded_by(cell, "echo all said in $1; sleep 30");
    runs_afar_from_a_desk(&mut opened);
    // He pressed Ctrl+V over the cell, took the keys and asked
    // for its record before the clipboard answered: what he
    // can't see isn't typed into.
    records(&mut opened);
    let words = clipboard::Held::Words("stray\n".to_owned());
    held_for(&mut opened, "GATE01", Ok(words));
    notes(
        &opened,
        &["nothing pasted", "GATE01 is no longer the cell shown"],
    );
    runs(&mut opened, "q");
    back_at_the_gate(&mut opened, ":q");
    opened.gives();
    opened.type_in("kept");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    opened.until("got [kept]");
}

#[test]
fn p_puts_what_is_copied_into_a_cell_on_this_machine_and_normal_is_never_left() {
    let mut opened = opened("echo ready; read -r a; echo got [$a]; sleep 30");
    opened.until("ready");
    // A desk with a clipboard, and a cell nothing says runs on
    // another machine: Ctrl+V would be the cell's own key.
    opened.window.clipboard.with = Ok("reads-it");
    opened.type_in("p");
    assert_eq!(put(&opened), [1], "p asked the clipboard");
    // A count before it puts that often.
    opened.type_in("3p");
    opened.type_in("2P");
    assert_eq!(put(&opened), [3, 2], "a count's puts");
    assert_eq!(opened.window.modes.note, None, "a put said something");
    // Over a selection it is a change, which is said and puts
    // nothing.
    opened.type_in("vp");
    assert_eq!(put(&opened), [0; 0], "a put over a selection");
    notes(&opened, &["E21: Cannot make changes, 'modifiable' is off"]);
    // What the clipboard held reaches the cell as a paste.
    let words = clipboard::Held::Words("one \u{1b}two\n".to_owned());
    held_for(&mut opened, "GATE01", Ok(words));
    opened.until("got [one two]");
    assert_eq!(opened.window.modes.mode, Mode::Normal, "a put left normal");
}

#[test]
fn p_says_why_where_nothing_can_be_put() {
    let cell = "echo the gate; read -r a; echo got [$a]; sleep 30";
    let mut opened = recorded_by(cell, "echo all said in $1; sleep 30");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // On no desk there is no clipboard to read.
    opened.window.clipboard.with = Err(clipboard::Unread::Desk);
    opened.type_in("p");
    let unread = "the ostiole reads no clipboard where it runs";
    notes(&opened, &["nothing pasted", unread]);
    // Through ssh it says which clipboard is out of reach, and
    // what puts words in all the same.
    opened.window.clipboard.with = Err(clipboard::Unread::Ssh);
    opened.type_in("p");
    notes(&opened, &["nothing pasted", OVER_SSH[0], OVER_SSH[1]]);
    // A thread that has gone reads nothing.
    opened.window.clipboard.with = Ok("reads-it");
    let (gone, _) = mpsc::channel();
    let asks = std::mem::replace(&mut opened.window.clipboard.asks, gone);
    opened.type_in("P");
    let gone = "the thread that reads the clipboard has gone";
    notes(&opened, &["nothing pasted", gone]);
    opened.window.clipboard.asks = asks;
    // A record is a page nothing changes: his editor's words
    // for a put there, and the clipboard isn't read.
    records(&mut opened);
    opened.type_in("p");
    notes(&opened, &["E21: Cannot make changes, 'modifiable' is off"]);
    assert_eq!(put(&opened), [0; 0], "a put was asked where none can go");
    // None of it reached the cell, which still waits on a line.
    runs(&mut opened, "q");
    back_at_the_gate(&mut opened, ":q");
    opened.gives();
    opened.type_in("kept");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    opened.until("got [kept]");
}

#[test]
fn a_picture_put_over_a_cell_on_this_machine_hands_the_cell_its_own_ctrl_v() {
    let mut opened = opened(&says_its_bytes(2));
    opened.until("ready");
    // A desk with a clipboard, and a cell whose record names the
    // machine the node says is its own: the clipboard is that
    // machine's too, and the cell's own paste reads it at Ctrl+V.
    runs_afar_from_a_desk(&mut opened);
    the_gate_runs_on(&mut opened, "wren");
    let (ends, bytes) = ("png", b"\x89PNG\r\n\x1a\n".to_vec());
    let picture = || clipboard::Held::Picture {
        ends,
        bytes: bytes.clone(),
    };
    let handed = "handed the cell its own Ctrl+V for the picture";
    opened.type_in("p");
    assert_eq!(put(&opened), [1], "p asked the clipboard");
    held_for(&mut opened, "GATE01", Ok(picture()));
    notes(&opened, &[handed]);
    assert_eq!(under(&opened).trim(), handed, "the row");
    // Ctrl+V in Normal puts as `p` does, and finds one as it did.
    ctrl_v(&mut opened, KeyEventKind::Press);
    assert_eq!(put(&opened), [1], "Ctrl+V asked the clipboard");
    held_for(&mut opened, "GATE01", Ok(picture()));
    notes(&opened, &[handed]);
    let (rows, _) = opened.until("026 026");
    let only = rows.iter().any(|row| row.trim() == "026 026");
    assert!(only, "the cell heard other than the key twice: {rows:?}");
    assert_eq!(opened.sent.try_iter().count(), 0, "a picture was sent");
    assert_eq!(opened.window.modes.mode, Mode::Normal, "a put left normal");
}

#[test]
fn a_cell_on_this_machine_that_asked_for_kitty_s_keys_is_handed_ctrl_v_in_them() {
    // It asks to be told keys apart, as pi does, then says the
    // seven bytes it reads after the escape's own.
    let script = "stty -echo; printf '\\033[>1u'; printf asked; IFS= read -r -s -n 8 key; \
        printf ' got%s' \"${key#?}\"; sleep 30";
    let mut opened = opened(script);
    opened.until("asked");
    runs_afar_from_a_desk(&mut opened);
    the_gate_runs_on(&mut opened, "wren");
    let (ends, bytes) = ("png", b"\x89PNG\r\n\x1a\n".to_vec());
    let picture = clipboard::Held::Picture { ends, bytes };
    held_for(&mut opened, "GATE01", Ok(picture));
    let (rows, _) = opened.until("got");
    assert_eq!(rows[0], "asked got[118;5u", "Ctrl+V wasn't spelt apart");
}
