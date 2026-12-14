//! Which runs of the disk each place names, kept so a disk is counted
//! without reading again what hasn't changed, and the tally over them
//! that counts each run once.
//!
//! A file's size says what it holds once read. What it takes is the runs
//! of the disk its parts are kept in, and a run is held whole while any
//! part of any file names it: a file copied by reference, a snapshot and
//! a file rewritten in part all name runs another names too. So a place
//! is counted by the runs its files name, each run once, and a run is the
//! place's own when nothing outside it names it (deleting the place gives
//! it back) and shared when something does.
//!
//! One subvolume's runs are kept as files of them in the order of where
//! each starts, so the tally reads every file once, front to back, and
//! holds a part of each in memory: a million runs of a subvolume sort in
//! 24 MB, and the tally over two thousand files takes 16 MB, with a
//! megabyte or two for the stretches read of the run it is counting. A
//! run is
//! written as how far it starts past the one before, its length and,
//! where the file holds more than one place, which; each a
//! variable-length number, in the filesystem's blocks where every run is
//! whole blocks. Its length is written doubled, and one more where the
//! stretches its place reads of it follow: how many, how long the run is
//! once read, and each as how far past the last it starts and how long.
//!
//! A run is held whole though a file reads only a part of it: a page
//! rewritten is written somewhere new, and the run it was in stays as
//! long as any other page of it is read. So each run is kept with what
//! its place reads of it, where that isn't all of it, and the tally
//! says what of each run nothing anywhere reads: bytes the disk keeps
//! that no file holds any more.

use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};

#[cfg(test)]
mod tests;

/// One run of the disk a place names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    /// Where on the disk it starts, which names it.
    pub at: u64,
    /// How long it is on the disk.
    pub bytes: u64,
    /// Which place names it, by its number among the file's or the
    /// count's.
    pub place: u32,
}

/// What a part of a file reads of the run it is kept in, in the run's
/// bytes as they are once read: a run kept compressed is longer read
/// than kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    /// Where in the run the part starts, and how long it is.
    pub from: u32,
    pub bytes: u32,
    /// How long the whole run is.
    pub of: u32,
}

/// A run with the one part of it a file of its place reads, that part
/// being less than all of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Partly {
    pub run: Run,
    pub part: Part,
}

/// Where a run is counted: a class, and within it one of its items where
/// the class counts each folder in its roots apart. An empty class is no
/// class at all.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Place {
    pub class: String,
    pub item: Option<String>,
}

/// How a file of runs opens: one line of JSON, then the runs.
#[derive(Serialize, Deserialize)]
struct Opening {
    /// What each number of bytes is counted in.
    unit: u64,
    /// How many bytes of runs follow the line: a file that holds another
    /// number was cut short or added to, and isn't read. A file from
    /// before each run said what is read of it calls this `bytes`, so
    /// a guard that reads the one layout takes a file of the other as
    /// damage and reads its subvolume again, whichever wrote it.
    follow: u64,
    /// The places its runs name by number, or none where every run is of
    /// one place its reader knows.
    places: Option<Vec<Place>>,
    /// Which layout its runs are written in (`LAYOUT`). A file written
    /// before the line said one is of the layout that first says
    /// `follow`, and reads as that.
    #[serde(default = "unsaid")]
    layout: u32,
}

/// The layout of a file of runs whose opening line says none.
const fn unsaid() -> u32 {
    1
}

/// The block most Btrfs filesystems keep runs in.
const BLOCK: u64 = 4096;

/// Which layout a file of runs is written in: this one since each run
/// says what is read of it. The note of what was read of a subvolume
/// says the layout its files were written in, and a note from before
/// says none, which reads as 0: so a subvolume whose files were written
/// anew and whose note then failed to save is read again, where its
/// files alone, each sound, would pass for all of them. Each file
/// says its layout in its opening line too, and one of another is
/// damage whatever the note says: a guard gone back to after a later
/// one wrote a file reads none of it as its own.
pub const LAYOUT: u32 = 1;

/// Writes `value` as a variable-length number: seven bits a byte, the
/// low ones first, the top bit set on every byte but the last.
fn put(out: &mut impl Write, mut value: u64) -> io::Result<()> {
    loop {
        let low = u8::try_from(value & 0x7f).unwrap_or_default();
        value >>= 7;
        if value == 0 {
            return out.write_all(&[low]);
        }
        out.write_all(&[low | 0x80])?;
    }
}

