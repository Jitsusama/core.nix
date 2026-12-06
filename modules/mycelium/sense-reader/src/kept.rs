//! How the reader keeps a file of its state between rounds: whole, and
//! its owner's alone.

use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

/// Writes `kept` at `file`, its owner's alone, through a file beside it
/// that is renamed over it, so a round that ends midway leaves the file
/// as the last round kept it. The file beside it is named for one
/// whose name ends `.json`, as each the reader keeps does.
pub fn write(file: &Path, kept: &[u8]) -> io::Result<()> {
    let beside = file.with_extension("json.new");
    let mut draft = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&beside)?;
    draft.write_all(kept)?;
    draft.sync_all()?;
    fs::rename(&beside, file)
}
