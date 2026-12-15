//! Where the reading of the samples file stopped, and what the file is
//! known by at the next pass: how the last line read that says
//! something opens, and the byte it begins at. A file not known is
//! begun again, and what keeps one begun again from counting twice is
//! not kept here: it is the last sample counted, which `take` passes
//! over every sample no later than. So the pass that forgets where a
//! reading stopped says so, and what of the last sample stands, before
//! it forgets: stopped between the two, a watch says it again at its
//! next pass, where forgetting first would have said it never. So too
//! while the history can't be written: the place stays kept, and each
//! pass says it again above the line of its own failing. That line
//! claims no count: the pass that says it may take nothing, and the
//! one that reads the file may have another clock. The count is said
//! by the pass that makes it ([`first_taken`]).

use super::{ANEW, LAST, LINE, LINE_AT, LINES_UNREAD, OPENING, READ, Sample, is_ahead, parse, sql};
use crate::history::History;
use std::fmt::Write as _;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

/// `bytes` as hex, so the opening of a line that's no text is kept too.
fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut said, byte| {
        let _ = write!(said, "{byte:02x}");
        said
    })
}

/// Keeps where the reading stopped, past `taken` read from `read` on,
/// and how the last line of it that says something opens and where, to
/// know the file by at the next pass. A blank line opens as every
/// blank line does, and kept as the opening it knew a file by a
/// newline, so a file written anew with a line ending at that byte was
/// taken for the one read. So where `taken` is blank throughout, what
/// the file is known by stays as the pass found it, which it had just
/// held the file to ([`read_to`]), and only the place moves. A file
/// blank from its start has nothing else to be known by, and the last
/// line of it is kept as it is. `taken` holds a byte at least: `take`
/// goes on only past a line's end or with a pass filled by a byte or
/// more.
pub(super) fn stopped(history: &History, taken: &[u8], read: u64) -> Result<(), String> {
    let whole = taken.len();
    let bytes = |count: usize| read + u64::try_from(count).unwrap_or(0);
    let says = match taken.trim_ascii_end().len() {
        0 if read > 0 => return history.set_meta(READ, &bytes(whole).to_string()),
        0 => whole - 1,
        says => says,
    };
    let ended = taken[..says].iter().rposition(|byte| *byte == b'\n');
    let begins = ended.map_or(0, |end| end + 1);
    let opening = hex(&taken[begins..whole.min(begins + OPENING)]);
    history.set_meta(LINE, &opening)?;
    history.set_meta(LINE_AT, &bytes(begins).to_string())?;
    history.set_meta(READ, &bytes(whole).to_string())
}

/// Forgets how far the file was read and how many of its lines didn't
/// read, as for one gone, emptied or written anew: the count is of the
/// file as it stands, and one written again as it was is read again,
/// the last sample counted passing over what it counted before. It
/// writes only what isn't so yet, since a file that stays away is met
/// every pass.
pub(super) fn anew(history: &History) -> Result<(), String> {
    for key in [LINES_UNREAD, READ] {
        if history.meta(key).as_deref() != Some("0") {
            history.set_meta(key, "0")?;
        }
    }
    Ok(())
}

/// How far into `file`, `length` bytes long, was read before: nothing
/// where the last line read no longer opens, where it began, as it did
/// then, as in a file cut short or written anew; where how it opened
/// isn't kept, which is all a file is known by; or where either place
/// is kept past the file's end. No place past the end is sought: most
/// read nothing there and began the file again all the same, but one
/// past what a seek takes failed the pass, and every pass after.
pub(super) fn read_to(
    history: &History,
    file: &mut std::fs::File,
    length: u64,
) -> std::io::Result<u64> {
    let kept = |key: &str| {
        history
            .meta(key)
            .and_then(|value| value.parse::<u64>().ok())
    };
    let within = |place: &u64| *place <= length;
    let places = (kept(READ).filter(within), kept(LINE_AT).filter(within));
    let opening = history.meta(LINE).filter(|kept| !kept.is_empty());
    let ((Some(read), Some(at)), Some(opening)) = (places, opening) else {
        return Ok(0);
    };
    let mut there = vec![0; opening.len() / 2];
    file.seek(SeekFrom::Start(at))?;
    let same = file.read_exact(&mut there).is_ok() && hex(&there) == opening;
    Ok(if same && at < read { read } else { 0 })
}

