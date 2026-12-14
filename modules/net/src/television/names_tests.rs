//! Which names a TV gives its apps net says, and which it refuses as
//! drawn blank or as hiding the words beside them, with no TV reached.

use super::tests::app_in;

/// The name net reads from a whole app's page naming the app `name`.
fn named(name: &str) -> Option<String> {
    let said = serde_json::json!({"id": "1", "name": name, "running": false, "visible": false});
    app_in("1", &said.to_string()).map(|app| app.name)
}

/// Each end of each range `hidden` refuses, alone or between letters,
/// and the names made only of what's drawn onto a letter before it.
const REFUSED: [&str; 35] = [
    "Bell\u{7}",
    "Soft\u{ad}",
    "\u{34f}",
    "Ar\u{61c}",
    "\u{115f}",
    "\u{1160}",
    "\u{17b4}",
    "\u{17b5}",
    "Mn\u{180e}",
    "Net\u{200b}flix",
    "Net\u{200f}flix",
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
];

/// A letter just outside each range a name is refused for, and a mark
/// or a selector drawn onto a letter, which a name keeps.
const KEPT: [&str; 9] = [
    "\u{115e}",
    "\u{1161}",
    "\u{17b3}",
    "\u{17b6}",
    "\u{2801}",
    "Ne\u{301}tflix",
    "\u{2764}\u{fe0f}",
    "1\u{20e3}",
    "\u{8fd4}\u{e0100}",
];

#[test]
fn a_name_drawn_blank_or_hiding_the_words_by_it_is_no_apps() {
    for name in REFUSED {
        assert_eq!(named(name), None, "{name:?} is read as an app's name");
    }
}

#[test]
fn a_name_with_a_letter_drawn_is_said_whole() {
    for name in KEPT {
        assert_eq!(
            named(name).as_deref(),
            Some(name),
            "{name:?} isn't read as an app's name"
        );
    }
}
