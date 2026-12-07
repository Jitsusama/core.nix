//! The portal's one line, under the cell. While the keys are the cell's
//! it says only what the cell's own program can't know: how many cells
//! need Joel, where this one stands among them, and the chord that opens
//! the next, at the right, and nothing while none does. Which cell this
//! is and how it stands are the cell's own to say there, as pi's status
//! line does, so the line is no second one under it. Once he takes the
//! keys he is choosing among cells, and the line says the one shown: its
//! name and how it stands at the left, how many others need him and how
//! many are stuck at the right, and before them the mode whenever the
//! keys are the window's. It says nothing the desktop says
//! (docs/design.md, One Home for Each Fact).
//!
//! Short of room at rest, the chord goes first, then the words, which
//! leaves the count of every cell that needs him. Otherwise it gives
//! way in one order, each thing going without a trace: how far back the
//! cell is scrolled, the standing's word (its mark still says it), the
//! counts' words (their marks and numbers stay), the name to fewer
//! whole words, the stuck count, then the name. The
//! count that needs him goes last of all, and the mode never: words in
//! the counts' place, a note or a node gone silent, give way as the
//! counts do, to their fewest words and then whole, and are never drawn
//! over what's at their left. A note with no room even so leaves the
//! line as it reads with none.
//!
//! Long because what gives way to what is tested here beside it, a
//! width of window at a time.

use crossterm::style::Color;
use terminal_kit::layout::{cut, one_line, width};

use crate::cells::{Cell, Standing};
use crate::frame::{Frame, Style};
use crate::theme::Theme;

/// Where the keys go, as the line says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode<'a> {
    /// To the cell, the window at rest, which the line names by nothing
    /// and says nothing of that the cell's own program says.
    Cell,
    /// To the finder floating over the cell, whose prompt says where
    /// the keys go: the line names no mode, and says the cell under it
    /// as it does in Normal.
    Finder,
    /// To the portal: standing on the cell and acting on it.
    Normal,
    /// To the portal's command line, with what's typed on it.
    Command(&'a str),
}

/// What the line says.
#[derive(Clone, Copy, Debug)]
pub struct Says<'a> {
    pub mode: Mode<'a>,
    pub cell: &'a Cell,
    /// How many lines back the cell's screen is scrolled.
    pub back: usize,
    /// How many cells need Joel, and how many are stuck, anywhere; none
    /// while the node isn't answering, since a count last heard is no
    /// count now.
    pub wanting: Option<(usize, usize)>,
    /// Where the cell shown stands among those that need him, counted
    /// from one in the order the finder lists them; none where it
    /// isn't one of them.
    pub place: Option<usize>,
    /// The chord that opens the next cell that needs him from inside a
    /// cell, and the verb it does, as the line names them at rest.
    pub onward: Option<(&'a str, &'a str)>,
    /// Words for the moment, in the counts' place, as parts the line
    /// joins: what a key with no meaning here would do instead, or the
    /// commands that could finish the one being typed.
    pub note: Option<&'a [String]>,
}

/// The fewest squares a name is cut to before it gives way whole.
const NAME: usize = 12;
/// The squares kept clear between the line's two sides.
const GAP: usize = 2;
/// The squares kept clear at each end of the line.
const INSET: u16 = 1;

type Span = (String, Style);

fn spans_width(spans: &[Span]) -> usize {
    spans.iter().map(|(words, _)| width(words)).sum()
}

/// A mark and the space after it, which a wide mark needs to be drawn
/// whole (docs/commands.md, A mark and its space); nothing for a mark
/// this terminal doesn't draw.
pub(crate) fn marked(theme: &Theme, names: &[&str], role: &str) -> Option<Span> {
    let mark = theme.mark(names);
    (!mark.is_empty()).then(|| (format!("{mark} "), Style::inked(theme.ink(role))))
}

