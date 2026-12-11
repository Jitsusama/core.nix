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
//! A zone and a folder of his home are written as the line reads
//! one said first, bare (Joel, 11 December 2026, of `++in=`: "i
//! would never be able to remember that"); any other place is
//! written after `++in=`, which is what has the line take it for a
//! place, so he needn't remember it. A word he opened with `++in=`
//! keeps it.
//!
//! The places that fit are listed over the word as he types it
//! too, none written, as the prompt lists them and as his editor's
//! line lists what fits an argument: each as Tab would write it.
//! That none fits is said by Tab alone, since a line he is typing
//! has nothing said of it.

use super::command::{self, IN, Offer};
use super::suggests::{Listed, Row, Suggested};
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

/// Whether a line ends on the place a `:Sprout` line names.
pub(super) fn names(line: &str) -> bool {
    word(line).is_some()
}

/// A place as the line has it written where he typed the word
/// `bare`: one the line reads as a place said first, a zone or a
/// folder of his home, as it is, and any other after `++in=`.
fn written(place: String, bare: bool) -> String {
    let first = command::zone(&place).or_else(|| command::homed(&place));
    if bare && first == Some(place.as_str()) {
        place
    } else {
        format!("{IN}{place}")
    }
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
        let offered = offered.map(|(nth, place)| Offer {
            writes: format!("{lead}{}{after}", written(place, bare)),
            says: parts(&[&format!("{} of {many}", nth + 1)]),
            about: String::new(),
        });
        let offered = offered.collect();
        // A word he opened with `++in=` has it on every one written,
        // so the menu lists the places alone, over where his begins.
        let listed = if bare { from } else { from + IN.len() };
        self.offer(listed, offered, back);
    }

    /// Takes the places that fit what he had `typed` of one on a
    /// `:Sprout` line, to list over the word. None is written: Tab
    /// asks for them again and writes its first. Those that come
    /// once the word reads otherwise, or the caret has left the
    /// line's end, are of something he no longer asks. None that
    /// fit, and none that could be read, list nothing and say
    /// nothing: Tab says why.
    pub(super) fn placed_fit(&mut self, typed: &str, found: Result<Vec<String>, String>) {
        let Mode::Command(line) = &self.mode else {
            return;
        };
        let asked = word(line).is_some_and(|(_, said, _)| said == typed);
        if !asked || self.caret.behind() > 0 {
            return;
        }
        let mut places = found.unwrap_or_default();
        places.retain(|place| !place.contains(' '));
        let row = |word| Row {
            word,
            about: String::new(),
        };
        self.listed = Some(Listed {
            typed: line.clone(),
            rows: places.into_iter().map(row).collect(),
        });
    }

    /// The places listed for the word a `:Sprout` line ends on,
    /// each as Tab would write it, over where the place begins.
    /// Those listed for the word as it read a key ago stay until
    /// the window says what fits it now, so the menu doesn't leave
    /// and come back under each letter; what was listed for another
    /// command's line is none of this one's, and nothing typed of a
    /// place yet lists none.
    pub(super) fn placed_listed(&self, line: &str) -> Option<Suggested> {
        let (from, sought, bare) = word(line).filter(|(_, said, _)| !said.is_empty())?;
        let listed = self.listed.as_ref();
        let listed = listed.filter(|listed| names(&listed.typed) && !listed.rows.is_empty())?;
        let row = |row: &Row| Row {
            word: if bare {
                written(row.word.clone(), bare)
            } else {
                row.word.clone()
            },
            about: String::new(),
        };
        Some(Suggested {
            rows: listed.rows.iter().map(row).collect(),
            chosen: None,
            from: if bare { from } else { from + IN.len() },
            sought: sought.to_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::slice::from_ref;

    use crossterm::event::{Event, KeyCode};

    use super::super::tests::{letter, line, normal, noted};
    use super::super::{Does, Modes};
    use crate::pressed::{CONTROL, NONE, key, pressed};

    fn typed(words: &str) -> Vec<Event> {
        words.chars().map(letter).collect()
    }

    fn found(places: &[&str]) -> Result<Vec<String>, String> {
        places.iter().map(|place| Ok((*place).to_owned())).collect()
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
        // A zone and a folder of his home are written as the line
        // reads one said first; any other place after `++in=`,
        // which is what has the line take it for one.
        assert_eq!(line(&modes), "Sprout //system/reef mend it");
        assert_eq!(noted(&modes), ["1 of 3"]);
        // The menu lists each as it would be written, over where
        // his word begins.
        let written = ["//system/reef", "~/src/reef", "++in=/srv/reef"];
        let over = (written.map(str::to_owned).to_vec(), 7, "//re".to_owned());
        assert_eq!(listed(&modes), over);
        let steps = [
            (key(KeyCode::Tab, NONE), "~/src/reef", "2 of 3"),
            (key(KeyCode::Char('n'), CONTROL), "++in=/srv/reef", "3 of 3"),
            (key(KeyCode::Tab, NONE), "//system/reef", "1 of 3"),
            (key(KeyCode::BackTab, NONE), "++in=/srv/reef", "3 of 3"),
            (key(KeyCode::Char('p'), CONTROL), "~/src/reef", "2 of 3"),
        ];
        for (step, place, which) in steps {
            assert_eq!(pressed(&mut modes, from_ref(&step)), [], "{step:?}");
            assert_eq!(line(&modes), format!("Sprout {place} mend it"));
            assert_eq!(noted(&modes), [which], "after {step:?}");
        }
        // Return starts the work in the one written, its words
        // whole: a folder of his home said first among them, as a
        // zone is.
        let started = Does::Sprout {
            words: "~/src/reef mend it".to_owned(),
            place: Some("~/src/reef".to_owned()),
        };
        let ran = pressed(&mut modes, &[key(KeyCode::Enter, NONE)]);
        assert_eq!(ran, [started]);
    }

    #[test]
    fn a_place_is_written_bare_only_where_the_line_reads_it_said_first() {
        // His home alone, another's home and a folder from the
        // root are no place to the line said first, so each keeps
        // the `++in=` that has the line take it for one; and so
        // does any place where he typed `++in=` himself.
        let writes = [
            ("//system/reef", true, "//system/reef"),
            ("~/src/reef", true, "~/src/reef"),
            ("~", true, "++in=~"),
            ("~/", true, "++in=~/"),
            ("~tern/src", true, "++in=~tern/src"),
            ("/srv/reef", true, "++in=/srv/reef"),
            ("~/src/reef", false, "++in=~/src/reef"),
            ("//system/reef", false, "++in=//system/reef"),
        ];
        for (place, bare, line) in writes {
            let wrote = super::written(place.to_owned(), bare);
            assert_eq!(wrote, line, "{place}, bare {bare}");
        }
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

    /// What `listed` gives for `words` standing `from` letters in,
    /// found by `sought`.
    fn over(words: &[&str], from: usize, sought: &str) -> (Vec<String>, usize, String) {
        let words = words.iter().map(|word| (*word).to_owned());
        (words.collect(), from, sought.to_owned())
    }

    #[test]
    fn places_are_listed_as_he_types_one_on_a_sprout_line_and_none_is_written() {
        // Each letter of the place asks what fits it.
        let mut modes = typing("Sprout //r", 0);
        let typed = "//re".to_owned();
        assert_eq!(pressed(&mut modes, &[letter('e')]), [Does::Fit { typed }]);
        assert_eq!(modes.suggested(), None, "listed before any were said");
        // Each is listed as Tab would write it, and one whose name
        // holds a space, which Tab wouldn't write, isn't.
        let places = ["//system/reef", "~/src/reef", "~/src/reef two"];
        modes.places_fit("//re", found(&places));
        let both = ["//system/reef", "~/src/reef"];
        assert_eq!(listed(&modes), over(&both, 7, "//re"));
        assert_eq!(line(&modes), "Sprout //re", "listing them wrote one");
        assert_eq!(noted(&modes), [""; 0]);
        // Those listed stay under the next letter until the window
        // says what fits it, and what comes for the word as it read
        // a key ago is of something he no longer asks.
        pressed(&mut modes, &[letter('e')]);
        assert_eq!(listed(&modes), over(&both, 7, "//ree"));
        modes.places_fit("//re", found(&["//late"]));
        assert_eq!(listed(&modes), over(&both, 7, "//ree"));
        modes.places_fit("//ree", found(&places[..1]));
        assert_eq!(listed(&modes), over(&both[..1], 7, "//ree"));
        // None that fit, and none that could be read, list nothing
        // and say nothing: Tab says why.
        modes.places_fit("//ree", found(&[]));
        assert_eq!(modes.suggested(), None, "none fitting listed something");
        modes.places_fit("//ree", Err("the node didn't answer".to_owned()));
        assert_eq!(modes.suggested(), None, "none read listed something");
        assert_eq!(noted(&modes), [""; 0]);
    }

    #[test]
    fn after_in_the_places_are_listed_alone_and_only_while_a_place_is_typed() {
        let mut modes = typing("Sprout! ++in=r", 0);
        let asked = [Does::Fit {
            typed: "re".to_owned(),
        }];
        assert_eq!(pressed(&mut modes, &[letter('e')]), asked);
        let places = ["//system/reef", "~/src/reef"];
        modes.places_fit("re", found(&places));
        assert_eq!(listed(&modes), over(&places, 13, "re"));
        // Tab asks for them again and writes the first; once the
        // work's words follow, nothing is asked for or listed.
        tab(&mut modes);
        modes.places_found("re", false, found(&places));
        assert_eq!(line(&modes), "Sprout! ++in=//system/reef");
        assert_eq!(pressed(&mut modes, &typed(" mend")), []);
        assert_eq!(modes.suggested(), None, "listed over the work's words");
        // Nothing typed of a place asks for none and lists none,
        // though some were listed a key ago.
        let mut modes = typing("Sprout ++in=r", 0);
        modes.places_fit("r", found(&places));
        assert_eq!(listed(&modes), over(&places, 12, "r"));
        let erased = pressed(&mut modes, &[key(KeyCode::Backspace, NONE)]);
        assert_eq!(erased, []);
        assert_eq!(modes.suggested(), None, "listed for nothing typed");
        // A caret inside the line asks for none, and those that
        // come for it list none.
        let mut modes = typing("Sprout //re", 0);
        assert_eq!(pressed(&mut modes, &[key(KeyCode::Left, NONE)]), []);
        modes.places_fit("//re", found(&places));
        pressed(&mut modes, &[key(KeyCode::Right, NONE)]);
        assert_eq!(modes.suggested(), None, "listed with the caret inside");
        // Cells listed for another command's line are none of a
        // place's: the line he goes on to lists nothing of them.
        let mut modes = typing("b re", 0);
        modes.fitted(vec![("REEF01".to_owned(), "The Reef".to_owned())]);
        pressed(&mut modes, &[key(KeyCode::Char('u'), CONTROL)]);
        pressed(&mut modes, &typed("Sprout //re"));
        assert_eq!(modes.suggested(), None, "a buffer listed as a place");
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
