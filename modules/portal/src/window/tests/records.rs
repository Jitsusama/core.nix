//! A session's record and the page of messages read over a cell.

use super::*;

mod own;
mod said;
mod screened;

#[test]
fn record_shows_the_session_s_record_in_its_cell_s_place_and_goes_back_to_the_cell() {
    let record = "echo all said in $1; sleep 30";
    let mut opened = recorded_by("echo the gate; sleep 30", record);
    records(&mut opened);
    said_in_normal(&opened, ":q goes back");
    // The keys that move over a cell's screen and search it do
    // so over the record, and the line goes on saying what it
    // is once the note of its opening is gone.
    opened.type_in("/said in");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert!(opened.window.joined.found().is_some(), "nothing found");
    opened.type_in("gg");
    assert_eq!(opened.window.modes.note, None, "a note is said still");
    let rows = opened.rows();
    let said = rows[14] == "record of Gate on a Room \u{b7} :q goes back";
    assert!(names_normal(&rows[13]) && said, "{:?}", &rows[13..]);
    // What closes the window closes the record, as it closes a
    // finder, and the cell is there as it was left. Its name
    // isn't said over it: he went to no other cell, and the
    // moment it stood as the window opened is over.
    opened.window.named = None;
    opened.type_in(":q");
    let closed = opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(closed, None, ":q over a record closed the window");
    back_at_the_gate(&mut opened, ":q");
    assert_eq!(opened.window.named, None, "its own record named it");
    shows_in_normal(&opened, "GATE01");
    // So does what goes to the cell before this one, which asks
    // the node for no other cell.
    records(&mut opened);
    opened.press(KeyCode::Char('^'), KeyModifiers::CONTROL);
    back_at_the_gate(&mut opened, "Ctrl+^");
    assert_eq!(opened.asked(), [""; 0], "another cell was asked for");
    // And so does `#` after `:e`, his editor's name for the same.
    records(&mut opened);
    runs(&mut opened, "e#");
    back_at_the_gate(&mut opened, ":e#");
    assert_eq!(opened.asked(), [""; 0], ":e# asked for another cell");
    // Keys given back are the cell's, which is shown to take them.
    records(&mut opened);
    opened.type_in("i");
    assert_eq!(opened.window.modes.mode, Mode::Cell);
    back_at_the_gate(&mut opened, "i");
    // With no record over it, what closes the window closes it.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in(":q");
    let closed = opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(closed, Some(Ended::Left));
    // And what starts the portal again ends it as asked to be.
    opened.type_in(":rest");
    let again = opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(
        again,
        Some(Ended::Again),
        ":rest didn't end it to start again"
    );
}

#[test]
fn a_record_that_can_t_be_shown_says_why_over_its_cell() {
    let notes = |opened: &Opened| opened.window.modes.note.clone().unwrap_or_default();
    // The program that reads a record ends so where the session
    // has no log on this machine and it was named no node to
    // ask (`Exit::NotFound`), having written why: what a node
    // refused in it keeps on its page, and doesn't end.
    let refused = "that session runs on kestrel, and no link carries a session's entries yet";
    let record = format!("echo \"{refused}\"; exit 66");
    let mut opened = recorded_by("echo the gate; sleep 30", &record);
    runs(&mut opened, "Record");
    opened.until("isn't on this machine");
    let elsewhere = "Gate on a Room's record isn't on this machine";
    assert_eq!(notes(&opened), [elsewhere, refused], "the node's words");
    back_at_the_gate(&mut opened, "a record elsewhere");
    // One that ended so and wrote nothing has no why to say.
    opened.window.recorded.program = ["sh", "-c", "exit 66", "sh"].map(str::to_owned).to_vec();
    runs(&mut opened, "Record");
    opened.until("isn't on this machine");
    assert_eq!(notes(&opened), [elsewhere], "an end with nothing said");
    back_at_the_gate(&mut opened, "a record nobody gave");
    // Any other end is said by the last words it left.
    let broke = "echo its log is cut short; exit 1";
    opened.window.recorded.program = ["sh", "-c", broke, "sh"].map(str::to_owned).to_vec();
    runs(&mut opened, "Record");
    opened.until("ended");
    let ended = "the record of Gate on a Room ended";
    assert_eq!(notes(&opened), [ended, "its log is cut short"]);
    back_at_the_gate(&mut opened, "a record that broke");
    // A program that can't be run is said too, and the cell stays.
    opened.window.recorded.program = vec!["/nowhere/portal-record".to_owned()];
    runs(&mut opened, "Record");
    let unread = "couldn't read the record of Gate on a Room";
    assert_eq!(notes(&opened).first().map(String::as_str), Some(unread));
    back_at_the_gate(&mut opened, "a record that never ran");
    // A cell the node names no session for has nothing to read.
    opened.window.cell.session.clear();
    runs(&mut opened, "Record");
    assert_eq!(notes(&opened), ["Gate on a Room has no session to read"]);
}

