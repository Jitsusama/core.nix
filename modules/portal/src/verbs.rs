//! The leader's verbs: a float over the cell that names each key the
//! leader takes, once the leader has waited as long as his editor's
//! list of keys does (docs/design.md, Vi's Keys; the key language says
//! how long, which `language` reads). It is laid as that list is, and as the
//! finder is: in the window's middle, on the floats' shade with a step
//! of it round its words, never a line round it and nothing dimmed
//! behind it, each key in the accent with its verb beside it and what
//! the verb does after that. A window too narrow for what each does
//! names the keys and verbs alone, and one too small for those says
//! them on the portal's line. The verbs are the ones the portal's keys
//! list (`chords`), as the launcher lists them, so none is said here.
//!
//! The leader's `i` waits for a key of its own (modes/led.rs), and
//! once it has waited as long its keys are named the same way, in
//! the leader's place: his editor's list goes on to a group's keys
//! when the group's key is pressed.

use std::sync::OnceLock;

use terminal_kit::layout::width;

use crate::chords::{KEYS, listed, said};
use crate::finder::{AROUND, Inks, STEP};
use crate::frame::{Float, Frame};
use crate::line;
use crate::theme::Theme;

/// The squares of shade between a key and its verb, and between a verb
/// and what it does.
const GAP: u16 = 2;

/// A key taken after the leader, or after its `i`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verb {
    /// The letter pressed.
    pub key: char,
    /// The verb it's named by.
    pub verb: String,
    /// What the float says the verb does.
    pub says: String,
}

/// What waits for a verb's letter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lead {
    /// The leader.
    Leader,
    /// The leader's `i`.
    Inside,
}

impl Lead {
    /// The lead as the key map spells it before a verb's letter.
    fn spelt(self) -> &'static str {
        match self {
            Self::Leader => "Space ",
            Self::Inside => "Space i ",
        }
    }
}

/// The keys a lead takes, in the file's order. A verb whose chord
/// is neither lead and one letter, or that doesn't say what it does,
/// is a fault of the build, which the tests find before it ships.
fn read(keys: &str, after: Lead) -> Vec<Verb> {
    listed(keys)
        .iter()
        .filter_map(|row| {
            let verb = said(row, "verb")?;
            let chord = said(row, "chord").unwrap_or_default();
            let letter = |lead: Lead| {
                let mut led = chord.strip_prefix(lead.spelt())?.chars();
                led.next().filter(|_| led.next().is_none())
            };
            assert!(
                letter(Lead::Leader)
                    .or_else(|| letter(Lead::Inside))
                    .is_some(),
                "the verb {verb} isn't the leader and a letter, or its i and one: {chord}"
            );
            let says = said(row, "says")
                .unwrap_or_else(|| panic!("the verb {verb} doesn't say what it does"));
            Some(Verb {
                key: letter(after)?,
                verb: verb.to_owned(),
                says: says.to_owned(),
            })
        })
        .collect()
}

/// The keys taken after a lead, each with its verb and what the
/// float says the verb does, in the order the float lists them.
pub fn after(lead: Lead) -> &'static [Verb] {
    static LED: OnceLock<Vec<Verb>> = OnceLock::new();
    static INSIDE: OnceLock<Vec<Verb>> = OnceLock::new();
    let read_once = match lead {
        Lead::Leader => &LED,
        Lead::Inside => &INSIDE,
    };
    read_once.get_or_init(|| read(KEYS, lead))
}

/// Some verbs as the portal's line says them: each key and its verb.
pub fn on_a_line(verbs: &[Verb]) -> Vec<String> {
    verbs
        .iter()
        .map(|Verb { key, verb, .. }| format!("{key} {verb}"))
        .collect()
}

/// Names the verbs that have waited to be named, where any have: in
/// a float over the cell's `rows` rows, or where the window has no
/// room for one in what this gives the line to say. There they're
/// one part, said whole or not at all as no other note is: half of
/// them would name a verb as though it were the only one.
pub fn named(
    frame: &mut Frame,
    rows: u16,
    theme: &Theme,
    waited: Option<&[Verb]>,
) -> Option<[String; 1]> {
    let unfloated = waited.filter(|verbs| !draw(frame, rows, theme, verbs))?;
    Some([on_a_line(unfloated).join(&line::separator(theme))])
}

/// Where the verbs' float lies, and how its words are laid in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Laid {
    float: Float,
    /// The squares the widest verb takes.
    verb: u16,
    /// Whether there's room to say what each verb does.
    does: bool,
}

/// The squares the widest of some words takes.
fn widest<'a>(words: impl Iterator<Item = &'a str>) -> u16 {
    let widest = words.map(width).max().unwrap_or(0);
    u16::try_from(widest).unwrap_or(u16::MAX)
}

