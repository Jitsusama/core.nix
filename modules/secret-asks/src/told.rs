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
//! is where a line goes that the journal couldn't be told, and only
//! where it takes one at once (`aside`).

use std::io::Write;
use std::os::fd::AsFd;
use std::os::unix::net::UnixDatagram;
use std::path::Path;

use crate::aside::{self, Aside};

/// The most bytes of what a line says that are kept. An ask's file
/// may hold 64 KiB and no field of it is bounded, while the journal
/// cuts a line it reads off a stream at 48 KiB and takes what follows
/// as a line of its own, level mark and all.
pub const MOST: usize = 2048;

/// The most bytes kept of an ask's session where a line names it
/// beside its item, its command and its place. The line's own cut
/// falls wherever its bytes run out, so an asker that padded the
/// field said first had the rest left out of the journal, and each
/// is held to a share of its own (a council, 2026-12-13). The shares
/// are unequal: a session and an item are names, where a command
/// that is honest may be long, and an equal share cut one the line
/// had said whole (a council, 2026-12-13).
pub const MOST_SESSION: usize = 128;

/// The most bytes kept of an ask's item on such a line.
pub const MOST_ITEM: usize = 256;

/// The most bytes kept of an ask's command on such a line.
pub const MOST_COMMAND: usize = 1024;

/// The most bytes kept of an ask's tree, or of the machine it was
/// asked on, on such a line.
pub const MOST_PLACE: usize = 384;

/// More than the engine's own words on such a line come to: an id,
/// what was done, and the words between the four.
const MOST_WORDS: usize = 128;

// The four shares and the engine's words stand inside a line's most,
// so the line's own cut reaches none of them.
const _: () = assert!(
    MOST_SESSION + MOST_ITEM + MOST_COMMAND + MOST_PLACE + MOST_WORDS <= MOST,
    "the four fields' shares and the engine's words come to more than a line's most"
);

/// What ends a line that was cut.
const CUT: &str = " (cut)";

/// More than the bytes a cut field spends on what isn't its own
/// words: two pairs of quotes, and between them the engine's count
/// of the bytes left out.
const MOST_MARK: usize = 40;

/// The most of a command's words said from its start, and from its
/// end, where it is cut.
const ENDS: usize = 8;

// A command's share, less its brackets, the words between its
// arguments and the count of those left out, leaves each argument
// said more than a cut one's mark.
const _: () = assert!(
    (MOST_COMMAND - 2 - 2 * (2 * ENDS) - MOST_MARK) / (2 * ENDS) > MOST_MARK,
    "a command's share leaves a word kept from either end no more than a cut one's mark"
);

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

/// What the engine says between the two ends it kept of something
/// cut: how many of `what` it left out.
fn left_out(count: usize, what: &str) -> String {
    let plural = if count == 1 { "" } else { "s" };
    format!(" (cut {count} {what}{plural}) ")
}

/// How many bytes `chars`, a run of characters from one end of a
/// field, come to before they would be written, in quotes, in more
/// than `room` bytes. A character is counted as the most it is
/// ever written as, so what is kept never comes to more.
fn within(chars: impl Iterator<Item = char>, room: usize) -> usize {
    let mut kept = 0;
    let mut spent = 0;
    for one in chars {
        spent += one.escape_debug().map(char::len_utf8).sum::<usize>();
        if spent > room {
            break;
        }
        kept += one.len_utf8();
    }
    kept
}

