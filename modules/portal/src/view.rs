//! Which rows of a cell's screen the window shows, set by the line its
//! own cursor is on: put at a row of the view, as Vim's `zt`, `zz` and
//! `zb` put one, or gone after once a key has taken the cursor out of
//! the view, as Vim's window goes after a cursor that left it.
//!
//! A screen has no rows under its newest and none over the oldest it
//! keeps, so a line near either end is put as near the row asked for
//! as those let it be, where his editor would show rows of nothing.

use alacritty_terminal::event::EventListener;
use alacritty_terminal::grid::{Dimensions, Scroll};
use alacritty_terminal::term::Term;

use crate::modes::Put;

/// The rows the window shows, and the row of them the cursor's line is
/// on: under none where the line is over the view, and past the last
/// where it's under.
fn shown<T>(screen: &Term<T>) -> (i32, i32) {
    let rows = i32::try_from(screen.screen_lines()).unwrap_or(i32::MAX);
    let back = i32::try_from(screen.grid().display_offset()).unwrap_or(i32::MAX);
    (
        rows,
        screen.vi_mode_cursor.point.line.0.saturating_add(back),
    )
}

/// Scrolls the view until the cursor's line is at that row of it, or
/// as near it as the screen's ends let it be.
fn set<T: EventListener>(screen: &mut Term<T>, row: i32) {
    let (_, down) = shown(screen);
    screen.scroll_display(Scroll::Delta(row.saturating_sub(down)));
}

/// Puts the line the window's own cursor is on at a row of the view,
/// the cursor left where it is on it.
pub fn put<T: EventListener>(screen: &mut Term<T>, at: Put) {
    let (rows, _) = shown(screen);
    let row = match at {
        Put::Top => 0,
        // Vim's middle row: of an even count, the upper of its two.
        Put::Middle => (rows - 1) / 2,
        Put::Bottom => rows - 1,
    };
    set(screen, row);
}

/// Brings the view after a cursor that a key took to a line out of
/// it, by the rule Neovim's own window keeps with no `scrolloff`,
/// whose answers the tests here are held to. A line less than half a
/// window over the view is put first, and one further over in the
/// middle. A line under it is put last while a window holds it with
/// the lines between and as many after it, and in the middle past
/// that: the lower of an even window's two middle rows up to a window
/// and one under, and the upper beyond. A line in view moves nothing.
pub fn bring<T: EventListener>(screen: &mut Term<T>) {
    let (rows, down) = shown(screen);
    let middle = (rows - 1) / 2;
    let row = if down < 0 {
        // Half a window less a row, and never under two, is near.
        if -down < (rows / 2 - 1).max(2) {
            0
        } else {
            middle
        }
    } else if down >= rows {
        // Vim counts the lines between its window and the cursor's,
        // then one after the cursor's for each while there are any.
        let between = down - rows;
        let after = screen.bottommost_line().0 - screen.vi_mode_cursor.point.line.0;
        if between > rows {
            middle
        } else if 1 + between + between.min(after) > rows {
            rows / 2
        } else {
            rows - 1
        }
    } else {
        return;
    };
    set(screen, row);
}

#[cfg(test)]
mod tests {
    use alacritty_terminal::event::VoidListener;
    use alacritty_terminal::index::{Column, Line, Point};
    use alacritty_terminal::term::test::TermSize;

    use super::*;
    use crate::written::screen;

    /// A screen of twenty squares by six that was written thirty rows,
    /// each its number from 0: twenty-four have scrolled off it.
    fn long() -> Term<VoidListener> {
        let rows: Vec<String> = (0..30).map(|row| row.to_string()).collect();
        screen(&rows.join("\r\n"))
    }

    /// How many rows have scrolled off the screen: the number of the
    /// first row of its newest screenful.
    fn gone(screen: &Term<VoidListener>) -> i32 {
        i32::try_from(screen.history_size()).unwrap_or(i32::MAX)
    }

