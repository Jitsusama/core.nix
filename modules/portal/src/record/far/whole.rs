//! The lines a node says of a record's newest, kept as far as
//! there is room for them. A reader that knows the words that ask
//! for less says a few hundred lean lines, and one from before
//! them says its whole log, which has no end to how long it may
//! be: so the oldest lines are let go as newer ones come, and the
//! talk is then said to lack what went before those kept, where
//! it would else fill the machine's memory before it said a word.

use std::collections::VecDeque;

/// The most of what a node says of a record's newest that is
/// kept, in bytes: more than the one log of a long session of
/// his weighed so far, some ninety megabytes. The lines kept and
/// the entries made of them are held at once, so a read holds
/// nearer twice this and what the parse adds: room his machines
/// have, and more than a small worker machine may.
pub(super) const ROOM: usize = 128 << 20;

/// The lines a node said, the newest of them within the room.
pub(super) struct Whole {
    lines: VecDeque<String>,
    /// How many bytes the lines kept weigh, and the most they may.
    bytes: usize,
    room: usize,
    /// How many lines came, kept or not.
    pub(super) came: usize,
    /// Whether a line was let go, so the talk began before those
    /// kept.
    pub(super) short: bool,
}

impl Whole {
    /// No lines yet, to be kept within `room` bytes.
    pub(super) fn within(room: usize) -> Self {
        Self {
            lines: VecDeque::new(),
            bytes: 0,
            room,
            came: 0,
            short: false,
        }
    }

    /// Keeps `line`, the newest, and lets the oldest go for as
    /// long as there are more than the room holds: never the one
    /// that came last, so a line longer than the room is still
    /// the talk's newest.
    pub(super) fn takes(&mut self, line: String) {
        self.came += 1;
        self.bytes += line.len();
        self.lines.push_back(line);
        while self.bytes > self.room && self.lines.len() > 1 {
            let gone = self.lines.pop_front().map_or(0, |gone| gone.len());
            self.bytes -= gone;
            self.short = true;
        }
    }

    /// The lines kept, the oldest first.
    pub(super) fn kept(self) -> Vec<String> {
        self.lines.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_newest_lines_are_kept_within_the_room_and_the_oldest_let_go() {
        let mut whole = Whole::within(10);
        for line in ["four", "five", "to"] {
            whole.takes(line.to_owned());
        }
        assert!(!whole.short, "ten bytes are within ten");
        whole.takes("seven".to_owned());
        assert_eq!(whole.came, 4, "every line that came is counted");
        assert!(whole.short, "the oldest went");
        assert_eq!(whole.kept(), ["to", "seven"], "the newest that fit");
        let mut whole = Whole::within(10);
        whole.takes("one".to_owned());
        whole.takes("a line longer than the room".to_owned());
        assert_eq!(
            whole.kept(),
            ["a line longer than the room"],
            "the last is kept"
        );
    }
}