/// The mark a standing wears and the role it's drawn in: what needs Joel
/// in the alert's, as everything waiting on him is, a stuck cell in the
/// warning's, and one that's quiet or dormant muted.
pub(crate) fn standing_mark(standing: Standing) -> (&'static [&'static str], &'static str) {
    match standing {
        Standing::NeedsYou => (&["waitsOnJoel", "on"], "alert"),
        Standing::Stuck => (&["caution"], "warning"),
        Standing::Moving => (&["running"], "program"),
        Standing::Quiet | Standing::Unsaid => (&["pending"], "muted"),
        Standing::Dormant => (&["stopped"], "muted"),
    }
}

/// What has given way: how many steps of the line's order have been
/// taken, each keeping what the last gave up, and then what the name
/// and the stuck count give.
#[derive(Clone, Copy, Default)]
struct Given {
    /// 1 once how far back has gone, 2 the standing's word, 3 the
    /// counts' words.
    steps: u8,
    /// The most squares the name may take, where it's cut.
    name: Option<usize>,
    stuck: bool,
}

/// The steps taken before the name gives anything.
const STEPS: u8 = 3;

fn left(says: &Says, theme: &Theme, given: Given) -> Vec<Span> {
    let muted = Style::inked(theme.ink("muted"));
    let separator = format!(" {} ", theme.mark(&["separator"]));
    let mut spans = Vec::new();
    match says.mode {
        // At rest the cell says itself, in its own program's words.
        Mode::Cell => return spans,
        Mode::Finder => {}
        Mode::Normal => spans.push(("NOR ".to_owned(), Style::inked(theme.ink("accent")))),
        Mode::Command(typed) => {
            spans.push(("CMD ".to_owned(), Style::inked(theme.ink("accent"))));
            spans.push((":".to_owned(), Style::inked(theme.ink("accent"))));
            spans.push((
                one_line(typed).into_owned(),
                Style::inked(theme.ink("text")),
            ));
            return spans;
        }
    }
    let (marks, role) = standing_mark(says.cell.standing);
    spans.extend(marked(theme, marks, role));
    let name = match given.name {
        Some(0) => String::new(),
        Some(room) => cut_clean(&says.cell.name, room),
        None => one_line(&says.cell.name).into_owned(),
    };
    let named = !name.is_empty();
    if named {
        spans.push((name, Style::inked(theme.ink("strong"))));
    }
    let word = says.cell.standing.word();
    if given.steps < 2 && !word.is_empty() {
        if named {
            spans.push((separator.clone(), muted));
        }
        spans.push((word.to_owned(), muted));
    }
    if given.steps < 1 && says.back > 0 {
        spans.push((separator, muted));
        let lines = if says.back == 1 { "line" } else { "lines" };
        spans.push((format!("{} {lines} back", says.back), muted));
    }
    spans
}

/// A name cut as the kit cuts one, at a whole word, with no comma, colon
/// or dash left hanging before the cut's mark.
fn cut_clean(name: &str, room: usize) -> String {
    const CUT: char = '\u{2026}';
    let cut = cut(name, room);
    match cut.strip_suffix(CUT) {
        Some(kept) if *cut != *one_line(name) => {
            let kept = kept.trim_end_matches([',', ';', ':', '-', '\u{2013}', '\u{2014}', ' ']);
            format!("{kept}{CUT}")
        }
        _ => cut,
    }
}

/// What the right side counts of one standing. With its words it counts
/// the cells besides the one shown, and says "more" where the shown cell
/// is one of them: the cell in the window says its own standing at the
/// left, so nothing is said twice. As a number alone it counts every
/// such cell, the figure the launcher and the map give, since no word
/// is left to say one was left out. Nothing either way while none is
/// elsewhere.
fn counted(count: usize, shown: bool, bare: bool) -> (usize, &'static str) {
    let elsewhere = count.saturating_sub(usize::from(shown));
    match (elsewhere, bare, shown) {
        (0, _, _) => (0, ""),
        (_, true, _) | (_, false, false) => (count, ""),
        (_, false, true) => (elsewhere, "more "),
    }
}

/// What stands between two parts said side by side on the line.
pub(crate) fn separator(theme: &Theme) -> String {
    format!(" {} ", theme.mark(&["separator"]))
}

