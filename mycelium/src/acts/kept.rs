//! An act asked kept: what the node it was asked of writes down of
//! it, so the ask outlasts its asker, that asker's session and the
//! node starting again, and is asked of its machine until the act's
//! program has run to an end there.
//!
//! An act is asked once and never queued ([`super::Going`]), so one
//! whose machine is out of reach, runs the act for another or is of
//! an older build is lost with whoever asked it. Asked kept, the
//! node that takes the ask keeps it in a book of its own: one folder
//! beside the record of runs ([`kept_in`]), each ask under the
//! sixteen letters of its name, which is a laid run's in shape
//! ([`crate::run::laid::named`]) so an ask of one laid before reads
//! it. Its record (`.json`) says the act, its machine, its word,
//! who asks as the node proved them and how it went; its input
//! (`.in`) is the bytes it is fed at each asking; and what its
//! program wrote the last time it was asked (`.out`, and `.out.1`
//! before it) is kept as a laid run's is.
//!
//! This file is the book alone. What takes an ask into it and asks
//! its machine is the node's ([`crate::node`]).

use std::fs;
use std::io::{self, Write as _};
use std::os::unix::fs::DirBuilderExt as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::run::laid::{self, How};
use crate::wire::By;

/// The most acts asked kept a node keeps that have not ended.
pub const KEPT_MOST: usize = 64;

/// The most bytes the whole book takes of its disk, ended acts
/// counted: 1 GiB. One not ended counts as its input and all its
/// program may have kept of what it writes ([`SAID_KEPT`]), so the
/// book is held to this whatever the acts in it go on to write.
pub const KEPT_BYTES: u64 = 1 << 30;

/// The most bytes kept of what an act's program wrote: its newest 4
/// MiB, in two files of half that each.
pub const SAID_KEPT: u64 = 4 << 20;

/// The most bytes of why the book couldn't be written that its
/// refusal says, so the refusal stays a line.
const WHY_MOST: usize = 60;

/// How long what is kept of an act is kept past its end: seven days.
pub const KEPT_FOR: Duration = laid::KEPT_FOR;

/// The first wait before a machine that refused an act is asked it
/// again, which doubles with each refusal after.
pub const PACED_FIRST: Duration = Duration::from_secs(1);

/// The longest such wait.
pub const PACED_MOST: Duration = Duration::from_secs(30);

/// How often the links a node holds are looked at while an act
/// waits, so it is asked as one comes.
pub const LOOKS_EVERY: Duration = laid::LOOKS_EVERY;

/// The folder's name, beside the record of runs.
const FOLDER: &str = "acts-kept";

/// How an act asked kept ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ended {
    /// The second it ended, by the clock of the machine that keeps
    /// it.
    pub at: i64,
    /// The code its program ended with; none where it was taken
    /// back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i32>,
    /// What ended it: its program, or whoever took it back.
    pub how: How,
}

/// The record of an act asked kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    /// Its name: the machine that keeps it, a colon and its letters.
    pub name: String,
    /// The act, by the name its machine declares it under.
    pub act: String,
    /// The machine that runs the act.
    pub on: String,
    /// The one word it is asked with, where it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with: Option<String>,
    /// How many bytes it is fed, where it is fed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<u64>,
    /// Who asks, as the node that keeps it judged them.
    pub by: By,
    /// The session that asks, where the node proved one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    /// The address that session goes by.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// The hypha that session works on, as the node holds it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hypha: Option<String>,
    /// The hold the session asked in, where it asked at its worker
    /// socket: such an ask goes by the roads a worker's session
    /// asks an act by.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hold: Option<String>,
    /// The second it was kept, by this machine's clock.
    pub kept_at: i64,
    /// How often its machine was asked it.
    #[serde(default)]
    pub asks: u64,
    /// The refusal it waits on, in the refusing node's words, the
    /// newest; none before the first and once it ended.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// How many bytes its program wrote the last time it was asked.
    #[serde(default)]
    pub said: u64,
    /// How many of those, its first, are kept no longer.
    #[serde(default)]
    pub cut_bytes: u64,
    /// How it ended, once it has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<Ended>,
}

/// The one line an act asked kept is answered: its name, the act,
/// its machine and when it was kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeptAs {
    /// The name it is kept under.
    pub kept: String,
    /// The act.
    pub act: String,
    /// The machine that runs the act.
    pub on: String,
    /// The second it was kept, by the clock of the machine that
    /// keeps it.
    pub kept_at: i64,
}

