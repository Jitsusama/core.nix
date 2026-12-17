//! The account's theme as the window draws by it: each role's colour and
//! each mark, read once from `~/.config/jitsusama/theme.json` through the
//! terminal kit, so the portal names roles and never a colour of its own.
//! Where no theme reads, the roles fall to the colours terminals agree on
//! by name and the marks to the kit's own, as every command's do.

use std::collections::HashMap;

use crossterm::style::Color;
use serde_json::Value;
use terminal_kit::ink::{Colours, Pen};

/// The colours terminals agree on by name, for a terminal with no theme
/// to read: the kit's own choice for each role (ink.rs `AGREED`).
const AGREED: [(&str, Color); 6] = [
    ("muted", Color::DarkGrey),
    ("rule", Color::DarkGrey),
    ("alert", Color::DarkRed),
    ("success", Color::DarkGreen),
    ("warning", Color::DarkYellow),
    ("accent", Color::DarkCyan),
];

#[derive(Clone, Debug)]
pub struct Theme {
    roles: HashMap<String, Color>,
    marks: HashMap<String, String>,
}

/// The marks the portal draws, each by what it means in the theme.
const MARKS: [&str; 11] = [
    "cursor",
    "separator",
    "more",
    "caution",
    "waitsOnJoel",
    "on",
    "look",
    "running",
    "pending",
    "stopped",
    "portal",
];

impl Theme {
    /// The theme a window draws by: the account's where it reads and the
    /// stream takes every colour, the agreed colours where it takes ink
    /// with no theme or takes only the sixteen, since a terminal that
    /// was never said to take 24-bit colour is sent none, as the kit
    /// sends it none; and no colour at all where it takes none
    /// (`NO_COLOR`).
    pub fn read(theme: Option<&Value>, pen: &Pen) -> Self {
        let marks = MARKS
            .iter()
            .map(|name| ((*name).to_owned(), pen.mark(name).to_owned()))
            .filter(|(_, mark)| !mark.is_empty())
            .collect();
        let themed = theme
            .and_then(|theme| theme["colours"].as_object())
            .filter(|_| pen.ink().colours == Colours::Truecolour);
        let roles = if !pen.inks() {
            HashMap::new()
        } else if let Some(colours) = themed {
            colours
                .iter()
                .filter_map(|(role, hex)| Some((role.clone(), pigment(hex.as_str()?)?)))
                .collect()
        } else {
            AGREED
                .iter()
                .map(|(role, colour)| ((*role).to_owned(), *colour))
                .collect()
        };
        Self { roles, marks }
    }

    /// A role's colour, or the terminal's own where the theme names none.
    pub fn ink(&self, role: &str) -> Color {
        self.roles.get(role).copied().unwrap_or(Color::Reset)
    }

    /// The first of some marks this terminal draws, by what each means;
    /// nothing where it draws none of them.
    pub fn mark(&self, names: &[&str]) -> &str {
        names
            .iter()
            .find_map(|name| self.marks.get(*name))
            .map_or("", String::as_str)
    }

    /// A theme of a few roles and marks, for a test.
    #[cfg(test)]
    pub fn of(roles: &[(&str, Color)], marks: &[(&str, &str)]) -> Self {
        Self {
            roles: roles
                .iter()
                .map(|(role, colour)| ((*role).to_owned(), *colour))
                .collect(),
            marks: marks
                .iter()
                .map(|(name, mark)| ((*name).to_owned(), (*mark).to_owned()))
                .collect(),
        }
    }
}

/// A colour written as `#rrggbb`.
fn pigment(hex: &str) -> Option<Color> {
    let hex = hex.strip_prefix('#')?;
    let channel = |at: usize| u8::from_str_radix(hex.get(at..at + 2)?, 16).ok();
    Some(Color::Rgb {
        r: channel(0)?,
        g: channel(2)?,
        b: channel(4)?,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};
    use terminal_kit::ink::Ink;

    use super::*;

    /// A theme as the theme module writes one: the file the terminal
    /// kit's own tests read, so no colour is spelled here.
    fn written() -> Value {
        serde_json::from_str(include_str!("../../terminal-kit/tests/osaka-jade.json"))
            .expect("the theme parses")
    }

    #[test]
    fn a_role_is_the_colour_the_theme_gives_it() {
        let mut theme = written();
        theme["colours"]["warning"] = json!("nonsense");
        let every = Ink {
            colours: Colours::Truecolour,
            console: false,
        };
        let read = Theme::read(Some(&theme), &Pen::new(every, Some(&theme)));
        assert_eq!(
            read.ink("alert"),
            Color::Rgb {
                r: 255,
                g: 111,
                b: 95
            }
        );
        assert_eq!(
            read.ink("warning"),
            Color::Reset,
            "a colour that can't be read"
        );
    }

    #[test]
    fn a_terminal_never_said_to_take_every_colour_is_sent_the_agreed_ones() {
        let theme = written();
        let read = Theme::read(Some(&theme), &Pen::new(Ink::sixteen(), Some(&theme)));
        assert_eq!(read.ink("alert"), Color::DarkRed);
        assert_eq!(
            read.ink("sunken"),
            Color::Reset,
            "a ground only 24-bit colour draws was sent"
        );
    }

    #[test]
    fn with_no_theme_a_role_is_the_colour_terminals_agree_on() {
        let read = Theme::read(None, &Pen::new(Ink::sixteen(), None));
        assert_eq!(read.ink("alert"), Color::DarkRed);
        assert_eq!(read.ink("text"), Color::Reset, "text is the terminal's own");
    }

    #[test]
    fn a_stream_that_takes_no_ink_is_given_none() {
        let theme = written();
        let read = Theme::read(Some(&theme), &Pen::plain());
        assert_eq!(read.ink("alert"), Color::Reset);
    }

    #[test]
    fn a_looks_mark_is_the_one_the_theme_gives_it() {
        let mut theme = written();
        theme["marks"] = json!({"look": {"glyph": "\u{f06d0}", "console": "L"}});
        let read = Theme::read(Some(&theme), &Pen::new(Ink::sixteen(), Some(&theme)));
        assert_eq!(read.mark(&["look"]), "\u{f06d0}", "the looks' mark");
    }

    #[test]
    fn a_mark_the_theme_lacks_falls_to_the_next_that_means_it() {
        let read = Theme::read(None, &Pen::plain());
        assert_eq!(read.mark(&["waitsOnJoel", "on"]), "\u{25cf}");
        assert_eq!(read.mark(&["waitsOnJoel"]), "");
    }
}