/// The right side while the keys are the cell's: how many need him
/// under their mark, as "2 of 5 need you" where the cell shown is one
/// of them, and the chord that opens the next while another does. The
/// chord goes first as the window narrows, then the words, leaving
/// the count of every such cell, as the launcher gives it.
fn at_rest(says: &Says, theme: &Theme, needs: usize, given: Given) -> Vec<Span> {
    let mut spans: Vec<Span> = marked(theme, &["waitsOnJoel", "on"], "alert")
        .into_iter()
        .collect();
    if given.steps >= STEPS {
        spans.push((needs.to_string(), Style::inked(theme.ink("text"))));
        return spans;
    }
    let need = if needs == 1 { "needs" } else { "need" };
    let words = match says.place {
        Some(place) => format!("{place} of {needs} {need} you"),
        None => format!("{needs} {need} you"),
    };
    spans.push((words, Style::inked(theme.ink("text"))));
    let others = needs.saturating_sub(usize::from(says.place.is_some()));
    if let Some((chord, verb)) = says.onward.filter(|_| others > 0 && given.steps < 1) {
        let muted = Style::inked(theme.ink("muted"));
        spans.push((separator(theme), muted));
        spans.push((format!("{chord} {verb}"), muted));
    }
    spans
}

fn right(says: &Says, theme: &Theme, given: Given) -> Vec<Span> {
    let text = Style::inked(theme.ink("text"));
    let muted = Style::inked(theme.ink("muted"));
    let bare = given.steps >= STEPS;
    if let Some(note) = says.note {
        // A note's first part is what it has to say; the rest is what
        // could be done instead, which goes as the counts' words go.
        let separator = separator(theme);
        let parts = if bare {
            &note[..note.len().min(1)]
        } else {
            note
        };
        return vec![(one_line(&parts.join(&separator)).into_owned(), muted)];
    }
    if let Mode::Command(_) = says.mode {
        return Vec::new();
    }
    let Some((needs, stuck)) = says.wanting else {
        let mut spans: Vec<Span> = marked(theme, &["caution"], "warning").into_iter().collect();
        let words = if bare {
            "node silent"
        } else {
            "the node isn't answering"
        };
        spans.push((words.to_owned(), muted));
        return spans;
    };
    if says.mode == Mode::Cell {
        return if needs == 0 {
            Vec::new()
        } else {
            at_rest(says, theme, needs, given)
        };
    }
    let (needs, more_need) = counted(needs, says.cell.standing == Standing::NeedsYou, bare);
    let (stuck, more_stuck) = counted(stuck, says.cell.standing == Standing::Stuck, bare);
    let mut spans = Vec::new();
    if needs > 0 {
        spans.extend(marked(theme, &["waitsOnJoel", "on"], "alert"));
        let words = match (bare, needs) {
            (true, _) => needs.to_string(),
            (false, 1) => format!("1 {more_need}needs you"),
            (false, _) => format!("{needs} {more_need}need you"),
        };
        spans.push((words, text));
    }
    if stuck > 0 && !given.stuck {
        if !spans.is_empty() {
            spans.push((separator(theme), muted));
        }
        spans.extend(marked(theme, &["caution"], "warning"));
        let words = if bare {
            stuck.to_string()
        } else {
            format!("{stuck} {more_stuck}stuck")
        };
        spans.push((words, text));
    }
    spans
}

