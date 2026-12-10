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
//! the tests here hold them to what Neovim itself answered. A screen
//! has no rows over the oldest it keeps, so a line near that end is
//! put as near the row asked for as it lets it be. Under its newest
//! his editor shows rows of nothing once `zt`, `zz`, Ctrl+E or
//! Ctrl+F has taken its window past the end, and so does a window
//! here: the screen's own view goes no further than its newest, so
//! the rows past that are counted beside it (`Bare`).
//!
//! A closed fold is one line to these rules, as it is to Vim's: the
//! lines are counted with what folds hide left out (`folds::Hidden`),
//! and a count is turned back to a line of the screen only where
//! the view or the cursor is moved.
//!
//! Long because each rule is held here to what Neovim answered,
//! case by case.

use std::sync::atomic::{AtomicI32, Ordering};

use alacritty_terminal::grid::{Dimensions, Scroll};
use alacritty_terminal::index::Line;
use alacritty_terminal::term::Term;

use crate::folds::Hidden;
use crate::modes::Put;

/// The lines his Neovim keeps over and under its cursor, its
/// `scrolloff` (modules/neovim/init.lua), written down here as the
/// reader and the launcher's drawers write it down.
const MARGIN: i32 = 4;

/// How many rows of nothing a window shows under its screen's last
/// line, as his editor's window shows them past a buffer's end: none
/// until a key of his has taken the window there. A screen's own
/// view stops at its newest, so a window shows this many lines on
/// from where the screen does. As the cell adds lines they fill, the
/// window held on its first line as his editor's is.
#[derive(Debug, Default)]
pub struct Bare(AtomicI32);

impl Bare {
    /// How many rows of nothing there are.
    pub fn rows(&self) -> i32 {
        self.0.load(Ordering::Relaxed)
    }

    /// Leaves so many rows of nothing, and none for a count under
    /// nought.
    pub fn set(&self, rows: i32) {
        self.0.store(rows.max(0), Ordering::Relaxed);
    }
}

/// A window over a screen's lines as Vim counts them, from 1, a
/// closed fold one line: the rows it shows, the lines there are,
/// the last of them its cell has written on, and the first line it
/// shows.
#[derive(Clone, Copy)]
struct Window {
    rows: i32,
    lines: i32,
    end: i32,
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

/// The last line of a screen its cell has written on, as the screen
/// counts its lines from 1: the lowest row that holds anything. The
/// rows under that are the screen's own and no line of the cell's,
/// so a window shows from none of them: it would show nothing at
/// all.
fn ends<T>(screen: &Term<T>) -> i32 {
    let grid = screen.grid();
    let rows = i32::try_from(screen.screen_lines()).unwrap_or(i32::MAX);
    let held = (0..rows).rev().find(|row| !grid[Line(*row)].is_clear());
    gone(screen) + held.unwrap_or(0) + 1
}

impl Window {
    /// The window a screen shows with those lines hidden and so many
    /// rows of nothing under its last, and the line its own cursor is
    /// on.
    fn of<T>(screen: &Term<T>, hidden: &Hidden, bare: &Bare) -> (Self, i32) {
        let count = |lines: usize| i32::try_from(lines).unwrap_or(i32::MAX);
        let window = Self {
            rows: count(screen.screen_lines()),
            lines: hidden.row(count(screen.total_lines())),
            end: hidden.row(ends(screen)),
            first: 1,
        };
        // A screen on its newest shows fewer rows than the window has
        // once a fold is closed among them, and the window is filled
        // from over them: it shows from no line past the last that
        // fills it, wherever the screen shows from, but by the rows of
        // nothing a key of his left under the last line, which are
        // no more than leave the last line the cell wrote on first.
        let filled = hidden.row(top(screen)).min(window.last());
        let window = window.from((filled + bare.rows()).min(window.end));
        let line = gone(screen) + screen.vi_mode_cursor.point.line.0 + 1;
        (window, hidden.row(line))
    }

    /// The same window showing from another line.
    fn from(self, first: i32) -> Self {
        Self { first, ..self }
    }

    /// The last line a window fills its rows from: one that shows
    /// from a line past it shows rows of nothing under the newest.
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
    /// going back. On from a window that shows the last line already
    /// that line is put first, the rest of the window rows of
    /// nothing; back, a window is left a line short of the last that
    /// fills it at the nearest. Back from the oldest line nothing
    /// moves. A count of pages is that many times what one moves
    /// this window, back where it's more than none.
    fn pages(self, line: i32, back: i32) -> (i32, i32) {
        let (times, back) = (back.saturating_abs(), back > 0);
        let by = (self.rows - 2).max(1);
        // A window too short for both margins keeps its middle.
        let middle = (self.rows - 1) / 2;
        if !back && self.under() > self.end {
            return (self.end, self.end);
        }
        if !back {
            let on = by.saturating_mul(times);
            let first = self.first.saturating_add(on).min(self.end);
            let to = first + MARGIN.min(middle);
            return (first, to.min(self.lines));
        }
        if self.first == 1 {
            return (1, line);
        }
        let one = self.first - (self.first - by).min(self.last() - 1);
        let first = (self.first)
            .saturating_sub(one.saturating_mul(times))
            .max(1);
        let to = first + (self.rows - 1 - MARGIN).max(middle);
        (first, to.min(self.lines))
    }