/// Sorts `partly` by run, place and where each part starts, lets go of
/// those of a run its place reads whole besides, and joins the parts
/// that touch: what is left of a run and place is each stretch of the
/// run that place reads, apart from the next.
fn joined(runs: &[Run], partly: &mut Vec<Partly>) {
    let of = |run: &Run| (run.at, run.place);
    partly.sort_unstable_by_key(|read| (of(&read.run), read.part.from));
    partly.retain(|read| runs.binary_search_by_key(&of(&read.run), of).is_err());
    partly.dedup_by(|next, last| {
        let end = last.part.from.saturating_add(last.part.bytes);
        if of(&next.run) != of(&last.run) || next.part.from > end {
            return false;
        }
        let ends = end.max(next.part.from.saturating_add(next.part.bytes));
        last.part.bytes = ends - last.part.from;
        last.part.of = last.part.of.max(next.part.of);
        last.run.bytes = last.run.bytes.max(next.run.bytes);
        true
    });
}

/// Writes `runs`, each read whole by its place, and `partly`, each a
/// part its place reads of a run it reads no more of, to a file at
/// `path`, sorted by where each run starts, a run one place names twice
/// kept once. `places` are the places the runs name by number, or none
/// where all are of one place the reader knows. Gives how many runs it
/// wrote.
pub fn write(
    path: &Path,
    places: Option<&[Place]>,
    runs: &mut Vec<Run>,
    partly: &mut Vec<Partly>,
) -> io::Result<usize> {
    runs.sort_unstable_by_key(|run| (run.at, run.place, Reverse(run.bytes)));
    runs.dedup_by_key(|run| (run.at, run.place));
    joined(runs, partly);
    let blocks = |bytes: u32| u64::from(bytes).is_multiple_of(BLOCK);
    let whole = |run: &Run| run.at.is_multiple_of(BLOCK) && run.bytes.is_multiple_of(BLOCK);
    let parts = |read: &Partly| {
        whole(&read.run)
            && blocks(read.part.from)
            && blocks(read.part.bytes)
            && blocks(read.part.of)
    };
    let unit = if runs.iter().all(whole) && partly.iter().all(parts) {
        BLOCK
    } else {
        1
    };
    // Written to memory first, a few bytes a run, so the opening line
    // says how long they are.
    let mut body = Vec::new();
    let (mut last, mut wrote) = (0, 0);
    let (mut whole, mut rest) = (runs.iter().peekable(), partly.as_slice());
    loop {
        let of = |run: &Run| (run.at, run.place);
        let first = whole.peek().map(|run| of(run));
        // The run that starts first, and the stretches read of it where
        // its place reads less than all of it.
        let (run, read) = match rest.first().map(|read| of(&read.run)) {
            Some(next) if first.is_none_or(|first| next < first) => {
                let same = rest.iter().take_while(|read| of(&read.run) == next).count();
                let (read, after) = rest.split_at(same);
                rest = after;
                let bytes = read.iter().map(|read| read.run.bytes).max().unwrap_or(0);
                let run = Run {
                    at: next.0,
                    bytes,
                    place: next.1,
                };
                (run, read)
            }
            _ => {
                let Some(run) = whole.next() else {
                    break;
                };
                (*run, &rest[..0])
            }
        };
        put(&mut body, (run.at - last) / unit)?;
        // The length's lowest bit says whether stretches follow, so a
        // run read whole, as nearly every run is, takes no byte more.
        // A length whose top bit is set has no room for it, and is
        // held to the longest there is a number for rather than
        // written as another or refused: no disk keeps a run of eight
        // exbibytes, and an item that says one is damage to one run,
        // which a refusal would have cost the disk its whole count.
        let length = (run.bytes / unit).min(u64::MAX / 2) * 2;
        put(&mut body, length | u64::from(!read.is_empty()))?;
        if places.is_some() {
            put(&mut body, u64::from(run.place))?;
        }
        if !read.is_empty() {
            let of = read.iter().map(|read| read.part.of).max().unwrap_or(0);
            put(&mut body, read.len() as u64)?;
            put(&mut body, u64::from(of) / unit)?;
        }
        let mut end = 0;
        for Partly { part, .. } in read {
            put(&mut body, u64::from(part.from.saturating_sub(end)) / unit)?;
            put(&mut body, u64::from(part.bytes) / unit)?;
            end = part.from.saturating_add(part.bytes);
        }
        last = run.at;
        wrote += 1;
    }
    let opening = Opening {
        unit,
        follow: body.len() as u64,
        places: places.map(<[Place]>::to_vec),
        layout: LAYOUT,
    };
    let mut out = BufWriter::new(File::create(path)?);
    serde_json::to_writer(&mut out, &opening)?;
    out.write_all(b"\n")?;
    out.write_all(&body)?;
    out.flush()?;
    Ok(wrote)
}