#[test]
fn a_cell_under_its_record_is_heard_still_and_its_end_is_the_window_s() {
    // Once it's told to go on the cell asks its terminal where
    // its cursor is, says what it was answered and ends, all of
    // which the window hears only after the record is over it.
    let cell = "echo the gate; read -r go; printf '\\033[6n'; read -r -d R at; \
        echo \"gate went on at ${at#*[}\"; exit 3";
    let mut opened = recorded_by(cell, "echo all said in $1; sleep 30");
    opened.window.joined.write(b"\n".to_vec());
    runs(&mut opened, "Record");
    assert!(opened.window.record_says().is_some(), "no record shown");
    let (_, ended) = opened.until("what no screen says");
    let Some(Ended::Went { code, said }) = ended else {
        panic!("the cell's end didn't end the window: {ended:?}");
    };
    assert_eq!(code, Some(3), "the code the cell ended with");
    // The answer is where the cell's own cursor was, on the
    // cell's own screen, and no place on the record's.
    assert!(said.ends_with("gate went on at 3;1"), "its last: {said:?}");
    assert_eq!(opened.window.record_says(), None, "the record stayed");
}

#[test]
fn what_a_record_let_go_held_is_handed_back_once_it_has_had_time_to_end() {
    let record = "echo all said in $1; sleep 30";
    let mut opened = recorded_by("echo the gate; sleep 30", record);
    let hears = |opened: &mut Opened| {
        let silent = Told::Node(Heard::Silent);
        opened.window.hear(silent).expect("it hears");
    };
    let owes = |opened: &Opened| opened.window.recorded.owed.is_some();
    hears(&mut opened);
    assert!(!owes(&opened), "owed with no record shown");
    records(&mut opened);
    assert!(!owes(&opened), "owed while one is shown");
    // Let go, its program is hung up on and its screen freed as
    // that ends: what's heard before then hands nothing back.
    runs(&mut opened, "q");
    back_at_the_gate(&mut opened, ":q");
    hears(&mut opened);
    assert!(owes(&opened), "handed back before it ended");
    opened.window.recorded.ends = Duration::ZERO;
    hears(&mut opened);
    assert!(!owes(&opened), "never handed back");
    // A record another cell took the place of is let go too.
    opened.window.recorded.ends = Duration::from_secs(60);
    records(&mut opened);
    runs(&mut opened, "e MIRROR");
    asked_for_and_shown(&mut opened, "MIRROR");
    assert!(owes(&opened), "one left under another cell");
}

#[test]
fn a_record_read_leaves_its_cell_unsaid_as_looked_at_and_what_is_sent_the_cell_s() {
    let cell = "echo the gate; read -r go; echo gate heard $go; sleep 30";
    let (opens, state) = showing("shows-record", cell, Came::Named);
    let mut opened = window_on(opens, (60, 15));
    opened.until("the gate");
    let record = "echo all said in $1; sleep 30";
    opened.window.recorded.program = ["sh", "-c", record, "sh"].map(str::to_owned).to_vec();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let said = |name: &str| shown_under(&state, name);
    assert_eq!(said("kitty-4242").as_deref(), Some("GATE01"));
    // The record is what he looks at, so a cell that comes to
    // want him under it rings as one he can't see.
    records(&mut opened);
    assert_eq!(said("kitty-4242"), None, "said under its record");
    assert_eq!(said("GATE01"), None, "said under its record");
    // What is sent while he reads is the cell's, which hears it
    // though its screen isn't the one shown.
    let rest = opened
        .window
        .recording(vec![Does::Send(b"this\n".to_vec())]);
    assert_eq!(rest, [], "the record was sent it");
    // Keys given back show the cell, said looked at from that
    // key, with what it was sent heard meanwhile.
    opened.type_in("i");
    assert_eq!(said("kitty-4242").as_deref(), Some("GATE01"));
    assert_eq!(said("GATE01").as_deref(), Some("GATE01"));
    opened.until("gate heard this");
    assert_eq!(opened.window.record_says(), None, "the record stayed");
}

