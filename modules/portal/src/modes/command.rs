//! The command line, as Vim's: `:` in normal or over the finder's list
//! opens it, a name is typed and Return runs what's named. A command
//! Vim has keeps Vim's name, short form and meaning, and is named by
//! anything from its short form to its whole name, as `:q` and `:quit`
//! are one command there and `:qx` is none. The cells are to the
//! portal what buffers are to his editor, so the commands that list
//! his buffers and go from one to another list the cells and go from
//! one to another here.

use std::time::Instant;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{Does, Mode, Modes, Pressed, Seek, Step, parts, word_back};

/// What a command does once it's run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Runs {
    /// Closes the window, or the finder whose list it's named over.
    Closes,
    /// Puts out what a search lit.
    Unlights,
    /// Lists the cells, as `:ls` lists his buffers: the finder's list,
    /// the keys its own.
    Lists,
    /// Opens the cell named after it, as `:b` goes to a buffer.
    Opens,
    /// Opens the next cell by name, or the one before, as `:bn` and
    /// `:bp` go round his buffers.
    Steps { back: bool },
}

/// A command the line knows.
struct Known {
    whole: &'static str,
    /// The fewest letters that name it: Vim's own short form, written
    /// here and never worked out, so a command added changes what no
    /// other's letters mean.
    short: &'static str,
    /// What the menu says it does.
    says: &'static str,
    runs: Runs,
}

impl Known {
    /// Whether a name is this command's: its short form, its whole
    /// name, or anything between the two.
    fn named_by(&self, name: &str) -> bool {
        self.whole.starts_with(name) && name.starts_with(self.short)
    }

    /// The name the menu lists it by under what's typed: the short
    /// form while that could still be meant, and the whole name once
    /// more than the short form is typed.
    fn listed_as(&self, typed: &str) -> &'static str {
        if self.short.starts_with(typed) {
            self.short
        } else {
            self.whole
        }
    }
}

const fn known(whole: &'static str, short: &'static str, says: &'static str, runs: Runs) -> Known {
    Known {
        whole,
        short,
        says,
        runs,
    }
}

/// The commands the command line knows, in the order its menu lists
/// them. Two that do one thing are Vim's two names for it, and the
/// menu lists the first alone.
const COMMANDS: [Known; 9] = [
    known("quit", "q", "closes", Runs::Closes),
    known("nohlsearch", "noh", "unlights", Runs::Unlights),
    known("ls", "ls", "lists", Runs::Lists),
    known("buffer", "b", "opens", Runs::Opens),
    known("bnext", "bn", "next", Runs::Steps { back: false }),
    known("bprevious", "bp", "before", Runs::Steps { back: true }),
    known("bNext", "bN", "before", Runs::Steps { back: true }),
    known("buffers", "buffers", "lists", Runs::Lists),
    known("files", "files", "lists", Runs::Lists),
];

/// A line in its two parts: the command's name, which is its letters,
/// and whatever follows them.
fn split(line: &str) -> (&str, &str) {
    let named = line
        .find(|letter: char| !letter.is_ascii_alphabetic())
        .unwrap_or(line.len());
    line.split_at(named)
}

impl Modes {
    /// Opens the command line, over the finder's list where what's
    /// typed there is given.
    pub(super) fn commands(&mut self, over: Option<String>) {
        self.note = Some(menu("", over.is_some()));
        self.over = over;
        self.mode = Mode::Command(String::new());
    }

    pub(super) fn command(&mut self, key: &KeyEvent, now: Instant) -> Vec<Does> {
        let Mode::Command(typed) = &mut self.mode else {
            return vec![];
        };
        let control = key.modifiers == KeyModifiers::CONTROL;
        // A letter is typed held with nothing but Shift, as the finder
        // types one: held with more it's a key the line doesn't list.
        let typing = key.modifiers.difference(KeyModifiers::SHIFT).is_empty();
        match key.code {
            KeyCode::Esc => self.mode = self.ended(),
            KeyCode::Char('c') if control => self.mode = self.ended(),
            KeyCode::Char('u') if control => typed.clear(),
            KeyCode::Char('w') if control => word_back(typed),
            code if code == KeyCode::Backspace || (control && code == KeyCode::Char('h')) => {
                // Backspace on an empty line gives normal, as Vim's does.
                if typed.pop().is_none() {
                    self.mode = self.ended();
                }
            }
            KeyCode::Enter => {
                let line = std::mem::take(typed);
                return self.commanded(line.trim(), now);
            }
            KeyCode::Char(letter) if typing => typed.push(letter),
            _ => {}
        }
        self.note = match &self.mode {
            Mode::Command(typed) => Some(menu(typed, self.over.is_some())),
            _ => None,
        };
        vec![]
    }

