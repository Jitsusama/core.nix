//! What `y` takes from Normal on a cell's screen: Vim's objects under
//! an operator, as `yiw`, `yi(` and `yip` take them, whole lines, as
//! `yy` does, and what a motion crosses, as `yw` does (moved.rs).
//!
//! An object under an operator is what it is to a selection begun on
//! the cursor's square, but for what Vim's operators do at a line's
//! end, each followed here one for one. An object that ends on a
//! line that holds nothing takes the end of the line before and no
//! more. One that ends before a line's first square, as two of `iw`
//! from a line that holds nothing do and `i(` where only its indent
//! stands before the closing bracket, takes up to the last letter of
//! the line before; and where nothing but blanks stands before its
//! start, whole lines. A block that holds nothing takes nothing, and
//! the cursor still goes to where it would begin; words the screen's
//! edge stopped take nothing, and leave the cursor where they
//! stopped, as his editor's does. On the screen's last line, where
//! it holds nothing, `iw` is the end of the line before, as it is
//! to his editor.

use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Point};
use alacritty_terminal::term::Term;

use super::{Ended, Place, blocks, moved, paragraphs, quotes, words};
use crate::modes::{Object, Of, Span, Taken};
use crate::view;
use crate::words::{Kind, Word};

/// What an operator took: the two squares it holds between, the
/// first and the last, and whether by letters or by whole lines,
/// none where it holds nothing; where the cursor then goes; and
/// whether by letters it takes the end of its last line too, which
/// no selection by letters says of itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Took {
    pub held: Option<((Point, Point), Span)>,
    pub goes: Point,
    pub ends_its_line: bool,
}

impl Took {
    /// What his clipboard takes of it, from what the screen says of
    /// the squares it holds.
    pub fn copied(&self, mut held: String) -> String {
        if self.ends_its_line {
            held.push('\n');
        }
        held
    }
}

impl<T> Place<'_, T> {
    /// Whether nothing but blanks stands before it on its line.
    fn before_its_letters(&self) -> bool {
        let blank = |square: &Point| Word::Big.kind(self.screen.grid()[*square].c) == Kind::Blank;
        self.held.iter().take(self.at).all(blank)
    }

    /// The place after it on its line, which past its last letter is
    /// where it is.
    pub(super) fn after(mut self) -> Self {
        self.at = (self.at + 1).min(self.held.len());
        self
    }
}

/// What `y` takes from the square the cursor stands on, `times`
/// over: lines, one of Vim's objects, or what a motion crosses.
pub fn operated<T>(screen: &Term<T>, cursor: Point, taken: Taken, times: u32) -> Took {
    let nothing = Took {
        held: None,
        goes: cursor,
        ends_its_line: false,
    };
    let Object { around, of } = match taken {
        Taken::Lines => return lines(screen, cursor, times).unwrap_or(nothing),
        Taken::By(motion) => {
            return moved::moved(screen, cursor, motion, times).unwrap_or(nothing);
        }
        Taken::End { back } => return moved::ended(screen, cursor, back),
        Taken::Line => return moved::to_line(screen, cursor, times),
        Taken::Last { counted } => {
            return moved::to_last(screen, cursor, counted.then_some(times));
        }
        Taken::To { to, lines } => return moved::to_square(screen, cursor, to, lines),
        Taken::Percent => {
            let line = view::hundredths(screen, times);
            return line.map_or(nothing, |line| moved::to_line(screen, cursor, line));
        }
        Taken::Of(object) => object,
    };
    let alone = (cursor, cursor);
    match of {
        Of::Word(word) => {
            let (begins, end, ended) = words(screen, alone, (around, word), times);
            let start = Place::on(screen, begins, word);
            // From the screen's last line, where it holds nothing,
            // Vim's word ends on the line before, and its operator
            // takes from the earlier of the two to the later.
            let (start, end) = if end.stands() < start.stands() {
                (end, start)
            } else {
                (start, end)
            };
            match ended {
                Ended::Stopped => Took {
                    goes: end.square(),
                    ..nothing
                },
                Ended::On => between(&start, end.after(), false),
                Ended::Before => between(&start, end, true),
            }
        }
        Of::Block(opens, closes) => {
            block(screen, cursor, (around, opens, closes), times).unwrap_or(nothing)
        }
        Of::Quote(quote) => {
            let ends = quotes::taken(screen, alone, (around, quote), times);
            ends.map_or(nothing, |(first, last)| Took {
                held: Some(((first, last), Span::Letters)),
                goes: first,
                ..nothing
            })
        }
        Of::Paragraph => {
            let ends = paragraphs::taken(screen, alone, Span::Letters, around, times);
            ends.map_or(nothing, |((began, end), _)| {
                let first = Place::on(screen, began, Word::Big).rows.0;
                let first = Point::new(first, Column(0));
                Took {
                    held: Some(((first, end), Span::Lines)),
                    goes: first,
                    ..nothing
                }
            })
        }
    }
}

