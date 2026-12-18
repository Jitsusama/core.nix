//! Whose the keys came to be, and what made them so. Words typed
//! at the window are each said not to be here, and these lines
//! say what took the keys from the cell before them.
//!
//! A reader of his journal counts his keys by these lines, and
//! one counted a key of his where none was pressed: a portal that
//! began again in another's place, with the keys the cell's as
//! that one left them, said «he types to the cell, by the portal
//! before it» (2026-12-18, he being away). So only his own hand,
//! a key, the pointer or a paste, is said as «he types to». What
//! anything else made so is said as whose the keys are, a portal's
//! own start as keys that stay, and every line bears a field that
//! says whether his hand made it so, which a reader counts by
//! and never by the words.

use super::{Journal, Weight, named, of};
use crate::cells::Cell;

/// The kind of thing the window had heard as the keys changed
/// hands, or kept them whose they were.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    /// A key he pressed.
    Key,
    /// The pointer, its wheel or a press of it.
    Pointer,
    /// Words he pasted.
    Paste,
    /// What a cell said.
    Cell,
    /// What the node said.
    Node,
    /// What a caller at the window's door asked.
    Outside,
    /// A waking, a signal: nothing he pressed.
    Nothing,
    /// The portal this one began again in the place of, which
    /// left the keys whose they are.
    Before,
}

impl By {
    /// Its name in the journal.
    fn words(self) -> &'static str {
        match self {
            Self::Key => "a key",
            Self::Pointer => "the pointer",
            Self::Paste => "a paste",
            Self::Cell => "what a cell said",
            Self::Node => "what the node said",
            Self::Outside => "what was asked from outside",
            Self::Nothing => "nothing he pressed",
            Self::Before => "the portal before it",
        }
    }

    /// Whether it is his own hand at the window: the one kind of
    /// thing a line may say he typed by.
    fn his(self) -> bool {
        matches!(self, Self::Key | Self::Pointer | Self::Paste)
    }
}

impl Journal {
    /// Says whose the keys are over `cell`, the cell's where `its`
    /// and the window's where not, and `by` what kind of thing:
    /// as his typing only where his hand made it so.
    pub fn types_to(&self, cell: &Cell, its: bool, by: By) {
        let (to, whose) = if its {
            ("the cell", "the cell's")
        } else {
            ("the window", "the window's")
        };
        let (over, words) = (named(cell), by.words());
        let message = match by {
            By::Before => format!("over {over} the keys stay {whose}, as {words} left them"),
            _ if by.his() => format!("over {over} he types to {to}, by {words}"),
            _ => format!("over {over} the keys are {whose}, by {words}"),
        };
        let his = if by.his() { "yes" } else { "no" };
        let said = [
            ("PORTAL_TYPES_TO", to.to_owned()),
            ("PORTAL_BY", words.to_owned()),
            ("PORTAL_HIS", his.to_owned()),
        ];
        let fields = [of(cell).as_slice(), &said].concat();
        self.send(Weight::Said, &message, &fields);
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{cell, gone, listening, next};
    use super::By;

    #[test]
    fn whose_the_keys_came_to_be_is_said_with_what_they_changed_hands_by() {
        let (heard, journal, folder) = listening("typed-to");
        let gate = cell("GATE01", "Gate on a Room");
        journal.types_to(&gate, false, By::Pointer);
        assert_eq!(
            next(&heard).as_deref(),
            Some(
                "MESSAGE=over GATE01 (Gate on a Room) he types to the window, by the pointer\n\
                 PRIORITY=6\nSYSLOG_IDENTIFIER=portal\nPORTAL_CELL=GATE01\n\
                 PORTAL_NAME=Gate on a Room\nPORTAL_TYPES_TO=the window\n\
                 PORTAL_BY=the pointer\nPORTAL_HIS=yes\n"
            ),
            "the keys taken as the journal reads it"
        );
        journal.types_to(&gate, true, By::Key);
        let given = next(&heard).expect("an entry");
        assert!(
            given.starts_with(
                "MESSAGE=over GATE01 (Gate on a Room) he types to the cell, by a key\n"
            ) && given.ends_with("\nPORTAL_TYPES_TO=the cell\nPORTAL_BY=a key\nPORTAL_HIS=yes\n"),
            "the keys given was said as {given:?}"
        );
        gone(&folder);
    }

    #[test]
    fn only_his_own_hand_is_said_as_his_typing_and_a_portal_s_start_as_keys_kept() {
        let (heard, journal, folder) = listening("typed-by");
        let gate = cell("GATE01", "Gate on a Room");
        let said = |its, by| {
            journal.types_to(&gate, its, by);
            let entry = next(&heard).expect("an entry");
            let message = entry.lines().next().unwrap_or_default().to_owned();
            let his = entry.lines().last().unwrap_or_default().to_owned();
            (message, his)
        };
        let over = "MESSAGE=over GATE01 (Gate on a Room)";
        // His hand: a key, the pointer, words pasted.
        for (by, words) in [(By::Key, "a key"), (By::Paste, "a paste")] {
            let (message, his) = said(true, by);
            let typed = format!("{over} he types to the cell, by {words}");
            assert_eq!(message, typed, "what his hand made so");
            assert_eq!(his, "PORTAL_HIS=yes", "his hand, {words}, not said his");
        }
        // Anything else says whose the keys are, and never that
        // he types: a count of his keys reads the field alone.
        let others = [
            (By::Cell, "what a cell said"),
            (By::Node, "what the node said"),
            (By::Outside, "what was asked from outside"),
            (By::Nothing, "nothing he pressed"),
        ];
        for (by, words) in others {
            let (message, his) = said(false, by);
            let whose = format!("{over} the keys are the window's, by {words}");
            assert_eq!(message, whose, "what no hand of his made so");
            assert_eq!(his, "PORTAL_HIS=no", "{words} was said his hand");
        }
        let (message, his) = said(true, By::Node);
        let whose = format!("{over} the keys are the cell's, by what the node said");
        assert_eq!(message, whose, "the keys given by the node");
        assert_eq!(his, "PORTAL_HIS=no", "the node's word was said his hand");
        // A portal's own start keeps what the one before it left.
        let (message, his) = said(true, By::Before);
        let kept = "the keys stay the cell's, as the portal before it left them";
        assert_eq!(message, format!("{over} {kept}"), "a start's own line");
        assert_eq!(
            his, "PORTAL_HIS=no",
            "a portal's own start was said his hand"
        );
        gone(&folder);
    }
}
