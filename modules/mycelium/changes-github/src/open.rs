//! What is kept of each repository between readings, so a cell sensing
//! one hears how each of its changes ended: which were open at the last
//! reading, and which have ended since and are still being said.
//!
//! A change no longer shown open is asked after by its number. One that
//! ended is said in a few readings rather than one, since the program
//! can't know whether a node took its line: the reader hands it on after
//! the program has gone, and a node that was slow or starting again that
//! round would never hear of the ending otherwise. mycelium counts a line
//! that says what it holds already as the same, so saying one again
//! tells no cell twice. One still open, as where more changes are open
//! than a reading shows, stays kept until it ends.
//!
//! Where more are asked after than a reading has room for, those said
//! ended go first, since each leaves in a few readings, and the open
//! ones take turns: each reading goes on from the number the last one
//! was answered of, so none waits behind the same few for good.
//!
//! A repository left out of a reading keeps what it had, since a realm
//! whose node was slow to say what it wants leaves its repositories out,
//! and a change that ended meanwhile would be read as never having been
//! open. After a day of such readings in a row, at one a minute, nobody
//! is taken to want it, and it is forgotten. That keeping is of a
//! repository nobody else wants: one another realm wanted all along was
//! read all along, and an ending is said in its few readings to the
//! nodes that answered then, which the program can't tell apart.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The most numbers kept open of one repository: the greatest, which are
/// the newest.
const MOST: usize = 500;

/// How many readings an ended change is said in.
pub const SAID_ENDED: u8 = 3;

/// How many readings in a row a repository may be left out of before
/// what is kept of it is forgotten: a day of them, at one a minute. A
/// node that is down for an evening still hears what ended meanwhile in
/// a repository no other realm wanted, and what is kept in between is a
/// few numbers.
pub const MOST_UNREAD: u16 = 24 * 60;

/// What is kept of one repository.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Kept {
    /// The numbers last seen open.
    pub open: BTreeSet<u64>,
    /// The numbers that ended, each with how many more readings it is
    /// said in.
    pub ended: BTreeMap<u64, u8>,
    /// How many readings in a row it has been left out of.
    pub unread: u16,
    /// The last open number the last reading asked after, where it left
    /// others unasked, for want of room or of an answer; the next goes
    /// on beneath it.
    pub reached: Option<u64>,
}

impl Kept {
    /// Whether nothing is kept, so the repository needs no entry.
    fn is_empty(&self) -> bool {
        self.open.is_empty() && self.ended.is_empty()
    }
}

/// What is kept, by the repository's unit.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Open(BTreeMap<String, Kept>);

impl Open {
    /// Where it is kept in the program's state `folder`.
    pub fn file(folder: &Path) -> PathBuf {
        folder.join("open.json")
    }

