//! One reading of a machine's configuration, in two steps: what its
//! file and the file beside it hold, which only waits on a disk, and
//! what that declares, which says its lines to whoever reads. They
//! are apart so the first may be asked on a thread of its own and
//! given up on, where the second runs on the reader's own thread,
//! which keeps the lines a reading says.

use std::path::{Path, PathBuf};
use std::{fs, io};

use super::{CARRY_TAKES, Declared, Kept, TakesFault, carry_takes_beside, takes_fault_told, whole};

/// What a configuration's file, and the file beside it, held at one
/// reading of them.
pub(super) struct Raw {
    /// The file's bytes, or why it gave none.
    text: io::Result<Vec<u8>>,
    /// What the file beside it says a carry's program takes
    /// ([`carry_takes_beside`]), asked only of a file that gave its
    /// bytes.
    takes: Option<Result<String, String>>,
}

impl Raw {
    /// Reads `file`, and the file named [`CARRY_TAKES`] beside it: a
    /// pipe in the place of either is never waited on
    /// (`crate::plain_file::read`).
    pub(super) fn of(file: &Path) -> Self {
        Self::between(file, crate::plain_file::read)
    }

    /// As [`Self::of`], the file itself read by `read`.
    pub(super) fn between(file: &Path, read: impl FnOnce(&Path) -> io::Result<Vec<u8>>) -> Self {
        let text = read(file);
        let takes = (text.as_ref().ok())
            .and_then(|_| carry_takes_beside(&file.with_file_name(CARRY_TAKES)));
        Self { text, takes }
    }

    /// Where `program`, a fence's launcher as a file that gave its
    /// bytes names it, leads as this is asked, or why it leads
    /// nowhere.
    pub(super) fn led(&self, program: &str) -> Result<PathBuf, String> {
        self.text()?;
        fs::canonicalize(program).map_err(|error| error.to_string())
    }

    /// What the file held, or why it gave nothing.
    pub(super) fn text(&self) -> Result<&[u8], String> {
        (self.text.as_deref()).map_err(|error| format!("it can't be read: {error}"))
    }

    /// What this reading of `file` declares, or nothing known where it
    /// declares nothing, said as [`super::read`] says it. What the
    /// log was last told of the file beside it is `fault`
    /// ([`takes_fault_told`]).
    pub(super) fn declared(&self, file: &Path, fault: &mut Option<TakesFault>) -> Option<Declared> {
        let text = (self.text.as_ref())
            .inspect_err(|error| {
                if error.kind() != io::ErrorKind::NotFound {
                    said!("what {} declares can't be read: {error}", file.display());
                }
            })
            .ok()?;
        let mut declared: Declared = whole(|| serde_json::from_slice(text))
            .inspect_err(|why| {
                said!("what {} declares isn't read: {why}", file.display());
            })
            .ok()?;
        // The file beside it stands over its own word, so whoever lays
        // the program it speaks of says it anew with nothing else
        // touched: one that stands and says no line leaves no older
        // word standing.
        let beside = file.with_file_name(CARRY_TAKES);
        let now = tokio::time::Instant::now();
        if let Some(told) = takes_fault_told(fault, &beside, self.takes.as_ref(), now) {
            said!("{told}");
        }
        if let Some(takes) = &self.takes {
            declared.carry_takes = takes.clone().ok();
        }
        for line in declared
            .kept_lively
            .iter()
            .flat_map(|lively| &lively.misshapen)
        {
            said!("{}: {line}", file.display());
        }
        let unread = |said: serde_json::Value| {
            let kept = said.get("kept");
            kept.is_some_and(|kept| !kept.is_boolean() && !kept.is_null())
        };
        if serde_json::from_slice(text).is_ok_and(unread) {
            said!(
                "{}: `kept` isn't said as true or false, so the machine is kept",
                file.display()
            );
        }
        if declared.kept == Kept::Yes && declared.within.is_some() {
            said!(
                "{}: `kept` keeps nothing of a machine that runs within another: say it of \
                 its host",
                file.display()
            );
        }
        Some(declared)
    }
}
