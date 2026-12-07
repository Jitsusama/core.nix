//! How a command's words are inked: whether a stream takes ink at all, by
//! `--color`, `NO_COLOR`, `FORCE_COLOR` and whether it's a terminal, in
//! that order; and the theme's roles and marks, read from the account's
//! theme.json at each run, so a theme switch reaches every command without
//! a rebuild (docs/commands.md, Colour and Marks). A role is drawn in
//! 24-bit colour where `COLORTERM` says the terminal draws it, and
//! otherwise as the one of the terminal's sixteen colours holding its
//! pigment or near it, found by its colour as modules/theme/nearest.nix
//! finds it, since a theme may put any pigment in any slot.

use std::borrow::Cow;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use serde_json::Value;

use crate::environment::Environment;
use crate::flags::Colour;
use crate::layout::{drawn, one_line};

/// How a stream is inked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Colours {
    /// Plain words.
    None,
    /// The terminal's sixteen colours.
    Sixteen,
    /// 24-bit colour.
    Truecolour,
}

/// How a stream is inked, and whether its marks are the console's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ink {
    pub colours: Colours,
    /// On the console (`TERM=linux`), whose font draws only the stand-ins.
    pub console: bool,
}

impl Ink {
    /// No ink, and the theme's own marks.
    pub const fn plain() -> Self {
        Self {
            colours: Colours::None,
            console: false,
        }
    }

    /// The sixteen colours and the theme's own marks, for a test.
    pub const fn sixteen() -> Self {
        Self {
            colours: Colours::Sixteen,
            console: false,
        }
    }

    /// How a stream is inked, first match winning: `--color`, then
    /// `NO_COLOR`, then `FORCE_COLOR`, then whether it's a terminal that
    /// isn't `dumb`.
    pub fn decide(terminal: bool, asked: Colour, environment: &Environment) -> Self {
        let term = environment.var("TERM").unwrap_or_default();
        let inked = match asked {
            Colour::Never => false,
            Colour::Always => true,
            Colour::Auto => {
                if environment.var("NO_COLOR").is_some() {
                    false
                } else if environment.var("FORCE_COLOR").is_some() {
                    true
                } else {
                    terminal && term != "dumb"
                }
            }
        };
        let colours = if !inked {
            Colours::None
        } else if matches!(environment.var("COLORTERM"), Some("truecolor" | "24bit")) {
            Colours::Truecolour
        } else {
            Colours::Sixteen
        };
        Self {
            colours,
            console: term == "linux",
        }
    }
}

/// Far enough to tell two hues apart, near enough to hold one the theme
/// nudged from a terminal colour, as nearest.nix holds it.
const NEAR: u32 = 48;

/// The terminal's sixteen colours, as theme.json's `terminal` names them.
const SIXTEEN: [&str; 16] = [
    "black",
    "red",
    "green",
    "yellow",
    "blue",
    "magenta",
    "cyan",
    "white",
    "bright_black",
    "bright_red",
    "bright_green",
    "bright_yellow",
    "bright_blue",
    "bright_magenta",
    "bright_cyan",
    "bright_white",
];

/// The roles a command may name: the theme's words for what a colour is
/// for, never a colour.
pub const ROLES: [&str; 13] = [
    "text", "strong", "muted", "alert", "warning", "success", "accent", "rule", "action",
    "program", "machine", "person", "voice",
];

/// The colours terminals agree on by name, for a terminal with no theme
/// of the account's to read.
const AGREED: [(&str, &str); 6] = [
    ("muted", "90"),
    ("rule", "90"),
    ("alert", "31"),
    ("success", "32"),
    ("warning", "33"),
    ("accent", "36"),
];

/// The marks a command's states wear, and each one's stand-in, for a
/// terminal with no theme to read them from: modules/theme/glyphs.nix's,
/// but for caution, whose own mark only the theme's font holds, so a
/// terminal without the theme draws its stand-in.
const MARKS: [(&str, &str, &str); 13] = [
    ("done", "\u{2713}", "v"),
    ("failed", "\u{2715}", "x"),
    ("running", "\u{2192}", ">"),
    ("active", "\u{25c8}", "@"),
    ("pending", "\u{25c7}", "o"),
    ("queued", "\u{25e6}", "o"),
    ("on", "\u{25cf}", "*"),
    ("stopped", "\u{25a0}", "#"),
    ("cancelled", "\u{2212}", "-"),
    ("caution", "!", "!"),
    ("more", "\u{2026}", "~"),
    ("separator", "\u{b7}", "."),
    ("cursor", "\u{25b8}", ">"),
];