    /// What `file` keeps.
    pub fn read(file: &Path) -> Self {
        // A file that isn't there or can't be read keeps nothing, so each
        // change open now is read as newly so: the cost is one that ended
        // since, unheard, and no reading is lost over it.
        std::fs::read(file)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    /// The numbers last seen open in `repository`.
    pub fn of(&self, repository: &str) -> BTreeSet<u64> {
        self.kept(repository).open
    }

    /// All that is kept of `repository`.
    pub fn kept(&self, repository: &str) -> Kept {
        self.0.get(repository).cloned().unwrap_or_default()
    }

    /// The repositories something is kept of.
    pub fn repositories(&self) -> impl Iterator<Item = &str> {
        self.0.keys().map(String::as_str)
    }

    /// Adds `numbers` to those open in `repository`, keeping the newest.
    pub fn add(&mut self, repository: &str, numbers: impl IntoIterator<Item = u64>) {
        let open = &mut self.0.entry(repository.to_owned()).or_default().open;
        open.extend(numbers);
        while open.len() > MOST {
            open.pop_first();
        }
    }

    /// Keeps `number` of `repository` as ended and said in `more`
    /// readings yet; in none, it is kept no longer.
    pub fn ended(&mut self, repository: &str, number: u64, more: u8) {
        if more > 0 {
            let kept = self.0.entry(repository.to_owned()).or_default();
            kept.ended.insert(number, more);
        }
    }

    /// Keeps of `repository` what `kept` holds, where it holds anything.
    pub fn put(&mut self, repository: &str, kept: Kept) {
        if !kept.is_empty() {
            self.0.insert(repository.to_owned(), kept);
        }
    }

    /// Keeps where the asking after `repository`'s open changes
    /// `reached`, where anything is kept of it.
    pub fn turn(&mut self, repository: &str, reached: Option<u64>) {
        if let Some(kept) = self.0.get_mut(repository) {
            kept.reached = reached;
        }
    }

    /// Keeps of `repository`, left out of this reading, what `kept` held,
    /// until it has been left out [`MOST_UNREAD`] readings in a row.
    pub fn unread(&mut self, repository: &str, mut kept: Kept) {
        kept.unread = kept.unread.saturating_add(1);
        if kept.unread <= MOST_UNREAD {
            self.put(repository, kept);
        }
    }

    /// Keeps it at `file`, whole or not at all, for its owner alone.
    pub fn keep(&self, file: &Path) -> io::Result<()> {
        repos::kept::write(file, &serde_json::to_vec(self).map_err(io::Error::other)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TERN: &str = "changes/github.com/jsama/tern";

    #[test]
    fn what_was_open_and_what_ended_is_kept_and_read_back() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = Open::file(folder.path());
        let mut open = Open::default();
        open.add(TERN, [12, 7]);
        open.add(TERN, [13]);
        open.ended(TERN, 11, 2);
        open.ended(TERN, 10, 0);
        open.keep(&file).expect("it is kept");
        let read = Open::read(&file);
        assert_eq!(read, open);
        assert_eq!(read.of(TERN), BTreeSet::from([7, 12, 13]));
        assert_eq!(
            read.kept(TERN).ended,
            BTreeMap::from([(11, 2)]),
            "one said in no reading more is kept no longer"
        );
        assert_eq!(read.of("changes/github.com/jsama/skiff"), BTreeSet::new());
        assert_eq!(read.repositories().collect::<Vec<_>>(), [TERN]);
    }

    #[test]
    fn a_file_that_isnt_there_or_isnt_ours_keeps_nothing() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = Open::file(folder.path());
        assert_eq!(Open::read(&file), Open::default());
        for other in ["not json", r#"{"changes/github.com/jsama/tern": [12]}"#] {
            std::fs::write(&file, other).expect("the file is written");
            assert_eq!(Open::read(&file), Open::default(), "{other}");
        }
    }

    #[test]
    fn only_the_newest_numbers_of_a_repository_are_kept() {
        let mut open = Open::default();
        open.add(TERN, 1..=600);
        let kept = open.of(TERN);
        assert_eq!(
            (kept.len(), kept.first(), kept.last()),
            (500, Some(&101), Some(&600))
        );
    }

    #[test]
    fn a_repository_left_out_is_kept_for_a_day_of_readings_and_then_forgotten() {
        let mut open = Open::default();
        open.add(TERN, [12]);
        open.turn(TERN, Some(12));
        for reading in 1..=MOST_UNREAD {
            let mut next = Open::default();
            next.unread(TERN, open.kept(TERN));
            open = next;
            assert_eq!(open.of(TERN), BTreeSet::from([12]), "unread {reading}");
            assert_eq!(open.kept(TERN).unread, reading);
            assert_eq!(open.kept(TERN).reached, Some(12), "and whose turn it is");
        }
        let mut next = Open::default();
        next.unread(TERN, open.kept(TERN));
        assert_eq!(next, Open::default(), "nobody is taken to want it now");
        next.put(TERN, Kept::default());
        next.turn(TERN, Some(12));
        assert_eq!(next, Open::default(), "nothing kept is no entry");
    }
}