/// Lays the float in a window of `columns` whose cell has `rows`: as
/// wide as its words and as tall as its verbs, in the middle, with the
/// cell showing on every side. A narrow window gives up what each verb
/// does, and none is laid where the keys and verbs alone wouldn't fit.
fn laid(columns: u16, rows: u16, verbs: &[Verb]) -> Option<Laid> {
    let room = (
        columns.checked_sub(2 * (AROUND.0 + STEP.0))?,
        rows.checked_sub(2 * (AROUND.1 + STEP.1))?,
    );
    let listed = u16::try_from(verbs.len()).unwrap_or(u16::MAX);
    let verb = widest(verbs.iter().map(|verb| verb.verb.as_str()));
    let named = 1 + GAP + verb;
    let whole = named + GAP + widest(verbs.iter().map(|verb| verb.says.as_str()));
    if room.0 < named || room.1 < listed {
        return None;
    }
    let does = room.0 >= whole;
    let across = if does { whole } else { named } + 2 * STEP.0;
    let down = listed + 2 * STEP.1;
    Some(Laid {
        float: Float::centred(columns, rows, across, down),
        verb,
        does,
    })
}

/// Draws the float of some verbs over the cell's `rows` rows of the
/// frame, and says whether it did: it draws nothing where the window
/// has no room.
pub fn draw(frame: &mut Frame, rows: u16, theme: &Theme, verbs: &[Verb]) -> bool {
    let Some(Laid {
        float,
        verb: widest,
        does,
    }) = laid(frame.columns, rows, verbs)
    else {
        return false;
    };
    let inks = Inks::of(theme);
    frame.shade(float, inks.shade);
    let first = float.left + STEP.0;
    let named = first + 1 + GAP;
    let said = named + widest + GAP;
    for (row, Verb { key, verb, says }) in (float.top + STEP.1..).zip(verbs) {
        frame.write(first, row, &key.to_string(), inks.accent, 1);
        frame.write(named, row, verb, inks.text, widest);
        if does {
            let room = float.left + float.across - STEP.0 - said;
            frame.write(said, row, says, inks.muted, room);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use crossterm::style::Color;

    use super::*;
    use crate::frame::Held;

    /// The frame's rows as the leader's float over an empty cell
    /// draws them, and whether it was drawn.
    fn drawn(columns: u16, rows: u16) -> (Vec<String>, bool) {
        drawn_after(Lead::Leader, columns, rows)
    }

    /// The same for the float of what a lead takes.
    fn drawn_after(lead: Lead, columns: u16, rows: u16) -> (Vec<String>, bool) {
        let mut frame = Frame::new(columns, rows + 1);
        let drew = draw(&mut frame, rows, &Theme::of(&[], &[]), after(lead));
        ((0..=rows).map(|row| frame.row_text(row)).collect(), drew)
    }

    #[test]
    fn a_verb_is_read_with_its_letter_and_what_the_float_says_of_it() {
        let keys = "[[key]]\nchord = \"Space x\"\ndoes = \"Try it\"\nverb = \"try\"\nsays = \"it\"\n\
             [[key]]\nchord = \"x\"\ndoes = \"No verb\"\n\
             [[key]]\nchord = \"Space i y\"\ndoes = \"Eye it\"\nverb = \"eye\"\nsays = \"up\"\n";
        let verb = |key, verb: &str, says: &str| Verb {
            key,
            verb: verb.to_owned(),
            says: says.to_owned(),
        };
        assert_eq!(
            read(keys, Lead::Leader),
            [verb('x', "try", "it")],
            "the leader's"
        );
        assert_eq!(
            read(keys, Lead::Inside),
            [verb('y', "eye", "up")],
            "its i's"
        );
    }

    #[test]
    #[should_panic(expected = "the verb try isn't the leader and a letter, or its i and one: g x")]
    fn a_verb_neither_lead_takes_is_a_fault_of_the_build() {
        let keys = "[[key]]\nchord = \"g x\"\ndoes = \"Try it\"\nverb = \"try\"\nsays = \"it\"\n";
        read(keys, Lead::Inside);
    }

    #[test]
    fn the_float_after_the_leader_s_i_names_its_keys_as_the_leader_s_names_its_own() {
        let (rows, drew) = drawn_after(Lead::Inside, 60, 13);
        assert!(drew, "a window of sixty squares had no room");
        let left = " ".repeat(12);
        let listed: Vec<&str> = rows[5..7].iter().map(|row| row.trim_end()).collect();
        let named = [
            format!("{left}n  notes  what the line said before"),
            format!("{left}k  keys   every key here"),
        ];
        assert_eq!(listed, named, "what the float after Space i lists");
        // Nothing else is written, over it or under: the cell shows.
        for (at, row) in rows.iter().enumerate() {
            assert!((5..7).contains(&at) || row.is_empty(), "row {at}: {row:?}");
        }
        let said = ["n notes", "k keys"];
        assert_eq!(
            on_a_line(after(Lead::Inside)),
            said,
            "as the line says them"
        );
    }

    #[test]
    fn verbs_with_no_room_for_a_float_are_given_to_the_line_whole_and_none_where_none_waited() {
        let theme = Theme::of(&[], &[]);
        let mut frame = Frame::new(60, 14);
        let waited = Some(after(Lead::Inside));
        assert_eq!(
            named(&mut frame, 13, &theme, waited),
            None,
            "floated, and said"
        );
        assert_eq!(
            frame.row_text(5).trim(),
            "n  notes  what the line said before"
        );
        let mut frame = Frame::new(60, 14);
        assert_eq!(named(&mut frame, 13, &theme, None), None, "none waited");
        assert_eq!(frame.row_text(5), "", "a float was drawn for none");
        // Three rows of cell haven't the six a float of two takes,
        // with its step of shade and the cell showing round it.
        let mut small = Frame::new(60, 4);
        let said = named(&mut small, 3, &theme, waited).expect("the line says them");
        assert_eq!(said, [format!("n notes{}k keys", line::separator(&theme))]);
        assert_eq!(small.row_text(1), "", "a float was drawn with no room");
    }

    #[test]
    fn the_float_names_each_key_its_verb_and_what_it_does_in_the_window_s_middle() {
        let (rows, drew) = drawn(60, 13);
        assert!(drew, "a window of sixty squares had no room");
        let listed: Vec<&str> = rows[4..9].iter().map(|row| row.trim_end()).collect();
        let left = " ".repeat(11);
        assert_eq!(
            listed,
            [
                format!("{left}b  back   the cell shown before"),
                format!("{left}f  find   any cell, by name"),
                format!("{left}n  next   the next cell that needs you"),
                format!("{left}w  close  leaves the cell running"),
                format!("{left}?  keys   every key here"),
            ]
        );
        // Nothing else is written, over it or under: the cell shows.
        for (at, row) in rows.iter().enumerate() {
            assert!((4..9).contains(&at) || row.is_empty(), "row {at}: {row:?}");
        }
    }

    #[test]
    fn the_float_is_shade_with_a_step_of_it_round_its_words_and_the_cell_round_that() {
        let sunken = Color::AnsiValue(1);
        let accent = Color::AnsiValue(2);
        let theme = Theme::of(&[("sunken", sunken), ("accent", accent)], &[]);
        let mut frame = Frame::new(60, 14);
        assert!(
            draw(&mut frame, 13, &theme, after(Lead::Leader)),
            "it had no room"
        );
        let ground = |column: u16, row: u16| frame.get(column, row).style.ground;
        // Forty-two squares by seven rows of shade, from square nine and
        // row three, and the cell's own ground past each edge.
        for (column, row, shaded) in [
            (9, 3, true),
            (50, 9, true),
            (8, 3, false),
            (51, 9, false),
            (9, 2, false),
            (50, 10, false),
        ] {
            assert_eq!(ground(column, row) == sunken, shaded, "{column}, {row}");
        }
        // The key is in the accent, where the keys go.
        let key = frame.get(11, 4);
        assert_eq!((&key.held, key.style.ink), (&Held::Char('b'), accent));
        assert_ne!(
            frame.get(14, 4).style.ink,
            accent,
            "a verb is in the accent"
        );
    }

    #[test]
    fn a_narrow_window_names_keys_and_verbs_alone_and_a_small_one_draws_nothing() {
        // Thirty squares haven't the forty-six the whole float takes.
        let (rows, drew) = drawn(30, 13);
        assert!(drew, "thirty squares had no room for keys and verbs");
        let left = " ".repeat(11);
        assert_eq!(rows[4], format!("{left}b  back"));
        assert_eq!(rows[7], format!("{left}w  close"));
        // The whole takes thirty-eight, a step of shade and the cell
        // showing at each side, and not a square less.
        let whole = |columns| drawn(columns, 13).0[7].ends_with("leaves the cell running");
        assert!(whole(46), "forty-six squares gave up what each verb does");
        assert!(!whole(45), "forty-five squares said what each verb does");
        // Keys and verbs take eight squares, a step of shade and the
        // cell showing at each side; verbs take five rows the same way.
        for (columns, rows, fits) in [(16, 9, true), (15, 9, false), (16, 8, false)] {
            assert_eq!(drawn(columns, rows).1, fits, "{columns} by {rows}");
        }
    }

    #[test]
    fn the_line_says_each_key_and_its_verb() {
        let said = ["b back", "f find", "n next", "w close", "? keys"];
        assert_eq!(on_a_line(after(Lead::Leader)), said);
    }
}