/// The one line that says how an act asked kept stands: a laid
/// run's line ([`crate::wire::LaidStands`]) and, past it, the act,
/// its machine, its word, how often that machine was asked and what
/// it waits on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stands {
    /// Its name.
    pub name: String,
    /// The machine that keeps it.
    pub machine: String,
    /// `runs` until its program has run to an end or it was taken
    /// back, then `ended`.
    pub state: String,
    /// The second it was kept.
    pub began_at: i64,
    /// The second it ended.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<i64>,
    /// The code its program ended with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i32>,
    /// What ended it: `its own` or `asked`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub how: Option<String>,
    /// How many bytes its program wrote, kept or not.
    pub said: u64,
    /// How many of those, its first, are kept no longer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cut_bytes: Option<u64>,
    /// The act.
    pub act: String,
    /// The machine that runs the act.
    pub on: String,
    /// The word it is asked with, where it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with: Option<String>,
    /// How often its machine was asked it.
    pub asks: u64,
    /// The refusal it waits on, in the refusing node's words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// Where a node whose record of runs is `journal` keeps the acts
/// asked kept of it: the folder `acts-kept` beside it.
#[must_use]
pub fn kept_in(journal: &Path) -> PathBuf {
    journal.with_file_name(FOLDER)
}

/// The file of the act `letters` name in `book` whose name ends
/// `kind`.
fn file(book: &Path, letters: &str, kind: &str) -> PathBuf {
    book.join(format!("{letters}.{kind}"))
}

/// The record of the act `letters` name, or nothing where none is
/// kept or it doesn't read.
#[must_use]
pub fn record(book: &Path, letters: &str) -> Option<Kept> {
    let said = fs::read(file(book, letters, "json")).ok()?;
    serde_json::from_slice(&said).ok()
}

/// Writes `record` whole in the place of the one before, so a reader
/// finds one or the other and never a part.
///
/// # Errors
///
/// When the folder can't be written.
pub fn keep(book: &Path, letters: &str, record: &Kept) -> io::Result<()> {
    let new = file(book, letters, "json.new");
    let mut written = fs::File::create(&new)?;
    written.write_all(&serde_json::to_vec(record).map_err(io::Error::other)?)?;
    written.sync_all()?;
    fs::rename(new, file(book, letters, "json"))
}

/// The input the act `letters` name is fed, as it was kept.
///
/// # Errors
///
/// When it can't be read.
pub fn input(book: &Path, letters: &str) -> io::Result<Vec<u8>> {
    fs::read(file(book, letters, "in"))
}

/// Each act kept in `book`, by its letters, with its record and when
/// that was last written.
fn all(book: &Path) -> Vec<(String, Kept, SystemTime)> {
    let Ok(entries) = fs::read_dir(book) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let letters = name.strip_suffix(".json")?.to_owned();
            let written = entry.metadata().and_then(|one| one.modified()).ok()?;
            Some((record(book, &letters)?, letters, written))
        })
        .map(|(record, letters, written)| (letters, record, written))
        .collect()
}

/// Each act kept in `book` that has not ended, by its letters,
/// oldest first: what a node that starts takes up again.
#[must_use]
pub fn unended(book: &Path) -> Vec<String> {
    let mut unended: Vec<_> = (all(book).into_iter())
        .filter(|(_, record, _)| record.ended.is_none())
        .map(|(letters, record, _)| (record.kept_at, letters))
        .collect();
    unended.sort();
    unended.into_iter().map(|(_, letters)| letters).collect()
}

/// Lets go of all that is kept of the act `letters` name.
pub fn let_go(book: &Path, letters: &str) {
    for kind in ["json", "json.new", "in", "out", "out.1"] {
        let _ = fs::remove_file(file(book, letters, kind));
    }
}

/// Why a book has no place for one more act.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Full {
    /// It keeps [`KEPT_MOST`] that have not ended.
    Count,
    /// Those that have not ended leave too little of
    /// [`KEPT_BYTES`] for this one.
    Bytes,
}

