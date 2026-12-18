//! Reads each piece's memory files, kept open, and its `memory.stat` only
//! where the piece moved.
//!
//! A look read three files of every piece by path, every second: its
//! `memory.high`, its `memory.stat` and its `memory.events`. On 18
//! December the laptop held 140 pieces, and those reads were 30% of what
//! the sorter cost, a quarter of a core's hundredth for ceilings that
//! nearly all stood: of 140 pieces, 13 held a different amount from one
//! second to the next. `memory.stat` is the dear one, since the kernel
//! sums what every processor counted for the cgroup and writes eighty
//! lines, where `memory.current`, `memory.high` and `memory.events` are
//! each a few counters it already holds.
//!
//! So a piece's four files stay open, and a look reads the three cheap
//! ones. Where they read as they did when the piece was last read whole,
//! it is seen as it was then; else its `memory.stat` is read too. What a
//! piece's programs hold can't change without `memory.current` moving,
//! but for cache given back or taken in the same second, to the page; a
//! piece held at its ceiling, whose cache the kernel takes as its
//! programs grow, has `memory.events` count each time it met it; and a
//! ceiling lifted or moved by another hand reads so in `memory.high`. For
//! the one case left, a piece is read whole every [`WHOLE`] looks
//! whatever it reads, each piece at a look of its own so they don't come
//! together.
//!
//! The cheap files are read before `memory.stat`, so a piece that moves
//! between them reads as moved at the next look and is read whole again,
//! where the other order would keep an old `memory.stat` beside the new
//! `memory.current` until the piece next moved.

use std::collections::HashMap;
use std::fs::File;
use std::path::{Path, PathBuf};

use super::{High, Seen, high, holding, met};
use crate::kept;

/// How many looks a piece whose cheap files stand goes before it is read
/// whole all the same: a minute of them.
pub const WHOLE: u32 = 60;

/// One piece's files, kept open, and how it read when last read whole.
struct Open {
    current: File,
    high: File,
    events: File,
    stat: File,
    /// Its `memory.current`, `memory.high` and `memory.events`, one after
    /// another, as they read then.
    stood: Vec<u8>,
    seen: Seen,
    /// How many looks are left before it is read whole whatever it reads.
    due: u32,
    /// The look that last read it.
    at: u64,
}

impl Open {
    /// The files of the piece in `folder`, or none where one can't be
    /// opened, as of a piece that has ended.
    fn opened(unit: &str, folder: &Path) -> Option<Self> {
        // One that can't be opened has gone, which is seen as unread.
        let open = |file: &str| File::open(folder.join(file)).ok();
        Some(Self {
            current: open("memory.current")?,
            high: open("memory.high")?,
            events: open("memory.events")?,
            stat: open("memory.stat")?,
            stood: Vec::new(),
            seen: unread(unit),
            due: 0,
            at: 0,
        })
    }

    /// The piece as it reads now, or none where a file of it can't be
    /// read any more, at the look counted `look`. `cheap` and `text` are
    /// what the files are read into.
    fn read(&mut self, look: u64, cheap: &mut Vec<u8>, text: &mut Vec<u8>) -> Option<&Seen> {
        self.at = look;
        cheap.clear();
        let mut ends = [0; 3];
        for (end, file) in ends
            .iter_mut()
            .zip([&self.current, &self.high, &self.events])
        {
            if !kept::read(file, text, false) {
                return None;
            }
            cheap.extend_from_slice(text);
            *end = cheap.len();
        }
        self.due = self.due.saturating_sub(1);
        if self.due > 0 && *cheap == self.stood {
            return Some(&self.seen);
        }
        if !kept::read(&self.stat, text, false) {
            return None;
        }
        // What the kernel writes of a cgroup is text; what isn't is taken
        // as nothing read, as a failed read is.
        let said = |bytes: &[u8]| std::str::from_utf8(bytes).ok().map(str::to_owned);
        self.seen.high = high(said(&cheap[ends[0]..ends[1]]).as_deref());
        self.seen.met = said(&cheap[ends[1]..ends[2]]).as_deref().and_then(met);
        self.seen.holding = said(text).as_deref().and_then(holding);
        std::mem::swap(&mut self.stood, cheap);
        self.due = WHOLE;
        Some(&self.seen)
    }
}

/// A piece none of whose files could be read, which a look leaves as it
/// is.
fn unread(unit: &str) -> Seen {
    Seen {
        unit: unit.to_owned(),
        high: High::Unread,
        holding: None,
        met: None,
    }
}

