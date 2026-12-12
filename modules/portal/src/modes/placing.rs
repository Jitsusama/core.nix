//! The place asked for by `:Sprout! WORDS` that name none (Joel,
//! 2026-12-10: "if in is required it should prompt me after for it
//! if not provided and not lose what i typed in"). It was asked
//! after the node refused work with no repository to begin in,
//! until he found answering it from memory too much
//! (sprouting.rs): such work now begins with none, and the `!` is
//! how he asks to be asked. The command line opens again with the
//! work kept and a prompt of its own, as his editor's does for a
//! command that asks: what's typed there is the folder or place,
//! Return starts the work in it, and Return on nothing, Escape,
//! Ctrl+C or Backspace on nothing start none. The work as he typed
//! it is in the line's history either way, and once started so is
//! the line that says both, so Up has it whole the next time.
//!
//! Tab finishes what's typed of a place, as it finishes a command's
//! name: the window is asked for the places that could (places.rs:
//! the node's own, and below one the folders of its trunk), the
//! first is written on the line, or the last by Shift+Tab, and Tab,
//! Shift+Tab, Ctrl+N and Ctrl+P go on through them (Joel,
//! 2026-12-10: "it should support completion against repos i have
//! and against their main branch paths"). Any other key takes what's
//! written as typed, so a `/` after a place and Tab again goes into
//! its folders. The answer `none` asks for work with no repository
//! (places.rs), which the line names so he needn't remember it.
//!
//! The places that could finish what's typed are listed over the
//! line as he types it too, none written (suggests.rs), as his
//! editor's line lists what fits before Tab is pressed.

use std::time::Instant;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::command::{IN, Offer};
use super::{Does, Mode, Modes, Pressed, caret, parts};

impl Modes {
    /// Asks where the work `words` say begins, on the command line.
    /// Not while the keys are anyone's but the window's at rest in
    /// Normal, since a line opened under hands that are typing or
    /// selecting takes keys meant for something else: false there,
    /// and the window says what names a place.
    pub fn asks_where(&mut self, words: &str) -> bool {
        let rests = self.mode == Mode::Normal && self.selects().is_none();
        if !rests || self.goes() {
            return false;
        }
        self.placing = Some(words.to_owned());
        self.listed = None;
        self.caret.ends();
        self.mode = Mode::Command(String::new());
        self.note = self.asking();
        true
    }

    /// Whether the command line is asking where work begins, which
    /// the line shows by its prompt.
    pub fn places(&self) -> bool {
        self.placing.is_some() && matches!(self.mode, Mode::Command(_))
    }

    /// What the line says beside the place being typed: what's asked
    /// first, then the work it's for, then the way out.
    pub(super) fn asking(&self) -> Option<Vec<String>> {
        let words = self.placing.as_ref()?;
        let work = format!("for: {words}");
        Some(parts(&[
            "it needs a place: a zone as //PATH, or none",
            &work,
            "Esc leaves it",
        ]))
    }

    /// What the line says where no place can be offered for what he
    /// `typed`: `why` none could be read, or with none that none
    /// matches it. Tab and each letter typed say the same, so a list
    /// that doesn't come is never his to puzzle out (2026-12-11:
    /// "there was no completion help of any sort").
    pub(super) fn unoffered(&self, typed: &str, why: Option<&str>) -> Option<Vec<String>> {
        let work = format!("for: {}", self.placing.as_ref()?);
        let none = match (why, typed.trim()) {
            (Some(why), _) => return Some(parts(&["no places to offer", why, "Esc leaves it"])),
            (None, "") => "the node lists no places".to_owned(),
            (None, typed) => format!("no place matches {typed}"),
        };
        Some(parts(&[&none, &work, "Esc leaves it"]))
    }

    /// Takes the places that could finish what he had `typed` as he
    /// asked, each a whole answer, and writes the first on the line,
    /// or the last where he went `back`. One that comes once the
    /// line reads otherwise, or asks no more, is of something he no
    /// longer asks and changes nothing under his hands.
    pub fn places_found(&mut self, typed: &str, back: bool, found: Result<Vec<String>, String>) {
        if self.placing.is_none() {
            // No line asks for a place: it's one a `:Sprout` line
            // names, finished where it stands there (placed.rs).
            return self.placed_found(typed, back, found);
        }
        let stands = matches!(&self.mode, Mode::Command(line) if line == typed);
        let Some(words) = self.placing.as_ref().filter(|_| stands) else {
            return;
        };
        if self.completing.is_some() {
            return;
        }
        let work = format!("for: {words}");
        let places = match found {
            Ok(places) if !places.is_empty() => places,
            none => {
                self.note = self.unoffered(typed, none.err().as_deref());
                return;
            }
        };
        let many = places.len();
        let said = |nth: usize| parts(&[&format!("{} of {many}", nth + 1), &work]);
        let offered = places.into_iter().enumerate();
        let offered = offered.map(|(nth, place)| Offer {
            writes: place,
            says: said(nth),
            about: String::new(),
        });
        self.offer(0, offered.collect(), back);
    }

