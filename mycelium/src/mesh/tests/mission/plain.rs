//! A mission's line holds no character that hides or turns it.
//!
//! A line a person reads says what it shows: a mark that turns a run
//! has the rest of it read backwards, and a character that draws as
//! nothing, a tag, a joiner, a filler, a noncharacter or a variation
//! selector hung off a letter of ASCII, carries words nobody sees. A
//! reader draws a mission's line as it is, so a line holds none,
//! wherever in it one stands, and is refused in words that name the
//! character's kind and never the character. One such character is
//! kept where it hides nothing: a variation selector straight after
//! a character it could draw, as the one that draws a heart as an
//! emoji.
//!
//! Which characters those are is the crate's one meaning of each
//! kind (`forage::turns_direction`, `forage::unseen`,
//! `forage::noncharacter`) and what its log escapes
//! (`declared::escaped`). The cases hold all four to tables written
//! here by hand, [`REFUSED`] and [`NONCHARACTERS`], which no code the
//! judging reads is read to make: one of them moved alone moves what
//! a harness may write, and fails a case here. Where a selector is
//! kept is what the crate's cleaning of a line keeps one for
//! (`forage::one_line`): the judging says it again for one place in
//! a line, so the cases hold it to a second table written by hand,
//! [`UNDRAWN`], and run the judging and the cleaning over the same
//! lines.

use serde_json::{Value, json};

use super::{is_kept, is_refused, judged, whole, with};

/// The words that end the fault of a line holding a mark that turns
/// its direction.
const TURNS: &str = "holds a direction-turning character";

/// And of one holding a tag.
const TAG: &str = "holds a tag character";

/// And of one holding any other character that draws as nothing.
const UNSEEN: &str = "holds an unseen character";

/// And of one holding a format character that is none of those.
const FORMAT: &str = "holds a format character";

/// And of one holding a control character, a line's end among them.
const CONTROL: &str = "holds a control character";

/// And of one holding a line or a paragraph separator.
const PARTED: &str = "holds a line separator";

/// Every character a line refuses that is neither a control, a line
/// or paragraph separator nor a noncharacter ([`NONCHARACTERS`]), as
/// runs, each from its first to its last with the words of its
/// kind: written by hand from Unicode's own tables, in the order of
/// their numbers.
const REFUSED: [(u32, u32, &str); 29] = [
    // A soft hyphen, and a joiner of graphemes.
    (0x00AD, 0x00AD, UNSEEN),
    (0x034F, 0x034F, UNSEEN),
    // Arabic's number signs, which are drawn over the digits after.
    (0x0600, 0x0605, FORMAT),
    // The Arabic letter mark.
    (0x061C, 0x061C, TURNS),
    // Arabic's end of ayah, Syriac's abbreviation mark, Arabic's
    // pound and piastre marks and its disputed end of ayah.
    (0x06DD, 0x06DD, FORMAT),
    (0x070F, 0x070F, FORMAT),
    (0x0890, 0x0891, FORMAT),
    (0x08E2, 0x08E2, FORMAT),
    // Hangul's two fillers, and Khmer's two inherent vowels.
    (0x115F, 0x1160, UNSEEN),
    (0x17B4, 0x17B5, UNSEEN),
    // Mongolian's variation selectors and its vowel separator.
    (0x180B, 0x180F, UNSEEN),
    // A space of no width, a non-joiner and a joiner.
    (0x200B, 0x200D, UNSEEN),
    // The marks that turn a run left to right or right to left, and
    // those that embed, override and end a run's direction.
    (0x200E, 0x200F, TURNS),
    (0x202A, 0x202E, TURNS),
    // A word joiner, the operators nothing draws and the point
    // after them that has no character yet.
    (0x2060, 0x2065, UNSEEN),
    // The marks that isolate a run's direction and end that.
    (0x2066, 0x2069, TURNS),
    // The controls of the old shaping.
    (0x206A, 0x206F, UNSEEN),
    // Hangul's filler.
    (0x3164, 0x3164, UNSEEN),
    // The variation selectors, refused where they follow no
    // character they could draw ([`undrawn`]).
    (0xFE00, 0xFE0F, UNSEEN),
    // A byte order mark, and Hangul's filler at half width.
    (0xFEFF, 0xFEFF, UNSEEN),
    (0xFFA0, 0xFFA0, UNSEEN),
    // Nine points with no character yet, and the marks of an
    // annotation between lines.
    (0xFFF0, 0xFFFB, UNSEEN),
    // Kaithi's two number signs.
    (0x110BD, 0x110BD, FORMAT),
    (0x110CD, 0x110CD, FORMAT),
    // The controls that lay Egyptian hieroglyphs out.
    (0x13430, 0x1343F, FORMAT),
    // Those of shorthand, and of music's notes.
    (0x1BCA0, 0x1BCA3, UNSEEN),
    (0x1D173, 0x1D17A, UNSEEN),
    // The tags' block.
    (0xE0000, 0xE007F, TAG),
    // The points past it, among them the other variation selectors.
    (0xE0080, 0xE0FFF, UNSEEN),
];

