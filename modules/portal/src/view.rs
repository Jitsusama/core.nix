//! Which rows of a cell's screen the window shows, set by the line its
//! own cursor is on: put at a row of the view, as Vim's `zt`, `zz` and
//! `zb` put one, or gone after once a key has taken the cursor out of
//! the view, as Vim's window goes after a cursor that jumped.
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

/// Puts the line the window's own cursor is on at a row of the view,
/// the cursor left where it is on it.
pub fn put<T: EventListener>(screen: &mut Term<T>, at: Put) {
    let (rows, down) = shown(screen);
    let wanted = match at {
        Put::Top => 0,
        // Vim's middle row: of an even count, the upper of its two.
        Put::Middle => (rows - 1) / 2,
        Put::Bottom => rows - 1,
    };
    screen.scroll_display(Scroll::Delta(wanted.saturating_sub(down)));
}

/// Brings the view after a cursor that a key took to a line out of
/// it, by Vim's own rule for a window with no `scrolloff`: a line less
/// than half a window over the view is put first, one no more than a
/// window under it last, and one further off either way in the
/// middle. A line in view moves nothing.
pub fn bring<T: EventListener>(screen: &mut Term<T>) {
    let (rows, down) = shown(screen);
    let near = (rows / 2 - 1).max(2);
    if down < 0 {
        put(screen, if -down < near { Put::Top } else { Put::Middle });
    } else if down >= rows {
        // Vim counts the lines from the first under its window to the
        // cursor's, and goes by the middle past a window and one.
        let under = down - rows + 1;
        put(
            screen,
            if under <= rows + 1 {
                Put::Bottom
            } else {
                Put::Middle
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use alacritty_terminal::event::VoidListener;
    use alacritty_terminal::index::{Column, Line, Point};

    use super::*;
    use crate::written::screen;

    /// A screen of twenty squares by six that was written thirty rows,
    /// each its number from 0: twenty-four have scrolled off it.
    fn long() -> Term<VoidListener> {
        let rows: Vec<String> = (0..30).map(|row| row.to_string()).collect();
        screen(&rows.join("\r\n"))
    }

    /// Stands the cursor on the row of that number, wherever the view
    /// is, as a key that jumps leaves it.
    fn stand(screen: &mut Term<VoidListener>, row: i32) {
        screen.vi_mode_cursor.point = Point::new(Line(row - 24), Column(0));
    }

    /// The number of the first row shown, and of the cursor's.
    fn first_and_cursor(screen: &Term<VoidListener>) -> (i32, i32) {
        let back = i32::try_from(screen.grid().display_offset()).unwrap_or(i32::MAX);
        (24 - back, screen.vi_mode_cursor.point.line.0 + 24)
    }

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
    fn the_view_goes_after_a_cursor_out_of_it_as_vim_s_window_does() {
        let mut screen = long();
        // Rows 12 to 17 shown; half a window less one is two rows.
        let mut from_twelve_to = |row: i32| {
            stand(&mut screen, 12);
            put(&mut screen, Put::Top);
            stand(&mut screen, row);
            bring(&mut screen);
            first_and_cursor(&screen).0
        };
        assert_eq!(from_twelve_to(12), 12, "the first row shown");
        assert_eq!(from_twelve_to(17), 12, "the last row shown");
        assert_eq!(from_twelve_to(11), 11, "a row over the view is put first");
        assert_eq!(from_twelve_to(10), 8, "two rows over is in the middle");
        assert_eq!(from_twelve_to(2), 0, "far over, in the middle");
        assert_eq!(from_twelve_to(18), 13, "a row under the view is put last");
        assert_eq!(from_twelve_to(24), 19, "a window and one under is put last");
        assert_eq!(from_twelve_to(25), 23, "past that, in the middle");
        assert_eq!(from_twelve_to(29), 24, "the newest row, as near as can be");
    }
}
