//! What a log line shows of a name a machine declares: each character
//! that would break or hide it escaped, and every other as it is.

use super::super::controls_escaped;

#[test]
fn a_format_character_is_escaped_and_any_other_kept_as_is() {
    assert_eq!(
        controls_escaped("a\u{ad}b\u{feff}c\u{e0041}"),
        "a\\u{ad}b\\u{feff}c\\u{e0041}",
        "a soft hyphen, a byte-order mark and a tag, from the table's ends"
    );
    assert_eq!(
        controls_escaped("cafe\u{301}\u{a0}l'\u{e9}t\u{e9}"),
        "cafe\u{301}\u{a0}l'\u{e9}t\u{e9}",
        "while an accent, a no-break space and an apostrophe show as they are"
    );
}

// Our Mac round on #600 (F46): a log reader may break a line at a line
// or paragraph separator, so a name holding one could start a line.
#[test]
fn a_line_or_paragraph_separator_is_escaped() {
    assert_eq!(
        controls_escaped("a\u{2028}b\u{2029}c"),
        "a\\u{2028}b\\u{2029}c"
    );
}
