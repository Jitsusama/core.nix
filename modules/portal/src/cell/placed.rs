//! How far down a cell's lines the window's own cursor is, by
//! number: what his editor's Ctrl+G says of a buffer after its name.

use alacritty_terminal::grid::Dimensions;

use super::Joined;

impl Joined {
    /// The line the window's own cursor is on, counted from one at
    /// the oldest line kept, and how many lines the screen holds
    /// with all that scrolled off it. Every row counts, a blank one
    /// under what was written and one in a closed fold among them,
    /// as his editor counts the rows of a terminal's buffer.
    pub fn placed(&self) -> (usize, usize) {
        let screen = self.screen.lock();
        let down = isize::try_from(screen.vi_mode_cursor.point.line.0).unwrap_or_default();
        let line = screen.history_size().saturating_add_signed(down) + 1;
        (line, screen.total_lines())
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{GOES_ON, TALL, shown_in, stood};
    use super::*;
    use crate::modes::{Motion, Move};

    #[test]
    fn the_cursor_s_line_is_counted_from_the_oldest_kept_and_every_row_counts() {
        let (joined, _, _) = shown_in(GOES_ON, "end", TALL);
        joined.stand(true);
        let kept = joined.screen.lock().history_size();
        assert!(kept > 40, "sixty lines left {kept} off a screen of twelve");
        let rows = usize::from(TALL.rows);
        let (line, lines) = joined.placed();
        assert_eq!(lines, kept + rows, "the lines kept and the screen's");
        assert!(line > kept && line <= lines, "{line} is on no row shown");
        // A line up is one fewer, and none more is held for it.
        joined.go(Motion::Up, 3);
        assert_eq!(joined.placed(), (line - 3, lines));
        // The oldest line kept is the first.
        joined.scroll(Move::Top);
        assert_eq!(joined.placed(), (1, lines), "{:?}", stood(&joined));
    }
}