#[test]
fn a_cell_under_a_record_is_counted_among_those_that_need_him() {
    let record = "echo all said in $1; sleep 30";
    let mut opened = recorded_by("echo the gate; sleep 30", record);
    let mut gate = says("GATE01", "Gate on a Room", "needs-you");
    gate["id"] = json!("s1");
    let needs = Told::Node(Heard::Answer(json!({"changed": [gate]})));
    opened.window.hear(needs).expect("it hears");
    // The bar counts every cell that needs him, the shown one
    // among them, and the same over its record and back from it.
    let counts = |opened: &Opened| at_right(&opened.rows()[13]).to_owned();
    assert_eq!(counts(&opened), "W 2");
    records(&mut opened);
    assert_eq!(counts(&opened), "W 2");
    runs(&mut opened, "q");
    back_at_the_gate(&mut opened, ":q");
    assert_eq!(counts(&opened), "W 2");
}

#[test]
fn over_a_record_the_parts_listed_and_gone_between_are_the_things_he_typed() {
    // A record's page draws what he typed on his theme's sunken
    // ground and nothing else on it: two things typed here,
    // each with an answer under it.
    let record = "printf 'all said in %s\\n\\n\\033[48;5;8m Run it \\033[K\\033[m\\n' \"$1\"; \
                  printf 'It ran.\\n\\n\\033[48;5;8m Thanks \\033[K\\033[m\\nWelcome.\\n'; \
                  sleep 30";
    let mut opened = recorded_by("echo the gate; sleep 30", record);
    let mixed = |r, g, b| Color::Rgb { r, g, b };
    let roles = [
        ("sunken", Color::AnsiValue(8)),
        ("muted", mixed(0xb7, 0xb6, 0x9d)),
        ("background", mixed(0x11, 0x1c, 0x18)),
    ];
    opened.window.theme = Theme::of(&roles, &[]);
    records(&mut opened);
    opened.until("Welcome.");
    let stands = |opened: &Opened| {
        let caret = opened.window.frame().caret.expect("a caret");
        (caret.column, caret.row)
    };
    // By its rows' grounds the screen would part at each answer
    // too, and the second key would stop on the first of them.
    opened.type_in("gg");
    opened.type_in("]]");
    assert_eq!(stands(&opened), (1, 2), "the first thing he typed");
    opened.type_in("]]");
    assert_eq!(stands(&opened), (1, 5), "the next, past the answer");
    opened.type_in("[[");
    assert_eq!(stands(&opened), (1, 2), "back to the one before");
    opened.type_in("[[");
    assert_eq!(stands(&opened), (0, 0), "back to what is over the first");
    opened.type_in("]]");
    opened.type_in("gO");
    let (titled, chosen) = outlined(&opened);
    // What stands over the first thing he typed, and the two.
    assert!(titled.ends_with("  3 of 3"), "three parts: {titled}");
    assert_eq!(chosen, "Run it", "the choice is on the one he stands at");
}

/// What the line says of the record shown while it says nothing
/// else, its parts as one.
fn record_said(opened: &Opened) -> String {
    let says = opened.window.record_says().unwrap_or_default();
    says.join(" \u{b7} ")
}

