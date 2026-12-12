//! A screen parted at its headings, where a page says which rows
//! those are: the boxes on one ground that nothing else on it is
//! drawn on. Vim's `gO` lists a page's headings and its `]]` and `[[`
//! go from one to the next; a page of rows by their grounds alone has
//! hundreds of parts and no heading among them.
//!
//! Each box on that ground begins a part, which runs to the next such
//! box whatever is drawn between: answers, calls and what was heard
//! are all under the heading over them. A row of words on the plain
//! ground with no row between it and the box is the heading's too, and
//! its first line: the page's word of the box, as when it was typed.
//! What stands over the first heading is one part, by its first line,
//! and so is a screen with no heading at all, so there is always
//! somewhere to go back to and never a list of nothing where the
//! screen holds words.
//!
//! Nothing here knows what page draws so: whoever shows the screen
//! says the ground (src/cell.rs), and where it says none the screen
//! parts by its rows' grounds as every screen does.

use std::collections::HashMap;

use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::Term;
use alacritty_terminal::vte::ansi::{Color, NamedColor};

use super::{Part, said, stepped, worded};

/// The parts a screen falls into at its headings, the boxes on the
/// ground `heads`, from the first row it keeps to its last: each
/// said by the row over its box, where one stands on it, and then
/// the box's first line, and holding every line down to the next.
pub fn of<T>(screen: &Term<T>, heads: Color) -> Vec<Part> {
    let (mut parts, topped) = scan(screen, heads, true);
    let mut begun: HashMap<String, usize> = HashMap::new();
    for (part, topped) in parts.iter_mut().zip(topped) {
        let mut lines = part.lines.iter().map(|(_, line)| line.as_str());
        let first = lines.next().unwrap_or_default();
        let says = match lines.next().filter(|_| topped) {
            Some(words) => format!("{first}  {words}"),
            None => first.to_owned(),
        };
        let above = begun.entry(says.clone()).or_default();
        part.key = format!("{says}\n{above}");
        *above += 1;
        part.says = says;
    }
    parts
}

/// Those parts not yet named, each with every line it holds where
/// `whole` and with its first alone where not, and whether each
/// one's first line is a row that stood on its box. A row's words are
/// read only where a part keeps them: a record keeps a hundred
/// thousand rows, and a key that goes to a part's first line asks at
/// every press.
fn scan<T>(screen: &Term<T>, heads: Color, whole: bool) -> (Vec<Part>, Vec<bool>) {
    let grid = screen.grid();
    let plain = Color::Named(NamedColor::Background);
    let mut taking = Taking {
        screen,
        whole,
        parts: Vec::new(),
        topped: Vec::new(),
    };
    // The row over this one where it holds words on the plain
    // ground: whose it is, the row under it says.
    let mut held: Option<usize> = None;
    let mut boxed = false;
    let kept = screen.topmost_line().0..=screen.bottommost_line().0;
    for (down, line) in kept.enumerate() {
        let squares = &grid[Line(line)];
        let ground = squares[Column(0)].bg;
        let begins = ground == heads && !boxed;
        boxed = ground == heads;
        let over = held.take();
        if begins {
            taking.parts.push(Part::begun(over.unwrap_or(down), false));
            taking.topped.push(over.is_some());
        }
        if let Some(at) = over {
            taking.row(at);
        }
        if !worded(squares, grid.columns()) {
            continue;
        }
        if ground == plain {
            held = Some(down);
        } else {
            taking.row(down);
        }
    }
    if let Some(at) = held {
        taking.row(at);
    }
    (taking.parts, taking.topped)
}

/// The parts a screen is being read into, and how much of each.
struct Taking<'a, T> {
    screen: &'a Term<T>,
    whole: bool,
    parts: Vec<Part>,
    topped: Vec<bool>,
}

impl<T> Taking<'_, T> {
    /// Takes a row that holds words, as many down from the first the
    /// screen keeps, into the last part, or into a part begun at that
    /// row where there is none yet: what stands over the first
    /// heading.
    fn row(&mut self, down: usize) {
        if self.parts.is_empty() {
            self.parts.push(Part::begun(down, false));
            self.topped.push(false);
        }
        let Some(part) = self.parts.last_mut() else {
            return;
        };
        let grid = self.screen.grid();
        let line = self.screen.topmost_line() + down;
        let read = self.whole || part.lines.is_empty();
        let text = read.then(|| said(&grid[line], grid.columns()));
        part.takes(down, text.as_ref(), self.whole);
    }
}