    /// Stands the cursor on the row of that number, wherever the view
    /// is, as a key that jumps leaves it.
    fn stand(screen: &mut Term<VoidListener>, row: i32) {
        screen.vi_mode_cursor.point = Point::new(Line(row - gone(screen)), Column(0));
    }

    /// The number of the first row shown, and of the cursor's.
    fn first_and_cursor(screen: &Term<VoidListener>) -> (i32, i32) {
        let back = i32::try_from(screen.grid().display_offset()).unwrap_or(i32::MAX);
        (
            gone(screen) - back,
            screen.vi_mode_cursor.point.line.0 + gone(screen),
        )
    }

    /// The first row Neovim 0.12.6 shows of thirty lines, `scrolloff`
    /// 0, once its cursor has gone by `G` to each line in turn from a
    /// window of so many rows whose first was the one given. Lines are
    /// numbered from 0 here, as the screen's rows are.
    const NEOVIM: [(usize, i32, [i32; 30]); 4] = [
        (
            6,
            12,
            [
                0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 11, 12, 12, 12, 12, 12, 12, 13, 14, 15, 18, 19,
                20, 21, 23, 24, 24, 24, 24,
            ],
        ),
        (
            4,
            16,
            [
                0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 15, 16, 16, 16, 16, 17, 18, 20,
                21, 22, 24, 25, 26, 26, 26,
            ],
        ),
        (
            12,
            9,
            [
                0, 0, 0, 0, 0, 5, 6, 7, 8, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 10, 11, 12, 13, 14,
                15, 16, 17, 18,
            ],
        ),
        (
            7,
            2,
            [
                0, 1, 2, 2, 2, 2, 2, 2, 2, 3, 4, 5, 6, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
                21, 22, 23, 23, 23, 23,
            ],
        ),
    ];

    #[test]
    fn a_line_is_put_first_in_the_middle_or_last_and_the_cursor_stays_on_it() {
        let mut screen = long();
        stand(&mut screen, 12);
        put(&mut screen, Put::Top);
        assert_eq!(first_and_cursor(&screen), (12, 12), "z t");
        put(&mut screen, Put::Middle);
        assert_eq!(first_and_cursor(&screen), (10, 12), "z z");
        put(&mut screen, Put::Bottom);
        assert_eq!(first_and_cursor(&screen), (7, 12), "z b");
        put(&mut screen, Put::Bottom);
        assert_eq!(first_and_cursor(&screen), (7, 12), "z b again");
    }

    #[test]
    fn a_line_near_an_end_of_the_screen_is_put_as_near_its_row_as_the_end_lets_it() {
        let mut screen = long();
        // The newest screenful is rows 24 to 29, and nothing is under.
        stand(&mut screen, 27);
        put(&mut screen, Put::Top);
        assert_eq!(first_and_cursor(&screen), (24, 27), "z t on the newest");
        put(&mut screen, Put::Middle);
        assert_eq!(first_and_cursor(&screen), (24, 27), "z z on the newest");
        // Nothing is over row 0 either.
        screen.scroll_display(Scroll::Top);
        stand(&mut screen, 1);
        put(&mut screen, Put::Bottom);
        assert_eq!(first_and_cursor(&screen), (0, 1), "z b on the oldest");
        put(&mut screen, Put::Middle);
        assert_eq!(first_and_cursor(&screen), (0, 1), "z z on the oldest");
    }

    #[test]
    fn the_view_goes_after_a_cursor_out_of_it_as_neovim_s_window_does() {
        for (rows, first, answers) in NEOVIM {
            for (row, answer) in (0..).zip(answers) {
                let mut screen = long();
                screen.resize(TermSize::new(20, rows));
                stand(&mut screen, first);
                put(&mut screen, Put::Top);
                assert_eq!(
                    first_and_cursor(&screen).0,
                    first,
                    "{rows} rows from {first}"
                );
                stand(&mut screen, row);
                bring(&mut screen);
                assert_eq!(
                    first_and_cursor(&screen),
                    (answer, row),
                    "{rows} rows from {first}, the cursor gone to {row}"
                );
            }
        }
    }
}