    /// Whether a key goes through the places that could finish the
    /// line, and whether back: Tab and Shift+Tab, which ask for them
    /// too, and Ctrl+N and Ctrl+P once one is written.
    fn through_places(&self, key: &KeyEvent) -> Option<bool> {
        let control = key.modifiers == KeyModifiers::CONTROL;
        let written = self.completing.is_some();
        match key.code {
            KeyCode::BackTab => Some(true),
            KeyCode::Tab => Some(key.modifiers.contains(KeyModifiers::SHIFT)),
            KeyCode::Char('p') if control && written => Some(true),
            KeyCode::Char('n') if control && written => Some(false),
            _ => None,
        }
    }

    /// Takes a key of the line while it asks for a place: the keys
    /// that edit the line edit it, Tab finishes the place, and none
    /// goes through the commands or the lines he ran, which are no
    /// places.
    pub(super) fn names_a_place(&mut self, key: &KeyEvent, now: Instant) -> Vec<Does> {
        let control = key.modifiers == KeyModifiers::CONTROL;
        if let Some(back) = self.through_places(key) {
            // What's finished is the line's end, as a command's is.
            self.caret.ends();
            if self.completing.is_some() {
                return self.completes(back);
            }
            let Mode::Command(typed) = &self.mode else {
                return vec![];
            };
            let typed = typed.clone();
            return vec![Does::Places { typed, back }];
        }
        // Any other key takes the place written as typed.
        let written = self.completing.take().is_some();
        let Mode::Command(typed) = &mut self.mode else {
            return vec![];
        };
        let was = (typed.clone(), self.caret.behind());
        let leaves = match key.code {
            KeyCode::Esc => true,
            KeyCode::Char('c') if control => true,
            _ if caret::leaves(key) && typed.is_empty() => true,
            KeyCode::Enter => {
                let place = typed.trim().to_owned();
                if !place.is_empty() {
                    return self.starts_in(&place, now);
                }
                true
            }
            // Any other key of the line's moves the caret in the
            // place or edits it there (caret.rs).
            _ => {
                self.caret.edits(typed, key);
                false
            }
        };
        if leaves {
            // The work asked about goes with the line, at the next
            // thing the window's terminal says.
            self.mode = self.ended();
            let kept = ": and Up has it as typed";
            self.note = Some(parts(&["not sprouted: no place named", kept]));
            return vec![];
        }
        // A key that left the line and its caret as they were asks
        // for nothing again, unless it took a place Tab wrote as
        // typed, which what's listed doesn't fit yet.
        let now = (self.typed().to_owned(), self.caret.behind());
        if now == was && !written {
            return vec![];
        }
        let asks = self.fits_a_place();
        // What the last answer said of no places stays until this
        // key's comes, as the menu does, so the words don't go and
        // come back under each letter. A place Tab wrote says which
        // of how many it was, and a key that asks for nothing has no
        // answer coming: after either the line says what it asks.
        if written || asks.is_empty() {
            self.note = self.asking();
        }
        asks
    }

    /// What's typed on the command line, or nothing where none is.
    fn typed(&self) -> &str {
        match &self.mode {
            Mode::Command(typed) => typed,
            _ => "",
        }
    }

    /// Asks the window to list the places that could finish the one
    /// the line now ends on, as his editor's line lists what fits
    /// as it's typed. Not over an empty line, nor while the caret
    /// stands before the line's end, where nothing is listed.
    fn fits_a_place(&mut self) -> Vec<Does> {
        let typed = self.typed().to_owned();
        if typed.trim().is_empty() || self.caret.behind() > 0 {
            self.listed = None;
            return vec![];
        }
        vec![Does::Fit { typed }]
    }

