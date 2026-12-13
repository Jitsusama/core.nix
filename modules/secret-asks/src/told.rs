//! The engine's own lines for the journal. An ask's session, item, why
//! and tree are its asker's to write, and a line names them, so each
//! line is held here, at the one door every line goes through, to one
//! line of a bounded length: a line break and a mark in an ask's field
//! began a line of the asker's own words, at the level it chose, and a
//! field past the length the journal cuts a line at could do the same
//! with no line break in it (two councils, 2026-12-13).
//!
//! A line is said to the journal in its own fields, by the socket the
//! readings go by, so its level is the one the engine chose. Said on
//! standard error alone, a line of the engine a shell runs as its
//! child reached the journal as that shell's own warning, whatever its
//! level, with the mark in the middle of its words. Standard error
//! is where a line goes that the journal couldn't be told.

use std::os::unix::net::UnixDatagram;
use std::path::Path;

/// The most bytes of what a line says that are kept. An ask's file
/// may hold 64 KiB and no field of it is bounded, while the journal
/// cuts a line it reads off a stream at 48 KiB and takes what follows
/// as a line of its own, level mark and all.
pub const MOST: usize = 2048;

/// The most bytes kept of one field of an ask where a line names
/// several. The line's own cut falls wherever its bytes run out, so
/// an asker that padded the field said first had the rest, the item
/// and the command among them, left out of the journal (a council,
/// 2026-12-13). Four fields of this length and the engine's own
/// words stand inside a line's most.
pub const MOST_PART: usize = 384;

/// What ends a line, or a field of one, that was cut.
const CUT: &str = " (cut)";

/// `said` held to `most` bytes: what is past them is left out, at a
/// character's end, and said to be.
fn cut(mut said: String, most: usize) -> String {
    if said.len() > most {
        let mut kept = most - CUT.len();
        while !said.is_char_boundary(kept) {
            kept -= 1;
        }
        said.truncate(kept);
        said.push_str(CUT);
    }
    said
}

/// One field of an ask as a line that names several says it: of
/// `MOST_PART` bytes at most, and saying so where it was cut.
#[must_use]
pub fn part(said: &str) -> String {
    cut(said.to_owned(), MOST_PART)
}

/// What `said` is held to: one line, of `MOST` bytes at most. Each
/// character that isn't one line's is made a space, so nothing is
/// read as an escape of the journal's, and what is past the most is
/// left out and said to be.
#[must_use]
pub fn held(said: &str) -> String {
    let held: String = said
        .chars()
        .map(|one| if ends_or_turns(one) { ' ' } else { one })
        .collect();
    cut(held, MOST)
}

/// The line saying `said` at `level` as standard error carries it,
/// its level in the mark it begins with: syslog's, 3 an error, 4 a
/// warning, 5 a notice and 6 a note.
#[must_use]
pub fn line(level: u8, said: &str) -> String {
    format!("<{level}>secret-asks: {}", held(said))
}

/// The same line in journald's native form: one `FIELD=value` a line,
/// every value of a single line.
#[must_use]
pub fn fields(level: u8, said: &str) -> String {
    format!(
        "PRIORITY={level}\nSYSLOG_IDENTIFIER=secret-asks\nMESSAGE={}\n",
        held(said)
    )
}

/// Sends `fields` to journald at `journal` without waiting on it: a
/// journal that takes no more would otherwise hold whoever tells it,
/// and the engine tells it with the asks held.
///
/// # Errors
///
/// Where the journal didn't take them.
pub fn send(journal: &Path, fields: &str) -> std::io::Result<()> {
    let socket = UnixDatagram::unbound()?;
    socket.set_nonblocking(true)?;
    socket.send_to(fields.as_bytes(), journal).map(|_| ())
}

/// Says `said` to journald at `journal`, at `level`, and on standard
/// error where the journal couldn't be told, so no line is lost.
pub fn say(journal: &Path, level: u8, said: &str) {
    if send(journal, &fields(level, said)).is_err() {
        eprintln!("{}", line(level, said));
    }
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
