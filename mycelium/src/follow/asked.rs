//! A session's ask that its machine's follower take the judged build
//! now.
//!
//! On a machine something outside its node renews, a pass lays the
//! record of the judged build and runs `mycelium follow` as the node's
//! account once the machine's turn has come ([`super`]). A session
//! there can't run it, and its node takes no build for one. What the
//! session asks of its node is laid here as a file that pass reads, in
//! the folder the node's worker socket lies in, which is the node's
//! account's own: one line, which hold asked and the second it did.
//! A pass that finds it goes past its own waits, tells the run a
//! session asked for it ([`super::follow_asked`]) and takes the file
//! away. The ask names no build: what is taken is the record's to
//! name and the node's to judge, as at any pass.
//!
//! An ask is laid whole or not at all, written beside and renamed
//! into place, so a pass never reads half of one nor a file of two
//! names; and none is laid where one is seen to stand, which the pass
//! that takes it away answers too. Two asked in the same moment may
//! each lay theirs, and the later stands for both.

use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use super::{Did, Line, Record, STARTED_FROM};
use crate::take::Kind;

/// The name an ask is laid by, in the worker socket's folder.
const ASK: &str = "follow-asked";

/// The folder of records, beside the worker socket's folder.
const RECORDS: &str = "follows";

/// The most of who asked an ask's line says.
const WHO_MOST: usize = 64;

/// Where a machine's follower is asked, and where it lays its records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Follower {
    /// The file an ask is laid as.
    pub ask: PathBuf,
    /// The folder its pass lays the records in.
    pub records: PathBuf,
}

impl Follower {
    /// The follower of a machine whose node's worker socket is
    /// `socket`: asked in that socket's folder, its records in the
    /// folder beside it; none where the socket names no such folder.
    #[must_use]
    pub fn beside(socket: &Path) -> Option<Self> {
        let folder = socket.parent()?;
        Some(Self {
            ask: folder.join(ASK),
            records: folder.parent()?.join(RECORDS),
        })
    }

    /// Whether a pass follows on this machine, as far as its node can
    /// tell: the folder of its records stands, and the folder an ask
    /// is laid in.
    #[must_use]
    pub fn stands(&self) -> bool {
        self.records.is_dir() && self.ask.parent().is_some_and(Path::is_dir)
    }

    /// The record of the judged build of mycelium, as the pass laid
    /// it.
    ///
    /// # Errors
    ///
    /// Where none is laid or what is laid isn't one this reads, in
    /// the words a run of the follower says it.
    pub fn judged(&self) -> Result<Record, String> {
        super::record(&self.records, Kind::Mycelium)?
            .ok_or_else(|| "no record names one".to_owned())
    }

    /// Lays the ask of `who`, at `second` since the epoch, unless one
    /// stands.
    ///
    /// # Errors
    ///
    /// Where it can't be written beside its place or renamed into it.
    pub fn ask(&self, who: &str, second: i64) -> io::Result<()> {
        static LAID: AtomicU64 = AtomicU64::new(0);
        if self.ask.symlink_metadata().is_ok() {
            return Ok(());
        }
        let nth = LAID.fetch_add(1, Ordering::Relaxed);
        let beside = self
            .ask
            .with_file_name(format!(".{ASK}.{}.{nth}", std::process::id()));
        let written = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o644)
            .open(&beside)
            .and_then(|mut file| file.write_all(line(who, second).as_bytes()));
        let laid = written.and_then(|()| fs::rename(&beside, &self.ask));
        if laid.is_err() {
            // What was written beside is left for no pass to find.
            let _ = fs::remove_file(&beside);
        }
        laid
    }
}

/// The line of an ask: `who` asked, in the letters a name of the
/// node's is written in and no more of them than [`WHO_MOST`], then
/// the `second` it did.
fn line(who: &str, second: i64) -> String {
    let named = |letter: &char| letter.is_ascii_alphanumeric() || "-_.".contains(*letter);
    let who: String = who.chars().filter(named).take(WHO_MOST).collect();
    let who = if who.is_empty() { "-" } else { who.as_str() };
    format!("{who} {second}\n")
}

/// What an ask did with `record`'s build where the machine's node is
/// started from it: nothing, in the words a run says so.
#[must_use]
pub fn stands(record: &Record) -> Line {
    Line::nothing(record, None, STARTED_FROM.to_owned())
}

/// What an ask did with `record`'s build where it was laid: asked its
/// follower, for `why`.
#[must_use]
pub fn laid(record: &Record, why: String) -> Line {
    Line {
        did: Did::Asked,
        ..Line::nothing(record, None, why)
    }
}