/// Unicode's 66 noncharacters, which no font draws and no text from
/// outside should hold, as runs: 32 among Arabic's presentation
/// forms and the last two points of each of the 17 planes, written
/// by hand. A line refuses each as one that draws as nothing, in
/// the words of [`UNSEEN`].
const NONCHARACTERS: [(u32, u32); 18] = [
    (0xFDD0, 0xFDEF),
    (0xFFFE, 0xFFFF),
    (0x1FFFE, 0x1FFFF),
    (0x2FFFE, 0x2FFFF),
    (0x3FFFE, 0x3FFFF),
    (0x4FFFE, 0x4FFFF),
    (0x5FFFE, 0x5FFFF),
    (0x6FFFE, 0x6FFFF),
    (0x7FFFE, 0x7FFFF),
    (0x8FFFE, 0x8FFFF),
    (0x9FFFE, 0x9FFFF),
    (0xAFFFE, 0xAFFFF),
    (0xBFFFE, 0xBFFFF),
    (0xCFFFE, 0xCFFFF),
    (0xDFFFE, 0xDFFFF),
    (0xEFFFE, 0xEFFFF),
    (0xFFFFE, 0xFFFFF),
    (0x10_FFFE, 0x10_FFFF),
];

/// Whether `held` is a noncharacter, by [`NONCHARACTERS`].
fn noncharacter(held: char) -> bool {
    let point = u32::from(held);
    (NONCHARACTERS.iter()).any(|(first, last)| (*first..=*last).contains(&point))
}

/// The words that end the fault of a line holding `held`, by
/// [`REFUSED`] and [`NONCHARACTERS`], and none where neither table
/// names it.
fn kind(held: char) -> Option<&'static str> {
    let point = u32::from(held);
    let run = (REFUSED.iter()).find(|(first, last, _)| (*first..=*last).contains(&point));
    (run.map(|(_, _, kind)| *kind)).or_else(|| noncharacter(held).then_some(UNSEEN))
}

/// What makes the mission that says a line under one of its keys.
type Says = fn(Value) -> Value;

