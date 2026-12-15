//! The files net keeps on the disk, kept so a minute that can't be written
//! costs only the file. On 24 Nov the runtime folder filled, the write
//! failed, and net stopped; its listeners, which are served from memory,
//! lost it for the minute systemd took to start it again, along with every
//! source's carried state. Now the daemon and the switch's reader keep
//! going, say once that a file can't be kept, again when the cause
//! changes, and again when it is kept. net judges eero's record and the
//! switch's report by how long each has stood (src/awake.rs), so one left
//! stale through a spell is soon taken as stopped.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use daemon_serve::whole::{self, Folder};

/// A file kept each round, what it's called in what's said of it, what
/// goes on while it can't be kept, and why the last round's couldn't be.
pub struct Record {
    file: PathBuf,
    what: &'static str,
    meanwhile: &'static str,
    failing: Option<io::ErrorKind>,
    /// Which of the two writes the last keep took, for a test to tell them
    /// apart, since they leave the same file. That the durable one reaches
    /// the disk rests on its syncs, which no test can watch.
    #[cfg(test)]
    durably: Option<bool>,
}

impl Record {
    /// The daemon's record of the network, which the views read.
    pub const fn at(file: PathBuf) -> Self {
        Self::named(file, "the record", "serving on from memory")
    }

    /// A file kept each round, called `what` in what's said of it, with
    /// `meanwhile` saying what goes on while it can't be kept.
    pub const fn named(file: PathBuf, what: &'static str, meanwhile: &'static str) -> Self {
        Self {
            file,
            what,
            meanwhile,
            failing: None,
            #[cfg(test)]
            durably: None,
        }
    }

    /// Whether the last keep took the durable write, or none before one.
    #[cfg(test)]
    #[must_use]
    pub const fn durably(&self) -> Option<bool> {
        self.durably
    }

    pub fn file(&self) -> &Path {
        &self.file
    }

    /// Whether the last write failed, for a file written only on a change
    /// to try again until it's kept.
    #[must_use]
    pub const fn failing(&self) -> bool {
        self.failing.is_some()
    }

    /// Writes `contents` whole, answering with what to say of it, as
    /// `heard` says.
    pub fn keep(&mut self, contents: &str) -> Option<String> {
        self.put(contents, false)
    }

    /// Writes `contents` whole and onto the disk, as `write_durably` does,
    /// answering as `keep` does: for a file written on a change rather
    /// than each minute, as the switch's spell is, at most each two and a
    /// half minutes of a silence.
    pub fn keep_durably(&mut self, contents: &str) -> Option<String> {
        self.put(contents, true)
    }

    /// Writes `contents` the durable way or the plain one, as `durable`
    /// says, and marks which it took from that same word, so the mark a
    /// test reads can't name one write while the other is made.
    fn put(&mut self, contents: &str, durable: bool) -> Option<String> {
        let written = if durable {
            write_durably(&self.file, contents)
        } else {
            write(&self.file, contents)
        };
        #[cfg(test)]
        {
            self.durably = Some(durable);
        }
        self.heard(&written)
    }

    /// What to say of a round's write, however it was made: the first
    /// failure of a spell, a failure of another kind than the last, since
    /// its cause changed, and the first write after one.
    pub fn heard(&mut self, written: &io::Result<()>) -> Option<String> {
        match written {
            Ok(()) => self
                .failing
                .take()
                .map(|_| format!("{} is kept again at {}", self.what, self.file.display())),
            Err(error) if self.failing == Some(error.kind()) => None,
            Err(error) => {
                self.failing = Some(error.kind());
                Some(format!(
                    "can't write {} at {}: {error}; {}",
                    self.what,
                    self.file.display(),
                    self.meanwhile
                ))
            }
        }
    }
}

/// Writes a file whole, so a reader never reads half of one. Its folder is
/// made again when it's gone, since no socket of net's lives there.
pub fn write(file: &Path, contents: &str) -> io::Result<()> {
    whole::write(file, contents, Folder::MadeAgain)
}

/// Writes a file whole, its contents on the disk before it's put in place
/// and its place after, for a file written on a change whose loss to a
/// power cut would change what's done: a rename alone may reach the disk before what
/// it renames, leaving an empty file where the last one stood.
pub fn write_durably(file: &Path, contents: &str) -> io::Result<()> {
    let folder = file
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(folder)?;
    let mut fresh = file.as_os_str().to_owned();
    fresh.push(".new");
    let fresh = PathBuf::from(fresh);
    let written = File::create(&fresh)
        .and_then(|mut made| {
            made.write_all(contents.as_bytes())?;
            made.sync_all()
        })
        .and_then(|()| fs::rename(&fresh, file));
    if written.is_err() {
        // Gone already when the folder itself couldn't be written to.
        let _ = fs::remove_file(&fresh);
    }
    written?;
    File::open(folder)?.sync_all()
}

#[cfg(test)]
#[path = "record_tests.rs"]
mod tests;