#[test]
fn record_with_a_number_shows_that_buffer_s_record_over_the_cell_shown() {
    let record = "echo all said in $1; sleep 30";
    let mut opened = recorded_by("echo the gate; sleep 30", record);
    // The gate is the first buffer and the mirror the second;
    // the gate is shown again, by a cell that says what it's sent.
    runs(&mut opened, "e MIRROR");
    asked_for_and_shown(&mut opened, "MIRROR");
    runs(&mut opened, "b 1");
    let gate = "echo at GATE01; read -r go; echo gate heard $go; sleep 30";
    opened.hears_joined("GATE01", gate);
    opened.until("at GATE01");
    // No buffer has the number: said as `:b` says it.
    runs(&mut opened, "Record 9");
    notes(&opened, &["E86: Buffer 9 does not exist"]);
    assert_eq!(opened.window.record_says(), None, "a record of none");
    // The mirror's record stands over the gate, which stays the
    // cell shown, and the line says whose it is.
    runs(&mut opened, "Record 2");
    let (rows, ended) = opened.until("all said in s2");
    assert_eq!(ended, None, "the record ended the window");
    let gate = rows.iter().any(|row| row.contains("at GATE01"));
    assert!(!gate, "the cell is shown with the record: {rows:?}");
    assert_eq!(opened.window.cell.address, "GATE01", "the cell under");
    // The row under the bar says whose record it is: the
    // session he reads, not the cell under it. The bar names
    // neither.
    let record = "record of Gate on a Room \u{b7} :q goes back";
    let mirrors = "record of The Mirror Builds \u{b7} :q goes back";
    assert_eq!(record_said(&opened), mirrors);
    // His Escape is for what he reads, and the cell under isn't
    // it: nothing is sent, and the line says so and why. Then
    // it says what the record is again.
    let whose = "the record is another session's";
    opened.press(KeyCode::Esc, KeyModifiers::SHIFT);
    notes(&opened, &["nothing cancelled", whose]);
    // Anything else sent there goes nowhere too, and is said
    // as what it is: only an Escape would have cancelled, however
    // the terminal spells one. Words have a road to the session
    // he reads, and the line names it; a cancel has none.
    let says = ":Say tells it your words";
    for (sent, said) in [
        (&b"this\n"[..], "nothing sent"),
        (b"\x1b[27u", "nothing cancelled"),
        (b"\x1b[27;1:3u", "nothing cancelled"),
        (b"\x1b[27~", "nothing sent"),
        (b"\x1b[270u", "nothing sent"),
        (b"\x1b", "nothing cancelled"),
    ] {
        let rest = opened.window.recording(vec![Does::Send(sent.to_vec())]);
        assert_eq!(rest, [], "what was sent went on");
        let road = (said == "nothing sent").then_some(says);
        let parts: Vec<&str> = [said, whose].into_iter().chain(road).collect();
        notes(&opened, &parts);
    }
    opened.type_in("j");
    assert_eq!(under(&opened), mirrors, "what the line says after");
    // The number of the cell shown, or none, is that cell's own
    // record, which takes the other's place; what's sent over it
    // is the cell's, which heard nothing sent over the mirror's.
    for own in ["Record 1", "Record"] {
        runs(&mut opened, "Record 2");
        opened.until("all said in s2");
        runs(&mut opened, own);
        opened.until("all said in s1");
        assert_eq!(record_said(&opened), record, ":{own}");
    }
    let rest = opened
        .window
        .recording(vec![Does::Send(b"that\n".to_vec())]);
    assert_eq!(rest, [], "what was sent went on");
    opened.type_in("i");
    opened.until("gate heard that");
    assert_eq!(opened.window.record_says(), None, "the record stayed");
}

#[test]
fn record_with_a_number_reads_a_buffer_whose_cell_is_gone_and_names_it_as_it_ends() {
    let record = "echo all said in $1; sleep 30";
    let mut opened = recorded_by("echo the gate; sleep 30", record);
    buffered(&mut opened, &["MIRROR"]);
    // The node lets the mirror's cell go: its buffer has none
    // to show, and keeps what it was called and its session.
    let gone = Heard::Answer(json!({"gone": ["cell:MIRROR"]}));
    opened.window.hear(Told::Node(gone)).expect("it hears");
    runs(&mut opened, "b 2");
    let none = opened.window.modes.note.clone().unwrap_or_default();
    assert_eq!(
        none.first().map(String::as_str),
        Some("no cell: The Mirror Builds")
    );
    runs(&mut opened, "Record 2");
    opened.until("all said in s2");
    let mirrors = "record of The Mirror Builds \u{b7} :q goes back";
    assert_eq!(record_said(&opened), mirrors);
    // Another session is what he read, so the cell he is back
    // in is named over its screen.
    opened.window.named = None;
    runs(&mut opened, "q");
    opened.until("at GATE01");
    assert_eq!(opened.window.record_says(), None, ":q kept the record");
    assert!(opened.window.named.is_some(), "the cell wasn't named");
    // A record nobody gave is said by the name of the session
    // asked for, never the cell's under it.
    let refused = "that session runs on kestrel, and no link carries a session's entries yet";
    let nowhere = format!("echo \"{refused}\"; exit 66");
    opened.window.recorded.program = ["sh", "-c", &nowhere, "sh"].map(str::to_owned).to_vec();
    runs(&mut opened, "Record 2");
    opened.until("isn't on this machine");
    let elsewhere = "The Mirror Builds's record isn't on this machine";
    notes(&opened, &[elsewhere, refused]);
    // A buffer that kept no session has nothing to read.
    opened.window.buffers = Buffers::kept(None);
    opened.window.buffers.opened("GATE01");
    opened.window.buffers.opened("NOWHERE");
    runs(&mut opened, "Record 2");
    notes(&opened, &["NOWHERE has no session to read"]);
}

