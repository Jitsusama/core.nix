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

/// What opens the engine's count of what it left out.
const LEFT_OUT: &str = " (cut ";

/// The most bytes a cut field spends on what isn't its own words:
/// two pairs of quotes, and between them the engine's count of the
/// bytes left out, of the 64 KiB an ask's file may hold. Worked
/// from the count's own words: a number set by hand beside them was
/// held to nothing they came to (a council, 2026-12-13).
const MOST_MARK: usize = 4 + LEFT_OUT.len() + "65536 bytes) ".len();

/// The least bytes a word of a command is said in where it is cut:
/// enough that its mark leaves some of each of its ends, and little
/// enough that sixteen words each cut to it stand in a command's
/// share.
const EDGE: usize = 56;

/// What follows a command that was cut, before the start of the
/// hash its reading says of it whole.
const HASH_OF: &str = " (cut: its ASK_ARGV_HASH begins ";

/// How many characters of that hash are said: half of it. At a
/// quarter, an asker who wrote two commands could find a pair cut
/// to the same words whose lines read alike to the byte in the
/// hours one machine takes; at half that is past any asker's reach
/// (a council, 2026-12-13).
const HASHED: usize = 32;

// A cut word's least leaves each of its ends, once its mark is
// taken off, the ten bytes the longest escape of one character
// comes to: held only to be more than the mark, a least lowered
// again would have said nothing of a word of such characters, and
// passed (a council, 2026-12-13). And a command's share holds its
// brackets, its hash, a count of words left out, and sixteen words
// each cut to the least with what stands between them: a command
// of sixteen words is said in every one.
const _: () = assert!(
    (EDGE - MOST_MARK) / 2 >= 10
        && MOST_COMMAND >= 2 + HASH_OF.len() + HASHED + 1 + MOST_MARK + 16 * (EDGE + 2),
    "a cut word's least keeps too little of its ends, or sixteen of them pass a command's share"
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
    format!("{LEFT_OUT}{count} {what}{plural}) ")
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
/// other. It is what the standard library escapes a character as,
/// less the backslash it lays before an apostrophe, and knows its
/// own length, so a field is counted without being written.
fn spelt(one: char) -> std::iter::Skip<std::char::EscapeDefault> {
    one.escape_default().skip(usize::from(one == '\''))
}

/// `said` in quotes, each of its characters spelt.
fn in_quotes(said: &str) -> String {
    let mut whole = String::with_capacity(said.len() + 2);
    whole.push('"');
    whole.extend(said.chars().flat_map(spelt));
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

/// Which words of a command past its share are said, and the bytes
/// they come to at the least each can be said in, with what stands
/// between them: a comma and a space between two words said, and
/// the engine's count in place of each run left out. A count is
/// held here at the length of the count of every word, which no
/// run's own passes.
struct Taken {
    said: Vec<bool>,
    spent: usize,
    /// The bytes of such a count, with no space about it.
    count: usize,
}

impl Taken {
    /// No word of `words` said: one count, against both brackets.
    fn none(words: usize) -> Taken {
        let count = left_out(words, "word").trim().len();
        Taken {
            said: vec![false; words],
            spent: count,
            count,
        }
    }

    /// What the line comes to with word `at` said too, in `bytes`.
    /// Worked from what stands on each side of it, so the count of
    /// a run is paid for where a run is made and given back where
    /// its last word is said: kept back for every word alike, a
    /// word that would have closed its run was counted out in more
    /// bytes than it is said in (a council, 2026-12-13).
    fn with(&self, at: usize, bytes: usize) -> usize {
        let left = at.checked_sub(1).map(|at| self.said[at]);
        let right = self.said.get(at + 1).copied();
        let said = |side: Option<bool>| usize::from(side == Some(true));
        match (left, right) {
            // It parts a run in two: a count more, and a space on
            // each side of the word.
            (Some(false), Some(false)) => self.spent + bytes + self.count + 2,
            // It shortens a run: a comma and a space after a word
            // said, or the count's space at a bracket.
            (Some(false), other) | (other, Some(false)) => self.spent + bytes + 1 + said(other),
            // It was a run by itself, whose count goes.
            _ => self.spent + bytes + said(left) + said(right) - self.count,
        }
    }

    /// Says the words of `those`, which stand in a command's order,
    /// from the two ends of them in turn, each at its `least`, for
    /// as long as the next from either end fits in `room`. `ends`
    /// counts those said from each end, and a later pass over the
    /// same words goes on from it.
    fn pass(&mut self, those: &[usize], least: &[usize], ends: &mut (usize, usize), room: usize) {
        loop {
            let before = ends.0 + ends.1;
            for from_start in [true, false] {
                if ends.0 + ends.1 == those.len() {
                    return;
                }
                let next = if from_start {
                    those[ends.0]
                } else {
                    those[those.len() - 1 - ends.1]
                };
                let with = self.with(next, least[next]);
                if with <= room {
                    self.said[next] = true;
                    self.spent = with;
                    if from_start {
                        ends.0 += 1;
                    } else {
                        ends.1 += 1;
                    }
                }
            }
            if ends.0 + ends.1 == before {
                return;
            }
        }
    }
}

/// Which of a command's `words`, each as it is written in quotes,
/// are said in `room` bytes. Every one, where each fits at the
/// least it can be said in: whole where it is short, and a cut
/// word's least where it is long. Past that they are taken in three
/// passes, each from the two ends in turn: the short ones, in half
/// of the room at most where the command has a long one; the long
/// ones, each at its least; and the short ones again, in what the
/// long ones taken leave once each is said whole.
///
/// Taken by place alone, a long word at its least before a short
/// one past it was weighed, sixteen long words spent the room and
/// the program between them was counted out. Short ones first with
/// no bound would turn that round: a few hundred of them would
/// count out a script whole. So neither kind has more than half
/// while the other waits (a council, 2026-12-13). Enough short
/// words still push a word off the line: a line that is bounded
/// can't say them all, and which it says is its asker's to place.
fn taken(words: &[String], room: usize) -> Vec<bool> {
    let least: Vec<usize> = words.iter().map(|word| word.len().min(EDGE)).collect();
    if least.iter().sum::<usize>() + 2 * words.len().saturating_sub(1) <= room {
        return vec![true; words.len()];
    }
    let (short, long): (Vec<usize>, Vec<usize>) =
        (0..words.len()).partition(|&at| words[at].len() <= EDGE);
    let mut taken = Taken::none(words.len());
    let mut ends = (0, 0);
    let half = if long.is_empty() { room } else { room / 2 };
    taken.pass(&short, &least, &mut ends, half);
    taken.pass(&long, &least, &mut (0, 0), room);
    let whole: usize = long
        .iter()
        .filter(|&&at| taken.said[at])
        .map(|&at| words[at].len() - EDGE)
        .sum();
    if taken.spent + whole <= room {
        taken.pass(&short, &least, &mut ends, room - whole);
    }
    taken.said
}

/// The most bytes each of the words that come to `lengths` in
/// quotes is said in, for all of them to come to `room` at most:
/// the level they share alike, and its own length for a word the
/// level's remainder covers, the shortest first. Cut to the level,
/// a word three bytes over it lost twenty to its mark with fifteen
/// of the remainder unspent (a council, 2026-12-13).
fn shares(lengths: &[usize], room: usize) -> Vec<usize> {
    let level = level(lengths.iter().copied(), room);
    let mut spare = room.saturating_sub(lengths.iter().map(|length| level.min(*length)).sum());
    let mut over: Vec<usize> = (0..lengths.len())
        .filter(|&at| lengths[at] > level)
        .collect();
    over.sort_by_key(|&at| lengths[at]);
    let mut most = vec![level; lengths.len()];
    for at in over {
        let more = lengths[at] - level;
        if more > spare {
            break;
        }
        spare -= more;
        most[at] = lengths[at];
    }
    most
}

/// The most bytes each of the words that come to `lengths` in
/// quotes is said in, for all of them to come to `room` at most:
/// one that comes to no more is said whole, and what the whole ones
/// leave is shared alike by the rest.
fn level(lengths: impl Iterator<Item = usize>, room: usize) -> usize {
    let mut lengths: Vec<usize> = lengths.collect();
    lengths.sort_unstable();
    let mut left = room;
    for (at, length) in lengths.iter().enumerate() {
        let share = left / (lengths.len() - at);
        if *length > share {
            return share;
        }
        left -= length;
    }
    // Every word is whole, and any level says the same line: what
    // the words leave of the room covers each one over it, which
    // `shares` then says whole. So no case can hold this number.
    room
}

/// A command as such a line says it: each of its words in quotes,
/// in `most` bytes at most. Past that, the words said are those
/// `taken` names, each at the least it can be said in: whole where
/// it is short, and a long one cut as a field is to a cut word's
/// least. The engine says, in the place of each run of words left
/// out, how many they were. What the words said leave of the share
/// is then theirs: one that fits under the level they share alike
/// is said whole, each longer is cut to that level, and what the
/// sharing leaves over says whole the shortest it covers. So a
/// short word is never cut, and a command whose words all fit at
/// their least, as one of sixteen words does whatever their
/// lengths, is said in every word. A share under what its
/// brackets, its hash and a count come to is passed, no word said.
///
/// Kept by count, eight from each end, a command of seventeen words
/// lost its middle ones with most of its share unspent, the program
/// and its script among them where its asker laid short words about
/// them. And where a word was taken only whole, with room kept back
/// for two cut ones, a long word stopped its end: one on each side
/// of the program that runs had every word between them counted
/// out, and what was kept back stood unspent where the two cut ones
/// were short (two councils, 2026-12-13).
///
/// Sharing alike gave up what an earlier round had asked for, that
/// a script keep half of what is left whatever stands after it:
/// thirteen long words after a script leave some forty bytes of it
/// said. That is the price of saying every word of sixteen, and an
/// asker places what is kept of a script either way; the hash is
/// what ties the line to the whole.
///
/// A line that is bounded can't keep all of a command past it, and
/// what is kept is still its asker's to place. So a command that is
/// cut is followed by the start of the hash its reading says of it
/// whole, which tells it from any other command cut to the same
/// words, whoever wrote the two. It ties the line to that reading
/// once the ask is answered: an ask taken away unanswered has no
/// reading, and its line then names a hash the journal holds
/// nowhere else.
#[must_use]
pub fn command(argv: &[String], most: usize) -> String {
    let words: Vec<String> = argv.iter().map(|word| in_quotes(word)).collect();
    let whole = format!("[{}]", words.join(", "));
    if whole.len() <= most {
        return whole;
    }
    let hash = format!("{HASH_OF}{})", &reading::argv_hash(argv)[..HASHED]);
    let room = most.saturating_sub(2 + hash.len());
    // The line's pieces in order: a word said, by its place, or the
    // count of a run left out.
    let mut pieces: Vec<Result<usize, usize>> = Vec::new();
    for (at, said) in taken(&words, room).into_iter().enumerate() {
        match (said, pieces.last_mut()) {
            (true, _) => pieces.push(Ok(at)),
            (false, Some(Err(count))) => *count += 1,
            (false, _) => pieces.push(Err(1)),
        }
    }
    // A comma and a space stand between two words, and a space
    // alone between a word and a count: against a bracket a count
    // has none.
    let join = |before: usize| match (pieces[before], pieces[before + 1]) {
        (Ok(_), Ok(_)) => ", ",
        _ => " ",
    };
    let counted = |count: usize| left_out(count, "word").trim().to_owned();
    let joins: usize = (0..pieces.len().saturating_sub(1))
        .map(|before| join(before).len())
        .sum();
    let counts: usize = pieces
        .iter()
        .copied()
        .filter_map(Result::err)
        .map(|count| counted(count).len())
        .sum();
    let lengths: Vec<usize> = pieces
        .iter()
        .copied()
        .filter_map(Result::ok)
        .map(|at| words[at].len())
        .collect();
    let mut most_of = shares(&lengths, room.saturating_sub(joins + counts)).into_iter();
    let mut line = String::from("[");
    for (nth, piece) in pieces.iter().enumerate() {
        if nth > 0 {
            line.push_str(join(nth - 1));
        }
        match piece {
            Ok(at) => line.push_str(&quoted(&argv[*at], most_of.next().unwrap_or(EDGE))),
            Err(count) => line.push_str(&counted(*count)),
        }
    }
    format!("{line}]{hash}")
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
