//! Which rows of a cell's screen the window shows, set by the line its
//! own cursor is on, as his editor's window is: put at a row of the
//! view by `zt`, `zz` and `zb`, gone after once a key has taken the
//! cursor near an edge of the view or out of it, turned a page or
//! half of one by Ctrl+F, Ctrl+B, Ctrl+D and Ctrl+U, and the cursor
//! kept from the edges once a key has moved the view instead.
//!
//! The rules are Vim's own for its window (`update_topline`,
//! `scroll_cursor_top`, `scroll_cursor_bot`, `scroll_cursor_halfway`,
//! `cursor_correct` and `pagescroll`), for lines a row high each, and
//! the tests here hold them to what Neovim itself answered. A screen has no
//! rows under its newest and none over the oldest it keeps, so a line
//! near either end is put as near the row asked for as those let it
//! be, where his editor would show rows of nothing.
//!
//! A closed fold is one line to these rules, as it is to Vim's: the
//! lines are counted with what folds hide left out (`folds::Hidden`),
//! and a count is turned back to a line of the screen only where
//! the view or the cursor is moved.
//!
//! Long because each rule is held here to what Neovim answered,
//! case by case.

use alacritty_terminal::grid::{Dimensions, Scroll};
use alacritty_terminal::index::Line;
use alacritty_terminal::term::Term;

use crate::folds::Hidden;
use crate::modes::Put;

/// The lines his Neovim keeps over and under its cursor, its
/// `scrolloff` (modules/neovim/init.lua), written down here as the
/// reader and the launcher's drawers write it down.
const MARGIN: i32 = 4;

/// A window over a screen's lines as Vim counts them, from 1, a
/// closed fold one line: the rows it shows, the lines there are,
/// and the first line it shows.
#[derive(Clone, Copy)]
struct Window {
    rows: i32,
    lines: i32,
    first: i32,
}

/// How many lines have scrolled off a screen's top.
fn gone<T>(screen: &Term<T>) -> i32 {
    i32::try_from(screen.history_size()).unwrap_or(i32::MAX)
}

/// The first line a screen shows, as the screen counts its lines
/// from 1.
fn top<T>(screen: &Term<T>) -> i32 {
    let back = i32::try_from(screen.grid().display_offset()).unwrap_or(i32::MAX);
    gone(screen) - back + 1
}

impl Window {
    /// The window a screen shows with those lines hidden, and the
    /// line its own cursor is on.
    fn of<T>(screen: &Term<T>, hidden: &Hidden) -> (Self, i32) {
        let count = |lines: usize| i32::try_from(lines).unwrap_or(i32::MAX);
        let window = Self {
            rows: count(screen.screen_lines()),
            lines: hidden.row(count(screen.total_lines())),
            first: 1,
        };
        // A screen on its newest shows fewer rows than the window has
        // once a fold is closed among them, and the window is filled
        // from over them: it shows from no line past the last that
        // fills it, wherever the screen shows from.
        let window = window.from(hidden.row(top(screen)).min(window.last()));
        let line = gone(screen) + screen.vi_mode_cursor.point.line.0 + 1;
        (window, hidden.row(line))
    }

    /// The same window showing from another line.
    fn from(self, first: i32) -> Self {
        Self { first, ..self }
    }

    /// The last line a window can show from: a screen fills its
    /// window, so none shows rows past the newest.
    fn last(self) -> i32 {
        (self.lines - self.rows + 1).max(1)
    }

    /// The first line under the window.
    fn under(self) -> i32 {
        self.first + self.rows
    }

    /// Where the window shows from with a line in its middle: of an
    /// even count of rows the upper of its two middle rows, or the
    /// lower where Vim takes its lines over the cursor first.
    fn middle(self, line: i32, lower: bool) -> i32 {
        let row = if lower {
            self.rows / 2
        } else {
            (self.rows - 1) / 2
        };
        (line - row).clamp(1, self.last())
    }

    /// Where the window shows from once it has gone up to a line near
    /// its top: far enough to keep the margin over the line, or with
    /// the line in the middle where the margins don't both fit.
    fn up_to(self, line: i32) -> i32 {
        let mut used = 1;
        let mut scrolled = i32::from(line < self.first);
        let mut over = 0;
        let (mut top, mut bottom) = (line - 1, line + 1);
        let mut first = line;
        while top > 0 {
            if top < self.first {
                scrolled += 1;
            }
            if (first >= self.first || scrolled > 1) && over >= MARGIN {
                break;
            }
            used += 1;
            if over < MARGIN && bottom < self.lines {
                used += 1;
            }
            if used > self.rows {
                break;
            }
            over += 1;
            first = top;
            top -= 1;
            bottom += 1;
        }
        if used > self.rows {
            return self.middle(line, false);
        }
        first.min(self.first).min(line)
    }