fn channels(hex: &str) -> Option<[u32; 3]> {
    let hex = hex.strip_prefix('#')?;
    let channel = |at: usize| u32::from_str_radix(hex.get(at..at + 2)?, 16).ok();
    Some([channel(0)?, channel(2)?, channel(4)?])
}

fn apart(one: [u32; 3], other: [u32; 3]) -> u32 {
    one.iter()
        .zip(other)
        .map(|(a, b)| a.abs_diff(b).pow(2))
        .sum()
}

/// The SGR colour of the terminal slot nearest a pigment, or none where
/// the nearest is the terminal's own foreground, or none is near.
fn slot(terminal: &Value, colour: [u32; 3]) -> Option<String> {
    let candidates = SIXTEEN
        .iter()
        .map(|name| (Some(*name), terminal[*name].as_str()))
        .chain([(None, terminal["foreground"].as_str())]);
    let (name, distance) = candidates
        .filter_map(|(name, hex)| Some((name, apart(colour, channels(hex?)?))))
        .min_by_key(|(_, distance)| *distance)?;
    let at = SIXTEEN.iter().position(|slot| Some(*slot) == name)?;
    (distance <= NEAR * NEAR).then(|| (if at < 8 { 30 + at } else { 82 + at }).to_string())
}

/// One role's escapes, without their `\e[` and `m`; empty where the role
/// is drawn as the terminal's own text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Escapes {
    truecolour: String,
    sixteen: String,
}

/// A mark and its stand-in.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Mark {
    glyph: String,
    console: String,
}

/// Units written in lower case alone, which capitals would misread:
/// MS is a different unit from ms, and KB/S reads as kilobytes.
const LOWER_UNITS: [&str; 8] = ["ms", "µs", "ns", "s", "b/s", "kb/s", "bit/s", "kbit/s"];

