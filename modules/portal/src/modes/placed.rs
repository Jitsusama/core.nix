//! A place finished on the `:Sprout` line itself, where the prompt
//! that asks for one (placing.rs) was the only line Tab finished a
//! place on (Joel, 11 December 2026, as relayed: "I also need tab
//! completions"). The place a line names comes first after the
//! command: a word that opens with `/` or `~`, as a zone, a folder
//! or his home does, or one after `++in=`. Tab there asks the
//! window for the same places the prompt is offered, ranked the
//! same (places.rs), and writes the first where the word stood, or
//! the last by Shift+Tab; the keys that go through a command's
//! names go through them, and what he typed after the word stays.
//!
//! A zone is written as the line reads one, bare; any other place
//! is written after `++in=`, which is what has the line take it for
//! a place, so he needn't remember it. A word he opened with
//! `++in=` keeps it.

use super::command::{self, IN, Offer};
use super::{Mode, Modes, parts};

/// The place being typed on a `:Sprout` line as far as `before`
/// goes: where its word begins, what's typed of the place, and
/// whether the word is the place alone, with no `++in=` before it.
/// None where the line starts no work, the word isn't its first, or
/// it opens as no place does: the words of the work are his own.
fn word(before: &str) -> Option<(usize, &str, bool)> {
    let first = command::sprouting(before).filter(|first| !first.contains(' '))?;
    let from = before.len() - first.len();
    if let Some(said) = first.strip_prefix(IN) {
        return Some((from, said, false));
    }
    first.starts_with(['/', '~']).then_some((from, first, true))
}

impl Modes {
    /// What's typed, up to the caret, of the place a `:Sprout` line
    /// names: what the window is asked with for the places that
    /// could finish it.
    pub(super) fn place_typed(&self) -> Option<String> {
        let Mode::Command(line) = &self.mode else {
            return None;
        };
        let before = &line[..self.caret.at(line)];
        word(before).map(|(_, said, _)| said.to_owned())
    }

    /// Takes the places that could finish what he had `typed` of
    /// one on a `:Sprout` line and writes the first where the word
    /// stood, or the last where he went `back`. Those that come
    /// once the word reads otherwise are of something he no longer
    /// asks and change nothing under his hands. A place whose name
    /// holds a space isn't offered: the line would take it for a
    /// place that ends there.
    pub(super) fn placed_found(
        &mut self,
        typed: &str,
        back: bool,
        found: Result<Vec<String>, String>,
    ) {
        let Mode::Command(line) = &self.mode else {
            return;
        };
        let (before, after) = line.split_at(self.caret.at(line));
        let Some((from, _, bare)) = word(before).filter(|(_, said, _)| *said == typed) else {
            return;
        };
        if self.completing.is_some() {
            return;
        }
        let places = found.map(|mut places| {
            places.retain(|place| !place.contains(' '));
            places
        });
        let places = match places {
            Ok(places) if !places.is_empty() => places,
            Ok(_) => {
                self.note = Some(parts(&[&format!("no place matches {typed}")]));
                return;
            }
            Err(why) => {
                self.note = Some(parts(&["no places to offer", &why]));
                return;
            }
        };
        let lead = &before[..from];
        let many = places.len();
        let offered = places.into_iter().enumerate();
        let offered = offered.map(|(nth, place)| {
            let zoned = bare && command::zone(&place) == Some(place.as_str());
            let named = if zoned { place } else { format!("{IN}{place}") };
            Offer {
                writes: format!("{lead}{named}{after}"),
                says: parts(&[&format!("{} of {many}", nth + 1)]),
                about: String::new(),
            }
        });
        let offered = offered.collect();
        // A word he opened with `++in=` has it on every one written,
        // so the menu lists the places alone, over where his begins.
        let listed = if bare { from } else { from + IN.len() };
        self.offer(listed, offered, back);
    }
}

#[cfg(test)]
mod tests {
    use std::slice::from_ref;

    use crossterm::event::{Event, KeyCode};

    use super::super::tests::{letter, normal, noted};
    use super::super::{Does, Mode, Modes};
    use crate::pressed::{CONTROL, NONE, key, pressed};

