//! How long a node's record of carries is, as the node says it in
//! its log once at each start, and the trim of one past the length
//! a trim is owed at: each look reads the record whole, so a trim
//! is what bounds a look, and a start's log is where the record's
//! length and what a trim let go of it are read.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read as _};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use crate::carry::kept;

/// The lines of a node's record of carries past which a trim of it
/// is owed.
const TRIM_OWED_PAST: usize = 10_000;

/// By a record's path, the lines past which a look next trims it in
/// this run of the node, where a trim of it was made or failed
/// ([`trim`]).
static NEXT_OWED_PAST: Mutex<BTreeMap<PathBuf, usize>> = Mutex::new(BTreeMap::new());

/// The most bytes of the record a start counts lines in.
const COUNTED_MOST: u64 = 16 << 20;

/// The lines `carries` holds within its first [`COUNTED_MOST`]
/// bytes, and whether it is longer than those. No record there holds
/// none. Of a record read whole, a last line no newline ends is a
/// line; of a longer one only ended lines are counted, since the
/// bytes read may end mid-line.
///
/// # Errors
///
/// When the record is there but can't be read.
fn counted(carries: &Path) -> io::Result<(usize, bool)> {
    let record = match File::open(carries) {
        Ok(record) => record,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok((0, false)),
        Err(error) => return Err(error),
    };
    let longer = record.metadata()?.len() > COUNTED_MOST;
    let mut within = record.take(COUNTED_MOST);
    let mut piece = vec![0; 64 << 10];
    let (mut lines, mut unended) = (0, false);
    loop {
        match within.read(&mut piece) {
            Ok(0) => break,
            Ok(took) => {
                let took = piece.get(..took).unwrap_or_default();
                lines += took
                    .iter()
                    .map(|byte| usize::from(*byte == b'\n'))
                    .sum::<usize>();
                unended = took.last().is_some_and(|last| *last != b'\n');
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    Ok((lines + usize::from(unended && !longer), longer))
}

/// Says in the log how long `carries`, a node's record of carries,
/// is, for a node to call once as it starts: its lines beside the
/// count past which a trim of it is owed; of one longer than a start
/// counts, the lines counted; and of one that can't be read, why.
/// It then trims a record that could be counted, where it is past
/// that length ([`trim`]).
pub(in crate::node) fn at_start(carries: &Path, machine: &str) {
    let counted = counted(carries);
    let said = match &counted {
        Err(error) => format!("can't be counted: {error}"),
        Ok((lines, true)) => format!(
            "is longer than the {COUNTED_MOST} bytes a start counts lines in, which hold \
             {lines}: a trim of it is owed past {TRIM_OWED_PAST} lines"
        ),
        Ok((lines, false)) if *lines > TRIM_OWED_PAST => {
            format!("holds {lines} lines, past the {TRIM_OWED_PAST} at which a trim of it is owed")
        }
        Ok((1, false)) => {
            format!("holds 1 line, and a trim of it is owed past {TRIM_OWED_PAST} lines")
        }
        Ok((lines, false)) => {
            format!("holds {lines} lines, and a trim of it is owed past {TRIM_OWED_PAST} lines")
        }
    };
    said!("this node's record of carries {said}");
    if counted.is_ok() {
        let mut next = NEXT_OWED_PAST
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        trim(carries, machine, &mut next);
    }
}

/// Trims `carries`, the record of carries of `machine`'s node, for
/// a look whose own read found it to hold `lines`, where those are
/// more than a trim is owed past: [`TRIM_OWED_PAST`], and after a
/// trim in this run of the node, as many more than that trim left
/// standing. A record whose every line a trim keeps is so written
/// again once for each such growth, never at each look.
pub(in crate::node) fn at_look(carries: &Path, machine: &str, lines: usize) {
    let mut next = NEXT_OWED_PAST
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    if lines > next.get(carries).copied().unwrap_or(TRIM_OWED_PAST) {
        trim(carries, machine, &mut next);
    }
}

/// Trims `carries`, the record of carries of `machine`'s node, where
/// it holds more than [`TRIM_OWED_PAST`] lines ([`kept::trim`]), and
/// keeps in `next` the lines past which a look next trims it. The
/// log says how many lines the record held, how many stand and how
/// many were let go. A trim that fails leaves the record as it was:
/// the log says why once, and no look of this run of the node tries
/// that record's trim again, so one that can't be made costs a look
/// nothing more; the node's next start tries it.
fn trim(carries: &Path, machine: &str, next: &mut BTreeMap<PathBuf, usize>) {
    match kept::trim(carries, machine, TRIM_OWED_PAST) {
        Ok(None) => {}
        Ok(Some(kept::Trimmed { all, stand })) => {
            let gone = all - stand;
            said!(
                "this node's record of carries is trimmed from {all} lines to {stand}, {gone} \
                 let go"
            );
            next.insert(carries.to_owned(), stand + TRIM_OWED_PAST);
        }
        Err(error) => {
            said!(
                "this node's record of carries couldn't be trimmed and stands as it was: \
                 {error}"
            );
            next.insert(carries.to_owned(), usize::MAX);
        }
    }
}