/// What a node on `machine` answers an act asked kept that its book
/// has no place for, for `why`: each ends on the two ways its asker
/// has, taking one back and asking this one once.
#[must_use]
fn full(machine: &str, why: Full) -> String {
    let ways = "so this one isn't kept and nothing is asked: take one back with `mycelium \
                ran NAME --end`, or ask this one without `--kept`";
    match why {
        Full::Count => format!(
            "{machine} keeps {KEPT_MOST} acts asked kept that have not ended, the most it \
             keeps, {ways}"
        ),
        Full::Bytes => format!(
            "{machine} keeps acts asked kept in {KEPT_BYTES} bytes at the most, which those \
             not ended fill, {ways}"
        ),
    }
}

/// What a node on `machine` answers an act asked kept that it
/// couldn't write down, for `why`, of which the first
/// [`WHY_MOST`] bytes are said.
#[must_use]
fn unwritten(machine: &str, why: &io::Error) -> String {
    let why = why.to_string();
    let mut cut = why.len().min(WHY_MOST);
    while !why.is_char_boundary(cut) {
        cut -= 1;
    }
    format!(
        "{machine} couldn't write this act down, so it isn't kept and nothing is asked: \
         {}. Ask it without `--kept`, which asks it once and keeps nothing",
        why.get(..cut).unwrap_or_default()
    )
}

/// How many bytes the file of the act `letters` name in `book`
/// whose name ends `kind` takes, none where it isn't there.
fn bytes(book: &Path, letters: &str, kind: &str) -> u64 {
    fs::metadata(file(book, letters, kind)).map_or(0, |one| one.len())
}

/// Makes a place in `book` for one more act, fed `input` bytes:
/// each that ended more than [`KEPT_FOR`] ago is let go, and then
/// those that ended longest ago, one by one, while the book with
/// this act in it would pass [`KEPT_BYTES`]. One not ended is never
/// let go, and counts as its input and [`SAID_KEPT`], whatever its
/// program has written; an ended one as what is kept of it. A
/// record is written last as its act ends, so its age is how long
/// ago that was.
///
/// # Errors
///
/// When [`KEPT_MOST`] are kept that have not ended, or those leave
/// this one no place under [`KEPT_BYTES`].
fn place(book: &Path, input: u64) -> Result<(), Full> {
    let (mut unended, mut held, mut ended) = (0, input + SAID_KEPT, Vec::new());
    for (letters, record, written) in all(book) {
        if record.ended.is_none() {
            unended += 1;
            held += bytes(book, &letters, "in") + SAID_KEPT;
        } else if written.elapsed().is_ok_and(|age| age > KEPT_FOR) {
            let_go(book, &letters);
        } else {
            let takes = ["json", "in", "out", "out.1"].map(|kind| bytes(book, &letters, kind));
            ended.push((written, letters, takes.iter().sum::<u64>()));
        }
    }
    if unended >= KEPT_MOST {
        return Err(Full::Count);
    }
    if held > KEPT_BYTES {
        return Err(Full::Bytes);
    }
    ended.sort();
    let mut takes: u64 = ended.iter().map(|(_, _, takes)| takes).sum();
    for (_, letters, one) in &ended {
        if held + takes <= KEPT_BYTES {
            break;
        }
        let_go(book, letters);
        takes -= one;
    }
    Ok(())
}

/// Lets go of the input kept for the act `letters` name, which
/// nothing reads once its program ran to an end.
pub fn fed_no_more(book: &Path, letters: &str) {
    let _ = fs::remove_file(file(book, letters, "in"));
}

/// Keeps `record` in `book` on `machine` under a name drawn for it,
/// with the `input` it is fed where it is fed, and answers it as
/// kept: its input is written and reaches the disk before its
/// record does, so a record names no input that isn't there.
///
/// # Errors
///
/// In the words its asker is refused with, each naming `machine`
/// first and ending on a way that asker has: where the book has no
/// place for it ([`place`]), or can't be written.
pub fn lay(
    book: &Path,
    machine: &str,
    mut record: Kept,
    input: Option<&[u8]>,
) -> Result<Kept, String> {
    let mut written = || -> io::Result<Result<Kept, Full>> {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(book)?;
        if let Err(full) = place(book, input.map_or(0, |input| input.len() as u64)) {
            return Ok(Err(full));
        }
        let letters = laid::drawn();
        record.name = format!("{machine}:{letters}");
        record.kept_at = Timestamp::now().as_second();
        if let Some(input) = input {
            let mut fed = fs::File::create(file(book, &letters, "in"))?;
            fed.write_all(input)?;
            fed.sync_all()?;
        }
        keep(book, &letters, &record)?;
        // The folder's own entry reaches the disk too, so a stop
        // after the answer loses neither file.
        fs::File::open(book)?.sync_all()?;
        Ok(Ok(record.clone()))
    };
    match written() {
        Ok(Ok(kept)) => Ok(kept),
        Ok(Err(why)) => Err(full(machine, why)),
        Err(error) => Err(unwritten(machine, &error)),
    }
}