    fn typed(words: &str) -> Vec<Event> {
        words.chars().map(letter).collect()
    }

    fn found(places: &[&str]) -> Result<Vec<String>, String> {
        places.iter().map(|place| Ok((*place).to_owned())).collect()
    }

    fn line(modes: &Modes) -> &str {
        match &modes.mode {
            Mode::Command(typed) => typed,
            other => panic!("the line is gone: {other:?}"),
        }
    }

    /// The command line as `said` is typed on it, the caret `back`
    /// letters before its end.
    fn typing(said: &str, back: usize) -> Modes {
        let mut modes = normal();
        pressed(&mut modes, &typed(&format!(":{said}")));
        pressed(&mut modes, &vec![key(KeyCode::Left, NONE); back]);
        modes
    }

    /// The words the menu over the line lists, how far into the line
    /// they stand, and what he typed of the word they finish.
    fn listed(modes: &Modes) -> (Vec<String>, usize, String) {
        let menu = modes.suggested().expect("a menu over the line");
        let words = menu.rows.into_iter().map(|row| row.word);
        (words.collect(), menu.from, menu.sought)
    }

    fn tab(modes: &mut Modes) -> Vec<Does> {
        pressed(modes, &[key(KeyCode::Tab, NONE)])
    }

    #[test]
    fn tab_on_the_place_a_sprout_line_names_asks_for_the_places_that_finish_it() {
        // A word that opens as a zone, his home or a folder does,
        // and one after `++in=`, by any spelling of the command,
        // with a `!` on it or none, and with the work typed after
        // it or not.
        let asks = [
            ("Sprout //sys", 0, "//sys"),
            ("Sp ~/s", 0, "~/s"),
            ("sprout /ho", 0, "/ho"),
            ("Sprout ++in=co", 0, "co"),
            ("Sprout ++in=", 0, ""),
            ("Sprout! //sys", 0, "//sys"),
            ("Sp! ++in=co", 0, "co"),
            ("Sprout //sys mend the gate", 14, "//sys"),
            ("Sprout ++in=co mend it", 8, "co"),
        ];
        for (said, back, place) in asks {
            let mut modes = typing(said, back);
            let typed = place.to_owned();
            let asked = [Does::Places { typed, back: false }];
            assert_eq!(tab(&mut modes), asked, "after :{said}");
            // The line waits as it was until the places come.
            assert_eq!(line(&modes), said, "after :{said}");
            let typed = place.to_owned();
            let asked = [Does::Places { typed, back: true }];
            let back = pressed(&mut modes, &[key(KeyCode::BackTab, NONE)]);
            assert_eq!(back, asked, "Shift+Tab after :{said}");
        }
        // The words of the work finish as nothing, and so does a
        // place the caret has left, or one after another command.
        let none = [
            ("Sprout mend", 0),
            ("Sprout ", 0),
            ("Sprout //sys mend", 0),
            ("Sprout mend //sys", 0),
            ("Sprout!//sys", 0),
            ("Records //sys", 0),
        ];
        for (said, back) in none {
            let mut modes = typing(said, back);
            assert_eq!(tab(&mut modes), [], "after :{said}");
            assert_eq!(line(&modes), said, "after :{said}");
        }
    }

