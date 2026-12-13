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
//! when the group's key is pressed. That list names a group by its
//! key among the leader's, so the leader's float names its `i`
//! under its verbs, by the words the key map gives that lead.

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

/// Each key after the leader that waits for keys of its own, which
/// the key map lists apart from its keys as a lead, with the name
/// and the words the leader's float gives it. One that isn't the
/// leader and a letter, or leaves either unsaid, is a fault of the
/// build, which the tests find before it ships.
fn leads(keys: &str) -> Vec<Verb> {
    let keys: toml::Table = keys.parse().expect("the portal's keys are TOML");
    let leads = keys.get("lead").and_then(toml::Value::as_array);
    let read = |row: &toml::Value| {
        let field = |named| said(row, named).unwrap_or_else(|| panic!("a lead says no {named}"));
        let chord = field("chord");
        let mut led = chord
            .strip_prefix(Lead::Leader.spelt())
            .unwrap_or_default()
            .chars();
        let (Some(key), None) = (led.next(), led.next()) else {
            panic!("the lead {chord} isn't the leader and a letter");
        };
        Verb {
            key,
            verb: field("verb").to_owned(),
            says: field("says").to_owned(),
        }
    };
    leads.into_iter().flatten().map(read).collect()
}

/// What is named after a lead: the verbs it takes and, after the
/// leader's own, each key of its that leads on to more.
pub fn shown(lead: Lead) -> &'static [Verb] {
    static LED: OnceLock<Vec<Verb>> = OnceLock::new();
    match lead {
        Lead::Leader => LED.get_or_init(|| [after(lead), leads(KEYS).as_slice()].concat()),
        Lead::Inside => after(lead),
    }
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
        let drew = draw(&mut frame, rows, &Theme::of(&[], &[]), shown(lead));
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
    fn a_lead_is_read_with_its_letter_and_named_under_the_leader_s_verbs() {
        let keys = "[[key]]\nchord = \"Space x\"\nverb = \"try\"\nsays = \"it\"\n\
             [[lead]]\nchord = \"Space z\"\nverb = \"zed\"\nsays = \"more\"\n";
        let zed = Verb {
            key: 'z',
            verb: "zed".to_owned(),
            says: "more".to_owned(),
        };
        assert_eq!(leads(keys), [zed], "the lead read");
        assert_eq!(read(keys, Lead::Leader).len(), 1, "a lead read as a verb");
        assert_eq!(
            leads("[[key]]\nchord = \"x\"\n"),
            [],
            "a lead where none is"
        );
        // The key map's own: each is a key the portal waits after,
        // which takes keys of its own, and the leader's float names
        // it under the leader's verbs, where its own names none.
        let led = leads(KEYS);
        assert!(!led.is_empty(), "the key map lists no lead");
        for Verb { key, .. } in &led {
            let spelt = format!("Space {key} ");
            assert_eq!(Lead::Inside.spelt(), spelt, "a lead nothing waits after");
        }
        assert!(!after(Lead::Inside).is_empty(), "a lead that takes no key");
        let both = [after(Lead::Leader), led.as_slice()].concat();
        assert_eq!(shown(Lead::Leader), both, "what the leader's float names");
        assert_eq!(
            shown(Lead::Inside),
            after(Lead::Inside),
            "what its i's names"
        );
    }

    #[test]
    #[should_panic(expected = "the lead i isn't the leader and a letter")]
    fn a_lead_the_leader_doesn_t_take_is_a_fault_of_the_build() {
        leads("[[lead]]\nchord = \"i\"\nverb = \"insides\"\nsays = \"more\"\n");
    }

    #[test]
    #[should_panic(expected = "the lead Space i n isn't the leader and a letter")]
    fn a_lead_of_more_than_a_letter_is_a_fault_of_the_build() {
        leads("[[lead]]\nchord = \"Space i n\"\nverb = \"notes\"\nsays = \"more\"\n");
    }

    #[test]
    #[should_panic(expected = "a lead says no says")]
    fn a_lead_that_doesn_t_say_what_it_leads_to_is_a_fault_of_the_build() {
        leads("[[lead]]\nchord = \"Space i\"\nverb = \"insides\"\n");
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
        let listed: Vec<&str> = rows[3..9].iter().map(|row| row.trim_end()).collect();
        let left = " ".repeat(10);
        assert_eq!(
            listed,
            [
                format!("{left}b  back     the cell shown before"),
                format!("{left}f  find     any cell, by name"),
                format!("{left}n  next     the next cell that needs you"),
                format!("{left}w  close    leaves the cell running"),
                format!("{left}?  keys     every key here"),
                format!("{left}i  insides  notes and keys"),
            ],
            "what the leader's float lists"
        );
        // Nothing else is written, over it or under: the cell shows.
        for (at, row) in rows.iter().enumerate() {
            assert!((3..9).contains(&at) || row.is_empty(), "row {at}: {row:?}");
        }
    }

    #[test]
    fn the_float_is_shade_with_a_step_of_it_round_its_words_and_the_cell_round_that() {
        let sunken = Color::AnsiValue(1);
        let accent = Color::AnsiValue(2);
        let theme = Theme::of(&[("sunken", sunken), ("accent", accent)], &[]);
        let mut frame = Frame::new(60, 14);
        assert!(
            draw(&mut frame, 13, &theme, shown(Lead::Leader)),
            "it had no room"
        );
        let ground = |column: u16, row: u16| frame.get(column, row).style.ground;
        // Forty-four squares by eight rows of shade, from square eight
        // and row two, and the cell's own ground past each edge.
        for (column, row, shaded) in [
            (8, 2, true),
            (51, 9, true),
            (7, 2, false),
            (52, 9, false),
            (8, 1, false),
            (51, 10, false),
        ] {
            assert_eq!(ground(column, row) == sunken, shaded, "{column}, {row}");
        }
        // The key is in the accent, where the keys go.
        let key = frame.get(10, 3);
        let first = (&Held::Char('b'), accent);
        assert_eq!((&key.held, key.style.ink), first, "the first key");
        assert_ne!(
            frame.get(13, 3).style.ink,
            accent,
            "a verb is in the accent"
        );
    }

    #[test]
    fn a_narrow_window_names_keys_and_verbs_alone_and_a_small_one_draws_nothing() {
        // Thirty squares haven't the forty-eight the whole float takes.
        let (rows, drew) = drawn(30, 13);
        assert!(drew, "thirty squares had no room for keys and verbs");
        let left = " ".repeat(10);
        assert_eq!(rows[3], format!("{left}b  back"), "its first row");
        assert_eq!(rows[6], format!("{left}w  close"), "its fourth");
        // The whole takes forty, a step of shade and the cell
        // showing at each side, and not a square less.
        let whole = |columns| drawn(columns, 13).0[6].ends_with("leaves the cell running");
        assert!(whole(48), "forty-eight squares gave up what each verb does");
        assert!(!whole(47), "forty-seven squares said what each verb does");
        // Keys and verbs take ten squares, a step of shade and the
        // cell showing at each side; they take six rows the same way.
        for (columns, rows, fits) in [(18, 10, true), (17, 10, false), (18, 9, false)] {
            assert_eq!(drawn(columns, rows).1, fits, "{columns} by {rows}");
        }
    }

    #[test]
    fn the_line_says_each_key_and_its_verb() {
        let said = [
            "b back",
            "f find",
            "n next",
            "w close",
            "? keys",
            "i insides",
        ];
        assert_eq!(
            on_a_line(shown(Lead::Leader)),
            said,
            "as the line says them"
        );
    }
}