/// How a file read before came to have its place forgotten.
#[derive(Clone, Copy)]
pub(super) enum Left {
    /// It is there and the history doesn't know it: cut short, written
    /// anew, or what it is known by not kept.
    Unknown,
    /// It is there and holds nothing.
    Empty,
    /// It isn't there.
    Gone,
}

/// What of the last sample counted stands in the history, which is all
/// that keeps a file read again from counting twice.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Mark {
    /// One is kept that reads, stamp and all: no sample at or before
    /// it is counted again.
    Stands,
    /// One is kept that reads and is stamped ahead of the clock: a
    /// reading from the file's start passes over every line the file
    /// has held whole since it began (`took`), so nothing of that is
    /// counted, twice or once, by a pass whose clock is behind the
    /// stamp. Each pass of such a
    /// reading judges by its own clock: with the stamp no longer ahead
    /// it [`Self::Stands`].
    Ahead,
    /// None is kept that reads, so what was counted before is counted
    /// again from a file that still holds it: one kept that is no
    /// sample, or whose stamp is no time, or none kept though hours
    /// counted are. `take` makes none such; it comes of a history
    /// written by other hands.
    Unread,
    /// None is kept and no hour is, so no span is counted that could
    /// be again: a pass keeps a last sample with the first it takes.
    Never,
}

impl Mark {
    /// The mark as `history` keeps it at `now`. No last sample kept
    /// isn't taken for nothing counted: the hours are asked
    /// ([`hours_kept`]), and hours that can't be asked are taken for
    /// kept. The mark only words a line, so asking it fails no pass:
    /// on main a file gone under hours unread failed its pass here,
    /// before the place was forgotten, where it had answered nothing
    /// taken (round 000422, F14).
    fn of(history: &History, now: f64) -> Self {
        let Some(line) = history.meta(LAST) else {
            let never = hours_kept(history).is_ok_and(|kept| !kept);
            return if never { Self::Never } else { Self::Unread };
        };
        let last = serde_json::from_str::<Sample>(&line).ok();
        match last.and_then(|last| parse(&last.at)) {
            Some(at) if is_ahead(at, now) => Self::Ahead,
            Some(_) => Self::Stands,
            None => Self::Unread,
        }
    }

    /// What it says of a second count as a place is forgotten,
    /// however the file left. The pass that says it may count nothing:
    /// the file is empty or gone, or holds no whole line yet, or can't
    /// be read. So a second count is said as what comes if the file
    /// holds what was counted; and under a stamp ahead, what holds
    /// whichever clock the pass that reads the file has: still ahead,
    /// it passes over every line the file has held whole since that
    /// reading began, which a file met shorter part-way lessens (round
    /// 000440, F5), and no longer ahead, over every sample no later
    /// than it. Said of a
    /// file there as fact, a pass that took no line claimed a count,
    /// and a later pass's clock counted what it said wouldn't be
    /// (round 000432, F5, F2). Said without the length the reading
    /// begins at, it claimed what a file gains past that length, which
    /// is counted as the stamp is let go ([`Unmarked::LetGo`]; round
    /// 000435, F2).
    fn says(self) -> &'static str {
        match self {
            Self::Stands => "no sample at or before the last one counted is counted again",
            Self::Ahead => {
                "the last sample counted is stamped ahead of the clock, so a reading from \
                 the file's start passes over every line the file has held whole since \
                 that reading began while the stamp stays ahead, and over every sample at \
                 or before it once it no longer is"
            }
            Self::Unread => {
                "no last sample counted is kept that reads, so a span counted before is \
                 counted again if the file read from its start holds it"
            }
            Self::Never => "no sample was counted before, so none is counted again",
        }
    }
}

/// Whether the history keeps an hour counted, which with no last
/// sample kept is a history other hands wrote: a file read from its
/// start is then counted over the hours kept.
///
/// # Errors
///
/// When the hours can't be read.
fn hours_kept(history: &History) -> Result<bool, String> {
    let any = "SELECT EXISTS (SELECT 1 FROM rent_seen)";
    history.db.query_row(any, [], |row| row.get(0)).map_err(sql)
}

/// How each line the journal is told of the samples file opens: as no
/// line of a pass that failed does, nor as part of one, so a search
/// of the journal for either finds none of the other.
pub(super) const OPENS: &str = "the machines' samples file ";