    /// Where the window shows from once it has gone down to a line
    /// near its end: by as few lines as keep the margin under the
    /// line, or with the line in the middle where the lines between,
    /// and as many after it, don't fit a window with it.
    fn down_to(self, line: i32) -> i32 {
        let under = self.under();
        let mut used = 1;
        let mut scrolled = i32::from(line >= under);
        let mut after = 0;
        let (mut top, mut bottom) = (line, line);
        while top > 1 {
            if (after >= MARGIN || bottom >= self.lines) && top <= under {
                break;
            }
            top -= 1;
            used += 1;
            if used > self.rows {
                break;
            }
            scrolled += i32::from(top >= under);
            if bottom < self.lines {
                bottom += 1;
                used += 1;
                if used > self.rows {
                    break;
                }
                if after < MARGIN || scrolled < 1 {
                    after += 1;
                    scrolled += i32::from(bottom >= under);
                }
            }
        }
        let by = match scrolled {
            ..=0 => 0,
            _ if used > self.rows => used,
            scrolled => scrolled,
        };
        if by >= self.rows && by > 1 {
            self.middle(line, true)
        } else {
            self.first + by
        }
    }

    /// Where the window shows from once it has looked at where its
    /// cursor went: where it did, while the line is in it and keeps
    /// its margins, and else after the line, the least it can where
    /// the line is near and by the middle where it's far off.
    fn follows(self, line: i32) -> i32 {
        let mut window = self;
        if self.first > 1 && line < self.first + MARGIN {
            // Half a window less a row, and never under two, is near.
            if self.first + MARGIN - line >= (self.rows / 2 - 1).max(2) {
                return self.middle(line, false);
            }
            window = self.from(self.up_to(line));
        }
        let under = window.under();
        if under > window.lines || line < under - MARGIN {
            window.first
        } else if line - under + MARGIN <= window.rows {
            window.down_to(line)
        } else {
            window.middle(line, false)
        }
    }

    /// Where the window comes to rest after its cursor: Vim looks
    /// again as it draws, which is what settles a window too short to
    /// keep both margins.
    fn settles(self, line: i32) -> i32 {
        self.from(self.follows(line)).follows(line)
    }

    /// Where the window shows from a page on or back, and the line
    /// its cursor goes to: two rows fewer than it shows, as Vim leaves
    /// two lines of the page before in sight, with the cursor the
    /// margin under the new first row going on, or over the new last
    /// going back. Back from the oldest line nothing moves. The line
    /// is counted from where Vim's window would show, which on the
    /// last page is past where a screen can.
    fn pages(self, line: i32, back: bool) -> (i32, i32) {
        let by = (self.rows - 2).max(1);
        // A window too short for both margins keeps its middle.
        let middle = (self.rows - 1) / 2;
        if !back {
            let first = self.first + by;
            let to = first + MARGIN.min(middle);
            return (first.min(self.last()), to.min(self.lines));
        }
        if self.first == 1 {
            return (1, line);
        }
        let first = (self.first - by).max(1);
        let to = first + (self.rows - 1 - MARGIN).max(middle);
        (first, to.min(self.lines))
    }

    /// The line the cursor is kept to once the view has moved under
    /// it: its own while that keeps the margins, and else the nearest
    /// that does. No margin is kept at an end of the screen, where no
    /// more lines are to be shown.
    fn keeps(self, line: i32) -> i32 {
        let under = self.under();
        let (mut above, mut below) = (MARGIN, MARGIN);
        if self.first == 1 {
            above = 0;
            below = below.min(self.rows / 2);
        }
        if under > self.lines {
            below = 0;
            above = above.min((self.rows - 1) / 2);
        }
        if line >= self.first + above && line < under - below {
            return line;
        }
        let (mut top, mut bottom) = (self.first, under - 1);
        let (mut over, mut beneath) = (0, 0);
        while (over < above || beneath < below) && top < bottom {
            if beneath < below && (beneath <= over || over >= above) {
                beneath += 1;
                bottom -= 1;
            }
            if over < above && (over < beneath || beneath >= below) {
                over += 1;
                top += 1;
            }
        }
        if top >= bottom {
            bottom
        } else if line < top && self.first > 1 {
            top
        } else if line > bottom && under <= self.lines {
            bottom
        } else {
            line
        }
    }
}

