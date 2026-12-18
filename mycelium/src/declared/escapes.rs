//! How a log line shows a name another wrote: which characters it
//! escapes, and a text with each of them escaped.

/// `text` with each control character and line or paragraph separator
/// escaped, so a name within it can't start a line of its own, and each
/// format character and point of the tags' block too, so none turns its
/// line or hides in it; the rest, such as its apostrophes, as is.
#[must_use]
pub fn controls_escaped(text: &str) -> String {
    text.chars()
        .map(|c| {
            if escaped(c) {
                c.escape_debug().to_string()
            } else {
                c.to_string()
            }
        })
        .collect()
}

/// Whether [`controls_escaped`] escapes `c`: a control, a line or
/// paragraph separator, a format character or a point of the tags' block.
pub(crate) fn escaped(c: char) -> bool {
    c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') || formatting(c)
}

/// Whether `c` is a format character, Unicode's category Cf: unseen, it
/// steers how what is around it shows, such as the marks that turn or
/// isolate a run's direction. The standard library doesn't say, so the
/// ranges are Unicode 16's, and the tags' block whole, since a point
/// of it that has no character yet draws as nothing all the same.
fn formatting(c: char) -> bool {
    matches!(
        c,
        '\u{ad}'
            | '\u{600}'..='\u{605}'
            | '\u{61c}'
            | '\u{6dd}'
            | '\u{70f}'
            | '\u{890}'..='\u{891}'
            | '\u{8e2}'
            | '\u{180e}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{206f}'
            | '\u{feff}'
            | '\u{fff9}'..='\u{fffb}'
            | '\u{110bd}'
            | '\u{110cd}'
            | '\u{13430}'..='\u{1343f}'
            | '\u{1bca0}'..='\u{1bca3}'
            | '\u{1d173}'..='\u{1d17a}'
            | '\u{e0000}'..='\u{e007f}'
    )
}

#[cfg(test)]
mod tests {
    use super::controls_escaped;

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

    // A log reader may break a line at a line or paragraph separator,
    // so a name holding one could start a line.
    #[test]
    fn a_line_or_paragraph_separator_is_escaped() {
        assert_eq!(
            controls_escaped("a\u{2028}b\u{2029}c"),
            "a\\u{2028}b\\u{2029}c",
            "wanted each separator escaped, so a name holding one starts no line"
        );
    }
}