/// A label's words in capitals, but for a unit after its first word,
/// which keeps its case: a word holding a capital (dBm, Mb/s, MHz) is
/// already written as its unit is, as a name from the world keeps its
/// own case, and the few lower-case units are named. The first word is always the label's name, so it always goes
/// up, and a group's heading such as Examples still reads EXAMPLES.
pub(crate) fn capitals(words: &str) -> String {
    words
        .split(' ')
        .enumerate()
        .map(|(at, word)| {
            let a_unit = word.chars().any(char::is_uppercase) || LOWER_UNITS.contains(&word);
            if at > 0 && a_unit {
                word.to_owned()
            } else {
                word.to_uppercase()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Where the account's theme is: `$XDG_CONFIG_HOME/jitsusama/theme.json`,
/// else under `~/.config`.
pub fn theme_file(environment: &Environment) -> Option<PathBuf> {
    let config = environment
        .var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            environment
                .var("HOME")
                .map(|home| PathBuf::from(home).join(".config"))
        })?;
    Some(config.join("jitsusama/theme.json"))
}

/// The account's theme, where there's one to read.
pub fn theme(environment: &Environment) -> Option<Value> {
    let text = fs::read_to_string(theme_file(environment)?).ok()?;
    serde_json::from_str(&text).ok()
}

/// Whether a line said on a stream wears its mark.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lines {
    /// As on a terminal, or wherever ink was asked for.
    Marked,
    /// As into a pipe: the words alone, from the first column.
    Bare,
}

/// What a stream is drawn with: its ink, the theme's roles and marks,
/// and whether a line on it wears its mark.
#[derive(Debug, Clone)]
pub struct Pen {
    ink: Ink,
    roles: HashMap<String, Escapes>,
    marks: HashMap<String, Mark>,
    lines: Lines,
}

impl Pen {
    /// A pen for a stream inked as `ink`, from the theme, or from what
    /// terminals agree on where there's none.
    pub fn new(ink: Ink, theme: Option<&Value>) -> Self {
        let mut marks: HashMap<String, Mark> = MARKS
            .iter()
            .map(|(name, glyph, console)| {
                let mark = Mark {
                    glyph: (*glyph).to_owned(),
                    console: (*console).to_owned(),
                };
                ((*name).to_owned(), mark)
            })
            .collect();
        let Some(theme) = theme else {
            let roles = AGREED
                .iter()
                .map(|(role, code)| {
                    let escapes = Escapes {
                        truecolour: (*code).to_owned(),
                        sixteen: (*code).to_owned(),
                    };
                    ((*role).to_owned(), escapes)
                })
                .collect();
            return Self {
                ink,
                roles,
                marks,
                lines: Lines::Marked,
            };
        };
        let roles = ROLES
            .iter()
            .filter_map(|role| {
                let colour = channels(theme["colours"][*role].as_str()?)?;
                let [red, green, blue] = colour;
                let sixteen = slot(&theme["terminal"], colour).unwrap_or_default();
                let escapes = Escapes {
                    // The text is the terminal's own foreground, drawn as
                    // it is wherever the sixteen hold it.
                    truecolour: if *role == "text" && sixteen.is_empty() {
                        String::new()
                    } else {
                        format!("38;2;{red};{green};{blue}")
                    },
                    sixteen,
                };
                Some(((*role).to_owned(), escapes))
            })
            .collect();
        let text = |mark: &Value, key: &str| mark[key].as_str().map(str::to_owned);
        for (name, mark) in theme["marks"].as_object().into_iter().flatten() {
            if let (Some(glyph), Some(console)) = (text(mark, "glyph"), text(mark, "console")) {
                marks.insert(name.clone(), Mark { glyph, console });
            }
        }
        Self {
            ink,
            roles,
            marks,
            lines: Lines::Marked,
        }
    }

    /// A pen with no ink and the built-in marks, for a test, or for
    /// words that go to no stream. Its lines wear their marks, as a
    /// terminal's do, until `onto` says where it draws.
    pub fn plain() -> Self {
        Self::new(Ink::plain(), None)
    }

    /// This pen for the stream it draws on. A line wears its mark on a
    /// terminal, and wherever ink was asked for, which asks for what a
    /// terminal shows; into a pipe without ink it's the words alone, so
    /// a line read by a program starts with what it says
    /// (docs/commands.md, Lists and A Run).
    #[must_use]
    pub fn onto(mut self, terminal: bool) -> Self {
        self.lines = if terminal || self.inks() {
            Lines::Marked
        } else {
            Lines::Bare
        };
        self
    }

    /// The cells a line's mark and its space take on this stream: none
    /// where a line wears no mark, so what's hung under one starts where
    /// the line does.
    pub fn lead(&self) -> usize {
        match self.lines {
            Lines::Marked => crate::layout::MARK,
            Lines::Bare => 0,
        }
    }

    /// A pen whose roles are SGR codes already worked out from the theme,
    /// `role=code` as theme.nix writes them, for a program built where
    /// no account's theme can be read, as the guide is on the installer.
    /// A role it isn't given draws in the terminal's own colour, as does
    /// one whose code is more than numbers and semicolons, so no code can
    /// carry other control bytes to the terminal.
    pub fn coded<'a>(ink: Ink, roles: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        let mut pen = Self::new(ink, None);
        pen.roles = roles
            .into_iter()
            .filter(|(_, code)| {
                code.bytes()
                    .all(|byte| byte.is_ascii_digit() || byte == b';')
            })
            .map(|(role, code)| {
                let escapes = Escapes {
                    truecolour: code.to_owned(),
                    sixteen: code.to_owned(),
                };
                (role.to_owned(), escapes)
            })
            .collect();
        pen
    }

    /// The ink this pen draws with.
    pub fn ink(&self) -> Ink {
        self.ink
    }

    /// Whether anything it draws is inked.
    pub fn inks(&self) -> bool {
        self.ink.colours != Colours::None
    }

    fn escaped(&self, codes: &[&str], words: &str) -> String {
        let words = drawn(words);
        let codes: Vec<&str> = codes
            .iter()
            .copied()
            .filter(|code| !code.is_empty())
            .collect();
        if words.is_empty() || !self.inks() || codes.is_empty() {
            return words.into_owned();
        }
        format!("\u{1b}[{}m{words}\u{1b}[0m", codes.join(";"))
    }

    fn colour(&self, role: &str) -> &str {
        self.roles
            .get(role)
            .map_or("", |escapes| match self.ink.colours {
                Colours::Truecolour => escapes.truecolour.as_str(),
                _ => escapes.sixteen.as_str(),
            })
    }

    /// Words in a role's colour: text, strong or muted for words, the
    /// rest for marks.
    pub fn role(&self, role: &str, words: &str) -> String {
        self.escaped(&[self.colour(role)], words)
    }

    /// A title: bold, in strong, the only words a command sets bold, and
    /// held to one line, since a title is often a name from outside and a
    /// break in it could draw a line that passes for the page's own.
    pub fn title(&self, words: &str) -> String {
        self.escaped(&["1", self.colour("strong")], &one_line(words))
    }

    /// A label over a group or a column: muted capitals, but for a unit
    /// after its first word, which keeps its case (`capitals` says why).
    pub fn label(&self, words: &str) -> String {
        self.role("muted", &capitals(words))
    }

    /// What the command says of itself: italic, muted.
    pub fn voice(&self, words: &str) -> String {
        self.escaped(&["3", self.colour("muted")], words)
    }

    /// Words drawn faint in a role, as a meter's track is.
    pub fn faint(&self, role: &str, words: &str) -> String {
        self.escaped(&["2", self.colour(role)], words)
    }

    /// A mark by what it means, as this terminal draws it: its stand-in on
    /// the console, and nothing for a mark the theme doesn't hold.
    pub fn mark(&self, name: &str) -> &str {
        self.marks.get(name).map_or("", |mark| {
            if self.ink.console {
                mark.console.as_str()
            } else {
                mark.glyph.as_str()
            }
        })
    }

    /// A line's mark in a role's colour, and the space after it, which
    /// kitty needs to draw a wide mark whole and which starts the text
    /// after it on one column (docs/commands.md, A mark and its space).
    /// Nothing at all where a line on this stream wears no mark.
    pub fn marked(&self, name: &str, role: &str) -> String {
        match self.lines {
            Lines::Marked => self.stamped(name, role),
            Lines::Bare => String::new(),
        }
    }

    /// A mark and its space as `marked` draws them, on any stream: a
    /// failure's, which is what says a line is one, where its words
    /// alone would read as any other line.
    pub(crate) fn stamped(&self, name: &str, role: &str) -> String {
        let mark = self.mark(name);
        if mark.is_empty() {
            return " ".repeat(crate::layout::MARK);
        }
        format!("{} ", self.role(role, mark))
    }

    /// Words that open a URL or a path on a click: a kitty hyperlink
    /// where there's ink, and the words alone where there's none. The
    /// words may be inked by this pen already, and keep its colour, but
    /// nothing else of the terminal's, and are held to one line with the
    /// target, so neither can end the link early. A colour its words
    /// leave open is closed with the link, so none runs on past it, and
    /// a pen without ink draws no colour at all. Its words are to come
    /// from this pen, as `role` draws them: a colour spelled in words
    /// from outside would pass as one of the pen's own.
    pub fn link(&self, target: &str, words: &str) -> String {
        if !self.inks() {
            return one_line(words).into_owned();
        }
        let words = inked_on_one_line(words);
        let close = if words.contains('\u{1b}') && !words.ends_with("\u{1b}[0m") {
            "\u{1b}[0m"
        } else {
            ""
        };
        let target = one_line(target);
        format!("\u{1b}]8;;{target}\u{1b}\\{words}{close}\u{1b}]8;;\u{1b}\\")
    }
}

