//! What could finish the command line, as a menu over it lists them
//! (Joel, 2026-12-11: "i also want Ex mode completions and junk to
//! mimic neovim more"). His editor's command line lists its
//! suggestions in a float right over what's typed, as soon as
//! something is, each a row, the chosen one in the selection's
//! colour (nvim-cmp's `cmdline` source, as modules/neovim sets it
//! up). So here: a command's name being typed lists the commands it
//! could come to be, each with what it does, none chosen until a key
//! of the menu's chooses one; and whatever Tab went on to offer, a
//! buffer, a cell or a place, is listed with the one written chosen.
//! A buffer's or a cell's name being typed after its command lists
//! those it could be as it's typed too, none chosen, as there.
//! A place typed for new work lists the places it could be as it's
//! typed, as the window comes to say them, and so does the place a
//! `:Sprout` line names (placed.rs). Nothing is listed over
//! an empty line, as there, where Tab lists them all.

use super::command::{Completing, Offer, could, split};
use super::{Mode, Modes, placed};

/// One row of the menu: the word it would write and what's said of
/// it beside the word, which may be nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub word: String,
    pub about: String,
}

/// The menu over the command line: its rows in the order the keys go
/// through them, which of them is written on the line, how many
/// letters into what's typed the word they finish begins, which is
/// the square the rows' words stand over, and what he typed of that
/// word, which the rows were found by and is lit in each.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suggested {
    pub rows: Vec<Row>,
    pub chosen: Option<usize>,
    pub from: usize,
    pub sought: String,
}

/// What the window listed as able to finish the name typed after a
/// command, and the line it listed them for: they're shown while the
/// line still reads so, and no longer.
#[derive(Debug)]
pub(super) struct Listed {
    pub(super) typed: String,
    pub(super) rows: Vec<Row>,
}

impl Modes {
    /// Takes the cells that could finish the name being typed after
    /// a command, each by its address and its name, to list over the
    /// line as it now reads. None is written: Tab asks for them
    /// again and writes its first.
    pub fn fitted(&mut self, cells: Vec<(String, String)>) {
        let Mode::Command(typed) = &self.mode else {
            return;
        };
        let row = |(word, about)| Row { word, about };
        self.listed = Some(Listed {
            typed: typed.clone(),
            rows: cells.into_iter().map(row).collect(),
        });
    }

    /// Takes the places that could finish what he had `typed` of
    /// one for new work, each a whole answer, to list over the line
    /// that asks. None is written: Tab asks for them again and
    /// writes its first. Those that come once the line reads
    /// otherwise, or asks no more, are of something he no longer
    /// asks, and change no word said of the line as it reads now.
    /// None that fit, and none that can be read, list nothing and
    /// say so as Tab would; places that fit have the line ask again.
    pub fn places_fit(&mut self, typed: &str, found: Result<Vec<String>, String>) {
        if !self.places() {
            // No line asks for a place: they fit one a `:Sprout`
            // line names, listed over it there (placed.rs).
            return self.placed_fit(typed, found);
        }
        let stands = matches!(&self.mode, Mode::Command(line) if line == typed);
        if !stands {
            return;
        }
        self.note = match &found {
            Ok(places) if !places.is_empty() => self.asking(),
            none => self.unoffered(typed, none.as_ref().err().map(String::as_str)),
        };
        let row = |word| Row {
            word,
            about: String::new(),
        };
        self.listed = Some(Listed {
            typed: typed.to_owned(),
            rows: found.unwrap_or_default().into_iter().map(row).collect(),
        });
    }

    /// The places listed for the line that asks for one, over where
    /// what's typed of it begins. Those listed for the line as it
    /// read a key ago stay until the window says what fits it now,
    /// so the menu doesn't leave and come back under each letter.
    fn places_listed(&self, typed: &str) -> Option<Suggested> {
        let listed = self.listed.as_ref()?;
        let sought = typed.trim_start();
        (!listed.rows.is_empty()).then(|| Suggested {
            rows: listed.rows.clone(),
            chosen: None,
            from: typed.len() - sought.len(),
            sought: sought.to_owned(),
        })
    }

    /// The cells listed for the line as it reads, under where the
    /// name they would finish begins.
    fn fitting(&self, typed: &str) -> Option<Suggested> {
        let listed = self.listed.as_ref()?;
        let (_, rest) = split(typed.trim_start());
        let sought = rest.trim_start();
        (listed.typed == typed && !listed.rows.is_empty()).then(|| Suggested {
            rows: listed.rows.clone(),
            chosen: None,
            from: typed.len() - sought.len(),
            sought: sought.to_owned(),
        })
    }

