//! The window's side of a search of the cell's screen: what the line
//! says of one that found nothing or went round an end, and the
//! colours what it found, what's selected and a closed fold are lit
//! in.

use std::io::Write;

use crossterm::style::Color;

use super::Window;
use crate::cell::Lit;
use crate::frame::{Looks, Style};
use crate::modes::{Fold, Seek};
use crate::seek::{End, Found};

impl<Out: Write> Window<Out> {
    /// Searches the cell's screen, and says on the line what his
    /// editor would say of the search: that nothing matches, or that
    /// it went round an end, each in Vim's own words for it.
    pub(super) fn seeks(&mut self, seek: &Seek) {
        let found = self.joined.seek(seek);
        // What a key sought, the word under the cursor or what was
        // selected, is a pattern he sought, as his editor has it:
        // with nothing to seek the one before stays kept, and is no
        // newer for the key.
        let word = matches!(
            seek,
            Seek::Word { .. } | Seek::Part { .. } | Seek::Picked { .. }
        );
        let kept = matches!(found, Some(Found::At(_) | Found::Nowhere(_)));
        if let Some(said) = self.joined.sought().filter(|_| word && kept) {
            self.modes.sought_by_key(&said);
        }
        let says = match found {
            Some(Found::At(Some(End::Bottom))) => "search hit BOTTOM, continuing at TOP".to_owned(),
            Some(Found::At(Some(End::Top))) => "search hit TOP, continuing at BOTTOM".to_owned(),
            Some(Found::Nowhere(said)) => format!("E486: Pattern not found: {said}"),
            Some(Found::Unread(said)) => format!("Not a pattern: {said}"),
            Some(Found::Unsought) => "E35: No previous regular expression".to_owned(),
            Some(Found::Wordless) => "E348: No string under cursor".to_owned(),
            Some(Found::Lines) => "can't search for more than one line".to_owned(),
            Some(Found::At(None)) | None => return,
        };
        self.modes.note = Some(vec![says]);
    }

    /// One of the theme's inks over one of its grounds. Where the
    /// theme names no ground for it, as a terminal with no theme to
    /// read has none, the square's own colours are swapped.
    pub(super) fn over(&self, ink: &str, ground: &str) -> Style {
        match self.theme.ink(ground) {
            Color::Reset => Style::default().looking(Looks::INVERSE),
            ground => Style::inked(self.theme.ink(ink)).on(ground),
        }
    }

    /// The colours a match is lit in, as his editor lights one: every
    /// match raised, and the one the cursor stands on in the accent.
    pub(super) fn lit(&self) -> Lit {
        Lit {
            found: self.over("strong", "raised"),
            current: self.over("on_accent", "accent"),
            selected: self.theme.ink("selection"),
            folded: Style::inked(self.theme.ink("muted")),
        }
    }

    /// Closes or opens the fold of the cell's screen the cursor is
    /// in, or every fold, and says in Vim's own words where it's in
    /// none.
    pub(super) fn folds(&mut self, fold: Fold) {
        if !self.joined.fold(fold) {
            self.modes.note = Some(vec!["No fold found".to_owned()]);
        }
    }
}
