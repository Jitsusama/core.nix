//! What a cell asks of him, on the row under the line as he comes to
//! it, in windows too narrow to say all of it beside the key.

use super::*;

/// An ask longer than any window here has room for.
const LONG: &str = "Shall I land the change that renames the three old words across the node, \
                    the launcher and the map, or hold it for your read?";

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

/// The ask is cut as the row is drawn, to the window of that frame,
/// and one as short as a note keeps is kept whole: a window made
/// wider says more of it, one made narrower still names the key,
/// and what the journal and `:messages` are given is the cell's
/// words.
#[test]
fn an_ask_is_cut_for_the_row_as_it_is_drawn_and_kept_whole() {
    let key = "i types to the cell";
    let mut opened = come_to_one_that_asks(74, LONG);
    let wide = format!("{LONG} \u{b7} {key}");
    assert_eq!(at_width(&mut opened, 160), wide, "in a window made wider");
    let narrow = format!("Shall I land the change that renames\u{2026} \u{b7} {key}");
    assert_eq!(at_width(&mut opened, 60), narrow, "in one made narrower");
    let kept = opened.window.modes.note.clone().unwrap_or_default();
    assert_eq!(kept, [LONG, key], "the note as the journal is given it");
}

/// An ask that opens on a word too long for the row, as a link or
/// a branch's name, says that word shortened and that more follows
/// it, where the row said the word alone as though it were the
/// ask. A blank before it changes nothing: the row read wider than
/// its room then, and named no key.
#[test]
fn an_ask_that_opens_on_a_word_too_long_for_the_row_says_that_more_follows() {
    let word = "a-branch-whose-name-goes-on-for-far-longer-than-any-row-has-room-for";
    let asks = format!("{word} is ready, shall I land it?");
    let more = "a-branch-whose-name-goes-\u{2026}than-any-row-has-room-for\u{2026}";
    let row = format!("{more} \u{b7} i types to the cell");
    let said = under(&come_to_one_that_asks(74, &asks));
    assert_eq!(said, row, "an ask that opens on a long word");
    let said = under(&come_to_one_that_asks(74, &format!(" {asks}")));
    assert_eq!(said, row, "the same after a blank");
}

/// An ask is a sentence and is cut at any whole word. Cut as a name
/// is, never after a small word, one of small words was said as its
/// first word alone in a window that had said it whole.
#[test]
fn an_ask_of_small_words_is_cut_at_the_last_word_with_room() {
    let asks = "Go on to the next one of them or stop?";
    let row = "Go on to the\u{2026} \u{b7} i types to the cell";
    let said = under(&come_to_one_that_asks(38, asks));
    assert_eq!(said, row, "an ask of small words in a narrow window");
}

/// The first ask he lost letters at was of 56 squares in a window
/// of 74: one that fits the row alone and not beside the key.
#[test]
fn an_ask_that_fits_the_row_alone_and_not_beside_the_key_is_cut_for_it() {
    let asks = "Shall I land the change that renames the three old ones?";
    let cut = "Shall I land the change that renames the three old\u{2026}";
    let row = format!("{cut} \u{b7} i types to the cell");
    let said = under(&come_to_one_that_asks(74, asks));
    assert_eq!(said, row, "an ask of 56 squares in a window of 74");
}

/// A row the cut ask and the key fill to its last square says both.
#[test]
fn an_ask_cut_to_fill_the_row_to_its_last_square_still_names_the_key() {
    let said = asked_at_length(73);
    let cut = "Shall I land the change that renames the three old\u{2026}";
    let row = format!("{cut} \u{b7} i types to the cell");
    assert_eq!(said.chars().count(), 73, "the row isn't filled: {said}");
    assert_eq!(said, row, "a row filled to its last square");
}

/// The note outlives the row: `:messages` keeps its first 240
/// squares and the journal its first 512 letters, each cutting
/// what is past that, so an ask longer than either lost the key
/// that types from both, and the journal could no longer tell
/// whether the key had been named to him. An ask is kept short
/// enough that the key follows it in each, whatever its length
/// in squares or in letters.
#[test]
fn an_ask_longer_than_a_note_is_kept_still_names_the_key_where_it_is_kept() {
    let key = " \u{b7} i types to the cell";
    let sentences = "Shall I land it or hold it for your read? ".repeat(16);
    let marked = format!("Shall I land it? e{}", "\u{301}".repeat(600));
    let word = "a-branch-whose-name-goes-on-".repeat(24);
    for (which, asks) in [sentences, marked, word].into_iter().enumerate() {
        let test = format!("asked-long-{which}");
        let (heard, journal, folder) = journal::tests::listening(&test);
        let mut opened = opened_in(ONCE, (74, 15));
        opened.window.journal = journal;
        comes_to_ask(&mut opened, &asks);
        opened.window.draw().expect("it draws");
        let kept: Vec<String> = opened.window.recorded.told.words(None).collect();
        let listed = kept.iter().any(|said| said.ends_with(key));
        assert!(listed, "`:messages` lost the key: {kept:?}");
        let entries = std::iter::from_fn(|| journal::tests::next(&heard));
        let said: Vec<String> = entries
            .flat_map(|entry| entry.lines().map(str::to_owned).collect::<Vec<_>>())
            .filter(|line| line.starts_with("PORTAL_SAID="))
            .collect();
        let journalled = said.iter().any(|said| said.ends_with(key));
        assert!(journalled, "the journal lost the key: {said:?}");
        journal::tests::gone(&folder);
    }
}

