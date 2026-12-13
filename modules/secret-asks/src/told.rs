//! The engine's own lines for the journal, which reads its unit's
//! standard error a line at a time and takes each line's level from the
//! mark it begins with.

/// The line saying `said` at `level`, syslog's: 3 an error, 4 a
/// warning, 5 a notice and 6 a note.
#[must_use]
pub fn line(level: u8, said: &str) -> String {
    format!("<{level}>secret-asks: {said}")
}
