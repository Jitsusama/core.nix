//! The portal's one line, under the cell: which cell this is and how it
//! stands at the left, how many cells need Joel and how many are stuck at
//! the right, and before them the mode whenever the keys aren't going to
//! the cell. It says nothing the cell's own status line says, and nothing
//! the desktop says (docs/design.md, One Home for Each Fact).
//!
//! Short of room it gives way in one order, each thing going without a
//! trace: how far back the cell is scrolled, the standing's word (its
//! mark still says it), the counts' words (their marks and numbers stay),
//! the name to fewer whole words, the stuck count, then the name. The
//! count that needs him goes last of all, and the mode never: words in
//! the counts' place, a note or a node gone silent, give way as the
//! counts do, to their fewest words and then whole, and are never drawn
//! over what's at their left. A note with no room even so leaves the
//! line as it reads with none.

use crossterm::style::Color;
use terminal_kit::layout::{cut, one_line, width};

use crate::cells::{Cell, Standing};
use crate::frame::{Frame, Style};
use crate::theme::Theme;

/// Where the keys go, as the line says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode<'a> {
    /// To the cell, the window at rest, which the line names by nothing.
    Cell,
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
        Mode::Cell => {}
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

    fn resting(cell: &Cell) -> Says<'_> {
        Says {
            mode: Mode::Cell,
            cell,
            back: 0,
            wanting: Some((7, 2)),
            note: None,
        }
    }

    #[test]
    fn with_room_it_says_the_cell_how_it_stands_and_who_needs_him() {
        let cell = cell(Standing::Moving);
        assert_eq!(
            at(80, &resting(&cell)),
            " > Gate on a Room for the Whole Harbour \u{b7} moving       \
             W 7 need you \u{b7} ! 2 stuck"
        );
    }

    #[test]
    fn it_gives_way_in_its_one_order_as_the_window_narrows() {
        let cell = cell(Standing::Moving);
        let says = resting(&cell);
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
                ..resting(&cell)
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
            ..resting(&cell)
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
            ..resting(&cell)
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
            ..resting(&cell)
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
        assert_eq!(at(80, &resting(&cell)).find("NOR"), None);
        let normal = Says {
            mode: Mode::Normal,
            ..resting(&cell)
        };
        assert_eq!(&at(80, &normal)[..21], " NOR o Gate on a Room");
    }

    #[test]
    fn a_command_being_typed_takes_the_line_and_holds_the_caret() {
        let cell = cell(Standing::Quiet);
        let says = Says {
            mode: Mode::Command("qu"),
            ..resting(&cell)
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
            ..resting(&cell)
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
            ..resting(&cell)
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
            ..resting(&needing)
        };
        assert_eq!(
            at(80, &alone),
            " W Gate on a Room for the Whole Harbour \u{b7} needs you"
        );
        assert_eq!(
            at(80, &resting(&needing)).trim_end().rsplit("  ").next(),
            Some("W 6 more need you \u{b7} ! 2 stuck")
        );
        let stuck = cell(Standing::Stuck);
        assert_eq!(
            at(80, &resting(&stuck)).trim_end().rsplit("  ").next(),
            Some("W 7 need you \u{b7} ! 1 more stuck")
        );
    }

    #[test]
    fn a_count_left_without_its_words_is_of_every_cell() {
        let needing = cell(Standing::NeedsYou);
        assert_eq!(
            at(40, &resting(&needing)).trim_end().rsplit("  ").next(),
            Some("W 7 \u{b7} ! 2"),
            "the figure the launcher gives, with no word left to say one was left out"
        );
        let alone = Says {
            wanting: Some((1, 0)),
            ..resting(&needing)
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
            at(34, &resting(&cell)),
            " > Gate on a Room\u{2026}      W 7 \u{b7} ! 2"
        );
    }

    #[test]
    fn a_node_that_stopped_answering_is_said_in_the_counts_place() {
        let cell = cell(Standing::Moving);
        let says = Says {
            wanting: None,
            ..resting(&cell)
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
            ..resting(&cell)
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