    /// Starts the work asked about in `place`, and keeps the line
    /// that says both as the newest he ran.
    fn starts_in(&mut self, place: &str, now: Instant) -> Vec<Does> {
        let Some(words) = self.placing.take() else {
            return vec![];
        };
        self.history.keep(&format!("Sprout {IN}{place} {words}"));
        self.mode = self.ended();
        self.note = None;
        // Held, Return would give the cell the keys.
        self.asked = Some((KeyCode::Enter, now, Pressed::Once));
        vec![Does::Sprout {
            words,
            place: Some(place.to_owned()),
        }]
    }
}

#[cfg(test)]
mod tests {
    use std::slice::from_ref;
    use std::time::Duration;

    use alacritty_terminal::term::TermMode;
    use crossterm::event::{Event, KeyCode};

    use super::super::tests::{letter, line, normal, noted};
    use super::*;
    use crate::pressed::{CONTROL, NONE, SHIFT, key, pressed};

    const WORK: &str = "mend the gate's hinge";
    const ASKS: [&str; 3] = [
        "it needs a place: a zone as //PATH, or none",
        "for: mend the gate's hinge",
        "Esc leaves it",
    ];
    const LEFT: [&str; 2] = ["not sprouted: no place named", ": and Up has it as typed"];

    fn typed(words: &str) -> Vec<Event> {
        words.chars().map(letter).collect()
    }

    /// The window at rest in Normal, `:Sprout WORK` run and the ask
    /// for its place opened, as the node's answer opens it.
    fn asked() -> Modes {
        let mut modes = normal();
        let mut keys = typed(&format!(":Sprout {WORK}"));
        keys.push(key(KeyCode::Enter, NONE));
        let does = pressed(&mut modes, &keys);
        assert_eq!(does.len(), 1, "the work was asked for: {does:?}");
        assert!(modes.asks_where(WORK), "Normal at rest is asked");
        modes
    }

    fn enter() -> Event {
        key(KeyCode::Enter, NONE)
    }

    /// What `keys` did, apart from asking what fits the place as
    /// each letter of it is typed (suggests.rs has those).
    fn did(modes: &mut Modes, keys: &[Event]) -> Vec<Does> {
        let mut did = pressed(modes, keys);
        did.retain(|does| !matches!(does, Does::Fit { .. }));
        did
    }

    #[test]
    fn the_ask_opens_an_empty_line_that_says_what_it_is_for() {
        let modes = asked();
        assert_eq!(modes.mode, Mode::Command(String::new()));
        assert!(modes.places(), "the line asks for a place");
        assert_eq!(noted(&modes), ASKS);
    }

    #[test]
    fn return_on_a_place_starts_the_work_there_and_keeps_the_whole_line() {
        let mut modes = asked();
        let mut keys = typed(" ~/src/reef ");
        keys.push(enter());
        let does = did(&mut modes, &keys);
        let started = Does::Sprout {
            words: WORK.to_owned(),
            place: Some("~/src/reef".to_owned()),
        };
        assert_eq!(does, [started]);
        assert_eq!(modes.mode, Mode::Normal);
        assert!(!modes.places(), "the ask is over");
        assert_eq!(noted(&modes), [""; 0], "a started sprout says itself");
        // Up has the line that says both, and before it the one typed.
        let up = key(KeyCode::Up, NONE);
        pressed(&mut modes, &[letter(':'), up.clone()]);
        let whole = format!("Sprout ++in=~/src/reef {WORK}");
        assert_eq!(modes.mode, Mode::Command(whole));
        pressed(&mut modes, &[up]);
        assert_eq!(modes.mode, Mode::Command(format!("Sprout {WORK}")));
    }

    #[test]
    fn return_held_after_it_named_a_place_is_nobody_s() {
        let mut modes = asked();
        pressed(&mut modes, &typed("reef"));
        let now = Instant::now();
        let does = modes.take(&enter(), TermMode::empty(), now);
        assert_eq!(does.len(), 1, "Return started the work: {does:?}");
        let soon = now + Duration::from_millis(200);
        assert!(modes.still_held(&enter(), soon), "Return held was typed");
    }