/// Shows the screen from that line, or as near it as its ends let it.
/// The grid is moved and not the screen asked to, which would take
/// a selection's end to the cursor and tell the window to look
/// again: the cell decides both, and the rules here leave the cursor
/// on a row that's shown. A view that's to stay is left as it is,
/// which may be showing from a line within a closed fold; and one
/// to show from the last line that fills it is the screen on its
/// newest, from where a cell is followed.
fn show<T>(screen: &mut Term<T>, hidden: &Hidden, first: i32) {
    let (window, _) = Window::of(screen, hidden);
    if first >= window.last() {
        screen.grid_mut().scroll_display(Scroll::Bottom);
    } else if first != window.first {
        let by = top(screen) - hidden.line(first);
        screen.grid_mut().scroll_display(Scroll::Delta(by));
    }
}

/// The first line of the screen a window shows with those lines
/// hidden, as the screen counts its lines from 1: the one the screen
/// shows from, or one over it where closed folds leave the screen's
/// own rows too few to fill the window.
pub fn first<T>(screen: &Term<T>, hidden: &Hidden) -> i32 {
    hidden.line(Window::of(screen, hidden).0.first)
}

/// How many rows back from the cell's newest the window shows, as
/// it counts them: none where its last row is the screen's last
/// line, however many lines closed folds hide between.
pub fn back<T>(screen: &Term<T>, hidden: &Hidden) -> usize {
    let (window, _) = Window::of(screen, hidden);
    usize::try_from(window.last() - window.first).unwrap_or(0)
}

/// Leaves the grid as the window it shows is to be kept once a key
/// of his has ended: on its newest where he `follows` the cell from
/// the window's last line, and else showing from the window's first
/// line, which the screen itself holds still as the cell goes on. A
/// window filled from over the screen's own view is the screen on
/// its newest, and left so would go on with the cell a row for each
/// line the cell adds, out from over the lines he's reading.
pub fn rests<T>(screen: &mut Term<T>, hidden: &Hidden, follows: bool) {
    let (window, _) = Window::of(screen, hidden);
    let scroll = if follows && window.first >= window.last() {
        Scroll::Bottom
    } else {
        Scroll::Delta(top(screen) - hidden.line(window.first))
    };
    screen.grid_mut().scroll_display(scroll);
}

/// Puts the line the window's own cursor is on at a row of the view,
/// the cursor left where it is on it: first or last but for the
/// margin, or in the middle.
pub fn put<T>(screen: &mut Term<T>, hidden: &Hidden, at: Put) {
    let (window, line) = Window::of(screen, hidden);
    let first = match at {
        // As Vim scrolls up to a line over the view: the margin is
        // left over it, or the line is centred where the rows can't
        // hold a margin on both sides of it.
        Put::Top => window.from(line).up_to(line),
        // Vim's middle row: of an even count, the upper of its two.
        Put::Middle => line - (window.rows - 1) / 2,
        // The view then goes after the cursor, which is what leaves
        // the margin under the line.
        Put::Bottom => line - (window.rows - 1),
    };
    let first = first.clamp(1, window.last());
    show(screen, hidden, window.from(first).settles(line));
}

/// Brings the view after a cursor that a key took to another line, as
/// Neovim's own window goes after its cursor: not at all while the
/// line is shown with its margin, the least that shows it so where
/// it's near, and with the line in the middle where it's far off.
pub fn bring<T>(screen: &mut Term<T>, hidden: &Hidden) {
    let (window, line) = Window::of(screen, hidden);
    show(screen, hidden, window.settles(line));
}

/// Brings the view after the cursor from where it showed before a key
/// moved the cursor, `back` lines from the newest: the screen's own
/// motions take the view with them a row at a time, where his editor's
/// window looks once at where its cursor ended.
pub fn bring_from<T>(screen: &mut Term<T>, hidden: &Hidden, back: usize) {
    let count = |lines: usize| i32::try_from(lines).unwrap_or(i32::MAX);
    let by = count(back) - count(screen.grid().display_offset());
    screen.grid_mut().scroll_display(Scroll::Delta(by));
    bring(screen, hidden);
}