#[test]
fn messages_reads_back_what_the_line_told_him_and_goes_back_to_the_cell() {
    // The page's program is a shell's script here. It says how
    // many words are in the file it was named after the word
    // for notes, each ended by a NUL, and of each three the
    // cell and what was said, and removes the file as the
    // program does.
    let page = "echo $1 of $(tr '\\0' '\\n' < \"$2\" | wc -l); tr '\\0' '\\n' < \"$2\" | \
        while read -r at && read -r cell && read -r said; do echo \"$cell: $said\"; done; \
        rm \"$2\"; sleep 30";
    let mut opened = recorded_by("echo the gate; sleep 30", page);
    for wrong in ["nonsense", "messages!", "messages now"] {
        runs(&mut opened, wrong);
        opened.window.draw().expect("it draws");
    }
    runs(&mut opened, "messages");
    opened.until("--notes of 9");
    // The page is whole once its last note is on it: the script
    // says how many it was given before it says the first.
    let (rows, ended) = opened.until("Gate on a Room: E474: Invalid argument");
    assert_eq!(ended, None, "the page ended the window");
    let unknown = "E492: Not an editor command: nonsense";
    for said in [unknown, "E477: No ! allowed", "E474: Invalid argument"] {
        let told = format!("Gate on a Room: {said}");
        assert!(rows.iter().any(|row| row.contains(&told)), "{rows:?}");
    }
    assert_eq!(record_said(&opened), "messages \u{b7} :q goes back");
    said_in_normal(&opened, ":q goes back");
    opened.window.draw().expect("it draws");
    // Nothing typed over the page goes to the cell under it,
    // and the line says so: an Escape would cancel what pi does
    // in a cell he isn't reading.
    let rest = opened.window.recording(vec![Does::Send(vec![0x1b])]);
    assert_eq!(rest, [], "the cell was sent it");
    let unsent = ["nothing cancelled", "these are the ostiole's messages"];
    assert_eq!(
        opened.window.modes.note.as_deref(),
        Some(&unsent.map(str::to_owned)[..])
    );
    opened.window.draw().expect("it draws");
    // Asked again it reads them anew: the note said since is
    // one more, and what the row said of the page itself was
    // never one.
    runs(&mut opened, "mes");
    opened.until("--notes of 12");
    opened.until("Gate on a Room: nothing cancelled");
    // What closes the window closes the page, and the cell is
    // there unnamed: he went to no other.
    opened.window.named = None;
    runs(&mut opened, "q");
    let (rows, ended) = opened.until("the gate");
    assert_eq!(ended, None, ":q over the messages closed the window");
    assert!(!rows.iter().any(|row| row.contains("--notes")), "{rows:?}");
    assert_eq!(opened.window.record_says(), None, ":q kept the page");
    assert_eq!(opened.window.named, None, "its messages named the cell");
    // A count before it shows the newest so many of the four, and
    // told to forget them with one it keeps that many, as his
    // editor does with each.
    runs(&mut opened, "1mes");
    opened.until("--notes of 3");
    runs(&mut opened, "2mes clear");
    runs(&mut opened, "mes");
    opened.until("--notes of 6");
    runs(&mut opened, "q");
    opened.until("the gate");
    // Told to forget them it shows nothing, and they are gone.
    runs(&mut opened, "messages clear");
    assert_eq!(opened.window.record_says(), None, "clear showed a page");
    runs(&mut opened, "messages");
    opened.until("--notes of 0");
}