    /// What the menu over the command line lists now, where anything
    /// could finish what's typed there.
    pub fn suggested(&self) -> Option<Suggested> {
        let Mode::Command(typed) = &self.mode else {
            return None;
        };
        if let Some(Completing {
            typed: before,
            from,
            tail,
            offered,
            at,
        }) = &self.completing
        {
            // The word each wrote ends where the caret stands: what
            // followed the caret follows it still, and is no part.
            let word = |line: &str| {
                let ends = line.len().saturating_sub(*tail);
                line.get(*from..ends).unwrap_or_default().to_owned()
            };
            let row = |Offer { writes, about, .. }: &Offer| Row {
                word: word(writes),
                about: about.clone(),
            };
            return Some(Suggested {
                rows: offered.iter().map(row).collect(),
                chosen: Some(*at),
                from: *from,
                // What he typed before a key of the menu's wrote
                // one: the line reads as the row written by now.
                sought: word(before),
            });
        }
        if self.caret.behind() > 0 {
            // A line the caret stands inside has nothing listed:
            // what's listed finishes the line's end.
            return None;
        }
        if self.places() {
            return self.places_listed(typed);
        }
        if placed::names(typed) {
            return self.placed_listed(typed);
        }
        let line = typed.trim_start();
        let (name, rest) = split(line);
        if !rest.is_empty() {
            return self.fitting(typed);
        }
        if name.is_empty() {
            return None;
        }
        let over = self.over.is_some();
        let rows: Vec<Row> = could(name)
            .iter()
            .map(|known| Row {
                word: known.whole.to_owned(),
                about: known.does(over),
            })
            .collect();
        (!rows.is_empty()).then(|| Suggested {
            rows,
            chosen: None,
            from: typed.len() - line.len(),
            sought: name.to_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::KeyCode;

    use super::super::tests::{letter, normal, noted};
    use super::*;
    use crate::modes::Does;
    use crate::pressed::{CONTROL, NONE, SHIFT, key, pressed};

    /// What stands once `keys` are pressed in Normal, a letter each.
    fn after(keys: &str) -> Modes {
        let mut modes = normal();
        let keys: Vec<_> = keys.chars().map(letter).collect();
        pressed(&mut modes, &keys);
        modes
    }

    /// The menu's rows as `WORD ABOUT`, and which is chosen.
    fn listed(modes: &Modes) -> (Vec<String>, Option<usize>) {
        let menu = modes.suggested().expect("a menu over the line");
        let rows = menu.rows.iter();
        let rows = rows.map(|row| format!("{} {}", row.word, row.about).trim().to_owned());
        (rows.collect(), menu.chosen)
    }

    /// What the menu's rows were found by.
    fn sought(modes: &Modes) -> String {
        modes.suggested().expect("a menu over the line").sought
    }

    #[test]
    fn a_name_being_typed_lists_the_commands_it_could_be_and_chooses_none() {
        // Nothing typed lists nothing, as his editor's line doesn't.
        assert_eq!(after(":").suggested(), None);
        assert_eq!(normal().suggested(), None, "no command line is open");
        let modes = after(":bu");
        let both = ["buffer opens", "buffers lists"].map(str::to_owned);
        assert_eq!(listed(&modes), (both.to_vec(), None));
        assert_eq!(modes.suggested().map(|menu| menu.from), Some(0));
        assert_eq!(sought(&modes), "bu", "what the rows were found by");
        // Each by its whole name, which is what a key of the menu's
        // writes, and where the name begins on the line.
        let modes = after(":  q");
        assert_eq!(listed(&modes), (vec!["quit closes".to_owned()], None));
        assert_eq!(modes.suggested().map(|menu| menu.from), Some(2));
        assert_eq!(sought(&modes), "q", "the spaces before it were sought");
        // A name no command starts with lists none, and neither does
        // a line that has gone on past its name.
        assert_eq!(after(":zz").suggested(), None);
        assert_eq!(after(":b ").suggested(), None);
        assert_eq!(after(":b ga").suggested(), None);
    }

    #[test]
    fn the_menu_s_keys_choose_the_row_they_write_and_ctrl_e_chooses_none_again() {
        let mut modes = after(":bu");
        let both = ["buffer opens", "buffers lists"].map(str::to_owned);
        pressed(&mut modes, &[key(KeyCode::Tab, NONE)]);
        // The rows hold still while the line goes through them, lit
        // by what he typed and not by what a key of theirs wrote.
        assert_eq!(listed(&modes), (both.to_vec(), Some(0)));
        assert_eq!(sought(&modes), "bu", "sought by what was written");
        pressed(&mut modes, &[key(KeyCode::Tab, NONE)]);
        assert_eq!(listed(&modes), (both.to_vec(), Some(1)));
        pressed(&mut modes, &[key(KeyCode::BackTab, SHIFT)]);
        assert_eq!(listed(&modes), (both.to_vec(), Some(0)));
        pressed(&mut modes, &[key(KeyCode::Char('e'), CONTROL)]);
        assert_eq!(listed(&modes), (both.to_vec(), None));
        // Tab on an empty line lists them all, the first written.
        let mut modes = after(":");
        pressed(&mut modes, &[key(KeyCode::Tab, NONE)]);
        let (rows, chosen) = listed(&modes);
        assert_eq!(rows.first().map(String::as_str), Some("quit closes"));
        assert_eq!((rows.len(), chosen), (20, Some(0)), "each command a row");
    }

    #[test]
    fn cells_offered_are_listed_by_address_with_their_names_under_what_names_them() {
        let mut modes = after(":buffer ga");
        let cells = [("GATE01", "Gate on a Room"), ("GATE02", "Gate Two")];
        let cells = cells.map(|(address, called)| (address.to_owned(), called.to_owned()));
        modes.offered(cells.to_vec(), true);
        let rows = ["GATE01 Gate on a Room", "GATE02 Gate Two"].map(str::to_owned);
        assert_eq!(listed(&modes), (rows.to_vec(), Some(1)));
        // The addresses stand over where one is written on the line,
        // found by what he typed there.
        assert_eq!(modes.suggested().map(|menu| menu.from), Some(7));
        assert_eq!(sought(&modes), "ga", "what the cells were found by");
    }

    #[test]
    fn a_cell_s_name_being_typed_asks_which_fit_and_lists_them_while_the_line_reads_so() {
        let lists = |said: &str, every: bool| {
            let said = said.to_owned();
            vec![Does::Lists { said, every }]
        };
        let mut modes = after(":b g");
        assert_eq!(pressed(&mut modes, &[letter('a')]), lists("ga", false));
        assert_eq!(modes.suggested(), None, "listed before the window said");
        let cells = [("GATE01", "Gate on a Room"), ("GATE02", "Gate Two")];
        let cells = cells.map(|(address, called)| (address.to_owned(), called.to_owned()));
        modes.fitted(cells.to_vec());
        let rows = ["GATE01 Gate on a Room", "GATE02 Gate Two"].map(str::to_owned);
        assert_eq!(listed(&modes), (rows.to_vec(), None), "none is written yet");
        assert_eq!(modes.suggested().map(|menu| menu.from), Some(2));
        assert_eq!(sought(&modes), "ga", "the name typed after the command");
        // The list was for the line as it read: a letter more asks
        // again, and nothing is listed until the window answers.
        assert_eq!(pressed(&mut modes, &[letter('t')]), lists("gat", false));
        assert_eq!(modes.suggested(), None, "a list outlived its line");
        modes.fitted(Vec::new());
        assert_eq!(modes.suggested(), None, "none fitting listed something");
        // `:e` takes any cell, asked for as soon as its name can
        // begin; a command that takes no cell asks nothing.
        let mut modes = after(":e");
        assert_eq!(pressed(&mut modes, &[letter(' ')]), lists("", true));
        modes.fitted(cells.to_vec());
        assert_eq!(listed(&modes), (rows.to_vec(), None));
        let mut modes = after(":q");
        assert_eq!(pressed(&mut modes, &[letter(' ')]), []);
    }

    #[test]
    fn a_line_the_caret_stands_inside_lists_nothing_until_it_s_at_its_end_again() {
        let both = ["buffer opens", "buffers lists"].map(str::to_owned);
        let mut modes = after(":bu");
        pressed(&mut modes, &[key(KeyCode::Left, NONE)]);
        assert_eq!(modes.suggested(), None, "listed for a line's middle");
        pressed(&mut modes, &[key(KeyCode::End, NONE)]);
        assert_eq!(listed(&modes), (both.to_vec(), None));
        // A cell's name is asked for at the line's end alone.
        let mut modes = after(":b ga");
        assert_eq!(pressed(&mut modes, &[key(KeyCode::Left, NONE)]), []);
        assert_eq!(pressed(&mut modes, &[letter('x')]), []);
        let (said, every) = ("gxa".to_owned(), false);
        assert_eq!(
            pressed(&mut modes, &[key(KeyCode::Right, NONE)]),
            [Does::Lists { said, every }]
        );
    }

    #[test]
    fn a_place_being_typed_lists_the_places_it_could_be_and_chooses_none() {
        let mut modes = normal();
        assert!(modes.asks_where("mend the gate"), "the ask wasn't opened");
        let fit = |typed: &str| {
            let typed = typed.to_owned();
            vec![Does::Fit { typed }]
        };
        // Nothing typed of a place asks for none.
        assert_eq!(pressed(&mut modes, &[letter(' '), letter('c')]), fit(" c"));
        assert_eq!(modes.suggested(), None, "listed before any were said");
        let places = ["core.nix", "~/src/coral"].map(str::to_owned);
        modes.places_fit(" c", Ok(places.to_vec()));
        assert_eq!(listed(&modes), (places.to_vec(), None));
        assert_eq!(modes.suggested().map(|menu| menu.from), Some(1));
        assert_eq!(sought(&modes), "c");
        // Those listed stay under the next letter until the window
        // says what fits it, and what comes for a line he has typed
        // past changes nothing.
        assert_eq!(pressed(&mut modes, &[letter('o')]), fit(" co"));
        modes.places_fit(" c", Ok(vec!["late".to_owned()]));
        assert_eq!(listed(&modes), (places.to_vec(), None));
        assert_eq!(sought(&modes), "co");
        modes.places_fit(" co", Ok(places[..1].to_vec()));
        assert_eq!(listed(&modes), (places[..1].to_vec(), None));
        // None that fit, or none that can be read, lists nothing and
        // says so on the line as Tab would, so no list is no puzzle.
        let asks = ["it needs a place: a zone as //PATH, or none", FOR, LEAVES];
        assert_eq!(noted(&modes), asks);
        modes.places_fit(" co", Ok(Vec::new()));
        assert_eq!(modes.suggested(), None, "nothing fit, and a menu stood");
        assert_eq!(noted(&modes), ["no place matches co", FOR, LEAVES]);
        // Places that fit it after all have the line ask again.
        modes.places_fit(" co", Ok(places.to_vec()));
        assert_eq!(noted(&modes), asks);
        modes.places_fit(" co", Err("the node didn't answer".to_owned()));
        assert_eq!(modes.suggested(), None, "none was read, and a menu stood");
        let unread = ["no places to offer", "the node didn't answer", LEAVES];
        assert_eq!(noted(&modes), unread);
    }

    const FOR: &str = "for: mend the gate";
    const LEAVES: &str = "Esc leaves it";

    #[test]
    fn what_comes_for_a_line_he_has_typed_past_changes_no_word_said_of_the_line_as_it_reads() {
        let mut modes = normal();
        assert!(modes.asks_where("mend the gate"), "the ask wasn't opened");
        pressed(&mut modes, &[letter('z'), letter('z')]);
        let asks = ["it needs a place: a zone as //PATH, or none", FOR, LEAVES];
        // The first letter's answer comes after the second was typed.
        modes.places_fit("z", Err("the node didn't answer".to_owned()));
        assert_eq!(noted(&modes), asks, "an older ask's answer was said");
        modes.places_fit("zz", Ok(Vec::new()));
        let none = ["no place matches zz", FOR, LEAVES];
        assert_eq!(noted(&modes), none);
        // And one that comes later still for the line as it read
        // before doesn't take the newer one's words.
        modes.places_fit("z", Ok(vec!["~/src/zinc".to_owned()]));
        assert_eq!(noted(&modes), none, "an older ask's answer was said");
        assert_eq!(modes.suggested(), None, "an older ask's places were listed");
    }

    #[test]
    fn what_was_said_of_no_places_stays_under_the_next_letter_until_its_answer_comes() {
        let mut modes = normal();
        assert!(modes.asks_where("mend the gate"), "the ask wasn't opened");
        let asks = ["it needs a place: a zone as //PATH, or none", FOR, LEAVES];
        pressed(&mut modes, &[letter('z')]);
        modes.places_fit("z", Ok(Vec::new()));
        let none = ["no place matches z", FOR, LEAVES];
        assert_eq!(noted(&modes), none);
        // As the menu stays under the next letter, so do the words
        // that stand where it would: they don't go and come back.
        pressed(&mut modes, &[letter('i')]);
        assert_eq!(noted(&modes), none, "the words left before the answer came");
        modes.places_fit("zi", Err("the node didn't answer".to_owned()));
        let unread = ["no places to offer", "the node didn't answer", LEAVES];
        assert_eq!(noted(&modes), unread);
        pressed(&mut modes, &[letter('n')]);
        assert_eq!(
            noted(&modes),
            unread,
            "the words left before the answer came"
        );
        modes.places_fit("zin", Ok(vec!["~/src/zinc".to_owned()]));
        assert_eq!(noted(&modes), asks);
        // A key that asks for nothing, the line emptied or the caret
        // gone inside it, has nothing coming to say otherwise.
        modes.places_fit("zin", Ok(Vec::new()));
        pressed(&mut modes, &[key(KeyCode::Left, NONE)]);
        assert_eq!(
            noted(&modes),
            asks,
            "words of the line's end stood inside it"
        );
        pressed(&mut modes, &[key(KeyCode::End, NONE)]);
        modes.places_fit("zin", Ok(Vec::new()));
        pressed(&mut modes, &[key(KeyCode::Char('u'), CONTROL)]);
        assert_eq!(noted(&modes), asks, "words of a line stood over none");
    }

    #[test]
    fn places_are_listed_for_the_end_of_a_line_that_asks_for_one() {
        let mut modes = normal();
        assert!(modes.asks_where("mend the gate"), "the ask wasn't opened");
        let places = vec!["core.nix".to_owned()];
        pressed(&mut modes, &[letter('c'), letter('o')]);
        modes.places_fit("co", Ok(places.clone()));
        // The caret inside the line lists nothing, and what's typed
        // there asks for nothing, nor do places that come late list
        // any: back at the end it asks again, and lists them.
        let inside = [key(KeyCode::Left, NONE), letter('x')];
        assert_eq!(pressed(&mut modes, &inside), []);
        assert_eq!(modes.suggested(), None, "listed with the caret inside");
        modes.places_fit("cxo", Ok(places.clone()));
        assert_eq!(modes.suggested(), None, "listed with the caret inside");
        let typed = "cxo".to_owned();
        assert_eq!(
            pressed(&mut modes, &[key(KeyCode::Right, NONE)]),
            [Does::Fit { typed }]
        );
        assert_eq!(listed(&modes), (places.clone(), None));
        // A line emptied lists nothing and asks for nothing.
        assert_eq!(pressed(&mut modes, &[key(KeyCode::Char('u'), CONTROL)]), []);
        assert_eq!(modes.suggested(), None, "an empty line listed places");
        // An ask opened after one that listed some lists none of
        // them over its empty line.
        pressed(&mut modes, &[letter('c')]);
        modes.places_fit("c", Ok(places.clone()));
        pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
        assert!(modes.asks_where("mend the hinge"), "the ask wasn't opened");
        assert_eq!(modes.suggested(), None, "the last ask's places stood");
        // Places that come for a line that asks for none are
        // nobody's, and aren't listed as the cells a command names.
        let mut command = after(":b g");
        command.places_fit("b g", Ok(places));
        assert_eq!(command.suggested(), None, "a command listed places");
    }

    #[test]
    fn places_found_are_listed_whole_once_tab_has_asked_for_them() {
        let mut modes = normal();
        assert!(modes.asks_where("mend the gate"), "the ask wasn't opened");
        pressed(&mut modes, &[letter('c')]);
        assert_eq!(modes.suggested(), None, "listed before any were said");
        let places = ["core.nix", "core.nix/modules"].map(str::to_owned);
        modes.places_found("c", false, Ok(places.to_vec()));
        assert_eq!(listed(&modes), (places.to_vec(), Some(0)));
        assert_eq!(modes.suggested().map(|menu| menu.from), Some(0));
        // A place that starts as a command's name does is no
        // command, and lists none.
        let mut named = normal();
        assert!(named.asks_where("mend the gate"), "the ask wasn't opened");
        pressed(&mut named, &[letter('b'), letter('u')]);
        assert_eq!(named.suggested(), None, "a place listed commands");
    }
}