/// Moves the view so many lines back, or on where that's under
/// nothing, as his editor's Ctrl+Y and Ctrl+E do: the window's own
/// cursor stays on its line while that keeps the margin from the
/// view's edges, and else goes to the nearest that does.
pub fn lines<T>(screen: &mut Term<T>, hidden: &Hidden, back: i32) {
    let (window, line) = Window::of(screen, hidden);
    let first = (window.first - back).clamp(1, window.last());
    turn(
        screen,
        hidden,
        window.from(first),
        line.clamp(first, first + window.rows - 1),
    );
}

/// Turns the view a page on, or back, and takes the window's own
/// cursor with it, as his editor's Ctrl+F and Ctrl+B do, in the
/// column it was in.
pub fn page<T>(screen: &mut Term<T>, hidden: &Hidden, back: bool) {
    let (window, line) = Window::of(screen, hidden);
    let (first, to) = window.pages(line, back);
    turn(screen, hidden, window.from(first), to);
}

/// Turns the view half a page on, or back, and the window's own
/// cursor as many lines with it, as his editor's Ctrl+D and Ctrl+U
/// do: at an end of the screen, where the view stops, the cursor
/// goes on alone.
pub fn half<T>(screen: &mut Term<T>, hidden: &Hidden, back: bool) {
    let (window, line) = Window::of(screen, hidden);
    let by = (window.rows / 2).max(1) * if back { -1 } else { 1 };
    let first = (window.first + by).clamp(1, window.last());
    turn(
        screen,
        hidden,
        window.from(first),
        (line + by).clamp(1, window.lines),
    );
}

/// Shows the screen as a window that a key moved shows it, the
/// window's own cursor gone to a line of it, or to the nearest that
/// keeps the margin from its edges: a closed fold's first, where
/// that's one. A cursor kept on its row stays on its own line,
/// which may be the last of a closed fold that ends the screen,
/// from where the cell is followed.
fn turn<T>(screen: &mut Term<T>, hidden: &Hidden, window: Window, to: i32) {
    let (_, line) = Window::of(screen, hidden);
    let kept = window.keeps(to);
    if kept != line {
        screen.vi_mode_cursor.point.line = Line(hidden.line(kept) - gone(screen) - 1);
    }
    show(screen, hidden, window.first);
}

#[cfg(test)]
mod tests {
    use alacritty_terminal::event::VoidListener;
    use alacritty_terminal::index::{Column, Line, Point};
    use alacritty_terminal::term::test::TermSize;

    use super::*;
    use crate::written::screen;

    /// A screen of twenty squares that was written thirty rows, each
    /// its number from 0, and then made so many rows high.
    fn long(rows: usize) -> Term<VoidListener> {
        written(30, rows)
    }

    /// A screen of twenty squares that was written so many rows, each
    /// its number from 0, and then made `rows` high.
    fn written(count: usize, rows: usize) -> Term<VoidListener> {
        let said: Vec<String> = (0..count).map(|row| row.to_string()).collect();
        let mut screen = screen(&said.join("\r\n"));
        screen.resize(TermSize::new(20, rows));
        screen
    }

    type Screen = Term<VoidListener>;

    /// A key as Neovim's answers for it are held to: with no fold
    /// closed.
    fn bared(key: fn(&mut Screen, &Hidden, bool)) -> impl Fn(&mut Screen, bool) {
        move |screen, back| key(screen, &Hidden::default(), back)
    }

    /// Shows the screen from the row of that number: as many as have
    /// scrolled off it is the first of its newest screenful.
    fn from(screen: &mut Term<VoidListener>, first: i32) {
        screen.scroll_display(Scroll::Bottom);
        screen.scroll_display(Scroll::Delta(gone(screen) - first));
    }

    /// Stands the cursor on the row of that number, wherever the view
    /// is, as a key that jumps leaves it.
    fn stand(screen: &mut Term<VoidListener>, row: i32) {
        screen.vi_mode_cursor.point = Point::new(Line(row - gone(screen)), Column(3));
    }

