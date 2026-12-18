//! What names each machine a links file named, read after read: which
//! of its lines a read names afresh, and which it finds gone.

use std::collections::{HashMap, HashSet};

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
}

impl Filing {
    /// Takes a read of the file, `said`, which names `still`. Where the
    /// file's text changed, each line it still has is named afresh, but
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

    /// Names afresh each line the file, which says `said` and names
    /// `still`, still has, where its text changed since the last read.
    pub(super) fn written(&mut self, said: &str, still: &HashSet<String>) {
        if self.said.as_deref() != Some(said) {
            self.said = Some(said.to_owned());
            self.writes += 1;
            for (line, naming) in &self.naming {
                if still.contains(line) {
                    naming.afresh(self.writes);
                }
            }
        }
    }

    /// Takes `line`, dialled for another file that names it no longer,
    /// as this file's, with what names its machine, `naming`. This
    /// file's writes count on from the write that names it, so the
    /// next change of its text names the machine afresh.
    pub(super) fn takes(&mut self, line: String, naming: Naming) {
        self.writes = self.writes.max(naming.write());
        self.missing.remove(&line);
        self.naming.insert(line, naming);
    }

    /// What names `line`, dialled now, as of the last read.
    pub(super) fn names(&mut self, line: String) -> Named {
        let (naming, named) = naming(self.writes);
        self.missing.remove(&line);
        self.naming.insert(line, naming);
        named
    }
}