/// Every piece's files, kept open from one look to the next.
#[derive(Default)]
pub struct Reads {
    /// Each piece's, by its cgroup's folder, so a unit moved to another
    /// slice is opened where it is now.
    open: HashMap<PathBuf, Open>,
    /// How many looks there have been.
    look: u64,
    /// How many pieces were opened, which spreads their whole reads.
    opened: u32,
    cheap: Vec<u8>,
    text: Vec<u8>,
}

impl Reads {
    /// Each of the `pieces` as it reads now. The files of a piece no
    /// longer among them are closed.
    pub fn see(&mut self, pieces: &[(String, PathBuf)]) -> Vec<Seen> {
        self.look += 1;
        let seen = pieces
            .iter()
            .map(|(unit, folder)| self.piece(unit, folder))
            .collect();
        let look = self.look;
        self.open.retain(|_, open| open.at == look);
        seen
    }

    /// One piece as it reads now, through its files kept open where they
    /// still read, and else opened again: a cgroup removed fails to read,
    /// and another may stand at its path by now.
    fn piece(&mut self, unit: &str, folder: &Path) -> Seen {
        if let Some(open) = self.open.get_mut(folder) {
            if let Some(seen) = open.read(self.look, &mut self.cheap, &mut self.text) {
                return seen.clone();
            }
            self.open.remove(folder);
        }
        let Some(mut open) = Open::opened(unit, folder) else {
            return unread(unit);
        };
        let read = open.read(self.look, &mut self.cheap, &mut self.text);
        let Some(seen) = read.cloned() else {
            return unread(unit);
        };
        // Each piece's first whole read after this one comes at a look of
        // its own, so those found together aren't all read whole together.
        open.due = WHOLE - self.opened % WHOLE;
        self.opened = self.opened.wrapping_add(1);
        self.open.insert(folder.to_owned(), open);
        seen
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cache::Holding;
    use crate::tests::own_dir;
    use std::fs;

    /// Writes a piece's four files in `folder`: what it holds in all, its
    /// ceiling, how often it met it, and its programs' own memory, the
    /// rest of what it holds being its cache.
    fn write(folder: &Path, current: u64, high: &str, met: u64, own: u64) {
        fs::create_dir_all(folder).unwrap();
        fs::write(folder.join("memory.current"), format!("{current}\n")).unwrap();
        fs::write(folder.join("memory.high"), format!("{high}\n")).unwrap();
        let events = format!("low 0\nhigh {met}\nmax 0\n");
        fs::write(folder.join("memory.events"), events).unwrap();
        let stat = format!("anon {own}\nfile {}\nshmem 0\n", current - own);
        fs::write(folder.join("memory.stat"), stat).unwrap();
    }

    /// Writes only what the piece in `folder` says its programs hold, as
    /// no kernel would: its `memory.current` stands.
    fn write_stat_alone(folder: &Path, own: u64, cache: u64) {
        let stat = format!("anon {own}\nfile {cache}\nshmem 0\n");
        fs::write(folder.join("memory.stat"), stat).unwrap();
    }

    fn piece(unit: &str, high: High, own: u64, cache: u64, met: u64) -> Seen {
        Seen {
            unit: unit.to_owned(),
            high,
            holding: Some(Holding { own, cache }),
            met: Some(met),
        }
    }

    /// One piece named `work.scope` in a folder of the test's own.
    fn one(dir: &Path) -> Vec<(String, PathBuf)> {
        vec![("work.scope".to_owned(), dir.join("work.scope"))]
    }

    #[test]
    fn a_piece_is_seen_as_its_four_files_read() {
        let dir = own_dir("jobs-sorter-cache-reads-first");
        let pieces = one(&dir.0);
        write(&pieces[0].1, 700, "max", 2, 300);
        let mut reads = Reads::default();
        assert_eq!(
            reads.see(&pieces),
            [piece("work.scope", High::None, 300, 400, 2)]
        );
    }

    #[test]
    fn a_piece_whose_cheap_files_stand_is_not_read_whole_again() {
        let dir = own_dir("jobs-sorter-cache-reads-stands");
        let pieces = one(&dir.0);
        write(&pieces[0].1, 700, "900", 0, 300);
        let mut reads = Reads::default();
        reads.see(&pieces);
        // Were its memory.stat read, it would be seen as this says.
        write_stat_alone(&pieces[0].1, 1, 2);
        assert_eq!(
            reads.see(&pieces),
            [piece("work.scope", High::At(900), 300, 400, 0)]
        );
    }

    #[test]
    fn a_piece_that_holds_another_amount_is_read_whole() {
        let dir = own_dir("jobs-sorter-cache-reads-moved");
        let pieces = one(&dir.0);
        write(&pieces[0].1, 700, "900", 0, 300);
        let mut reads = Reads::default();
        reads.see(&pieces);
        write(&pieces[0].1, 800, "900", 0, 350);
        assert_eq!(
            reads.see(&pieces),
            [piece("work.scope", High::At(900), 350, 450, 0)]
        );
    }

    #[test]
    fn a_piece_whose_ceiling_was_moved_is_read_whole() {
        let dir = own_dir("jobs-sorter-cache-reads-lifted");
        let pieces = one(&dir.0);
        write(&pieces[0].1, 700, "900", 0, 300);
        let mut reads = Reads::default();
        reads.see(&pieces);
        fs::write(pieces[0].1.join("memory.high"), "max\n").unwrap();
        write_stat_alone(&pieces[0].1, 310, 390);
        assert_eq!(
            reads.see(&pieces),
            [piece("work.scope", High::None, 310, 390, 0)]
        );
    }

    #[test]
    fn a_piece_that_met_its_ceiling_is_read_whole_though_it_holds_the_same() {
        let dir = own_dir("jobs-sorter-cache-reads-met");
        let pieces = one(&dir.0);
        write(&pieces[0].1, 900, "900", 0, 300);
        let mut reads = Reads::default();
        reads.see(&pieces);
        // Its programs grew and the kernel took as much of its cache.
        write(&pieces[0].1, 900, "900", 4, 500);
        assert_eq!(
            reads.see(&pieces),
            [piece("work.scope", High::At(900), 500, 400, 4)]
        );
    }

    #[test]
    fn a_piece_that_stands_is_read_whole_within_a_minute_of_looks() {
        let dir = own_dir("jobs-sorter-cache-reads-due");
        let pieces = one(&dir.0);
        write(&pieces[0].1, 700, "900", 0, 300);
        let mut reads = Reads::default();
        reads.see(&pieces);
        write_stat_alone(&pieces[0].1, 250, 450);
        let moved = piece("work.scope", High::At(900), 250, 450, 0);
        let looks = (1..=WHOLE).find(|_| reads.see(&pieces) == [moved.clone()]);
        assert_eq!(looks, Some(WHOLE));
        // And from then as many looks on, not at each one.
        write_stat_alone(&pieces[0].1, 200, 500);
        let again = piece("work.scope", High::At(900), 200, 500, 0);
        let looks = (1..=WHOLE).find(|_| reads.see(&pieces) == [again.clone()]);
        assert_eq!(looks, Some(WHOLE));
    }

    #[test]
    fn pieces_found_together_are_not_all_read_whole_at_the_same_look() {
        let dir = own_dir("jobs-sorter-cache-reads-spread");
        let pieces: Vec<(String, PathBuf)> = ["a.scope", "b.scope", "c.scope"]
            .iter()
            .map(|unit| ((*unit).to_owned(), dir.0.join(unit)))
            .collect();
        for (_, folder) in &pieces {
            write(folder, 700, "900", 0, 300);
        }
        let mut reads = Reads::default();
        reads.see(&pieces);
        // Each look's memory.stat says programs that hold the look's own
        // count, so a piece seen holding it was read whole at that look.
        let whole: Vec<usize> = (1..=u64::from(WHOLE))
            .map(|look| {
                for (_, folder) in &pieces {
                    write_stat_alone(folder, look, 700 - look);
                }
                let read = |seen: &Seen| seen.holding.is_some_and(|held| held.own == look);
                reads.see(&pieces).iter().filter(|seen| read(seen)).count()
            })
            .filter(|whole| *whole > 0)
            .collect();
        assert_eq!(whole, [1, 1, 1]);
    }

    #[test]
    fn a_piece_that_has_gone_is_seen_as_unread_and_one_come_back_is_read_anew() {
        let dir = own_dir("jobs-sorter-cache-reads-gone");
        let pieces = one(&dir.0);
        let mut reads = Reads::default();
        assert_eq!(reads.see(&pieces), [unread("work.scope")]);
        write(&pieces[0].1, 700, "900", 0, 300);
        assert_eq!(
            reads.see(&pieces),
            [piece("work.scope", High::At(900), 300, 400, 0)]
        );
        // A piece no longer among them is forgotten: found again, it is
        // read whole, though its cheap files read as they did.
        assert_eq!(reads.see(&[]), Vec::<Seen>::new());
        write_stat_alone(&pieces[0].1, 100, 600);
        assert_eq!(
            reads.see(&pieces),
            [piece("work.scope", High::At(900), 100, 600, 0)]
        );
    }
}