/// A window with no room for the key beside an ask cut the ask as
/// a name is cut, so one that opened on a word longer than the
/// row said that word's start as though it were the whole ask. It
/// is cut there as it is in a wider window: the word shortened,
/// and marked as going on.
#[test]
fn a_window_too_narrow_for_the_key_cuts_an_ask_as_a_wider_one_does() {
    let word = "a-branch-whose-name-goes-on-for-far-longer-than-any-row-has-room-for";
    let asks = format!("{word} is ready, shall I land it?");
    let row = "a-branch-whose\u{2026}w-has-room-for\u{2026}";
    let said = under(&come_to_one_that_asks(30, &asks));
    assert_eq!(said, row, "an ask that opens on a long word, in 30 columns");
    let said = under(&come_to_one_that_asks(30, &format!(" {asks}")));
    assert_eq!(said, row, "the same after a blank");
}

/// At every width from the narrowest that names the key, the row
/// is no wider than the window, ends in the key, and says the
/// ask whole exactly where the ask and the key fit.
#[test]
fn at_every_width_with_room_the_row_fits_the_window_and_ends_in_the_key() {
    let key = " \u{b7} i types to the cell";
    let whole = format!("{LONG}{key}");
    let mut opened = come_to_one_that_asks(74, LONG);
    for columns in 38..=160 {
        let said = at_width(&mut opened, columns);
        let wide = usize::from(columns);
        assert!(said.chars().count() <= wide, "{columns}: too wide, {said}");
        assert!(said.ends_with(key), "{columns}: no key in {said}");
        let fits = whole.chars().count() <= wide;
        assert_eq!(said == whole, fits, "{columns}: {said}");
    }
}

/// An ask of several lines is said on one, a character that
/// draws nothing left out, and is cut where a line ended as at
/// any blank, with no blank left before the mark.
#[test]
fn an_ask_of_several_lines_is_said_on_one_and_cut_at_a_whole_word() {
    let asks = "aaaa bbbb\n\na-word-of-forty-squares-that-has-no-room dddd\u{7}";
    let row = "aaaa bbbb\u{2026} \u{b7} i types to the cell";
    let said = under(&come_to_one_that_asks(60, asks));
    assert_eq!(said, row, "an ask of three lines in 60 columns");
    let mut opened = come_to_one_that_asks(160, asks);
    let said = at_width(&mut opened, 160);
    assert!(!said.contains('\u{7}'), "a bell was drawn: {said:?}");
    assert!(
        said.ends_with("dddd \u{b7} i types to the cell"),
        "{said:?}"
    );
}

/// What the note leaves out of an ask is marked, and once: an ask
/// of more squares than it keeps, and one of few squares and more
/// letters than it reads, each end in the one mark before the key.
#[test]
fn what_a_note_leaves_out_of_an_ask_is_marked_once() {
    let key = " \u{b7} i types to the cell";
    let sentences = "Shall I land it or hold it for your read? ".repeat(16);
    let marked = format!("Shall I land it? e{}", "\u{301}".repeat(600));
    for asks in [sentences, marked] {
        let mut opened = come_to_one_that_asks(74, &asks);
        opened.window.draw().expect("it draws");
        let kept: Vec<String> = opened.window.recorded.told.words(None).collect();
        let ask = kept.iter().find_map(|said| said.strip_suffix(key));
        let ask = ask.expect("a note that ends in the key");
        assert!(ask.ends_with('\u{2026}'), "unmarked: {ask:?}");
        assert!(!ask.ends_with("\u{2026}\u{2026}"), "marked twice: {ask:?}");
    }
}

/// What the row under the line says once the terminal is made
/// `columns` wide.
fn at_width(opened: &mut Opened, columns: u16) -> String {
    let resized = Told::Terminal(Event::Resize(columns, 15), Instant::now());
    opened.window.hear(resized).expect("it hears its new size");
    under(opened)
}

/// What the row under the line says as he comes to a cell whose ask
/// is far longer than a window of `columns` has room for.
fn asked_at_length(columns: u16) -> String {
    under(&come_to_one_that_asks(columns, LONG))
}

/// A window of `columns` that has just come to a cell that `asks`.
fn come_to_one_that_asks(columns: u16, asks: &str) -> Opened {
    let mut opened = opened_in(ONCE, (columns, 15));
    comes_to_ask(&mut opened, asks);
    opened
}

/// Brings a window just opened to a cell that `asks`.
fn comes_to_ask(opened: &mut Opened, asks: &str) {
    opened.until("ready");
    opened.gives();
    let mut lanes = says("NEARBY", "lanes Are Woven", "needs-you");
    lanes["asks"] = json!(asks);
    node_says(opened, &[lanes]);
    opened.waits(&[]);
    let at = Instant::now() + Duration::from_secs(60);
    opened.struck_at(KeyCode::Char('n'), KeyModifiers::ALT, at);
    opened.hears_joined("NEARBY", "echo at NEARBY; sleep 30");
    opened.until("at NEARBY");
}
