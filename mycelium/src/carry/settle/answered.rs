//! What each carry's settling answered, read from the lines a node
//! keeps of it: by the node's settler, and by the end of a link that
//! asks whether an ended hypha's scratch waits on a carry
//! ([`super::ended`]), which may be a process apart from the node.

use std::collections::HashMap;
use std::io;
use std::path::Path;

use serde_json::Value;

use super::read_lines;

/// What each carry settled came to, by its id, as the lines at `kept`
/// say it, with `at` when it was kept; none where there is no file.
///
/// # Errors
///
/// When the file is there but can't be read.
pub(super) fn read(kept: &Path) -> io::Result<HashMap<String, Value>> {
    let lines = match read_lines(kept) {
        Ok(lines) => lines,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(HashMap::new()),
        Err(error) => return Err(error),
    };
    // A line torn by a write cut short is passed over, as a lost answer.
    Ok(lines
        .lines()
        .filter_map(|line| {
            let mut line: Value = serde_json::from_str(line).ok()?;
            let carry = line.as_object_mut()?.remove("carry")?;
            Some((carry.as_str()?.to_owned(), line))
        })
        .collect())
}
