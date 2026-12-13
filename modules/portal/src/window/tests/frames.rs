//! Frames and the terminal that takes them.

use super::*;

#[test]
fn no_frame_is_drawn_until_the_terminal_took_the_last_and_a_key_is_heard_meanwhile() {
    let mut opened = opened("sleep 30");
    let mut frames = Frames::first(&mut opened.window).expect("it draws");
    let first = opened.window.out.len();
    assert_ne!(first, 0, "no first frame was drawn");
    // Nothing in it is a colon, so one in a later frame is the
    // command line's own: the line over it names its mode in
    // capitals, which hold none.
    let colons = opened.window.out.iter().filter(|byte| **byte == b':');
    assert_eq!(colons.count(), 0, "the first frame holds a colon");
    // A terminal slow to take a frame holds no key behind it:
    // each is heard, and none drawn over a frame still untaken.
    strikes(&opened, KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(turns(&mut frames, &mut opened), None);
    strikes(&opened, KeyCode::Char(':'), KeyModifiers::NONE);
    assert_eq!(turns(&mut frames, &mut opened), None);
    assert_eq!(opened.rows()[8], ":", "a key wasn't heard");
    assert_eq!(
        opened.window.out.len(),
        first,
        "a frame was drawn over one the terminal hadn't taken"
    );
    // Taken, one frame shows all that was heard since.
    takes(&opened);
    assert_eq!(turns(&mut frames, &mut opened), None);
    let second = opened.window.out.len();
    let drawn = String::from_utf8_lossy(&opened.window.out[first..]).into_owned();
    assert!(drawn.contains(':'), "{drawn:?} doesn't show the keys");
    // That frame waits to be taken as the first did.
    strikes(&opened, KeyCode::Char('q'), KeyModifiers::NONE);
    assert_eq!(turns(&mut frames, &mut opened), None);
    assert_eq!(
        opened.window.out.len(),
        second,
        "a frame was drawn over the second untaken"
    );
    takes(&opened);
    assert_eq!(turns(&mut frames, &mut opened), None);
    let third = opened.window.out.len();
    assert!(third > second, "a key was never drawn");
    // And that a frame was taken is nothing to draw by itself.
    takes(&opened);
    assert_eq!(turns(&mut frames, &mut opened), None);
    assert_eq!(opened.window.out.len(), third, "a frame shows nothing new");
}

/// A cell that fills its screen with digits, each another colour
/// than the last, so a frame of it is several parts long.
const COLOURED: &str = "i=0; while [ $i -lt 400 ]; do \
    printf '\\033[3%dm%d' $((i % 7 + 1)) $((i % 10)); i=$((i + 1)); done; \
    printf '\\033[0m end'; sleep 30";

/// How a frame ends, and how a copy for his clipboard does.
const FRAMES_END: &[u8] = b"\x1b[?2026l";
const COPYS_END: &[u8] = b"\x1b\\";

fn parked() -> (Parked, Closes) {
    let (tell, told) = mpsc::channel();
    let (gives, parts) = mpsc::channel();
    let (takes, answers) = mpsc::channel::<()>();
    let says = tell.clone();
    let hands = Handed::to(
        move |part| {
            // A test that has ended listens no more, and takes
            // nothing more.
            let _ = gives.send(part.to_vec());
            Ok(answers.recv().is_ok())
        },
        move |wrote| {
            let _ = says.send(Told::Took(wrote));
        },
    );
    let outs = (hands.frames, hands.asides);
    let opens = opens_on(COLOURED, Came::Named);
    let mut window = Window::open(outs, opens, (60, 9), (0, 0), tell).expect("a shell joins");
    let (asks, asked) = mpsc::channel();
    window.reads = asks.clone();
    window.asks = asks;
    // Nothing here reads which cell is looked at.
    window.looks = mpsc::channel().0;
    let mut parked = Parked {
        window,
        told,
        parts,
        takes,
        _asked: asked,
    };
    parked.until_quiet("end");
    (parked, hands.closes)
}

#[test]
fn one_frame_follows_a_frame_the_terminal_was_slow_to_take_and_shows_all_heard_since() {
    let (mut parked, _closes) = parked();
    let mut frames = Frames::first(&mut parked.window).expect("it draws");
    let first = parked.given();
    assert_eq!(first.len(), PART, "the frame is no longer than a part");
    // Two keys are heard while the terminal takes the first part.
    parked.strikes(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(parked.turns(&mut frames), None);
    parked.strikes(KeyCode::Char(':'), KeyModifiers::NONE);
    assert_eq!(parked.turns(&mut frames), None);
    parked.takes();
    parked.takes_until(FRAMES_END);
    // The window hears the frame was taken, and draws the next:
    // one frame, of all it heard, and none for each key.
    assert_eq!(parked.turns(&mut frames), None);
    let second = parked.takes_until(FRAMES_END);
    let second = String::from_utf8_lossy(&second);
    assert!(second.contains(':'), "{second:?} doesn't show the keys");
    assert_eq!(parked.turns(&mut frames), None);
    let quiet = Duration::from_millis(100);
    assert!(
        parked.parts.recv_timeout(quiet).is_err(),
        "a frame followed that shows nothing new"
    );
}

#[test]
fn a_window_closed_under_a_frame_writes_what_he_yanked_and_no_more_of_the_frame() {
    let (mut parked, closes) = parked();
    let mut frames = Frames::first(&mut parked.window).expect("it draws");
    assert_eq!(parked.given().len(), PART, "the frame is one part long");
    // A line is yanked and the window closed, all while the
    // terminal takes the frame's first part.
    parked.strikes(KeyCode::Esc, KeyModifiers::NONE);
    parked.strikes(KeyCode::Char('V'), KeyModifiers::SHIFT);
    parked.strikes(KeyCode::Char('y'), KeyModifiers::NONE);
    assert_eq!(parked.turns(&mut frames), None);
    for letter in [':', 'q'] {
        parked.strikes(KeyCode::Char(letter), KeyModifiers::NONE);
    }
    parked.strikes(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(parked.turns(&mut frames), Some(Ended::Left));
    closes.cut();
    parked.takes();
    // What follows that part is his copy, whole, and nothing of
    // the frame: nobody is left to look at it.
    let copied = parked.takes_until(COPYS_END);
    let copied = String::from_utf8_lossy(&copied);
    assert!(
        copied.starts_with("\u{1b}]52;c;"),
        "{copied:?} is no copy for his clipboard"
    );
    closes.close();
    assert!(parked.parts.try_recv().is_err(), "more was written");
}

#[test]
fn the_title_a_window_opens_with_goes_ahead_of_its_first_frame() {
    let (mut parked, _closes) = parked();
    parked.window.title_by_the_cell().expect("it's said");
    let _frames = Frames::first(&mut parked.window).expect("it draws");
    let title = parked.given();
    assert_eq!(
        String::from_utf8_lossy(&title),
        "\u{1b}]0;π - Gate on a Room - core.nix\u{7}",
        "the terminal wasn't given the cell's title first"
    );
    parked.takes();
    // The first frame asks for the mouse as it begins.
    let frame = parked.given();
    let begins = b"\x1b[?1003l\x1b[?1002l\x1b[?1000h\x1b[?1006h\x1b[?2026h";
    assert!(frame.starts_with(begins), "no frame followed it");
}

/// Has the window hear a key and its terminal take the frame
/// before, and gives what was drawn since: the frame that shows the
/// key, drawn as it's heard or once the last is taken.
fn drawn_by(frames: &mut Frames, opened: &mut Opened, code: KeyCode, held: KeyModifiers) -> String {
    let before = opened.window.out.len();
    strikes(opened, code, held);
    assert_eq!(turns(frames, opened), None, "{code:?} ended the window");
    takes(opened);
    assert_eq!(turns(frames, opened), None, "a frame taken ended it");
    String::from_utf8_lossy(&opened.window.out[before..]).into_owned()
}

#[test]
fn ctrl_l_in_normal_draws_the_window_again_whole_where_another_key_draws_what_changed() {
    // What clears a terminal, which a frame drawn whole begins by.
    let clears = "\u{1b}[2J";
    let mut opened = opened("printf 'one two'; sleep 30");
    opened.until("one two");
    assert!(in_normal(&opened), "the window opened in another mode");
    let mut frames = Frames::first(&mut opened.window).expect("it draws");
    // What a key changes is drawn over the frame before it.
    let named = drawn_by(
        &mut frames,
        &mut opened,
        KeyCode::Char('g'),
        KeyModifiers::CONTROL,
    );
    assert!(
        named.contains("[GATE01]"),
        "Ctrl+G named no cell: {named:?}"
    );
    assert!(!named.contains(clears), "Ctrl+G cleared his terminal");
    // Ctrl+L trusts nothing of that frame: every row is drawn.
    let again = drawn_by(
        &mut frames,
        &mut opened,
        KeyCode::Char('l'),
        KeyModifiers::CONTROL,
    );
    assert!(
        again.contains(clears),
        "Ctrl+L drew over the last: {again:?}"
    );
    assert!(again.contains("one two"), "Ctrl+L drew no cell: {again:?}");
}

#[test]
fn a_part_is_written_to_a_terminal_still_taken_and_none_to_one_given_back() {
    let mut out = Vec::new();
    let taken = AtomicBool::new(true);
    let wrote = part_while(&taken, &mut out, b"one").expect("it's written");
    assert!(wrote, "a part written was said not to be");
    taken.store(false, Ordering::SeqCst);
    let wrote = part_while(&taken, &mut out, b"two").expect("it's asked");
    assert!(!wrote, "a terminal given back was said written to");
    assert_eq!(out, b"one", "a terminal given back was written to");
}

#[test]
fn a_terminal_that_couldn_t_be_written_a_frame_ends_the_window_saying_why() {
    let mut opened = opened("sleep 30");
    let mut frames = Frames::first(&mut opened.window).expect("it draws");
    let failed = Told::Took(Err(io::ErrorKind::BrokenPipe.into()));
    opened.window.tell.send(failed).expect("the window listens");
    let mut shown = String::new();
    let ended = frames.turn(&mut opened.window, &opened.told, &mut shown);
    assert_eq!(
        ended.expect_err("the window went on").kind(),
        io::ErrorKind::BrokenPipe
    );
}