    #[test]
    fn the_line_s_editing_keys_edit_the_place_and_the_ask_stays() {
        let mut modes = asked();
        let mut keys = typed("src/reef  wrong");
        keys.push(key(KeyCode::Char('w'), CONTROL));
        keys.push(key(KeyCode::Backspace, NONE));
        keys.push(key(KeyCode::Char('h'), CONTROL));
        assert_eq!(did(&mut modes, &keys), []);
        assert_eq!(modes.mode, Mode::Command("src/reef".to_owned()));
        assert_eq!(noted(&modes), ASKS);
        // No key goes through commands or the lines he ran.
        let through = [
            key(KeyCode::Up, NONE),
            key(KeyCode::Down, NONE),
            key(KeyCode::Char('p'), CONTROL),
            key(KeyCode::Char('n'), CONTROL),
            key(KeyCode::Char('y'), CONTROL),
            key(KeyCode::Char('e'), CONTROL),
        ];
        for through in through {
            assert_eq!(pressed(&mut modes, from_ref(&through)), []);
            let stays = Mode::Command("src/reef".to_owned());
            assert_eq!(modes.mode, stays, "after {through:?}");
            assert_eq!(noted(&modes), ASKS, "after {through:?}");
        }
        pressed(&mut modes, &[key(KeyCode::Char('u'), CONTROL)]);
        assert_eq!(modes.mode, Mode::Command(String::new()));
        assert!(modes.places(), "an emptied line asks still");
    }

    const FOR: &str = "for: mend the gate's hinge";

    fn found(places: &[&str]) -> Result<Vec<String>, String> {
        places.iter().map(|place| Ok((*place).to_owned())).collect()
    }

    #[test]
    fn tab_asks_for_the_places_that_could_finish_what_s_typed() {
        let ways = [
            (key(KeyCode::Tab, NONE), false),
            (key(KeyCode::BackTab, NONE), true),
            (key(KeyCode::Tab, SHIFT), true),
        ];
        for (way, back) in ways {
            let mut modes = asked();
            pressed(&mut modes, &typed("co"));
            let typed = "co".to_owned();
            let asks = Does::Places { typed, back };
            assert_eq!(pressed(&mut modes, from_ref(&way)), [asks], "{way:?}");
            // The line waits as it was until the places come.
            assert_eq!(line(&modes), "co", "after {way:?}");
            assert_eq!(noted(&modes), ASKS, "after {way:?}");
        }
    }

    #[test]
    fn a_place_tab_wrote_is_asked_about_as_typed_once_a_key_takes_it() {
        let mut modes = asked();
        pressed(&mut modes, &typed("co"));
        pressed(&mut modes, &[key(KeyCode::Tab, NONE)]);
        modes.places_found("co", false, found(&["~/src/core", "~/src/coral"]));
        // Up goes through no lines here and edits nothing, but it
        // takes what Tab wrote as typed, which what was listed for
        // `co` no longer fits.
        let up = key(KeyCode::Up, NONE);
        let typed = "~/src/core".to_owned();
        assert_eq!(pressed(&mut modes, from_ref(&up)), [Does::Fit { typed }]);
        // Pressed again it changes nothing, and asks for nothing.
        assert_eq!(pressed(&mut modes, from_ref(&up)), []);
    }

    #[test]
    fn the_places_found_are_gone_through_on_the_line_and_one_is_taken_as_typed() {
        let mut modes = asked();
        pressed(&mut modes, &typed("co"));
        let places = ["~/src/core", "~/src/core.nix", "//areas/core/kelp"];
        modes.places_found("co", false, found(&places));
        assert_eq!(line(&modes), "~/src/core");
        assert_eq!(noted(&modes), ["1 of 3", FOR]);
        assert!(modes.places(), "the line asks for a place still");
        // Tab and Ctrl+N go on, Shift+Tab and Ctrl+P back, round
        // either end, and none asks the window again.
        let steps = [
            (key(KeyCode::Tab, NONE), "~/src/core.nix", "2 of 3"),
            (
                key(KeyCode::Char('n'), CONTROL),
                "//areas/core/kelp",
                "3 of 3",
            ),
            (key(KeyCode::Tab, NONE), "~/src/core", "1 of 3"),
            (key(KeyCode::BackTab, NONE), "//areas/core/kelp", "3 of 3"),
            (key(KeyCode::Char('p'), CONTROL), "~/src/core.nix", "2 of 3"),
        ];
        for (step, writes, which) in steps {
            assert_eq!(pressed(&mut modes, from_ref(&step)), [], "{step:?}");
            assert_eq!(line(&modes), writes, "after {step:?}");
            assert_eq!(noted(&modes), [which, FOR], "after {step:?}");
        }
        // A key typed takes the one written as typed, and Tab after
        // it asks for what's below.
        pressed(&mut modes, &typed("/"));
        assert_eq!(line(&modes), "~/src/core.nix/");
        assert_eq!(noted(&modes), ASKS);
        let typed = "~/src/core.nix/".to_owned();
        let below = Does::Places { typed, back: false };
        assert_eq!(pressed(&mut modes, &[key(KeyCode::Tab, NONE)]), [below]);
        modes.places_found("~/src/core.nix/", true, found(&["~/src/core.nix/docs"]));
        assert_eq!(line(&modes), "~/src/core.nix/docs");
        assert_eq!(noted(&modes), ["1 of 1", FOR]);
        // Return starts the work in the one written.
        let started = Does::Sprout {
            words: WORK.to_owned(),
            place: Some("~/src/core.nix/docs".to_owned()),
        };
        assert_eq!(pressed(&mut modes, &[enter()]), [started]);
        // The next line he opens goes through no place.
        pressed(&mut modes, &[letter(':'), key(KeyCode::Tab, NONE)]);
        assert_eq!(line(&modes), "quit");
    }