/// Words held to one line, as `layout::one_line` holds them, but keeping
/// each colour a pen inks them in, `ESC [`, the codes `inked` allows and
/// `m`, which moves nothing and can't end a link.
fn inked_on_one_line(words: &str) -> Cow<'_, str> {
    if !crate::layout::holds_unseen(words) {
        return Cow::Borrowed(words);
    }
    let mut line = String::with_capacity(words.len());
    let mut held = crate::layout::Held::default();
    let mut rest = words;
    while let Some(c) = rest.chars().next() {
        let colour = rest.strip_prefix("\u{1b}[").and_then(|after| {
            let codes = after.len()
                - after
                    .trim_start_matches(|c: char| c.is_ascii_digit() || c == ';')
                    .len();
            (after[codes..].starts_with('m') && inked(&after[..codes])).then_some(2 + codes + 1)
        });
        if let Some(colour) = colour {
            line.push_str(&rest[..colour]);
            rest = &rest[colour..];
            continue;
        }
        let after = &rest[c.len_utf8()..];
        if !held.keeps(c, after) {
            line.push(c);
        } else if matches!(c, '\n' | '\t' | '\u{2028}' | '\u{2029}') {
            line.push(' ');
        }
        rest = after;
    }
    Cow::Owned(line)
}

/// Whether a colour's codes are only those a pen inks with: the reset,
/// bold, faint and italic and their ends, and a foreground colour, of
/// the sixteen, the 256 or as red, green and blue. Anything else, as a
/// blink, a reverse or a conceal that hides what a link says, isn't.
fn inked(codes: &str) -> bool {
    let mut codes = codes.split(';');
    while let Some(code) = codes.next() {
        let kept = match code.parse::<u8>() {
            Ok(0..=3 | 22 | 23 | 30..=37 | 39 | 90..=97) => true,
            Ok(38) => match codes.next() {
                Some("5") => codes.next().is_some_and(|n| n.parse::<u8>().is_ok()),
                Some("2") => (0..3).all(|_| codes.next().is_some_and(|n| n.parse::<u8>().is_ok())),
                _ => false,
            },
            _ => code.is_empty(),
        };
        if !kept {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests;
