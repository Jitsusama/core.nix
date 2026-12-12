//! How a take ended, kept in a file the machine says as its `taken`
//! fact: written whole, and read back as the fact.

use std::io;
use std::path::Path;

use serde_json::Value;

use super::Taken;

/// Keeps `taken` in `file` as the last take's ending, whole: written
/// beside it, then moved into its place. One that can't be kept is said
/// in the node's log, since the take itself stands.
pub fn keep(file: &Path, taken: &Taken) {
    if let Err(error) = write_whole(file, taken.value().to_string().as_bytes()) {
        said!(
            "mycelium: how the take of {} ended ({}) isn't kept in {}: {error}",
            taken.path.display(),
            taken.ended,
            file.display()
        );
    }
}

/// Writes `bytes` as `file`, whole: beside it, then moved into its place.
fn write_whole(file: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let mut beside = file.as_os_str().to_owned();
    beside.push(".new");
    std::fs::write(&beside, bytes)?;
    std::fs::rename(&beside, file)
}

/// The last take's ending, as a node keeps it in `file`, or none where
/// it keeps none there or what is there says no ending.
#[must_use]
pub fn last(file: &Path) -> Option<Value> {
    let said: Value = serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()?;
    said.get("ended").and_then(Value::as_str)?;
    Some(said)
}