/// The line `record` is answered as kept.
#[must_use]
pub fn kept_as(record: &Kept) -> KeptAs {
    KeptAs {
        kept: record.name.clone(),
        act: record.act.clone(),
        on: record.on.clone(),
        kept_at: record.kept_at,
    }
}

/// How the act `letters` name, kept on `machine`, stands, or nothing
/// where no record is kept under them.
#[must_use]
pub fn stands(book: &Path, machine: &str, letters: &str) -> Option<Stands> {
    let record = record(book, letters)?;
    let ended = record.ended.as_ref();
    Some(Stands {
        name: record.name,
        machine: machine.to_owned(),
        state: if ended.is_some() { "ended" } else { "runs" }.to_owned(),
        began_at: record.kept_at,
        ended_at: ended.map(|ended| ended.at),
        code: ended.and_then(|ended| ended.code),
        how: ended.map(|ended| ended.how.word().to_owned()),
        said: record.said,
        cut_bytes: (record.cut_bytes > 0).then_some(record.cut_bytes),
        act: record.act,
        on: record.on,
        with: record.with,
        asks: record.asks,
        why: record.why.filter(|_| ended.is_none()),
    })
}

/// What an ask of an act that stands as `stands` ends with: its
/// program's own code once that ran to an end, 0 where it was taken
/// back, and [`laid::STILL_RUNS`] until either.
#[must_use]
pub fn code(stands: &Stands) -> i32 {
    match (stands.state.as_str(), stands.code) {
        ("runs", _) => laid::STILL_RUNS,
        (_, Some(code)) => code,
        _ => laid::ENDED_WELL,
    }
}

/// How the act `letters` name stands once it has ended or `within`
/// has passed, looked at each [`LOOKS_EVERY`]; nothing where no
/// record is kept.
pub async fn stands_once_ended(
    book: &Path,
    machine: &str,
    letters: &str,
    within: Duration,
) -> Option<Stands> {
    let until = tokio::time::Instant::now() + within;
    loop {
        let stands = stands(book, machine, letters)?;
        let rest = until.saturating_duration_since(tokio::time::Instant::now());
        if stands.state != "runs" || rest.is_zero() {
            return Some(stands);
        }
        tokio::time::sleep(LOOKS_EVERY.min(rest)).await;
    }
}

/// Why an asker judged `by`, working on the hypha `hypha` names,
/// may not take back the act `record` is of, or with `reads` read
/// what its program wrote, or nothing where it may: the person may,
/// and so may a session of the hypha it was kept for, its own among
/// them. An act may run for some hyphae alone, and what it writes
/// is theirs, so only how one stands is told to any session of its
/// realm.
#[must_use]
pub fn refuses(
    record: &Kept,
    here: &str,
    (by, hypha): (By, Option<&str>),
    reads: bool,
) -> Option<String> {
    if by == By::Person || (hypha.is_some() && record.hypha.as_deref() == hypha) {
        return None;
    }
    let kept_for = match (&record.by, &record.hypha) {
        (By::Person, _) => "the person".to_owned(),
        (_, Some(hypha)) => format!("a session of {hypha}"),
        (_, None) => "an agent that named no hypha".to_owned(),
    };
    let may = if reads {
        "read what it wrote, so nothing of that is told: ask how it stands without `--output`"
    } else {
        "take it back, so it is asked on"
    };
    Some(format!(
        "{} was kept for {kept_for}, asked on {here}: only a session of the hypha an act \
         was kept for, and the person, {may}",
        record.name
    ))
}

/// What an act's program writes at one asking, kept as a laid run's
/// is: its newest [`SAID_KEPT`] bytes in two files of half
/// that each, the older let go whole as the newer fills. Each asking
/// begins it anew, so what is read by the name is what the program
/// wrote the one time it ran to an end.
pub struct Said {
    /// The newer file, and how many bytes it holds.
    newer: (fs::File, u64),
    /// Where the two files lie: the book and the act's letters.
    lies: (PathBuf, String),
    /// How many bytes were written in all, and how many of them,
    /// the first, are kept no longer.
    pub counts: (u64, u64),
}