/// The two keys a mission says a line under, each with what makes the
/// mission that says a line under it.
fn keys() -> [(&'static str, Says); 2] {
    [
        ("purpose", |said| with("purpose", said)),
        ("end.when", |said| with("end", json!({"when": said}))),
    ]
}

/// Every character past ASCII that a line may hold and that no
/// variation selector after it could draw, as runs: written by hand
/// from Unicode's own tables, in the order of their numbers.
const UNDRAWN: [(u32, u32); 7] = [
    // The spaces: one that breaks no line, Ogham's, a typesetter's
    // eleven widths, a narrow one that breaks no line and a
    // mathematician's.
    (0x00A0, 0x00A0),
    (0x1680, 0x1680),
    (0x2000, 0x200A),
    (0x202F, 0x202F),
    (0x205F, 0x205F),
    // A braille blank, which draws as a space though none calls it
    // one, and the space of an ideograph's width.
    (0x2800, 0x2800),
    (0x3000, 0x3000),
];

/// Whether a variation selector straight after `held`, a character
/// a line may hold, could not draw it: a character of ASCII, or one
/// [`UNDRAWN`] names.
fn undrawn(held: char) -> bool {
    let point = u32::from(held);
    let named = (UNDRAWN.iter()).any(|(first, last)| (*first..=*last).contains(&point));
    held.is_ascii() || named
}

/// Holds that a line holding `held` beside ASCII, within the line,
/// first in it or last, is refused under either key in the words
/// `kind` ends.
fn is_refused_as(held: char, kind: &str) {
    for (key, of) in keys() {
        let fault = format!("mission.{key} {kind}");
        for said in [
            format!("Carry{held}the oars"),
            format!("{held}Carry the oars"),
            format!("Carry the oars{held}"),
        ] {
            let id = format!("s-{:x}", u32::from(held));
            is_refused(&id, &of(json!(said)), &fault);
        }
    }
}

// A variation selector picks how the character before it is drawn
// and draws nothing itself. Straight after a character it could
// draw it is that character's form, as a heart's emoji is, and is
// kept; first in a line, after a letter of ASCII or after another
// selector it picks nothing, and a run of them carries what nobody
// sees, three bytes each.
#[test]
fn a_line_keeps_a_variation_selector_only_after_a_character_it_could_draw() {
    for held in '\u{fe00}'..='\u{fe0f}' {
        // Within ASCII, first in a line and last after ASCII.
        is_refused_as(held, UNSEEN);
        let id = format!("s-{:x}", u32::from(held));
        for (key, of) in keys() {
            let fault = format!("mission.{key} {UNSEEN}");
            for drawn in ["\u{2764}", "caf\u{e9}", "\u{1f6f6}", "潮"] {
                let said = format!("Mend the sail {drawn}{held}");
                is_kept(&id, &of(json!(said)));
                is_kept(&id, &of(json!(format!("{said} by dusk"))));
                // Doubled, the second follows a selector, its own
                // kind or another.
                is_refused(&id, &of(json!(format!("{said}{held} by dusk"))), &fault);
                is_refused(&id, &of(json!(format!("{said}\u{fe0f}"))), &fault);
            }
        }
    }
    let unseen = "mission.purpose holds an unseen character";
    let refused = |id: &str, said: &str| is_refused(id, &with("purpose", json!(said)), unseen);
    // Mongolian's own selectors are refused wherever they stand, one
    // after a letter of its script too, and so is a selector past
    // the tags after an ideograph.
    for held in ['\u{180b}', '\u{180c}', '\u{180d}', '\u{180f}'] {
        is_refused_as(held, UNSEEN);
        refused("s-mongolian", &format!("\u{1820}{held}"));
    }
    refused("s-ideograph", "Hold the tide, 潮\u{e0100}");
    // An emoji joined by a joiner is refused for its joiner, though
    // its selector draws its heart; and a keycap's digit is ASCII,
    // so its selector draws nothing.
    refused(
        "s-joined",
        "Mend the sail \u{2764}\u{fe0f}\u{200d}\u{1f525}",
    );
    refused("s-keycap", "Mend sail 1\u{fe0f}\u{20e3}");
}

// Which characters a selector could draw is said by no function of
// the crate for one place in a line, so the judging says it for
// itself, after the crate's cleaning of a line. It is held here to
// the table written by hand, over every character there is: after
// each the table names, and each of ASCII, every selector is
// refused, and after any other a line may hold it is kept, judged
// as lines of as many as a line holds.
#[test]
fn a_variation_selector_is_refused_after_just_the_characters_a_table_written_by_hand_names() {
    let mut mission = whole();
    let mut refused = 0;
    let (mut shown, mut first, mut last) = (String::new(), '\0', '\0');
    // Every character, and then none, where the last line is judged.
    for before in ('\0'..=char::MAX).map(Some).chain([None]) {
        let ends = |held: char| held.is_control() || matches!(held, '\u{2028}' | '\u{2029}');
        if before.is_some_and(ends) {
            continue;
        }
        let point = before.map_or(0, u32::from);
        let selector = char::from_u32(0xFE00 + point % 16).expect("a variation selector");
        if let Some((before, kind)) = before.and_then(|before| Some((before, kind(before)?))) {
            // A character a line refuses is said by its own kind,
            // whatever follows it.
            mission["purpose"] = json!(format!("{before}{selector}"));
            assert_eq!(
                judged(&mission).err(),
                Some(format!("mission.purpose {kind}").as_str()),
                "a line of U+{point:04X}, which the table of the refused names, and a selector"
            );
            continue;
        }
        if let Some(before) = before.filter(|before| undrawn(*before)) {
            for selector in '\u{fe00}'..='\u{fe0f}' {
                mission["purpose"] = json!(format!("{before}{selector}"));
                assert_eq!(
                    judged(&mission).err(),
                    Some("mission.purpose holds an unseen character"),
                    "U+{:04X} after U+{point:04X}, which it could not draw, is refused",
                    u32::from(selector)
                );
            }
            refused += 1;
            continue;
        }
        if let Some(before) = before {
            if shown.is_empty() {
                first = before;
            }
            last = before;
            shown.extend([before, selector]);
        }
        if shown.len() > 232 || (before.is_none() && !shown.is_empty()) {
            mission["purpose"] = json!(shown);
            assert_eq!(
                judged(&mission).err(),
                None,
                "a line of U+{:04X} to U+{:04X}, each with a selector after it that could \
                 draw it, is kept",
                u32::from(first),
                u32::from(last)
            );
            shown.clear();
        }
    }
    assert_eq!(
        refused, 112,
        "95 characters of ASCII, 16 spaces and a braille blank"
    );
}

/// What the lines are made of that the judging and the crate's
/// cleaning are both run over, each character with the kind a line
/// is refused by for holding it wherever it stands, and none where
/// a line may hold it: written by hand.
const MADE_OF: [(char, Option<&str>); 26] = [
    // ASCII, and what a selector could draw: a letter, a heart, a
    // canoe, an ideograph and a keycap's mark.
    ('a', None),
    ('1', None),
    (' ', None),
    ('\u{e9}', None),
    ('\u{2764}', None),
    ('\u{1f6f6}', None),
    ('潮', None),
    ('\u{20e3}', None),
    // What it could not: two spaces and a braille blank.
    ('\u{a0}', None),
    ('\u{3000}', None),
    ('\u{2800}', None),
    // Two noncharacters, which a cleaning of a line leaves and a
    // line refuses.
    ('\u{fdd0}', Some(UNSEEN)),
    ('\u{1ffff}', Some(UNSEEN)),
    // Two selectors, kept or refused by where they stand.
    ('\u{fe00}', None),
    ('\u{fe0f}', None),
    ('\n', Some(CONTROL)),
    ('\u{2028}', Some(PARTED)),
    ('\u{202e}', Some(TURNS)),
    ('\u{e0041}', Some(TAG)),
    // A soft hyphen, a selector of Mongolian's and a filler.
    ('\u{ad}', Some(UNSEEN)),
    ('\u{180b}', Some(UNSEEN)),
    ('\u{3164}', Some(UNSEEN)),
    // The three a cleaning keeps where they spell a word or an
    // emoji and a line refuses all the same: a non-joiner, a joiner
    // and a selector past the tags.
    ('\u{200c}', Some(UNSEEN)),
    ('\u{200d}', Some(UNSEEN)),
    ('\u{e0100}', Some(UNSEEN)),
    ('\u{600}', Some(FORMAT)),
];

// One meaning of where a selector draws: the judging keeps one just
// where the crate's cleaning of a line for a terminal does
// (`forage::one_line`). Both are run over every line of one, two
// and three of the characters above. A line the cleaning leaves as
// it was holds nothing unseen but a joiner, a selector past the
// tags or a noncharacter, which the table names; one it changed,
// for no control, no separator, no turning mark and no tag, held a
// character that draws as nothing where it stood, a selector among
// them. So the judging refuses a line as unseen just where the
// cleaning changed it or the table says so, and the two can't part
// over a selector.
#[test]
fn a_line_keeps_a_selector_just_where_the_crates_cleaning_of_a_line_keeps_it() {
    let mut lines: Vec<Vec<(char, Option<&str>)>> = MADE_OF.iter().map(|one| vec![*one]).collect();
    // Each round makes the lines one character longer than the last
    // round's, in their order.
    let mut last = lines.clone();
    for _ in 0..2 {
        let longer = |line: &Vec<(char, Option<&'static str>)>| {
            let line = line.clone();
            MADE_OF.map(move |one| line.iter().copied().chain([one]).collect::<Vec<_>>())
        };
        last = last.iter().flat_map(longer).collect();
        lines.extend(last.iter().cloned());
    }
    assert_eq!(
        lines.len(),
        26 + 26 * 26 + 26 * 26 * 26,
        "every line of one, two and three of them is made"
    );
    let mut mission = whole();
    let (mut kept, mut placed) = (0, 0);
    for line in lines {
        let said: String = line.iter().map(|(held, _)| *held).collect();
        let holds = |kind: &str| line.iter().any(|(_, named)| *named == Some(kind));
        let selects = said.contains(['\u{fe00}', '\u{fe0f}']);
        let untouched = crate::forage::one_line(&said) == said;
        let before = [CONTROL, PARTED, TURNS, TAG]
            .into_iter()
            .find(|kind| holds(kind));
        let fault = before.or_else(|| {
            if holds(UNSEEN) || !untouched {
                Some(UNSEEN)
            } else {
                holds(FORMAT).then_some(FORMAT)
            }
        });
        mission["purpose"] = json!(said);
        assert_eq!(
            judged(&mission).err(),
            fault
                .map(|kind| format!("mission.purpose {kind}"))
                .as_deref(),
            "{said:?}, which the cleaning of a line {} as it was",
            if untouched { "left" } else { "did not leave" }
        );
        kept += usize::from(selects && fault.is_none());
        placed += usize::from(before.is_none() && !holds(UNSEEN) && !untouched);
    }
    assert!(
        kept > 0 && placed > 0,
        "{kept} lines are kept with a selector and {placed} refused only for where one stands"
    );
}

// A noncharacter is a point Unicode keeps for a program's own use
// and never for text passed on: no font draws one, so a run of them
// carries what nobody sees, three bytes each, as a run of selectors
// does. The 32 among Arabic's presentation forms are refused
// wherever they stand.
#[test]
fn a_line_holds_no_noncharacter_among_arabics_presentation_forms() {
    for held in '\u{fdd0}'..='\u{fdef}' {
        is_refused_as(held, UNSEEN);
    }
    // A run of them, and one after a letter a selector could draw.
    let unseen = "mission.purpose holds an unseen character";
    let refused = |id: &str, said: &str| is_refused(id, &with("purpose", json!(said)), unseen);
    refused("s-run", "Carry the oars\u{fdd0}\u{fdd1}\u{fdd2}\u{fdef}");
    refused("s-after", "Hold the tide, 潮\u{fdd0}");
    for kept in ['\u{fdcf}', '\u{fdf0}'] {
        let said = format!("Carry{kept}the oars");
        is_kept("s-beside", &with("purpose", json!(said)));
    }
}

// And so are the last two points of each plane, the first's among
// them, which a byte order mark read backwards is one of.
#[test]
fn a_line_holds_no_noncharacter_that_ends_a_plane() {
    for plane in 0..=0x10_u32 {
        for last in [0xFFFE, 0xFFFF] {
            let held = char::from_u32(plane << 16 | last).expect("a noncharacter");
            is_refused_as(held, UNSEEN);
        }
        let before = char::from_u32(plane << 16 | 0xFFFD).expect("a character");
        let said = format!("Carry{before}the oars");
        is_kept("s-beside", &with("purpose", json!(said)));
    }
}

// A filler is a letter to Unicode and is drawn as a blank no space
// is; a joiner of graphemes, an inherent vowel and a point kept for
// a format character to come draw as nothing at all.
#[test]
fn a_line_holds_no_filler_nor_any_other_character_that_draws_as_nothing() {
    let fillers = ['\u{115f}', '\u{1160}', '\u{3164}', '\u{ffa0}'];
    let others = ['\u{34f}', '\u{17b4}', '\u{17b5}', '\u{2065}'];
    for held in (fillers.into_iter().chain(others)).chain('\u{fff0}'..='\u{fff8}') {
        is_refused_as(held, UNSEEN);
    }
}

// The tags stand first in a run of points that all draw as nothing,
// most with no character yet: those past the tags hold the other
// variation selectors, 240 of them, each a byte nobody sees.
#[test]
fn a_line_holds_no_point_past_the_tags_that_draws_as_nothing() {
    for held in [
        '\u{e0080}',
        '\u{e00ff}',
        '\u{e0100}',
        '\u{e01ef}',
        '\u{e01f0}',
        '\u{e0fff}',
    ] {
        is_refused_as(held, UNSEEN);
    }
    let mut mission = whole();
    for held in '\u{e0080}'..='\u{e0fff}' {
        mission["purpose"] = json!(format!("a{held}b"));
        assert_eq!(
            judged(&mission).err(),
            Some("mission.purpose holds an unseen character"),
            "U+{:04X} is refused in a line",
            u32::from(held)
        );
    }
    is_kept("s-past", &with("purpose", json!("a\u{e1000}b")));
}

// The fault names the kind of the character a line holds and never
// the character, so whoever writes a harness is told what to look
// for in a line that reads as plain: of two kinds in one line, the
// first in the judging's order, wherever each stands.
#[test]
fn a_line_refused_for_a_character_is_told_that_characters_kind() {
    for (held, kind) in [
        ('\u{202e}', TURNS),
        ('\u{61c}', TURNS),
        ('\u{e0001}', TAG),
        ('\u{e0041}', TAG),
        ('\u{200d}', UNSEEN),
        ('\u{ad}', UNSEEN),
        ('\u{600}', FORMAT),
        ('\u{13430}', FORMAT),
    ] {
        is_refused_as(held, kind);
    }
    let kinds = [
        ("\n", "holds a control character"),
        ("\u{2028}", "holds a line separator"),
        ("\u{202e}", TURNS),
        ("\u{e0041}", TAG),
        ("\u{200b}", UNSEEN),
        ("\u{600}", FORMAT),
    ];
    for (at, (_, kind)) in kinds.iter().enumerate() {
        // One of this kind and of each after it, the last laid first.
        let held: String = (kinds.iter().skip(at).rev())
            .map(|(held, _)| *held)
            .collect();
        for (key, of) in keys() {
            let said = of(json!(format!("Carry{held}the oars")));
            is_refused(
                &format!("s-kinds-{at}"),
                &said,
                &format!("mission.{key} {kind}"),
            );
        }
    }
}

// One meaning: what a line refuses for a character it holds is the
// crate's meaning of a mark that turns a line, of a character that
// draws as nothing and of a noncharacter, and what its log escapes
// beside them. Each is held here to the tables written by hand,
// over every character there is: those a table names are judged in
// a line of their own, and the rest, a million of them, as lines of
// as many as a line holds.
#[test]
fn every_character_a_line_refuses_is_one_a_table_written_by_hand_names() {
    let mut mission = whole();
    let mut refused = 0;
    let (mut shown, mut first) = (String::new(), '\0');
    for held in '\0'..=char::MAX {
        let point = u32::from(held);
        let named = kind(held);
        assert_eq!(
            crate::forage::turns_direction(held),
            named == Some(TURNS),
            "U+{point:04X} turns a line's direction to the crate just where the table says so"
        );
        assert_eq!(
            crate::forage::noncharacter(held),
            noncharacter(held),
            "U+{point:04X} is a noncharacter to the crate just where the table says so"
        );
        assert_eq!(
            crate::forage::unseen(held),
            matches!(named, Some(TAG | UNSEEN)) && !noncharacter(held),
            "U+{point:04X} draws as nothing to the crate just where the table says so"
        );
        let ends = matches!(held, '\0'..='\u{1f}' | '\u{7f}'..='\u{9f}' | '\u{2028}' | '\u{2029}');
        assert!(
            !crate::declared::escaped(held) || ends || named.is_some(),
            "U+{point:04X}, which the node's log escapes, is one the table names"
        );
        if let Some(kind) = named {
            mission["purpose"] = json!(format!("a{held}b"));
            assert_eq!(
                judged(&mission).err(),
                Some(format!("mission.purpose {kind}").as_str()),
                "U+{point:04X}, which the table names, is refused in a line by its kind"
            );
            refused += 1;
            continue;
        }
        if ends {
            mission["purpose"] = json!(format!("a{held}b"));
            assert!(
                judged(&mission).is_err(),
                "U+{point:04X}, a control or a separator, is refused in a line"
            );
            continue;
        }
        if shown.is_empty() {
            first = held;
        }
        shown.push(held);
        if shown.len() > 236 || held == char::MAX {
            mission["purpose"] = json!(shown);
            assert_eq!(
                judged(&mission).err(),
                None,
                "a line of U+{:04X} to U+{point:04X}, none of which the table names, is kept",
                u32::from(first)
            );
            shown.clear();
        }
    }
    assert_eq!(
        refused, 4272,
        "12 marks that turn a line, 128 tags, 4,037 others that draw as nothing, 66 \
         noncharacters and 29 other format characters"
    );
}