    /// Runs the line at Return. Over the finder's list the command
    /// that closes takes the finder away and leaves the window, as
    /// `:q` in his editor closes the float his cursor is in, and one
    /// that goes to a cell takes the finder away and goes; any other
    /// leaves him in the list.
    fn commanded(&mut self, line: &str, now: Instant) -> Vec<Does> {
        let (name, rest) = split(line);
        // A `!` after the name forces nothing here, where nothing is
        // lost by any command, and is taken as Vim takes it.
        let after = rest.strip_prefix('!').unwrap_or(rest).trim();
        let runs = COMMANDS
            .iter()
            .find(|known| known.named_by(name))
            .map(|known| known.runs);
        let under = self.over.take();
        let over = under.is_some();
        self.mode = under.map_or(Mode::Normal, Mode::Listed);
        self.note = None;
        // Held, it would wipe what's said next and give the cell the
        // keys, or open the cell chosen in the list.
        self.asked = Some((KeyCode::Enter, now, Pressed::Once));
        match runs {
            _ if line.is_empty() => vec![],
            None => {
                let unknown = format!("no command {line}");
                self.note = Some(parts(&[&unknown, ":q closes"]));
                vec![]
            }
            // As `:b` alone stays on the buffer he's in.
            Some(Runs::Opens) if after.is_empty() => vec![],
            Some(Runs::Opens) => {
                self.mode = Mode::Normal;
                // `#` is the buffer he was in before this one.
                vec![if after == "#" {
                    Does::Back
                } else {
                    Does::Named(after.to_owned())
                }]
            }
            Some(_) if !after.is_empty() => {
                // Vim's own words for it, E488.
                self.note = Some(vec![format!("trailing characters: {after}")]);
                vec![]
            }
            Some(Runs::Closes) => {
                self.mode = Mode::Normal;
                if over { vec![] } else { vec![Does::Leave] }
            }
            Some(Runs::Unlights) => vec![Does::Seek(Seek::Unlights)],
            // Over the list already, the list is where he's left.
            Some(Runs::Lists) if over => vec![],
            Some(Runs::Lists) => {
                self.mode = Mode::Listed(String::new());
                vec![Does::Choose(Step::Shown)]
            }
            Some(Runs::Steps { back }) => {
                self.mode = Mode::Normal;
                vec![Does::Along { back }]
            }
        }
    }
}

/// The commands that could finish what's typed, each by what it does:
/// the command line's menu, said at the line's right. Each thing the
/// line can do is listed once, by the shortest name that could still
/// be meant. Once something follows a name, the menu is the command
/// that name is. Over the finder's list the one that closes says it
/// closes the finder, since the same words in normal close the window.
fn menu(typed: &str, over: bool) -> Vec<String> {
    let (name, rest) = split(typed.trim_start());
    let mut listed: Vec<Runs> = Vec::new();
    let mut offered = Vec::new();
    for known in &COMMANDS {
        let could = if rest.is_empty() {
            known.whole.starts_with(name)
        } else {
            known.named_by(name)
        };
        if could && !listed.contains(&known.runs) {
            listed.push(known.runs);
            let the_finder = if over && known.runs == Runs::Closes {
                " the finder"
            } else {
                ""
            };
            offered.push(format!(
                "{} {}{the_finder}",
                known.listed_as(name),
                known.says
            ));
        }
    }
    if offered.is_empty() {
        return parts(&["no command starts so"]);
    }
    offered
}