/// One field of an ask as a line that names several says it: in
/// quotes, of `most` bytes at most. Its asker writes the field, and
/// said bare it could hold the engine's own words for what follows
/// it, or the mark of a cut that was never made. In quotes, with
/// each quote, line break and mark of direction in it written as an
/// escape, nothing of the asker's stands outside a pair of quotes,
/// and what does is the engine's (a council, 2026-12-13).
///
/// Past its most, its start and its end are kept, each in quotes of
/// its own, and the engine says between them how many bytes it left
/// out: a cut that kept the start alone let the asker choose what
/// the journal held of a command by what it put first, and kept
/// nothing of what tells one tree from another.
#[must_use]
pub fn quoted(said: &str, most: usize) -> String {
    let whole = format!("{said:?}");
    if whole.len() <= most {
        return whole;
    }
    let room = most.saturating_sub(MOST_MARK);
    let head = within(said.chars(), room - room / 2);
    let tail = within(said[head..].chars().rev(), room / 2);
    format!(
        "{:?}{}{:?}",
        &said[..head],
        left_out(said.len() - head - tail, "byte"),
        &said[said.len() - tail..]
    )
}

/// A command as such a line says it: each of its words in quotes,
/// in `most` bytes at most. Past that, no more than `ENDS` words
/// are kept from each end, the engine saying how many it left out
/// between them, and the longest of those kept are cut as a field
/// is, to one length, so a short word is never cut to make room for
/// a long one.
#[must_use]
pub fn command(argv: &[String], most: usize) -> String {
    let whole = format!("{argv:?}");
    if whole.len() <= most {
        return whole;
    }
    let (first, last) = if argv.len() > 2 * ENDS {
        (&argv[..ENDS], &argv[argv.len() - ENDS..])
    } else {
        (argv, &argv[..0])
    };
    let shown = first.len() + last.len();
    let mut lengths: Vec<usize> = first
        .iter()
        .chain(last)
        .map(|word| format!("{word:?}").len())
        .collect();
    lengths.sort_unstable();
    let mut room = most.saturating_sub(2 + 2 * shown + MOST_MARK);
    let mut level = 0;
    for (at, length) in lengths.iter().enumerate() {
        level = room / (shown - at);
        if *length > level {
            break;
        }
        room -= length;
    }
    let said = |words: &[String]| {
        words
            .iter()
            .map(|word| quoted(word, level))
            .collect::<Vec<_>>()
            .join(", ")
    };
    if last.is_empty() {
        format!("[{}]", said(first))
    } else {
        format!(
            "[{}{}{}]",
            said(first),
            left_out(argv.len() - shown, "word"),
            said(last)
        )
    }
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
    line_of("secret-asks", level, said)
}

/// Such a line in the name of `program`, for a line another daemon
/// sends by this door.
#[must_use]
pub fn line_of(program: &str, level: u8, said: &str) -> String {
    format!("<{level}>{program}: {}", held(said))
}

/// The most bytes kept of the message of a line the journal didn't
/// take, where standard error is told of it.
const MOST_LOST: usize = 1024;

/// What standard error is told of a line of `program`'s that the
/// journal didn't take for `why`: a warning, since a line the
/// journal lost is its keeper's to know of whatever the line's own
/// level. The journal's reason is said first and the line's message
/// after it in quotes, cut as a field is. Said the other way round,
/// a long message left the reason unsaid, a message with a reason
/// of its own read as why the journal refused, and a reading's
/// word for how an ask ended read as the engine's own account of
/// it (a council, 2026-12-13). `beside` is what else of the line is
/// said, bare, and is the caller's to hold to what is plain.
#[must_use]
pub fn lost(program: &str, message: &str, beside: &str, why: &str) -> String {
    line_of(
        program,
        4,
        &format!(
            "the journal didn't take a line: {why}; the line said {}{beside}",
            quoted(message, MOST_LOST)
        ),
    )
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
/// error where the journal couldn't be told and standard error takes
/// it at once. It waits on neither: a line both refuse is counted,
/// and the count said with the next that goes through.
pub fn say(journal: &Path, level: u8, said: &str) {
    aside::standard_error(|aside| say_by(journal, level, said, aside));
}

/// As `say` does, with `aside` where standard error would be, so
/// what a refused line comes to can be read.
pub fn say_by<W: Write + AsFd>(journal: &Path, level: u8, said: &str, aside: &mut Aside<W>) {
    if send(journal, &fields(level, said)).is_err() {
        aside.say(&line(level, said));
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
