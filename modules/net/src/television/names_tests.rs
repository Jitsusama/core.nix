//! Which names a TV gives its apps net says, and which it refuses as
//! drawn blank or as hiding the words beside them, with no TV reached.

use super::tests::app_in;

/// The name net reads from a whole app's page naming the app `name`.
fn named(name: &str) -> Option<String> {
    let said = serde_json::json!({"id": "1", "name": name, "running": false, "visible": false});
    app_in("1", &said.to_string()).map(|app| app.name)
}

/// Each end of each range `hidden` refuses, alone or between letters,
/// a character `bare` holds between letters where it's in `hidden` too;
/// and the names made only of what's drawn onto a letter before it, each
/// end of each range `bare` holds.
const REFUSED: &[&str] = &[
    "Bell\u{7}",
    "Soft\u{ad}",
    "Net\u{34f}flix",
    "Ar\u{61c}",
    "\u{115f}",
    "\u{1160}",
    "\u{17b4}",
    "\u{17b5}",
    "Mn\u{180e}",
    "Net\u{200b}flix",
    "Net\u{200f}flix",
    "Ar\u{202a}abic",
    "xilfteN\u{202e}",
    "\u{2060}",
    "\u{2065}",
    "\u{206f}",
    "\u{2800}",
    "\u{3164}",
    "\u{feff}Netflix",
    "\u{ffa0}",
    "\u{fff0}",
    "\u{fffb}",
    "\u{1bca0}",
    "\u{1bca3}",
    "\u{1d173}",
    "\u{1d17a}",
    "Net\u{e0000}flix",
    "Net\u{e0041}flix",
    "Net\u{e00ff}flix",
    "Net\u{e01f0}flix",
    "Net\u{e0fff}flix",
    "  ",
    "\u{fe0f}",
    "\u{301}",
    "\u{fe0f} \u{20e3}",
    "\u{e0100}",
    "\u{300}",
    "\u{36f}",
    "\u{180b}",
    "\u{180d}",
    "\u{180f}",
    "\u{1ab0}",
    "\u{1aff}",
    "\u{1dc0}",
    "\u{1dff}",
    "\u{20d0}",
    "\u{20ff}",
    "\u{fe00}",
    "\u{fe20}",
    "\u{fe2f}",
    "\u{e01ef}",
];

/// A letter just outside a range a name is refused for, where one sits
/// beside it, and a mark or a selector drawn onto a letter, which a name
/// keeps.
const KEPT: &[&str] = &[
    "\u{115e}",
    "\u{1161}",
    "\u{17b3}",
    "\u{17b6}",
    "\u{2801}",
    "\u{2070}",
    "\u{fffc}",
    "\u{1bc9f}",
    "\u{370}",
    "\u{1dbf}",
    "\u{1e00}",
    "\u{2100}",
    "\u{fe10}",
    "\u{fe30}",
    "\u{1820}\u{180b}",
    "Ne\u{301}tflix",
    "\u{2764}\u{fe0f}",
    "1\u{20e3}",
    "\u{8fd4}\u{e0100}",
];

#[test]
fn a_name_drawn_blank_or_hiding_the_words_by_it_is_no_apps() {
    for &name in REFUSED {
        assert_eq!(named(name), None, "{name:?} is read as an app's name");
    }
}

#[test]
fn a_line_or_paragraph_separator_in_a_name_is_said_as_a_space() {
    // `hidden` refuses neither, leaving them to the white space a name's
    // words are joined across, so a TV can't break a row's line.
    for separator in ['\u{2028}', '\u{2029}'] {
        assert_eq!(
            named(&format!("Net{separator}flix")).as_deref(),
            Some("Net flix"),
            "{separator:?} between words isn't said as a space"
        );
        assert_eq!(
            named(&separator.to_string()),
            None,
            "{separator:?} alone is read as an app's name"
        );
    }
}

#[test]
fn a_name_with_a_letter_drawn_is_said_whole() {
    for &name in KEPT {
        assert_eq!(
            named(name).as_deref(),
            Some(name),
            "{name:?} isn't read as an app's name"
        );
    }
}