#[test]
fn the_leader_s_i_and_n_read_the_messages_back_as_the_command_does() {
    // The page's program is a shell's script here, which says how
    // many words are in the file it was named: three to a note.
    let page = "echo $1 of $(tr '\\0' '\\n' < \"$2\" | wc -l); rm \"$2\"; sleep 30";
    let mut opened = recorded_by("echo the gate; sleep 30", page);
    runs(&mut opened, "nonsense");
    opened.window.draw().expect("it draws");
    opened.type_in(" in");
    let (_, ended) = opened.until("--notes of 3");
    assert_eq!(ended, None, "the page ended the window");
    let says = "messages \u{b7} :q goes back";
    assert_eq!(record_said(&opened), says, "what the page's row says");
}

#[test]
fn messages_over_a_record_takes_its_place_and_a_page_that_can_t_be_shown_says_why() {
    let record = "echo all said in $1; sleep 30";
    let mut opened = recorded_by("echo the gate; sleep 30", record);
    records(&mut opened);
    runs(&mut opened, "messages");
    opened.until("all said in --notes");
    assert_eq!(record_said(&opened), "messages \u{b7} :q goes back");
    // This page's program read no file, so the notes it was
    // handed are there still.
    let unread = opened.window.recorded.told.handed.clone();
    let unread = unread.expect("the notes were handed over in a file");
    assert!(unread.exists(), "the page was named no file");
    runs(&mut opened, "q");
    back_at_the_gate(&mut opened, ":q");
    opened.window.recorded.program = vec!["/nowhere/portal-record".to_owned()];
    runs(&mut opened, "messages");
    // Neither that file nor the one no program was started on
    // is left.
    assert!(!unread.exists(), "a file no page read was left");
    let left = &opened.window.recorded.told.handed;
    assert_eq!(left, &None, "a file no program reads was left");
    let note = opened.window.modes.note.clone().unwrap_or_default();
    assert_eq!(
        note.first().map(String::as_str),
        Some("couldn't show the messages")
    );
    assert_eq!(opened.window.record_says(), None, "a page of nothing");
}

#[test]
fn a_note_he_types_past_in_a_cell_leaves_the_line_and_is_kept_to_read_back() {
    let mut opened = recorded_by("echo the gate; sleep 30", "true");
    // The keys are the cell's as the line says something that
    // takes none of them, as work that came back late does.
    opened.type_in("i");
    let late = "The Mirror Builds ended";
    opened.window.modes.note = Some(vec![late.to_owned()]);
    opened.window.draw().expect("it draws");
    // A letter typed at once leaves it, unread as it must be,
    // and one typed three seconds on takes it.
    opened.type_in("x");
    let stands = opened.window.modes.note.as_deref();
    assert_eq!(stands, Some(&[late.to_owned()][..]), "gone unread");
    opened.window.draw().expect("it draws");
    let read = Instant::now() + Duration::from_secs(3);
    opened.pressed_at(KeyCode::Char('y'), read);
    assert_eq!(opened.window.modes.note, None, "it stood past his key");
    assert_eq!(opened.window.modes.mode, Mode::Cell, "the key was taken");
    let kept: Vec<String> = opened.window.recorded.told.words(None).collect();
    assert!(kept.iter().any(|said| said == late), "lost: {kept:?}");
}

#[test]
fn another_cell_opened_over_a_record_takes_its_place() {
    let record = "echo all said in $1; sleep 30";
    let mut opened = recorded_by("echo the gate; sleep 30", record);
    records(&mut opened);
    runs(&mut opened, "e MIRROR");
    asked_for_and_shown(&mut opened, "MIRROR");
    assert_eq!(opened.window.record_says(), None, "the record stayed");
    // The gate's join was left with its record, and what either
    // says of its end is nothing to the window now.
    for left in [0, u64::MAX] {
        let heard = opened.window.hear(Told::Cell(left, Said::Exit));
        assert_eq!(heard.expect("it hears"), None, "join {left} ended it");
    }
    // The record he asks for now is of the cell shown now.
    opened.window.recorded.program = ["sh", "-c", "echo all of $1; sleep 30", "sh"]
        .map(str::to_owned)
        .to_vec();
    runs(&mut opened, "Record");
    opened.until("all of s2");
}