    #[test]
    fn the_last_place_is_written_first_where_he_went_back() {
        let mut modes = asked();
        modes.places_found("", true, found(&["~/src/core", "//system"]));
        assert_eq!(line(&modes), "//system");
        assert_eq!(noted(&modes), ["2 of 2", FOR]);
    }

    #[test]
    fn places_that_come_for_a_line_he_has_left_or_changed_change_nothing() {
        // The line reads otherwise by the time they come.
        let mut modes = asked();
        pressed(&mut modes, &typed("cor"));
        modes.places_found("co", false, found(&["~/src/core"]));
        assert_eq!(line(&modes), "cor");
        assert_eq!(noted(&modes), ASKS);
        // One is written already, which a second answer leaves.
        modes.places_found("cor", false, found(&["~/src/core", "~/src/coral"]));
        modes.places_found("~/src/core", false, found(&["//system"]));
        assert_eq!(line(&modes), "~/src/core");
        assert_eq!(noted(&modes), ["1 of 2", FOR]);
        // He left the ask: the line is gone, and stays gone.
        pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
        modes.places_found("", false, found(&["~/src/core"]));
        assert_eq!(modes.mode, Mode::Normal);
        assert_eq!(noted(&modes), LEFT);
        // A command's line of the same letters is no place's.
        pressed(&mut modes, &typed(":co"));
        let menu = noted(&modes).join(" ");
        modes.places_found("co", false, found(&["~/src/core"]));
        assert_eq!(line(&modes), "co");
        assert_eq!(noted(&modes).join(" "), menu);
    }

    #[test]
    fn no_place_found_and_places_unread_are_said_and_the_line_stays() {
        let mut modes = asked();
        pressed(&mut modes, &typed(" zz"));
        modes.places_found(" zz", false, found(&[]));
        assert_eq!(line(&modes), " zz");
        assert_eq!(noted(&modes), ["no place matches zz", FOR, "Esc leaves it"]);
        // The next key typed says what's asked again.
        pressed(&mut modes, &[key(KeyCode::Char('u'), CONTROL)]);
        assert_eq!(noted(&modes), ASKS);
        modes.places_found("", false, found(&[]));
        let none = ["the node lists no places", FOR, "Esc leaves it"];
        assert_eq!(noted(&modes), none);
        modes.places_found(
            "",
            false,
            Err("mycelium didn't run: no such file".to_owned()),
        );
        let unread = [
            "no places to offer",
            "mycelium didn't run: no such file",
            "Esc leaves it",
        ];
        assert_eq!(noted(&modes), unread);
        assert_eq!(line(&modes), "");
        assert!(modes.places(), "the ask stands");
    }

    #[test]
    fn leaving_the_ask_starts_nothing_and_says_the_work_is_kept() {
        let ways: [(&str, Vec<Event>); 6] = [
            ("Escape", vec![key(KeyCode::Esc, NONE)]),
            ("Ctrl+C", vec![key(KeyCode::Char('c'), CONTROL)]),
            ("Backspace on nothing", vec![key(KeyCode::Backspace, NONE)]),
            ("Ctrl+H on nothing", vec![key(KeyCode::Char('h'), CONTROL)]),
            ("Return on nothing", vec![enter()]),
            ("Return on spaces", vec![letter(' '), letter(' '), enter()]),
        ];
        for (way, keys) in ways {
            let mut modes = asked();
            assert_eq!(pressed(&mut modes, &keys), [], "{way} started work");
            assert_eq!(modes.mode, Mode::Normal, "after {way}");
            assert!(!modes.places(), "{way} left the ask standing");
            assert_eq!(noted(&modes), LEFT, "after {way}");
            // The work is the newest line he ran, as he typed it.
            pressed(&mut modes, &[letter(':'), key(KeyCode::Up, NONE)]);
            let kept = Mode::Command(format!("Sprout {WORK}"));
            assert_eq!(modes.mode, kept, "after {way}");
            // And that line is a command's again, not a place's.
            assert!(!modes.places(), "{way} left a place asked for");
        }
    }