/// How much of a file of runs is read at a time.
const READ: usize = 8 << 10;

/// A file of runs being read, front to back. It holds the file open
/// only while it reads a part of it, so a tally over two thousand files
/// holds one open at a time and 8 KiB of each.
pub struct Kept {
    path: PathBuf,
    /// Where in the file the next part starts, and whether it's the end.
    next: u64,
    ended: bool,
    /// The part read, and how far into it the runs are taken.
    part: Vec<u8>,
    taken: usize,
    unit: u64,
    /// Whether each run says which of the file's places names it.
    placed: bool,
    /// The places its runs name by number, where it holds more than one,
    /// for its reader to take: a tally needs their numbers alone.
    pub places: Option<Vec<Place>>,
    last: u64,
    /// How many stretches its place reads of the run last given, which
    /// follow in the file untaken, and how long that run is once read:
    /// none where the place reads it whole. They stay in the file until
    /// asked for, so a file whose next run is read in ten thousand
    /// stretches holds no more than any other.
    stretches: u64,
    of: u64,
}

/// How many stretches of one run are gathered before those that meet
/// are joined: a megabyte of them.
const GATHERED: usize = 1 << 16;

/// Every stretch any place reads of one run, as where each starts and
/// how long it is. A run a thousand snapshots read the same stretches
/// of would be held a thousand times over, so those that meet are
/// joined once `GATHERED` are held, and again once twice as many as
/// that left are: what is left is no more than the run has blocks,
/// however many places read it.
#[derive(Debug, Default)]
pub struct Stretches {
    read: Vec<(u64, u64)>,
    /// How many are held before they are next joined.
    join_at: usize,
    /// How many were added since they were last let go, joined since
    /// or not: the work one run took.
    added: u64,
}

impl Stretches {
    /// Lets go of every stretch, and of the room a run read in very
    /// many took.
    fn clear(&mut self) {
        self.read.clear();
        self.read.shrink_to(GATHERED);
        self.join_at = GATHERED;
        self.added = 0;
    }

    fn push(&mut self, from: u64, length: u64) {
        self.read.push((from, length));
        self.added += 1;
        if self.read.len() >= self.join_at.max(GATHERED) {
            self.join();
            self.join_at = self.read.len().saturating_mul(2);
        }
    }

    /// Sorts them by where each starts and joins each to those it
    /// meets, so none left meets another.
    fn join(&mut self) {
        self.read.sort_unstable();
        self.read.dedup_by(|next, last| {
            let end = last.0.saturating_add(last.1);
            if next.0 > end {
                return false;
            }
            last.1 = end.max(next.0.saturating_add(next.1)) - last.0;
            true
        });
    }

    /// Each stretch, in the order they start, none meeting the next.
    pub fn joined(&mut self) -> &[(u64, u64)] {
        self.join();
        &self.read
    }
}

/// What a file of runs that ends within a run is.
fn cut_short() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "a file of runs is cut short")
}

impl Kept {
    /// Opens the file at `path`. One whose opening line doesn't read,
    /// or that isn't as long as the line says, is damage.
    pub fn open(path: &Path) -> io::Result<Kept> {
        let file = File::open(path)?;
        let length = file.metadata()?.len();
        let mut from = BufReader::new(file);
        let mut line = String::new();
        from.read_line(&mut line)?;
        let opening: Opening = serde_json::from_str(&line)?;
        if length != line.len() as u64 + opening.follow {
            return Err(cut_short());
        }
        if opening.layout != LAYOUT {
            let other = format!(
                "a file of runs is laid out as {} and this guard reads {LAYOUT}",
                opening.layout
            );
            return Err(io::Error::new(io::ErrorKind::InvalidData, other));
        }
        Ok(Kept {
            path: path.to_owned(),
            next: line.len() as u64,
            ended: false,
            part: Vec::new(),
            taken: 0,
            unit: opening.unit.max(1),
            placed: opening.places.is_some(),
            places: opening.places,
            last: 0,
            stretches: 0,
            of: 0,
        })
    }

    /// The file's next byte, or none at its end.
    fn byte(&mut self) -> io::Result<Option<u8>> {
        if self.taken == self.part.len() {
            if self.ended {
                return Ok(None);
            }
            let file = File::open(&self.path)?;
            self.part.resize(READ, 0);
            let mut read = 0;
            while read < READ {
                match file.read_at(&mut self.part[read..], self.next + read as u64)? {
                    0 => break,
                    more => read += more,
                }
            }
            self.part.truncate(read);
            self.next += read as u64;
            self.taken = 0;
            self.ended = read < READ;
            if read == 0 {
                return Ok(None);
            }
        }
        self.taken += 1;
        Ok(Some(self.part[self.taken - 1]))
    }