/// The cursor's line and those after it, `times` in all or as many
/// as the screen holds, the cursor left where it stands. None from
/// the screen's last line where more than it is asked, as his
/// editor takes none.
fn lines<T>(screen: &Term<T>, cursor: Point, times: u32) -> Option<Took> {
    let mut last = Place::on(screen, cursor, Word::Big);
    if times > 1 && last.on_the_last_line() {
        return None;
    }
    for _ in 1..times {
        if last.on_the_last_line() {
            break;
        }
        last.reads(last.rows.1 + 1);
    }
    Some(Took {
        held: Some(((cursor, Point::new(last.rows.0, Column(0))), Span::Lines)),
        goes: cursor,
        ends_its_line: false,
    })
}

/// What a block object takes under an operator. None where the
/// screen holds no such block.
fn block<T>(
    screen: &Term<T>,
    cursor: Point,
    (around, opens, closes): (bool, char, char),
    times: u32,
) -> Option<Took> {
    let stood = Place::on(screen, cursor, Word::Big);
    let (mut start, end) = blocks::round(&stood, true, (opens, closes), times)?;
    if around {
        return Some(between(&start, end.after(), false));
    }
    start.steps_on_a_letter();
    let mut last = end.clone();
    // Where its line's indent alone stands before the bracket that
    // closes it, the inside ends with the line before.
    let mut indented = last.at == 0;
    last.steps_back_a_letter();
    while last.in_the_indent() {
        indented = true;
        last.steps_back_a_letter();
    }
    if indented {
        last.steps_on_a_letter();
    } else {
        last = last.after();
    }
    Some(between(&start, last, true))
}

/// What's held from a place up to another, which isn't: `open` is
/// whether Vim's operator had its end left out, and so takes it back
/// from a line's first square to the end of the line before, or
/// takes whole lines where only blanks stand before its start.
pub(super) fn between<T>(start: &Place<'_, T>, mut end: Place<'_, T>, open: bool) -> Took {
    let goes = start.square();
    let took = |held, ends_its_line| Took {
        held,
        goes,
        ends_its_line,
    };
    if open && end.at == 0 && end.rows.0 > start.rows.0 {
        end.reads(end.rows.0 - 1);
        end.at = end.held.len();
        if start.before_its_letters() {
            let last = Point::new(end.rows.0, Column(0));
            return took(Some(((goes, last), Span::Lines)), false);
        }
    }
    if end.stands() <= start.stands() {
        return took(None, false);
    }
    // Up to a line's first square it's the end of the line before.
    let before = Point::new(end.rows.0 - 1, start.screen.last_column());
    let last = end.at.checked_sub(1).map_or(before, |at| end.held[at]);
    took(Some(((goes, last), Span::Letters)), end.at == 0)
}

#[cfg(test)]
pub(super) mod tests {
    use alacritty_terminal::event::VoidListener;
    use alacritty_terminal::selection::SelectionType;

    use super::super::tests::square;
    use super::*;
    use crate::written::screen;