#[cfg(test)]
mod tests {
    use super::super::tests::{letter, normal, noted};
    use super::*;
    use crate::pressed::{NONE, key, pressed};

    /// Types a line on the command line and runs it.
    fn ran(modes: &mut Modes, line: &str) -> Vec<Does> {
        let keys: Vec<_> = format!(":{line}")
            .chars()
            .map(letter)
            .chain([key(KeyCode::Enter, NONE)])
            .collect();
        pressed(modes, &keys)
    }

    /// The finder's list, the keys its own.
    fn listing() -> Modes {
        let mut modes = normal();
        pressed(
            &mut modes,
            &[letter(' '), letter('f'), key(KeyCode::Esc, NONE)],
        );
        assert_eq!(modes.mode, Mode::Listed(String::new()));
        modes
    }

    #[test]
    fn a_command_is_named_by_anything_from_its_short_form_to_its_whole_name() {
        for known in &COMMANDS {
            for letters in 1..=known.whole.len() {
                let name = &known.whole[..letters];
                let named: Vec<&str> = COMMANDS
                    .iter()
                    .filter(|known| known.named_by(name))
                    .map(|known| known.whole)
                    .collect();
                if letters < known.short.len() {
                    assert!(
                        !named.contains(&known.whole),
                        "{name} is short of {}, and names {}",
                        known.short,
                        known.whole
                    );
                } else {
                    assert_eq!(named, [known.whole], "what {name} names");
                }
            }
        }
    }