/// The line's two sides as they fit `room` squares: whole where they
/// do, else with the least given up, in the line's one order.
fn fitted(says: &Says, theme: &Theme, room: usize) -> (Vec<Span>, Vec<Span>) {
    let sides = |given: Given| (left(says, theme, given), right(says, theme, given));
    let fits = |(left, right): &(Vec<Span>, Vec<Span>)| {
        let gap = if left.is_empty() || right.is_empty() {
            0
        } else {
            GAP
        };
        spans_width(left) + gap + spans_width(right) <= room
    };
    let mut given = Given::default();
    loop {
        let drawn = sides(given);
        if fits(&drawn) {
            return drawn;
        }
        if given.steps == STEPS {
            break;
        }
        given.steps += 1;
    }
    // The name gives up its last words until the line fits, or until it
    // would be too short to say which cell this is.
    let cut_to = |given: Given| {
        let nameless = sides(Given {
            name: Some(0),
            ..given
        });
        let rest = spans_width(&nameless.0) + GAP + spans_width(&nameless.1);
        let least = NAME.min(width(&one_line(&says.cell.name)));
        room.checked_sub(rest).filter(|room| *room >= least)
    };
    for stuck in [false, true] {
        given.stuck = stuck;
        if let Some(name) = cut_to(given) {
            given.name = Some(name);
            return sides(given);
        }
    }
    given.name = Some(0);
    let (left, right) = sides(given);
    let taken = spans_width(&left) + if left.is_empty() { 0 } else { GAP };
    let right = held_to(right, room.saturating_sub(taken));
    if right.is_empty() && says.note.is_some() {
        // A note with no room to be said takes nothing's place: the
        // line says what it would with none.
        let unsaid = Says {
            note: None,
            ..*says
        };
        return fitted(&unsaid, theme, room);
    }
    (left, right)
}

/// The right side in the room the left leaves it: whole, or not at all,
/// since half a count, a mark alone or a note's first word says less
/// than nothing.
fn held_to(right: Vec<Span>, room: usize) -> Vec<Span> {
    if spans_width(&right) <= room {
        right
    } else {
        Vec::new()
    }
}

/// Draws the line on a row of the frame, and says the square the caret
/// stands on while a command is typed.
pub fn draw(frame: &mut Frame, row: u16, says: &Says, theme: &Theme) -> Option<u16> {
    let ground = theme.ink("sunken");
    let grounded = |style: Style| {
        if ground == Color::Reset {
            style
        } else {
            style.on(ground)
        }
    };
    frame.fill(0, row, frame.columns, grounded(Style::default()));
    let room = frame.columns.saturating_sub(INSET * 2);
    let (left, right) = fitted(says, theme, usize::from(room));
    let mut column = INSET;
    for (words, style) in &left {
        let rest = room.saturating_sub(column - INSET);
        column += frame.write(column, row, words, grounded(*style), rest);
    }
    let caret = matches!(says.mode, Mode::Command(_)).then_some(column);
    let wide = u16::try_from(spans_width(&right)).unwrap_or(u16::MAX);
    // The right side keeps to the right edge, and never starts before
    // the left's end, whatever was fitted.
    let mut at = (INSET + room).saturating_sub(wide).max(column);
    for (words, style) in &right {
        let rest = (INSET + room).saturating_sub(at);
        at += frame.write(at, row, words, grounded(*style), rest);
    }
    caret
}

#[cfg(test)]
mod tests {
    use super::*;

    fn theme() -> Theme {
        Theme::of(
            &[("accent", Color::DarkCyan), ("alert", Color::DarkRed)],
            &[
                ("separator", "\u{b7}"),
                ("waitsOnJoel", "W"),
                ("caution", "!"),
                ("running", ">"),
                ("pending", "o"),
                ("stopped", "#"),
            ],
        )
    }

    fn cell(standing: Standing) -> Cell {
        Cell {
            address: "GATE01".to_owned(),
            name: "Gate on a Room for the Whole Harbour".to_owned(),
            session: "id".to_owned(),
            standing,
        }
    }

    fn at(columns: u16, says: &Says) -> String {
        let mut frame = Frame::new(columns, 1);
        draw(&mut frame, 0, says, &theme());
        frame.row_text(0)
    }

