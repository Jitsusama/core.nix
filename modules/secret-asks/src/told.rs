//! The engine's own lines for the journal, which reads its unit's
//! standard error a line at a time and takes each line's level from the
//! mark it begins with. An ask's session, item, why and tree are its
//! asker's to write, and a line names them, so each line is held to
//! one line here, at the one door every line goes through: a line
//! break and a mark in an ask's field began a line of the asker's own
//! words, at the level it chose (a council, 2026-12-13).

/// The line saying `said` at `level`, syslog's: 3 an error, 4 a
/// warning, 5 a notice and 6 a note. Each character of `said` that
/// isn't one line's is made a space, so what's said keeps its length
/// and its words and nothing is read as an escape of the journal's.
#[must_use]
pub fn line(level: u8, said: &str) -> String {
    let said: String = said
        .chars()
        .map(|one| if ends_or_turns(one) { ' ' } else { one })
        .collect();
    format!("<{level}>secret-asks: {said}")
}

/// Whether a character ends a line for some reader of the journal,
/// begins another or turns its reading round: a control, a line or
/// paragraph separator, or a mark of direction, which shows a line's
/// words in another order than they were written.
fn ends_or_turns(one: char) -> bool {
    one.is_control()
        || matches!(
            one,
            '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{2028}' | '\u{2029}'
        )
        || ('\u{202a}'..='\u{202e}').contains(&one)
        || ('\u{2066}'..='\u{2069}').contains(&one)
}