/// What the journal is told of `samples` as the place its reading had
/// stopped at, `place` bytes in, is forgotten.
pub(super) fn said(place: u64, how: Left, mark: Mark, samples: &Path) -> String {
    let (what, next) = match how {
        Left::Unknown => (
            "is read again from its start",
            "it was cut short or written anew, or the history doesn't know it",
        ),
        Left::Empty => ("is empty", "what it gains is read from its start"),
        Left::Gone => ("is gone", "if it comes back it is read from its start"),
    };
    format!(
        "{OPENS}{} {what}, where its reading had stopped {place} bytes in: {next}; {}",
        samples.display(),
        mark.says()
    )
}

/// Why a first sample is taken with no last sample in hand where one
/// was counted before, so that what follows it may be counted again.
#[derive(Clone, Copy)]
pub(super) enum Unmarked {
    /// No last sample counted is kept that reads, though hours counted
    /// may be.
    Unread,
    /// The last sample counted is stamped ahead of the clock and was
    /// let go, for a line past the length the file had as its reading
    /// from the start began (`took`).
    LetGo,
}

/// Why a first sample taken may count again what was counted before
/// with nothing let go, if it may: no last sample counted is kept that
/// reads. The pass that takes that sample says so ([`first_taken`]), as it takes
/// it, whatever place it reads from: the one that forgot a place
/// could say only what would come. Asked as the place was looked for,
/// or once a line of any kind was held, it spoke on passes that
/// counted nothing, as of a file holding no whole line yet, or a
/// first line that is no sample, and was then silent on the pass that
/// counted (rounds 000422, F1; 000432, F9). So it is said once, by
/// the pass that keeps a last sample that reads, and again only while
/// the history can't be written.
pub(super) fn unmarked(history: &History, now: f64) -> Option<Unmarked> {
    (Mark::of(history, now) == Mark::Unread).then_some(Unmarked::Unread)
}

/// Where a first sample taken lies against what the file has held
/// since its reading from the start began: the length it had then, or
/// the least it was met at since (`took`). That is all that may be
/// read a second time.
#[derive(Clone, Copy)]
pub(super) enum Lies {
    /// Within it, of so many bytes: what follows up to there may have
    /// been counted before.
    Within(u64),
    /// Past it: what follows was written since the file was met so,
    /// and is read once. A
    /// writer that writes again what it wrote before isn't known of,
    /// so what follows may hold what was counted all the same: a
    /// file written anew with what it held, met whole at a line's
    /// end, or one cut and grown again inside the reading, whose
    /// length kept was lowered as it was met short (`took`).
    Past,
    /// The history keeps no such length, so which isn't known.
    Unknown,
}

impl Lies {
    /// Where a sample whose line `begins` so many bytes in lies against
    /// `held`, the bytes the file has held since its reading from the
    /// start began, if the history keeps them.
    pub(super) fn of(held: Option<u64>, begins: u64) -> Self {
        match held {
            Some(held) if begins < held => Self::Within(held),
            Some(_) => Self::Past,
            None => Self::Unknown,
        }
    }
}

/// What the journal is told as a first sample of `samples` is taken,
/// `at` bytes in, with no last sample in hand, and `why`. The span up
/// to it is lost wherever it lies. What is counted again turns on
/// where: the byte alone doesn't tell, since a reading from the start
/// goes on over passes and a sample past a place kept may lie within
/// it (round 000440, F14, F10). So the line says which the pass knows
/// ([`Lies`]), and claims a second count only within what the file
/// has held since that reading began: past it, as at a clock put right
/// over a file only added to, it says what follows was written since
/// (F7), and what the length can't tell, that a writer may have
/// written again what was counted. Said as gained since alone, the
/// line told its reader nothing was counted twice of a file written
/// anew with what it held and met at a line's end, which is how a
/// writer that ends each line as it writes is mostly met (round
/// 000448, F5, F14, F1). Said as past all the file has held, it was
/// untrue of a file cut and grown again inside the reading, which
/// held that byte as the reading began: the length is the least the
/// file was met at, and the line says that (round 000454, F21, F2).
pub(super) fn first_taken(samples: &Path, (at, lies): (u64, Lies), why: Unmarked) -> String {
    let why = match why {
        Unmarked::Unread => "no last sample counted is kept that reads",
        Unmarked::LetGo => "the last sample counted, stamped ahead of the clock, is let go",
    };
    let after = match lies {
        Lies::Within(held) => format!(
            "it lies within the {held} bytes the file has held since its reading from the \
             start began, so any span after it that was counted before is counted again"
        ),
        Lies::Past => "it lies past the least the file has been met holding since its \
                       reading from the start began, so what follows it was written since, \
                       and is counted again only if the writer wrote again what was \
                       counted before"
            .to_owned(),
        Lies::Unknown => "any span after it that was counted before is counted again".to_owned(),
    };
    format!(
        "{OPENS}{} has a sample taken {at} bytes in where {why}: the span up to it isn't \
         counted, and {after}",
        samples.display()
    )
}