    /// The number of the first row shown, and of the cursor's, which
    /// is one of the rows shown.
    fn first_and_cursor(screen: &Term<VoidListener>) -> (i32, i32) {
        let back = i32::try_from(screen.grid().display_offset()).unwrap_or(i32::MAX);
        let rows = i32::try_from(screen.screen_lines()).unwrap_or(i32::MAX);
        let first = gone(screen) - back;
        let stands = screen.vi_mode_cursor.point.line.0 + gone(screen);
        assert!(
            (first..first + rows).contains(&stands),
            "the cursor on row {stands} isn't shown from row {first}"
        );
        (first, stands)
    }

    /// The first row Neovim 0.12.6 shows of thirty lines, `scrolloff`
    /// 4, once its cursor has gone by `G` to each line in turn from a
    /// window of so many rows whose first was the one given. Lines are
    /// numbered from 0 here, as the screen's rows are.
    const FOLLOWED: [(usize, i32, [i32; 30]); 7] = [
        (
            10,
            0,
            [
                0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 14, 15, 16, 17, 18, 19,
                20, 20, 20, 20, 20, 20,
            ],
        ),
        (
            10,
            10,
            [
                0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 10, 11, 12, 13, 14, 15, 16, 17, 18,
                19, 20, 20, 20, 20, 20,
            ],
        ),
        (
            10,
            20,
            [
                0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
                20, 20, 20, 20, 20, 20,
            ],
        ),
        (
            13,
            8,
            [
                0, 0, 0, 0, 0, 0, 0, 1, 4, 5, 6, 7, 8, 8, 8, 8, 8, 9, 10, 11, 12, 13, 14, 15, 16,
                17, 17, 17, 17, 17,
            ],
        ),
        (
            20,
            5,
            [
                0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 6, 7, 8, 9, 10, 10,
                10, 10, 10,
            ],
        ),
        (
            9,
            4,
            [
                0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
                20, 21, 21, 21, 21, 21,
            ],
        ),
        (
            6,
            11,
            [
                0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21,
                22, 23, 24, 24, 24, 24,
            ],
        ),
    ];

    /// The first row the same Neovim shows of the thirty in a window
    /// of so many rows after `zt`, `zz` or `zb` on each line in turn,
    /// held to the newest screenful where it would show empty rows.
    /// Eight rows are twice the margin, where no row keeps it on both
    /// sides, in eleven a line on the first row is brought to the
    /// middle and not to the margin, and ten have two middle rows.
    const PUT: [(usize, Put, [i32; 30]); 7] = [
        (
            13,
            Put::Top,
            [
                0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 17, 17,
                17, 17, 17, 17, 17, 17,
            ],
        ),
        (
            13,
            Put::Middle,
            [
                0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 17,
                17, 17, 17, 17, 17,
            ],
        ),
        (
            13,
            Put::Bottom,
            [
                0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
                17, 17, 17, 17, 17,
            ],
        ),
        (
            8,
            Put::Top,
            [
                0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
                21, 21, 22, 22, 22, 22,
            ],
        ),
        (
            8,
            Put::Bottom,
            [
                0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
                20, 21, 22, 22, 22, 22,
            ],
        ),
        (
            11,
            Put::Top,
            [
                0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
                19, 19, 19, 19, 19, 19,
            ],
        ),
        (
            10,
            Put::Middle,
            [
                0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
                20, 20, 20, 20, 20, 20,
            ],
        ),
    ];

    /// At Ctrl+D and Ctrl+U in a window of seven rows, where the
    /// cursor is kept on the middle row but for an end of the lines.
    const HALVED_OF_SEVEN: [Moved; 2] = [(false, 20, 23, 23, 26), (true, 3, 6, 0, 3)];

    /// At Ctrl+F and Ctrl+B in a window of seven rows, too short for
    /// the margin on both sides: the cursor is left on its middle row,
    /// at an end of the lines too, where no margin holds it there.
    const PAGED_OF_SEVEN: [Moved; 4] = [
        (false, 0, 0, 5, 8),
        (true, 2, 5, 0, 3),
        (false, 19, 22, 23, 27),
        (true, 23, 29, 18, 21),
    ];

