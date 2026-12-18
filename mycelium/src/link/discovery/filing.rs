//! What names each machine a links file named, read after read: which
//! of its lines a read names afresh, and which it finds gone.
//!
//! A file of `--via` lines may say something of a line on the line
//! straight under it, as a comment: its note. Whoever writes the file
//! keeps a machine that stopped in it so, its line where it was and a
//! note that says it stopped, and every line of a file was named
//! afresh, and so dialled, at each change to any line of it. A line
//! with a note is named afresh as its note changes, is laid or is
//! taken away, and by nothing else in its file; a line with none is
//! named afresh at any change, as before.
//!
//! A comment under a line is its note only where the second word
//! after its `#` is `started` or `stopped`, as `# NAME started WHEN`.
//! A node's own file of the machines it started lays each machine's
//! comment above its way, so the comment under a way there is the
//! next machine's: it says neither word, and is no note.
//!
//! A note whose word is `stopped` says its line's machine is
//! stopped. A line found under one is named as noted stopped, which
//! its node leaves undialled, and a read says how many it found so in
//! one line ([`left_undialled`]). A note that comes to say it, or
//! says it with other words after, names no line afresh: nothing is
//! dialled at a stop.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use super::{Named, Naming, naming};

/// What names each machine a links file named, read after read.
#[derive(Debug, Default)]
pub(super) struct Filing {
    /// What names each line dialled from the file, by how it is known.
    naming: HashMap<String, Naming>,
    /// The lines dialled from the file that the last read didn't name.
    missing: HashSet<String>,
    /// What the file said at the last read.
    said: Option<String>,
    /// How many reads have found the file changed.
    writes: u64,
    /// The note under each line that had one, as of the last read
    /// that found the file changed.
    noted: HashMap<String, String>,
    /// The note under each line that has one at the read in hand.
    reads: HashMap<String, String>,
}

/// The word a note has after its machine's name where that machine
/// runs, as whoever writes the file says it: `# NAME started WHEN`.
const STARTED: &str = "started";

/// The word a note has there where that machine is stopped:
/// `# NAME stopped`, with whatever its writer likes after.
const STOPPED: &str = "stopped";

/// What a comment says of the line above it: the second word after
/// its `#`, which is the word after a machine's name in a note.
fn word(comment: &str) -> Option<&str> {
    comment.trim_start_matches('#').split_whitespace().nth(1)
}

/// Whether `under`, the line straight under a line, is that line's
/// note: a comment that says its machine started or stopped. Any
/// other comment there is passed over, as the one a node's own file
/// lays above the next machine's way.
fn is_note(under: &str) -> bool {
    under.starts_with('#') && matches!(word(under), Some(STARTED | STOPPED))
}

impl Filing {
    /// Takes a read of the file, `said`, which names `still`. Where the
    /// file's text changed, each line it still has is named afresh, one
    /// whose note stands aside ([`Self::written`]), but
    /// none it lacks, so a stopped machine's line taken out isn't dialled
    /// again on its way out. A line no longer
    /// there is answered, with what names its machine, for the caller
    /// to unname or pass to another file, only once the read before
    /// didn't name it either, since one read may have caught a write
    /// part-way; what else changed between the two doesn't matter, so
    /// a file a tool writes afresh each time still has its lines leave.
    pub(super) fn read(
        &mut self,
        said: &str,
        still: impl Iterator<Item = String>,
    ) -> Vec<(String, Naming)> {
        let still: HashSet<String> = still.collect();
        self.written(said, &still);
        let absent: HashSet<String> = self
            .naming
            .keys()
            .filter(|line| !still.contains(*line))
            .cloned()
            .collect();
        let mut gone: Vec<String> = absent.intersection(&self.missing).cloned().collect();
        gone.sort();
        self.missing = absent;
        let gone = gone.into_iter().filter_map(|line| {
            self.missing.remove(&line);
            let naming = self.naming.remove(&line)?;
            Some((line, naming))
        });
        gone.collect()
    }

    /// Keeps the note under each line of the read in hand, which says
    /// `said`: the line straight under it where that is a comment a
    /// note's word makes one ([`is_note`]), trimmed, by how `described`
    /// says its line is known. A line the
    /// file says twice under two notes has none, as nothing says which
    /// is its own. A read whose notes aren't kept so, as one of a file
    /// of another kind, has no notes.
    pub(super) fn noted(&mut self, said: &str, described: impl Fn(&str) -> Option<String>) {
        let mut found: HashMap<String, Option<String>> = HashMap::new();
        let mut lines = said.lines().map(str::trim).peekable();
        while let Some(line) = lines.next() {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some(known) = described(line) else {
                continue;
            };
            let note = lines.peek().filter(|under| is_note(under));
            let note = note.map(|note| (*note).to_owned());
            let first = found.entry(known).or_insert_with(|| note.clone());
            if *first != note {
                *first = None;
            }
        }
        let noted = found
            .into_iter()
            .filter_map(|(line, note)| Some((line, note?)));
        self.reads = noted.collect();
    }

    /// Names afresh each line the file, which says `said` and names
    /// `still`, still has, where its text changed since the last read:
    /// but one whose note ([`Self::noted`]) is the note it had then,
    /// or says its machine is stopped ([`says_stopped`]).
    pub(super) fn written(&mut self, said: &str, still: &HashSet<String>) {
        if self.said.as_deref() != Some(said) {
            self.said = Some(said.to_owned());
            self.writes += 1;
            let reads = std::mem::take(&mut self.reads);
            for (line, naming) in &self.naming {
                let left_be = reads
                    .get(line)
                    .is_some_and(|note| self.noted.get(line) == Some(note) || says_stopped(note));
                if still.contains(line) && !left_be {
                    naming.afresh(self.writes);
                }
            }
            self.noted = reads;
        }
    }

    /// Takes `line`, dialled for another file that names it no longer,
    /// as this file's, with what names its machine, `naming`. This
    /// file's writes count on from the write that names it, so the
    /// next change of its text that names the line afresh names the
    /// machine afresh.
    pub(super) fn takes(&mut self, line: String, naming: Naming) {
        self.writes = self.writes.max(naming.write());
        self.missing.remove(&line);
        self.naming.insert(line, naming);
    }

    /// What names `line`, found now, as of the last read: as one whose
    /// machine is stopped ([`Named::said_stopped`]) where the note
    /// under it says so ([`says_stopped`]).
    pub(super) fn names(&mut self, line: String) -> Named {
        let (naming, named) = naming(self.writes);
        let stopped = self.noted.get(&line).is_some_and(|note| says_stopped(note));
        self.missing.remove(&line);
        self.naming.insert(line, naming);
        if stopped { named.said_stopped() } else { named }
    }
}

/// Says, where a read of the links file `file` found `noted` of its
/// lines noted stopped, that they are left undialled: one line for
/// them all, since a file may keep every machine that ever stopped.
pub(super) fn left_undialled(file: &Path, noted: usize) {
    if noted > 0 {
        said!(
            "the links file {} notes {noted} of the ways it names as stopped, so each is left \
             undialled until the note under its line changes, a take names its machine or \
             that machine's start is said",
            file.display()
        );
    }
}

/// Whether `note`, the note under a line, says the line's machine
/// is stopped: its word ([`word`]) is [`STOPPED`].
fn says_stopped(note: &str) -> bool {
    word(note) == Some(STOPPED)
}