    /// Reads one variable-length number, or none at the end of the file.
    /// A number the file ends within, or one too long for 64 bits, is
    /// damage.
    fn take(&mut self) -> io::Result<Option<u64>> {
        let mut value = 0u64;
        for shift in (0..64).step_by(7) {
            let Some(byte) = self.byte()? else {
                return if shift == 0 {
                    Ok(None)
                } else {
                    Err(cut_short())
                };
            };
            value |= u64::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                return Ok(Some(value));
            }
        }
        Err(cut_short())
    }

    /// The file's next number as bytes, counted in its unit. The file
    /// ending here is damage.
    fn sized(&mut self) -> io::Result<u64> {
        let units = self.take()?.ok_or_else(cut_short)?;
        Ok(units.saturating_mul(self.unit))
    }

    /// What its place reads of the run last given, where that is less
    /// than all of it: adds each stretch read of it to `into`, and
    /// gives how long the run is once read. None for a run read whole,
    /// and for one whose stretches were taken already.
    pub fn stretches(&mut self, into: &mut Stretches) -> io::Result<Option<u64>> {
        if self.stretches == 0 {
            return Ok(None);
        }
        let mut end = 0u64;
        for _ in 0..std::mem::take(&mut self.stretches) {
            let from = end.saturating_add(self.sized()?);
            let length = self.sized()?;
            into.push(from, length);
            end = from.saturating_add(length);
        }
        Ok(Some(self.of))
    }

    /// How many stretches of the run last given are still in the
    /// file, which `next_run` reads past where nobody took them.
    pub fn unasked(&self) -> u64 {
        self.stretches
    }

    /// The next run, or none at the file's end. A run of a file that
    /// holds one place names place 0.
    pub fn next_run(&mut self) -> io::Result<Option<Run>> {
        // Those of the run before, where nobody asked for them.
        for _ in 0..std::mem::take(&mut self.stretches).saturating_mul(2) {
            self.take()?.ok_or_else(cut_short)?;
        }
        let Some(gap) = self.take()? else {
            return Ok(None);
        };
        let bytes = self.take()?.ok_or_else(cut_short)?;
        let place = if self.placed {
            self.take()?.ok_or_else(cut_short)?
        } else {
            0
        };
        if bytes & 1 == 1 {
            self.stretches = self.take()?.ok_or_else(cut_short)?;
            self.of = self.sized()?;
        }
        self.last = self.last.saturating_add(gap.saturating_mul(self.unit));
        Ok(Some(Run {
            at: self.last,
            bytes: (bytes >> 1).saturating_mul(self.unit),
            place: u32::try_from(place).map_err(|_| cut_short())?,
        }))
    }
}

/// One file of runs in a tally, and the count's number for each place
/// the file names by its own: for a file of one place, that one.
pub struct Source {
    pub kept: Kept,
    pub places: Vec<u32>,
}

/// What a place, or a class, holds: the runs only it names, and those
/// something outside it names too.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pub own: u64,
    pub shared: u64,
}

/// What is kept and read by nothing: of each run, the part no file of
/// any place reads, which stays held for the parts that are read. A
/// run's is counted to every place and every class that names it, and
/// to the disk once, so the places' don't sum to the disk's where
/// places share runs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Unread {
    /// By the count's number for each place, and each class's number.
    pub places: Vec<u64>,
    pub classes: Vec<u64>,
    pub disk: u64,
}

/// What of a run `bytes` long on the disk nothing reads, `read` being
/// every stretch any place reads of it and `of` how long it is once
/// read. A run kept compressed is read in the same share as it is kept.
/// A stretch said to lie past the run's end, in part or whole, reads
/// no more of the run than the run holds there.
fn unread(bytes: u64, of: u64, read: &mut Stretches) -> u64 {
    if of == 0 {
        return 0;
    }
    let within = |at: u64| at.min(of);
    let joined = read.joined().iter();
    let covered: u64 = joined
        .map(|&(from, length)| within(from.saturating_add(length)) - within(from))
        .sum();
    let held = u128::from(bytes) * u128::from(covered) / u128::from(of);
    bytes.saturating_sub(u64::try_from(held).unwrap_or(bytes))
}

/// A disk's runs counted once each.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    /// What each place holds, by the count's number for it.
    pub places: Vec<Held>,
    /// What each class holds, by its number.
    pub classes: Vec<Held>,
    /// The runs more than one class names, counted once: the classes'
    /// own and these sum to all the runs.
    pub between: u64,
    /// How many runs there are, and what they take together.
    pub runs: u64,
    pub bytes: u64,
    /// What of them nothing reads.
    pub unread: Unread,
}

