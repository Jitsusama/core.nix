//! The letters in the square under the window's own cursor: what
//! his editor's `ga` says the number of (`crate::ascii`).

use alacritty_terminal::term::cell::LineLength;

use super::Joined;

impl Joined {
    /// The letter in the square the window's own cursor is on and
    /// any joined onto it, as an accent written over it is; none
    /// where the cursor's row holds nothing so far along, as a row
    /// nothing was written on does, which his editor's terminal
    /// keeps as an empty line.
    pub fn beneath(&self) -> String {
        let screen = self.screen.lock();
        let at = screen.vi_mode_cursor.point;
        let row = &screen.grid()[at.line];
        if at.column >= row.line_length() {
            return String::new();
        }
        let square = &row[at.column];
        let joined = square.zerowidth().into_iter().flatten();
        std::iter::once(square.c).chain(joined.copied()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{TALL, shown_in};
    use crate::modes::Motion;

    #[test]
    fn the_square_under_the_cursor_gives_its_letter_and_what_is_joined_onto_it() {
        // An accent written after a letter is joined onto its square.
        let script = "printf 'ae\\314\\201 z\\n\\nlast'; sleep 30";
        let (joined, _, _) = shown_in(script, "last", TALL);
        joined.stand(true);
        joined.go(Motion::Up, 2);
        joined.go(Motion::LineStart, 1);
        assert_eq!(joined.beneath(), "a", "the first square");
        joined.go(Motion::Right, 1);
        assert_eq!(joined.beneath(), "e\u{301}", "a letter and its accent");
        joined.go(Motion::Right, 1);
        assert_eq!(joined.beneath(), " ", "a blank between two letters");
        joined.go(Motion::Right, 1);
        assert_eq!(joined.beneath(), "z", "the row's last letter");
        // A row nothing was written on holds no letter.
        joined.go(Motion::Down, 1);
        assert_eq!(joined.beneath(), "", "an empty row");
    }
}