#[test]
fn no_frame_is_drawn_of_a_record_s_page_until_its_screen_has_said_no_more() {
    let record = "echo all said in $1; sleep 30";
    let mut opened = recorded_by("echo the gate; sleep 30", record);
    records(&mut opened);
    heard_out(&mut opened);
    // A quiet, and a most, that no machine is slow enough to see
    // the end of: a read of the record's screen puts the frame off
    // that long, and the window asks to be woken then.
    let long = Duration::from_secs(20);
    let pours = &mut opened.window.recorded.pours;
    // A slow machine hears the record's own screen while it waits
    // for the page above, and the read below would then be more of
    // that page, put off from when it began: this page is its own.
    let _earlier = std::mem::take(pours);
    (pours.quiet, pours.most) = (long, long);
    let before = Instant::now();
    let read = Told::Cell(u64::MAX, Said::Wakeup);
    assert_eq!(opened.window.hear(read).expect("it hears"), None, "ended");
    let comes = opened.window.record_comes(before);
    assert!(
        comes.is_some_and(|at| at >= before + long),
        "the read put no frame off: {comes:?}"
    );
    opened.window.named = None;
    assert_eq!(opened.window.wakes(), comes, "when it is woken");
    // A key heard meanwhile is taken, and no frame drawn of it.
    let mut frames = Frames::first(&mut opened.window).expect("it draws");
    let first = opened.window.out.len();
    strikes(&opened, KeyCode::Char(':'), KeyModifiers::NONE);
    takes(&opened);
    assert_eq!(turns(&mut frames, &mut opened), None, "a key ended it");
    let typed = opened.rows().iter().any(|row| row == ":");
    assert!(typed, "a key wasn't heard: {:?}", opened.rows());
    let drawn = opened.window.out.len();
    assert_eq!(drawn, first, "a frame of a page still coming");
    // Once its screen has been quiet, one frame shows it all.
    opened.window.recorded.pours.quiet = Duration::ZERO;
    takes(&opened);
    assert_eq!(turns(&mut frames, &mut opened), None, "the frame ended it");
    assert!(opened.window.out.len() > first, "the page was never drawn");
    // A cell's own frames wait on no record that has gone.
    opened.window.recorded.pours.quiet = long;
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "q");
    back_at_the_gate(&mut opened, ":q");
    let waits = opened.window.record_comes(Instant::now());
    assert_eq!(waits, None, "a frame waits on a record gone");
}

/// Hears the record shown until the window has heard every read
/// its screen said.
fn heard_out(opened: &mut Opened) {
    let started = Timed::start();
    while opened.window.read_is_unheard() {
        assert!(
            started.within(PATIENCE),
            "a read was never heard: it {}",
            started.said(PATIENCE)
        );
        opened.hears_for(Duration::from_millis(50));
    }
}

#[test]
fn no_frame_is_drawn_of_a_read_a_record_s_screen_said_that_the_window_is_yet_to_hear() {
    let record = "echo all said in $1; read on; echo more said; sleep 30";
    let mut opened = recorded_by("echo the gate; sleep 30", record);
    records(&mut opened);
    heard_out(&mut opened);
    // A page that came long ago, under a quiet no machine is slow
    // enough to see the end of: nothing heard puts a frame off.
    let long = Duration::from_secs(20);
    let pours = &mut opened.window.recorded.pours;
    let _earlier = std::mem::take(pours);
    (pours.quiet, pours.most) = (long, long);
    let came = opened.window.record_comes(Instant::now());
    assert_eq!(came, None, "a frame waits on a page that came");
    assert!(opened.window.record_came(), "no frame of a page that came");
    // Its screen reads more and says so on a thread of its own:
    // the window, told nothing of it yet, draws no frame of it.
    opened.window.joined.write(b"\n".to_vec());
    let started = Timed::start();
    while !opened.window.read_is_unheard() {
        assert!(
            started.within(PATIENCE),
            "the record's screen never said it read: it {}",
            started.said(PATIENCE)
        );
        std::thread::yield_now();
    }
    let before = Instant::now();
    let comes = opened.window.record_comes(before);
    assert_eq!(
        comes,
        Some(before + long),
        "a read unheard put no frame off"
    );
    assert!(!opened.window.record_came(), "a frame of a read unheard");
    // Heard, it is a read as any other, and none waits.
    heard_out(&mut opened);
    let heard = opened.window.record_comes(Instant::now());
    assert!(heard.is_some(), "the read heard began no page");
}
