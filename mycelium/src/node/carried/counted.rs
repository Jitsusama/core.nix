//! How long a node's record of carries is, as the node says it in
//! its log once at each start: nothing trims that record and each
//! look reads it whole, so a start's log is where its length is
//! read.

use std::fs::File;
use std::io::{self, Read as _};
use std::path::Path;

/// The lines of a node's record of carries past which a trim of it
/// is owed.
const TRIM_OWED_PAST: usize = 10_000;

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
pub(in crate::node) fn say(carries: &Path) {
    let said = match counted(carries) {
        Err(error) => format!("can't be counted: {error}"),
        Ok((lines, true)) => format!(
            "is longer than the {COUNTED_MOST} bytes a start counts lines in, which hold \
             {lines}: a trim of it is owed past {TRIM_OWED_PAST} lines"
        ),
        Ok((lines, false)) if lines > TRIM_OWED_PAST => {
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
}