    #[test]
    fn a_place_left_half_typed_starts_nothing_later() {
        let mut modes = asked();
        let mut keys = typed("src/reef");
        keys.push(key(KeyCode::Esc, NONE));
        assert_eq!(did(&mut modes, &keys), []);
        // The next line run is a command, and names no command.
        let mut keys = typed(":src/reef");
        keys.push(enter());
        assert_eq!(pressed(&mut modes, &keys), []);
        let unknown = "E492: Not an editor command: src/reef";
        assert_eq!(noted(&modes), [unknown], "a place run as a command");
    }

    #[test]
    fn a_place_is_mended_where_the_caret_stands_and_started_in_whole() {
        let mut modes = asked();
        assert_eq!(modes.caret(), 0, "an ask opens with nothing typed");
        let mut keys = typed("scr/reef");
        // The second and third letters are the wrong way round.
        keys.extend([key(KeyCode::Home, NONE), key(KeyCode::Right, NONE)]);
        keys.extend([key(KeyCode::Delete, NONE), key(KeyCode::Right, NONE)]);
        keys.extend(typed("c"));
        pressed(&mut modes, &keys);
        assert_eq!(modes.mode, Mode::Command("src/reef".to_owned()));
        assert_eq!(modes.caret(), 3);
        // At its start a key that erases takes nothing, and the ask
        // stands: only a place with nothing typed is left by it.
        let erases = [key(KeyCode::Home, NONE), key(KeyCode::Backspace, NONE)];
        assert_eq!(pressed(&mut modes, &erases), []);
        assert!(modes.places(), "Backspace at the start left the ask");
        let (words, place) = (WORK.to_owned(), Some("src/reef".to_owned()));
        assert_eq!(
            pressed(&mut modes, &[enter()]),
            [Does::Sprout { words, place }]
        );
        // An ask opens with the caret at its end, wherever it stood
        // in the command that asked.
        let mut modes = normal();
        let mut keys = typed(&format!(":Sprout {WORK}"));
        keys.extend([key(KeyCode::Home, NONE), enter()]);
        pressed(&mut modes, &keys);
        assert!(modes.asks_where(WORK), "Normal at rest is asked");
        pressed(&mut modes, &typed("co"));
        assert_eq!((line(&modes), modes.caret()), ("co", 2));
        // Tab finishes the place's end, and the caret is after it.
        let tab = [key(KeyCode::Left, NONE), key(KeyCode::Tab, NONE)];
        assert_eq!(pressed(&mut modes, &tab).len(), 1, "Tab asked for places");
        modes.places_found("co", false, found(&["~/src/core"]));
        assert_eq!((line(&modes), modes.caret()), ("~/src/core", 10));
    }

    #[test]
    fn nothing_is_asked_while_the_keys_are_at_something_else() {
        // At rest in the cell, the keys are the cell's.
        let mut modes = Modes::default();
        assert!(!modes.asks_where(WORK), "asked over the cell's keys");
        assert_eq!(modes.mode, Mode::Cell);
        // A command half typed is his.
        let mut modes = normal();
        pressed(&mut modes, &typed(":ls"));
        assert!(!modes.asks_where(WORK), "asked over a command");
        assert_eq!(modes.mode, Mode::Command("ls".to_owned()));
        assert!(!modes.places(), "a command took the ask's prompt");
        // So is a selection, and the leader waiting for its verb.
        let mut modes = normal();
        pressed(&mut modes, &[letter('v')]);
        assert!(!modes.asks_where(WORK), "asked over a selection");
        let mut modes = normal();
        pressed(&mut modes, &[letter(' ')]);
        assert!(!modes.asks_where(WORK), "asked over the leader");
        assert_eq!(modes.mode, Mode::Normal);
    }

    #[test]
    fn a_paste_into_the_ask_is_the_place_and_the_ask_stays() {
        let mut modes = asked();
        let does = pressed(&mut modes, &[Event::Paste("~/src/reef\n".to_owned())]);
        assert_eq!(does, []);
        assert_eq!(modes.mode, Mode::Command("~/src/reef".to_owned()));
        assert_eq!(noted(&modes), ASKS);
    }
}