    /// The line the cursor is kept to once the view has moved under
    /// it: its own while that keeps the margins, and else the nearest
    /// that does. No margin is kept at an end of the screen, where no
    /// more lines are to be shown, and past the end the cursor is on
    /// the last line where fewer than the margin are left over it.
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
        let (mut top, mut bottom) = (self.first, (under - 1).min(self.lines));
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

/// Shows the screen from that line, which is one of its own: from
/// one past the last that fills the window the screen is on its
/// newest, and the lines between are rows of nothing under it.
/// The grid is moved and not the screen asked to, which would take
/// a selection's end to the cursor and tell the window to look
/// again: the cell decides both, and the rules here leave the cursor
/// on a row that's shown. A view that's to stay is left as it is,
/// which may be showing from a line within a closed fold; and one
/// to show from the last line that fills it is the screen on its
/// newest, from where a cell is followed.
fn show<T>(screen: &mut Term<T>, hidden: &Hidden, bare: &Bare, first: i32) {
    let (window, _) = Window::of(screen, hidden, bare);
    if first >= window.last() {
        screen.grid_mut().scroll_display(Scroll::Bottom);
    } else if first != window.first || bare.rows() > 0 {
        let by = top(screen) - hidden.line(first);
        screen.grid_mut().scroll_display(Scroll::Delta(by));
    }
    bare.set(first - window.last());
}

/// The first line of the screen a window shows with those lines
/// hidden, as the screen counts its lines from 1: the one the screen
/// shows from, or one over it where closed folds leave the screen's
/// own rows too few to fill the window.
pub fn first<T>(screen: &Term<T>, hidden: &Hidden, bare: &Bare) -> i32 {
    hidden.line(Window::of(screen, hidden, bare).0.first)
}

/// How many rows back from the cell's newest the window shows, as
/// it counts them: none where its last row is the screen's last
/// line, however many lines closed folds hide between, or a row of
/// nothing under that.
pub fn back<T>(screen: &Term<T>, hidden: &Hidden, bare: &Bare) -> usize {
    let (window, _) = Window::of(screen, hidden, bare);
    usize::try_from(window.last() - window.first).unwrap_or(0)
}

/// Leaves the grid as the window it shows is to be kept once a key
/// of his has ended: on its newest where he `follows` the cell from
/// the window's last line, and else showing from the window's first
/// line, which the screen itself holds still as the cell goes on. A
/// window filled from over the screen's own view is the screen on
/// its newest, and left so would go on with the cell a row for each
/// line the cell adds, out from over the lines he's reading. Rows
/// of nothing are counted from the last line that fills the window,
/// which lines the cell added since may have made a later one.
pub fn rests<T>(screen: &mut Term<T>, hidden: &Hidden, bare: &Bare, follows: bool) {
    let (window, _) = Window::of(screen, hidden, bare);
    let last = window.last();
    let scroll = if follows && window.first >= last {
        Scroll::Bottom
    } else {
        Scroll::Delta(top(screen) - hidden.line(window.first.min(last)))
    };
    screen.grid_mut().scroll_display(scroll);
    bare.set(window.first - last);
}

/// Fills the window again where its own cursor isn't on a line it
/// shows: his editor's window shows rows of nothing only under
/// lines its cursor is among, and a cell that drew its screen anew,
/// or a search still being typed, takes the cursor by the screen's
/// own view, which knows of none.
pub fn fills<T>(screen: &Term<T>, hidden: &Hidden, bare: &Bare) {
    let (window, line) = Window::of(screen, hidden, bare);
    if line < window.first {
        bare.set(0);
    }
}

/// Puts the line the window's own cursor is on at a row of the view,
/// the cursor left where it is on it: first or last but for the
/// margin, or in the middle. A line near the end is put first or in
/// the middle all the same, with rows of nothing under the last.
pub fn put<T>(screen: &mut Term<T>, hidden: &Hidden, bare: &Bare, at: Put) {
    let (window, line) = Window::of(screen, hidden, bare);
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
    // Vim looks where its cursor is once more only as it draws a
    // window whose last line changed, which one put past the end
    // from any window that kept the margin isn't: the last line is
    // shown before and after.
    let put = window.from(first.max(1));
    let first = if put.first > put.last() {
        put.first
    } else {
        put.settles(line)
    };
    show(screen, hidden, bare, first);
}

/// Takes the window's own cursor to a row of the view, as his
/// editor's H, M and L do: so many rows from its first, the first
/// where none is counted; so many from the last line it shows; or
/// the middle one of the lines it shows, whatever is counted. The
/// cursor is then kept from the view's edges as it is once a key has
/// moved the view, so with his margin H stops four rows under the
/// first and L four over the last, but at an end of the screen. The
/// view stays, unless the window, looking again as it does after a
/// cursor that went to another line, goes after it: one too short
/// for both margins may.
pub fn onto<T>(screen: &mut Term<T>, hidden: &Hidden, bare: &Bare, at: Put, count: u32) {
    let (window, line) = Window::of(screen, hidden, bare);
    let last = (window.under() - 1).min(window.lines);
    let by = i32::try_from(count).unwrap_or(i32::MAX).saturating_sub(1);
    let to = match at {
        Put::Top => window.first.saturating_add(by).min(window.lines),
        // Vim's middle: of an even count of lines, the upper of two.
        Put::Middle => window.first + (last - window.first) / 2,
        Put::Bottom => last.saturating_sub(by).max(1),
    };
    let kept = window.keeps(to);
    if kept != line {
        screen.vi_mode_cursor.point.line = Line(hidden.line(kept) - gone(screen) - 1);
        show(screen, hidden, bare, window.settles(kept));
    }
}

/// Takes the cursor to the line a count names, the oldest the screen
/// keeps being its first, and the view after it as after any line a
/// key took it to, as his editor's `G` and `g g` do after a count.
/// Past the last line it's the last; a line a closed fold hides is
/// the fold, gone to at its first line.
pub fn to<T>(screen: &mut Term<T>, hidden: &Hidden, bare: &Bare, count: u32) {
    let (window, line) = Window::of(screen, hidden, bare);
    let lines = i32::try_from(screen.total_lines()).unwrap_or(i32::MAX);
    let asked = i32::try_from(count).unwrap_or(i32::MAX).clamp(1, lines);
    let to = hidden.row(asked);
    if to != line {
        screen.vi_mode_cursor.point.line = Line(hidden.line(to) - gone(screen) - 1);
        show(screen, hidden, bare, window.settles(to));
    }
}

/// The line a count's percent of the way down the screen's lines
/// names, as his editor's `%` reads a count: that many hundredths of
/// them, a part of a line being a line more. Past a hundred it names
/// none.
pub fn hundredths<T>(screen: &Term<T>, count: u32) -> Option<u32> {
    let lines = u64::try_from(screen.total_lines()).unwrap_or(u64::MAX);
    let line = u64::from(count).saturating_mul(lines).div_ceil(100);
    (count <= 100).then(|| u32::try_from(line).unwrap_or(u32::MAX))
}

/// Takes the cursor to the line a count's percent of the way down
/// the screen's lines names, as his editor's `%` does after a count.
/// Past a hundred it goes nowhere.
pub fn percent<T>(screen: &mut Term<T>, hidden: &Hidden, bare: &Bare, count: u32) {
    if let Some(line) = hundredths(screen, count) {
        to(screen, hidden, bare, line);
    }
}

/// Brings the view after a cursor that a key took to another line, as
/// Neovim's own window goes after its cursor: not at all while the
/// line is shown with its margin, the least that shows it so where
/// it's near, and with the line in the middle where it's far off.
pub fn bring<T>(screen: &mut Term<T>, hidden: &Hidden, bare: &Bare) {
    let (window, line) = Window::of(screen, hidden, bare);
    // His editor's window looks only once its cursor has gone to
    // another line, and to the last line of a window past the end
    // none goes but from that line: a key that left it there, as
    // `j` or `G` on the last line does, leaves the window too,
    // however few lines it shows over the cursor.
    if window.first > window.last() && line == window.lines {
        return;
    }
    show(screen, hidden, bare, window.settles(line));
}

/// Brings the view after the cursor from where it showed before a key
/// moved the cursor, `back` lines from the newest: the screen's own
/// motions take the view with them a row at a time, where his editor's
/// window looks once at where its cursor ended.
pub fn bring_from<T>(screen: &mut Term<T>, hidden: &Hidden, bare: &Bare, back: usize) {
    let count = |lines: usize| i32::try_from(lines).unwrap_or(i32::MAX);
    let by = count(back) - count(screen.grid().display_offset());
    screen.grid_mut().scroll_display(Scroll::Delta(by));
    bring(screen, hidden, bare);
}

/// Moves the view so many lines back, or on, as his editor's Ctrl+Y
/// and Ctrl+E do, on as far as the last line on its first row: the
/// window's own cursor stays on its line while that keeps the
/// margin from the view's edges, and else goes to the nearest that
/// does.
pub fn lines<T>(screen: &mut Term<T>, hidden: &Hidden, bare: &Bare, back: i32) {
    let (window, line) = Window::of(screen, hidden, bare);
    let first = (window.first - back).clamp(1, window.end);
    turn(
        screen,
        hidden,
        bare,
        window.from(first),
        line.clamp(first, first + window.rows - 1),
    );
}

/// Turns the view so many pages back, or on, and takes the window's
/// own cursor with it, as his editor's Ctrl+B and Ctrl+F do, in the
/// column it was in.
pub fn pages<T>(screen: &mut Term<T>, hidden: &Hidden, bare: &Bare, back: i32) {
    let (window, line) = Window::of(screen, hidden, bare);
    let (first, to) = window.pages(line, back);
    turn(screen, hidden, bare, window.from(first), to);
}

/// Turns the view half a page on, or back, and the window's own
/// cursor as many lines with it, as his editor's Ctrl+D and Ctrl+U
/// do: at an end of the screen, where the view stops, the cursor
/// goes on alone. Going on, the view stops at the last line that
/// fills the window, and one a key left past that stays where it
/// is.
pub fn half<T>(screen: &mut Term<T>, hidden: &Hidden, bare: &Bare, back: bool) {
    let (window, _) = Window::of(screen, hidden, bare);
    let by = (window.rows / 2).max(1);
    along(screen, hidden, bare, if back { by } else { -by });
}

/// Turns the view so many lines back, or on, and the cursor with it
/// as half a page does, as his editor's Ctrl+U and Ctrl+D do after
/// a count: by no more lines than the window has rows.
pub fn along<T>(screen: &mut Term<T>, hidden: &Hidden, bare: &Bare, back: i32) {
    let (window, line) = Window::of(screen, hidden, bare);
    let by = -back.clamp(-window.rows, window.rows);
    let first = if by < 0 {
        (window.first + by).max(1)
    } else {
        (window.first + by).min(window.last()).max(window.first)
    };
    turn(
        screen,
        hidden,
        bare,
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
fn turn<T>(screen: &mut Term<T>, hidden: &Hidden, bare: &Bare, window: Window, to: i32) {
    let (_, line) = Window::of(screen, hidden, bare);
    let kept = window.keeps(to);
    if kept != line {
        screen.vi_mode_cursor.point.line = Line(hidden.line(kept) - gone(screen) - 1);
    }
    show(screen, hidden, bare, window.first);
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
    fn unfolded(key: fn(&mut Screen, &Hidden, &Bare, bool)) -> impl Fn(&mut Screen, &Bare, bool) {
        move |screen, bare, back| key(screen, &Hidden::default(), bare, back)
    }

    /// A key that takes a count, as Neovim's answers for one press
    /// of it are held to.
    fn once(key: fn(&mut Screen, &Hidden, &Bare, i32)) -> impl Fn(&mut Screen, &Bare, bool) {
        move |screen, bare, back| key(screen, &Hidden::default(), bare, if back { 1 } else { -1 })
    }

    /// Shows the screen from the row of that number: as many as have
    /// scrolled off it is the first of its newest screenful, and a
    /// row past that leaves rows of nothing under the last.
    fn from(screen: &mut Term<VoidListener>, bare: &Bare, first: i32) {
        screen.scroll_display(Scroll::Bottom);
        screen.scroll_display(Scroll::Delta(gone(screen) - first));
        bare.set(first - gone(screen));
    }

    /// Stands the cursor on the row of that number, wherever the view
    /// is, as a key that jumps leaves it.
    fn stand(screen: &mut Term<VoidListener>, row: i32) {
        screen.vi_mode_cursor.point = Point::new(Line(row - gone(screen)), Column(3));
    }

    /// The number of the first row shown, and of the cursor's, which
    /// is one of the rows shown.
    fn first_and_cursor(screen: &Term<VoidListener>, bare: &Bare) -> (i32, i32) {
        let back = i32::try_from(screen.grid().display_offset()).unwrap_or(i32::MAX);
        let rows = i32::try_from(screen.screen_lines()).unwrap_or(i32::MAX);
        let first = gone(screen) - back + bare.rows();
        assert!(
            back == 0 || bare.rows() == 0,
            "{} rows of nothing are under a view {back} lines back",
            bare.rows()
        );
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
    /// of so many rows after `zt`, `zz` or `zb` on each line in turn:
    /// past the last that fills the window for a line near the end
    /// put first or in the middle, with rows of nothing under it.
    /// Eight rows are twice the margin, where no row keeps it on both
    /// sides but near the end, where no lines are left to keep under
    /// it; in eleven a line on the first row is brought to the
    /// middle and not to the margin, and ten have two middle rows.
    const PUT: [(usize, Put, [i32; 30]); 8] = [
        (
            13,
            Put::Top,
            [
                0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
                20, 21, 22, 23, 24, 25,
            ],
        ),
        (
            13,
            Put::Middle,
            [
                0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18,
                19, 20, 21, 22, 23,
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
                21, 21, 22, 23, 24, 25,
            ],
        ),
        (
            8,
            Put::Middle,
            [
                0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
                21, 21, 23, 24, 25, 26,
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
                20, 21, 22, 23, 24, 25,
            ],
        ),
        (
            10,
            Put::Middle,
            [
                0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
                20, 21, 22, 23, 24, 25,
            ],
        ),
    ];

    /// A key in a run of them, and the first row shown and the
    /// cursor's after it.
    type Step = (&'static str, i32, i32);

    /// Runs of keys the same Neovim was given over the thirty lines
    /// in a window of ten rows, from the first row shown and the
    /// cursor's that each begins with: what its window does past the
    /// end, and on the way there and back.
    const PAST: [(i32, i32, &[Step]); 22] = [
        (
            20,
            29,
            &[
                ("E", 21, 29),
                ("E", 22, 29),
                ("E", 23, 29),
                ("E", 24, 29),
                ("E", 25, 29),
                ("E", 26, 29),
                ("E", 27, 29),
                ("E", 28, 29),
                ("E", 29, 29),
                ("E", 29, 29),
                ("Y", 28, 29),
                ("Y", 27, 29),
                ("Y", 26, 29),
                ("Y", 25, 29),
                ("Y", 24, 29),
                ("Y", 23, 29),
                ("Y", 22, 29),
                ("Y", 21, 29),
                ("Y", 20, 29),
                ("Y", 19, 24),
                ("Y", 18, 23),
            ],
        ),
        (
            20,
            24,
            &[
                ("E", 21, 25),
                ("E", 22, 26),
                ("E", 23, 27),
                ("E", 24, 28),
                ("E", 25, 29),
                ("E", 26, 29),
            ],
        ),
        (
            20,
            24,
            &[
                ("F", 29, 29),
                ("k", 20, 28),
                ("k", 20, 27),
                ("k", 20, 26),
                ("k", 20, 25),
                ("k", 20, 24),
                ("k", 19, 23),
            ],
        ),
        (
            20,
            24,
            &[
                ("F", 29, 29),
                ("j", 29, 29),
                ("E", 29, 29),
                ("D", 29, 29),
                ("G", 29, 29),
                ("F", 29, 29),
                ("Y", 28, 29),
                ("Y", 27, 29),
            ],
        ),
        (20, 24, &[("F", 29, 29), ("B", 19, 24)]),
        (20, 24, &[("F", 29, 29), ("U", 24, 28)]),
        (20, 24, &[("F", 29, 29), ("zt", 25, 29)]),
        (20, 24, &[("F", 29, 29), ("zz", 25, 29)]),
        (20, 24, &[("F", 29, 29), ("zb", 20, 29)]),
        (
            24,
            29,
            &[
                ("E", 25, 29),
                ("E", 26, 29),
                ("E", 27, 29),
                ("k", 24, 28),
                ("k", 23, 27),
                ("k", 22, 26),
                ("k", 21, 25),
                ("k", 20, 24),
            ],
        ),
        (
            24,
            29,
            &[("E", 25, 29), ("E", 26, 29), ("E", 27, 29), ("B", 19, 24)],
        ),
        (
            24,
            29,
            &[("E", 25, 29), ("E", 26, 29), ("E", 27, 29), ("U", 22, 26)],
        ),
        (
            24,
            29,
            &[("E", 25, 29), ("E", 26, 29), ("E", 27, 29), ("D", 27, 29)],
        ),
        (
            20,
            26,
            &[
                ("zt", 22, 26),
                ("j", 22, 27),
                ("j", 22, 28),
                ("j", 22, 29),
                ("j", 22, 29),
                ("k", 22, 28),
                ("k", 22, 27),
                ("k", 22, 26),
                ("k", 21, 25),
                ("k", 20, 24),
                ("k", 19, 23),
            ],
        ),
        (
            20,
            29,
            &[
                ("zz", 25, 29),
                ("G", 25, 29),
                ("D", 25, 29),
                ("Y", 24, 29),
                ("Y", 23, 29),
                ("Y", 22, 29),
                ("Y", 21, 29),
                ("Y", 20, 29),
                ("Y", 19, 24),
            ],
        ),
        (
            20,
            29,
            &[
                ("zz", 25, 29),
                ("E", 26, 29),
                ("E", 27, 29),
                ("E", 28, 29),
                ("k", 20, 28),
            ],
        ),
        (20, 29, &[("zz", 25, 29), ("B", 17, 22)]),
        (20, 29, &[("zz", 25, 29), ("E", 26, 29), ("B", 18, 23)]),
        (
            20,
            29,
            &[
                ("zz", 25, 29),
                ("E", 26, 29),
                ("E", 27, 29),
                ("E", 28, 29),
                ("B", 19, 24),
            ],
        ),
        (20, 29, &[("zz", 25, 29), ("U", 20, 24)]),
        (
            20,
            29,
            &[
                ("zz", 25, 29),
                ("E", 26, 29),
                ("E", 27, 29),
                ("E", 28, 29),
                ("U", 23, 27),
            ],
        ),
        (
            20,
            27,
            &[
                ("zz", 23, 27),
                ("j", 23, 28),
                ("j", 23, 29),
                ("zt", 25, 29),
                ("zb", 20, 29),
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
        (false, 19, 22, 24, 27),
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
        (false, 13, 17, 21, 25),
        (false, 19, 23, 27, 29),
        (true, 19, 24, 11, 16),
        (false, 20, 24, 29, 29),
        (true, 20, 25, 12, 17),
        (false, 20, 29, 29, 29),
        (true, 20, 29, 12, 17),
    ];

    /// What the same Neovim's window does at a key that moves it over
    /// the thirty lines: whether it's back, the first row shown and
    /// the cursor's before, and the two after. The window is of ten
    /// rows where none is said.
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
                let (mut screen, bare) = (long(rows), Bare::default());
                from(&mut screen, &bare, first);
                assert_eq!(
                    first_and_cursor(&screen, &bare).0,
                    first,
                    "{rows} rows from {first}"
                );
                stand(&mut screen, row);
                bring(&mut screen, &Hidden::default(), &bare);
                assert_eq!(
                    first_and_cursor(&screen, &bare),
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
        let (mut screen, bare) = (long(10), Bare::default());
        from(&mut screen, &bare, 0);
        let back = screen.grid().display_offset();
        stand(&mut screen, 17);
        screen.scroll_display(Scroll::Delta(-8));
        let shown = first_and_cursor(&screen, &bare);
        assert_eq!(shown, (8, 17), "the motion's own view");
        bring_from(&mut screen, &Hidden::default(), &bare, back);
        let shown = first_and_cursor(&screen, &bare);
        assert_eq!(shown, (13, 17), "as from row 0");
        assert_eq!(screen.vi_mode_cursor.point.column, Column(3), "its column");
    }

    #[test]
    fn a_line_is_put_at_a_row_of_the_view_as_neovim_puts_it_and_the_cursor_stays() {
        for (rows, at, answers) in PUT {
            for (row, answer) in (0..).zip(answers) {
                let (mut screen, bare) = (long(rows), Bare::default());
                from(&mut screen, &bare, (row - 6).clamp(0, 17));
                stand(&mut screen, row);
                put(&mut screen, &Hidden::default(), &bare, at);
                assert_eq!(
                    first_and_cursor(&screen, &bare),
                    (answer, row),
                    "{at:?} on row {row} of {rows} rows"
                );
                assert_eq!(
                    screen.vi_mode_cursor.point.column,
                    Column(3),
                    "{at:?}'s column"
                );
                put(&mut screen, &Hidden::default(), &bare, at);
                let shown = first_and_cursor(&screen, &bare);
                assert_eq!(shown, (answer, row), "{at:?} again");
            }
        }
    }

    /// Presses a key of a run of them on a screen of thirty rows with
    /// no fold closed: one that moves the view, or one that takes
    /// the cursor a line on, a line back or to the last, which the
    /// view is brought after.
    fn pressed(screen: &mut Screen, bare: &Bare, key: &str) {
        let hidden = Hidden::default();
        let (_, on) = first_and_cursor(screen, bare);
        let to = match key {
            "j" => Some((on + 1).min(29)),
            "k" => Some((on - 1).max(0)),
            "G" => Some(29),
            _ => None,
        };
        if let Some(to) = to {
            stand(screen, to);
            bring(screen, &hidden, bare);
            return;
        }
        match key {
            "zt" => put(screen, &hidden, bare, Put::Top),
            "zz" => put(screen, &hidden, bare, Put::Middle),
            "zb" => put(screen, &hidden, bare, Put::Bottom),
            "E" => lines(screen, &hidden, bare, -1),
            "Y" => lines(screen, &hidden, bare, 1),
            "D" => half(screen, &hidden, bare, false),
            "U" => half(screen, &hidden, bare, true),
            "F" => pages(screen, &hidden, bare, -1),
            "B" => pages(screen, &hidden, bare, 1),
            _ => panic!("no key here is named {key}"),
        }
    }

    #[test]
    fn a_window_goes_past_the_end_and_comes_back_as_neovim_s_does() {
        for (first, row, steps) in PAST {
            let (mut screen, bare) = (long(10), Bare::default());
            from(&mut screen, &bare, first);
            stand(&mut screen, row);
            let mut said = format!("from {first} on {row}:");
            for &(key, shown, stood) in steps {
                pressed(&mut screen, &bare, key);
                said = format!("{said} {key}");
                assert_eq!(first_and_cursor(&screen, &bare), (shown, stood), "{said}");
                assert_eq!(
                    screen.vi_mode_cursor.point.column,
                    Column(3),
                    "the column after {said}"
                );
            }
        }
    }

    #[test]
    fn rows_of_nothing_fill_as_the_cell_adds_lines_and_the_window_stays_on_its_first() {
        // Thirty rows in a window of ten, `zt` on the last: five rows
        // of nothing under it, the window showing from row 25.
        let (mut screen, bare) = (long(10), Bare::default());
        let hidden = Hidden::default();
        stand(&mut screen, 29);
        put(&mut screen, &hidden, &bare, Put::Top);
        assert_eq!(first_and_cursor(&screen, &bare), (25, 29), "zt on the last");
        assert_eq!(back(&screen, &hidden, &bare), 0, "rows back under the last");
        // A screen held back as the cell adds three lines shows from
        // three lines over its newest, and the window from the same
        // row still: three of the five are filled.
        screen.grid_mut().scroll_display(Scroll::Delta(3));
        let shows = |screen: &Screen| super::first(screen, &hidden, &bare);
        assert_eq!(shows(&screen), 23, "held back, five rows on");
        rests(&mut screen, &hidden, &bare, false);
        assert_eq!((shows(&screen), bare.rows()), (23, 2), "three filled");
        assert_eq!(screen.grid().display_offset(), 0, "the screen's own view");
        // Seven more fill the two left, and the screen itself is held
        // five lines back.
        screen.grid_mut().scroll_display(Scroll::Delta(7));
        rests(&mut screen, &hidden, &bare, false);
        assert_eq!((shows(&screen), bare.rows()), (16, 0), "all filled");
        assert_eq!(screen.grid().display_offset(), 5, "the screen's own view");
    }

    #[test]
    fn a_window_whose_cursor_was_taken_out_over_it_is_filled_again() {
        let (mut screen, bare) = (long(10), Bare::default());
        let hidden = Hidden::default();
        stand(&mut screen, 29);
        put(&mut screen, &hidden, &bare, Put::Top);
        // On its first row still the cursor is on a line it shows.
        stand(&mut screen, 25);
        fills(&screen, &hidden, &bare);
        assert_eq!(bare.rows(), 5, "the cursor on the first row shown");
        stand(&mut screen, 24);
        fills(&screen, &hidden, &bare);
        assert_eq!(bare.rows(), 0, "the cursor on the row over the first");
        assert_eq!(first_and_cursor(&screen, &bare), (20, 24), "filled again");
    }

    #[test]
    fn a_window_shows_from_no_line_past_the_last_its_closed_folds_leave() {
        // Ctrl+E as far as it goes leaves nine rows of nothing under
        // the last of thirty lines. With every line between the first
        // and the last then closed into one fold three rows are left
        // to show, and the window shows from the last of them.
        let (screen, bare) = (long(10), Bare::default());
        bare.set(9);
        let hidden = Hidden::of(std::iter::once((1, 28)));
        assert_eq!(
            super::first(&screen, &hidden, &bare),
            30,
            "the line a window past every row its folds left shows from"
        );
    }

    #[test]
    fn a_page_on_puts_first_no_row_under_the_last_the_cell_wrote_on() {
        // Thirty rows in a window of ten whose cell then went six
        // rows up and cleared all under it: row 23 is the last it
        // wrote on, and six rows of the screen's own are under it.
        let (mut screen, bare) = (long(10), Bare::default());
        crate::written::goes_on(&mut screen, "\x1b[6A\x1b[J");
        // A window three lines back from the newest shows the last
        // row written on and three of the screen's own: a page on
        // puts that row first, where two rows fewer than the window
        // shows would put one of the screen's own. His margin is
        // kept under it, on rows of the screen's own.
        from(&mut screen, &bare, 17);
        stand(&mut screen, 21);
        pages(&mut screen, &Hidden::default(), &bare, -1);
        assert_eq!(
            first_and_cursor(&screen, &bare),
            (23, 27),
            "the first row shown and the cursor's, a page on"
        );
    }

    /// Holds what a key does to a window of so many rows to each of
    /// Neovim's answers for it.
    fn moves_as(
        rows: usize,
        answers: &[Moved],
        what: &str,
        key: impl Fn(&mut Term<VoidListener>, &Bare, bool),
    ) {
        for &(back, first, row, shown, stood) in answers {
            let (mut screen, bare) = (long(rows), Bare::default());
            from(&mut screen, &bare, first);
            stand(&mut screen, row);
            key(&mut screen, &bare, back);
            assert_eq!(
                first_and_cursor(&screen, &bare),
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
        moves_as(10, &SCROLLED, "a line", once(lines));
    }

    /// What the same Neovim's window of ten rows does over the thirty
    /// lines at Ctrl+E and Ctrl+Y after a count of 2, 3, 5, 12 and
    /// 40, from each first line and each line its cursor holds
    /// there: the key, the count, the first line shown and the
    /// cursor's before, and the two after, lines from 1.
    const SCROLLED_BY: &str = include_str!("view.neovim.txt");

    /// And at Ctrl+D and Ctrl+U after a count of 1, 3, 7 and 12, and
    /// at Ctrl+F and Ctrl+B after one of 2, 3 and 9, said the same
    /// way: from the windows that show from past the last that
    /// fills too, with the cursor on the lines Ctrl+E and k leave it
    /// there.
    const PAGED_BY: &str = include_str!("view.paged.neovim.txt");

    /// And at `z t`, `z z` and `z b` after a count of 1, 3, 5, 14,
    /// 26, 28, 30 and 40 of its thirty lines, said the same way: the
    /// cursor goes to the count's line, the last where it's past it,
    /// and that line is put at the row.
    const PLACED_BY: &str = include_str!("view.placed.neovim.txt");

    /// A count's line gone to and then put at a row, as the keys do
    /// the two: the count comes as the others' do, signed.
    fn placed(screen: &mut Screen, bare: &Bare, count: i32, at: Put) {
        to(screen, &Hidden::default(), bare, count.unsigned_abs());
        put(screen, &Hidden::default(), bare, at);
    }

    #[test]
    fn a_view_moved_by_a_count_shows_and_keeps_its_cursor_where_neovim_s_does() {
        let asks: Vec<&str> = (SCROLLED_BY.split_whitespace())
            .chain(PAGED_BY.split_whitespace())
            .chain(PLACED_BY.split_whitespace())
            .collect();
        let differs = |ask: &str| {
            let said: Vec<&str> = ask.split(',').collect();
            let number = |at: usize| said[at].parse::<i32>().expect("a number");
            let key: fn(&mut Screen, &Hidden, &Bare, i32) = match said[0] {
                "e" | "y" => lines,
                "d" | "u" => along,
                "zt" => |screen, _, bare, count| placed(screen, bare, count, Put::Top),
                "zz" => |screen, _, bare, count| placed(screen, bare, count, Put::Middle),
                "zb" => |screen, _, bare, count| placed(screen, bare, count, Put::Bottom),
                _ => pages,
            };
            let back = ["y", "u", "b"].contains(&said[0]);
            let (mut screen, bare) = (long(10), Bare::default());
            from(&mut screen, &bare, number(2) - 1);
            stand(&mut screen, number(3) - 1);
            let by = if back { number(1) } else { -number(1) };
            key(&mut screen, &Hidden::default(), &bare, by);
            let (first, stands) = first_and_cursor(&screen, &bare);
            (first + 1, stands + 1) != (number(4), number(5))
        };
        let differ: Vec<&str> = (asks.iter().copied()).filter(|ask| differs(ask)).collect();
        assert!(differ.is_empty(), "Neovim's went elsewhere: {differ:?}");
        assert_eq!(asks.len(), 650 + 980 + 1560, "asks are missing");
    }

    /// The line the same Neovim leaves its cursor on of twenty-four,
    /// after H, M and L, bare and counted, in a window of so many
    /// rows from each first line in turn it can show from: lines from
    /// 1 here, as it numbers them. A first line past the last that
    /// fills the window was come to by Ctrl+E from that one, with the
    /// cursor on the window's middle row. Its window showed from the
    /// same line after, but where `@` and another line follow: six
    /// rows are too few to keep both margins, and a cursor that went
    /// to the last line there was gone after.
    const ONTO: [(usize, &str, &str); 30] = [
        (
            13,
            "H",
            "1 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 24 24 24 24",
        ),
        (
            13,
            "M",
            "7 8 9 10 11 12 13 14 15 16 17 18 18 19 19 20 21 22 23 24 24 24 24 24",
        ),
        (
            13,
            "L",
            "9 10 11 12 13 14 15 16 17 18 19 24 24 24 24 24 24 24 24 24 24 24 24 24",
        ),
        (
            13,
            "3H",
            "3 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 24 24 24 24",
        ),
        (
            13,
            "6H",
            "6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 24 24 24 24 24",
        ),
        (
            13,
            "99H",
            "9 10 11 12 13 14 15 16 17 18 19 24 24 24 24 24 24 24 24 24 24 24 24 24",
        ),
        (
            13,
            "3L",
            "9 10 11 12 13 14 15 16 17 18 19 22 22 22 22 22 22 22 23 24 24 24 24 24",
        ),
        (
            13,
            "6L",
            "8 9 10 11 12 13 14 15 16 17 18 19 19 19 19 20 21 22 23 24 24 24 24 24",
        ),
        (
            13,
            "99L",
            "1 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 24 24 24 24",
        ),
        (
            13,
            "3M",
            "7 8 9 10 11 12 13 14 15 16 17 18 18 19 19 20 21 22 23 24 24 24 24 24",
        ),
        (
            9,
            "H",
            "1 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 24 24 24 24",
        ),
        (
            9,
            "M",
            "5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 24 24 24 24",
        ),
        (
            9,
            "L",
            "5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 24 24 24 24 24 24 24 24 24",
        ),
        (
            9,
            "3H",
            "3 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 24 24 24 24",
        ),
        (
            9,
            "6H",
            "5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 21 22 23 24 24 24 24 24 24",
        ),
        (
            9,
            "99H",
            "5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 24 24 24 24 24 24 24 24 24",
        ),
        (
            9,
            "3L",
            "5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 22 22 22 23 24 24 24 24 24",
        ),
        (
            9,
            "6L",
            "4 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 24 24 24 24",
        ),
        (
            9,
            "99L",
            "1 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 24 24 24 24",
        ),
        (
            9,
            "3M",
            "5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 24 24 24 24",
        ),
        (
            6,
            "H",
            "1 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 24 24",
        ),
        (
            6,
            "M",
            "3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 24 24",
        ),
        (
            6,
            "L",
            "3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 24 24 24@20 24 24 24",
        ),
        (
            6,
            "3H",
            "3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 24 24",
        ),
        (
            6,
            "6H",
            "3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 24 24 24@20 24 24 24",
        ),
        (
            6,
            "99H",
            "3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 24 24 24@20 24 24 24",
        ),
        (
            6,
            "3L",
            "3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 22 22 23 24 24 24",
        ),
        (
            6,
            "6L",
            "1 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 24 24",
        ),
        (
            6,
            "99L",
            "1 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 24 24",
        ),
        (
            6,
            "3M",
            "3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 24 24",
        ),
    ];

    #[test]
    fn capital_h_m_and_l_leave_the_cursor_and_the_view_where_neovim_s_do() {
        let hidden = Hidden::default();
        for (rows, key, answers) in ONTO {
            let (count, at) = key.split_at(key.len() - 1);
            let at = match at {
                "H" => Put::Top,
                "M" => Put::Middle,
                _ => Put::Bottom,
            };
            let height = i32::try_from(rows).unwrap_or(i32::MAX);
            for (top, answer) in (0..).zip(answers.split(' ')) {
                let (mut screen, bare) = (written(24, rows), Bare::default());
                // As Neovim's window was brought there.
                let first = top.min(24 - height);
                from(&mut screen, &bare, first);
                stand(&mut screen, first + (height - 1) / 2);
                if top > first {
                    lines(&mut screen, &hidden, &bare, first - top);
                }
                onto(&mut screen, &hidden, &bare, at, count.parse().unwrap_or(1));
                let (line, shows) = answer.split_once('@').unwrap_or((answer, ""));
                let row = |said: &str| said.parse::<i32>().map_or(top, |line| line - 1);
                assert_eq!(
                    first_and_cursor(&screen, &bare),
                    (row(shows), row(line)),
                    "{key} in {rows} rows from row {top}"
                );
            }
        }
    }

    /// Where Neovim's cursor and window came to after `G` or `g g`
    /// with a count, on forty lines with his margin: the window's
    /// rows, the line it stood on and the first shown, the count,
    /// and the line it went to and the first shown then, each as Vim
    /// counts lines. A window of five or seven rows is too short to
    /// keep the margin on both sides.
    const COUNTED: [(usize, i32, i32, u32, i32, i32); 29] = [
        (10, 1, 1, 5, 5, 1),
        (10, 1, 1, 6, 6, 1),
        (10, 1, 1, 7, 7, 2),
        (10, 1, 1, 12, 12, 7),
        (10, 1, 1, 20, 20, 16),
        (10, 1, 1, 40, 40, 31),
        (10, 1, 1, 99, 40, 31),
        (10, 1, 1, 1, 1, 1),
        (10, 40, 31, 5, 5, 1),
        (10, 40, 31, 36, 36, 31),
        (10, 40, 31, 30, 30, 26),
        (10, 40, 31, 26, 26, 22),
        (10, 40, 31, 20, 20, 16),
        (10, 20, 16, 20, 20, 16),
        (10, 20, 16, 22, 22, 17),
        (5, 1, 1, 4, 4, 2),
        (5, 1, 1, 6, 6, 4),
        (5, 1, 1, 20, 20, 18),
        (5, 20, 18, 16, 16, 14),
        (5, 20, 18, 22, 22, 20),
        (5, 40, 36, 30, 30, 28),
        (5, 40, 36, 38, 38, 36),
        (7, 1, 1, 4, 4, 1),
        (7, 1, 1, 6, 6, 3),
        (7, 1, 1, 20, 20, 17),
        (7, 20, 17, 16, 16, 13),
        (7, 20, 17, 22, 22, 19),
        (7, 40, 34, 30, 30, 27),
        (7, 40, 34, 38, 38, 34),
    ];

    #[test]
    fn a_count_takes_the_cursor_to_its_line_and_the_view_where_neovim_s_goes() {
        for (rows, stood, top, count, line, shows) in COUNTED {
            let (mut screen, bare) = (written(40, rows), Bare::default());
            from(&mut screen, &bare, top - 1);
            stand(&mut screen, stood - 1);
            to(&mut screen, &Hidden::default(), &bare, count);
            assert_eq!(
                first_and_cursor(&screen, &bare),
                (shows - 1, line - 1),
                "{count}G in {rows} rows from line {stood} shown from {top}"
            );
        }
        // A line a closed fold hides is the fold, gone to at its
        // first line, and one under the fold is counted with the
        // lines it hides: lines 11 to 15 of thirty are one here.
        let hidden = Hidden::of([(10, 5)].into_iter());
        for (count, line) in [(13, 11), (15, 11), (16, 16), (20, 20), (10, 10)] {
            let (mut screen, bare) = (long(10), Bare::default());
            stand(&mut screen, 29);
            to(&mut screen, &hidden, &bare, count);
            let stands = screen.vi_mode_cursor.point.line.0 + gone(&screen) + 1;
            assert_eq!(stands, line, "{count}G with lines 11 to 15 folded");
        }
    }

    type Key = fn(&mut Screen, &Hidden, &Bare);

    /// Every key that moves the view, a jump of the cursor that the
    /// view is brought after, and the keys that take the cursor to a
    /// row of it.
    const KEYS: [(&str, Key); 13] = [
        ("zt", |screen, hidden, bare| {
            put(screen, hidden, bare, Put::Top);
        }),
        ("zz", |screen, hidden, bare| {
            put(screen, hidden, bare, Put::Middle);
        }),
        ("zb", |screen, hidden, bare| {
            put(screen, hidden, bare, Put::Bottom);
        }),
        ("a line on", |screen, hidden, bare| {
            lines(screen, hidden, bare, -1);
        }),
        ("a line back", |screen, hidden, bare| {
            lines(screen, hidden, bare, 1);
        }),
        ("a half on", |screen, hidden, bare| {
            half(screen, hidden, bare, false);
        }),
        ("a half back", |screen, hidden, bare| {
            half(screen, hidden, bare, true);
        }),
        ("a page on", |screen, hidden, bare| {
            pages(screen, hidden, bare, -1);
        }),
        ("a page back", |screen, hidden, bare| {
            pages(screen, hidden, bare, 1);
        }),
        ("a jump", bring),
        ("H", |screen, hidden, bare| {
            onto(screen, hidden, bare, Put::Top, 1);
        }),
        ("M", |screen, hidden, bare| {
            onto(screen, hidden, bare, Put::Middle, 1);
        }),
        ("3L", |screen, hidden, bare| {
            onto(screen, hidden, bare, Put::Bottom, 3);
        }),
    ];

    #[test]
    fn a_closed_fold_is_one_line_to_every_key_whatever_the_window_s_height() {
        // Rows 10 to 14 of thirty are one closed fold and rows 27 and
        // 28 another, which leaves twenty-five rows to show: a key
        // does to that screen what it does to one of twenty-five rows
        // with no fold, each row counted as the window shows it, and
        // so from a window a key left past the end as well.
        let hidden = Hidden::of([(10, 5), (27, 2)].into_iter());
        let line = |shown: i32| hidden.line(shown + 1) - 1;
        for rows in [1, 4, 7, 10, 12] {
            let (mut folded, mut plain) = (long(rows), written(25, rows));
            let (under, bare) = (Bare::default(), Bare::default());
            let height = i32::try_from(rows).unwrap_or(i32::MAX);
            let last = 25 - height;
            for (first, row) in (0..25).flat_map(|first| (0..25).map(move |row| (first, row))) {
                let jumped = !(first..first + height).contains(&row);
                // Past the end the cursor is on a row that's shown.
                if jumped && first > last {
                    continue;
                }
                for (what, key) in KEYS {
                    if jumped && what != "a jump" {
                        continue;
                    }
                    from(&mut plain, &bare, first);
                    stand(&mut plain, row);
                    key(&mut plain, &Hidden::default(), &bare);
                    from(&mut folded, &under, line(first.min(last)));
                    under.set(first - last);
                    // A window on the last line that fills it is on
                    // its newest as often as it shows from that
                    // line, the rows the folds leave filled from
                    // over the screen's own.
                    if first >= last && row % 2 == 0 {
                        folded.grid_mut().scroll_display(Scroll::Bottom);
                    }
                    stand(&mut folded, line(row));
                    key(&mut folded, &hidden, &under);
                    let stands = folded.vi_mode_cursor.point.line.0 + gone(&folded) + 1;
                    let shows = hidden.row(super::first(&folded, &hidden, &under));
                    assert_eq!(
                        (shows - 1, hidden.row(stands) - 1),
                        first_and_cursor(&plain, &bare),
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
        let (mut screen, bare) = (long(10), Bare::default());
        let shows = |screen: &Screen| {
            let back = back(screen, &hidden, &bare);
            (super::first(screen, &hidden, &bare), back, bare.rows())
        };
        assert_eq!(shows(&screen), (14, 0, 0), "on the newest");
        // Followed, the screen stays on its newest; held, it shows
        // from the window's first line, and the window shows the
        // same rows, none of them back.
        rests(&mut screen, &hidden, &bare, true);
        assert_eq!(screen.grid().display_offset(), 0, "followed");
        rests(&mut screen, &hidden, &bare, false);
        assert_eq!(screen.grid().display_offset(), 7, "held");
        assert_eq!(shows(&screen), (14, 0, 0), "held on the newest");
        // From there it's followed again, and from no row further
        // back, which counts the rows it's back and not the lines.
        rests(&mut screen, &hidden, &bare, true);
        assert_eq!(screen.grid().display_offset(), 0, "followed again");
        from(&mut screen, &bare, 3);
        rests(&mut screen, &hidden, &bare, true);
        assert_eq!(shows(&screen), (4, 10, 0), "ten rows back");
        // A cursor that a line on leaves on its row keeps its line,
        // the last of the fold.
        from(&mut screen, &bare, 12);
        stand(&mut screen, 27);
        lines(&mut screen, &hidden, &bare, -1);
        let stands = screen.vi_mode_cursor.point.line.0 + gone(&screen);
        assert_eq!((stands, shows(&screen)), (27, (14, 0, 0)), "a line on");
        // A line on from there leaves a row of nothing under the
        // fold, the screen held where it shows from the window's
        // last line that fills it, or on its newest to follow from.
        lines(&mut screen, &hidden, &bare, -1);
        assert_eq!(shows(&screen), (15, 0, 1), "a line past the end");
        rests(&mut screen, &hidden, &bare, false);
        assert_eq!(screen.grid().display_offset(), 7, "held past the end");
        assert_eq!(shows(&screen), (15, 0, 1), "held past the end");
        rests(&mut screen, &hidden, &bare, true);
        assert_eq!(screen.grid().display_offset(), 0, "followed past the end");
        assert_eq!(shows(&screen), (15, 0, 1), "followed past the end");
    }

    #[test]
    fn no_key_leaves_the_cursor_on_a_row_that_isn_t_shown_whatever_the_window_s_height() {
        // Nothing but these rules keeps the cursor in a view moved on
        // the grid, and a short window takes turns of them that no
        // table here reaches: reading the cursor fails where one slips.
        for rows in 1..=12 {
            let (mut screen, bare) = (long(rows), Bare::default());
            let height = i32::try_from(rows).unwrap_or(i32::MAX);
            for (first, row) in (0..30).flat_map(|first| (0..30).map(move |row| (first, row))) {
                // Only a jump finds the cursor on a row out of view,
                // and none from a window that's past the end.
                let jumped = !(first..first + height).contains(&row);
                if jumped && first > 30 - height {
                    continue;
                }
                for (what, key) in KEYS {
                    if jumped && what != "a jump" {
                        continue;
                    }
                    from(&mut screen, &bare, first);
                    stand(&mut screen, row);
                    key(&mut screen, &Hidden::default(), &bare);
                    let (shows, _) = first_and_cursor(&screen, &bare);
                    assert!(
                        (0..30).contains(&shows),
                        "{what} in {rows} rows from {first} on {row} showed from {shows}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_page_is_turned_as_neovim_turns_one_and_the_cursor_goes_with_it() {
        moves_as(10, &PAGED, "a page", once(pages));
        moves_as(7, &PAGED_OF_SEVEN, "a page", once(pages));
    }

    #[test]
    fn half_a_page_is_turned_as_neovim_turns_it_and_the_cursor_goes_as_far() {
        moves_as(10, &HALVED, "half a page", unfolded(half));
        moves_as(9, &HALVED_OF_NINE, "half a page", unfolded(half));
        moves_as(7, &HALVED_OF_SEVEN, "half a page", unfolded(half));
    }
}
