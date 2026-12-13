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
//! is where a line goes that the journal couldn't be told, by a write
//! that can't wait (`aside`).

use std::os::fd::AsFd;
use std::os::unix::net::UnixDatagram;
use std::path::Path;

use crate::aside::{self, Aside};
use crate::reading;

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
/// what was done, and the words between the four. The engine holds
/// the words it writes to this, where they are written: a number
/// set by hand against words kept elsewhere let a word more on the
/// line pass the build and put the line's own cut inside its last
/// field (a council, 2026-12-13).
pub const MOST_WORDS: usize = 128;

// The four shares and the engine's words stand inside a line's most,
// so the line's own cut reaches none of them.
const _: () = assert!(
    MOST_SESSION + MOST_ITEM + MOST_COMMAND + MOST_PLACE + MOST_WORDS <= MOST,
    "the four fields' shares and the engine's words come to more than a line's most"
);

/// What ends a line that was cut.
const CUT: &str = " (cut)";

/// The most bytes kept of the name an ask gives its value, where a
/// refusal says it: a name that may carry one is 64 bytes at most.
pub const MOST_NAME: usize = 128;

/// More than the bytes a cut field spends on what isn't its own
/// words: two pairs of quotes, and between them the engine's count
/// of the bytes left out, of the 64 KiB an ask's file may hold.
const MOST_MARK: usize = 24;

/// The least bytes a word of a command is said in where it is cut:
/// enough that its mark leaves some of each of its ends.
const EDGE: usize = 64;

/// What follows a command that was cut, before the start of the
/// hash its reading says of it whole.
const HASH_OF: &str = " (cut: its ASK_ARGV_HASH begins ";

/// How many characters of that hash are said.
const HASHED: usize = 16;

