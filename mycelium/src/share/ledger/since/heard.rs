//! Which ledgers a node's journal gained lines of, for a watch that
//! hears the journal move. A file of lines beside a ledger names
//! its quest by its own name; the journal is one file for every
//! ledger, so its moving names none, and the lines added to it
//! since the watch last heard it do.

use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::{FileExt as _, MetadataExt as _};
use std::path::Path;

use super::journal::{NAME, Named};

/// How far into a journal a watch has heard: the journal's device
/// and inode, and the end of the last whole line heard of it.
#[derive(Default)]
pub(in crate::share) struct Heard {
    read: Option<(u64, u64, u64)>,
}

/// Whether `path` is a node's journal.
pub(in crate::share) fn is_journal(path: &Path) -> bool {
    path.file_name().is_some_and(|name| name == NAME)
}

impl Heard {
    /// The quests named by the whole lines added to `journal` since
    /// this was last asked, or nothing where that can't be told:
    /// asked first, the journal is not the one last heard, as one
    /// turned is not, or it can't be read. Any quest may then have
    /// moved, and the next asking tells from the journal's length
    /// at this one.
    pub(in crate::share) fn named(&mut self, journal: &Path) -> Option<BTreeSet<String>> {
        let before = self.read.take();
        let file = fs::File::open(journal).ok()?;
        let found = file.metadata().ok()?;
        let (device, inode, len) = (found.dev(), found.ino(), found.len());
        let from = before
            .filter(|(was, of, through)| (*was, *of) == (device, inode) && *through <= len)
            .map(|(_, _, through)| through);
        let Some(from) = from else {
            self.read = Some((device, inode, len));
            return None;
        };
        let mut text = vec![0; usize::try_from(len - from).unwrap_or(usize::MAX)];
        file.read_exact_at(&mut text, from).ok()?;
        let ends = text.iter().rposition(|byte| *byte == b'\n');
        let ends = ends.map_or(0, |last| last + 1);
        let whole = text.get(..ends).unwrap_or_default();
        let quests = whole
            .split(|byte| *byte == b'\n')
            .filter_map(|line| serde_json::from_slice::<Named>(line).ok())
            .map(|named| named.quest.to_owned())
            .collect();
        let through = from + u64::try_from(ends).unwrap_or(u64::MAX);
        self.read = Some((device, inode, through));
        Some(quests)
    }
}