    /// At Ctrl+F, a page on, and Ctrl+B, a page back.
    const PAGED: [Moved; 20] = [
        (false, 0, 0, 8, 12),
        (true, 0, 0, 0, 0),
        (true, 0, 5, 0, 5),
        (false, 1, 6, 9, 13),
        (true, 1, 6, 0, 5),
        (true, 2, 6, 0, 5),
        (false, 5, 10, 13, 17),
        (true, 8, 13, 0, 5),
        (true, 9, 13, 1, 6),
        (false, 10, 14, 18, 22),
        (true, 10, 15, 2, 7),
        (false, 12, 16, 20, 24),
        (true, 12, 17, 4, 9),
        (false, 13, 17, 20, 25),
        (false, 19, 23, 20, 29),
        (true, 19, 24, 11, 16),
        (false, 20, 24, 20, 29),
        (true, 20, 25, 12, 17),
        (false, 20, 29, 20, 29),
        (true, 20, 29, 12, 17),
    ];

    /// What the same Neovim's window does at a key that moves it over
    /// the thirty lines: whether it's back, the first row shown and
    /// the cursor's before, and the two after, the first held to the
    /// newest screenful. The window is of ten rows where none is said.
    type Moved = (bool, i32, i32, i32, i32);

    /// At Ctrl+D and Ctrl+U in a window of nine rows, where the two
    /// margins meet on its middle row: at an end of the lines the
    /// cursor goes on to the end alone.
    const HALVED_OF_NINE: [Moved; 4] = [
        (false, 20, 24, 21, 28),
        (false, 21, 25, 21, 29),
        (true, 0, 4, 0, 0),
        (true, 21, 25, 17, 21),
    ];

    /// At Ctrl+E, a line on, and Ctrl+Y, a line back.
    const SCROLLED: [Moved; 30] = [
        (true, 0, 0, 0, 0),
        (false, 0, 0, 1, 5),
        (true, 0, 1, 0, 1),
        (false, 0, 1, 1, 5),
        (true, 0, 2, 0, 2),
        (false, 0, 2, 1, 5),
        (true, 0, 3, 0, 3),
        (false, 0, 3, 1, 5),
        (true, 0, 4, 0, 4),
        (false, 0, 4, 1, 5),
        (true, 0, 5, 0, 5),
        (false, 0, 5, 1, 5),
        (true, 1, 5, 0, 5),
        (false, 1, 5, 2, 6),
        (true, 1, 6, 0, 5),
        (false, 1, 6, 2, 6),
        (true, 10, 14, 9, 14),
        (false, 10, 14, 11, 15),
        (true, 10, 15, 9, 14),
        (false, 10, 15, 11, 15),
        (true, 19, 23, 18, 23),
        (false, 19, 23, 20, 24),
        (true, 19, 24, 18, 23),
        (false, 19, 24, 20, 24),
        (true, 20, 24, 19, 24),
        (true, 20, 25, 19, 24),
        (true, 20, 26, 19, 24),
        (true, 20, 27, 19, 24),
        (true, 20, 28, 19, 24),
        (true, 20, 29, 19, 24),
    ];

    /// At Ctrl+D, half a page on, and Ctrl+U, half a page back.
    const HALVED: [Moved; 20] = [
        (false, 0, 0, 5, 9),
        (true, 0, 0, 0, 0),
        (true, 0, 4, 0, 0),
        (false, 0, 5, 5, 10),
        (true, 1, 5, 0, 0),
        (true, 1, 6, 0, 1),
        (false, 3, 7, 8, 12),
        (true, 3, 8, 0, 3),
        (true, 5, 10, 0, 5),
        (false, 6, 10, 11, 15),
        (true, 6, 11, 1, 6),
        (false, 10, 15, 15, 20),
        (true, 10, 14, 5, 9),
        (false, 15, 19, 20, 24),
        (false, 16, 21, 20, 26),
        (true, 16, 20, 11, 15),
        (false, 18, 23, 20, 28),
        (false, 20, 24, 20, 29),
        (true, 20, 29, 15, 20),
        (false, 20, 29, 20, 29),
    ];

    #[test]
    fn the_view_goes_after_a_cursor_as_neovim_s_window_does() {
        for (rows, first, answers) in FOLLOWED {
            for (row, answer) in (0..).zip(answers) {
                let mut screen = long(rows);
                from(&mut screen, first);
                assert_eq!(
                    first_and_cursor(&screen).0,
                    first,
                    "{rows} rows from {first}"
                );
                stand(&mut screen, row);
                bring(&mut screen, &Hidden::default());
                assert_eq!(
                    first_and_cursor(&screen),
                    (answer, row),
                    "{rows} rows from {first}, the cursor gone to {row}"
                );
            }
        }
    }