// A cut word's least is more than its mark, and a command's share
// holds its brackets, its hash, the count of the words left out and
// the two words cut beside that count.
const _: () = assert!(
    EDGE > MOST_MARK && MOST_COMMAND > 2 + HASH_OF.len() + HASHED + 1 + MOST_MARK + 2 * EDGE,
    "a command's share leaves a word cut at either end of what it drops no more than its mark"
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

/// One character of an asker's as a line says it inside quotes:
/// itself where it is a printable character of ASCII other than a
/// quote and a backslash, and an escape that names it otherwise.
/// Written as itself, a character that only looks like a quote had
/// what followed it read, by eye, as the engine's own words, and one
/// that draws as nothing pushed the rest off the row (a council,
/// 2026-12-13). A path in letters outside ASCII pays for that: it
/// is said, and never shown. Both the count of a field's bytes and
/// the writing of them go by this alone, so neither can pass the
/// other.
fn spelt(one: char) -> String {
    if one == '\'' {
        one.to_string()
    } else {
        one.escape_default().to_string()
    }
}

/// `said` in quotes, each of its characters spelt.
fn in_quotes(said: &str) -> String {
    let mut whole = String::with_capacity(said.len() + 2);
    whole.push('"');
    for one in said.chars() {
        whole.push_str(&spelt(one));
    }
    whole.push('"');
    whole
}

/// How many bytes `chars`, a run of characters from one end of a
/// field, come to before they would be written, in quotes, in more
/// than `room` bytes.
fn within(chars: impl Iterator<Item = char>, room: usize) -> usize {
    let mut kept = 0;
    let mut spent = 0;
    for one in chars {
        spent += spelt(one).len();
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
/// each character that isn't plain written as an escape, nothing of
/// the asker's stands outside a pair of quotes or reads as one, and
/// what does is the engine's (two councils, 2026-12-13).
///
/// Past its most, its start and its end are kept, each in quotes of
/// its own, and the engine says between them how many bytes it left
/// out: a cut that kept the start alone let the asker choose what
/// the journal held of a command by what it put first, and kept
/// nothing of what tells one tree from another. The ends are given
/// what the mark between them leaves, at its real length: kept back
/// at a length no mark comes to, a field a byte past its most lost
/// forty to save one (a council, 2026-12-13). A most under a mark's
/// own length is passed, the two ends said empty.
#[must_use]
pub fn quoted(said: &str, most: usize) -> String {
    let whole = in_quotes(said);
    if whole.len() <= most {
        return whole;
    }
    // No count of the bytes left out is longer than that of them all.
    let mark = 4 + left_out(said.len(), "byte").len();
    let room = most.saturating_sub(mark);
    let head = within(said.chars(), room - room / 2);
    let tail = within(said[head..].chars().rev(), room / 2);
    format!(
        "{}{}{}",
        in_quotes(&said[..head]),
        left_out(said.len() - head - tail, "byte"),
        in_quotes(&said[said.len() - tail..])
    )
}

/// How many of `words` are said whole from the start, and from the
/// end, in `room` bytes, and what they come to with what stands
/// between words: one is taken from each end in turn while it fits,
/// and an end whose next doesn't fit takes no more.
fn whole_ends(words: &[String], room: usize) -> (usize, usize, usize) {
    let (mut front, mut back, mut spent) = (0, 0, 0);
    loop {
        let before = front + back;
        for from_start in [true, false] {
            if front + back == words.len() {
                break;
            }
            let next = if from_start {
                front
            } else {
                words.len() - 1 - back
            };
            if spent + words[next].len() + 2 <= room {
                spent += words[next].len() + 2;
                if from_start {
                    front += 1;
                } else {
                    back += 1;
                }
            }
        }
        if front + back == before {
            return (front, back, spent);
        }
    }
}

/// What each of two words cut side by side is held to, of `room`
/// bytes between them, where they come to `first` and `last` in
/// quotes: one that fits in half is said whole and the other given
/// the rest, and neither fitting, each has half.
const fn two_shares(first: usize, last: usize, room: usize) -> (usize, usize) {
    let half = room / 2;
    if first <= half {
        (first, room - first)
    } else if last <= half {
        (room - last, last)
    } else {
        (room - half, half)
    }
}

/// A command as such a line says it: each of its words in quotes,
/// in `most` bytes at most. Past that, words are said whole from
/// its start and its end in turn for as long as they fit, with room
/// kept for two cut ones. Of the words between, one alone is cut as
/// a field is, to all that is left; of more, the first and the last
/// are cut so, and the engine says between them how many it left
/// out. So a word is left out only where the room is gone, and a
/// short word is never cut to make room for a long one. Kept by
/// count, eight from each end, a command of seventeen words lost
/// its middle ones with most of its share unspent, the program and
/// its script among them where its asker laid short words about
/// them (a council, 2026-12-13).
///
/// A line that is bounded can't keep all of a command past it, and
/// what is kept is still its asker's to place. So a command that is
/// cut is followed by the start of the hash its reading says of it
/// whole, which ties the line to that reading and tells it from any
/// other command cut to the same words.
#[must_use]
pub fn command(argv: &[String], most: usize) -> String {
    let words: Vec<String> = argv.iter().map(|word| in_quotes(word)).collect();
    let whole = format!("[{}]", words.join(", "));
    if whole.len() <= most {
        return whole;
    }
    let hash = format!("{HASH_OF}{})", &reading::argv_hash(argv)[..HASHED]);
    let room = most.saturating_sub(2 + hash.len());
    // No count of the words left out is longer than that of them all.
    let kept_back = 2 * EDGE + left_out(argv.len(), "word").len();
    let (front, back, spent) = whole_ends(&words, room.saturating_sub(kept_back));
    let left = room - spent;
    let mut said: Vec<&str> = words[..front].iter().map(String::as_str).collect();
    let between = match &argv[front..argv.len() - back] {
        [] => None,
        [one] => Some(quoted(one, left)),
        [first, rest @ .., last] => {
            let gap = if rest.is_empty() {
                ", ".to_owned()
            } else {
                left_out(rest.len(), "word")
            };
            let (head, tail) = two_shares(
                words[front].len(),
                words[argv.len() - 1 - back].len(),
                left.saturating_sub(gap.len()),
            );
            Some(format!(
                "{}{gap}{}",
                quoted(first, head),
                quoted(last, tail)
            ))
        }
    };
    said.extend(between.as_deref());
    said.extend(words[argv.len() - back..].iter().map(String::as_str));
    format!("[{}]{hash}", said.join(", "))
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
    fields_of("secret-asks", level, said)
}

/// Such fields in the name of `program`, for a line another daemon
/// sends by this door.
#[must_use]
pub fn fields_of(program: &str, level: u8, said: &str) -> String {
    format!(
        "PRIORITY={level}\nSYSLOG_IDENTIFIER={program}\nMESSAGE={}\n",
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
/// and the count said with the next that either takes. A line the
/// journal takes with nothing counted touches no lock, so one
/// thread saying a line aside holds up no line the journal would
/// take (a council, 2026-12-13).
pub fn say(journal: &Path, level: u8, said: &str) {
    say_by(journal, level, said, aside::standard_error());
}

/// As `say` does, with `aside` where standard error would be, so
/// what a refused line comes to can be read.
pub fn say_by<W: AsFd>(journal: &Path, level: u8, said: &str, aside: &Aside<W>) {
    if send(journal, &fields(level, said)).is_ok() {
        aside.owed(journal);
    } else {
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