    #[test]
    fn a_place_found_is_written_where_the_word_stood_and_the_work_stays() {
        let mut modes = typing("Sprout //re mend it", 8);
        tab(&mut modes);
        let places = ["//system/reef", "~/src/reef", "/srv/reef"];
        modes.places_found("//re", false, found(&places));
        // A zone is written as the line reads one; any other place
        // after `++in=`, which is what has the line take it for one.
        assert_eq!(line(&modes), "Sprout //system/reef mend it");
        assert_eq!(noted(&modes), ["1 of 3"]);
        // The menu lists each as it would be written, over where
        // his word begins.
        let written = ["//system/reef", "++in=~/src/reef", "++in=/srv/reef"];
        let over = (written.map(str::to_owned).to_vec(), 7, "//re".to_owned());
        assert_eq!(listed(&modes), over);
        let steps = [
            (key(KeyCode::Tab, NONE), "++in=~/src/reef", "2 of 3"),
            (key(KeyCode::Char('n'), CONTROL), "++in=/srv/reef", "3 of 3"),
            (key(KeyCode::Tab, NONE), "//system/reef", "1 of 3"),
            (key(KeyCode::BackTab, NONE), "++in=/srv/reef", "3 of 3"),
            (
                key(KeyCode::Char('p'), CONTROL),
                "++in=~/src/reef",
                "2 of 3",
            ),
        ];
        for (step, place, which) in steps {
            assert_eq!(pressed(&mut modes, from_ref(&step)), [], "{step:?}");
            assert_eq!(line(&modes), format!("Sprout {place} mend it"));
            assert_eq!(noted(&modes), [which], "after {step:?}");
        }
        // Return starts the work in the one written, its words whole.
        let started = Does::Sprout {
            words: "mend it".to_owned(),
            place: Some("~/src/reef".to_owned()),
        };
        let ran = pressed(&mut modes, &[key(KeyCode::Enter, NONE)]);
        assert_eq!(ran, [started]);
    }

    #[test]
    fn a_word_he_opened_with_in_keeps_it_and_the_last_is_first_where_he_went_back() {
        let mut modes = typing("Sprout ++in=re", 0);
        pressed(&mut modes, &[key(KeyCode::BackTab, NONE)]);
        modes.places_found("re", true, found(&["//system/reef", "~/src/reef"]));
        assert_eq!(line(&modes), "Sprout ++in=~/src/reef");
        assert_eq!(noted(&modes), ["2 of 2"]);
        // Every one written has the `++in=` he typed, so the menu
        // lists the places alone, over where his own begins.
        let places = ["//system/reef", "~/src/reef"];
        let over = (places.map(str::to_owned).to_vec(), 12, "re".to_owned());
        assert_eq!(listed(&modes), over);
        tab(&mut modes);
        assert_eq!(line(&modes), "Sprout ++in=//system/reef");
        // A key typed takes the one written as typed, and Tab after
        // a `/` asks for what's below it.
        pressed(&mut modes, &typed("/"));
        let typed = "//system/reef/".to_owned();
        assert_eq!(tab(&mut modes), [Does::Places { typed, back: false }]);
    }

    #[test]
    fn places_asked_for_twice_leave_the_one_written_as_it_stands() {
        // Tab and then Shift+Tab before any places come ask twice.
        // The first answer writes one, here the word as he typed
        // it; the second finds it written and moves nothing.
        let mut modes = typing("Sprout //system/reef", 0);
        tab(&mut modes);
        pressed(&mut modes, &[key(KeyCode::BackTab, NONE)]);
        let places = ["//system/reef", "//system/reef-build"];
        modes.places_found("//system/reef", false, found(&places));
        assert_eq!(noted(&modes), ["1 of 2"]);
        modes.places_found("//system/reef", true, found(&places));
        assert_eq!(line(&modes), "Sprout //system/reef");
        assert_eq!(noted(&modes), ["1 of 2"]);
    }

    #[test]
    fn places_that_come_late_or_not_at_all_write_nothing_and_say_why() {
        let mut modes = typing("Sprout //re", 0);
        tab(&mut modes);
        // Places for a word that reads otherwise now are of
        // something he no longer asks.
        pressed(&mut modes, &typed("e"));
        modes.places_found("//re", false, found(&["//system/reef"]));
        assert_eq!(line(&modes), "Sprout //ree");
        assert_eq!(noted(&modes), [""; 0]);
        // None that fit, and none that could be read, say so.
        modes.places_found("//ree", false, found(&[]));
        assert_eq!(line(&modes), "Sprout //ree");
        assert_eq!(noted(&modes), ["no place matches //ree"]);
        let unread = Err("the node didn't answer".to_owned());
        modes.places_found("//ree", false, unread);
        assert_eq!(
            noted(&modes),
            ["no places to offer", "the node didn't answer"]
        );
        // A place whose name holds a space is none the line could
        // take whole.
        modes.places_found("//ree", false, found(&["~/src/reef two"]));
        assert_eq!(line(&modes), "Sprout //ree");
        assert_eq!(noted(&modes), ["no place matches //ree"]);
    }
}