    /// Six screens of six lines, twenty squares wide: words over
    /// lines that hold nothing and an indent; blocks of each kind,
    /// inside one another and over lines; a round block whose
    /// closing bracket stands after its line's indent, and one that
    /// holds nothing; quotes of each kind; and two of paragraphs.
    const SCREENS: [&str; 6] = [
        "on two  ab.cd\r\n\r\n  x (y\r\nz) end\r\n\r\nq",
        "f(a (b) c) [d\r\n  e] {\r\n  g h\r\n} (  )\r\n(\r\n)<i>",
        "r (s\r\n  t\r\n  ) u(v\r\nw\r\n)\r\n()",
        "a \"b c\" d 'e' `f`\r\n\"g\"  \"h\" i\r\n  'j k\r\nl \"m\\\" n\" o\r\n\r\np 'q'r's'",
        "a b\r\ncc\r\n\r\nd\r\n\r\n",
        "\r\nx\r\ny\r\n\r\nz\r\n",
    ];

    /// What Neovim 0.12.6 answered of `y` on them, an empty line
    /// between two screens' asks: from every square, each object of
    /// the screen's kind once, twice and for words and paragraphs
    /// three times over, and from every line `yy` alone and with
    /// counts. An ask is the cursor's line and square, the keys, and
    /// after the equals sign what its register then was, by letters
    /// (`v`) or by lines (`V`) or nothing (`-`), where its cursor
    /// went, and the text, a blank said `_` and a line's end `$`.
    const ASKED: &str = include_str!("operated.neovim.txt");

    /// What the keys after `y` ask, and how many times over.
    fn asked(keys: &str) -> (Taken, u32) {
        let figures = keys.chars().filter(char::is_ascii_digit);
        let times = figures.collect::<String>().parse().unwrap_or(1);
        let named: Vec<char> = keys.chars().filter(|key| !key.is_ascii_digit()).collect();
        let taken = match named[..] {
            ['y', 'y'] => Taken::Lines,
            ['y', way, of] => Taken::Of(Object {
                around: way == 'a',
                of: Of::named(of).expect("an object's key"),
            }),
            _ => panic!("{keys} is no ask"),
        };
        (taken, times)
    }

    /// What a screen then holds for his clipboard once `y` takes
    /// something `times` over with the cursor on a square: its kind,
    /// where the cursor goes, and the text, each as an ask says it.
    fn yanked(
        screen: &mut Term<VoidListener>,
        at: Point,
        (taken, times): (Taken, u32),
    ) -> (&'static str, Point, String) {
        screen.vi_mode_cursor.point = at;
        let took = crate::select::operated(screen, taken, times);
        let kind = match screen.selection.as_ref().map(|held| held.ty) {
            None => "-",
            Some(SelectionType::Lines) => "V",
            Some(_) => "v",
        };
        let text = took.copied(screen.selection_to_string().unwrap_or_default());
        (kind, took.goes, text.replace(' ', "_").replace('\n', "$"))
    }

    /// What an ask's keys have `y` take, and where on the screen its
    /// line and square are.
    type Read = (fn(&str) -> (Taken, u32), fn(&str) -> Point);

    /// The asks a screen answers otherwise than Neovim did, and how
    /// many were put to it.
    pub(in crate::objects) fn differing(
        screen: &mut Term<VoidListener>,
        asks: &str,
        (asked, placed): Read,
    ) -> (Vec<String>, usize) {
        let mut differ = Vec::new();
        let asks: Vec<&str> = asks.split_whitespace().collect();
        for ask in &asks {
            let (from, to) = ask.split_once('=').expect("an ask and its answer");
            let (at, keys) = from.split_once(';').expect("a square and keys");
            let to: Vec<&str> = to.splitn(3, ';').collect();
            let (kind, goes, text) = yanked(screen, placed(at), asked(keys));
            if (kind, goes, text.as_str()) != (to[0], placed(to[1]), to[2]) {
                differ.push(format!("{ask} took {kind};{goes:?};{text}"));
            }
        }
        (differ, asks.len())
    }

    #[test]
    fn y_takes_of_each_object_and_of_lines_what_neovim_s_takes_from_every_square() {
        let asks: Vec<&str> = ASKED.split("\n\n").collect();
        assert_eq!(asks.len(), SCREENS.len(), "a screen's asks are missing");
        let mut read = Vec::new();
        for (lines, asks) in SCREENS.into_iter().zip(asks) {
            let (differ, read_of) = differing(&mut screen(lines), asks, (asked, square));
            assert_eq!(differ, [""; 0], "{} of them differ", differ.len());
            read.push(read_of);
        }
        assert_eq!(read, [360, 584, 168, 672, 78, 60], "the asks read");
    }