    #[test]
    fn a_view_the_screen_s_own_motion_moved_is_looked_at_from_where_it_was() {
        // From the first screenful to row 25, the screen's own motions
        // would have brought the view a row at a time; his editor's
        // window looks once, from where it showed.
        let mut screen = long(10);
        from(&mut screen, 0);
        let back = screen.grid().display_offset();
        stand(&mut screen, 17);
        screen.scroll_display(Scroll::Delta(-8));
        assert_eq!(first_and_cursor(&screen), (8, 17), "the motion's own view");
        bring_from(&mut screen, &Hidden::default(), back);
        assert_eq!(first_and_cursor(&screen), (13, 17), "as from row 0");
        assert_eq!(screen.vi_mode_cursor.point.column, Column(3), "its column");
    }

    #[test]
    fn a_line_is_put_at_a_row_of_the_view_as_neovim_puts_it_and_the_cursor_stays() {
        for (rows, at, answers) in PUT {
            for (row, answer) in (0..).zip(answers) {
                let mut screen = long(rows);
                from(&mut screen, (row - 6).clamp(0, 17));
                stand(&mut screen, row);
                put(&mut screen, &Hidden::default(), at);
                assert_eq!(
                    first_and_cursor(&screen),
                    (answer, row),
                    "{at:?} on row {row} of {rows} rows"
                );
                assert_eq!(
                    screen.vi_mode_cursor.point.column,
                    Column(3),
                    "{at:?}'s column"
                );
                put(&mut screen, &Hidden::default(), at);
                assert_eq!(first_and_cursor(&screen), (answer, row), "{at:?} again");
            }
        }
    }

    /// Holds what a key does to a window of so many rows to each of
    /// Neovim's answers for it.
    fn moves_as(
        rows: usize,
        answers: &[Moved],
        what: &str,
        key: impl Fn(&mut Term<VoidListener>, bool),
    ) {
        for &(back, first, row, shown, stood) in answers {
            let mut screen = long(rows);
            from(&mut screen, first);
            stand(&mut screen, row);
            key(&mut screen, back);
            assert_eq!(
                first_and_cursor(&screen),
                (shown, stood),
                "{what} {} from {first} of {rows} rows with the cursor on {row}",
                if back { "back" } else { "on" }
            );
            assert_eq!(
                screen.vi_mode_cursor.point.column,
                Column(3),
                "{what}'s column"
            );
        }
    }

    #[test]
    fn a_cursor_is_kept_from_the_edges_of_a_view_that_moved_as_neovim_keeps_it() {
        moves_as(10, &SCROLLED, "a line", |screen, back| {
            lines(screen, &Hidden::default(), if back { 1 } else { -1 });
        });
    }

    type Key = fn(&mut Screen, &Hidden);

    /// Every key that moves the view, and a jump of the cursor that
    /// the view is brought after.
    const KEYS: [(&str, Key); 10] = [
        ("zt", |screen, hidden| put(screen, hidden, Put::Top)),
        ("zz", |screen, hidden| put(screen, hidden, Put::Middle)),
        ("zb", |screen, hidden| put(screen, hidden, Put::Bottom)),
        ("a line on", |screen, hidden| lines(screen, hidden, -1)),
        ("a line back", |screen, hidden| lines(screen, hidden, 1)),
        ("a half on", |screen, hidden| half(screen, hidden, false)),
        ("a half back", |screen, hidden| half(screen, hidden, true)),
        ("a page on", |screen, hidden| page(screen, hidden, false)),
        ("a page back", |screen, hidden| page(screen, hidden, true)),
        ("a jump", bring),
    ];