    #[test]
    fn vim_s_short_forms_run_what_the_whole_names_do() {
        let both = |short: &str, whole: &str, does: &[Does]| {
            for line in [short, whole] {
                assert_eq!(ran(&mut normal(), line), does, "what :{line} does");
            }
        };
        both("q", "quit", &[Does::Leave]);
        both("noh", "nohlsearch", &[Does::Seek(Seek::Unlights)]);
        both("bn", "bnext", &[Does::Along { back: false }]);
        both("bp", "bprevious", &[Does::Along { back: true }]);
        both("bN", "bNext", &[Does::Along { back: true }]);
        both("ls", "buffers", &[Does::Choose(Step::Shown)]);
        both("b gate", "buffer gate", &[Does::Named("gate".to_owned())]);
        // A letter more than a name, or fewer than its short form, is
        // no command, as in Vim.
        for line in ["qx", "no", "l", "bnx", "LS"] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), [], "what :{line} does");
            let unknown = format!("no command {line}");
            assert_eq!(noted(&modes), [unknown.as_str(), ":q closes"]);
        }
    }

    #[test]
    fn ls_gives_the_keys_to_the_list_of_cells_resting_on_the_one_shown() {
        let mut modes = normal();
        assert_eq!(ran(&mut modes, "ls"), [Does::Choose(Step::Shown)]);
        assert_eq!(modes.mode, Mode::Listed(String::new()));
        assert_eq!(modes.note, None);
        // Over the list already, the list is where it leaves him, with
        // what was typed there and the choice where it was.
        let mut modes = normal();
        pressed(&mut modes, &[letter(' '), letter('f'), letter('g')]);
        pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
        assert_eq!(ran(&mut modes, "ls"), []);
        assert_eq!(modes.mode, Mode::Listed("g".to_owned()));
    }

    #[test]
    fn b_goes_to_the_cell_named_after_it_and_to_the_one_before_by_its_sign() {
        let mut modes = normal();
        let named = Does::Named("the gate, on a room".to_owned());
        assert_eq!(ran(&mut modes, "b  the gate, on a room "), [named]);
        assert_eq!(modes.mode, Mode::Normal);
        // Vim's name for the buffer he was in before, with a space or
        // without one.
        assert_eq!(ran(&mut modes, "b#"), [Does::Back]);
        assert_eq!(ran(&mut modes, "b #"), [Does::Back]);
        assert_eq!(
            ran(&mut modes, "b! GATE01"),
            [Does::Named("GATE01".to_owned())]
        );
        // Alone it stays where he is, as Vim's does.
        assert_eq!(ran(&mut modes, "b"), []);
        assert_eq!(modes.mode, Mode::Normal);
        assert_eq!(modes.note, None);
    }

    #[test]
    fn a_command_that_goes_to_a_cell_takes_the_finder_away_and_goes() {
        for (line, does) in [
            ("bn", Does::Along { back: false }),
            ("bp", Does::Along { back: true }),
            ("b gate", Does::Named("gate".to_owned())),
            ("b#", Does::Back),
        ] {
            let mut modes = listing();
            assert_eq!(ran(&mut modes, line), [does], "what :{line} does");
            assert_eq!(modes.mode, Mode::Normal, "where :{line} leaves him");
            assert_eq!(modes.under(), None);
        }
        // One that goes nowhere leaves him in the list.
        for line in ["b", "noh", "nope", "q now"] {
            let mut modes = listing();
            ran(&mut modes, line);
            assert_eq!(
                modes.mode,
                Mode::Listed(String::new()),
                "where :{line} leaves him"
            );
        }
    }

    #[test]
    fn a_command_that_takes_nothing_says_what_followed_it_and_does_nothing() {
        for line in ["q now", "ls all", "bn 2", "noh x", "q!!"] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), [], "what :{line} does");
            let (_, rest) = line.split_at(line.find([' ', '!']).expect("something follows"));
            let after = rest.strip_prefix('!').unwrap_or(rest).trim();
            assert_eq!(noted(&modes), [format!("trailing characters: {after}")]);
        }
        // Vim's `!` alone forces what needs no forcing.
        assert_eq!(ran(&mut normal(), "q!"), [Does::Leave]);
    }

    #[test]
    fn the_command_line_lists_what_could_finish_what_s_typed() {
        let mut modes = normal();
        pressed(&mut modes, &[letter(':')]);
        assert_eq!(
            noted(&modes),
            [
                "q closes",
                "noh unlights",
                "ls lists",
                "b opens",
                "bn next",
                "bp before"
            ]
        );
        pressed(&mut modes, &[letter('q'), letter('u')]);
        assert_eq!(modes.mode, Mode::Command("qu".to_owned()));
        assert_eq!(noted(&modes), ["quit closes"]);
        pressed(&mut modes, &[letter('x')]);
        assert_eq!(noted(&modes), ["no command starts so"]);
        // Each thing is listed once, by the shortest name that could
        // still be meant.
        let mut modes = normal();
        pressed(&mut modes, &[letter(':'), letter('b')]);
        assert_eq!(
            noted(&modes),
            ["b opens", "bn next", "bp before", "buffers lists"]
        );
        pressed(&mut modes, &[letter('u')]);
        assert_eq!(noted(&modes), ["buffer opens", "buffers lists"]);
        // Once something follows a name, the menu is what that name is.
        let mut modes = normal();
        pressed(&mut modes, &[letter(':'), letter('b'), letter(' ')]);
        assert_eq!(noted(&modes), ["b opens"]);
        pressed(&mut modes, &[letter('g')]);
        assert_eq!(noted(&modes), ["b opens"]);
        let mut modes = normal();
        pressed(&mut modes, &[letter(':'), letter('z'), letter(' ')]);
        assert_eq!(noted(&modes), ["no command starts so"]);
    }

    #[test]
    fn the_command_line_is_left_by_escape_and_by_erasing_past_its_start() {
        let mut modes = normal();
        pressed(
            &mut modes,
            &[letter(':'), letter('q'), key(KeyCode::Esc, NONE)],
        );
        assert_eq!(modes.mode, Mode::Normal);
        assert_eq!(modes.note, None);
        pressed(
            &mut modes,
            &[
                letter(':'),
                letter('q'),
                key(KeyCode::Backspace, NONE),
                key(KeyCode::Backspace, NONE),
            ],
        );
        assert_eq!(modes.mode, Mode::Normal);
    }

    #[test]
    fn a_command_nobody_knows_is_said_and_does_nothing() {
        let mut modes = normal();
        assert_eq!(ran(&mut modes, "w"), []);
        assert_eq!(noted(&modes), ["no command w", ":q closes"]);
    }
}