impl Tally {
    /// Counts one run of `bytes`, `unread` of them read by nothing,
    /// named by `places`, which `named` is free to reorder.
    fn count(&mut self, bytes: u64, unread: u64, named: &mut Vec<u32>, class_of: &[u32]) {
        self.runs += 1;
        self.bytes += bytes;
        self.unread.disk += unread;
        named.sort_unstable();
        named.dedup();
        let alone = named.len() == 1;
        for &place in named.iter() {
            if let Some(held) = self.places.get_mut(place as usize) {
                *(if alone {
                    &mut held.own
                } else {
                    &mut held.shared
                }) += bytes;
            }
            if let Some(kept) = self.unread.places.get_mut(place as usize) {
                *kept += unread;
            }
        }
        for place in named.iter_mut() {
            *place = class_of.get(*place as usize).copied().unwrap_or_default();
        }
        named.sort_unstable();
        named.dedup();
        let alone = named.len() == 1;
        if !alone {
            self.between += bytes;
        }
        for &class in named.iter() {
            if let Some(held) = self.classes.get_mut(class as usize) {
                *(if alone {
                    &mut held.own
                } else {
                    &mut held.shared
                }) += bytes;
            }
            if let Some(kept) = self.unread.classes.get_mut(class as usize) {
                *kept += unread;
            }
        }
    }
}

/// How much a tally reads between asking whether to stop: a run is one
/// for each file that names it and each stretch read of it one more,
/// gathered or read past, since a run read in very many stretches or
/// named by very many files takes the tally as long as that many runs.
const ASKED_EVERY: u64 = 1 << 16;

/// Counts every run `sources` hold once. `class_of` gives each place's
/// class by the place's number, and there are `classes` classes. A run
/// two files give different lengths for is as long as the longer says.
/// None where `stop`, asked every 65,536 names of a run and stretches
/// read, said to stop.
pub fn tally(
    mut sources: Vec<Source>,
    class_of: &[u32],
    classes: usize,
    stop: &dyn Fn() -> bool,
) -> io::Result<Option<Tally>> {
    let mut tally = Tally {
        places: vec![Held::default(); class_of.len()],
        classes: vec![Held::default(); classes],
        unread: Unread {
            places: vec![0; class_of.len()],
            classes: vec![0; classes],
            disk: 0,
        },
        ..Tally::default()
    };
    // The next run of each file, the earliest on the disk first.
    let mut next = BinaryHeap::new();
    for (index, source) in sources.iter_mut().enumerate() {
        if let Some(run) = source.kept.next_run()? {
            next.push(Reverse((run.at, index, run.bytes, run.place)));
        }
    }
    let mut named = Vec::new();
    // Every stretch any place reads of the run being counted.
    let mut read = Stretches::default();
    // What was read since `stop` was last asked: asked before the first.
    let mut since = ASKED_EVERY;
    while let Some(&Reverse((at, ..))) = next.peek() {
        if since >= ASKED_EVERY {
            if stop() {
                return Ok(None);
            }
            since = 0;
        }
        let mut bytes = 0;
        named.clear();
        read.clear();
        // Whether a place reads it whole, how long it is once read,
        // and how many stretches of it stay in their files.
        let (mut whole, mut of, mut passed) = (false, 0, 0u64);
        while let Some(&Reverse((same, index, length, place))) = next.peek() {
            if same != at {
                break;
            }
            next.pop();
            bytes = bytes.max(length);
            let source = &mut sources[index];
            named.push(
                source
                    .places
                    .get(place as usize)
                    .copied()
                    .unwrap_or_default(),
            );
            // Read whole by one place, what another reads of it says
            // nothing more, and stays in its file: read past all the
            // same, which is work the next ask counts.
            if whole {
                passed = passed.saturating_add(source.kept.unasked());
            } else {
                match source.kept.stretches(&mut read)? {
                    Some(length) => of = of.max(length),
                    None => whole = true,
                }
            }
            if let Some(run) = source.kept.next_run()? {
                next.push(Reverse((run.at, index, run.bytes, run.place)));
            }
        }
        let unread = if whole {
            0
        } else {
            unread(bytes, of, &mut read)
        };
        since = since
            .saturating_add(named.len() as u64)
            .saturating_add(read.added)
            .saturating_add(passed);
        tally.count(bytes, unread, &mut named, class_of);
    }
    Ok(Some(tally))
}
