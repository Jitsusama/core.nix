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
//! 24 MB, and the tally over two thousand files takes 16 MB. A run is
//! written as how far it starts past the one before, its length and,
//! where the file holds more than one place, which; each a
//! variable-length number, in the filesystem's blocks where every run is
//! whole blocks.

use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};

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
    /// number was cut short or added to, and isn't read.
    bytes: u64,
    /// The places its runs name by number, or none where every run is of
    /// one place its reader knows.
    places: Option<Vec<Place>>,
}

/// The block most Btrfs filesystems keep runs in.
const BLOCK: u64 = 4096;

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

/// Writes `runs` to a file at `path`, sorted by where each starts, a run
/// one place names twice kept once. `places` are the places the runs
/// name by number, or none where all are of one place the reader knows.
/// Gives how many it wrote.
pub fn write(path: &Path, places: Option<&[Place]>, runs: &mut Vec<Run>) -> io::Result<usize> {
    runs.sort_unstable_by_key(|run| (run.at, run.place, Reverse(run.bytes)));
    runs.dedup_by_key(|run| (run.at, run.place));
    let whole = |run: &Run| run.at.is_multiple_of(BLOCK) && run.bytes.is_multiple_of(BLOCK);
    let unit = if runs.iter().all(whole) { BLOCK } else { 1 };
    // Written to memory first, a few bytes a run, so the opening line
    // says how long they are.
    let mut body = Vec::new();
    let mut last = 0;
    for run in runs.iter() {
        put(&mut body, (run.at - last) / unit)?;
        put(&mut body, run.bytes / unit)?;
        if places.is_some() {
            put(&mut body, u64::from(run.place))?;
        }
        last = run.at;
    }
    let opening = Opening {
        unit,
        bytes: body.len() as u64,
        places: places.map(<[Place]>::to_vec),
    };
    let mut out = BufWriter::new(File::create(path)?);
    serde_json::to_writer(&mut out, &opening)?;
    out.write_all(b"\n")?;
    out.write_all(&body)?;
    out.flush()?;
    Ok(runs.len())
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
        if length != line.len() as u64 + opening.bytes {
            return Err(cut_short());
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

    /// The next run, or none at the file's end. A run of a file that
    /// holds one place names place 0.
    pub fn next_run(&mut self) -> io::Result<Option<Run>> {
        let Some(gap) = self.take()? else {
            return Ok(None);
        };
        let bytes = self.take()?.ok_or_else(cut_short)?;
        let place = if self.placed {
            self.take()?.ok_or_else(cut_short)?
        } else {
            0
        };
        self.last = self.last.saturating_add(gap.saturating_mul(self.unit));
        Ok(Some(Run {
            at: self.last,
            bytes: bytes.saturating_mul(self.unit),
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
}

impl Tally {
    /// Counts one run of `bytes`, named by `places`, which `named` is
    /// free to reorder.
    fn count(&mut self, bytes: u64, named: &mut Vec<u32>, class_of: &[u32]) {
        self.runs += 1;
        self.bytes += bytes;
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
        }
    }
}

/// How many runs a tally counts between asking whether to stop.
const ASKED_EVERY: u64 = 1 << 16;

/// Counts every run `sources` hold once. `class_of` gives each place's
/// class by the place's number, and there are `classes` classes. A run
/// two files give different lengths for is as long as the longer says.
/// None where `stop`, asked every 65,536 runs, said to stop.
pub fn tally(
    mut sources: Vec<Source>,
    class_of: &[u32],
    classes: usize,
    stop: &dyn Fn() -> bool,
) -> io::Result<Option<Tally>> {
    let mut tally = Tally {
        places: vec![Held::default(); class_of.len()],
        classes: vec![Held::default(); classes],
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
    while let Some(&Reverse((at, ..))) = next.peek() {
        if tally.runs.is_multiple_of(ASKED_EVERY) && stop() {
            return Ok(None);
        }
        let mut bytes = 0;
        named.clear();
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
            if let Some(run) = source.kept.next_run()? {
                next.push(Reverse((run.at, index, run.bytes, run.place)));
            }
        }
        tally.count(bytes, &mut named, class_of);
    }
    Ok(Some(tally))
}