/// The row `]]` goes to from where the window's own cursor stands, or
/// `[[`, among the parts the screen falls into at its headings on the
/// ground `heads`: as `along` says of a screen's parts by its rows'
/// grounds, a count and the screen's two ends with it.
pub fn along<T>(screen: &Term<T>, heads: Color, back: bool, times: u32) -> usize {
    stepped(screen, &scan(screen, heads, false).0, back, times)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::written::{goes_on, screen};

    /// The ground of the headings in these cases, and a row of
    /// `words` on a ground from the screen's edge to its edge.
    const HEADS: Color = Color::Indexed(8);

    fn on(ground: u8, words: &str) -> String {
        format!("\x1b[48;5;{ground}m{words:<20}\x1b[m")
    }

    /// Two things typed, each a box of three rows with its words on
    /// the middle one: the first with a row on it and a call and an
    /// answer under it, the second with no row on it, under an
    /// answer of two lines that stands over the first.
    fn talked() -> String {
        let rows = [
            "Before.".to_owned(),
            "And on.".to_owned(),
            String::new(),
            "Mon 1 Jan 09:00".to_owned(),
            on(8, ""),
            on(8, " Run it"),
            on(8, ""),
            String::new(),
            on(22, " bash make"),
            String::new(),
            "It ran.".to_owned(),
            String::new(),
            on(8, ""),
            on(8, " Thanks"),
            on(8, ""),
            String::new(),
            "Welcome.".to_owned(),
        ];
        rows.join("\r\n")
    }

    /// A screen of twenty squares that keeps every row of `said`.
    fn tall(said: &str) -> Term<alacritty_terminal::event::VoidListener> {
        let mut tall = screen("");
        tall.resize(alacritty_terminal::term::test::TermSize::new(20, 24));
        goes_on(&mut tall, said);
        tall
    }

    #[test]
    fn a_screen_parts_at_each_box_on_the_headings_ground_and_nowhere_else() {
        let parts = of(&tall(&talked()), HEADS);
        let said: Vec<(&str, usize, usize)> = parts
            .iter()
            .map(|part| (part.says.as_str(), part.down, part.rows))
            .collect();
        let headed = [
            ("Before.", 0, 2),
            ("Mon 1 Jan 09:00  Run it", 3, 8),
            ("Thanks", 12, 5),
        ];
        assert_eq!(said, headed, "what each part says, where and how far");
        let folded = parts
            .iter()
            .any(|part| part.folded || !part.boxes.is_empty());
        assert!(!folded, "a heading's part is no fold and holds none");
        // Every line under a heading is its part's, so what is typed
        // in the list finds a thing he typed by what came of it.
        let under: Vec<&str> = parts[1]
            .lines
            .iter()
            .map(|(_, line)| line.as_str())
            .collect();
        let lines = ["Mon 1 Jan 09:00", "Run it", "bash make", "It ran."];
        assert_eq!(under, lines, "the lines of the first heading's part");
        assert_eq!(
            parts[1].row(""),
            3,
            "the row Return goes to: the one on the box"
        );
        assert_eq!(
            parts[2].row(""),
            13,
            "and the box's words where none is on it"
        );
    }

    #[test]
    fn the_keys_read_a_parts_first_line_alone_and_go_where_the_list_does() {
        let talk = tall(&talked());
        let (firsts, topped) = scan(&talk, HEADS, false);
        let kept: Vec<usize> = firsts.iter().map(|part| part.lines.len()).collect();
        assert_eq!(kept, [1, 1, 1], "the lines each part keeps for the keys");
        assert_eq!(topped, [false, true, false], "which have a row on the box");
        let rows = |parts: &[Part]| -> Vec<(usize, usize, usize)> {
            let each = parts.iter();
            each.map(|part| (part.down, part.rows, part.row("")))
                .collect()
        };
        assert_eq!(
            rows(&firsts),
            rows(&of(&talk, HEADS)),
            "where each part begins, how far it runs and the row a key goes to"
        );
    }

    #[test]
    fn a_screen_with_no_heading_is_one_part_and_an_empty_one_none() {
        let answered = "I looked.\r\n\r\n".to_owned() + &on(22, " bash ls") + "\r\nDone.";
        let parts = of(&tall(&answered), HEADS);
        let said: Vec<(&str, usize, usize)> = parts
            .iter()
            .map(|part| (part.says.as_str(), part.down, part.rows))
            .collect();
        assert_eq!(said, [("I looked.", 0, 4)], "one part, by its first line");
        assert!(
            of(&tall(""), HEADS).is_empty(),
            "a screen that holds nothing"
        );
    }

    #[test]
    fn headings_that_say_the_same_are_told_apart_by_how_many_are_above() {
        let rows = [
            on(8, " Again"),
            "Yes.".to_owned(),
            String::new(),
            on(8, " Again"),
        ];
        let parts = of(&tall(&rows.join("\r\n")), HEADS);
        let keys: Vec<&str> = parts.iter().map(|part| part.key.as_str()).collect();
        assert_eq!(keys, ["Again\n0", "Again\n1"], "each part's key");
    }

    #[test]
    fn the_keys_go_from_heading_to_heading_by_a_count_and_stop_at_the_ends() {
        let mut talk = tall(&talked());
        let top = talk.topmost_line().0;
        let mut from = |row: i32, back: bool, times: u32| {
            talk.vi_mode_cursor.point.line = Line(top + row);
            along(&talk, HEADS, back, times)
        };
        assert_eq!(from(0, false, 1), 3, "on from what is over the first");
        assert_eq!(from(3, false, 1), 13, "on from a heading's first row");
        assert_eq!(from(10, false, 1), 13, "on from an answer under a heading");
        assert_eq!(from(0, false, 2), 13, "two on");
        assert_eq!(
            from(13, false, 1),
            23,
            "past the last, the screen's last row"
        );
        assert_eq!(from(16, true, 1), 13, "back to the heading it is under");
        assert_eq!(from(13, true, 1), 3, "back from a heading's first row");
        assert_eq!(from(16, true, 2), 3, "two back");
        assert_eq!(
            from(3, true, 1),
            0,
            "back from the first to what is over it"
        );
        assert_eq!(from(0, true, 1), 0, "before the first part, the first row");
    }
}