    #[test]
    fn a_closed_fold_is_one_line_to_every_key_whatever_the_window_s_height() {
        // Rows 10 to 14 of thirty are one closed fold and rows 27 and
        // 28 another, which leaves twenty-five rows to show: a key
        // does to that screen what it does to one of twenty-five rows
        // with no fold, each row counted as the window shows it.
        let hidden = Hidden::of([(10, 5), (27, 2)].into_iter());
        let line = |shown: i32| hidden.line(shown + 1) - 1;
        for rows in [1, 4, 7, 10, 12] {
            let (mut folded, mut bare) = (long(rows), written(25, rows));
            let last = 25 - i32::try_from(rows).unwrap_or(i32::MAX);
            for (first, row) in (0..=last).flat_map(|first| (0..25).map(move |row| (first, row))) {
                let jumped = !(first..=first + 24 - last).contains(&row);
                for (what, key) in KEYS {
                    if jumped && what != "a jump" {
                        continue;
                    }
                    from(&mut bare, first);
                    stand(&mut bare, row);
                    key(&mut bare, &Hidden::default());
                    from(&mut folded, line(first));
                    // A window on the last line that fills it is on
                    // its newest as often as it shows from that
                    // line, the rows the folds leave filled from
                    // over the screen's own.
                    if first == last && row % 2 == 0 {
                        folded.grid_mut().scroll_display(Scroll::Bottom);
                    }
                    stand(&mut folded, line(row));
                    key(&mut folded, &hidden);
                    let stands = folded.vi_mode_cursor.point.line.0 + gone(&folded) + 1;
                    let shows = hidden.row(super::first(&folded, &hidden));
                    assert_eq!(
                        (shows - 1, hidden.row(stands) - 1),
                        first_and_cursor(&bare),
                        "{what} in {rows} rows from {first} on {row}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_window_at_rest_is_held_on_its_lines_or_left_on_the_newest_to_follow_from() {
        // Rows 20 to 27 of thirty are one closed fold: a window of
        // ten rows on the newest shows from row 13, seven over the
        // screen's own view.
        let hidden = Hidden::of([(20, 8)].into_iter());
        let mut screen = long(10);
        let shows = |screen: &Screen| (super::first(screen, &hidden), back(screen, &hidden));
        assert_eq!(shows(&screen), (14, 0), "on the newest");
        // Followed, the screen stays on its newest; held, it shows
        // from the window's first line, and the window shows the
        // same rows, none of them back.
        rests(&mut screen, &hidden, true);
        assert_eq!(screen.grid().display_offset(), 0, "followed");
        rests(&mut screen, &hidden, false);
        assert_eq!(screen.grid().display_offset(), 7, "held");
        assert_eq!(shows(&screen), (14, 0), "held on the newest");
        // From there it's followed again, and from no row further
        // back, which counts the rows it's back and not the lines.
        rests(&mut screen, &hidden, true);
        assert_eq!(screen.grid().display_offset(), 0, "followed again");
        from(&mut screen, 3);
        rests(&mut screen, &hidden, true);
        assert_eq!(shows(&screen), (4, 10), "ten rows back");
        // A cursor that a line on leaves on its row keeps its line,
        // the last of the fold.
        from(&mut screen, 12);
        stand(&mut screen, 27);
        lines(&mut screen, &hidden, -1);
        let stands = screen.vi_mode_cursor.point.line.0 + gone(&screen);
        assert_eq!((stands, back(&screen, &hidden)), (27, 0), "a line on");
    }

    #[test]
    fn no_key_leaves_the_cursor_on_a_row_that_isn_t_shown_whatever_the_window_s_height() {
        // Nothing but these rules keeps the cursor in a view moved on
        // the grid, and a short window takes turns of them that no
        // table here reaches: reading the cursor fails where one slips.
        for rows in 1..=12 {
            let mut screen = long(rows);
            let last = 30 - i32::try_from(rows).unwrap_or(i32::MAX);
            for (first, row) in (0..=last).flat_map(|first| (0..30).map(move |row| (first, row))) {
                // Only a jump finds the cursor on a row out of view.
                let jumped = !(first..=first + 29 - last).contains(&row);
                for (what, key) in KEYS {
                    if jumped && what != "a jump" {
                        continue;
                    }
                    from(&mut screen, first);
                    stand(&mut screen, row);
                    key(&mut screen, &Hidden::default());
                    let (shows, _) = first_and_cursor(&screen);
                    assert!(
                        (0..=last).contains(&shows),
                        "{what} in {rows} rows from {first} on {row} showed from {shows}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_page_is_turned_as_neovim_turns_one_and_the_cursor_goes_with_it() {
        moves_as(10, &PAGED, "a page", bared(page));
        moves_as(7, &PAGED_OF_SEVEN, "a page", bared(page));
    }

    #[test]
    fn half_a_page_is_turned_as_neovim_turns_it_and_the_cursor_goes_as_far() {
        moves_as(10, &HALVED, "half a page", bared(half));
        moves_as(9, &HALVED_OF_NINE, "half a page", bared(half));
        moves_as(7, &HALVED_OF_SEVEN, "half a page", bared(half));
    }
}
