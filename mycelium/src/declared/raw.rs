//! One reading of a machine's configuration, in two steps: what its
//! file and the file beside it hold, how the way to it is sealed and
//! where each launcher it names leads, which only waits on a disk,
//! and what that declares, which says its lines to whoever reads. They
//! are apart so the first may be asked on a thread of its own and
//! given up on, where the second runs on the reader's own thread,
//! which keeps the lines a reading says.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{fs, io};

use serde::Deserialize;

use super::seal::Walk;
use super::{
    CARRY_TAKES, Declared, Doors, Kept, Kind, TakesFault, carry_takes_beside, takes_fault_told,
    whole,
};

/// A configuration's fences, read alone. Its other keys say lines as
/// they are read, and those are for the thread that reads what it
/// declares to say, once.
#[derive(Deserialize)]
struct Fenced {
    /// The fences, none where they aren't in the shape this build
    /// reads.
    #[serde(default, deserialize_with = "super::fence_or_none")]
    fence: Option<BTreeMap<Kind, Doors>>,
}

/// What a configuration's file, and the file beside it, held at one
/// reading of them.
pub(super) struct Raw {
    /// Two walks of the file's path, one made before the file was
    /// read and one after, by which the reading is judged sealed for
    /// whoever asks: the file was read between two looks at the way
    /// to it, however long its disk took to give it.
    walks: [Walk; 2],
    /// The file's bytes, or why it gave none.
    text: io::Result<Vec<u8>>,
    /// What the file beside it says a carry's program takes
    /// ([`carry_takes_beside`]), asked only of a file that gave its
    /// bytes.
    takes: Option<Result<String, String>>,
    /// Where the first word of each fence's `runs`, `runs_beside` and
    /// `runs_stranger` led, or why it led nowhere: a launcher's program, which whoever
    /// runs through it asks after ([`super::launcher`]).
    leads: BTreeMap<String, Result<PathBuf, String>>,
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
        let before = Walk::of(file);
        let text = read(file);
        let walks = [before, Walk::of(file)];
        let takes = (text.as_ref().ok())
            .and_then(|_| carry_takes_beside(&file.with_file_name(CARRY_TAKES)));
        let leads = (text.as_ref().ok())
            .and_then(|text| whole(|| serde_json::from_slice::<Fenced>(text)).ok())
            .and_then(|fenced| fenced.fence)
            .into_iter()
            .flat_map(BTreeMap::into_values)
            .flat_map(|doors| [Some(doors.runs), doors.runs_beside, doors.runs_stranger])
            .filter_map(|words| words?.into_iter().next())
            .map(|program| {
                let led = fs::canonicalize(&program).map_err(|error| error.to_string());
                (program, led)
            })
            .collect();
        Self {
            walks,
            text,
            takes,
            leads,
        }
    }

    /// Whether no account but `declarers` could change the file as
    /// this reading found the way to it, before it read the file and
    /// after ([`super::sealed`]).
    pub(super) fn sealed(&self, declarers: &[u32]) -> Result<(), String> {
        (self.walks.iter()).try_for_each(|walk| walk.sealed(declarers))
    }

    /// Where `program`, a fence's launcher as the file names it, led
    /// at this reading, or why it led nowhere.
    pub(super) fn led(&self, program: &str) -> Result<PathBuf, String> {
        let unasked = || Err("this reading of the file names no such launcher".to_owned());
        self.leads.get(program).cloned().unwrap_or_else(unasked)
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