    /// The line over a cell he is choosing among cells from, under the
    /// finder, where it names no mode.
    fn shown(cell: &Cell) -> Says<'_> {
        Says {
            mode: Mode::Finder,
            cell,
            back: 0,
            wanting: Some((7, 2)),
            place: None,
            onward: Some(("Alt+n", "next")),
            note: None,
        }
    }

    /// The line while the keys are the cell's.
    fn resting(cell: &Cell) -> Says<'_> {
        Says {
            mode: Mode::Cell,
            ..shown(cell)
        }
    }

    #[test]
    fn at_rest_it_says_only_who_needs_him_where_this_cell_stands_and_the_key_onward() {
        let cell = cell(Standing::NeedsYou);
        let among = Says {
            place: Some(2),
            ..resting(&cell)
        };
        let line = at(80, &among);
        assert_eq!(line.trim_start(), "W 2 of 7 need you \u{b7} Alt+n next");
        assert_eq!(
            line.chars().count(),
            79,
            "it isn't at the line's right: {line:?}"
        );
        // A cell that doesn't need him has no place among those that do.
        let moving = Cell {
            standing: Standing::Moving,
            ..cell.clone()
        };
        assert_eq!(
            at(80, &resting(&moving)).trim_start(),
            "W 7 need you \u{b7} Alt+n next"
        );
        // The only cell that needs him has no next to name, and none
        // needing him leaves the line empty: stuck cells aren't said.
        let alone = Says {
            wanting: Some((1, 2)),
            place: Some(1),
            ..resting(&cell)
        };
        assert_eq!(at(80, &alone).trim_start(), "W 1 of 1 needs you");
        let none = Says {
            wanting: Some((0, 2)),
            ..resting(&moving)
        };
        assert_eq!(at(80, &none), "");
        // A build with no such chord names none.
        let unnamed = Says {
            onward: None,
            ..among
        };
        assert_eq!(at(80, &unnamed).trim_start(), "W 2 of 7 need you");
    }

    #[test]
    fn at_rest_the_chord_goes_first_then_the_words_and_the_count_last() {
        let cell = cell(Standing::NeedsYou);
        let says = Says {
            place: Some(2),
            ..resting(&cell)
        };
        assert_eq!(
            [32, 31, 19, 18, 5, 4].map(|columns| at(columns, &says)),
            [
                " W 2 of 7 need you \u{b7} Alt+n next",
                "             W 2 of 7 need you",
                " W 2 of 7 need you",
                "              W 7",
                " W 7",
                "",
            ]
        );
    }

    #[test]
    fn at_rest_a_note_and_a_silent_node_are_said_as_they_are_elsewhere() {
        let cell = cell(Standing::Moving);
        let silent = Says {
            wanting: None,
            ..resting(&cell)
        };
        assert_eq!(at(80, &silent).trim_start(), "! the node isn't answering");
        let note = ["no other cell needs you".to_owned()];
        let noted = Says {
            note: Some(&note),
            ..resting(&cell)
        };
        assert_eq!(at(80, &noted).trim_start(), "no other cell needs you");
    }

    #[test]
    fn with_room_it_says_the_cell_how_it_stands_and_who_needs_him() {
        let cell = cell(Standing::Moving);
        assert_eq!(
            at(80, &shown(&cell)),
            " > Gate on a Room for the Whole Harbour \u{b7} moving       \
             W 7 need you \u{b7} ! 2 stuck"
        );
    }

    #[test]
    fn it_gives_way_in_its_one_order_as_the_window_narrows() {
        let cell = cell(Standing::Moving);
        let says = shown(&cell);
        let narrowing: Vec<String> = [70, 60, 48, 36, 24, 12]
            .into_iter()
            .map(|columns| at(columns, &says))
            .collect();
        assert_eq!(
            narrowing,
            [
                " > Gate on a Room for the Whole Harbour      W 7 need you \u{b7} ! 2 stuck",
                " > Gate on a Room for the Whole Harbour           W 7 \u{b7} ! 2",
                " > Gate on a Room for the Whole\u{2026}      W 7 \u{b7} ! 2",
                " > Gate on a Room\u{2026}        W 7 \u{b7} ! 2",
                " > Gate on a Room\u{2026}  W 7",
                " >      W 7",
            ]
        );
    }

    /// The words a line holds, a cut's mark aside.
    fn words(line: &str) -> Vec<String> {
        line.split_whitespace()
            .map(|word| word.trim_end_matches('\u{2026}').to_owned())
            .filter(|word| !word.is_empty())
            .collect()
    }

    #[test]
    fn the_mode_is_never_drawn_over_and_no_word_is_cut_part_way() {
        let cell = cell(Standing::Moving);
        let stray = ["j not here".to_owned(), "i types".to_owned()];
        let menu = ["q closes".to_owned(), "quit closes".to_owned()];
        let cases = [
            (Mode::Cell, None, Some((7, 2)), ""),
            (Mode::Cell, None, None, ""),
            (Mode::Finder, None, Some((7, 2)), ""),
            (Mode::Finder, None, None, ""),
            (Mode::Normal, None, Some((7, 2)), " NOR "),
            (Mode::Normal, Some(&stray[..]), Some((7, 2)), " NOR "),
            (Mode::Normal, None, None, " NOR "),
            (
                Mode::Command("q"),
                Some(&menu[..]),
                Some((7, 2)),
                " CMD :q ",
            ),
        ];
        for (mode, note, wanting, opens) in cases {
            let says = Says {
                mode,
                note,
                wanting,
                back: 1200,
                ..shown(&cell)
            };
            // A note with no room is left out, and the counts are said.
            let unsaid = Says { note: None, ..says };
            let mut whole = words(&at(400, &says));
            whole.extend(words(&at(400, &unsaid)));
            whole.extend(["node", "silent"].map(str::to_owned));
            for columns in 12..=140 {
                let line = at(columns, &says);
                assert!(
                    format!("{line} ").starts_with(opens),
                    "{columns} columns drew over the mode: {line:?}"
                );
                let cut: Vec<String> = words(&line)
                    .into_iter()
                    .filter(|word| !whole.contains(word))
                    .collect();
                assert_eq!(cut, [""; 0], "{columns} columns cut a word: {line:?}");
            }
        }
    }

    #[test]
    fn how_far_back_goes_first_and_a_short_name_stays_whole() {
        let cell = Cell {
            name: "Gate".to_owned(),
            ..cell(Standing::Moving)
        };
        let says = Says {
            back: 40,
            ..shown(&cell)
        };
        assert_eq!(
            [60, 44, 36, 20, 16].map(|columns| at(columns, &says)),
            [
                " > Gate \u{b7} moving \u{b7} 40 lines back   W 7 need you \u{b7} ! 2 stuck",
                " > Gate \u{b7} moving   W 7 need you \u{b7} ! 2 stuck",
                " > Gate    W 7 need you \u{b7} ! 2 stuck",
                " > Gate   W 7 \u{b7} ! 2",
                " > Gate     W 7",
            ]
        );
    }

    #[test]
    fn words_in_the_counts_place_give_way_as_the_counts_do() {
        let cell = cell(Standing::Moving);
        let silent = Says {
            wanting: None,
            ..shown(&cell)
        };
        assert_eq!(
            [56, 40, 20].map(|columns| at(columns, &silent)),
            [
                " > Gate on a Room for the Whole Harbour   ! node silent",
                " > Gate on a Room\u{2026}        ! node silent",
                " >    ! node silent",
            ]
        );
        let stray = ["j not here".to_owned(), "i types".to_owned()];
        let noted = Says {
            mode: Mode::Normal,
            note: Some(&stray),
            ..shown(&cell)
        };
        assert_eq!(
            [40, 20, 15].map(|columns| at(columns, &noted)),
            [
                " NOR > Gate on a Room\u{2026}       j not here",
                " NOR >   j not here",
                // With no room for it the line reads as with no note.
                " NOR >     W 7",
            ]
        );
    }

    #[test]
    fn it_names_the_mode_only_while_the_keys_go_to_the_portal() {
        let cell = cell(Standing::Quiet);
        assert_eq!(at(80, &shown(&cell)).find("NOR"), None);
        let normal = Says {
            mode: Mode::Normal,
            ..shown(&cell)
        };
        assert_eq!(&at(80, &normal)[..21], " NOR o Gate on a Room");
    }

    #[test]
    fn a_command_being_typed_takes_the_line_and_holds_the_caret() {
        let cell = cell(Standing::Quiet);
        let says = Says {
            mode: Mode::Command("qu"),
            ..shown(&cell)
        };
        let mut frame = Frame::new(40, 1);
        let caret = draw(&mut frame, 0, &says, &theme());
        assert_eq!(frame.row_text(0), " CMD :qu");
        assert_eq!(caret, Some(8), "the caret isn't after what's typed");
    }

    #[test]
    fn nothing_wanting_him_leaves_the_right_side_empty() {
        let cell = cell(Standing::Dormant);
        let says = Says {
            wanting: Some((0, 0)),
            ..shown(&cell)
        };
        assert_eq!(
            at(80, &says),
            " # Gate on a Room for the Whole Harbour \u{b7} dormant"
        );
    }

    #[test]
    fn one_cell_needing_him_is_said_in_the_singular() {
        let cell = cell(Standing::Moving);
        let says = Says {
            wanting: Some((1, 0)),
            ..shown(&cell)
        };
        assert_eq!(
            at(80, &says).trim_end().rsplit("  ").next(),
            Some("W 1 needs you")
        );
    }

    #[test]
    fn the_cell_shown_isn_t_counted_again_among_those_that_need_him() {
        let needing = cell(Standing::NeedsYou);
        let alone = Says {
            wanting: Some((1, 0)),
            ..shown(&needing)
        };
        assert_eq!(
            at(80, &alone),
            " W Gate on a Room for the Whole Harbour \u{b7} needs you"
        );
        assert_eq!(
            at(80, &shown(&needing)).trim_end().rsplit("  ").next(),
            Some("W 6 more need you \u{b7} ! 2 stuck")
        );
        let stuck = cell(Standing::Stuck);
        assert_eq!(
            at(80, &shown(&stuck)).trim_end().rsplit("  ").next(),
            Some("W 7 need you \u{b7} ! 1 more stuck")
        );
    }

    #[test]
    fn a_count_left_without_its_words_is_of_every_cell() {
        let needing = cell(Standing::NeedsYou);
        assert_eq!(
            at(40, &shown(&needing)).trim_end().rsplit("  ").next(),
            Some("W 7 \u{b7} ! 2"),
            "the figure the launcher gives, with no word left to say one was left out"
        );
        let alone = Says {
            wanting: Some((1, 0)),
            ..shown(&needing)
        };
        assert_eq!(
            at(30, &alone).trim_end(),
            " W Gate on a Room\u{2026}",
            "a cell that alone needs him gains no count as the window narrows"
        );
    }

    #[test]
    fn a_name_cut_leaves_no_comma_hanging_before_the_cut() {
        let cell = Cell {
            name: "Gate on a Room, Run in the Sandbox It Builds".to_owned(),
            ..cell(Standing::Moving)
        };
        assert_eq!(
            at(34, &shown(&cell)),
            " > Gate on a Room\u{2026}      W 7 \u{b7} ! 2"
        );
    }

    #[test]
    fn a_node_that_stopped_answering_is_said_in_the_counts_place() {
        let cell = cell(Standing::Moving);
        let says = Says {
            wanting: None,
            ..shown(&cell)
        };
        assert_eq!(
            at(80, &says).trim_end().rsplit("  ").next(),
            Some("! the node isn't answering")
        );
    }

    #[test]
    fn a_note_takes_the_counts_place_and_how_far_back_follows_the_name() {
        let cell = cell(Standing::Moving);
        let note = ["q does nothing".to_owned(), ":q closes".to_owned()];
        let says = Says {
            mode: Mode::Normal,
            back: 40,
            note: Some(&note),
            ..shown(&cell)
        };
        assert_eq!(
            at(100, &says),
            " NOR > Gate on a Room for the Whole Harbour \u{b7} moving \u{b7} 40 lines back     \
             q does nothing \u{b7} :q closes"
        );
    }

    #[test]
    fn the_line_wears_the_sunken_shade_where_the_theme_has_one() {
        let cell = cell(Standing::Moving);
        let sunken = Color::Rgb {
            r: 0x0d,
            g: 0x15,
            b: 0x12,
        };
        let theme = Theme::of(&[("sunken", sunken)], &[]);
        let mut frame = Frame::new(20, 1);
        draw(&mut frame, 0, &resting(&cell), &theme);
        assert!(
            (0..20).all(|column| frame.get(column, 0).style.ground == sunken),
            "a square of the line is on another ground"
        );
    }
}