impl Said {
    /// What the act `letters` name in `book` writes from here on,
    /// with nothing kept of an asking before.
    ///
    /// # Errors
    ///
    /// When its file can't be made.
    pub fn anew(book: &Path, letters: &str) -> io::Result<Self> {
        let _ = fs::remove_file(file(book, letters, "out.1"));
        let newer = fs::File::create(file(book, letters, "out"))?;
        Ok(Self {
            newer: (newer, 0),
            lies: (book.to_owned(), letters.to_owned()),
            counts: (0, 0),
        })
    }

    /// Keeps `piece`, the next the program wrote.
    ///
    /// # Errors
    ///
    /// When its files can't be written.
    pub fn write(&mut self, piece: &[u8]) -> io::Result<()> {
        let half = SAID_KEPT / 2;
        let (book, letters) = (&self.lies.0, &self.lies.1);
        let mut rest = piece;
        while !rest.is_empty() {
            if self.newer.1 >= half {
                let older = file(book, letters, "out.1");
                let gone = fs::metadata(&older).map_or(0, |one| one.len());
                fs::rename(file(book, letters, "out"), older)?;
                self.newer = (fs::File::create(file(book, letters, "out"))?, 0);
                self.counts.1 += gone;
            }
            let room = usize::try_from(half - self.newer.1).unwrap_or(usize::MAX);
            let (now, later) = rest.split_at(room.min(rest.len()));
            self.newer.0.write_all(now)?;
            self.newer.1 += now.len() as u64;
            self.counts.0 += now.len() as u64;
            rest = later;
        }
        Ok(())
    }
}

/// How long an act waits before its machine is asked it again, and
/// the wait after that one: `wait` is the whole of this one, of
/// which a part from its half up is drawn by `seed`, so no two acts
/// refused together ask again together; the next is twice the
/// whole, [`PACED_MOST`] at the most.
#[must_use]
pub fn paced(wait: Duration, seed: &str) -> (Duration, Duration) {
    let hashed = blake3::hash(seed.as_bytes());
    let first = hashed.as_bytes().first_chunk::<4>().copied();
    let thousandths = u32::from_le_bytes(first.unwrap_or_default()) % 1000;
    let half = wait / 2;
    (half + half * thousandths / 1000, (wait * 2).min(PACED_MOST))
}

/// The second a refusal says to ask its act again at, where `why`
/// names one as a machine that holds an act's runs apart does
/// ([`super::apart`]): `ask it again at 14:10:00Z`, with `on 13
/// Dec` or `on 1 Jan 2027` after it where that is another day than
/// `now`'s. A time of day alone is of `now`'s day, or of the day
/// after where it has passed by more than half a day, since the two
/// machines' clocks may differ across midnight.
#[must_use]
pub fn again_at(why: &str, now: Timestamp) -> Option<Timestamp> {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let (_, after) = why.split_once("ask it again at ")?;
    let (said, _) = after.split_once(',')?;
    let mut words = said.split(' ');
    let time = words.next()?.strip_suffix('Z')?;
    let mut parts = time.split(':').map(str::parse::<i8>);
    let (hour, minute, second) = (parts.next()?.ok()?, parts.next()?.ok()?, parts.next()?.ok()?);
    let today = now.to_zoned(jiff::tz::TimeZone::UTC).date();
    let day = match words.next() {
        None => None,
        Some("on") => {
            let day = words.next()?.parse::<i8>().ok()?;
            let named = words.next()?;
            let month = MONTHS.iter().position(|one| *one == named)?;
            let year = match words.next() {
                Some(year) => year.parse::<i16>().ok()?,
                None => today.year(),
            };
            Some(jiff::civil::Date::new(year, i8::try_from(month + 1).ok()?, day).ok()?)
        }
        Some(_) => return None,
    };
    let at = |day: jiff::civil::Date| {
        let at = day.at(hour, minute, second, 0);
        at.to_zoned(jiff::tz::TimeZone::UTC).ok().map(|at| at.timestamp())
    };
    match day {
        Some(day) => at(day),
        None => {
            let same = at(today)?;
            let half_a_day = 12 * 60 * 60;
            if now.as_second() - same.as_second() > half_a_day {
                at(today.tomorrow().ok()?)
            } else {
                Some(same)
            }
        }
    }
}