    /// What Neovim 0.12.6 answered over five lines, the first of
    /// thirty letters, which the screen wraps onto two rows: a word
    /// that runs over the wrap, and what a count takes past the
    /// line's end, where the line's last row is no row of its own.
    const WRAPPED: &str = "\
        1,5;yiw=v;1,0;abcdefghijklmnopqrstuvwxyz 1,23;yiw=v;1,0;abcdefghijklmnopqrstuvwxyz \
        1,28;yaw=v;1,26;__yz 1,28;y2iw=v;1,28;yz$next 1,28;y3iw=v;1,28;yz$next_ \
        1,29;y2aw=v;1,28;yz$next_ 1,22;yy=V;1,22;abcdefghijklmnopqrstuvwxyz__yz$ \
        1,3;2yy=V;1,3;abcdefghijklmnopqrstuvwxyz__yz$next_one$ \
        1,20;yip=V;1,0;abcdefghijklmnopqrstuvwxyz__yz$next_one$ 1,26;yiw=v;1,26;__ \
        1,26;yaw=v;1,26;__yz 1,19;y2aw=v;1,0;abcdefghijklmnopqrstuvwxyz__yz \
        1,19;y3iw=v;1,0;abcdefghijklmnopqrstuvwxyz__yz 2,0;yiw=v;2,0;next \
        1,22;3yy=V;1,22;abcdefghijklmnopqrstuvwxyz__yz$next_one$$ 2,3;yy=V;2,3;next_one$ \
        1,28;y4iw=v;1,28;yz$next_one 4,0;3yy=V;4,0;c$d$ 2,5;y2aw=v;2,4;_one$$c \
        2,5;y3iw=v;2,5;one$$c$d";

    /// What it answered where words are counted past a line that
    /// begins at its first square, over lines that hold nothing
    /// and off the screen's last line: of lines `one (two three)`,
    /// `four`, none, `five` and two of none.
    const ENDS: &str = "\
        2,0;y2iw=V;2,0;four$$ 2,2;y2iw=V;2,0;four$$ 2,0;y3iw=v;2,0;four$$five \
        2,0;y2aw=v;2,0;four$$five 4,0;y2iw=V;4,0;five$$ 4,1;y3iw=-;6,0; 4,0;y2aw=v;4,0;five$$ \
        1,5;y9iw=-;6,0; 6,0;yiw=v;5,0;$ 5,0;y2iw=V;5,0;$ 3,0;yiw=-;3,0; 3,0;yaw=v;3,0;$five \
        3,0;y2iw=v;3,0;$five";

    #[test]
    fn words_counted_past_a_line_s_end_take_what_neovim_s_take_to_the_screen_s_last_line() {
        let mut screen = screen("one (two three)\r\nfour\r\n\r\nfive\r\n\r\n");
        let (differ, read) = differing(&mut screen, ENDS, (asked, square));
        assert_eq!(differ, [""; 0], "{} of them differ", differ.len());
        assert_eq!(read, 13, "the asks read");
    }

    #[test]
    fn a_line_the_screen_wrapped_is_one_line_to_what_y_takes_as_it_is_to_neovim() {
        let mut screen = screen("abcdefghijklmnopqrstuvwxyz  yz\r\nnext one\r\n\r\nc\r\nd");
        // Neovim's first line is the screen's first two rows, and
        // each line after it is a row lower than its number.
        let rowed = |at: &str| {
            let Point { line, column } = square(at);
            if line.0 > 0 {
                return Point::new(line + 1, column);
            }
            Point::new(line + i32::from(column.0 >= 20), Column(column.0 % 20))
        };
        let (differ, read) = differing(&mut screen, WRAPPED, (asked, rowed));
        assert_eq!(differ, [""; 0], "{} of them differ", differ.len());
        assert_eq!(read, 20, "the asks read");
    }
}