/// Lowers the length kept of the reading of `samples` from its start
/// to the `length` the file is met at, where that is shorter, since
/// under the old one what the file gains would be passed over until
/// it grew back past it. Where that reading goes on, `read` bytes in,
/// `say` is told from what to what: the pass that meets the file
/// short is the only one that knows it was cut, and the line of a
/// first sample taken past the lowered length reads as a healthy
/// recovery's does (round 000454, F21). A reading that begins again
/// says its own line ([`said`]) and keeps the length it then has.
///
/// The length it is lowered from is the one last kept, which only at
/// a first cut is the one the reading began over, so the line says
/// it as held to. What comes of the cut turns on what of the last
/// sample stands at `now`, as the line of a place forgotten says it
/// ([`Mark::says`]): under one that stands nothing past the cut is
/// counted twice, and said as «may be one counted before» whatever
/// stood, the line warned of a count that state rules out. Under a
/// stamp ahead it is the lowered length that lets the stamp go, by
/// where a line ends (`took`), and the line says that (round 000457,
/// F1, F2, F8). Under none kept that reads the reading goes on from
/// where it stopped, so a second count turns on what the file holds
/// past there, where the words of a place forgotten spoke of a
/// reading from the file's start that this pass doesn't make (round
/// 000459, F13). It is said once the lowered length is kept, so a
/// pass whose history can't be written says nothing and fails, and
/// the pass that keeps it says it (F9).
pub(super) fn met_short(
    history: &History,
    (samples, now): (&Path, f64),
    (length, read): (u64, u64),
    say: &mut dyn FnMut(String),
) -> Result<(), String> {
    let kept = history.meta(ANEW).and_then(|kept| kept.parse::<u64>().ok());
    let Some(until) = kept.filter(|until| length < *until) else {
        return Ok(());
    };
    history.set_meta(ANEW, &length.to_string())?;
    if read != 0 {
        let comes = match Mark::of(history, now) {
            Mark::Ahead => format!(
                "the last sample counted is stamped ahead of the clock: while it stays \
                 ahead it is let go for the first line that ends past {length} bytes, so \
                 a sample on that line or after may be one counted before"
            ),
            Mark::Unread => "no last sample counted is kept that reads, so a span counted \
                             before is counted again if the file holds it past where its \
                             reading stopped"
                .to_owned(),
            mark => mark.says().to_owned(),
        };
        say(format!(
            "{OPENS}{} is met holding {length} bytes, fewer than the {until} its reading \
             from the start was last held to: it was cut short or written anew inside \
             that reading; {comes}",
            samples.display()
        ));
    }
    Ok(())
}

/// Forgets where the reading of `samples` stopped ([`anew`]), having
/// told `say` so first where it had stopped past the file's start
/// ([`said`]): once the forgetting is kept, since the place it names
/// is then forgotten, and at each pass until it is. Nothing is said of
/// a file never read past its start, which every pass before a first
/// line is, nor of a place kept as no number.
pub(super) fn forget(
    history: &History,
    how: Left,
    (samples, now): (&Path, f64),
    say: &mut dyn FnMut(String),
) -> Result<(), String> {
    let place = history.meta(READ).and_then(|kept| kept.parse::<u64>().ok());
    if let Some(place) = place.filter(|place| *place > 0) {
        say(said(place, how, Mark::of(history, now), samples));
    }
    anew(history)
}

/// Where a pass goes on from in `file`, `length` bytes long
/// ([`read_to`]); where that is its start the history is made to say
/// so, and `say` told if the file was read further before
/// ([`forget`]).
pub(super) fn resumed(
    history: &History,
    file: &mut std::fs::File,
    length: u64,
    (samples, now): (&Path, f64),
    say: &mut dyn FnMut(String),
) -> Result<u64, String> {
    let read = read_to(history, file, length)
        .map_err(|error| format!("{}: {error}", samples.display()))?;
    if read == 0 {
        let how = if length == 0 {
            Left::Empty
        } else {
            Left::Unknown
        };
        forget(history, how, (samples, now), say)?;
    }
    Ok(read)
}
